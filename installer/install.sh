#!/usr/bin/env bash
if [ -z "${BASH_VERSION:-}" ]; then
    if command -v bash >/dev/null 2>&1; then
        exec bash "$0" "$@"
    fi
    printf 'Error: bash is required to run this installer.\n' >&2
    exit 1
fi

set -euo pipefail

APP_NAME="MONORYX"
BIN_NAME="monoryx"
REPO="DemonZ-Development/Monoryx"
DEFAULT_VERSION="1.8.0"
MIN_GLIBC="2.35"
UPDATES_API_URL="https://demonz.org/api/projects/monoryx/updates?platform=linux"

TARGET_VERSION="${MONORYX_VERSION:-$DEFAULT_VERSION}"
USE_LATEST=0
FORCE_SYSTEM=0
CUSTOM_PREFIX="${PREFIX:-}"
INSTALL_DESKTOP="auto"
CONFIGURE_PATH=1
INSTALL_DEPS="ask"
AUTO_LAUNCH="ask"
ASSUME_YES=0
DO_UNINSTALL=0
STAGE_DIR=""

if [ -t 1 ] && [ -z "${NO_COLOR:-}" ] && [ "${TERM:-dumb}" != "dumb" ]; then
    C_RESET=$'\033[0m'
    C_BOLD=$'\033[1m'
    C_DIM=$'\033[2m'
    C_CYAN=$'\033[38;5;75m'
    C_ACCENT=$'\033[38;5;111m'
    C_GREEN=$'\033[38;5;78m'
    C_YELLOW=$'\033[38;5;221m'
    C_RED=$'\033[38;5;203m'
else
    C_RESET=""
    C_BOLD=""
    C_DIM=""
    C_CYAN=""
    C_ACCENT=""
    C_GREEN=""
    C_YELLOW=""
    C_RED=""
fi

cleanup() {
    if [ -n "$STAGE_DIR" ] && [ -d "$STAGE_DIR" ]; then
        rm -rf "$STAGE_DIR"
    fi
}
trap cleanup EXIT

print_banner() {
    printf '\n'
    printf '%s%s  ◆ MONORYX Linux Installer%s %s(v%s)%s\n' \
        "$C_BOLD" "$C_ACCENT" "$C_RESET" "$C_DIM" "$TARGET_VERSION" "$C_RESET"
    printf '%s  Minecraft, without the clutter. Native Rust launcher.%s\n' "$C_DIM" "$C_RESET"
    printf '%s  ──────────────────────────────────────────────────────%s\n\n' "$C_DIM" "$C_RESET"
}

step() {
    printf '%s[%s]%s %s%s%s\n' "$C_CYAN" "$1" "$C_RESET" "$C_BOLD" "$2" "$C_RESET"
}

info() {
    printf '  %s→%s %s\n' "$C_ACCENT" "$C_RESET" "$1"
}

ok() {
    printf '  %s✓%s %s\n' "$C_GREEN" "$C_RESET" "$1"
}

warn() {
    printf '  %s!%s %s\n' "$C_YELLOW" "$C_RESET" "$1"
}

fail() {
    printf '  %s✗ %s%s\n' "$C_RED" "$1" "$C_RESET" >&2
    exit 1
}

has_tty() {
    [ -t 1 ] && { [ -t 0 ] || [ -r /dev/tty ]; }
}

prompt_yes_no() {
    local prompt="$1"
    local default_yes="$2"
    if [ "$ASSUME_YES" -eq 1 ]; then
        return 0
    fi
    if ! has_tty; then
        [ "$default_yes" = "y" ]
        return
    fi
    local hint="[y/N]"
    if [ "$default_yes" = "y" ]; then
        hint="[Y/n]"
    fi
    local reply=""
    printf '  %s?%s %s %s ' "$C_ACCENT" "$C_RESET" "$prompt" "$hint"
    if [ -t 0 ]; then
        IFS= read -r reply || true
    elif [ -r /dev/tty ]; then
        IFS= read -r reply </dev/tty || true
    fi
    case "$reply" in
        [Yy]|[Yy][Ee][Ss]) return 0 ;;
        [Nn]|[Nn][Oo]) return 1 ;;
        "") [ "$default_yes" = "y" ]; return ;;
        *) return 1 ;;
    esac
}

usage() {
    cat <<EOF
Usage: $0 [OPTIONS]

Options:
  --version <ver>       Install a specific release version (default: $DEFAULT_VERSION)
  --latest              Resolve and install the latest Linux release
  --system              Install system-wide to /usr/local (uses sudo if needed)
  --prefix <dir>        Install into a custom prefix directory
  --desktop             Always create a ~/Desktop launcher shortcut
  --no-desktop          Skip creating a ~/Desktop launcher shortcut
  --no-path             Do not update shell profile PATH
  --install-deps        Automatically install missing system libraries
  --skip-deps           Skip system library dependency installation
  --launch              Launch MONORYX immediately after installation
  --no-launch           Do not prompt to launch MONORYX after installation
  -y, --yes             Run non-interactively using recommended defaults
  --uninstall           Uninstall MONORYX from the target prefix
  -h, --help            Show this help message
EOF
}

