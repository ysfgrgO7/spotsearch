


import { api } from "./js/api.js";

// Initialize Embedded AI Web Worker
const aiWorker = new Worker(new URL('./js/ai-worker.bundle.js', import.meta.url), { type: 'module' });

let semanticResolve = null;
let semanticReject = null;

aiWorker.addEventListener('message', (event) => {
    const { type } = event.data;
    
let modelDownloads = {};

    if (type === 'progress') {
        const aiContent = document.getElementById("ai-content");
        if (aiContent && isAiRunning) {
            const data = event.data.data;
            if (data.status === 'initiate') {
                modelDownloads[data.file] = 0;
            } else if (data.status === 'progress') {
                modelDownloads[data.file] = data.progress;
            } else if (data.status === 'done') {
                modelDownloads[data.file] = 100;
            } else if (data.status === 'ready') {
                modelDownloads = {};
            }

            const files = Object.keys(modelDownloads);
            if (files.length > 0) {
                let totalProgress = 0;
                files.forEach(f => { totalProgress += modelDownloads[f]; });
                const avgProgress = totalProgress / files.length;
                let currentFile = files.find(f => modelDownloads[f] < 100) || files[0];

                aiContent.innerHTML = `
                    <div class="ai-progress-ui" style="display:flex; flex-direction:column; align-items:center; justify-content:center; padding: 20px; gap: 12px; margin-top: 10px;">
                        <svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="var(--accent-bar)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="spin-anim"><path d="M21 12a9 9 0 1 1-6.219-8.56"></path></svg>
                        <div style="font-weight: 600; color: var(--text-color); font-size: 15px;">Initializing On-Device AI...</div>
                        <div style="color: var(--text-dim); font-size: 13px; text-align: center;">Downloading missing models (first run only).<br>This happens entirely on your machine.</div>
                        <div style="width: 100%; max-width: 300px; height: 6px; background: rgba(255,255,255,0.1); border-radius: 4px; overflow: hidden; margin-top: 8px;">
                            <div style="width: ${avgProgress}%; height: 100%; background: var(--accent-bar); transition: width 0.2s ease;"></div>
                        </div>
                        <div style="color: var(--text-muted); font-size: 11px;">Downloading: ${currentFile} (${avgProgress.toFixed(0)}%)</div>
                    </div>
                `;
            }
        }
    } else if (type === 'embed-complete') {
        if (semanticResolve) semanticResolve(event.data.sortedIndices);
        semanticResolve = null;
    } else if (type === 'error') {
        console.error("AI Worker Error:", event.data.error);
        if (semanticReject) semanticReject(new Error(event.data.error));
        if (generateErrorCallback) generateErrorCallback(new Error(event.data.error));
    }
});

function calculateEmbeddings(query, results) {
    return new Promise((resolve, reject) => {
        semanticResolve = resolve;
        semanticReject = reject;
        aiWorker.postMessage({ type: 'embed', payload: { query, results } });
    });
}


let inputEl;
let resultsEl;
let selectedIndex = 0;
let currentResults = [];
let searchId = 0;

