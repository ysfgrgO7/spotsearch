use std::fs;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use tauri::{command, AppHandle, Emitter};
use crate::commands::search::strip_ansi_codes;

#[derive(serde::Serialize, Clone)]
pub struct UpdateInfo {
    pub has_update: bool,
    pub current_version: String,
    pub latest_version: String,
    pub repo_path: Option<String>,
}

#[command]
pub fn get_app_version() -> String {
    if let Some(base_dirs) = directories::BaseDirs::new() {
        let version_file = base_dirs.data_local_dir().join("spotsearch").join("version");
        if version_file.exists() {
            if let Ok(s) = fs::read_to_string(&version_file) {
                let trimmed = s.trim();
                if !trimmed.is_empty() {
                    return trimmed.to_string();
                }
            }
        }
    }
    env!("CARGO_PKG_VERSION").to_string()
}

#[command]
pub async fn check_for_updates() -> Result<UpdateInfo, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let base_dirs = directories::BaseDirs::new()
            .ok_or_else(|| "Could not determine home directory".to_string())?;
        let share_dir = base_dirs.data_local_dir().join("spotsearch");
        let version_file = share_dir.join("version");
        let repo_path_file = share_dir.join("repo_path");

        let current_version = if version_file.exists() {
            fs::read_to_string(&version_file)
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_string())
        } else {
            env!("CARGO_PKG_VERSION").to_string()
        };

        let repo_path = if repo_path_file.exists() {
            fs::read_to_string(&repo_path_file)
                .map(|s| s.trim().to_string())
                .ok()
        } else {
            None
        };

        let mut latest_version = current_version.clone();
        let mut has_update = false;

        if let Some(ref path) = repo_path {
            let mut fetch_cmd = Command::new("git");
            fetch_cmd.arg("fetch").current_dir(path);
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                fetch_cmd.creation_flags(crate::commands::CREATE_NO_WINDOW);
            }
            let _ = fetch_cmd.status();

            let mut got_remote_version = false;
            for branch in &["origin/main:package.json", "origin/master:package.json"] {
                let mut show_cmd = Command::new("git");
                show_cmd.args(["show", branch]).current_dir(path);
                #[cfg(target_os = "windows")]
                {
                    use std::os::windows::process::CommandExt;
                    show_cmd.creation_flags(crate::commands::CREATE_NO_WINDOW);
                }
                if let Ok(output) = show_cmd.output() {
                    if output.status.success() {
                        if let Ok(content) = String::from_utf8(output.stdout) {
                            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
                                if let Some(ver) = json.get("version").and_then(|v| v.as_str()) {
                                    latest_version = ver.to_string();
                                    got_remote_version = true;
                                    break;
                                }
                            }
                        }
                    }
                }
            }

            if !got_remote_version {
                let package_json_path = std::path::Path::new(path).join("package.json");
                if package_json_path.exists() {
                    if let Ok(content) = fs::read_to_string(&package_json_path) {
                        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
                            if let Some(ver) = json.get("version").and_then(|v| v.as_str()) {
                                latest_version = ver.to_string();
                            }
                        }
                    }
                }
            }

            if latest_version != current_version {
                has_update = true;
            }
        }

        Ok(UpdateInfo {
            has_update,
            current_version,
            latest_version,
            repo_path,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[command]
pub fn apply_update(app: AppHandle) -> Result<(), String> {
    let base_dirs = directories::BaseDirs::new()
        .ok_or_else(|| "Could not determine home directory".to_string())?;
    let share_dir = base_dirs.data_local_dir().join("spotsearch");
    let repo_path_file = share_dir.join("repo_path");

    if !repo_path_file.exists() {
        return Err("Source repository path not found. Cannot auto-update.".to_string());
    }

    let repo_path = fs::read_to_string(&repo_path_file)
        .map(|s| s.trim().to_string())
        .map_err(|e| format!("Failed to read repo path: {}", e))?;

        let script_name = if cfg!(target_os = "windows") {
            "install.ps1"
        } else {
            "install.sh"
        };
        let install_script = std::path::Path::new(&repo_path).join(script_name);
        if !install_script.exists() {
            return Err(format!(
                "Installer script not found at {:?}",
                install_script
            ));
        }

        let repo_path_clone = repo_path.clone();
        let app_clone = app.clone();

        std::thread::spawn(move || {
            let emit_log = |msg: &str, is_system: bool| {
                #[derive(serde::Serialize, Clone)]
                struct LogPayload {
                    message: String,
                    is_system: bool,
                }
                let _ = app_clone.emit(
                    "update-log",
                    LogPayload {
                        message: msg.to_string(),
                        is_system,
                    },
                );
            };

            emit_log("Starting update process...", true);
            emit_log("Pulling latest changes from git repository...", true);

            let mut pull_cmd = Command::new("git");
            pull_cmd.arg("pull").current_dir(&repo_path_clone);
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                pull_cmd.creation_flags(crate::commands::CREATE_NO_WINDOW);
            }
            let git_status = pull_cmd.status();

            match git_status {
                Ok(s) if s.success() => {
                    emit_log("Git pull completed successfully.", true);
                }
                _ => {
                    emit_log("Warning: Git pull failed or repository has no remote.", true);
                }
            }

            emit_log("Running install script...", true);

            let child_res = if cfg!(target_os = "windows") {
                let mut ps_cmd = Command::new("powershell");
                ps_cmd
                    .args(["-ExecutionPolicy", "Bypass", "-File", "install.ps1", "-AutoUpdate"])
                    .current_dir(&repo_path_clone)
                    .stdout(Stdio::piped());
                #[cfg(target_os = "windows")]
                {
                    use std::os::windows::process::CommandExt;
                    ps_cmd.creation_flags(crate::commands::CREATE_NO_WINDOW);
                }
                ps_cmd.spawn()
            } else {
                Command::new("bash")
                    .arg("-c")
                    .arg("bash install.sh --auto-update 2>&1")
                    .current_dir(&repo_path_clone)
                    .stdout(Stdio::piped())
                    .spawn()
            };

            let mut child = match child_res {
                Ok(c) => c,
                Err(e) => {
                    let err_msg = format!("Failed to start installer script: {}", e);
                    emit_log(&err_msg, true);
                    let _ = app_clone.emit("update-error", err_msg);
                    return;
                }
            };

            if let Some(stdout) = child.stdout.take() {
                let reader = BufReader::new(stdout);
                for line in reader.lines() {
                    if let Ok(line_content) = line {
                        let cleaned_line = strip_ansi_codes(&line_content);
                        emit_log(&cleaned_line, false);
                    }
                }
            }

            let status = child.wait();

            match status {
                Ok(s) if s.success() => {
                    emit_log("Auto-update successfully built and installed!", true);
                    emit_log("Launching updated SpotSearch and exiting in 2 seconds...", true);
                    
                    let _ = app_clone.emit("update-complete", ());

                    std::thread::sleep(std::time::Duration::from_secs(2));

                    if let Some(base_dirs) = directories::BaseDirs::new() {
                        #[cfg(target_os = "windows")]
                        {
                            let bin_path = base_dirs.data_local_dir().join(r"spotsearch\spotsearch.exe");
                            if bin_path.exists() {
                                let _ = Command::new(bin_path).spawn();
                            }
                        }
                        #[cfg(not(target_os = "windows"))]
                        {
                            let bin_path = base_dirs.home_dir().join(".local/bin/spotsearch");
                            if bin_path.exists() {
                                let _ = Command::new(bin_path).spawn();
                            }
                        }
                    }

                    std::process::exit(0);
                }
                _ => {
                    emit_log("Error: Auto-update failed to build or install.", true);
                let _ = app_clone.emit("update-error", "Auto-update failed to build or install.".to_string());
            }
        }
    });

    Ok(())
}
