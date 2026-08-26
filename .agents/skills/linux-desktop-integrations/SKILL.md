---
name: linux-desktop-integrations
description: Guidelines for KDE KRunner plugins, DBus services, Linux desktop launcher integration, shell scripts, and Linux packaging.
---

# Linux Desktop Integrations Guide

Use this skill when modifying KRunner integration, Linux DBus interfaces, system launchers, or Linux installation scripts.

## Key Principles & Concepts
1. **KRunner Integration**:
   - SpotSearch integrates with KDE Plasma's runner daemon (`krunner`).
   - Ensure D-Bus runner API interfaces (`org.kde.krunner1`) respond quickly to query calls.
2. **Desktop Files & MIME Types**:
   - Parse `/usr/share/applications` and `~/.local/share/applications` `.desktop` files to index applications.
   - Use `xdg-open` or `gio launch` for opening desktop actions and launcher items cleanly on Linux.
3. **Packaging & Shell Scripts**:
   - Keep shell installer scripts (`install.sh`, `uninstall.sh`) idempotent and explicit with environmental paths (`$XDG_DATA_HOME`, `$HOME/.local/bin`).
   - Validate symlinks and desktop file permissions post-installation.