function updateVisibility(query) {
  const container = document.getElementById("app");
  container.classList.remove("show-results", "show-ai");
  document.getElementById("results-container").style.display = "none";
  document.getElementById("ai-container").style.display = "none";

  if (query && query.trim()) {
    if (query.startsWith(">")) {
      container.classList.add("show-ai");
      document.getElementById("ai-container").style.display = "flex";
      
      const aiQuery = query.substring(1).trim();
      const aiContent = document.getElementById("ai-content");
      if (aiQuery === "") {
        aiContent.innerHTML = `<div class="ai-welcome">Press Enter to ask SpotSearch AI...</div>`;
      } else if (!isAiRunning && !hasAiResponded) {
        aiContent.innerHTML = `<div class="ai-welcome">Ready to ask: "${aiQuery}"<br><br><span style="font-size:12px; opacity: 0.6;">Press Enter to send</span></div>`;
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
  }
}

let isAiRunning = false;
let hasAiResponded = false;

window.addEventListener("DOMContentLoaded", () => {
  inputEl = document.getElementById("search-input");
  resultsEl = document.getElementById("results");

  inputEl.focus();

  // Load custom theme
  api.getConfig()
    .then((config) => {
      if (config && config.theme) {
        applyTheme(config.theme);
      }
    })
    .catch((err) => {
      console.error("Failed to load custom theme:", err);
    });

  // Listen for live theme updates from settings
  api.listen("theme-changed", (event) => {
    if (event.payload) {
      applyTheme(event.payload);
    }
  });

  // Listen for AI chunks
  api.listen("ai-chunk", (event) => {
    const aiContent = document.getElementById("ai-content");
    if (!hasAiResponded) {
      aiContent.innerHTML = "";
      hasAiResponded = true;
    }
    
    // Create a text node to safely append HTML-escaped text
    const span = document.createElement("span");
    span.textContent = event.payload;
    aiContent.appendChild(span);
    
    // Auto scroll to bottom
    aiContent.scrollTop = aiContent.scrollHeight;
  });

  api.listen("ai-done", () => {
    isAiRunning = false;
  });

  api.listen("ai-error", (event) => {
    const aiContent = document.getElementById("ai-content");
    aiContent.innerHTML = `<div style="color: var(--danger);">${event.payload}</div>`;
    isAiRunning = false;
  });

  let debounceTimer;
  inputEl.addEventListener("input", (e) => {
    const val = e.target.value;
    // reset AI state if they change the prompt (unless it's currently streaming)
    if (val.startsWith(">") && !isAiRunning) {
      hasAiResponded = false;
    }
    updateVisibility(val);
    clearTimeout(debounceTimer);
    
    if (!val.startsWith(">")) {
      debounceTimer = setTimeout(() => {
        search(val);
      }, 15); // Ultra-responsive 15ms debounce
    }
  });

  document.addEventListener("keydown", async (e) => {
    if (e.key === "Escape") {
      e.preventDefault();
      api.hideWindow();
    } else if (e.key === "," && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      api.openSettings();
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      if (selectedIndex < currentResults.length - 1) {
        selectedIndex++;
        updateSelection();
      }
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      if (selectedIndex > 0) {
        selectedIndex--;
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
          aiContent.innerHTML = `<div style="text-align: center; margin-top: 20px; color: var(--accent-bar);">Thinking...</div>`;
          
          let fileContext = "";
          if (currentResults.length > 0) {
             const selected = currentResults[selectedIndex];
             if (!selected.is_app && !selected.is_calc && !selected.is_websearch && !selected.is_intent) {
                 fileContext = await api.readFileContext(selected.path);
             }
          }
          let combinedQuery = aiQuery;
          if (fileContext) {
              combinedQuery = `Context from selected file:\n${fileContext}\n\nUser Question: ${aiQuery}`;
          }
          api.askAi(combinedQuery);
        }
      } else {
        if (currentResults.length > 0) {
          const selected = currentResults[selectedIndex];
          if (e.altKey) {
            // Alt+Enter: Copy target path/url or calculation value
            const target = selected.path || selected.url || selected.value || selected.name;
            if (target) {
              await navigator.clipboard.writeText(target);
              await api.hideWindow();
            }
          } else if (e.ctrlKey) {
            // Ctrl+Enter: Open containing folder if path exists
            if (selected.path) {
              const parentDir = selected.path.substring(0, Math.max(selected.path.lastIndexOf('/'), selected.path.lastIndexOf('\\')));
              if (parentDir) {
                await api.openResult({ name: "Folder", path: parentDir, is_app: false });
              }
            } else {
              openResult(selected);
            }
          } else if (selected.is_intent) {
            await api.executeSystemIntent(selected.action);
            inputEl.value = "";
            currentResults = [];
            updateVisibility("");
            renderResults();
            await api.hideWindow();
          } else {
            openResult(selected);
          }
        }
      }
    }
  });

  const settingsBtn = document.getElementById("settings-btn");
  if (settingsBtn) {
    settingsBtn.addEventListener("click", () => {
      inputEl.value = "";
      currentResults = [];
      updateVisibility("");
      renderResults();
      api.openSettings();
    });
  }

  // Focus input when window gains focus
  window.addEventListener("focus", () => {
    inputEl.focus();
    const len = inputEl.value.length;
    inputEl.setSelectionRange(len, len);
  });

  // Keep focus locked to the search input within the window
  document.addEventListener("mousedown", (e) => {
    const settingsBtn = document.getElementById("settings-btn");
    if (e.target !== settingsBtn && !settingsBtn?.contains(e.target)) {
      // Small timeout to allow other click events (like result selection) to register first
      setTimeout(() => {
        if (inputEl) inputEl.focus();
      }, 0);
    }
  });
});

function evaluateMath(str) {
  str = str.replace(/\s+/g, '');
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
      if (consume('+')) {
        let right = parseTerm();
        if (right === null) return null;
        val += right;
      } else if (consume('-')) {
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
      if (consume('*')) {
        let right = parseFactor();
        if (right === null) return null;
        val *= right;
      } else if (consume('/')) {
        let right = parseFactor();
        if (right === null) return null;
        if (right === 0) return null;
        val /= right;
      } else if (consume('%')) {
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
    
    if (consume('^')) {
      let exponent = parseFactor();
      if (exponent === null) return null;
      val = Math.pow(val, exponent);
    }
    return val;
  }
  
  function parseBase() {
    if (consume('(')) {
      let val = parseExpression();
      if (val === null) return null;
      if (!consume(')')) return null;
      return val;
    }
    
    if (consume('-')) {
      let val = parseBase();
      return val === null ? null : -val;
    }
    
    if (consume('+')) {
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
  } catch (e) {}
  return null;
}

async function search(query) {
  if (!query.trim()) {
    currentResults = [];
    selectedIndex = 0;
    updateVisibility("");
    renderResults();
    return;
  }
  
  if (query.startsWith("/")) {
    const action = query.substring(1).trim().toLowerCase();
    const systemIntents = [
      "lock", "logout", "reboot", "restart", "shutdown", "poweroff", "sleep", "suspend",
      "volume_up", "volume_down", "volume_mute", "mute",
      "media_play_pause", "play_pause", "media_next", "next", "media_prev", "prev"
    ];
    if (systemIntents.includes(action)) {
      currentResults = [{
        name: `System Intent: ${action.replace('_', ' ').toUpperCase()}`,
        subtitle: `Press Enter to execute OS-level system action (${action})`,
        is_intent: true,
        action: action
      }];
      selectedIndex = 0;
      updateVisibility(query);
      renderResults();
      return;
    }
  }

  // Semantic Reranking
  let isSemantic = query.startsWith("?");
  if (isSemantic) {
    query = query.substring(1).trim();
    if (!query) {
      currentResults = [];
      selectedIndex = 0;
      updateVisibility("");
      renderResults();
      return;
    }
  }

  // Increment sequential query ID to discard stale results
  const mySearchId = ++searchId;

  try {
    const results = await api.search(query);
    if (mySearchId === searchId) {
      currentResults = results;
      
      const calcResult = evaluateMath(query);
      if (calcResult !== null) {
        const formattedResult = calcResult.toLocaleString(undefined, { maximumFractionDigits: 10 });
        const calcItem = {
          name: formattedResult,
          subtitle: `Calculator: ${query}`,
          is_app: false,
          is_calc: true,
          value: calcResult.toString(),
        };
        currentResults.unshift(calcItem);
      }
      

      if (isSemantic && currentResults.length > 0) {
        try {
          // Tell UI we are reranking
          updateVisibility(query);
          
          const sortedIndices = await calculateEmbeddings(query, currentResults);
          
          // Reorder the currentResults array based on the indices
          const newResults = [];
          for (let i = 0; i < sortedIndices.length; i++) {
              newResults.push(currentResults[sortedIndices[i]]);
          }
          currentResults = newResults;
          
        } catch(e) {
          console.error("Semantic search failed", e);
        }
      }
      
      selectedIndex = 0;

      renderResults();
    }
  } catch (error) {
    console.error("Search error:", error);
    if (mySearchId === searchId) {
      const calcResult = evaluateMath(query);
      if (calcResult !== null) {
        const formattedResult = calcResult.toLocaleString(undefined, { maximumFractionDigits: 10 });
        const calcItem = {
          name: formattedResult,
          subtitle: `Calculator: ${query}`,
          is_app: false,
          is_calc: true,
          value: calcResult.toString(),
        };
        currentResults = [calcItem];
        selectedIndex = 0;
        renderResults();
      }
    }
  }
}

// SVG icons for file types
const FILE_ICON = `<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M13 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9z"/><polyline points="13 2 13 9 20 9"/></svg>`;
const APP_ICON_FALLBACK = `<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="7" height="7"/><rect x="14" y="3" width="7" height="7"/><rect x="14" y="14" width="7" height="7"/><rect x="3" y="14" width="7" height="7"/></svg>`;
const CALC_ICON = `<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="2" width="16" height="20" rx="2" ry="2"/><line x1="8" y1="6" x2="16" y2="6"/><line x1="16" y1="14" x2="16" y2="18"/><path d="M16 10h.01"/><path d="M12 10h.01"/><path d="M8 10h.01"/><path d="M12 14h.01"/><path d="M8 14h.01"/><path d="M12 18h.01"/><path d="M8 18h.01"/></svg>`;
const WEB_ICON = `<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="2" y1="12" x2="22" y2="12"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>`;
const SETTINGS_ICON = `<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"></circle><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"></path></svg>`;

function renderResults() {
  resultsEl.innerHTML = "";

  // Append a sliding selection backdrop element
  const backdrop = document.createElement("div");
  backdrop.className = "selection-backdrop";
  resultsEl.appendChild(backdrop);

  if (currentResults.length === 0) {
    updateSelection();
    return;
  }

  const calcs = currentResults.filter(r => r.is_calc);
  const apps = currentResults.filter(r => r.is_app);
  const websearches = currentResults.filter(r => r.is_websearch);
  const settings = currentResults.filter(r => r.is_settings);
  const files = currentResults.filter(r => !r.is_app && !r.is_calc && !r.is_websearch && !r.is_settings);

  let flatIndex = 0;

  // Determine category groupings
  const categories = {
    intents: { name: "System Actions", items: currentResults.filter(r => r.is_intent) },
    calcs: { name: "Calculator", items: currentResults.filter(r => r.is_calc) },
    apps: { name: "Applications", items: currentResults.filter(r => r.is_app) },
    settings: { name: "Settings", items: currentResults.filter(r => r.is_settings) },
    websearches: { name: "Web Search", items: currentResults.filter(r => r.is_websearch) },
    files: { name: "Files", items: currentResults.filter(r => !r.is_app && !r.is_calc && !r.is_websearch && !r.is_settings && !r.is_intent) }
  };

  // Helper to determine category key for a result item
  const getCategoryKey = (r) => {
    if (r.is_intent) return 'intents';
    if (r.is_calc) return 'calcs';
    if (r.is_app) return 'apps';
    if (r.is_settings) return 'settings';
    if (r.is_websearch) return 'websearches';
    return 'files';
  };

  // Determine rendering order based on the appearance order in currentResults
  const categoryOrder = [];
  currentResults.forEach(r => {
    const key = getCategoryKey(r);
    if (!categoryOrder.includes(key)) {
      categoryOrder.push(key);
    }
  });

  // Render categories in dynamic top-result order
  categoryOrder.forEach(key => {
    const cat = categories[key];
    if (cat && cat.items.length > 0) {
      const header = document.createElement("div");
      header.className = "section-header";
      header.textContent = cat.name;
      resultsEl.appendChild(header);

      cat.items.forEach(result => {
        const itemIndex = flatIndex++;
        resultsEl.appendChild(createResultItem(result, itemIndex));
      });
    }
  });

  // Setup initial selection & sliding backdrop positions
  updateSelection();
}

function createResultItem(result, idx) {
  const item = document.createElement("div");
  item.className = "result-item";
  if (result.is_calc) item.classList.add("result-item-calc");
  item.dataset.index = idx;

  // Icon
  const iconWrap = document.createElement("div");
  iconWrap.className = "result-icon";

  if (result.is_calc) {
    iconWrap.innerHTML = CALC_ICON;
  } else if (result.is_websearch) {
    iconWrap.innerHTML = WEB_ICON;
  } else if (result.is_settings) {
    iconWrap.innerHTML = SETTINGS_ICON;
  } else if (result.is_app && result.icon_data) {
    const img = document.createElement("img");
    img.src = result.icon_data;
    img.width = 28;
    img.height = 28;
    img.style.borderRadius = "6px";
    img.onerror = () => { iconWrap.innerHTML = APP_ICON_FALLBACK; };
    iconWrap.appendChild(img);
  } else if (result.is_app) {
    iconWrap.innerHTML = APP_ICON_FALLBACK;
  } else {
    iconWrap.innerHTML = FILE_ICON;
  }
  item.appendChild(iconWrap);

  // Text
  const textContainer = document.createElement("div");
  textContainer.className = "result-text";

  const name = document.createElement("div");
  name.className = "result-name";
  name.textContent = result.name;

  textContainer.appendChild(name);

  if (result.subtitle) {
    const subtitle = document.createElement("div");
    subtitle.className = "result-subtitle";
    // For files, shorten the path by replacing home dir
    let sub = result.subtitle;
    const home = "/home/";
    if (!result.is_app && sub.startsWith(home)) {
      const afterHome = sub.substring(home.length);
      const slashIdx = afterHome.indexOf("/");
      if (slashIdx !== -1) {
        sub = "~" + afterHome.substring(slashIdx);
      }
    }
    subtitle.textContent = sub;
    textContainer.appendChild(subtitle);
  }

  item.appendChild(textContainer);

  // Click to select, second click to open (hover selection removed)
  item.addEventListener("click", () => {
    if (selectedIndex === idx) {
      openResult(result);
    } else {
      selectedIndex = idx;
      updateSelection();
    }
  });

  return item;
}

// In-place UI selection updates: completely eliminates DOM rebuilding during navigations!
function updateSelection() {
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

  // Smooth sliding backdrop transition
  updateBackdrop(selectedEl);

  // Fast scrolling anchor alignment
  if (selectedEl) {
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
    inputEl.value = "";
    currentResults = [];
    updateVisibility("");
    renderResults();
    await api.hideWindow();
    return;
  }

  try {
    await api.openResult(result);
    inputEl.value = "";
    currentResults = [];
    updateVisibility("");
    renderResults();
  } catch (error) {
    console.error("Open error:", error);
  }
}

// Helper to convert hex to rgba strings
function hexToRgba(hex, alpha) {
  if (!hex || typeof hex !== 'string') return hex;
  if (!hex.startsWith('#')) return hex;
  hex = hex.replace('#', '');
  if (hex.length === 3) {
    hex = hex[0] + hex[0] + hex[1] + hex[1] + hex[2] + hex[2];
  }
  const r = parseInt(hex.substring(0, 2), 16);
  const g = parseInt(hex.substring(2, 4), 16);
  const b = parseInt(hex.substring(4, 6), 16);
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

function applyTheme(colors) {
  if (!colors) return;
  const root = document.documentElement;
  
  root.style.setProperty('--text-color', colors.text_color || '#f4f4f5');
  root.style.setProperty('--text-dim', colors.text_dim || '#a1a1aa');
  root.style.setProperty('--accent-bg', colors.accent_bg || 'rgba(139, 92, 246, 0.15)');
  root.style.setProperty('--accent-bar', colors.accent_bar || '#8560f6');
  root.style.setProperty('--glow-color', colors.glow_color || 'rgba(139, 92, 246, 0.12)');
  
  if (colors.border_radius !== undefined) {
    root.style.setProperty('--radius', `${colors.border_radius}px`);
  }
  
  let bgColor = colors.bg_color || '#121420';
  if (colors.backdrop_blur !== undefined) {
    if (colors.backdrop_blur > 0) {
      bgColor = hexToRgba(bgColor, 0.92);
    }
    root.style.setProperty('--backdrop-blur', `${colors.backdrop_blur}px`);
  }
  root.style.setProperty('--bg-color', bgColor);
}
