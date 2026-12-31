# MONORYX

<div align="center">

![MONORYX](assets/brand/banner.gif)

### Minecraft, without the clutter.

A lightweight native Minecraft Java Edition launcher written in Rust. Isolated instances, Modrinth and CurseForge in one search, automatic Java, and an idle memory footprint under 30 MB.

[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.88%2B-orange.svg)](https://www.rust-lang.org/)
[![Version](https://img.shields.io/badge/Release-v1.8.2-success.svg)](https://demonz.org/projects/monoryx)
[![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-informational.svg)](https://demonz.org/projects/monoryx)

[**Download MONORYX**](https://demonz.org/projects/monoryx) | [**Installation Guide**](INSTALLATION.md) | [**Changelog**](CHANGELOG.md) | [**Marketplace Overview**](MARKETPLACE.md) | [**Issue Tracker**](https://github.com/DemonZ-Development/Monoryx/issues)

</div>

---

## Start in about a minute

1. Download the build for your system from [demonz.org/projects/monoryx](https://demonz.org/projects/monoryx) (Windows installer or portable zip, macOS `.dmg`, Linux `.deb`, `.rpm`, Arch package, or installer script).
2. Open MONORYX and finish the short setup: pick a theme, type an offline username or sign in with Microsoft, and review the memory defaults.
3. Take the guided avatar tour or skip it with `Esc`. You can replay it any time with `/tour`.
4. Create an instance: name it, choose a Minecraft version and loader, press **Play**.

MONORYX downloads the game files and a matching Java runtime for you. Your existing `.minecraft` folder is never touched. Every instance keeps its own mods, worlds, configs, resource packs, shader packs, and screenshots.

## What is new in 1.8.2

- **Window restore & music stop fix:** Restores, focuses, and reapplies the taskbar icon strictly from the UI thread when Minecraft closes or fails to launch, clears frames with the active theme background, stops background music immediately on game launch when hiding or pausing in-game, and lowers hidden repaint frequency.
- **Higher default RAM recommendation:** Scales default game RAM past 3 GB (quarter of system RAM rounded to 512 MB, capped at 6 GB — 4 GB on a 16 GB PC).
- **Java 24+ ZGC & Distant Horizons hint:** Strips removed `-XX:+ZGenerational` / `-XX:-ZGenerational` flags on Java 24+, and adds a one-click 4 GB / ZGC hint in Edit Instance when Distant Horizons is installed.
- **Minecraft 26.x / 26.4.1 support:** Resolves Java 25 automatically for 26.x releases and snapshots (and passes version metadata Java requirements to Forge/NeoForge installers).

## What is new in 1.8.0 Hearthside

- **Upgrade instances in place.** Edit an instance, choose a new Minecraft version, read the compatibility report, and upgrade. Mods built for another version get quarantined into a reversible folder instead of deleted. Worlds stay put. You can roll back the last upgrade from the same screen.
- **26.x beta versions.** Enable "Show betas" on the Instances page and the version picker lists betas alongside releases and snapshots. MONORYX checks live loader metadata for every version, so Fabric, Quilt, and NeoForge appear as soon as builds exist. Forge support follows Forge's own releases.
- **Frosted Aurora by default in December.** Fresh installs get the new Frosted Aurora theme (deep navy surfaces, ice-cyan frosted-glass accents, aurora skies, and gentle snowfall you can turn off). Existing users keep their theme and get a one-time preview offer instead.
- **A companion that shows up.** Six tour companions (Pip the cat, Mochi the bunny, Sprout the fox, Lumi the owl, Kiko the bear, Nori the penguin) can be picked in setup or Settings. Your companion wears a winter beanie in December, a Santa-style greeting on Christmas, a party hat at New Year, and a pumpkin hood on Halloween, and greets you once on the day.
- **Playtime Wrapped.** Around New Year your companion summarizes your year: hours played, most played instance, favourite server. It uses playtime MONORYX already tracks locally. Nothing leaves your computer.
- **Sandbox mode per instance.** On Linux, Bubblewrap confines the game to its instance folder, the launcher data folder, and system libraries, with a scrubbed environment. On Windows and macOS, MONORYX confines `HOME` and strips loader injection variables. Turning it on is optional because a few unusual setups prefer the open default.
- **Linux in-app updates.** Linux now updates inside the launcher like Windows. Package installs (`.deb`, `.rpm`, Arch `.pkg.tar.zst`) download, verify SHA-256, and install through the system password prompt (`pkexec`). Tarball, AppImage, and portable installs swap the binary with the built-in updater. macOS still links to the download page for now.
- **Discover and Library upgrades.** Discover shows per-instance compatibility badges, installed state, favourites you can save, and one-click collection chips. Library gains sorting, a "Needs attention" filter for mods built for another Minecraft version, and a bulk disable action after upgrades.
- **Interactive tour quests.** The tour now tracks which quests you have actually done (first instance created, first mod installed, first launch) and offers "Try it" buttons that take you to the real control.
- **Ambient background music.** Gentle built-in ambient soundtrack paired to your theme (or your own `.wav` tracks in `music/`), with a quick mute button (`♪`), `/music` command, volume slider, and automatic pause while Minecraft runs.

## Screenshots

<div align="center">

| Home (Frosted Aurora winter theme) | Discover |
|:---:|:---:|
| ![Home](assets/screenshots/home-christmas.png) | ![Discover](assets/screenshots/discover-aether.png) |

| Onboarding under aurora skies | Instances with generated banners |
|:---:|:---:|
| ![Onboarding](assets/screenshots/onboarding-christmas.png) | ![Instances](assets/screenshots/instances-christmas.png) |

| Library | Worlds and backups |
|:---:|:---:|
| ![Library](assets/screenshots/library-aether.png) | ![Worlds](assets/screenshots/worlds-aether.png) |

| Dedicated servers | Guided tour |
|:---:|:---:|
| ![Servers](assets/screenshots/servers-aether.png) | ![Tour](assets/screenshots/tour-home-aether.png) |

| Paper light theme | Emerald theme with icon rail |
|:---:|:---:|
| ![Paper Light](assets/screenshots/home-paper-light.png) | ![Emerald Rail](assets/screenshots/rail-home-emerald.png) |

</div>

## Every page, explained

| Page | What you do there |
|---|---|
| **Home** | Launch the active instance, quick-join a saved server, see playtime, recent sessions, and the latest screenshot. Pin favourites to the top. |
| **Instances** | Create and manage isolated profiles. Vanilla, Fabric, Quilt, NeoForge, Forge, or a Custom Software profile from your own version JSON and jars. Duplicate, export to `.zip` or Modrinth `.mrpack`, set per-instance RAM, JVM flags, Java path, custom icons, and sandbox mode. Upgrade the Minecraft version here with a compatibility report and rollback. |
| **Discover** | Search Modrinth and CurseForge with Minecraft version and loader filters matched to your selected instance. Install mods, modpacks, resource packs, and shaders with dependency resolution, version picking, and installed/compatible badges. Save favourites locally. |
| **Library** | Everything installed in the selected instance. Search and filter by kind and status, sort by name/size/date, enable or disable content without deleting it, run Update All, inspect the dependency tree, export a mod list, or install the one-click Sodium + Lithium + Iris performance pack on Fabric and NeoForge. |
| **Worlds and Files** | Browse saves, import world folders or `.zip` archives, create compressed backups, restore a backup as a copy, and open instance folders (`mods/`, `config/`, `saves/`, `screenshots/`, `logs/`). Quick Play launches straight into a world on 1.20 and newer. |
| **Servers** | Reads each instance `servers.dat`, pings servers live (latency, players, version, MOTD, icon), tracks time per server, and joins with one click. |
| **Skins** | 3D skin viewer with drag rotation, zoom, Classic and Slim detection, capes and elytra. Offline skins sync to CustomSkinLoader and OfflineSkins across instances, upload for a `/skin url` command, or preview the matched tour companion. |
| **Screenshots** | Gallery for the selected instance with a full-size viewer and one-click copy to clipboard. Press `F2` in game, find the shot here. |
| **Downloads** | Live progress for game files, loaders, mods, and packs, with retry actions when something fails. |
| **Logs** | Live launcher and game output with severity filters, search, auto-scroll toggle, crash summary, and one-click upload to mclo.gs. |
| **Accounts** | Offline usernames and Microsoft sign-in (device code at `microsoft.com/link`). Credentials live in your operating system keychain, never in a plaintext file. |
| **Settings** | Appearance (14 themes, custom accent, theme share codes, fonts, Studio UI, icon rail, layouts, density, snowfall, ambient music), Launcher, Minecraft/Java/memory defaults, Discord presence, Nexeu panel, and About with live launcher memory use. |

## Compatibility

Loader builds are checked against live upstream metadata (Fabric meta, Quilt meta, Forge and NeoForge Maven) at install time. If a loader has not published a build for a version yet, MONORYX says so plainly instead of guessing.

| Loader | Typical support | Notes |
|---|---|---|
| Vanilla | Every Mojang release, snapshot, and beta MONORYX lists | Automatic Java from the version JSON |
| Fabric | Current releases shortly after Mojang ships | Latest stable loader is picked automatically |
| Quilt | Current releases where Quilt publishes builds | Latest stable loader picked automatically |
| NeoForge | 1.20.2 and newer, including the 26.x version scheme | 1.20.1 uses the NeoForge legacy artifact |
| Forge | Up to the versions Forge publishes | Newer Minecraft versions appear when Forge releases for them |
| Custom Software | Your own `.json` version profile plus extra jars | Manual upgrades, no automatic loader updates |

Java: MONORYX detects installed runtimes and downloads matching Adoptium Temurin builds when an instance needs a specific major version. The required major comes from the Minecraft version metadata first (important for 26.x releases), with a fallback table for older versions.

## Upgrading an instance, step by step

1. Open **Instances**, click **Edit** on the instance.
2. In **Version and runtime**, pick the target Minecraft version. The full list respects your Show snapshots and Show betas toggles.
3. Click **Check compatibility**. MONORYX lists mods already built for the target, mods that will be quarantined, and local mods it cannot verify.
4. Click **Upgrade**, then **Confirm upgrade**. Worlds, configs, and settings are not modified. Incompatible mod jars move to `game/.monoryx-quarantine/<target>/` and are marked disabled in the library.
5. MONORYX installs the new loader and game files. If installation fails, it rolls the instance back automatically and tells you.
6. Changed your mind later? **Roll back last upgrade** restores the previous version settings and returns quarantined mods.

Downgrades work the same way and carry an explicit warning, because newer worlds may not open in older versions. Back up worlds you care about before any downgrade.

## Sandbox mode

Sandbox is off by default and set per instance in **Edit instance, Launch options**. It does not change where your worlds live.

- **Linux:** the game launches through Bubblewrap (`bwrap`). It can read system libraries, the MONORYX data folder (game files, libraries, managed Java), and it can write only inside the instance folder and a sandbox home folder. Display sockets (Wayland/X11) are passed through when present. Install it with your package manager, for example `sudo apt install bubblewrap`. If Bubblewrap is missing, sandbox launches stop with a clear message instead of silently running unsandboxed.
- **Windows and macOS:** MONORYX points `HOME` at the instance sandbox home and removes variables commonly abused for injection (`LD_PRELOAD`, `DYLD_INSERT_LIBRARIES`, `JAVA_TOOL_OPTIONS`, SSH agent sockets, and values ending in `_TOKEN`, `_SECRET`, `_API_KEY`, or `_PASSWORD`). This is hardening, not a full OS sandbox. Treat it that way.
- **Network:** shared by default, because servers and Microsoft account refresh need it. The optional "Block network access" switch exists on the Linux Bubblewrap path and will cut you off from servers and account refresh.

## Themes

Fourteen themes ship in the box: Aether (default outside December), Frosted Aurora winter, Monochrome, Obsidian, Gloss, Aurora, Emerald, Nord, Crimson, Halloween, Soft pink, Soft brown, Paper light, and Frost light. Pick a custom accent color, load system or custom fonts, scale text from 85 to 130 percent, and share the whole look with a portable `MXY1:` theme code from Settings, Appearance. Changing theme also tints the window icon and the desktop shortcut. Studio UI gives Home a full-bleed hero from your screenshots. Layouts: top bar, sidebar, or icon rail, in comfortable or compact density.

## Updates

MONORYX checks the DemonZ update API in the background and verifies SHA-256 before applying anything.

- **Windows:** in-app download and install. The updater waits for the launcher to exit, swaps the binary, verifies again, and relaunches. Installer builds update silently with restart only at the end.
- **Linux:** in-app download and install matched to how you installed. `.deb` and `.rpm` installs go through `pkexec` and your package manager. Arch packages install with `pacman -U`. Tarball, `.sh` installer, AppImage, and portable installs swap the binary in place. If `pkexec` is unavailable, MONORYX tells you and leaves the downloaded package in the launcher data folder for manual install.
- **macOS:** the Projects page download is used for now. The `.dmg` and tarball builds are published there.

## Memory and performance

MONORYX idles under 30 MB by design: native egui rendering, streamed image decoding, byte-bounded caches, on-demand font subsets, and working-set trimming on Windows and Linux (`malloc_trim`). Settings, About shows live launcher memory, separate from the RAM you allocate to Minecraft. Eco Mode lowers both: the game gets the Eco memory cap and JVM preset, and launcher animations (including snowfall) pause.

Launch tuning includes AppCDS class data sharing, Aikar garbage collection presets, per-instance memory min/max, custom JVM and game arguments, and discrete GPU preference on Windows.

## Keyboard shortcuts

| Keys | Action |
|---|---|
| `Ctrl+K` | Command palette and slash commands (`/tour`, `/studio`, `/rail`, `/folder`, `/mods`, `/shaders`, `/music`, `/changelog`, `/aether`, `/paper`, `/christmas`) |
| `Ctrl+O` | Open the active instance folder |
| `Ctrl+/` | Keyboard shortcuts guide |
| `Ctrl+1` to `Ctrl+9` | Jump between main pages |
| `F2` | Screenshots gallery |
| `Esc` | Close a dialog, or leave the tour |

Drag and drop works too: drop mod jars, shader or resource pack zips, `.mrpack` files, world folders or zips, instance archives, custom version JSON, or font files onto the window.

## FAQ

**Do I need to own Minecraft?**
No. Offline profiles work for singleplayer and LAN. If you own Minecraft Java Edition, sign in with Microsoft for online servers and your real skin.

**Where does MONORYX keep my files?**
Everything lives in one data folder (shown in Settings, About): `config.toml`, `instances/<id>/` per instance, shared `minecraft/` libraries and assets, managed `java/` runtimes, and `logs/`. Your stock `.minecraft` stays untouched. Credentials go to Windows Credential Manager, the macOS Keychain, or the Linux Secret Service.

**How do I try a 26.x beta?**
On the Instances page, enable **Show betas** (and snapshots if you want those). New instance and upgrade pickers then list betas such as 26.4 betas. Keep worlds backed up; betas can change formats between builds.

**A mod disappeared after an upgrade. Did MONORYX delete it?**
No. Incompatible mods move to `game/.monoryx-quarantine/<target-version>/` and show as disabled. Re-enable them after finding a compatible build, or roll back the upgrade to restore them automatically.

**Sandbox launch fails on Linux saying Bubblewrap is missing.**
Install it: `sudo apt install bubblewrap`, `sudo dnf install bubblewrap`, or `sudo pacman -S bubblewrap`. Or turn Sandbox off for that instance in Edit, Launch options.

**Which Linux builds exist?**
Debian/Ubuntu/Mint `.deb`, Fedora/RHEL/openSUSE `.rpm`, Arch `.pkg.tar.zst`, a universal installer script (`curl -fsSL ... | bash`), and a portable tarball. All need glibc 2.35 or newer (Ubuntu 22.04 and later).

## Install guides

Per-platform steps, including Linux dependency notes and macOS Gatekeeper handling, live in [INSTALLATION.md](INSTALLATION.md). Release notes for every version live in [CHANGELOG.md](CHANGELOG.md).

## Building from source

Requirements: Rust 1.88 or newer and a C compiler toolchain. Linux also needs `libssl-dev`, `pkg-config`, `libasound2-dev`, and `libfontconfig1-dev` (plus X11/Wayland development packages used by CI).

```bash
git clone https://github.com/DemonZ-Development/Monoryx.git
cd Monoryx
cargo check --all-targets
cargo test --all
cargo build --release --bin monoryx
cargo build --release --bin monoryx-updater
```

Binaries land in `target/release/` (`monoryx.exe` on Windows).

## Storage layout

```
%APPDATA%/DemonZDevelopment/MONORYX/        (Windows; equivalent data dir on Linux/macOS)
├── config.toml           Launcher preferences and theme
├── cache/                Manifests, thumbnails, API responses
├── music/                Custom .wav background tracks
├── minecraft/            Shared assets, libraries, client jars
├── java/                 Downloaded Adoptium Temurin runtimes
├── instances/
│   └── <instance-id>/
│       ├── instance.toml Instance settings and loader metadata
│       ├── content.json  Installed content manifest
│       ├── sandbox-home/ Sandbox HOME (only when sandbox is on)
│       └── game/         mods, config, saves, screenshots, quarantined mods
└── logs/                 Launcher logs
```

## License

MONORYX is licensed under the [Apache License 2.0](LICENSE).

Minecraft is a registered trademark of Mojang Synergies AB. MONORYX is an independent project by DemonZ Development and is not affiliated with Mojang Studios or Microsoft.