parse_args() {
    while [ "$#" -gt 0 ]; do
        case "$1" in
            --version)
                [ "$#" -ge 2 ] || fail "Missing value for --version"
                TARGET_VERSION="${2#v}"
                USE_LATEST=0
                shift 2
                ;;
            --latest)
                USE_LATEST=1
                shift
                ;;
            --system)
                FORCE_SYSTEM=1
                shift
                ;;
            --prefix)
                [ "$#" -ge 2 ] || fail "Missing value for --prefix"
                CUSTOM_PREFIX="$2"
                shift 2
                ;;
            --desktop)
                INSTALL_DESKTOP="yes"
                shift
                ;;
            --no-desktop)
                INSTALL_DESKTOP="no"
                shift
                ;;
            --no-path)
                CONFIGURE_PATH=0
                shift
                ;;
            --install-deps)
                INSTALL_DEPS="yes"
                shift
                ;;
            --skip-deps)
                INSTALL_DEPS="no"
                shift
                ;;
            --launch)
                AUTO_LAUNCH="yes"
                shift
                ;;
            --no-launch)
                AUTO_LAUNCH="no"
                shift
                ;;
            -y|--yes)
                ASSUME_YES=1
                shift
                ;;
            --uninstall)
                DO_UNINSTALL=1
                shift
                ;;
            -h|--help)
                usage
                exit 0
                ;;
            *)
                fail "Unknown option: $1 (use --help for usage)"
                ;;
        esac
    done
}

resolve_dirs() {
    if [ "$(id -u)" -eq 0 ] || [ "$FORCE_SYSTEM" -eq 1 ]; then
        if [ -n "$CUSTOM_PREFIX" ]; then
            PREFIX_DIR="$CUSTOM_PREFIX"
        else
            PREFIX_DIR="/usr/local"
        fi
        BIN_DIR="$PREFIX_DIR/bin"
        DATA_DIR="$PREFIX_DIR/share"
    else
        if [ -n "$CUSTOM_PREFIX" ]; then
            PREFIX_DIR="$CUSTOM_PREFIX"
        else
            PREFIX_DIR="$HOME/.local"
        fi
        BIN_DIR="$PREFIX_DIR/bin"
        DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
    fi
    APP_DIR="$DATA_DIR/applications"
    ICON_DIR="$DATA_DIR/icons/hicolor/128x128/apps"
    PIXMAP_DIR="$DATA_DIR/pixmaps"
    SUPPORT_DIR="$DATA_DIR/monoryx-installer"
}

resolve_desktop_dir() {
    local target_home="$HOME"
    if [ "$(id -u)" -eq 0 ] && [ -n "${SUDO_USER:-}" ]; then
        target_home="$(eval printf '%s' "~$SUDO_USER")"
    fi
    if command -v xdg-user-dir >/dev/null 2>&1 && [ "$(id -u)" -ne 0 ]; then
        local xdg_desk=""
        xdg_desk="$(xdg-user-dir DESKTOP 2>/dev/null || true)"
        if [ -n "$xdg_desk" ] && [ -d "$xdg_desk" ]; then
            printf '%s\n' "$xdg_desk"
            return 0
        fi
    fi
    if [ -d "$target_home/Desktop" ]; then
        printf '%s\n' "$target_home/Desktop"
        return 0
    fi
    return 1
}

version_ge() {
    local current="$1"
    local minimum="$2"
    [ "$(printf '%s\n%s\n' "$minimum" "$current" | sort -V | head -n 1)" = "$minimum" ]
}

detect_glibc_version() {
    local ver=""
    if command -v getconf >/dev/null 2>&1; then
        ver="$(getconf GNU_LIBC_VERSION 2>/dev/null | awk '{print $2}' || true)"
    fi
    if [ -z "$ver" ] && command -v ldd >/dev/null 2>&1; then
        ver="$(ldd --version 2>&1 | head -n 1 | grep -oE '[0-9]+\.[0-9]+(\.[0-9]+)?' | tail -n 1 || true)"
    fi
    printf '%s\n' "$ver"
}

check_platform() {
    step "1/5" "Checking system compatibility"
    local os_name=""
    local arch_name=""
    os_name="$(uname -s)"
    arch_name="$(uname -m)"

    if [ "$os_name" != "Linux" ]; then
        fail "This installer is for Linux only (detected: $os_name)."
    fi

    case "$arch_name" in
        x86_64|amd64)
            ok "Architecture: $arch_name (x64)"
            ;;
        *)
            fail "Prebuilt Linux binaries require x86_64/amd64 (detected: $arch_name). Build from source with: cargo build --release --bin monoryx"
            ;;
    esac

    local glibc_ver=""
    glibc_ver="$(detect_glibc_version)"
    if [ -n "$glibc_ver" ]; then
        if ! version_ge "$glibc_ver" "$MIN_GLIBC"; then
            fail "Detected glibc $glibc_ver, but MONORYX requires glibc $MIN_GLIBC or newer (Ubuntu 22.04+, Debian 12+)."
        fi
        ok "glibc $glibc_ver detected (minimum $MIN_GLIBC)"
    else
        warn "Could not detect glibc version; continuing."
    fi
}

