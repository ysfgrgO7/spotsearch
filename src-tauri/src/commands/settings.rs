use std::sync::Mutex;
use std::thread;
use tauri::{command, AppHandle, Manager, State};
use crate::config::AppConfig;
use crate::indexer;

#[command]
pub fn hide_window(app: AppHandle) {
    crate::hide_main_window(&app);
}

#[command]
pub fn get_config(config_state: State<'_, Mutex<AppConfig>>) -> AppConfig {
    config_state.lock().unwrap().clone()
}

#[command]
pub fn save_config(
    app: AppHandle,
    new_config: AppConfig,
    config_state: State<'_, Mutex<AppConfig>>,
    indexer: State<'_, indexer::Indexer>,
) -> Result<(), String> {
    let mut config = config_state.lock().unwrap();
    let old_enable_shortcut = config.enable_shortcut;
    let old_shortcut = config.shortcut.clone();

    // 1. Save config to disk
    new_config.save().map_err(|e| e.to_string())?;

    // 2. Update memory state
    *config = new_config.clone();

    // Re-register or unregister shortcut if setting or shortcut changed
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    use std::str::FromStr;
    let manager = app.global_shortcut();

    if old_enable_shortcut && (!new_config.enable_shortcut || old_shortcut != new_config.shortcut) {
        if let Ok(old_sc) = tauri_plugin_global_shortcut::Shortcut::from_str(&old_shortcut) {
            let _ = manager.unregister(old_sc);
        }
    }

    if new_config.enable_shortcut && (!old_enable_shortcut || old_shortcut != new_config.shortcut) {
        if let Ok(new_sc) = tauri_plugin_global_shortcut::Shortcut::from_str(&new_config.shortcut) {
            let _ = manager.register(new_sc);
        }
    }

    // 3. Trigger indexer rebuild in background
    let indexer_clone = indexer.inner().clone();
    let new_config_clone = new_config.clone();
    thread::spawn(move || {
        indexer_clone.build_index_with_config(&new_config_clone);
    });

    Ok(())
}

#[command]
pub fn open_settings(app: AppHandle) {
    crate::hide_main_window(&app);

    // 1. Try launching native Qt Settings app
    if let Ok(mut child) = std::process::Command::new("spotsearch-settings-qt").spawn() {
        let _ = child.wait();
        return;
    }

    if let Ok(mut child) = std::process::Command::new("python3")
        .arg("/usr/local/bin/spotsearch-settings-qt.py")
        .spawn()
    {
        let _ = child.wait();
        return;
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(mut child) = std::process::Command::new("spotsearch-settings-gtk").spawn() {
            let _ = child.wait();
            return;
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(mut child) = std::process::Command::new("spotsearch-settings-win.exe").spawn() {
            let _ = child.wait();
            return;
        }
    }

    if let Some(settings_window) = app.get_webview_window("settings") {
        let _ = settings_window.show();
        let _ = settings_window.set_focus();
    } else {
        let _settings_window = tauri::WebviewWindowBuilder::new(
            &app,
            "settings",
            tauri::WebviewUrl::App("settings.html".into()),
        )
        .title("SpotSearch Settings")
        .inner_size(680.0, 560.0)
        .resizable(true)
        .decorations(true)
        .center()
        .build();

        #[cfg(target_os = "windows")]
        if let Ok(ref win) = _settings_window {
            if window_vibrancy::apply_mica(win, None).is_err() {
                let _ = window_vibrancy::apply_acrylic(win, Some((20, 22, 30, 180)));
            }
        }
    }
}

#[command]
pub fn unregister_shortcut(app: AppHandle, config_state: State<'_, Mutex<AppConfig>>) {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    use std::str::FromStr;
    let config = config_state.lock().unwrap();
    let manager = app.global_shortcut();
    if let Ok(sc) = tauri_plugin_global_shortcut::Shortcut::from_str(&config.shortcut) {
        let _ = manager.unregister(sc);
    }
}

#[command]
pub fn register_shortcut(app: AppHandle, config_state: State<'_, Mutex<AppConfig>>) {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    use std::str::FromStr;
    let config = config_state.lock().unwrap();
    if !config.enable_shortcut {
        return;
    }
    let manager = app.global_shortcut();
    if let Ok(sc) = tauri_plugin_global_shortcut::Shortcut::from_str(&config.shortcut) {
        let _ = manager.register(sc);
    }
}

use crate::commands::which_cmd;

#[command]
pub fn get_installed_terminals() -> Vec<String> {
    #[cfg(target_os = "windows")]
    let candidate_terminals = vec![
        "wt.exe",
        "powershell.exe",
        "cmd.exe",
        "alacritty.exe",
        "wezterm.exe",
    ];

    #[cfg(not(target_os = "windows"))]
    let candidate_terminals = vec![
        "alacritty",
        "kitty",
        "wezterm",
        "konsole",
        "gnome-terminal",
        "xfce4-terminal",
        "terminator",
        "guake",
        "hyper",
        "st",
        "warp-terminal",
        "warp",
        "xterm",
        "foot",
        "urxvt",
        "termite",
        "ghostty",
        "x-terminal-emulator",
    ];

    let mut installed = vec!["default".to_string()];
    for term in candidate_terminals {
        if which_cmd(term) {
            installed.push(term.to_string());
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        // Additional check for Warp if installed via AppImage or custom PATH without symlink
        if !installed.contains(&"warp-terminal".to_string()) && !installed.contains(&"warp".to_string()) {
            let home = std::env::var("HOME").unwrap_or_default();
            let common_warp_paths = vec![
                format!("{}/.local/bin/warp-terminal", home),
                format!("{}/.local/bin/warp", home),
                format!("{}/Applications/Warp.AppImage", home),
                format!("{}/Applications/warp.AppImage", home),
                "/opt/Warp/warp".to_string(),
            ];
            for path in common_warp_paths {
                if std::path::Path::new(&path).exists() {
                    installed.push("warp-terminal".to_string());
                    break;
                }
            }
        }
    }

    installed
}
