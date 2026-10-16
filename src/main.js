import { api } from "./js/api.js";

// Lazy-Loaded Embedded AI Web Worker
let aiWorker = null;
let semanticResolve = null;
let semanticReject = null;
let appConfig = {
  enable_ai_indexing: true,
  theme: {},
};

const COLLAPSED_HEIGHT = 60;
const MAX_RESULTS_HEIGHT = 430;
const AI_PANEL_HEIGHT = 420;

const SYSTEM_COMMANDS = [
  { action: "lock", title: "Lock Screen", desc: "Lock current user session immediately" },
  { action: "sleep", title: "Sleep / Suspend", desc: "Put the computer into low-power sleep state" },
  { action: "mute", title: "Toggle Audio Mute", desc: "Mute or unmute system audio output" },
  { action: "volume_up", title: "Volume Up (+5%)", desc: "Increase system master volume" },
  { action: "volume_down", title: "Volume Down (-5%)", desc: "Decrease system master volume" },
  { action: "play_pause", title: "Play / Pause Media", desc: "Toggle media playback on active player" },
  { action: "next", title: "Next Track", desc: "Skip to the next media track" },
  { action: "prev", title: "Previous Track", desc: "Return to the previous media track" },
  { action: "reboot", title: "Restart Computer", desc: "Reboot the operating system" },
  { action: "shutdown", title: "Shut Down Computer", desc: "Power off the computer safely" },
  { action: "logout", title: "Log Out Session", desc: "Sign out of the current desktop session" },
];

function getAiWorker() {
  if (!aiWorker) {
    aiWorker = new Worker(new URL("./js/ai-worker.bundle.js", import.meta.url), { type: "module" });
    let modelDownloads = {};
    aiWorker.addEventListener("message", (event) => {
      const { type } = event.data;

      if (type === "progress") {
        const aiContent = document.getElementById("ai-content");
        if (aiContent && isAiRunning) {
          const data = event.data.data;
          if (data.status === "initiate") {
            modelDownloads[data.file] = 0;
          } else if (data.status === "progress") {
            modelDownloads[data.file] = data.progress;
          } else if (data.status === "done") {
            modelDownloads[data.file] = 100;
          } else if (data.status === "ready") {
            modelDownloads = {};
          }

          const files = Object.keys(modelDownloads);
          if (files.length > 0) {
            let totalProgress = 0;
            files.forEach((f) => {
              totalProgress += modelDownloads[f];
            });
            const avgProgress = totalProgress / files.length;
            let currentFile = files.find((f) => modelDownloads[f] < 100) || files[0];

            aiContent.innerHTML = `
              <div class="ai-progress-ui" style="display:flex; flex-direction:column; align-items:center; justify-content:center; padding: 20px; gap: 12px; margin-top: 10px;">
                <svg xmlns="http://www.w3.org/2000/svg" width="28" height="28" viewBox="0 0 24 24" fill="none" stroke="var(--accent-bar)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="spin-anim"><path d="M21 12a9 9 0 1 1-6.219-8.56"></path></svg>
                <div style="font-weight: 600; color: var(--text-color); font-size: 14px;">Initializing On-Device AI...</div>
                <div style="color: var(--text-dim); font-size: 12.5px; text-align: center;">Downloading local embedding weights (first run only).</div>
                <div style="width: 100%; max-width: 280px; height: 6px; background: rgba(255,255,255,0.1); border-radius: 4px; overflow: hidden; margin-top: 6px;">
                  <div style="width: ${avgProgress}%; height: 100%; background: var(--accent-bar); transition: width 0.2s ease;"></div>
                </div>
                <div style="color: var(--text-dim); font-size: 11px;">${currentFile} (${avgProgress.toFixed(0)}%)</div>
              </div>
            `;
          }
        }
      } else if (type === "embed-complete") {
        if (semanticResolve) semanticResolve(event.data.sortedIndices);
        semanticResolve = null;
      } else if (type === "error") {
        console.error("AI Worker Error:", event.data.error);
        if (semanticReject) semanticReject(new Error(event.data.error));
      }
    });
  }
  return aiWorker;
}

function calculateEmbeddings(query, results) {
  return new Promise((resolve, reject) => {
    semanticResolve = resolve;
    semanticReject = reject;
    getAiWorker().postMessage({ type: "embed", payload: { query, results } });
  });
}

