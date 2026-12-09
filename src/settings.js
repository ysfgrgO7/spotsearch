import { api } from "./js/api.js";

const DEFAULT_THEME = {
  bg_color: "#181a24",
  text_color: "#f8fafc",
  text_dim: "#94a3b8",
  accent_bg: "rgba(99, 102, 241, 0.16)",
  accent_bar: "#6366f1",
  glow_color: "rgba(99, 102, 241, 0.25)",
  border_radius: 14,
  backdrop_blur: 20,
  transparency: 15,
};

const THEME_PRESETS = {
  fluent: {
    bg_color: "#181a24",
    text_color: "#f8fafc",
    text_dim: "#94a3b8",
    accent_bar: "#6366f1",
    border_radius: 14,
    backdrop_blur: 20,
    transparency: 18,
  },
  obsidian: {
    bg_color: "#111115",
    text_color: "#f4f4f5",
    text_dim: "#a1a1aa",
    accent_bar: "#8b5cf6",
    border_radius: 12,
    backdrop_blur: 0,
    transparency: 0,
  },
  nord: {
    bg_color: "#2e3440",
    text_color: "#eceff4",
    text_dim: "#d8dee9",
    accent_bar: "#88c0d0",
    border_radius: 12,
    backdrop_blur: 18,
    transparency: 18,
  },
  catppuccin: {
    bg_color: "#1e1e2e",
    text_color: "#cdd6f4",
    text_dim: "#a6adc8",
    accent_bar: "#cba6f7",
    border_radius: 16,
    backdrop_blur: 20,
    transparency: 16,
  },
  emerald: {
    bg_color: "#111c1a",
    text_color: "#ecfdf5",
    text_dim: "#94a3b8",
    accent_bar: "#10b981",
    border_radius: 14,
    backdrop_blur: 18,
    transparency: 20,
  },
  ocean: {
    bg_color: "#0f172a",
    text_color: "#f8fafc",
    text_dim: "#94a3b8",
    accent_bar: "#0ea5e9",
    border_radius: 14,
    backdrop_blur: 24,
    transparency: 22,
  },
};

let currentConfig = {
  theme: { ...DEFAULT_THEME },
  search_paths: [],
  excluded_dirs: [],
  excluded_extensions: [],
  max_depth: 7,
  hide_on_blur: true,
  enable_shortcut: false,
  shortcut: "Alt+Shift+Space",
  web_browser: "default",
  web_search_template: "https://www.google.com/search?q={query}",
  terminal: "default",
  terminal_apps: [],
  enable_ai_indexing: true,
  autostart: false,
};

let savedConfigSnapshot = null;
let emitThemeFrame = null;

// UI Elements
const tabs = document.querySelectorAll(".tab-btn");
const tabContents = document.querySelectorAll(".tab-content");
const depthInput = document.getElementById("depth-input");
const depthVal = document.getElementById("depth-val");
const autostartInput = document.getElementById("autostart-input");
const hideOnBlurInput = document.getElementById("hide-on-blur-input");
const enableShortcutInput = document.getElementById("enable-shortcut-input");
const enableAiIndexingInput = document.getElementById("enable-ai-indexing-input");
const shortcutInputContainer = document.getElementById("shortcut-input-container");
const shortcutInput = document.getElementById("shortcut-input");
const resetShortcutBtn = document.getElementById("reset-shortcut-btn");
const webBrowserInput = document.getElementById("web-browser-input");
const webSearchTemplateInput = document.getElementById("web-search-template-input");
const terminalSelect = document.getElementById("terminal-select");
const terminalAppsInput = document.getElementById("terminal-apps-input");
const pathsList = document.getElementById("paths-list");
const newPathInput = document.getElementById("new-path-input");
const addPathBtn = document.getElementById("add-path-btn");
const rebuildIndexBtn = document.getElementById("rebuild-index-btn");
const excludedDirsContainer = document.getElementById("excluded-dirs-container");
const excludedDirsCount = document.getElementById("excluded-dirs-count");
const newDirInput = document.getElementById("new-dir-input");
const addDirBtn = document.getElementById("add-dir-btn");
const excludedExtsContainer = document.getElementById("excluded-exts-container");
const excludedExtsCount = document.getElementById("excluded-exts-count");
const newExtInput = document.getElementById("new-ext-input");
const addExtBtn = document.getElementById("add-ext-btn");
const saveBtn = document.getElementById("save-btn");
const cancelBtn = document.getElementById("cancel-btn");
const statusMsg = document.getElementById("status-msg");

// Appearance Controls
const bgPicker = document.getElementById("color-bg");
const bgHexInput = document.getElementById("color-bg-hex");
const textPicker = document.getElementById("color-text");
const textHexInput = document.getElementById("color-text-hex");
const dimPicker = document.getElementById("color-dim");
const dimHexInput = document.getElementById("color-dim-hex");
const accentPicker = document.getElementById("color-accent");
const accentHexInput = document.getElementById("color-accent-hex");
const transparencyInput = document.getElementById("transparency-input");
const transparencyVal = document.getElementById("transparency-val");
const radiusInput = document.getElementById("radius-input");
const radiusVal = document.getElementById("radius-val");
const blurInput = document.getElementById("blur-input");
const blurVal = document.getElementById("blur-val");
const resetThemeBtn = document.getElementById("reset-theme-btn");
const presetChips = document.querySelectorAll(".preset-chip");

// Updates UI Elements
const currentVersionDisplay = document.getElementById("current-version-display");
const latestVersionDisplay = document.getElementById("latest-version-display");
const updateMessage = document.getElementById("update-message");
const checkUpdatesBtn = document.getElementById("check-updates-btn");
const applyUpdateBtn = document.getElementById("apply-update-btn");

window.addEventListener("DOMContentLoaded", async () => {
  setupTabs();
  setupEventListeners();
  await loadConfig();
  loadInstalledTerminals();
  loadAppVersion();
});

async function loadAppVersion() {
  try {
    const version = await api.getAppVersion();
    if (version && currentVersionDisplay) {
      currentVersionDisplay.textContent = version;
    }
  } catch (error) {
    console.error("Failed to get version:", error);
  }
}

