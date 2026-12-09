---
name: package-release-updater
description: Updates SpotSearch version, installer scripts, and recompiles prebuilt packages for Windows (.msi) and Linux (AppImage) after each update.
---

# Package & Installer Release Updater

Use this skill whenever an update is made to SpotSearch that should be reflected in the prebuilt packages and installers.

## Workflow

1. **Sync Version (if releasing a new version)**
   - Update `"version"` in `package.json`.
   - Update `"version"` in `src-tauri/tauri.conf.json`.
   - Update `version` in `src-tauri/Cargo.toml`.

2. **Check & Update Installer Scripts**
   - Review `install.ps1` and `uninstall.ps1` (Windows) and `install.sh` and `uninstall.sh` (Linux) to ensure any new binaries, CLI flags, desktop integrations, or bundle paths match the updated build.

3. **Recompile & Build Prebuilt Packages**
   - **Windows (`.msi`)**:
     Run on Windows:
     ```powershell
     npx.cmd tauri build --bundles msi
     ```
     Output: `src-tauri/target/release/bundle/msi/spotsearch_<version>_x64_en-US.msi`
     *(Use `npx.cmd tauri build` to build both `.msi` and NSIS `.exe`.)*

   - **Linux (`AppImage`)**:
     Run on Linux (or WSL/Docker with `libgtk-3-dev`, `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf`, `libxdo-dev`, `libayatana-appindicator3-dev`, `gtk-layer-shell-dev` installed):
     ```bash
     npx tauri build --bundles appimage
     ```
     Output: `src-tauri/target/release/bundle/appimage/spotsearch_<version>_amd64.AppImage`

4. **Automated Multi-Platform Release (GitHub Actions)**
   - Pushing a `v*` tag (e.g., `git tag v2.0.1 && git push origin v2.0.1`) or manually triggering `.github/workflows/release.yml` (`workflow_dispatch`) automatically builds:
     - Windows: `.msi` and `.nsis`
     - Linux: `AppImage` and `.deb`
     - macOS: `.app` and `.dmg`
