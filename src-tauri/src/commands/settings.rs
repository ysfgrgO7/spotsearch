use std::sync::{Mutex, OnceLock};
use std::thread;
use tauri::{command, AppHandle, Emitter, Manager, State};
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
    let paths_changed = config.search_paths != new_config.search_paths
        || config.excluded_dirs != new_config.excluded_dirs
        || config.excluded_extensions != new_config.excluded_extensions
        || config.max_depth != new_config.max_depth;

    // 1. Save config to disk
    new_config.save().map_err(|e| e.to_string())?;

    // 2. Update memory state
    *config = new_config.clone();
    drop(config);

    // 3. Re-register or unregister global shortcut cleanly
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    use std::str::FromStr;
    let manager = app.global_shortcut();
    let _ = manager.unregister_all();

    if new_config.enable_shortcut {
        if let Ok(new_sc) = tauri_plugin_global_shortcut::Shortcut::from_str(&new_config.shortcut) {
            let _ = manager.register(new_sc);
        }
    }

    // 4. Broadcast updated config & theme to all windows and update native OS blur
    if let Some(main_win) = app.get_webview_window("main") {
        crate::apply_native_window_effects(&main_win, &new_config.theme);
    }
    let _ = app.emit("config-updated", &new_config);
    let _ = app.emit("theme-changed", &new_config.theme);

    // 5. Update OS autostart
    let _ = set_os_autostart(new_config.autostart);

    // 6. Trigger indexer rebuild in background only when indexing settings changed
    if paths_changed {
        let indexer_clone = indexer.inner().clone();
        let new_config_clone = new_config.clone();
        thread::spawn(move || {
            indexer_clone.build_index_with_config(&new_config_clone);
        });
    }

    Ok(())
}

#[command]
pub fn apply_window_effects(app: AppHandle, theme: crate::config::ThemeColors) {
    if let Some(main_win) = app.get_webview_window("main") {
        crate::apply_native_window_effects(&main_win, &theme);
    }
}

#[command]
pub fn get_desktop_backdrop(
    backdrop_state: State<'_, crate::DesktopBackdropState>,
) -> Option<String> {
    backdrop_state.data_uri.lock().ok().and_then(|g| g.clone())
}

#[command]
pub async fn rebuild_index(
    config_state: State<'_, Mutex<AppConfig>>,
    indexer: State<'_, indexer::Indexer>,
) -> Result<(), String> {
    let config_clone = config_state.lock().unwrap().clone();
    let indexer_clone = indexer.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        indexer_clone.build_index_with_config(&config_clone);
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[command]
pub fn set_window_height(app: AppHandle, height: f64) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_size(tauri::LogicalSize::new(640.0, height));
    }
}

#[command]
pub fn close_settings(app: AppHandle, config_state: State<'_, Mutex<AppConfig>>) {
    if let Ok(cfg) = config_state.lock() {
        if let Some(main_win) = app.get_webview_window("main") {
            crate::apply_native_window_effects(&main_win, &cfg.theme);
        }
        let _ = app.emit("theme-changed", &cfg.theme);
    }
    if let Some(settings_window) = app.get_webview_window("settings") {
        let _ = settings_window.hide();
    }
}

#[command]
pub async fn open_settings(app: AppHandle) {
    crate::hide_main_window(&app);
    if let Some(main_win) = app.get_webview_window("main") {
        crate::update_desktop_backdrop(&app, &main_win);
    }

    if let Some(settings_window) = app.get_webview_window("settings") {
        let _ = settings_window.show();
        let _ = settings_window.unminimize();
        let _ = settings_window.set_focus();
        let _ = settings_window.emit("refresh-config", ());
    } else {
        let settings_window = tauri::WebviewWindowBuilder::new(
            &app,
            "settings",
            tauri::WebviewUrl::App("settings.html".into()),
        )
        .title("SpotSearch Settings")
        .inner_size(840.0, 650.0)
        .min_inner_size(720.0, 540.0)
        .resizable(true)
        .decorations(true)
        .background_color(tauri::window::Color(15, 17, 24, 255))
        .center()
        .build();

        match settings_window {
            Ok(ref win) => {
                let _ = win.show();
                let _ = win.set_focus();
            }
            Err(e) => {
                eprintln!("Failed to create settings window: {}", e);
            }
        }
    }
}