download_file() {
    local url="$1"
    local dest="$2"
    local show_progress="${3:-0}"

    if command -v curl >/dev/null 2>&1; then
        if [ "$show_progress" -eq 1 ] && [ -t 1 ]; then
            curl -fL --retry 3 --connect-timeout 15 --progress-bar "$url" -o "$dest"
        else
            curl -fsSL --retry 3 --connect-timeout 15 "$url" -o "$dest"
        fi
        return $?
    fi

    if command -v wget >/dev/null 2>&1; then
        if [ "$show_progress" -eq 1 ] && [ -t 1 ]; then
            wget -q --show-progress --tries=3 --timeout=15 "$url" -O "$dest"
        else
            wget -q --tries=3 --timeout=15 "$url" -O "$dest"
        fi
        return $?
    fi

    if command -v python3 >/dev/null 2>&1; then
        python3 - "$url" "$dest" <<'PY'
import sys, urllib.request
urllib.request.urlretrieve(sys.argv[1], sys.argv[2])
PY
        return $?
    fi

    fail "Neither curl, wget, nor python3 is installed to download MONORYX."
}

fetch_text() {
    local url="$1"
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL --retry 2 --connect-timeout 10 "$url" 2>/dev/null || true
    elif command -v wget >/dev/null 2>&1; then
        wget -qO- --tries=2 --timeout=10 "$url" 2>/dev/null || true
    elif command -v python3 >/dev/null 2>&1; then
        python3 - "$url" <<'PY' 2>/dev/null || true
import sys, urllib.request
with urllib.request.urlopen(sys.argv[1], timeout=10) as r:
    print(r.read().decode("utf-8", "replace"))
PY
    fi
}

compute_sha256() {
    local file="$1"
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$file" | awk '{print tolower($1)}'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$file" | awk '{print tolower($1)}'
    elif command -v openssl >/dev/null 2>&1; then
        openssl dgst -sha256 "$file" | awk '{print tolower($NF)}'
    elif command -v python3 >/dev/null 2>&1; then
        python3 - "$file" <<'PY'
import hashlib, sys
h = hashlib.sha256()
with open(sys.argv[1], "rb") as f:
    for chunk in iter(lambda: f.read(65536), b""):
        h.update(chunk)
print(h.hexdigest().lower())
PY
    else
        printf ''
    fi
}

resolve_latest_version() {
    local resolved=""
    local demonz_json=""
    demonz_json="$(fetch_text "$UPDATES_API_URL")"
    if [ -n "$demonz_json" ]; then
        resolved="$(printf '%s' "$demonz_json" | grep -oE '"latest_version"[[:space:]]*:[[:space:]]*"v?[0-9]+\.[0-9]+\.[0-9]+"' | head -n 1 | sed -E 's/.*"v?([0-9]+\.[0-9]+\.[0-9]+)"/\1/' || true)"
    fi
    if [ -z "$resolved" ]; then
        local gh_json=""
        gh_json="$(fetch_text "https://api.github.com/repos/$REPO/releases/latest")"
        if [ -n "$gh_json" ]; then
            resolved="$(printf '%s' "$gh_json" | grep -oE '"tag_name"[[:space:]]*:[[:space:]]*"v?[0-9]+\.[0-9]+\.[0-9]+"' | head -n 1 | sed -E 's/.*"v?([0-9]+\.[0-9]+\.[0-9]+)"/\1/' || true)"
        fi
    fi
    printf '%s\n' "$resolved"
}

extract_expected_hash() {
    local sums_file="$1"
    local archive_name="$2"
    awk -v target="$archive_name" '
        {
            hash = $1
            name = $2
            sub(/^\*/, "", name)
            if (name == target && hash ~ /^[0-9a-fA-F]{64}$/) {
                print tolower(hash)
                exit
            }
        }
    ' "$sums_file"
}

