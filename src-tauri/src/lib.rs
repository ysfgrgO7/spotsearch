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

#[derive(Default)]
pub struct DesktopBackdropState {
    pub data_uri: Mutex<Option<String>>,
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

pub fn position_main_window(window: &tauri::WebviewWindow) {
    let monitor = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten());
    if let Some(monitor) = monitor {
        let monitor_pos = monitor.position();
        let monitor_size = monitor.size();
        let scale = monitor.scale_factor();
        let win_width = (640.0 * scale) as i32;
        let x = monitor_pos.x + (monitor_size.width as i32 - win_width) / 2;
        let y = monitor_pos.y + (monitor_size.height as f64 * 0.18) as i32;
        let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
    }
}

#[cfg(target_os = "windows")]
pub fn capture_desktop_behind_window(window: &tauri::WebviewWindow) -> Option<String> {
    use base64::Engine;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits,
        ReleaseDC, SelectObject, SetStretchBltMode, StretchBlt, BITMAPINFO, BITMAPINFOHEADER,
        BI_RGB, DIB_RGB_COLORS, HALFTONE, SRCCOPY,
    };

    let monitor = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten())?;
    let monitor_pos = monitor.position();
    let monitor_size = monitor.size();
    let scale = monitor.scale_factor();

    let src_w = (640.0 * scale).round() as i32;
    let src_h = (430.0 * scale).round() as i32;
    let src_x = monitor_pos.x + (monitor_size.width as i32 - src_w) / 2;
    let src_y = monitor_pos.y + (monitor_size.height as f64 * 0.18) as i32;

    // Downsample 2x during capture for fast IPC and silky-smooth Gaussian blur
    let dst_w = 320i32;
    let dst_h = 215i32;

    unsafe {
        let hdc_screen = GetDC(HWND::default());
        if hdc_screen.is_invalid() {
            return None;
        }

        let hdc_mem = CreateCompatibleDC(hdc_screen);
        if hdc_mem.is_invalid() {
            let _ = ReleaseDC(HWND::default(), hdc_screen);
            return None;
        }

        let hbm = CreateCompatibleBitmap(hdc_screen, dst_w, dst_h);
        if hbm.is_invalid() {
            let _ = DeleteDC(hdc_mem);
            let _ = ReleaseDC(HWND::default(), hdc_screen);
            return None;
        }

        let old_obj = SelectObject(hdc_mem, hbm);
        let _ = SetStretchBltMode(hdc_mem, HALFTONE);
        let ok = StretchBlt(
            hdc_mem,
            0,
            0,
            dst_w,
            dst_h,
            hdc_screen,
            src_x,
            src_y,
            src_w,
            src_h,
            SRCCOPY,
        );

        if !ok.as_bool() {
            let _ = SelectObject(hdc_mem, old_obj);
            let _ = DeleteObject(hbm);
            let _ = DeleteDC(hdc_mem);
            let _ = ReleaseDC(HWND::default(), hdc_screen);
            return None;
        }

        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: dst_w,
                biHeight: -dst_h, // top-down DIB
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let pixel_count = (dst_w * dst_h) as usize;
        let mut bgra_buf = vec![0u8; pixel_count * 4];

        let lines = GetDIBits(
            hdc_mem,
            hbm,
            0,
            dst_h as u32,
            Some(bgra_buf.as_mut_ptr() as *mut _),
            &mut bmi,
            DIB_RGB_COLORS,
        );

        let _ = SelectObject(hdc_mem, old_obj);
        let _ = DeleteObject(hbm);
        let _ = DeleteDC(hdc_mem);
        let _ = ReleaseDC(HWND::default(), hdc_screen);

        if lines == 0 {
            return None;
        }

        for pixel in bgra_buf.chunks_exact_mut(4) {
            pixel[3] = 255;
        }

        let file_header_size = 14u32;
        let info_header_size = 40u32;
        let image_size = (pixel_count * 4) as u32;
        let file_size = file_header_size + info_header_size + image_size;
        let data_offset = file_header_size + info_header_size;

        let mut bmp_data = Vec::with_capacity(file_size as usize);
        bmp_data.extend_from_slice(b"BM");
        bmp_data.extend_from_slice(&file_size.to_le_bytes());
        bmp_data.extend_from_slice(&0u32.to_le_bytes());
        bmp_data.extend_from_slice(&data_offset.to_le_bytes());

        bmp_data.extend_from_slice(&info_header_size.to_le_bytes());
        bmp_data.extend_from_slice(&dst_w.to_le_bytes());
        bmp_data.extend_from_slice(&(-dst_h).to_le_bytes());
        bmp_data.extend_from_slice(&1u16.to_le_bytes());
        bmp_data.extend_from_slice(&32u16.to_le_bytes());
        bmp_data.extend_from_slice(&0u32.to_le_bytes());
        bmp_data.extend_from_slice(&image_size.to_le_bytes());
        bmp_data.extend_from_slice(&0u32.to_le_bytes());
        bmp_data.extend_from_slice(&0u32.to_le_bytes());
        bmp_data.extend_from_slice(&0u32.to_le_bytes());
        bmp_data.extend_from_slice(&0u32.to_le_bytes());

        bmp_data.extend_from_slice(&bgra_buf);

        let b64 = base64::engine::general_purpose::STANDARD.encode(&bmp_data);
        Some(format!("data:image/bmp;base64,{}", b64))
    }
}