async function loadInstalledTerminals() {
  try {
    const installedTerms = await api.getInstalledTerminals();
    terminalSelect.innerHTML = "";

    const currentTerm = currentConfig.terminal || "default";
    let matched = false;

    (installedTerms || ["default"]).forEach((term) => {
      const option = document.createElement("option");
      option.value = term;
      option.textContent = term === "default" ? "default (auto-detect)" : term;
      if (term === currentTerm) {
        option.selected = true;
        matched = true;
      }
      terminalSelect.appendChild(option);
    });

    if (!matched && currentTerm && currentTerm !== "default") {
      const customOption = document.createElement("option");
      customOption.value = currentTerm;
      customOption.textContent = `${currentTerm} (custom)`;
      customOption.selected = true;
      terminalSelect.appendChild(customOption);
    }
  } catch (e) {
    console.error("Failed to load installed terminals:", e);
  }
}

function setupTabs() {
  tabs.forEach((tab) => {
    tab.addEventListener("click", () => {
      tabs.forEach((t) => t.classList.remove("active"));
      tabContents.forEach((c) => c.classList.remove("active"));

      tab.classList.add("active");
      const activeTabId = tab.dataset.tab;
      const panel = document.getElementById(activeTabId);
      if (panel) panel.classList.add("active");

      if (activeTabId === "ai") {
        checkAgyStatus();
      }
    });
  });
}

async function checkAgyStatus() {
  const iconEl = document.getElementById("agy-status-icon");
  const textEl = document.getElementById("agy-status-text");
  const hintEl = document.getElementById("agy-status-hint");
  if (!iconEl || !textEl || !hintEl) return;

  iconEl.innerHTML =
    '<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="var(--text-muted)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="spin-anim"><path d="M21 12a9 9 0 1 1-6.219-8.56"></path></svg>';
  textEl.textContent = "Checking Antigravity CLI...";
  textEl.style.color = "var(--text-primary)";
  hintEl.textContent = "";

  try {
    const isInstalled = await api.checkAgyStatus();
    if (isInstalled) {
      iconEl.innerHTML =
        '<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="#10b981" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 11.08V12a10 10 0 1 1-5.93-9.14"></path><polyline points="22 4 12 14.01 9 11.01"></polyline></svg>';
      textEl.textContent = "Installed and Ready";
      textEl.style.color = "#10b981";
      hintEl.textContent = "Use '> your prompt' in SpotSearch to query Antigravity AI.";
    } else {
      iconEl.innerHTML =
        '<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="#f59e0b" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"></circle><line x1="12" y1="8" x2="12" y2="12"></line><line x1="12" y1="16" x2="12.01" y2="16"></line></svg>';
      textEl.textContent = "CLI Not Detected in PATH";
      textEl.style.color = "#f59e0b";
      hintEl.textContent = "Install 'agy' CLI to enable '>' generative AI queries.";
    }
  } catch (_) {
    textEl.textContent = "Unable to check CLI status";
    textEl.style.color = "var(--danger)";
  }
}

async function loadConfig() {
  try {
    const cfg = await api.getConfig();
    if (cfg) {
      currentConfig = cfg;
      savedConfigSnapshot = JSON.parse(JSON.stringify(cfg));
    }

    depthInput.value = currentConfig.max_depth ?? 7;
    depthVal.textContent = currentConfig.max_depth ?? 7;
    if (autostartInput) {
      autostartInput.checked = !!currentConfig.autostart;
    }
    hideOnBlurInput.checked = currentConfig.hide_on_blur !== false;
    enableShortcutInput.checked = !!currentConfig.enable_shortcut;
    if (enableAiIndexingInput) {
      enableAiIndexingInput.checked = currentConfig.enable_ai_indexing !== false;
    }

    updateShortcutContainerState();
    shortcutInput.value = currentConfig.shortcut || "Alt+Shift+Space";
    webBrowserInput.value = currentConfig.web_browser || "default";
    webSearchTemplateInput.value =
      currentConfig.web_search_template || "https://www.google.com/search?q={query}";
    terminalAppsInput.value = (currentConfig.terminal_apps || []).join(", ");

    if (!currentConfig.theme) {
      currentConfig.theme = { ...DEFAULT_THEME };
    }
    syncAppearanceInputs(currentConfig.theme);
    applyThemePreview(currentConfig.theme, false);

    renderPaths();
    renderExcludedDirs();
    renderExcludedExts();
  } catch (error) {
    showStatus("Failed to load settings: " + error, "error");
  }
}

function formatKeyDisplayName(part) {
  const map = {
    Control: "Ctrl",
    Ctrl: "Ctrl",
    Alt: "Alt",
    Shift: "Shift",
    Super: "Super",
    Space: "Space",
    Backquote: "`",
    Minus: "-",
    Equal: "=",
    BracketLeft: "[",
    BracketRight: "]",
    Backslash: "\\",
    Semicolon: ";",
    Quote: "'",
    Comma: ",",
    Period: ".",
    Slash: "/",
    ArrowUp: "↑",
    ArrowDown: "↓",
    ArrowLeft: "←",
    ArrowRight: "→",
  };
  return map[part] || part;
}

function physicalCodeToTauriKey(code, key) {
  if (!code) return null;
  if (code.startsWith("Key") && code.length === 4) {
    return code.slice(3).toUpperCase();
  }
  if (code.startsWith("Digit") && code.length === 6) {
    return code.slice(5);
  }
  if (/^F([1-9]|1[0-2])$/.test(code)) {
    return code;
  }
  const codeMap = {
    Space: "Space",
    Tab: "Tab",
    Enter: "Enter",
    Backspace: "Backspace",
    Delete: "Delete",
    Insert: "Insert",
    Home: "Home",
    End: "End",
    PageUp: "PageUp",
    PageDown: "PageDown",
    ArrowUp: "Up",
    ArrowDown: "Down",
    ArrowLeft: "Left",
    ArrowRight: "Right",
    Backquote: "Backquote",
    Minus: "Minus",
    Equal: "Equal",
    BracketLeft: "BracketLeft",
    BracketRight: "BracketRight",
    Backslash: "Backslash",
    Semicolon: "Semicolon",
    Quote: "Quote",
    Comma: "Comma",
    Period: "Period",
    Slash: "Slash",
  };
  if (codeMap[code]) return codeMap[code];
  if (key && key.length === 1 && /[a-zA-Z0-9]/.test(key)) {
    return key.toUpperCase();
  }
  return null;
}