acquire_payload() {
    local script_path="${BASH_SOURCE[0]:-}"
    local script_dir=""
    if [ -n "$script_path" ] && [ -e "$script_path" ]; then
        script_dir="$(cd "$(dirname "$script_path")" && pwd)"
    fi

    EXE_SRC=""
    UPDATER_SRC=""
    ICON_SRC=""
    UNINSTALL_SRC=""

    if [ -n "$script_dir" ] && [ -f "$script_dir/monoryx" ]; then
        EXE_SRC="$script_dir/monoryx"
        [ -f "$script_dir/monoryx-updater" ] && UPDATER_SRC="$script_dir/monoryx-updater"
        [ -f "$script_dir/assets/icon.png" ] && ICON_SRC="$script_dir/assets/icon.png"
        [ -z "$ICON_SRC" ] && [ -f "$script_dir/icon.png" ] && ICON_SRC="$script_dir/icon.png"
        [ -f "$script_dir/uninstall.sh" ] && UNINSTALL_SRC="$script_dir/uninstall.sh"
    elif [ -n "$script_dir" ] && [ -f "$script_dir/target/release/monoryx" ]; then
        EXE_SRC="$script_dir/target/release/monoryx"
        [ -f "$script_dir/target/release/monoryx-updater" ] && UPDATER_SRC="$script_dir/target/release/monoryx-updater"
        [ -f "$script_dir/assets/icon.png" ] && ICON_SRC="$script_dir/assets/icon.png"
        [ -f "$script_dir/installer/uninstall.sh" ] && UNINSTALL_SRC="$script_dir/installer/uninstall.sh"
    elif [ -n "$script_dir" ] && [ -f "$script_dir/../target/release/monoryx" ]; then
        EXE_SRC="$script_dir/../target/release/monoryx"
        [ -f "$script_dir/../target/release/monoryx-updater" ] && UPDATER_SRC="$script_dir/../target/release/monoryx-updater"
        [ -f "$script_dir/../assets/icon.png" ] && ICON_SRC="$script_dir/../assets/icon.png"
        [ -f "$script_dir/uninstall.sh" ] && UNINSTALL_SRC="$script_dir/uninstall.sh"
    elif [ -f "./monoryx" ]; then
        EXE_SRC="./monoryx"
        [ -f "./monoryx-updater" ] && UPDATER_SRC="./monoryx-updater"
        [ -f "./assets/icon.png" ] && ICON_SRC="./assets/icon.png"
        [ -z "$ICON_SRC" ] && [ -f "./icon.png" ] && ICON_SRC="./icon.png"
        [ -f "./uninstall.sh" ] && UNINSTALL_SRC="./uninstall.sh"
    fi

    if [ -n "$EXE_SRC" ]; then
        step "2/5" "Using local MONORYX binary"
        ok "Found $EXE_SRC"
        step "3/5" "Skipping remote download (local package)"
        return 0
    fi

    if [ "$USE_LATEST" -eq 1 ]; then
        info "Resolving latest Linux release version..."
        local latest=""
        latest="$(resolve_latest_version)"
        if [ -n "$latest" ]; then
            TARGET_VERSION="$latest"
            ok "Latest Linux version: v$TARGET_VERSION"
        else
            warn "Could not resolve latest version remotely; using v$TARGET_VERSION"
        fi
    fi

    step "2/5" "Downloading MONORYX v$TARGET_VERSION for Linux"
    STAGE_DIR="$(mktemp -d)"
    local archive_name="monoryx-v${TARGET_VERSION}-linux-x64.tar.gz"
    local base_url="https://github.com/$REPO/releases/download/v${TARGET_VERSION}"
    local archive_path="$STAGE_DIR/$archive_name"
    local sums_path="$STAGE_DIR/SHA256SUMS.txt"

    if ! download_file "$base_url/$archive_name" "$archive_path" 1; then
        if [ "$USE_LATEST" -eq 0 ]; then
            local fallback_ver=""
            fallback_ver="$(resolve_latest_version)"
            if [ -n "$fallback_ver" ] && [ "$fallback_ver" != "$TARGET_VERSION" ]; then
                warn "v$TARGET_VERSION archive unavailable; switching to latest v$fallback_ver"
                TARGET_VERSION="$fallback_ver"
                archive_name="monoryx-v${TARGET_VERSION}-linux-x64.tar.gz"
                base_url="https://github.com/$REPO/releases/download/v${TARGET_VERSION}"
                archive_path="$STAGE_DIR/$archive_name"
                download_file "$base_url/$archive_name" "$archive_path" 1 || fail "Failed to download $archive_name"
            else
                fail "Failed to download $base_url/$archive_name"
            fi
        else
            fail "Failed to download $base_url/$archive_name"
        fi
    fi
    ok "Downloaded $archive_name"

    step "3/5" "Verifying SHA-256 checksum & extracting package"
    local sums_ok=0
    if download_file "$base_url/SHA256SUMS.txt" "$sums_path" 0 2>/dev/null; then
        sums_ok=1
    elif download_file "$base_url/${archive_name}.sha256" "$sums_path" 0 2>/dev/null; then
        sums_ok=1
    fi

    if [ "$sums_ok" -eq 1 ] && [ -s "$sums_path" ]; then
        local expected_hash=""
        local actual_hash=""
        expected_hash="$(extract_expected_hash "$sums_path" "$archive_name")"
        actual_hash="$(compute_sha256 "$archive_path")"
        if [ -n "$expected_hash" ] && [ -n "$actual_hash" ]; then
            if [ "$expected_hash" != "$actual_hash" ]; then
                fail "SHA-256 mismatch for $archive_name (expected $expected_hash, got $actual_hash)"
            fi
            ok "SHA-256 verified (${actual_hash:0:12}...)"
        else
            warn "SHA-256 manifest present without matching entry; skipping strict check"
        fi
    else
        warn "No SHA-256 manifest published for v$TARGET_VERSION; skipping checksum check"
    fi

    mkdir -p "$STAGE_DIR/pkg"
    tar -xzf "$archive_path" -C "$STAGE_DIR/pkg" || fail "Failed to extract $archive_name"
    [ -f "$STAGE_DIR/pkg/monoryx" ] || fail "Extracted archive is missing the monoryx binary"

    EXE_SRC="$STAGE_DIR/pkg/monoryx"
    [ -f "$STAGE_DIR/pkg/monoryx-updater" ] && UPDATER_SRC="$STAGE_DIR/pkg/monoryx-updater"
    [ -f "$STAGE_DIR/pkg/assets/icon.png" ] && ICON_SRC="$STAGE_DIR/pkg/assets/icon.png"
    [ -z "$ICON_SRC" ] && [ -f "$STAGE_DIR/pkg/icon.png" ] && ICON_SRC="$STAGE_DIR/pkg/icon.png"
    [ -f "$STAGE_DIR/pkg/uninstall.sh" ] && UNINSTALL_SRC="$STAGE_DIR/pkg/uninstall.sh"
}

