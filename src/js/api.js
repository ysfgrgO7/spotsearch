/**
 * SpotSearch Tauri IPC API Wrapper
 */

const getTauri = () => window.__TAURI__ || {};

export const api = {
  // Search & Navigation
  search: (query) => getTauri().core?.invoke("search", { query }),
  openResult: (result) => getTauri().core?.invoke("open_result", { result }),
  hideWindow: () => getTauri().core?.invoke("hide_window"),

  // AI Assistant
  askAi: (query) => getTauri().core?.invoke("ask_ai", { query }),
  checkAgyStatus: () => getTauri().core?.invoke("check_agy_status"),
  readFileContext: (path) => getTauri().core?.invoke("read_file_context", { path }),
  executeSystemIntent: (action) => getTauri().core?.invoke("execute_system_intent", { action }),

  // Settings & Configuration
  getConfig: () => getTauri().core?.invoke("get_config"),
  saveConfig: (newConfig) => getTauri().core?.invoke("save_config", { newConfig }),
  openSettings: () => getTauri().core?.invoke("open_settings"),
  registerShortcut: () => getTauri().core?.invoke("register_shortcut"),
  unregisterShortcut: () => getTauri().core?.invoke("unregister_shortcut"),
  getInstalledTerminals: () => getTauri().core?.invoke("get_installed_terminals"),

  // Updates
  checkForUpdates: () => getTauri().core?.invoke("check_for_updates"),
  applyUpdate: () => getTauri().core?.invoke("apply_update"),

  // Event Subscriptions & Emits
  listen: (event, handler) => getTauri().event?.listen(event, handler),
  emit: (event, payload) => getTauri().event?.emit(event, payload),
};
