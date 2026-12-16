#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -lt 4 ]; then
    printf 'Usage: %s <version> <binary> <repo-root> <out-dir>\n' "$0" >&2
    exit 1
fi

VERSION="${1#v}"
BINARY_PATH="$2"
REPO_ROOT="$3"
OUT_DIR="$4"

[ -f "$BINARY_PATH" ] || { printf 'Missing binary: %s\n' "$BINARY_PATH" >&2; exit 1; }
command -v dpkg-deb >/dev/null 2>&1 || { printf 'dpkg-deb is required to build .deb packages\n' >&2; exit 1; }
command -v rpmbuild >/dev/null 2>&1 || { printf 'rpmbuild is required to build .rpm packages\n' >&2; exit 1; }

mkdir -p "$OUT_DIR"
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "$WORK_DIR"' EXIT

write_desktop_entry() {
    local dest="$1"
    cat <<'EOF' > "$dest"
[Desktop Entry]
Name=MONORYX
GenericName=Minecraft Launcher
Comment=Minecraft, without the clutter. Lightweight native launcher.
Exec=/usr/bin/monoryx %u
Icon=monoryx
Terminal=false
Type=Application
Categories=Game;
Keywords=Minecraft;Launcher;Java;Mods;
StartupNotify=true
StartupWMClass=monoryx
MimeType=x-scheme-handler/monoryx;
EOF
}

stage_tree() {
    local root="$1"
    mkdir -p \
        "$root/usr/bin" \
        "$root/usr/share/applications" \
        "$root/usr/share/icons/hicolor/128x128/apps" \
        "$root/usr/share/pixmaps" \
        "$root/usr/share/doc/monoryx"

    install -m 755 "$BINARY_PATH" "$root/usr/bin/monoryx"
    local updater_path
    updater_path="$(dirname "$BINARY_PATH")/monoryx-updater"
    if [ -f "$updater_path" ]; then
        install -m 755 "$updater_path" "$root/usr/bin/monoryx-updater"
    fi
    write_desktop_entry "$root/usr/share/applications/monoryx.desktop"
    chmod 644 "$root/usr/share/applications/monoryx.desktop"

    if [ -f "$REPO_ROOT/assets/icon.png" ]; then
        install -m 644 "$REPO_ROOT/assets/icon.png" "$root/usr/share/icons/hicolor/128x128/apps/monoryx.png"
        install -m 644 "$REPO_ROOT/assets/icon.png" "$root/usr/share/pixmaps/monoryx.png"
    fi

    for doc in README.md LICENSE CHANGELOG.md; do
        if [ -f "$REPO_ROOT/$doc" ]; then
            install -m 644 "$REPO_ROOT/$doc" "$root/usr/share/doc/monoryx/$doc"
        fi
    done
}

build_deb() {
    local deb_root="$WORK_DIR/deb"
    local deb_version=""
    local installed_size=""
    local out_deb="$OUT_DIR/monoryx-v${VERSION}-linux-x64.deb"

    deb_version="$(printf '%s' "$VERSION" | sed 's/-/~/g')"
    mkdir -p "$deb_root/DEBIAN"
    stage_tree "$deb_root"
    installed_size="$(du -sk "$deb_root/usr" | awk '{print $1}')"

    cat <<EOF > "$deb_root/DEBIAN/control"
Package: monoryx
Version: ${deb_version}
Section: games
Priority: optional
Architecture: amd64
Installed-Size: ${installed_size}
Maintainer: DemonZ Development <support@demonz.org>
Homepage: https://demonz.org/projects/monoryx
Depends: libc6 (>= 2.35), libdbus-1-3, libgcc-s1, libstdc++6, libudev1, libasound2t64 | libasound2, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrandr2, libxrender1, libwayland-client0, libwayland-egl1, libxkbcommon0, libxkbcommon-x11-0, libgl1, libegl1, libgl1-mesa-dri
Description: Lightweight Rust-native Minecraft Java Edition launcher
 MONORYX is a fast, clean native Minecraft Java Edition launcher with
 isolated instances, offline profiles, automatic Java setup, and mod
 integration.
EOF

    cat <<'EOF' > "$deb_root/DEBIAN/postinst"
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -f -t /usr/share/icons/hicolor || true
fi
if command -v xdg-mime >/dev/null 2>&1; then
    xdg-mime default monoryx.desktop x-scheme-handler/monoryx >/dev/null 2>&1 || true
fi
EOF
    cp "$deb_root/DEBIAN/postinst" "$deb_root/DEBIAN/postrm"
    chmod 755 "$deb_root/DEBIAN/postinst" "$deb_root/DEBIAN/postrm"

    dpkg-deb --root-owner-group --build "$deb_root" "$out_deb" >/dev/null
    printf 'Built %s\n' "$out_deb"
}