stop_running_monoryx() {
    if command -v pgrep >/dev/null 2>&1 && pgrep -x "$BIN_NAME" >/dev/null 2>&1; then
        warn "Existing MONORYX process detected; closing it before updating"
        pkill -x "$BIN_NAME" >/dev/null 2>&1 || true
        sleep 1
    fi
}

write_desktop_file() {
    local dest="$1"
    cat <<EOF > "$dest"
[Desktop Entry]
Name=$APP_NAME
GenericName=Minecraft Launcher
Comment=Minecraft, without the clutter. Lightweight native launcher.
Exec="$BIN_DIR/$BIN_NAME" %u
Icon=$BIN_NAME
Terminal=false
Type=Application
Categories=Game;
Keywords=Minecraft;Launcher;Java;Mods;
StartupNotify=true
StartupWMClass=$BIN_NAME
MimeType=x-scheme-handler/monoryx;
EOF
}

trust_desktop_file() {
    local desktop_file="$1"
    if command -v gio >/dev/null 2>&1; then
        gio set "$desktop_file" metadata::trusted true 2>/dev/null || true
        if command -v sha256sum >/dev/null 2>&1; then
            local xfce_hash=""
            xfce_hash="$(sha256sum "$desktop_file" | awk '{print $1}')"
            gio set "$desktop_file" metadata::xfce-exe-checksum "$xfce_hash" 2>/dev/null || true
        fi
    fi
}

install_files() {
    step "4/5" "Installing binary, icon & desktop integration"
    stop_running_monoryx

    mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_DIR" "$SUPPORT_DIR"
    install -m 755 "$EXE_SRC" "$BIN_DIR/$BIN_NAME"
    if [ -n "$UPDATER_SRC" ] && [ -f "$UPDATER_SRC" ]; then
        install -m 755 "$UPDATER_SRC" "$BIN_DIR/monoryx-updater"
    fi
    ok "Binary installed at $BIN_DIR/$BIN_NAME"

    if [ -n "$ICON_SRC" ] && [ -f "$ICON_SRC" ]; then
        install -m 644 "$ICON_SRC" "$ICON_DIR/$BIN_NAME.png"
        if mkdir -p "$PIXMAP_DIR" 2>/dev/null && [ -w "$PIXMAP_DIR" ]; then
            install -m 644 "$ICON_SRC" "$PIXMAP_DIR/$BIN_NAME.png"
        fi
        ok "Application icon installed"
    fi

    if [ -n "$UNINSTALL_SRC" ] && [ -f "$UNINSTALL_SRC" ]; then
        install -m 755 "$UNINSTALL_SRC" "$SUPPORT_DIR/uninstall.sh"
    fi

    write_desktop_file "$APP_DIR/$BIN_NAME.desktop"
    chmod 644 "$APP_DIR/$BIN_NAME.desktop"
    ok "Applications menu entry created at $APP_DIR/$BIN_NAME.desktop"

    CREATED_DESKTOP_SHORTCUT=""
    if [ "$INSTALL_DESKTOP" != "no" ]; then
        local desktop_dir=""
        desktop_dir="$(resolve_desktop_dir || true)"
        if [ -n "$desktop_dir" ]; then
            if [ "$(id -u)" -ne 0 ] || [ "$INSTALL_DESKTOP" = "yes" ]; then
                write_desktop_file "$desktop_dir/$BIN_NAME.desktop"
                chmod 755 "$desktop_dir/$BIN_NAME.desktop"
                if [ "$(id -u)" -eq 0 ] && [ -n "${SUDO_USER:-}" ]; then
                    chown "$SUDO_USER:$SUDO_USER" "$desktop_dir/$BIN_NAME.desktop" 2>/dev/null || true
                fi
                trust_desktop_file "$desktop_dir/$BIN_NAME.desktop"
                CREATED_DESKTOP_SHORTCUT="$desktop_dir/$BIN_NAME.desktop"
                ok "Desktop shortcut created at $CREATED_DESKTOP_SHORTCUT"
            fi
        fi
    fi

    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$APP_DIR" 2>/dev/null || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -f -t "$DATA_DIR/icons/hicolor" >/dev/null 2>&1 || true
    fi
    if command -v xdg-mime >/dev/null 2>&1; then
        xdg-mime default "$BIN_NAME.desktop" x-scheme-handler/monoryx 2>/dev/null || true
    fi
}

