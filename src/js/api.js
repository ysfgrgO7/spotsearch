/**
 * SpotSearch Tauri IPC API Wrapper
 */

const getTauri = () => window.__TAURI__ || {};

export const api = {
  // Search & Navigation
  search: (query) => getTauri().core?.invoke("search", { query }),
  openResult: (result) => getTauri().core?.invoke("open_result", { result }),
  hideWindow: () => getTauri().core?.invoke("hide_window"),
  setWindowHeight: (height) => getTauri().core?.invoke("set_window_height", { height }),

  // AI Assistant
  askAi: (query) => getTauri().core?.invoke("ask_ai", { query }),
  checkAgyStatus: () => getTauri().core?.invoke("check_agy_status"),
  readFileContext: (path) => getTauri().core?.invoke("read_file_context", { path }),
  executeSystemIntent: (action) => getTauri().core?.invoke("execute_system_intent", { action }),

  // Settings & Configuration
  getConfig: () => getTauri().core?.invoke("get_config"),
  saveConfig: (newConfig) => getTauri().core?.invoke("save_config", { newConfig }),
  rebuildIndex: () => getTauri().core?.invoke("rebuild_index"),
  openSettings: () => getTauri().core?.invoke("open_settings"),
  closeSettings: () => getTauri().core?.invoke("close_settings"),
  applyWindowEffects: (theme) => getTauri().core?.invoke("apply_window_effects", { theme }),
  getDesktopBackdrop: () => getTauri().core?.invoke("get_desktop_backdrop"),
  registerShortcut: () => getTauri().core?.invoke("register_shortcut"),
  unregisterShortcut: () => getTauri().core?.invoke("unregister_shortcut"),
  setShortcut: (shortcut, enabled) => getTauri().core?.invoke("set_shortcut", { shortcut, enabled }),
  getInstalledTerminals: () => getTauri().core?.invoke("get_installed_terminals"),
  isAutostartEnabled: () => getTauri().core?.invoke("is_autostart_enabled"),
  setAutostart: (enabled) => getTauri().core?.invoke("set_autostart", { enabled }),

  // Updates
  getAppVersion: () => getTauri().core?.invoke("get_app_version"),
  checkForUpdates: () => getTauri().core?.invoke("check_for_updates"),
  applyUpdate: () => getTauri().core?.invoke("apply_update"),

  // Event Subscriptions & Emits
  listen: (event, handler) => getTauri().event?.listen(event, handler),
  emit: (event, payload) => getTauri().event?.emit(event, payload),
};