build_rpm() {
    local rpm_top="$WORK_DIR/rpmbuild"
    local stage_root="$WORK_DIR/rpmstage"
    local rpm_version="${VERSION%%-*}"
    local rpm_release="1"
    local out_rpm="$OUT_DIR/monoryx-v${VERSION}-linux-x64.rpm"

    if [ "$VERSION" != "$rpm_version" ]; then
        rpm_release="0.1.$(printf '%s' "${VERSION#*-}" | tr '-' '.')"
    fi

    mkdir -p "$rpm_top/BUILD" "$rpm_top/RPMS" "$rpm_top/SOURCES" "$rpm_top/SPECS" "$rpm_top/SRPMS"
    stage_tree "$stage_root"

    cat <<EOF > "$rpm_top/SPECS/monoryx.spec"
%define _build_id_links none
%global debug_package %{nil}
%global __strip /bin/true
%global __brp_check_rpaths %{nil}
%global __brp_mangle_shebangs %{nil}

Name: monoryx
Version: ${rpm_version}
Release: ${rpm_release}
Summary: Lightweight Rust-native Minecraft Java Edition launcher
License: Apache-2.0
URL: https://demonz.org/projects/monoryx
ExclusiveArch: x86_64
AutoReqProv: no
Requires: libc.so.6(GLIBC_2.35)(64bit)
Requires: libm.so.6()(64bit)
Requires: libgcc_s.so.1()(64bit)
Requires: libdbus-1.so.3()(64bit)
Requires: libudev.so.1()(64bit)
Requires: libasound.so.2()(64bit)
Requires: libX11.so.6()(64bit)
Requires: libX11-xcb.so.1()(64bit)
Requires: libXcursor.so.1()(64bit)
Requires: libXi.so.6()(64bit)
Requires: libXrandr.so.2()(64bit)
Requires: libXrender.so.1()(64bit)
Requires: libwayland-client.so.0()(64bit)
Requires: libwayland-egl.so.1()(64bit)
Requires: libxkbcommon.so.0()(64bit)
Requires: libxkbcommon-x11.so.0()(64bit)
Requires: libGL.so.1()(64bit)
Requires: libEGL.so.1()(64bit)

%description
MONORYX is a fast, clean native Minecraft Java Edition launcher with isolated
instances, offline profiles, automatic Java setup, and mod integration.

%install
rm -rf %{buildroot}
mkdir -p %{buildroot}
cp -a "${stage_root}/usr" %{buildroot}/

%post
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -f -t /usr/share/icons/hicolor || true
fi
if command -v xdg-mime >/dev/null 2>&1; then
    xdg-mime default monoryx.desktop x-scheme-handler/monoryx >/dev/null 2>&1 || true
fi

%postun
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -f -t /usr/share/icons/hicolor || true
fi

%files
%attr(0755, root, root) /usr/bin/monoryx
%attr(0755, root, root) /usr/bin/monoryx-updater
%attr(0644, root, root) /usr/share/applications/monoryx.desktop
/usr/share/icons/hicolor/128x128/apps/monoryx.png
/usr/share/pixmaps/monoryx.png
%dir /usr/share/doc/monoryx
/usr/share/doc/monoryx/*
EOF

    rpmbuild -bb --define "_topdir $rpm_top" --target x86_64 "$rpm_top/SPECS/monoryx.spec"
    local built_rpm=""
    built_rpm="$(find "$rpm_top/RPMS" -type f -name '*.rpm' | head -n 1)"
    [ -n "$built_rpm" ] || { printf 'rpmbuild produced no .rpm output\n' >&2; exit 1; }
    cp "$built_rpm" "$out_rpm"
    printf 'Built %s\n' "$out_rpm"
}

build_pkg() {
    if ! command -v zstd >/dev/null 2>&1; then
        printf 'zstd not found; skipping Arch package\n' >&2
        return 0
    fi
    local pkg_root="$WORK_DIR/pkg"
    local out_pkg="$OUT_DIR/monoryx-v${VERSION}-linux-x64.pkg.tar.zst"
    local pkg_size=""
    mkdir -p "$pkg_root"
    stage_tree "$pkg_root"
    pkg_size="$(du -sb "$pkg_root/usr" | awk '{print $1}')"

    cat <<EOF > "$pkg_root/.PKGINFO"
pkgname = monoryx
pkgbase = monoryx
pkgver = ${VERSION}-1
pkgdesc = Lightweight Rust-native Minecraft Java Edition launcher
url = https://demonz.org/projects/monoryx
builddate = $(date +%s)
packager = DemonZ Development <support@demonz.org>
size = ${pkg_size}
arch = x86_64
license = Apache-2.0
depend = glibc
depend = libdbus
depend = systemd-libs
depend = alsa-lib
depend = libx11
depend = libxcursor
depend = libxi
depend = libxrandr
depend = libxrender
depend = wayland
depend = libgl
depend = libegl
depend = libxkbcommon
depend = libxkbcommon-x11
EOF

    tar --zstd -cf "$out_pkg" -C "$pkg_root" .PKGINFO usr
    printf 'Built %s\n' "$out_pkg"
}

build_deb
build_rpm
build_pkg