let inputEl;
let resultsEl;
let clearBtn;
let modeBadgeEl;
let resultsCountEl;
let selectedIndex = 0;
let currentResults = [];
let searchId = 0;
let isAiRunning = false;
let hasAiResponded = false;

function updateModeBadge(rawQuery) {
  if (!modeBadgeEl) return;
  if (rawQuery.startsWith(">")) {
    modeBadgeEl.textContent = "AI";
    modeBadgeEl.style.display = "inline-flex";
  } else if (rawQuery.startsWith("?")) {
    modeBadgeEl.textContent = "Semantic";
    modeBadgeEl.style.display = "inline-flex";
  } else if (rawQuery.startsWith("/")) {
    modeBadgeEl.textContent = "Actions";
    modeBadgeEl.style.display = "inline-flex";
  } else {
    modeBadgeEl.style.display = "none";
  }

  if (clearBtn) {
    clearBtn.style.display = rawQuery.length > 0 ? "flex" : "none";
  }
}

function updateVisibility(query) {
  const container = document.getElementById("app");
  container.classList.remove("show-results", "show-ai");
  document.getElementById("results-container").style.display = "none";
  document.getElementById("ai-container").style.display = "none";
  updateModeBadge(query || "");

  if (query && query.trim()) {
    if (query.startsWith(">")) {
      container.classList.add("show-ai");
      document.getElementById("ai-container").style.display = "flex";
      api.setWindowHeight(AI_PANEL_HEIGHT);

      const aiQuery = query.substring(1).trim();
      const aiContent = document.getElementById("ai-content");
      if (aiQuery === "") {
        aiContent.innerHTML = `<div class="ai-welcome">Type a prompt after <strong>&gt;</strong> and press Enter to ask SpotSearch AI.</div>`;
      } else if (!isAiRunning && !hasAiResponded) {
        aiContent.innerHTML = `<div class="ai-welcome">Ready to ask: <strong>"${escapeHtml(aiQuery)}"</strong><br><br><span style="font-size:12px; opacity: 0.75;">Press Enter to send</span></div>`;
      }
    } else {
      container.classList.add("show-results");
      document.getElementById("results-container").style.display = "flex";
      isAiRunning = false;
      hasAiResponded = false;
    }
  } else {
    isAiRunning = false;
    hasAiResponded = false;
    api.setWindowHeight(COLLAPSED_HEIGHT);
  }
}

