use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

mod apps;
mod commands;
mod config;
mod indexer;
mod windows_icons;

use config::AppConfig;
pub use commands::search::SearchResult;

pub struct WindowToggleState {
    pub last_shown: Mutex<Option<Instant>>,
    pub last_toggle: Mutex<Option<Instant>>,
}

impl Default for WindowToggleState {
    fn default() -> Self {
        Self {
            last_shown: Mutex::new(None),
            last_toggle: Mutex::new(None),
        }
    }
}

pub fn toggle_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if let Some(toggle_state) = app.try_state::<WindowToggleState>() {
            // Debounce toggle calls within 150ms
            {
                let mut last_toggle = toggle_state.last_toggle.lock().unwrap();
                if let Some(prev) = *last_toggle {
                    if prev.elapsed() < Duration::from_millis(150) {
                        return;
                    }
                }
                *last_toggle = Some(Instant::now());
            }

            let is_visible = window.is_visible().unwrap_or(false);
            if is_visible {
                hide_main_window(app);
            } else {
                show_main_window(app);
            }
        } else {
            let is_visible = window.is_visible().unwrap_or(false);
            if is_visible {
                hide_main_window(app);
            } else {
                show_main_window(app);
            }
        }
    }
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if let Some(toggle_state) = app.try_state::<WindowToggleState>() {
            let mut last_shown = toggle_state.last_shown.lock().unwrap();
            *last_shown = Some(Instant::now());
        }
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn hide_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

#[cfg(target_os = "linux")]
fn is_wayland() -> bool {
    std::env::var("WAYLAND_DISPLAY").is_ok()
}

#[cfg(target_os = "linux")]
fn setup_wayland_grab(window: &tauri::WebviewWindow) {
    use gtk_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

    if !gtk_layer_shell::is_supported() {
        println!("Wayland compositor does not support Layer Shell protocol. Falling back to normal window.");
        return;
    }

    if let Ok(gtk_window) = window.gtk_window() {
        gtk_window.init_layer_shell();
        gtk_window.set_layer(Layer::Overlay);
        gtk_window.set_keyboard_mode(KeyboardMode::Exclusive);
        gtk_window.set_anchor(Edge::Top, false);
        gtk_window.set_anchor(Edge::Bottom, false);
        gtk_window.set_anchor(Edge::Left, false);
        gtk_window.set_anchor(Edge::Right, false);
        println!("Wayland overlay & exclusive keyboard grab initialized successfully.");
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_config = config::AppConfig::load();
    let shortcut_str = app_config.shortcut.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_cli::init())
        .plugin(tauri_plugin_opener::init())
        .plugin({
            let builder = tauri_plugin_global_shortcut::Builder::new();
            let builder = if app_config.enable_shortcut {
                builder.with_shortcut(shortcut_str.as_str()).unwrap_or_else(|_| {
                    tauri_plugin_global_shortcut::Builder::new().with_shortcut("Alt+Shift+Space").unwrap()
                })
            } else {
                builder
            };
            builder
                .with_handler(|app, _shortcut, event| {
                    if event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        toggle_main_window(app);
                    }
                })
                .build()
        })
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            let has_show = argv.iter().any(|arg| arg == "--show");
            let has_hide = argv.iter().any(|arg| arg == "--hide");

            if has_show {
                show_main_window(app);
            } else if has_hide {
                hide_main_window(app);
            } else {
                toggle_main_window(app);
            }
        }))
        .invoke_handler(tauri::generate_handler![
            commands::search,
            commands::hide_window,
            commands::open_result,
            commands::get_config,
            commands::save_config,
            commands::open_settings,
            commands::check_for_updates,
            commands::apply_update,
            commands::unregister_shortcut,
            commands::register_shortcut,
            commands::get_installed_terminals,
            commands::ask_ai,
            commands::check_agy_status,
            commands::read_file_context,
            commands::execute_system_intent
        ])
        .setup(|app| {
            // Manage window toggle state
            app.manage(WindowToggleState::default());

            // Load AppConfig and manage state
            let config = AppConfig::load();
            app.manage(Mutex::new(config.clone()));

            // Setup indexer state
            let indexer_instance = indexer::Indexer::new().expect("Failed to init indexer");
            let indexer_clone = indexer_instance.clone();
            let config_clone = config.clone();

            // Run initial indexing in background thread
            std::thread::spawn(move || {
                indexer_clone.build_index_with_config(&config_clone);
            });

            app.manage(indexer_instance);

            // Configure main window (transparent, frameless, centering, layer shell on Linux, Mica/Acrylic on Windows)
            if let Some(window) = app.get_webview_window("main") {
                #[cfg(target_os = "linux")]
                {
                    if is_wayland() {
                        setup_wayland_grab(&window);
                    }
                }
                #[cfg(target_os = "windows")]
                {
                    // Apply Windows 11 native Mica effect (build 22000+), falling back to Acrylic blur
                    if window_vibrancy::apply_mica(&window, None).is_err() {
                        let _ = window_vibrancy::apply_acrylic(&window, Some((20, 22, 30, 180)));
                    }
                }
                let _ = window.center();
            }

            // System Tray Setup
            use tauri::menu::{Menu, MenuItem};
            use tauri::tray::{TrayIconBuilder, TrayIconEvent};

            let toggle_i =
                MenuItem::with_id(app, "toggle", "Show/Hide SpotSearch", true, None::<&str>)?;
            let settings_i =
                MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle_i, &settings_i, &quit_i])?;

            let mut tray_builder = TrayIconBuilder::new().menu(&menu);
            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }

            let _tray = tray_builder
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "toggle" => {
                        toggle_main_window(app);
                    }
                    "settings" => {
                        commands::open_settings(app.clone());
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: tauri::tray::MouseButton::Left,
                        ..
                    } = event
                    {
                        toggle_main_window(tray.app_handle());
                    }
                })
                .build(app)?;

            Ok(())
        })
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                let _ = window.hide();
                api.prevent_close();
            }
            tauri::WindowEvent::Focused(focused) => {
                if window.label() == "main" && !focused {
                    let hide_on_blur = {
                        let config_state = window.state::<Mutex<AppConfig>>();
                        let config = config_state.lock().unwrap();
                        config.hide_on_blur
                    };
                    if hide_on_blur {
                        // Ignore spurious blur events during window mapping/showing (within 250ms)
                        let is_recent_show = {
                            if let Some(toggle_state) = window.try_state::<WindowToggleState>() {
                                let last_shown = toggle_state.last_shown.lock().unwrap();
                                if let Some(shown_time) = *last_shown {
                                    shown_time.elapsed() < Duration::from_millis(250)
                                } else {
                                    false
                                }
                            } else {
                                false
                            }
                        };

                        if !is_recent_show {
                            let _ = window.hide();
                        }
                    }
                }
            }
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
