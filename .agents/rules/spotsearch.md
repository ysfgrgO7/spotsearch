# SpotSearch Development Rules

## Invariants & Architecture Guidelines

### 1. Tauri v2 IPC & Security
- All Rust IPC command functions exposed via `#[tauri::command]` must return `Result<T, E>` where `E` implements `serde::Serialize`.
- Keep permissions explicit in `src-tauri/capabilities/` or `tauri.conf.json` when adding new desktop APIs.

### 2. UI & Main Thread Responsiveness
- Embeddings & heavy vector calculations (`@xenova/transformers`) must run in web workers or async background tasks. Never block the UI thread during input typing.
- For Spotlight launcher overlay behaviors, ensure window `blur` events automatically hide/dismiss the search palette cleanly.

### 3. File System Watcher & Indexing
- Always debounce filesystem notifications (300ms–500ms delay) when listening to file mutations via Rust `notify`.
- Always respect `.gitignore` rules and skip large binary/media files or `.git` internal directories unless explicitly requested.

### 4. Linux Desktop & Integration
- Installer scripts (`install.sh`, `uninstall.sh`) must remain idempotent and use standard XDG path variables (`$XDG_DATA_HOME`, `$HOME/.local/bin`).
- Test D-Bus KRunner API endpoints carefully to avoid blocking KDE Plasma runner service queries.
