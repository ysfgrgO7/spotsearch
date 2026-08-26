---
name: tauri-v2-desktop
description: Guides development for Tauri v2 desktop applications, Rust IPC handlers, windowing, security policies, and webview integration.
---

# Tauri v2 Desktop Development Guide

Use this skill when developing, debugging, or extending Tauri v2 desktop features in SpotSearch.

## Key Principles & Concepts
1. **Tauri v2 Architecture**:
   - Rust core process controls window lifecycle, native APIs, security scope, and system interactions.
   - Frontend webview consumes `@tauri-apps/api` and plugin APIs.
2. **Commands & IPC (`src-tauri/src/lib.rs` / `main.rs`)**:
   - Use `#[tauri::command]` for Rust functions exposed to frontend `invoke()`.
   - Always return `Result<T, E>` where `E` implements `Serialize` for clean JS error handling.
   - Keep IPC payloads lightweight and structured.
3. **Plugins & Permissions**:
   - Tauri v2 requires explicit capabilities in `src-tauri/capabilities/` or `tauri.conf.json`.
   - Ensure plugin permissions (e.g. `cli`, `fs`, `shell`, `global-shortcut`) are configured in capabilities files.
4. **Window Management & Spotlight UI**:
   - For overlay search UI: set window to frameless, transparent, floating (`alwaysOnTop`), and center on active display or cursor position.
   - Handle focus-loss events (`blur`) to hide/dismiss launcher windows gracefully.
