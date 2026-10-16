# SpotSearch Launcher

SpotSearch is a fast, lightweight, floating search launcher for **Linux** and **Windows**, built with Tauri v2, Rust, and JavaScript.

SpotSearch provides instant desktop search, application launching, fil<D-h>e indexing, web search, dynamic inline calculator, custom styling, and an AI assistant—delivering a sleek Spotlight/Raycast-like experience.

---

## 🚀 Features

- **Cross-Platform:** Native standalone runner for **Linux** (Wayland & X11) and **Windows** (10 / 11) with zero KDE Plasma desktop dependency.
- **Global Hotkey:** Toggle the launcher overlay with `Alt+Shift+Space` (or your customized global shortcut).
- **System Action Runner:** Execute OS intents with `/` commands (`/lock`, `/logout`, `/reboot`, `/shutdown`, `/volume_up`, `/volume_down`, `/mute`, `/media_play_pause`, `/next`, `/prev`).
- **Instant Search:** Fast SQLite FTS5 file indexing engine written in Rust.
- **Action Modifiers:** `Alt+Enter` to copy path/value to clipboard, `Ctrl+Enter` to open target file location.
- **App Launcher:**
  - **Linux:** Automatically indexes `.desktop` application entries.
  - **Windows:** Automatically indexes Start Menu shortcuts (`.lnk`, `.url`, `.exe`).
- **AI Assistant:** Instant AI session streaming via `>` prompt (powered by `agy` / Antigravity CLI).
- **Inline Calculator:** Type math expressions like `(45 * 12) + 5%` for real-time calculation.
- **Web Search & Direct URLs:** Open web search queries or custom browser search engines directly.
- **Terminal Emulator Support:** Configurable terminal execution for CLI tools (`vim`, `htop`, `btop`, etc.).
- **Live Customization:** Theme colors, backdrop blur, window radius, search directories, and exclusion filters.
- **Auto Update Engine:** Built-in update checking and single-click update installation.

---

## 💻 Installation & Setup

Choose your operating system below for complete setup instructions.

### 🐧 Linux Installation

#### Option 1: Automatic Script (Recommended)
Run the automated installation script, which detects your Linux distribution, checks system dependencies, builds the release binary, and configures user paths:

```bash
git clone https://github.com/ysfgrgO7/spotsearch.git
cd spotsearch
bash install.sh
```

#### Option 2: Automated `.deb` / Package Install
```bash
npm install
npm run tauri build
sudo apt install ./src-tauri/target/release/bundle/deb/spotsearch_*.deb
```

#### Option 3: Manual Binary Install
```bash
npm install
npm run tauri build

mkdir -p ~/.local/bin
cp src-tauri/target/release/spotsearch ~/.local/bin/spotsearch
chmod +x ~/.local/bin/spotsearch
```

---

### 🪟 Windows Installation

#### Option 1: PowerShell Script (Recommended)
Run the automated PowerShell installer script in an elevated or standard PowerShell window:

```powershell
git clone https://github.com/ysfgrgO7/spotsearch.git
cd spotsearch
.\install.ps1
```
*The installer automatically builds the application, copies `spotsearch.exe` to `%LOCALAPPDATA%\spotsearch`, adds it to your User `PATH`, and creates a Start Menu shortcut.*

#### Option 2: Manual Windows Build
```powershell
npm install
npm run tauri build
```
The compiled binary will be available at `src-tauri\target\release\spotsearch.exe`.

---

### 🗑️ Uninstallation

#### Linux
```bash
bash uninstall.sh
```

#### Windows
```powershell
.\uninstall.ps1
# Or to completely wipe user configuration and search index cache:
.\uninstall.ps1 -Purge
```

---

## 🛠️ System Prerequisites & Dependencies

### Prerequisites for Building

- **Node.js** (v18 or higher) and **npm**
- **Rust** & **Cargo** (`rustup target add ...`)

#### Linux Build Dependencies

- **Ubuntu / Debian / Mint / Pop!_OS:**
  ```bash
  sudo apt update
  sudo apt install -y build-essential curl wget file libssl-dev libgtk-3-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libgtk-layer-shell-dev
  ```