#[command]
pub fn unregister_shortcut(app: AppHandle) {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    let manager = app.global_shortcut();
    let _ = manager.unregister_all();
}

#[command]
pub fn register_shortcut(app: AppHandle, config_state: State<'_, Mutex<AppConfig>>) -> Result<(), String> {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    use std::str::FromStr;
    let config = config_state.lock().unwrap();
    let manager = app.global_shortcut();
    let _ = manager.unregister_all();
    if !config.enable_shortcut {
        return Ok(());
    }
    let sc = tauri_plugin_global_shortcut::Shortcut::from_str(&config.shortcut)
        .map_err(|e| format!("Invalid shortcut '{}': {}", config.shortcut, e))?;
    manager
        .register(sc)
        .map_err(|e| format!("Shortcut '{}' could not be registered (may be in use by another app): {}", config.shortcut, e))
}

#[command]
pub fn set_shortcut(
    app: AppHandle,
    shortcut: String,
    enabled: bool,
    config_state: State<'_, Mutex<AppConfig>>,
) -> Result<(), String> {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    use std::str::FromStr;

    let manager = app.global_shortcut();
    let _ = manager.unregister_all();

    let sc = tauri_plugin_global_shortcut::Shortcut::from_str(&shortcut)
        .map_err(|_| format!("Invalid key combination: {}", shortcut))?;

    if enabled {
        manager.register(sc).map_err(|_| {
            format!(
                "Could not register '{}' — it may already be reserved by Windows or another app.",
                shortcut
            )
        })?;
    }

    let mut config = config_state.lock().unwrap();
    config.shortcut = shortcut;
    config.enable_shortcut = enabled;
    config.save().map_err(|e| e.to_string())?;
    let updated = config.clone();
    drop(config);

    let _ = app.emit("config-updated", &updated);
    Ok(())
}

use crate::commands::which_cmd;

static INSTALLED_TERMINALS_CACHE: OnceLock<Vec<String>> = OnceLock::new();

#[command]
pub async fn get_installed_terminals() -> Vec<String> {
    if let Some(cached) = INSTALLED_TERMINALS_CACHE.get() {
        return cached.clone();
    }

    tauri::async_runtime::spawn_blocking(|| {
        INSTALLED_TERMINALS_CACHE
            .get_or_init(|| {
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
                    if !installed.contains(&"warp-terminal".to_string())
                        && !installed.contains(&"warp".to_string())
                    {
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
            })
            .clone()
    })
    .await
    .unwrap_or_else(|_| vec!["default".to_string()])
}

fn get_auto_launch_instance() -> Result<auto_launch::AutoLaunch, String> {
    let current_exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let app_path = current_exe.to_string_lossy().to_string();
    auto_launch::AutoLaunchBuilder::new()
        .set_app_name("SpotSearch")
        .set_app_path(&app_path)
        .build()
        .map_err(|e| e.to_string())
}

pub fn set_os_autostart(enable: bool) -> Result<(), String> {
    let auto = get_auto_launch_instance()?;
    if enable {
        if !auto.is_enabled().unwrap_or(false) {
            auto.enable().map_err(|e| e.to_string())?;
        }
    } else {
        if auto.is_enabled().unwrap_or(false) {
            auto.disable().map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[command]
pub fn is_autostart_enabled() -> bool {
    if let Ok(auto) = get_auto_launch_instance() {
        auto.is_enabled().unwrap_or(false)
    } else {
        false
    }
}

#[command]
pub fn set_autostart(
    app: AppHandle,
    enabled: bool,
    config_state: State<'_, Mutex<AppConfig>>,
) -> Result<(), String> {
    set_os_autostart(enabled)?;
    let mut config = config_state.lock().unwrap();
    config.autostart = enabled;
    config.save().map_err(|e| e.to_string())?;
    let updated = config.clone();
    drop(config);
    let _ = app.emit("config-updated", &updated);
    Ok(())
}

