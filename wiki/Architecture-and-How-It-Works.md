# Architecture & How It Works

This page explains how MONORYX is structured internally, where data lives on disk, and what happens step by step between clicking **Play** and Minecraft opening on screen.

## High-Level Architecture

MONORYX is a single native Rust workspace (`monoryx` main GUI binary plus `monoryx-updater` helper on Windows):

- **UI layer (`src/ui/`):** Immediate-mode desktop interface built on `eframe` and `egui 0.32`. All UI rendering runs on the main thread and reacts to state stored in `AppState`.
- **Application state & event loop (`src/app/`):** Background network, download, file I/O, and game-process operations run on a multi-threaded Tokio runtime (`monoryx-bg`). Workers never block the UI thread; they push typed `AppEvent` messages over an `std::sync::mpsc` channel and call `egui::Context::request_repaint()`.
- **Core Minecraft engine (`src/minecraft/`):** Handles Mojang's `version_manifest_v2.json`, version inheritance (`inheritsFrom`), OS/architecture rule evaluation, asset and library verification, natives extraction, argument substitution, supervised process execution, and crash log analysis.
- **Mod loaders (`src/loaders/`):** Implements the `ModLoader` trait for Vanilla, Fabric, Quilt, Forge, NeoForge, and Custom Software profiles.
- **Content platforms (`src/modrinth/`, `src/curseforge/`, `src/content/`):** Search, metadata lookup, version compatibility filtering, dependency resolution, `.mrpack` modpack installation, update checking, and local content tracking.
- **Download engine (`src/downloads/`):** Concurrent `DownloadManager` with configurable thread count (1 to 16), per-destination deduplication so two jobs never race on the same file, streaming progress reporting, and SHA-1 / SHA-256 / SHA-512 checksum validation.

## Data Directory Layout

MONORYX stores all user data and shared Minecraft artifacts under a single platform-standard data root:

- **Windows:** `%APPDATA%\DemonZDevelopment\MONORYX`
- **macOS:** `~/Library/Application Support/org.demonz.MONORYX`
- **Linux:** `~/.local/share/monoryx` (or `$XDG_DATA_HOME/monoryx`)

You can override this path with the `MONORYX_DATA_DIR` environment variable for portable installs or testing.

```text
<data_root>/
├── config.toml              # Launcher preferences, appearance, memory & Java defaults
├── instances/
│   └── <instance-id>/
│       ├── instance.toml    # Instance metadata, loader, memory, JVM/game args, custom jars
│       ├── icon.png         # Optional custom instance icon (resized to 128x128 PNG)
│       ├── content.json     # Tracked Modrinth / CurseForge metadata for update checks
│       ├── custom-libs/     # Extra classpath JARs attached to Custom Software instances
│       ├── backups/         # Compressed world backup archives (.zip / .tar.zst)
│       ├── appcds.jsa       # Optional JVM AppCDS startup archive
│       └── game/            # Minecraft --gameDir (mods/, saves/, config/, logs/, ...)
├── versions/                # Shared version JSONs, client JARs, and extracted natives
├── libraries/               # Shared Maven library JARs deduplicated across all instances
├── assets/                  # Shared Mojang asset indexes and hashed object files
├── java/                    # Managed Adoptium Temurin JDK installations
├── fonts/                   # User-imported custom .ttf / .otf UI fonts
├── skins/                   # Offline player skins
├── cache/                   # Bounded disk caches (images, manifests, metadata) with TTL pruning
├── exports/                 # Quick-exported instance packs and mod lists
├── logs/                    # Launcher and loader installer logs
└── updates/                 # Staged verified launcher installers
```

Shared folders (`versions/`, `libraries/`, `assets/`, `java/`) are deduplicated across all instances, while everything inside `instances/<id>/game/` stays strictly isolated per instance.

## What Happens When You Click Play

1. **Account & Token Check:** MONORYX loads the active account from `config.toml` and the OS credential vault. If a Microsoft session token expires within 5 minutes, MONORYX silently refreshes it via Microsoft OAuth -> Xbox Live -> XSTS -> Minecraft Services before continuing.
2. **Version Resolution & Verification:**
   - If the instance has not yet resolved its merged `VersionJson`, the selected `ModLoader` downloads or resolves metadata (merging child loader JSONs over parent Mojang vanilla metadata) and writes `<versions>/<id>/<id>.json`.
   - MONORYX runs `validate_install` according to your verification level (`Quick` checks file existence and sizes; `Full` verifies SHA-1 hashes) and repairs any missing or corrupt libraries, natives, client JARs, or assets.
   - Local libraries flagged `"local": true` (or with empty download URLs) skip remote HTTP fetches while remaining on the classpath.
3. **Java Runtime Selection:**
   - Reads the required Java major version from `version.javaVersion.majorVersion` (falling back to version heuristics: Java 8 for <= 1.16, Java 17 for 1.17-1.20.4, Java 21 for 1.20.5+).
   - In **Automatic** mode, MONORYX picks a matching runtime from discovered system JDKs or managed runtimes in `java/`. If none match, it downloads and extracts a compatible Adoptium Temurin runtime automatically.
4. **Offline Skin Sync (Optional):** If running an offline account with offline skin mod compatibility enabled, MONORYX synchronizes your local PNG skin to `CustomSkinLoader` / `OfflineSkins` paths inside the instance `game/` directory.
5. **Classpath & Argument Assembly:**
   - Prepends any Custom Software JARs from `<instance>/custom-libs/` ahead of standard Maven libraries and the client JAR.
   - Evaluates Mojang platform/feature rules (including `is_quick_play_singleplayer` when launching straight into a world on Minecraft 1.20+).
   - Applies memory bounds (`-Xms` / `-Xmx`, respecting Eco mode caps), GPU preference on Windows, JVM GC preset flags (Aikar, Shenandoah, Generational ZGC, High Throughput, Low Memory), and AppCDS flags (`-XX:ArchiveClassesAtExit` when recording or `-XX:SharedArchiveFile` when reusing).
6. **Supervised Launch & Live Telemetry:**
   - Spawns Java with `SupervisedProcess`, streaming stdout/stderr into both the live **Logs** view and `<instance>/game/logs/monoryx-<timestamp>.log`.
   - Applies your window close action (`Hide`, `Minimize`, or `Keep open`).
   - Polls active window/log state every 3 seconds to update Discord Rich Presence (singleplayer world or multiplayer server when enabled).
7. **Exit & Crash Diagnostics:**
   - Restores the launcher window, updates total playtime in `instance.toml`, and checks the exit code.
   - If the exit code is non-zero, MONORYX inspects the latest crash report and log tail through `src/minecraft/diagnostics.rs` to identify common causes (out of memory, wrong Java version, missing mod dependency, mixin conflict, OpenGL driver error) and opens the guided crash dialog with one-click actions and optional `mclo.gs` sharing.

## Memory & Cache Discipline

- Image thumbnails on **Discover** and **Screenshots** decode downscaled bitmaps off-thread with strict dimension and allocation limits, cap active GPU textures (`MAX_THUMBNAILS = 96`, `MAX_SCREENSHOT_THUMBNAILS = 24`), and release texture handles when you leave those pages or launch Minecraft.
- Disk caches in `cache/` automatically prune expired files older than 30 days and enforce byte budgets on startup.