function escapeHtml(str) {
  return String(str)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function adjustResultsWindowHeight() {
  const container = document.getElementById("app");
  if (!container.classList.contains("show-results")) return;

  if (currentResults.length === 0) {
    api.setWindowHeight(175);
    return;
  }

  // Calculate ideal height based on items + section headers + header (58) + footer (34)
  const sections = resultsEl.querySelectorAll(".section-header").length;
  const itemsHeight = currentResults.length * 48 + sections * 26 + 16;
  const targetHeight = Math.min(MAX_RESULTS_HEIGHT, Math.max(150, 58 + 34 + itemsHeight));
  api.setWindowHeight(targetHeight);
}

window.addEventListener("DOMContentLoaded", () => {
  inputEl = document.getElementById("search-input");
  resultsEl = document.getElementById("results");
  clearBtn = document.getElementById("clear-btn");
  modeBadgeEl = document.getElementById("mode-badge");
  resultsCountEl = document.getElementById("results-count");

  inputEl.focus();
  api.setWindowHeight(COLLAPSED_HEIGHT);

  // Load initial desktop backdrop snapshot (Windows)
  api
    .getDesktopBackdrop?.()
    ?.then((uri) => {
      if (uri) setDesktopBackdropUri(uri);
    })
    ?.catch(() => {});

  api.listen("desktop-backdrop", (event) => {
    if (event.payload) {
      setDesktopBackdropUri(event.payload);
    }
  });

  // Load initial configuration and theme
  api
    .getConfig()
    .then((config) => {
      if (config) {
        appConfig = config;
        if (config.theme) {
          applyTheme(config.theme);
        }
      }
    })
    .catch((err) => {
      console.error("Failed to load config:", err);
    });

  // Listen for live theme updates from settings
  api.listen("theme-changed", (event) => {
    if (event.payload) {
      appConfig.theme = event.payload;
      applyTheme(event.payload);
    }
  });

  // Listen for full config updates from settings save
  api.listen("config-updated", (event) => {
    if (event.payload) {
      appConfig = event.payload;
      if (event.payload.theme) {
        applyTheme(event.payload.theme);
      }
    }
  });

  // Listen for window-shown event from backend toggle
  api.listen("window-shown", () => {
    if (inputEl) {
      inputEl.focus();
      inputEl.select();
    }
  });

  // Listen for AI chunks
  api.listen("ai-chunk", (event) => {
    const aiContent = document.getElementById("ai-content");
    if (!hasAiResponded) {
      aiContent.innerHTML = "";
      hasAiResponded = true;
    }

    const span = document.createElement("span");
    span.textContent = event.payload;
    aiContent.appendChild(span);
    aiContent.scrollTop = aiContent.scrollHeight;
  });

  api.listen("ai-done", () => {
    isAiRunning = false;
  });

  api.listen("ai-error", (event) => {
    const aiContent = document.getElementById("ai-content");
    aiContent.innerHTML = `<div style="color: #ef4444;">${escapeHtml(event.payload)}</div>`;
    isAiRunning = false;
  });

  if (clearBtn) {
    clearBtn.addEventListener("click", () => {
      inputEl.value = "";
      currentResults = [];
      selectedIndex = 0;
      updateVisibility("");
      renderResults();
      inputEl.focus();
    });
  }

  let debounceTimer;
  inputEl.addEventListener("input", (e) => {
    const val = e.target.value;
    if (val.startsWith(">") && !isAiRunning) {
      hasAiResponded = false;
    }
    updateVisibility(val);
    clearTimeout(debounceTimer);

    if (!val.startsWith(">")) {
      debounceTimer = setTimeout(() => {
        search(val);
      }, 35);
    }
  });

  document.addEventListener("keydown", async (e) => {
    if (e.key === "Escape") {
      e.preventDefault();
      if (inputEl.value.length > 0) {
        inputEl.value = "";
        currentResults = [];
        selectedIndex = 0;
        updateVisibility("");
        renderResults();
      } else {
        api.hideWindow();
      }
    } else if (e.key === "," && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      api.openSettings();
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      if (currentResults.length > 0) {
        selectedIndex = (selectedIndex + 1) % currentResults.length;
        updateSelection();
      }
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      if (currentResults.length > 0) {
        selectedIndex = (selectedIndex - 1 + currentResults.length) % currentResults.length;
        updateSelection();
      }
    } else if (e.key === "Enter") {
      e.preventDefault();
      const val = inputEl.value;
      if (val.startsWith(">")) {
        const aiQuery = val.substring(1).trim();
        if (aiQuery && !isAiRunning) {
          isAiRunning = true;
          hasAiResponded = false;
          const aiContent = document.getElementById("ai-content");
          aiContent.innerHTML = `<div style="text-align: center; margin-top: 24px; color: var(--accent-bar); font-weight: 500;">Thinking...</div>`;

          let fileContext = "";
          if (currentResults.length > 0) {
            const selected = currentResults[selectedIndex];
            if (selected && !selected.is_app && !selected.is_calc && !selected.is_websearch && !selected.is_intent && selected.path) {
              try {
                fileContext = await api.readFileContext(selected.path);
              } catch (_) {}
            }
          }
          let combinedQuery = aiQuery;
          if (fileContext) {
            combinedQuery = `Context from selected file:\n${fileContext}\n\nUser Question: ${aiQuery}`;
          }
          api.askAi(combinedQuery);
        }
      } else if (currentResults.length > 0) {
        const selected = currentResults[selectedIndex];
        if (!selected) return;
        if (e.altKey) {
          const target = selected.path || selected.url || selected.value || selected.name;
          if (target) {
            await navigator.clipboard.writeText(target);
            resetAndHide();
          }
        } else if (e.ctrlKey) {
          if (selected.path) {
            const parentDir = selected.path.substring(
              0,
              Math.max(selected.path.lastIndexOf("/"), selected.path.lastIndexOf("\\"))
            );
            if (parentDir) {
              await api.openResult({ name: "Folder", path: parentDir, is_app: false });
              resetSearchState();
            }
          } else {
            openResult(selected);
          }
        } else {
          openResult(selected);
        }
      }
    }
  });

  const settingsBtn = document.getElementById("settings-btn");
  if (settingsBtn) {
    settingsBtn.addEventListener("click", () => {
      resetSearchState();
      api.openSettings();
    });
  }

  window.addEventListener("focus", () => {
    inputEl.focus();
  });

  document.addEventListener("mousedown", (e) => {
    const settingsBtnEl = document.getElementById("settings-btn");
    const clearBtnEl = document.getElementById("clear-btn");
    if (
      e.target !== settingsBtnEl &&
      !settingsBtnEl?.contains(e.target) &&
      e.target !== clearBtnEl &&
      !clearBtnEl?.contains(e.target)
    ) {
      setTimeout(() => {
        if (inputEl) inputEl.focus();
      }, 0);
    }
  });
});

function resetSearchState() {
  if (inputEl) inputEl.value = "";
  currentResults = [];
  selectedIndex = 0;
  updateVisibility("");
  renderResults();
}

async function resetAndHide() {
  resetSearchState();
  await api.hideWindow();
}

function evaluateMath(str) {
  str = str.replace(/\s+/g, "");
  if (!/^[0-9+\-*/().^%]+$/.test(str)) {
    return null;
  }
  if (!/[+\-*/%^]/.test(str)) {
    return null;
  }

  let index = 0;

  function peek() {
    return index < str.length ? str[index] : null;
  }

  function consume(char) {
    if (peek() === char) {
      index++;
      return true;
    }
    return false;
  }

  function parseExpression() {
    let val = parseTerm();
    if (val === null) return null;

    while (true) {
      if (consume("+")) {
        let right = parseTerm();
        if (right === null) return null;
        val += right;
      } else if (consume("-")) {
        let right = parseTerm();
        if (right === null) return null;
        val -= right;
      } else {
        break;
      }
    }
    return val;
  }

  function parseTerm() {
    let val = parseFactor();
    if (val === null) return null;

    while (true) {
      if (consume("*")) {
        let right = parseFactor();
        if (right === null) return null;
        val *= right;
      } else if (consume("/")) {
        let right = parseFactor();
        if (right === null) return null;
        if (right === 0) return null;
        val /= right;
      } else if (consume("%")) {
        let right = parseFactor();
        if (right === null) return null;
        val %= right;
      } else {
        break;
      }
    }
    return val;
  }

  function parseFactor() {
    let val = parseBase();
    if (val === null) return null;

    if (consume("^")) {
      let exponent = parseFactor();
      if (exponent === null) return null;
      val = Math.pow(val, exponent);
    }
    return val;
  }

  function parseBase() {
    if (consume("(")) {
      let val = parseExpression();
      if (val === null) return null;
      if (!consume(")")) return null;
      return val;
    }

    if (consume("-")) {
      let val = parseBase();
      return val === null ? null : -val;
    }

    if (consume("+")) {
      return parseBase();
    }

    let start = index;
    while (peek() !== null && /[0-9.]/.test(peek())) {
      index++;
    }

    if (start === index) {
      return null;
    }

    let numStr = str.substring(start, index);
    let val = parseFloat(numStr);
    if (isNaN(val)) return null;
    return val;
  }

  try {
    let result = parseExpression();
    if (index === str.length && result !== null && !isNaN(result) && isFinite(result)) {
      return result;
    }
  } catch (_) {}
  return null;
}

async function search(rawQuery) {
  if (!rawQuery.trim()) {
    currentResults = [];
    selectedIndex = 0;
    updateVisibility("");
    renderResults();
    return;
  }

  // System actions mode (/ prefix)
  if (rawQuery.startsWith("/")) {
    const filter = rawQuery.substring(1).trim().toLowerCase();
    const matchedIntents = SYSTEM_COMMANDS.filter(
      (cmd) =>
        !filter ||
        cmd.action.includes(filter) ||
        cmd.title.toLowerCase().includes(filter) ||
        cmd.desc.toLowerCase().includes(filter)
    );

    currentResults = matchedIntents.map((cmd) => ({
      name: cmd.title,
      subtitle: `/${cmd.action} — ${cmd.desc}`,
      is_intent: true,
      action: cmd.action,
    }));
    selectedIndex = 0;
    updateVisibility(rawQuery);
    renderResults();
    return;
  }

  let query = rawQuery;
  let isSemantic = query.startsWith("?");
  if (isSemantic) {
    query = query.substring(1).trim();
    if (!query) {
      currentResults = [];
      selectedIndex = 0;
      updateVisibility(rawQuery);
      renderResults();
      return;
    }
  }

  const mySearchId = ++searchId;

  try {
    const results = await api.search(query);
    if (mySearchId !== searchId) return;

    currentResults = results || [];

    const calcResult = evaluateMath(query);
    if (calcResult !== null) {
      const formattedResult = calcResult.toLocaleString(undefined, { maximumFractionDigits: 10 });
      const calcItem = {
        name: formattedResult,
        subtitle: `=${calcResult} • Press Enter to copy result`,
        is_app: false,
        is_calc: true,
        value: calcResult.toString(),
      };
      currentResults.unshift(calcItem);
    }

    selectedIndex = 0;
    renderResults();

    // Perform semantic reranking asynchronously if ? prefix used and AI indexing enabled
    if (isSemantic && appConfig.enable_ai_indexing !== false && currentResults.length > 1) {
      try {
        const sortedIndices = await calculateEmbeddings(query, currentResults);
        if (mySearchId === searchId && Array.isArray(sortedIndices)) {
          const newResults = [];
          for (let i = 0; i < sortedIndices.length; i++) {
            if (currentResults[sortedIndices[i]]) {
              newResults.push(currentResults[sortedIndices[i]]);
            }
          }
          if (newResults.length === currentResults.length) {
            currentResults = newResults;
            selectedIndex = 0;
            renderResults();
          }
        }
      } catch (e) {
        console.error("Semantic search failed:", e);
      }
    }
  } catch (error) {
    console.error("Search error:", error);
    if (mySearchId === searchId) {
      const calcResult = evaluateMath(query);
      if (calcResult !== null) {
        const formattedResult = calcResult.toLocaleString(undefined, { maximumFractionDigits: 10 });
        currentResults = [
          {
            name: formattedResult,
            subtitle: `Calculator: ${query}`,
            is_app: false,
            is_calc: true,
            value: calcResult.toString(),
          },
        ];
        selectedIndex = 0;
        renderResults();
      }
    }
  }
}

// SVG icons for result types
const FILE_ICON = `<svg xmlns="http://www.w3.org/2000/svg" width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M13 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9z"/><polyline points="13 2 13 9 20 9"/></svg>`;
const APP_ICON_FALLBACK = `<svg xmlns="http://www.w3.org/2000/svg" width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/></svg>`;
const CALC_ICON = `<svg xmlns="http://www.w3.org/2000/svg" width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="2" width="16" height="20" rx="2" ry="2"/><line x1="8" y1="6" x2="16" y2="6"/><line x1="16" y1="14" x2="16" y2="18"/><path d="M16 10h.01"/><path d="M12 10h.01"/><path d="M8 10h.01"/><path d="M12 14h.01"/><path d="M8 14h.01"/><path d="M12 18h.01"/><path d="M8 18h.01"/></svg>`;
const WEB_ICON = `<svg xmlns="http://www.w3.org/2000/svg" width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="2" y1="12" x2="22" y2="12"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>`;
const SETTINGS_ICON = `<svg xmlns="http://www.w3.org/2000/svg" width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"></circle><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"></path></svg>`;
const INTENT_ICON = `<svg xmlns="http://www.w3.org/2000/svg" width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg>`;

function renderResults() {
  resultsEl.innerHTML = "";

  const backdrop = document.createElement("div");
  backdrop.className = "selection-backdrop";
  resultsEl.appendChild(backdrop);

  if (resultsCountEl) {
    resultsCountEl.textContent =
      currentResults.length > 0
        ? `${currentResults.length} ${currentResults.length === 1 ? "result" : "results"}`
        : "No matches";
  }

  if (currentResults.length === 0) {
    const empty = document.createElement("div");
    empty.className = "empty-results";
    empty.textContent = "No matching results found.";
    resultsEl.appendChild(empty);
    updateSelection();
    adjustResultsWindowHeight();
    return;
  }

  const categories = {
    intents: { name: "System Actions", items: currentResults.filter((r) => r.is_intent) },
    calcs: { name: "Calculator", items: currentResults.filter((r) => r.is_calc) },
    apps: { name: "Applications", items: currentResults.filter((r) => r.is_app) },
    settings: { name: "Settings", items: currentResults.filter((r) => r.is_settings) },
    files: {
      name: "Files",
      items: currentResults.filter(
        (r) => !r.is_app && !r.is_calc && !r.is_websearch && !r.is_settings && !r.is_intent
      ),
    },
    websearches: { name: "Web Search", items: currentResults.filter((r) => r.is_websearch) },
  };

  const getCategoryKey = (r) => {
    if (r.is_intent) return "intents";
    if (r.is_calc) return "calcs";
    if (r.is_app) return "apps";
    if (r.is_settings) return "settings";
    if (r.is_websearch) return "websearches";
    return "files";
  };

  const categoryOrder = [];
  currentResults.forEach((r) => {
    const key = getCategoryKey(r);
    if (!categoryOrder.includes(key)) {
      categoryOrder.push(key);
    }
  });

  // Rebuild currentResults in rendered visual order so keyboard navigation matches visual order
  const orderedResults = [];
  let flatIndex = 0;

  categoryOrder.forEach((key) => {
    const cat = categories[key];
    if (cat && cat.items.length > 0) {
      const header = document.createElement("div");
      header.className = "section-header";
      header.textContent = cat.name;
      resultsEl.appendChild(header);

      cat.items.forEach((result) => {
        const itemIndex = flatIndex++;
        orderedResults.push(result);
        resultsEl.appendChild(createResultItem(result, itemIndex));
      });
    }
  });

  currentResults = orderedResults;
  updateSelection();
  adjustResultsWindowHeight();
}

function createResultItem(result, idx) {
  const item = document.createElement("div");
  item.className = "result-item";
  if (result.is_calc) item.classList.add("result-item-calc");
  item.dataset.index = idx;

  const iconWrap = document.createElement("div");
  iconWrap.className = "result-icon";

  if (result.is_calc) {
    iconWrap.innerHTML = CALC_ICON;
  } else if (result.is_intent) {
    iconWrap.innerHTML = INTENT_ICON;
  } else if (result.is_websearch) {
    iconWrap.innerHTML = WEB_ICON;
  } else if (result.is_settings) {
    iconWrap.innerHTML = SETTINGS_ICON;
  } else if (result.is_app && result.icon_data) {
    const img = document.createElement("img");
    img.src = result.icon_data;
    img.width = 22;
    img.height = 22;
    img.onerror = () => {
      iconWrap.innerHTML = APP_ICON_FALLBACK;
    };
    iconWrap.appendChild(img);
  } else if (result.is_app) {
    iconWrap.innerHTML = APP_ICON_FALLBACK;
  } else if (result.icon_data) {
    const img = document.createElement("img");
    img.src = result.icon_data;
    img.width = 22;
    img.height = 22;
    img.onerror = () => {
      iconWrap.innerHTML = FILE_ICON;
    };
    iconWrap.appendChild(img);
  } else {
    iconWrap.innerHTML = FILE_ICON;
  }
  item.appendChild(iconWrap);

  const textContainer = document.createElement("div");
  textContainer.className = "result-text";

  const name = document.createElement("div");
  name.className = "result-name";
  name.textContent = result.name;
  textContainer.appendChild(name);

  if (result.subtitle) {
    const subtitle = document.createElement("div");
    subtitle.className = "result-subtitle";
    let sub = result.subtitle;
    if (!result.is_app && sub) {
      sub = sub.replace(/^(?:[A-Za-z]:[\\/]Users[\\/][^\\/]+|\/home\/[^/]+)/, "~");
    }
    subtitle.textContent = sub;
    textContainer.appendChild(subtitle);
  }

  item.appendChild(textContainer);

  const badge = document.createElement("span");
  badge.className = "result-badge";
  if (result.is_calc) badge.textContent = "Copy";
  else if (result.is_intent) badge.textContent = "Run";
  else if (result.is_websearch) badge.textContent = "Web";
  else if (result.is_settings) badge.textContent = "Configure";
  else if (result.is_app) badge.textContent = "Launch";
  else badge.textContent = "Open";
  item.appendChild(badge);

  item.addEventListener("mousemove", () => {
    if (selectedIndex !== idx) {
      selectedIndex = idx;
      updateSelection(false);
    }
  });

  item.addEventListener("click", () => {
    selectedIndex = idx;
    openResult(result);
  });

  return item;
}

function updateSelection(scrollIntoView = true) {
  const items = resultsEl.querySelectorAll(".result-item");
  let selectedEl = null;

  items.forEach((item) => {
    const idx = parseInt(item.dataset.index, 10);
    if (idx === selectedIndex) {
      item.classList.add("selected");
      selectedEl = item;
    } else {
      item.classList.remove("selected");
    }
  });

  updateBackdrop(selectedEl);

  if (selectedEl && scrollIntoView) {
    selectedEl.scrollIntoView({ block: "nearest" });
  }
}

function updateBackdrop(selectedEl) {
  const backdrop = resultsEl.querySelector(".selection-backdrop");
  if (!backdrop) return;

  if (selectedEl) {
    backdrop.style.opacity = "1";
    backdrop.style.height = `${selectedEl.offsetHeight}px`;
    backdrop.style.transform = `translateY(${selectedEl.offsetTop}px)`;
  } else {
    backdrop.style.opacity = "0";
  }
}

async function openResult(result) {
  if (result.is_calc) {
    try {
      await navigator.clipboard.writeText(result.value);
    } catch (error) {
      console.error("Failed to copy to clipboard:", error);
    }
    await resetAndHide();
    return;
  }

  if (result.is_intent) {
    try {
      await api.executeSystemIntent(result.action);
    } catch (error) {
      console.error("Failed to run system intent:", error);
    }
    await resetAndHide();
    return;
  }

  try {
    await api.openResult(result);
    resetSearchState();
  } catch (error) {
    console.error("Open error:", error);
  }
}

function hexToRgba(hex, alpha) {
  if (!hex || typeof hex !== "string") return hex;
  hex = hex.trim();
  if (!hex.startsWith("#")) {
    const match = hex.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)/);
    if (match) {
      return `rgba(${match[1]}, ${match[2]}, ${match[3]}, ${alpha})`;
    }
    return hex;
  }
  hex = hex.replace("#", "");
  if (hex.length === 3) {
    hex = hex[0] + hex[0] + hex[1] + hex[1] + hex[2] + hex[2];
  }
  const r = parseInt(hex.substring(0, 2), 16);
  const g = parseInt(hex.substring(2, 4), 16);
  const b = parseInt(hex.substring(4, 6), 16);
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