detect_pkg_manager() {
    if command -v apt-get >/dev/null 2>&1; then
        printf 'apt\n'
    elif command -v dnf >/dev/null 2>&1; then
        printf 'dnf\n'
    elif command -v pacman >/dev/null 2>&1; then
        printf 'pacman\n'
    elif command -v zypper >/dev/null 2>&1; then
        printf 'zypper\n'
    else
        printf 'unknown\n'
    fi
}

find_ldconfig() {
    local candidate=""
    for candidate in "$(command -v ldconfig 2>/dev/null || true)" /sbin/ldconfig /usr/sbin/ldconfig; do
        if [ -n "$candidate" ] && [ -x "$candidate" ]; then
            printf '%s\n' "$candidate"
            return 0
        fi
    done
    return 1
}

apt_alsa_pkg() {
    if apt-cache show libasound2t64 >/dev/null 2>&1; then
        printf 'libasound2t64\n'
    else
        printf 'libasound2\n'
    fi
}

install_cmd_for_manager() {
    case "$1" in
        apt)
            local alsa_pkg=""
            alsa_pkg="$(apt_alsa_pkg)"
            printf 'sudo apt-get update && sudo apt-get install -y %s libudev1 libdbus-1-3 libx11-6 libx11-xcb1 libxcursor1 libxi6 libxrandr2 libxrender1 libwayland-client0 libwayland-egl1 libxkbcommon0 libxkbcommon-x11-0 libgl1 libegl1 libgl1-mesa-dri\n' "$alsa_pkg"
            ;;
        dnf)
            printf 'sudo dnf install -y alsa-lib systemd-libs dbus-libs libX11 libX11-xcb libXcursor libXi libXrandr libXrender wayland-client wayland-egl libxkbcommon libxkbcommon-x11 mesa-libGL mesa-libEGL mesa-dri-drivers\n'
            ;;
        pacman)
            printf 'sudo pacman -S --needed alsa-lib systemd-libs dbus libx11 libxcursor libxi libxrandr libxrender wayland libxkbcommon libxkbcommon-x11 libglvnd mesa\n'
            ;;
        zypper)
            printf 'sudo zypper install -y libasound2 libudev1 libdbus-1-3 libX11-6 libX11-xcb1 libXcursor1 libXi6 libXrandr2 libXrender1 libwayland-client0 libwayland-egl1 libxkbcommon0 libxkbcommon-x11-0 Mesa-libGL1 Mesa-libEGL1\n'
            ;;
        *)
            printf ''
            ;;
    esac
}

run_pkg_install() {
    local mgr="$1"
    local sudo_prefix=""
    if [ "$(id -u)" -ne 0 ]; then
        command -v sudo >/dev/null 2>&1 || return 1
        if [ -t 0 ]; then
            sudo_prefix="sudo"
        elif sudo -n true >/dev/null 2>&1; then
            sudo_prefix="sudo -n"
        elif [ -t 1 ] && [ -r /dev/tty ]; then
            sudo -v </dev/tty >/dev/tty 2>&1 || return 1
            sudo_prefix="sudo -n"
        else
            return 1
        fi
    fi
    case "$mgr" in
        apt)
            local alsa_pkg=""
            alsa_pkg="$(apt_alsa_pkg)"
            $sudo_prefix apt-get update -o Acquire::Retries=3
            $sudo_prefix apt-get install -y "$alsa_pkg" libudev1 libdbus-1-3 libx11-6 libx11-xcb1 libxcursor1 libxi6 libxrandr2 libxrender1 libwayland-client0 libwayland-egl1 libxkbcommon0 libxkbcommon-x11-0 libgl1 libegl1 libgl1-mesa-dri
            ;;
        dnf)
            $sudo_prefix dnf install -y alsa-lib systemd-libs dbus-libs libX11 libX11-xcb libXcursor libXi libXrandr libXrender wayland-client wayland-egl libxkbcommon libxkbcommon-x11 mesa-libGL mesa-libEGL mesa-dri-drivers
            ;;
        pacman)
            $sudo_prefix pacman -S --noconfirm --needed alsa-lib systemd-libs dbus libx11 libxcursor libxi libxrandr libxrender wayland libxkbcommon libxkbcommon-x11 libglvnd mesa
            ;;
        zypper)
            $sudo_prefix zypper install -y libasound2 libudev1 libdbus-1-3 libX11-6 libX11-xcb1 libXcursor1 libXi6 libXrandr2 libXrender1 libwayland-client0 libwayland-egl1 libxkbcommon0 libxkbcommon-x11-0 Mesa-libGL1 Mesa-libEGL1
            ;;
        *)
            return 1
            ;;
    esac
}