#[cfg(not(target_os = "windows"))]
pub fn capture_desktop_behind_window(_window: &tauri::WebviewWindow) -> Option<String> {
    None
}

pub fn update_desktop_backdrop(app: &AppHandle, window: &tauri::WebviewWindow) {
    if !window.is_visible().unwrap_or(false) {
        if let Some(uri) = capture_desktop_behind_window(window) {
            if let Some(state) = app.try_state::<DesktopBackdropState>() {
                let mut guard = state.data_uri.lock().unwrap();
                *guard = Some(uri.clone());
            }
            use tauri::Emitter;
            let _ = window.emit("desktop-backdrop", uri);
        }
    }
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if let Some(toggle_state) = app.try_state::<WindowToggleState>() {
            let mut last_shown = toggle_state.last_shown.lock().unwrap();
            *last_shown = Some(Instant::now());
        }
        position_main_window(&window);
        update_desktop_backdrop(app, &window);
        let _ = window.show();
        let _ = window.set_focus();
        use tauri::Emitter;
        let _ = window.emit("window-shown", ());
    }
}

pub fn hide_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

#[cfg(target_os = "windows")]
#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(
        hwnd: isize,
        dw_attribute: u32,
        pv_attribute: *const std::ffi::c_void,
        cb_attribute: u32,
    ) -> i32;
}