let hasDesktopBackdrop = false;
let currentBlurVal = 20;
let currentTransparencyVal = 15;

function setDesktopBackdropUri(uri) {
  const backdropEl = document.getElementById("desktop-backdrop");
  if (!backdropEl) return;
  if (uri) {
    backdropEl.style.backgroundImage = `url("${uri}")`;
    hasDesktopBackdrop = true;
  } else {
    hasDesktopBackdrop = false;
  }
  backdropEl.style.opacity =
    hasDesktopBackdrop && currentBlurVal > 0 && currentTransparencyVal > 0 ? "1" : "0";
}

function applyTheme(colors) {
  if (!colors) return;
  const root = document.documentElement;

  const accentBar = colors.accent_bar || "#6366f1";
  const accentBg = colors.accent_bg || hexToRgba(accentBar, 0.16);
  const glowColor = colors.glow_color || hexToRgba(accentBar, 0.25);

  root.style.setProperty("--text-color", colors.text_color || "#f8fafc");
  root.style.setProperty("--text-dim", colors.text_dim || "#94a3b8");
  root.style.setProperty("--accent-bar", accentBar);
  root.style.setProperty("--accent-bg", accentBg);
  root.style.setProperty("--glow-color", glowColor);

  const radius = colors.border_radius !== undefined ? Number(colors.border_radius) : 14;
  root.style.setProperty("--radius", `${radius}px`);
  root.style.setProperty("--radius-inner", `${Math.max(4, Math.round(radius * 0.65))}px`);

  const blur = colors.backdrop_blur !== undefined ? Number(colors.backdrop_blur) : 20;
  const transparency =
    colors.transparency !== undefined
      ? Number(colors.transparency)
      : blur > 0
      ? Math.min(45, Math.max(20, Math.round(blur * 1.1)))
      : 0;

  currentBlurVal = blur;
  currentTransparencyVal = transparency;

  const alpha =
    transparency <= 0
      ? 1.0
      : Math.max(0.1, Math.min(0.92, Math.pow((100 - transparency) / 100, 1.45)));
  const bgColor = hexToRgba(colors.bg_color || "#181a24", Number(alpha.toFixed(2)));

  root.style.setProperty("--backdrop-blur", `${blur}px`);
  root.style.setProperty("--bg-color", bgColor);

  const backdropEl = document.getElementById("desktop-backdrop");
  if (backdropEl) {
    backdropEl.style.opacity =
      hasDesktopBackdrop && blur > 0 && transparency > 0 ? "1" : "0";
  }

  api.applyWindowEffects({
    ...colors,
    border_radius: radius,
    backdrop_blur: blur,
    transparency,
  })?.catch?.(() => {});
}
