---
name: file-indexing-and-fs-watcher
description: Best practices for high-performance file indexing, real-time filesystem events, filtering, and IO efficiency in Rust.
---

# File Indexing and FS Watcher Guide

Use this skill when developing file scanning engines, incremental re-indexing, or background IO watchers.

## Key Principles & Concepts
1. **High-Performance Scanning**:
   - Use multi-threaded file walking (e.g. `ignore` or `walkdir` crates in Rust) to scan files efficiently.
   - Ignore binary files, large media files (>50MB), git internal objects (`.git/`), and node_modules unless explicitly configured.
2. **Real-time Filesystem Watching**:
   - Use native event loops (`notify` crate) to track `create`, `modify`, `delete`, and `rename` events.
   - Debounce fs events (e.g. 300ms-500ms delay) to prevent index thrashing during bulk file writes or git checkouts.
3. **Incremental Updating**:
   - Maintain file modified timestamps (`mtime`) and cryptographic hashes or byte sizes to skip unchanged files on restart.
   - Run indexing jobs at low thread priority to preserve system responsiveness.