check_runtime_deps() {
    step "5/5" "Checking runtime libraries & PATH"
    local missing_libs=()

    if command -v ldd >/dev/null 2>&1; then
        local ldd_missing=""
        ldd_missing="$(ldd "$BIN_DIR/$BIN_NAME" 2>/dev/null | awk '/=> not found/ {print $1}' || true)"
        if [ -n "$ldd_missing" ]; then
            while IFS= read -r lib; do
                [ -n "$lib" ] && missing_libs+=("$lib")
            done <<< "$ldd_missing"
        fi
    fi

    local ldconfig_bin=""
    local ld_cache=""
    ldconfig_bin="$(find_ldconfig || true)"
    if [ -n "$ldconfig_bin" ]; then
        ld_cache="$("$ldconfig_bin" -p 2>/dev/null || true)"
    fi
    if [ -n "$ld_cache" ]; then
        local required_libs="libdbus-1.so.3 libGL.so.1 libEGL.so.1 libX11.so.6 libX11-xcb.so.1 libXcursor.so.1 libXi.so.6 libXrender.so.1 libxkbcommon.so.0 libxkbcommon-x11.so.0"
        if [ -n "${WAYLAND_DISPLAY:-}" ]; then
            required_libs="$required_libs libwayland-client.so.0 libwayland-egl.so.1"
        fi
        for so in $required_libs; do
            if ! printf '%s' "$ld_cache" | grep -Fq "$so"; then
                case " ${missing_libs[*]} " in
                    *" $so "*) ;;
                    *) missing_libs+=("$so") ;;
                esac
            fi
        done
    fi

    if [ "${#missing_libs[@]}" -gt 0 ]; then
        warn "Missing runtime libraries detected: ${missing_libs[*]}"
        local mgr=""
        local install_cmd=""
        mgr="$(detect_pkg_manager)"
        install_cmd="$(install_cmd_for_manager "$mgr")"
        if [ -n "$install_cmd" ]; then
            if [ "$INSTALL_DEPS" = "yes" ] || { [ "$INSTALL_DEPS" = "ask" ] && [ "$ASSUME_YES" -eq 1 ] && { [ "$(id -u)" -eq 0 ] || has_tty || sudo -n true >/dev/null 2>&1; }; } || { [ "$INSTALL_DEPS" = "ask" ] && has_tty && [ "$ASSUME_YES" -eq 0 ] && prompt_yes_no "Install missing runtime libraries via $mgr now?" "y"; }; then
                if run_pkg_install "$mgr"; then
                    ok "Runtime libraries installed"
                else
                    warn "Could not install libraries automatically. Run manually:"
                    printf '    %s\n' "$install_cmd"
                fi
            else
                info "Install required runtime libraries before launching:"
                printf '    %s\n' "$install_cmd"
            fi
        fi
    else
        ok "All core runtime shared libraries are available"
    fi
}

ensure_path() {
    PATH_UPDATED_FILE=""
    PATH_IN_CURRENT=1
    if printf '%s' ":$PATH:" | grep -Fq ":$BIN_DIR:"; then
        ok "$BIN_DIR is already in PATH"
        return 0
    fi

    PATH_IN_CURRENT=0
    if [ "$CONFIGURE_PATH" -eq 1 ] && [ "$BIN_DIR" = "$HOME/.local/bin" ]; then
        local export_line='export PATH="$HOME/.local/bin:$PATH"'
        for rc_file in "$HOME/.profile" "$HOME/.bashrc" "$HOME/.zshrc"; do
            if [ -f "$rc_file" ] || [ "$rc_file" = "$HOME/.profile" ]; then
                if ! grep -Fq '.local/bin' "$rc_file" 2>/dev/null; then
                    printf '\n%s\n' "$export_line" >> "$rc_file"
                    [ -z "$PATH_UPDATED_FILE" ] && PATH_UPDATED_FILE="$rc_file"
                fi
            fi
        done
        if [ -n "$PATH_UPDATED_FILE" ]; then
            ok "Added ~/.local/bin to PATH in $PATH_UPDATED_FILE"
        else
            ok "~/.local/bin is already configured in your shell profile"
        fi
    else
        warn "$BIN_DIR is not in your current PATH"
    fi
}