function renderShortcutKeycaps(shortcutStr, liveMods = null, isRecording = false) {
  const keycapsEl = document.getElementById("shortcut-keycaps");
  const hintEl = document.getElementById("shortcut-action-hint");
  const presetBtns = document.querySelectorAll(".keybind-preset-btn");
  if (!keycapsEl) return;

  keycapsEl.innerHTML = "";

  if (isRecording) {
    if (liveMods && liveMods.length > 0) {
      liveMods.forEach((mod, idx) => {
        const kbd = document.createElement("span");
        kbd.className = "keycap active-hold";
        kbd.textContent = formatKeyDisplayName(mod);
        keycapsEl.appendChild(kbd);

        const plus = document.createElement("span");
        plus.className = "keycap-plus";
        plus.textContent = "+";
        keycapsEl.appendChild(plus);
      });
      const prompt = document.createElement("span");
      prompt.className = "keycap-placeholder";
      prompt.textContent = "Press key...";
      keycapsEl.appendChild(prompt);
    } else {
      const prompt = document.createElement("span");
      prompt.className = "keycap-placeholder";
      prompt.textContent = "Hold Ctrl / Alt / Shift + press any key...";
      keycapsEl.appendChild(prompt);
    }
    if (hintEl) hintEl.textContent = "Esc to cancel";
    return;
  }

  const parts = (shortcutStr || "Alt+Shift+Space").split("+").filter(Boolean);
  parts.forEach((part, idx) => {
    const kbd = document.createElement("span");
    kbd.className = "keycap";
    kbd.textContent = formatKeyDisplayName(part);
    keycapsEl.appendChild(kbd);

    if (idx < parts.length - 1) {
      const plus = document.createElement("span");
      plus.className = "keycap-plus";
      plus.textContent = "+";
      keycapsEl.appendChild(plus);
    }
  });

  if (hintEl) hintEl.textContent = "Click to change";

  presetBtns.forEach((btn) => {
    if (btn.dataset.shortcut?.toLowerCase() === (shortcutStr || "").toLowerCase()) {
      btn.classList.add("selected");
    } else {
      btn.classList.remove("selected");
    }
  });
}

function setShortcutStatusBadge(state, text) {
  const badge = document.getElementById("shortcut-status-badge");
  if (!badge) return;
  badge.className = `keybind-status-badge ${state}`;
  badge.textContent = text;
}

function updateShortcutContainerState() {
  if (!shortcutInputContainer) return;
  const enabled = enableShortcutInput.checked;
  shortcutInputContainer.style.opacity = enabled ? "1" : "0.75";
  setShortcutStatusBadge(enabled ? "active" : "disabled", enabled ? "Active" : "Disabled");
  renderShortcutKeycaps(currentConfig.shortcut || "Alt+Shift+Space");
}

async function applyAndVerifyShortcut(shortcutStr, enabled) {
  currentConfig.shortcut = shortcutStr;
  currentConfig.enable_shortcut = enabled;
  shortcutInput.value = shortcutStr;
  enableShortcutInput.checked = enabled;
  renderShortcutKeycaps(shortcutStr);

  try {
    await api.setShortcut(shortcutStr, enabled);
    if (savedConfigSnapshot) {
      savedConfigSnapshot.shortcut = shortcutStr;
      savedConfigSnapshot.enable_shortcut = enabled;
    }
    setShortcutStatusBadge(enabled ? "active" : "disabled", enabled ? "Active" : "Disabled");
    showStatus(
      enabled
        ? `Global shortcut set to ${shortcutStr.replace(/\+/g, " + ")}`
        : "Global shortcut disabled",
      "success"
    );
  } catch (err) {
    setShortcutStatusBadge("conflict", "Conflict");
    showStatus(String(err), "error");
  }
}

function syncAppearanceInputs(theme) {
  const bgHex = toValidHex(theme.bg_color, DEFAULT_THEME.bg_color);
  bgPicker.value = bgHex;
  bgHexInput.value = bgHex;

  const textHex = toValidHex(theme.text_color, DEFAULT_THEME.text_color);
  textPicker.value = textHex;
  textHexInput.value = textHex;

  const dimHex = toValidHex(theme.text_dim, DEFAULT_THEME.text_dim);
  dimPicker.value = dimHex;
  dimHexInput.value = dimHex;

  const accentHex = toValidHex(theme.accent_bar, DEFAULT_THEME.accent_bar);
  accentPicker.value = accentHex;
  accentHexInput.value = accentHex;

  const radius = theme.border_radius !== undefined ? theme.border_radius : 14;
  radiusInput.value = radius;
  radiusVal.textContent = `${radius}px`;

  const blur = theme.backdrop_blur !== undefined ? theme.backdrop_blur : 20;
  blurInput.value = blur;
  blurVal.textContent = `${blur}px`;

  const transparency =
    theme.transparency !== undefined
      ? theme.transparency
      : blur > 0
      ? 15
      : 0;
  theme.transparency = transparency;
  if (transparencyInput) transparencyInput.value = transparency;
  if (transparencyVal) transparencyVal.textContent = `${transparency}%`;
}