- **Fedora / RHEL:**
  ```bash
  sudo dnf groupinstall -y "C Development Tools and Libraries"
  sudo dnf install -y webkitgtk4.1-devel openssl-devel curl wget libappindicator-gtk3-devel librsvg2-devel gtk-layer-shell-devel
  ```

- **Arch Linux / Manjaro:**
  ```bash
  sudo pacman -Syu --needed base-devel curl wget openssl webkit2gtk-4.1 libappindicator-gtk3 librsvg gtk-layer-shell
  ```

#### Windows Build Dependencies
- **C++ Build Tools** (Visual Studio Build Tools with C++ workload)
- **Rust** (`rustup`) & **Node.js**

---

## 🎯 Usage Guide

### 🔍 Launching & Basic Navigation

- **Show / Hide Bar:** `Alt+Shift+Space` (or your configured shortcut).
- **Open Settings:** Click the gear icon or press `Ctrl + ,` (`Cmd + ,`).
- **Navigate Results:** `Up Arrow` / `Down Arrow`
- **Execute / Open Result:** `Enter`
- **Dismiss Bar:** `Escape`

---

### 🤖 Using SpotSearch AI Assistant

To query the local AI assistant directly from SpotSearch:

1. Type `>` followed by your question or prompt:
   ```text
   > How do I split strings in Rust?
   ```
2. Press **Enter**.
3. SpotSearch streams responses live in the launcher interface.

*(Note: AI features utilize the `agy` CLI tool. SpotSearch includes a built-in status checker in **Settings -> AI**).*

---

### 🧮 Inline Math Calculator

Type any standard math expression directly into the search field:
```text
125 * 4.5
(100 - 15) / 2
150 + 10%
```
The result is calculated instantly inline with a one-click copy option.

---

### ⚙️ Settings & Configuration

Press `Ctrl + ,` to open the Settings UI, where you can configure:

- **General:** Maximum folder indexing depth, hide on blur, enable/disable global shortcuts.
- **Search Paths:** Custom directories for file indexing (e.g. `~/Documents`, `D:\Projects`).
- **Exclusions:** Filter out heavy directories (`node_modules`, `.git`, `target`) or file extensions.
- **Terminal & Browser:** Select default browser templates and terminal emulators (e.g. `wt.exe`, `powershell`, `alacritty`, `kitty`).
- **Appearance:** Customizable background colors, text colors, accent highlights, border radius, and glassmorphism backdrop blur.
- **Updates:** Check for new releases and perform 1-click auto updates.

---

## 🖥️ Window Manager & Desktop Integrations

### Hyprland (Wayland)
Add these rules to `~/.config/hypr/hyprland.conf`:
```ini
windowrulev2 = float, class:^(spotsearch)$, title:^(SpotSearch)$
windowrulev2 = pin, class:^(spotsearch)$, title:^(SpotSearch)$
windowrulev2 = stayfocused, class:^(spotsearch)$, title:^(SpotSearch)$
windowrulev2 = noborder, class:^(spotsearch)$, title:^(SpotSearch)$
windowrulev2 = noshadow, class:^(spotsearch)$, title:^(SpotSearch)$
windowrulev2 = center, class:^(spotsearch)$, title:^(SpotSearch)$

bind = ALT SHIFT, Space, exec, spotsearch --toggle
exec-once = spotsearch
```

### i3 / Sway
Add to `~/.config/sway/config` or `~/.config/i3/config`:
```ini
for_window [class="spotsearch" title="SpotSearch"] floating enable, border none, move position center, sticky enable
bindsym Mod1+Shift+space exec spotsearch --toggle
exec --no-startup-id spotsearch
```

---

## 💻 Development & Testing

### Running locally (Dev Mode)
Run the application in development mode with live reloading:
```bash
npm run tauri dev
```

### Running Rust Tests
To run unit and integration tests for the Rust backend:
```bash
cd src-tauri
cargo test
```

### Building Production Release
Build the compiled release package locally:
```bash
npm run tauri build
```


---

## 📜 License

MIT License. Built with Rust & Tauri.