pub fn apply_native_window_effects(window: &tauri::WebviewWindow, _theme: &config::ThemeColors) {
    #[cfg(target_os = "linux")]
    let want_blur = _theme.backdrop_blur > 0 && _theme.transparency > 0;

    #[cfg(target_os = "windows")]
    {
        // Clear any DWM backdrop/corner mask on the transparent main window so Windows 11 DWM
        // never paints a solid grey 8px box behind custom CSS border-radius.
        let _ = window_vibrancy::clear_acrylic(window);
        let _ = window_vibrancy::clear_blur(window);

        if let Ok(hwnd) = window.hwnd() {
            let raw_hwnd = hwnd.0 as isize;
            // DWMWA_WINDOW_CORNER_PREFERENCE = 33 -> DWMWCP_DONOTROUND = 1
            let corner_pref: u32 = 1;
            // DWMWA_BORDER_COLOR = 34 -> DWMWA_COLOR_NONE = 0xFFFFFFFE
            let border_none: u32 = 0xFFFFFFFE;
            // DWMWA_SYSTEMBACKDROP_TYPE = 38 -> DWMSBT_NONE = 1
            let backdrop_none: u32 = 1;
            unsafe {
                let _ = DwmSetWindowAttribute(
                    raw_hwnd,
                    33,
                    &corner_pref as *const u32 as *const std::ffi::c_void,
                    std::mem::size_of::<u32>() as u32,
                );
                let _ = DwmSetWindowAttribute(
                    raw_hwnd,
                    34,
                    &border_none as *const u32 as *const std::ffi::c_void,
                    std::mem::size_of::<u32>() as u32,
                );
                let _ = DwmSetWindowAttribute(
                    raw_hwnd,
                    38,
                    &backdrop_none as *const u32 as *const std::ffi::c_void,
                    std::mem::size_of::<u32>() as u32,
                );
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        use gtk::prelude::{GtkWindowExt, WidgetExt};
        if let Ok(gtk_win) = window.gtk_window() {
            gtk_win.set_app_paintable(true);
            if let Some(screen) = gtk_win.screen() {
                if let Some(visual) = screen.rgba_visual() {
                    gtk_win.set_visual(Some(&visual));
                }
            }
        }

        // Wayland Hyprland compositor blur rule
        if std::env::var("HYPRLAND_INSTANCE_SIGNATURE").is_ok() {
            let blur_val = want_blur;
            std::thread::spawn(move || {
                if blur_val {
                    let _ = std::process::Command::new("hyprctl")
                        .args(["keyword", "layerrule", "blur, spotsearch"])
                        .output();
                    let _ = std::process::Command::new("hyprctl")
                        .args(["keyword", "layerrule", "ignorezero, spotsearch"])
                        .output();
                } else {
                    let _ = std::process::Command::new("hyprctl")
                        .args(["keyword", "layerrule", "noblur, spotsearch"])
                        .output();
                }
            });
        }

        // X11 KDE KWin / Picom blur atom (_KDE_NET_WM_BLUR_BEHIND_REGION)
        if !is_wayland() {
            let blur_val = want_blur;
            std::thread::spawn(move || {
                if blur_val {
                    let _ = std::process::Command::new("xprop")
                        .args([
                            "-name",
                            "SpotSearch",
                            "-f",
                            "_KDE_NET_WM_BLUR_BEHIND_REGION",
                            "32c",
                            "-set",
                            "_KDE_NET_WM_BLUR_BEHIND_REGION",
                            "0",
                        ])
                        .output();
                } else {
                    let _ = std::process::Command::new("xprop")
                        .args(["-name", "SpotSearch", "-remove", "_KDE_NET_WM_BLUR_BEHIND_REGION"])
                        .output();
                }
            });
        }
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
        gtk_window.set_namespace("spotsearch");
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
            let has_settings = argv.iter().any(|arg| arg == "--settings" || arg == "-s" || arg == "settings");
            let has_show = argv.iter().any(|arg| arg == "--show");
            let has_hide = argv.iter().any(|arg| arg == "--hide");

            if has_settings {
                let app_clone = app.clone();
                tauri::async_runtime::spawn(async move {
                    commands::open_settings(app_clone).await;
                });
            } else if has_show {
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
            commands::close_settings,
            commands::open_result,
            commands::get_config,
            commands::save_config,
            commands::open_settings,
            commands::rebuild_index,
            commands::get_app_version,
            commands::check_for_updates,
            commands::apply_update,
            commands::unregister_shortcut,
            commands::register_shortcut,
            commands::set_shortcut,
            commands::apply_window_effects,
            commands::get_desktop_backdrop,
            commands::get_installed_terminals,
            commands::ask_ai,
            commands::check_agy_status,
            commands::read_file_context,
            commands::execute_system_intent,
            commands::set_window_height,
            commands::is_autostart_enabled,
            commands::set_autostart
        ])
        .setup(|app| {
            // Check if application was launched directly with --settings
            let args: Vec<String> = std::env::args().collect();
            if args.iter().any(|arg| arg == "--settings" || arg == "-s" || arg == "settings") {
                let app_handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    commands::open_settings(app_handle).await;
                });
            }

            // Manage window toggle state & desktop backdrop state
            app.manage(WindowToggleState::default());
            app.manage(DesktopBackdropState::default());

            // Load AppConfig and manage state
            let config = AppConfig::load();
            app.manage(Mutex::new(config.clone()));

            // Setup indexer state
            let indexer_instance = indexer::Indexer::new().expect("Failed to init indexer");
            let indexer_clone = indexer_instance.clone();
            let config_clone = config.clone();

            // Run initial indexing (if needed) and app pre-warming in low-priority background thread
            // with a slight initial delay so the main UI window and event loop display with zero stutter.
            let autostart_enabled = config.autostart;
            std::thread::spawn(move || {
                // Ensure autostart state matches config if configured
                if autostart_enabled {
                    let _ = commands::settings::set_os_autostart(true);
                }

                // Give the UI thread 400ms to map the window and initialize WebView2
                std::thread::sleep(Duration::from_millis(400));
                let _ = apps::get_apps();
                indexer_clone.build_index_if_needed(&config_clone);
            });

            app.manage(indexer_instance);

            // Configure main window position and native blur/transparency effects
            if let Some(window) = app.get_webview_window("main") {
                #[cfg(target_os = "linux")]
                {
                    if is_wayland() {
                        setup_wayland_grab(&window);
                    }
                }
                position_main_window(&window);
                apply_native_window_effects(&window, &config.theme);
                update_desktop_backdrop(app.handle(), &window);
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
                        let app_clone = app.clone();
                        tauri::async_runtime::spawn(async move {
                            commands::open_settings(app_clone).await;
                        });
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
                if window.label() == "settings" {
                    use tauri::Emitter;
                    let theme = {
                        let config_state = window.state::<Mutex<AppConfig>>();
                        let cfg = config_state.lock().unwrap();
                        cfg.theme.clone()
                    };
                    if let Some(main_win) = window.app_handle().get_webview_window("main") {
                        apply_native_window_effects(&main_win, &theme);
                    }
                    let _ = window.app_handle().emit("theme-changed", &theme);
                }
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