function renderPaths() {
  pathsList.innerHTML = "";
  if (!currentConfig.search_paths || currentConfig.search_paths.length === 0) {
    pathsList.innerHTML = `<div style="padding: 16px; text-align: center; color: var(--text-muted); font-size: 12.5px;">No search directories configured.</div>`;
    return;
  }

  currentConfig.search_paths.forEach((path, index) => {
    const item = document.createElement("div");
    item.className = "path-item";

    const pathText = document.createElement("span");
    pathText.className = "path-text";
    pathText.textContent = path;
    pathText.title = path;
    item.appendChild(pathText);

    const deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete-btn";
    deleteBtn.title = "Remove directory";
    deleteBtn.innerHTML = `<svg xmlns="http://www.w3.org/2000/svg" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="3 6 5 6 21 6"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/></svg>`;
    deleteBtn.addEventListener("click", () => {
      currentConfig.search_paths.splice(index, 1);
      renderPaths();
    });
    item.appendChild(deleteBtn);

    pathsList.appendChild(item);
  });
}

function renderExcludedDirs() {
  excludedDirsContainer.innerHTML = "";
  const list = currentConfig.excluded_dirs || [];
  if (excludedDirsCount) excludedDirsCount.textContent = list.length;

  list.forEach((dir, index) => {
    const tag = document.createElement("div");
    tag.className = "tag";
    tag.textContent = dir;

    const remove = document.createElement("span");
    remove.className = "tag-remove";
    remove.innerHTML = "&times;";
    remove.addEventListener("click", () => {
      currentConfig.excluded_dirs.splice(index, 1);
      renderExcludedDirs();
    });
    tag.appendChild(remove);

    excludedDirsContainer.appendChild(tag);
  });
}

function renderExcludedExts() {
  excludedExtsContainer.innerHTML = "";
  const list = currentConfig.excluded_extensions || [];
  if (excludedExtsCount) excludedExtsCount.textContent = list.length;

  list.forEach((ext, index) => {
    const tag = document.createElement("div");
    tag.className = "tag";
    tag.textContent = `.${ext}`;

    const remove = document.createElement("span");
    remove.className = "tag-remove";
    remove.innerHTML = "&times;";
    remove.addEventListener("click", () => {
      currentConfig.excluded_extensions.splice(index, 1);
      renderExcludedExts();
    });
    tag.appendChild(remove);

    excludedExtsContainer.appendChild(tag);
  });
}

function toValidHex(color, fallback = "#181a24") {
  if (!color || typeof color !== "string") return fallback;
  color = color.trim();
  if (/^#[0-9a-fA-F]{6}$/.test(color)) return color.toLowerCase();
  if (/^#[0-9a-fA-F]{3}$/.test(color)) {
    return (
      "#" +
      color[1] +
      color[1] +
      color[2] +
      color[2] +
      color[3] +
      color[3]
    ).toLowerCase();
  }
  const match = color.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)/);
  if (match) {
    const r = Math.min(255, parseInt(match[1], 10)).toString(16).padStart(2, "0");
    const g = Math.min(255, parseInt(match[2], 10)).toString(16).padStart(2, "0");
    const b = Math.min(255, parseInt(match[3], 10)).toString(16).padStart(2, "0");
    return `#${r}${g}${b}`;
  }
  return fallback;
}

