# MONORYX: Native Minecraft Java Launcher

<div align="center">

![MONORYX](assets/brand/banner.png)

### Minecraft, without the clutter.

A native Rust launcher for Minecraft Java Edition: isolated instances you can upgrade in place, Modrinth and CurseForge in one search, automatic Java, optional sandboxing, and under 30 MB of RAM while idle.

[![Release](https://img.shields.io/badge/Release-v1.8.0-success.svg)](https://demonz.org/projects/monoryx)
[![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-informational.svg)](https://demonz.org/projects/monoryx)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)
[![Source](https://img.shields.io/badge/GitHub-DemonZ--Development%2FMonoryx-black.svg)](https://github.com/DemonZ-Development/Monoryx)

[**Download for Windows**](https://demonz.org/projects/monoryx) | [**Download for macOS**](https://demonz.org/projects/monoryx) | [**Download for Linux**](https://demonz.org/projects/monoryx) | [**Full documentation**](README.md)

</div>

---

## In one paragraph

MONORYX is a single native binary (Rust, egui, OpenGL) with no Electron and no bundled browser. You create instances for exact Minecraft versions and loaders, install mods, packs, shaders, and resource packs from Modrinth and CurseForge with dependencies resolved for you, manage worlds and backups, ping and join your servers, preview skins in 3D, and read crash reports with suggested fixes. Your default `.minecraft` folder is never touched, credentials stay in the operating system keychain, and updates install inside the app on Windows and Linux.

## Highlights

- **Isolated instances, upgradeable in place.** Vanilla, Fabric, Quilt, NeoForge, Forge, and Custom Software profiles each keep their own mods, worlds, configs, and memory settings. Upgrading Minecraft version shows a compatibility report first, quarantines (never deletes) incompatible mods, and supports one-click rollback.
- **Current versions, including betas.** Releases, snapshots, and opt-in betas such as the 26.x line are listed from Mojang live metadata, and loader builds are checked live per version. Java follows the version metadata, with automatic Temurin downloads when needed.
- **Dual-source discovery.** One search across Modrinth and CurseForge with per-instance compatibility and installed badges, dependency previews through the installer, saved favourites, and a one-click Sodium + Lithium + Iris performance pack for Fabric and NeoForge.
- **Serious library management.** Installed content with search, filters, sorting, enable/disable toggles, an update scanner across both sources, a dependency tree view, Update All, and bulk handling for mods built for the wrong Minecraft version.
- **Worlds, servers, and diagnostics.** Folder and zip world imports, compressed backups with restore-as-copy, Quick Play singleplayer, a dedicated Servers page with live ping and per-server playtime, and a crash analyzer that names failing mods and offers one-click fixes.
- **Skins with a 3D studio.** Drag to rotate, scroll to zoom, Classic and Slim detection, capes and elytra. Offline skins sync across instances and can generate a `/skin url` command for SkinsRestorer servers.
- **Optional sandbox mode.** Per instance. Linux launches run in a Bubblewrap filesystem sandbox (writable only inside the instance, display sockets passed through). Windows and macOS get HOME confinement and environment scrubbing. Off by default so nothing breaks for existing setups.
- **Fourteen themes, ambient music, your layout.** Aether by default, a Frosted Aurora winter theme each December, ten more dark themes, two light themes, custom accent colors, theme share codes (`MXY1:`), system and custom fonts, text scaling, Studio UI, sidebar or icon rail layouts, and built-in ambient music (matching your theme or playing custom `.wav` tracks from `music/`, pausing when Minecraft starts).
- **A companion guide.** A deterministic avatar companion (cat, bunny, fox, owl, bear, or penguin, pickable in setup) runs an interactive tour with hands-on quests, wears seasonal accessories, greets you on Christmas, New Year, and Halloween, and presents a Playtime Wrapped summary at year end.
- **Feather footprint.** Idle memory under 30 MB (live meter in Settings, About), streamed image decoding, bounded caches, Eco Mode for game and launcher, memory trimming when games start, and background checks that back off instead of spinning.

## Visual showcase

<div align="center">

| Discover | Library |
|:---:|:---:|
| ![Discover](assets/screenshots/discover-wide.png) | ![Library](assets/screenshots/library-wide.png) |

| Worlds and backups | Servers |
|:---:|:---:|
| ![Worlds](assets/screenshots/worlds-wide.png) | ![Servers](assets/screenshots/servers-aether.png) |

| Crash analyzer | Setup wizard |
|:---:|:---:|
| ![Crash](assets/screenshots/crash.png) | ![Onboarding](assets/screenshots/onboarding-defaults.png) |

</div>

## Technical specifications

| Category | Specification |
|---|---|
| Supported loaders | Vanilla, Fabric, Quilt, NeoForge, Forge, Custom Software |
| Minecraft versions | Mojang releases, snapshots, and opt-in betas (including 26.x), checked live |
| Content sources | Modrinth API v2, CurseForge API v1 (Murmur2 fingerprint updates) |
| Java | Auto-detected runtimes plus managed Adoptium Temurin downloads matched to version metadata |
| Authentication | Microsoft OAuth device code flow, offline profiles; credentials in OS keychain |
| Sandbox | Bubblewrap on Linux (optional, per instance); HOME/environment confinement on Windows and macOS |
| Updates | In-app on Windows and Linux (`.deb`, `.rpm`, Arch `.pkg.tar.zst`, AppImage, tarball/portable), SHA-256 verified |
| Platforms | Windows 10/11 x64, macOS universal (Apple Silicon and Intel), Linux glibc 2.35+ |
| Rendering | Native egui over OpenGL, no webview |
| License | Apache License 2.0 |

## System requirements

| | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit, macOS 11, Ubuntu 22.04 or equivalent Linux | Current Windows, macOS, or Linux LTS |
| CPU | 64-bit dual core | Quad core |
| RAM | 4 GB system memory | 8 to 16 GB for large modpacks |
| Storage | 150 MB for the launcher | SSD with 10 GB+ free for instances and assets |
| Graphics | OpenGL 3.3 compatible GPU | Dedicated GPU with current drivers |

## Installation

**Windows:** run `MONORYX-Setup-1.8.0.exe`, or unzip the portable archive and run `monoryx.exe`.

**macOS:** open the `.dmg` and drag MONORYX to Applications.

**Linux:**
- Debian, Ubuntu, Mint: `sudo apt install ./monoryx-v1.8.0-linux-x64.deb`
- Fedora, openSUSE: `sudo dnf install ./monoryx-v1.8.0-linux-x64.rpm`
- Arch: `sudo pacman -U monoryx-v1.8.0-linux-x64.pkg.tar.zst`
- Any distro, one line: `curl -fsSL https://github.com/DemonZ-Development/Monoryx/releases/download/v1.8.0/monoryx-installer-linux.sh | bash`
- Or extract `monoryx-v1.8.0-linux-x64.tar.gz` and run `./install.sh`

After launch: create a profile, take or skip the guided tour, create an instance, press Play. Details, sandbox notes, upgrade steps, and troubleshooting live in [README.md](README.md) and [INSTALLATION.md](INSTALLATION.md).

## Community

- Website: [demonz.org/projects/monoryx](https://demonz.org/projects/monoryx)
- Repository: [github.com/DemonZ-Development/Monoryx](https://github.com/DemonZ-Development/Monoryx)
- Issues: [github.com/DemonZ-Development/Monoryx/issues](https://github.com/DemonZ-Development/Monoryx/issues)
- Changelog: [CHANGELOG.md](CHANGELOG.md)

## Legal

MONORYX is an independent open-source project by DemonZ Development under the Apache License 2.0. Minecraft is a trademark of Mojang Synergies AB. Not affiliated with Mojang Studios or Microsoft.