print_summary() {
    printf '\n'
    printf '%s%s  ✓ MONORYX v%s installed successfully!%s\n' "$C_BOLD" "$C_GREEN" "$TARGET_VERSION" "$C_RESET"
    printf '    %sBinary:%s   %s/%s\n' "$C_DIM" "$C_RESET" "$BIN_DIR" "$BIN_NAME"
    printf '    %sMenu:%s     %s/%s.desktop\n' "$C_DIM" "$C_RESET" "$APP_DIR" "$BIN_NAME"
    if [ -n "${CREATED_DESKTOP_SHORTCUT:-}" ]; then
        printf '    %sDesktop:%s  %s\n' "$C_DIM" "$C_RESET" "$CREATED_DESKTOP_SHORTCUT"
    fi
    if [ -f "$SUPPORT_DIR/uninstall.sh" ]; then
        printf '    %sRemove:%s   %s/uninstall.sh\n' "$C_DIM" "$C_RESET" "$SUPPORT_DIR"
    fi
    printf '\n'
    if [ "$PATH_IN_CURRENT" -eq 0 ]; then
        info "Run now with: $BIN_DIR/$BIN_NAME"
        if [ -n "$PATH_UPDATED_FILE" ]; then
            info "Or reload your shell to use 'monoryx': source $PATH_UPDATED_FILE"
        else
            info "Add to PATH: export PATH=\"$BIN_DIR:\$PATH\""
        fi
    else
        info "Launch from your applications menu or run: $BIN_NAME"
    fi
    printf '\n'
}

maybe_launch() {
    if [ "$AUTO_LAUNCH" = "no" ]; then
        return 0
    fi
    if [ -z "${DISPLAY:-}" ] && [ -z "${WAYLAND_DISPLAY:-}" ]; then
        return 0
    fi
    if [ "$AUTO_LAUNCH" = "yes" ] || { has_tty && [ "$ASSUME_YES" -eq 0 ] && prompt_yes_no "Launch MONORYX now?" "n"; }; then
        info "Starting MONORYX..."
        local launch_log=""
        launch_log="$(mktemp "${TMPDIR:-/tmp}/monoryx-launch.XXXXXX")"
        nohup "$BIN_DIR/$BIN_NAME" </dev/null >"$launch_log" 2>&1 &
        local launch_pid=$!
        sleep 2
        if kill -0 "$launch_pid" 2>/dev/null; then
            rm -f "$launch_log"
            ok "MONORYX launched (PID $launch_pid)"
        else
            warn "MONORYX exited immediately after launch."
            if [ -s "$launch_log" ]; then
                sed 's/^/    /' "$launch_log"
            fi
            rm -f "$launch_log"
            local mgr=""
            local install_cmd=""
            mgr="$(detect_pkg_manager)"
            install_cmd="$(install_cmd_for_manager "$mgr")"
            if [ -n "$install_cmd" ]; then
                info "Ensure runtime libraries are installed:"
                printf '    %s\n' "$install_cmd"
            fi
            return 1
        fi
    fi
}

uninstall_monoryx() {
    step "1/1" "Uninstalling MONORYX from $PREFIX_DIR"
    stop_running_monoryx
    rm -f "$BIN_DIR/$BIN_NAME" "$BIN_DIR/monoryx-updater"
    rm -f "$APP_DIR/$BIN_NAME.desktop"
    rm -f "$ICON_DIR/$BIN_NAME.png"
    rm -f "$PIXMAP_DIR/$BIN_NAME.png"
    rm -rf "$SUPPORT_DIR"

    local desktop_dir=""
    desktop_dir="$(resolve_desktop_dir || true)"
    if [ -n "$desktop_dir" ]; then
        rm -f "$desktop_dir/$BIN_NAME.desktop"
    fi

    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$APP_DIR" 2>/dev/null || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -f -t "$DATA_DIR/icons/hicolor" >/dev/null 2>&1 || true
    fi
    ok "MONORYX has been removed. Launcher data in $DATA_DIR/monoryx was preserved."
}

main() {
    parse_args "$@"
    if [ "$FORCE_SYSTEM" -eq 1 ] && [ "$(id -u)" -ne 0 ]; then
        command -v sudo >/dev/null 2>&1 || fail "--system requires root or sudo"
        local self_path="${BASH_SOURCE[0]:-}"
        if [ -n "$self_path" ] && [ -f "$self_path" ]; then
            exec sudo bash "$self_path" "$@"
        fi
        fail "When piping to bash with --system, run: curl -fsSL ... | sudo bash"
    fi
    resolve_dirs
    print_banner

    if [ "$DO_UNINSTALL" -eq 1 ]; then
        uninstall_monoryx
        exit 0
    fi

    check_platform
    acquire_payload
    install_files
    check_runtime_deps
    ensure_path
    print_summary
    maybe_launch
}

main "$@"