function hexToRgba(hex, alpha) {
  hex = toValidHex(hex).replace("#", "");
  const r = parseInt(hex.substring(0, 2), 16);
  const g = parseInt(hex.substring(2, 4), 16);
  const b = parseInt(hex.substring(4, 6), 16);
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

function mixHex(hex1, hex2, weight1 = 0.5) {
  const h1 = toValidHex(hex1).replace("#", "");
  const h2 = toValidHex(hex2).replace("#", "");
  const w1 = Math.max(0, Math.min(1, weight1));
  const w2 = 1 - w1;
  const r = Math.round(parseInt(h1.substring(0, 2), 16) * w1 + parseInt(h2.substring(0, 2), 16) * w2);
  const g = Math.round(parseInt(h1.substring(2, 4), 16) * w1 + parseInt(h2.substring(2, 4), 16) * w2);
  const b = Math.round(parseInt(h1.substring(4, 6), 16) * w1 + parseInt(h2.substring(4, 6), 16) * w2);
  return `#${r.toString(16).padStart(2, "0")}${g.toString(16).padStart(2, "0")}${b.toString(16).padStart(2, "0")}`;
}

// Updates the entire Settings window colorscheme, the 1:1 Live Preview box, AND throttles IPC emission to the main window
function applyThemePreview(colors, broadcastToMain = true) {
  if (!colors) return;
  const root = document.documentElement;

  const bgHex = toValidHex(colors.bg_color, DEFAULT_THEME.bg_color);
  const textHex = toValidHex(colors.text_color, DEFAULT_THEME.text_color);
  const dimHex = toValidHex(colors.text_dim, DEFAULT_THEME.text_dim);
  const accentHex = toValidHex(colors.accent_bar, DEFAULT_THEME.accent_bar);
  const radius = colors.border_radius !== undefined ? Number(colors.border_radius) : 14;
  const blur = colors.backdrop_blur !== undefined ? Number(colors.backdrop_blur) : 20;
  const transparency =
    colors.transparency !== undefined
      ? Number(colors.transparency)
      : blur > 0
      ? 15
      : 0;

  colors.transparency = transparency;
  colors.accent_bg = hexToRgba(accentHex, 0.16);
  colors.glow_color = hexToRgba(accentHex, 0.25);

  const linearOpacity = Math.max(0.08, Math.min(1.0, (100 - transparency) / 100));
  const alpha = Math.pow(linearOpacity, 1.45);
  const previewBg = hexToRgba(bgHex, Number(alpha.toFixed(3)));

  // Update Live Preview variables
  root.style.setProperty("--preview-bg", previewBg);
  root.style.setProperty("--preview-text", textHex);
  root.style.setProperty("--preview-dim", dimHex);
  root.style.setProperty("--preview-accent", accentHex);
  root.style.setProperty("--preview-accent-bg", colors.accent_bg);
  root.style.setProperty("--preview-glow", colors.glow_color);
  root.style.setProperty("--preview-radius", `${radius}px`);
  root.style.setProperty("--preview-radius-inner", `${Math.max(4, Math.round(radius * 0.65))}px`);
  root.style.setProperty("--preview-blur", `${blur}px`);

  // Harmonize the entire Settings app UI with the selected colorscheme
  const sidebarHex = mixHex(bgHex, "#000000", 0.72);
  const panelHex = bgHex;
  const cardHex = mixHex(bgHex, textHex, 0.93);
  const inputHex = mixHex(bgHex, "#000000", 0.82);
  const uiRadius = Math.max(4, Math.min(18, Math.round(radius * 0.75)));
  const uiRadiusLg = Math.max(6, Math.min(22, radius));

  root.style.setProperty("--bg-dark", sidebarHex);
  root.style.setProperty("--bg-sidebar", sidebarHex);
  root.style.setProperty("--bg-panel", panelHex);
  root.style.setProperty("--bg-card", cardHex);
  root.style.setProperty("--bg-input", inputHex);
  root.style.setProperty("--text-primary", textHex);
  root.style.setProperty("--text-muted", dimHex);
  root.style.setProperty("--accent", accentHex);
  root.style.setProperty("--accent-light", colors.accent_bg);
  root.style.setProperty("--border-color", hexToRgba(textHex, 0.11));
  root.style.setProperty("--border-focus", hexToRgba(accentHex, 0.55));
  root.style.setProperty("--scrollbar-thumb", hexToRgba(dimHex, 0.28));
  root.style.setProperty("--radius", `${uiRadius}px`);
  root.style.setProperty("--radius-lg", `${uiRadiusLg}px`);

  if (broadcastToMain) {
    if (emitThemeFrame) cancelAnimationFrame(emitThemeFrame);
    emitThemeFrame = requestAnimationFrame(() => {
      api.emit("theme-changed", colors);
      api.applyWindowEffects(colors)?.catch?.(() => {});
      emitThemeFrame = null;
    });
  }
}

let statusTimeout = null;
function showStatus(msg, type = "success") {
  if (!statusMsg) return;
  statusMsg.textContent = msg;
  statusMsg.className = "status-msg " + type;
  if (statusTimeout) clearTimeout(statusTimeout);
  statusTimeout = setTimeout(() => {
    statusMsg.className = "status-msg";
  }, 4000);
}

function setupEventListeners() {
  // Ctrl+S shortcut to save settings from anywhere in Settings window
  document.addEventListener("keydown", (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
      e.preventDefault();
      saveBtn.click();
    }
  });

  depthInput.addEventListener("input", (e) => {
    depthVal.textContent = e.target.value;
    currentConfig.max_depth = parseInt(e.target.value, 10);
  });

  if (transparencyInput) {
    transparencyInput.addEventListener("input", (e) => {
      const val = parseInt(e.target.value, 10);
      if (transparencyVal) transparencyVal.textContent = `${val}%`;
      if (!currentConfig.theme) currentConfig.theme = { ...DEFAULT_THEME };
      currentConfig.theme.transparency = val;
      applyThemePreview(currentConfig.theme, true);
    });
  }

  radiusInput.addEventListener("input", (e) => {
    const val = parseInt(e.target.value, 10);
    radiusVal.textContent = `${val}px`;
    if (!currentConfig.theme) currentConfig.theme = { ...DEFAULT_THEME };
    currentConfig.theme.border_radius = val;
    applyThemePreview(currentConfig.theme, true);
  });

  blurInput.addEventListener("input", (e) => {
    const val = parseInt(e.target.value, 10);
    blurVal.textContent = `${val}px`;
    if (!currentConfig.theme) currentConfig.theme = { ...DEFAULT_THEME };
    currentConfig.theme.backdrop_blur = val;
    // If user enables blur while window is 0% transparent (solid opaque), bump transparency to 20% so blur is visible
    if (val > 0 && (!currentConfig.theme.transparency || currentConfig.theme.transparency === 0)) {
      currentConfig.theme.transparency = 20;
      if (transparencyInput) transparencyInput.value = 20;
      if (transparencyVal) transparencyVal.textContent = "20%";
    }
    applyThemePreview(currentConfig.theme, true);
  });

  if (autostartInput) {
    autostartInput.addEventListener("change", async (e) => {
      const enabled = e.target.checked;
      currentConfig.autostart = enabled;
      try {
        await api.setAutostart(enabled);
        showStatus(enabled ? "Autostart enabled" : "Autostart disabled", "success");
      } catch (err) {
        console.error("Failed to set autostart:", err);
        showStatus("Autostart setting error: " + err, "error");
      }
    });
  }

  hideOnBlurInput.addEventListener("change", (e) => {
    currentConfig.hide_on_blur = e.target.checked;
  });

  enableShortcutInput.addEventListener("change", async (e) => {
    await applyAndVerifyShortcut(
      currentConfig.shortcut || "Alt+Shift+Space",
      e.target.checked
    );
  });

  if (enableAiIndexingInput) {
    enableAiIndexingInput.addEventListener("change", (e) => {
      currentConfig.enable_ai_indexing = e.target.checked;
    });
  }

  // Real Local AI Model Verification
  const simInstallBtn = document.getElementById("sim-install-btn");
  const termPreviewContainer = document.getElementById("term-preview-container");
  const closeTermBtn = document.getElementById("close-term-btn");
  const termOutput = document.getElementById("term-output");
  const aiWorkerStatus = document.getElementById("ai-worker-status");
  const recheckAgyBtn = document.getElementById("recheck-agy-btn");

  if (recheckAgyBtn) {
    recheckAgyBtn.addEventListener("click", () => {
      checkAgyStatus();
    });
  }

  if (simInstallBtn && termPreviewContainer && closeTermBtn && termOutput) {
    closeTermBtn.addEventListener("click", () => {
      termPreviewContainer.style.display = "none";
    });

    simInstallBtn.addEventListener("click", () => {
      termPreviewContainer.style.display = "block";
      termOutput.innerHTML = "";
      simInstallBtn.disabled = true;
      if (aiWorkerStatus) aiWorkerStatus.textContent = "Verifying local embedding worker...";

      const logLine = (msg, color = "#cbd5e1") => {
        const div = document.createElement("div");
        div.style.color = color;
        div.textContent = msg;
        termOutput.appendChild(div);
        termOutput.scrollTop = termOutput.scrollHeight;
      };

      logLine("[spotsearch-ai] Spawning local WebWorker (ai-worker.bundle.js)...");

      try {
        const worker = new Worker(new URL("./js/ai-worker.bundle.js", import.meta.url), {
          type: "module",
        });

        worker.addEventListener("message", (event) => {
          const { type } = event.data;
          if (type === "progress") {
            const d = event.data.data;
            if (d && d.file) {
              logLine(
                `[spotsearch-ai] Model asset ${d.file}: ${d.status} ${
                  d.progress !== undefined ? `(${Math.round(d.progress)}%)` : ""
                }`,
                "#38bdf8"
              );
            }
          } else if (type === "embed-complete") {
            logLine(
              "[spotsearch-ai] SUCCESS: ONNX embedding pipeline verified and ready!",
              "#10b981"
            );
            if (aiWorkerStatus) aiWorkerStatus.textContent = "Verified & active";
            simInstallBtn.disabled = false;
            worker.terminate();
          } else if (type === "error") {
            logLine(`[spotsearch-ai] Error: ${event.data.error}`, "#ef4444");
            if (aiWorkerStatus) aiWorkerStatus.textContent = "Verification failed";
            simInstallBtn.disabled = false;
            worker.terminate();
          }
        });

        worker.postMessage({
          type: "embed",
          payload: {
            query: "settings",
            results: [{ name: "SpotSearch Settings", subtitle: "System preferences" }],
          },
        });
      } catch (err) {
        logLine(`[spotsearch-ai] Worker error: ${err}`, "#ef4444");
        simInstallBtn.disabled = false;
      }
    });
  }

  // Interactive Keycap Shortcut Recorder
  let isRecordingShortcut = false;
  const recorderBox = document.getElementById("shortcut-recorder-box");
  const recordBtn = document.getElementById("record-shortcut-btn");
  const presetBtns = document.querySelectorAll(".keybind-preset-btn");

  async function startRecordingShortcut() {
    if (isRecordingShortcut) return;
    isRecordingShortcut = true;
    await api.unregisterShortcut();
    if (recorderBox) {
      recorderBox.classList.add("recording");
      recorderBox.focus();
    }
    if (recordBtn) recordBtn.textContent = "Cancel";
    setShortcutStatusBadge("recording", "Listening...");
    renderShortcutKeycaps(null, [], true);
  }

  async function stopRecordingShortcut(restoreExisting = true) {
    if (!isRecordingShortcut) return;
    isRecordingShortcut = false;
    if (recorderBox) recorderBox.classList.remove("recording");
    if (recordBtn) recordBtn.textContent = "Record";
    if (restoreExisting) {
      await api.registerShortcut().catch(() => {});
      updateShortcutContainerState();
    }
  }

  if (recorderBox) {
    recorderBox.addEventListener("click", () => {
      startRecordingShortcut();
    });

    recorderBox.addEventListener("blur", () => {
      if (isRecordingShortcut) {
        stopRecordingShortcut(true);
      }
    });

    recorderBox.addEventListener("keyup", (e) => {
      if (!isRecordingShortcut) return;
      const mods = [];
      if (e.ctrlKey) mods.push("Control");
      if (e.altKey) mods.push("Alt");
      if (e.shiftKey) mods.push("Shift");
      renderShortcutKeycaps(null, mods, true);
    });

    recorderBox.addEventListener("keydown", async (e) => {
      if (!isRecordingShortcut) return;
      e.preventDefault();
      e.stopPropagation();

      if (e.key === "Escape") {
        await stopRecordingShortcut(true);
        return;
      }

      if (e.metaKey || e.key === "Meta" || e.key === "Super" || e.key === "OS") {
        showStatus("Windows/Super key shortcuts are reserved by the OS.", "error");
        await stopRecordingShortcut(true);
        return;
      }

      const mods = [];
      if (e.ctrlKey) mods.push("Control");
      if (e.altKey) mods.push("Alt");
      if (e.shiftKey) mods.push("Shift");

      // Live preview of held modifier keys
      if (["Control", "Shift", "Alt", "Meta", "Super", "OS"].includes(e.key)) {
        renderShortcutKeycaps(null, mods, true);
        return;
      }

      if (mods.length === 0) {
        showStatus("Hold at least one modifier key (Ctrl, Alt, or Shift) + a key.", "error");
        return;
      }

      const mainKey = physicalCodeToTauriKey(e.code, e.key);
      if (!mainKey) {
        showStatus("Unsupported key. Try a letter, number, Space, or Function key.", "error");
        return;
      }

      const shortcutStr = [...mods, mainKey].join("+");
      await stopRecordingShortcut(false);
      await applyAndVerifyShortcut(shortcutStr, true);
    });
  }

  if (recordBtn) {
    recordBtn.addEventListener("mousedown", (e) => {
      // Prevent blur on recorderBox from racing with button click
      e.preventDefault();
    });
    recordBtn.addEventListener("click", async () => {
      if (isRecordingShortcut) {
        await stopRecordingShortcut(true);
      } else {
        await startRecordingShortcut();
      }
    });
  }

  presetBtns.forEach((btn) => {
    btn.addEventListener("click", async () => {
      const presetShortcut = btn.dataset.shortcut;
      if (presetShortcut) {
        await stopRecordingShortcut(false);
        await applyAndVerifyShortcut(presetShortcut, true);
      }
    });
  });

  resetShortcutBtn.addEventListener("click", async () => {
    await stopRecordingShortcut(false);
    await applyAndVerifyShortcut("Alt+Shift+Space", currentConfig.enable_shortcut !== false);
  });

  webBrowserInput.addEventListener("input", (e) => {
    currentConfig.web_browser = e.target.value.trim();
  });

  webSearchTemplateInput.addEventListener("input", (e) => {
    currentConfig.web_search_template = e.target.value.trim();
  });

  terminalSelect.addEventListener("change", (e) => {
    currentConfig.terminal = e.target.value;
  });

  terminalAppsInput.addEventListener("input", (e) => {
    currentConfig.terminal_apps = e.target.value
      .split(",")
      .map((app) => app.trim())
      .filter((app) => app.length > 0);
  });

  // Bind Color Pickers + Editable Hex Inputs
  function bindColorControl(picker, hexInput, key) {
    picker.addEventListener("input", (e) => {
      const val = e.target.value.toLowerCase();
      hexInput.value = val;
      if (!currentConfig.theme) currentConfig.theme = { ...DEFAULT_THEME };
      currentConfig.theme[key] = val;
      applyThemePreview(currentConfig.theme, true);
    });

    hexInput.addEventListener("input", (e) => {
      let val = e.target.value.trim();
      if (!val.startsWith("#")) val = "#" + val;
      if (/^#[0-9a-fA-F]{6}$/.test(val)) {
        const cleanHex = val.toLowerCase();
        picker.value = cleanHex;
        if (!currentConfig.theme) currentConfig.theme = { ...DEFAULT_THEME };
        currentConfig.theme[key] = cleanHex;
        applyThemePreview(currentConfig.theme, true);
      }
    });

    hexInput.addEventListener("blur", () => {
      hexInput.value = picker.value.toLowerCase();
    });
  }

  bindColorControl(bgPicker, bgHexInput, "bg_color");
  bindColorControl(textPicker, textHexInput, "text_color");
  bindColorControl(dimPicker, dimHexInput, "text_dim");
  bindColorControl(accentPicker, accentHexInput, "accent_bar");

  // Theme Presets
  presetChips.forEach((chip) => {
    chip.addEventListener("click", () => {
      const presetKey = chip.dataset.preset;
      const preset = THEME_PRESETS[presetKey];
      if (preset) {
        currentConfig.theme = {
          ...currentConfig.theme,
          ...preset,
        };
        syncAppearanceInputs(currentConfig.theme);
        applyThemePreview(currentConfig.theme, true);
        showStatus(`Applied "${chip.textContent.trim()}" preset`, "info");
      }
    });
  });

  if (resetThemeBtn) {
    resetThemeBtn.addEventListener("click", () => {
      currentConfig.theme = { ...DEFAULT_THEME };
      syncAppearanceInputs(currentConfig.theme);
      applyThemePreview(currentConfig.theme, true);
      showStatus("Reset appearance to default theme", "info");
    });
  }

  // Search Paths
  addPathBtn.addEventListener("click", () => {
    const val = newPathInput.value.trim();
    if (val) {
      if (!currentConfig.search_paths.includes(val)) {
        currentConfig.search_paths.push(val);
        renderPaths();
      }
      newPathInput.value = "";
    }
  });

  newPathInput.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      addPathBtn.click();
    }
  });

  if (rebuildIndexBtn) {
    rebuildIndexBtn.addEventListener("click", async () => {
      rebuildIndexBtn.disabled = true;
      rebuildIndexBtn.textContent = "Rebuilding...";
      showStatus("Rebuilding file index in background...", "info");
      try {
        await api.saveConfig(currentConfig);
        await api.rebuildIndex();
        showStatus("File index rebuilt successfully!", "success");
      } catch (err) {
        showStatus("Failed to rebuild index: " + err, "error");
      } finally {
        rebuildIndexBtn.disabled = false;
        rebuildIndexBtn.textContent = "Rebuild Index Now";
      }
    });
  }

  // Excluded Directories
  addDirBtn.addEventListener("click", () => {
    const val = newDirInput.value.trim();
    if (val) {
      if (!currentConfig.excluded_dirs.includes(val)) {
        currentConfig.excluded_dirs.push(val);
        renderExcludedDirs();
      }
      newDirInput.value = "";
    }
  });

  newDirInput.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      addDirBtn.click();
    }
  });

  // Excluded Extensions
  addExtBtn.addEventListener("click", () => {
    let val = newExtInput.value.trim().replace(/^\.+/, "");
    if (val) {
      if (!currentConfig.excluded_extensions.includes(val)) {
        currentConfig.excluded_extensions.push(val);
        renderExcludedExts();
      }
      newExtInput.value = "";
    }
  });

  newExtInput.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      addExtBtn.click();
    }
  });

  // Refresh config when settings window is re-opened
  api.listen("refresh-config", async () => {
    await loadConfig();
  });

  // Save Settings
  saveBtn.addEventListener("click", async () => {
    try {
      saveBtn.disabled = true;
      saveBtn.textContent = "Saving...";

      currentConfig.max_depth = parseInt(depthInput.value, 10) || 7;
      if (autostartInput) {
        currentConfig.autostart = autostartInput.checked;
      }
      currentConfig.hide_on_blur = hideOnBlurInput.checked;
      currentConfig.enable_shortcut = enableShortcutInput.checked;
      currentConfig.shortcut = shortcutInput.value.trim() || "Alt+Shift+Space";
      currentConfig.web_browser = webBrowserInput.value.trim() || "default";
      currentConfig.web_search_template =
        webSearchTemplateInput.value.trim() || "https://www.google.com/search?q={query}";
      currentConfig.terminal = terminalSelect.value || "default";
      currentConfig.terminal_apps = terminalAppsInput.value
        .split(",")
        .map((app) => app.trim())
        .filter((app) => app.length > 0);
      if (enableAiIndexingInput) {
        currentConfig.enable_ai_indexing = enableAiIndexingInput.checked;
      }

      if (!currentConfig.theme) currentConfig.theme = { ...DEFAULT_THEME };
      currentConfig.theme.border_radius = parseInt(radiusInput.value, 10) ?? 14;
      currentConfig.theme.backdrop_blur = parseInt(blurInput.value, 10) ?? 20;
      currentConfig.theme.bg_color = toValidHex(bgPicker.value, DEFAULT_THEME.bg_color);
      currentConfig.theme.text_color = toValidHex(textPicker.value, DEFAULT_THEME.text_color);
      currentConfig.theme.text_dim = toValidHex(dimPicker.value, DEFAULT_THEME.text_dim);
      currentConfig.theme.accent_bar = toValidHex(accentPicker.value, DEFAULT_THEME.accent_bar);
      currentConfig.theme.accent_bg = hexToRgba(currentConfig.theme.accent_bar, 0.16);
      currentConfig.theme.glow_color = hexToRgba(currentConfig.theme.accent_bar, 0.25);

      await api.saveConfig(currentConfig);
      savedConfigSnapshot = JSON.parse(JSON.stringify(currentConfig));
      applyThemePreview(currentConfig.theme, true);
      showStatus("Settings saved and applied!", "success");
    } catch (error) {
      console.error("Failed to save settings:", error);
      showStatus("Failed to save settings: " + error, "error");
    } finally {
      saveBtn.disabled = false;
      saveBtn.textContent = "Save Settings";
    }
  });

  // Cancel / Close Settings (Revert unsaved live preview)
  cancelBtn.addEventListener("click", () => {
    if (savedConfigSnapshot && savedConfigSnapshot.theme) {
      applyThemePreview(savedConfigSnapshot.theme, true);
    }
    api.closeSettings();
  });

  // Updates
  checkUpdatesBtn.addEventListener("click", async () => {
    checkUpdatesBtn.disabled = true;
    checkUpdatesBtn.textContent = "Checking...";
    updateMessage.textContent = "Checking repository for updates...";
    updateMessage.style.color = "var(--text-muted)";

    try {
      const updateInfo = await api.checkForUpdates();
      currentVersionDisplay.textContent = updateInfo.current_version;
      latestVersionDisplay.textContent = updateInfo.latest_version;

      if (updateInfo.has_update) {
        updateMessage.textContent = `A newer version (v${updateInfo.latest_version}) is available! Click "Install Update Now" to build and upgrade.`;
        updateMessage.style.color = "var(--accent)";
        applyUpdateBtn.style.display = "inline-block";
      } else {
        updateMessage.textContent = `SpotSearch is up to date (v${updateInfo.current_version}).`;
        updateMessage.style.color = "#10b981";
        applyUpdateBtn.style.display = "none";
      }
    } catch (error) {
      updateMessage.textContent = `Update check failed: ${error}`;
      updateMessage.style.color = "var(--danger)";
      applyUpdateBtn.style.display = "none";
    } finally {
      checkUpdatesBtn.disabled = false;
      checkUpdatesBtn.textContent = "Check for Updates";
    }
  });

  let logHistory = [];
  let currentProgress = 0;

  const progressContainer = document.getElementById("update-progress-container");
  const progressStatus = document.getElementById("progress-status");
  const progressPercent = document.getElementById("progress-percent");
  const progressBarFill = document.getElementById("progress-bar-fill");
  const logConsole = document.getElementById("update-log-console");
  const copyLogBtn = document.getElementById("copy-log-btn");

  function appendLog(text, isSystem = false, isError = false) {
    const line = document.createElement("div");
    line.className = "log-line";
    if (isError) line.style.color = "var(--danger)";
    else if (isSystem) line.style.color = "#38bdf8";
    line.textContent = text;
    logConsole.appendChild(line);
    logConsole.scrollTop = logConsole.scrollHeight;
    logHistory.push(text);
  }

  function setProgress(percentage, statusText) {
    const pct = Math.min(Math.max(Math.round(percentage), 0), 100);
    progressBarFill.style.width = `${pct}%`;
    progressPercent.textContent = `${pct}%`;
    if (statusText) {
      progressStatus.textContent = statusText;
    }
  }

  function updateProgressFromLog(line) {
    if (line.includes("Starting update process")) {
      currentProgress = 5;
      setProgress(currentProgress, "Initializing updater...");
    } else if (line.includes("Pulling latest changes")) {
      currentProgress = 12;
      setProgress(currentProgress, "Pulling latest git changes...");
    } else if (line.includes("Git pull completed") || line.includes("Warning: Git pull failed")) {
      currentProgress = 18;
      setProgress(currentProgress, "Git sync completed.");
    } else if (line.includes("Running install script")) {
      currentProgress = 25;
      setProgress(currentProgress, "Running installer...");
    } else if (line.includes("Compiling ")) {
      if (currentProgress < 88) {
        currentProgress += 0.5;
        setProgress(currentProgress, "Compiling application...");
      }
    } else if (line.includes("Auto-update successfully built and installed")) {
      currentProgress = 98;
      setProgress(currentProgress, "Build and install completed!");
    }
  }

  copyLogBtn.addEventListener("click", () => {
    navigator.clipboard.writeText(logHistory.join("\n")).then(() => {
      copyLogBtn.textContent = "Copied!";
      setTimeout(() => {
        copyLogBtn.textContent = "Copy Logs";
      }, 2000);
    });
  });

  api.listen("update-log", (event) => {
    const payload = event.payload;
    appendLog(payload.message, payload.is_system);
    updateProgressFromLog(payload.message);
  });

  api.listen("update-error", (event) => {
    appendLog(`[Error] ${event.payload}`, true, true);
    setProgress(currentProgress, "Update failed.");
    progressBarFill.style.background = "var(--danger)";
    applyUpdateBtn.disabled = false;
    checkUpdatesBtn.disabled = false;
    applyUpdateBtn.textContent = "Retry Update";
  });

  api.listen("update-complete", () => {
    appendLog("[System] Update process finished successfully!", true);
    setProgress(100, "Update complete! Restarting SpotSearch...");
    progressBarFill.style.background = "#10b981";
  });

  applyUpdateBtn.addEventListener("click", async () => {
    applyUpdateBtn.disabled = true;
    checkUpdatesBtn.disabled = true;
    applyUpdateBtn.textContent = "Updating...";

    progressContainer.style.display = "flex";
    logConsole.innerHTML = "";
    logHistory = [];
    currentProgress = 0;
    setProgress(0, "Starting update...");
    progressBarFill.style.background = "var(--accent)";

    try {
      await api.applyUpdate();
    } catch (error) {
      appendLog(`[Error] Failed to trigger update: ${error}`, true, true);
      updateMessage.textContent = `Failed to apply update: ${error}`;
      updateMessage.style.color = "var(--danger)";
      applyUpdateBtn.disabled = false;
      checkUpdatesBtn.disabled = false;
      applyUpdateBtn.textContent = "Install Update Now";
    }
  });
}
