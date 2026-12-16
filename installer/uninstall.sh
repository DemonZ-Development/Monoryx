#!/usr/bin/env bash
set -euo pipefail

if [ "$(id -u)" -eq 0 ]; then
    PREFIX="${PREFIX:-/usr/local}"
    DATA_DIR="$PREFIX/share"
else
    PREFIX="${PREFIX:-$HOME/.local}"
    DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
fi

BIN_DIR="$PREFIX/bin"
APP_DIR="$DATA_DIR/applications"
ICON_DIR="$DATA_DIR/icons/hicolor/128x128/apps"
PIXMAP_DIR="$DATA_DIR/pixmaps"
SUPPORT_DIR="$DATA_DIR/monoryx-installer"

echo "Uninstalling MONORYX..."

if command -v pgrep >/dev/null 2>&1 && pgrep -x monoryx >/dev/null 2>&1; then
    pkill -x monoryx >/dev/null 2>&1 || true
    sleep 1
fi

rm -f "$BIN_DIR/monoryx" "$BIN_DIR/monoryx-updater"
rm -f "$APP_DIR/monoryx.desktop"
rm -f "$ICON_DIR/monoryx.png"
rm -f "$PIXMAP_DIR/monoryx.png"
rm -rf "$SUPPORT_DIR"

if command -v xdg-user-dir >/dev/null 2>&1 && [ "$(id -u)" -ne 0 ]; then
    DESKTOP_DIR="$(xdg-user-dir DESKTOP 2>/dev/null || true)"
    if [ -n "$DESKTOP_DIR" ]; then
        rm -f "$DESKTOP_DIR/monoryx.desktop"
    fi
fi
rm -f "$HOME/Desktop/monoryx.desktop"

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$APP_DIR" 2>/dev/null || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$DATA_DIR/icons/hicolor" >/dev/null 2>&1 || true
fi

echo "MONORYX has been uninstalled."
