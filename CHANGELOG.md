# MONORYX 1.8.2

A maintenance release fixing window restore and background music stop when launching Minecraft, raising the default memory recommendation, correcting ZGC flags on Java 24 and newer, and tightening Minecraft 26.x / 26.4.1 runtime handling.

## Window, Audio, Memory, and Java Fixes

- **Window restore after play:** The launcher window is now shown, focused, and given its taskbar icon back from the UI thread when a game exits or fails to launch, instead of being restored from the background launch task. The window also clears with the active theme background instead of the default surface.
- **Stop music immediately on launch:** Stops background music directly when Minecraft spawns while hiding or when pause-in-game is enabled, instead of waiting for UI fade-out frames while hidden. Slows background repaint cadence while hidden.
- **Higher default RAM recommendation:** The suggested game memory now scales past 3 GB — a quarter of system RAM rounded to the nearest 512 MB, capped at 6 GB. A 16 GB system now gets a 4 GB suggestion.
- **ZGC flags on Java 24+:** The Generational ZGC preset no longer passes `-XX:+ZGenerational` on Java 24 or newer, where generational mode is the default and the option has been removed. Custom JVM args using either the `+` or `-` form are cleaned up at launch on those versions.
- **Distant Horizons hint:** Edit Instance now detects an active Distant Horizons mod jar and offers a one-click move to at least 4 GB RAM and ZGC for instances still below that. The hint refreshes as mods are added or disabled.
- **Minecraft 26.x / 26.4.1 runtime handling:** Resolves Java 25 for 26.x releases and weekly snapshots (`26w*`, plus `24w14a+` → Java 21, `22w*+` → Java 17, `21w19a+` → Java 16) when version metadata is absent, and passes base/installer Java version metadata to the official Forge and NeoForge installers before running processors.

---

# MONORYX 1.8.0

Hearthside: in-place Minecraft version upgrades with rollback, 26.x beta support, a default Frosted Aurora winter theme for December installs, optional per-instance sandboxing, in-app Linux updates, species companions with holiday greetings, and a rebuilt Discover, Library, and tour.

> See [INSTALLATION.md](INSTALLATION.md) for platform setup guides and [wiki/Home.md](wiki/Home.md) for launcher documentation.

## Instance Upgrades and 26.x Versions

- **Upgrade Minecraft version in place:** Edit Instance gained a target version picker and compatibility check. The report lists mods already built for the target, mods that will be quarantined, and local mods MONORYX cannot verify. Upgrading keeps worlds and configs untouched, moves incompatible mod jars to `game/.monoryx-quarantine/<target>/`, and records the change in instance history.
- **Rollback:** "Roll back last upgrade" restores the previous Minecraft and loader versions and returns quarantined mods. Failed upgrades roll back automatically and say so.
- **Betas:** Version grouping now recognises beta and pre-release builds separately from releases, snapshots, and old versions. Enable "Show betas" on the Instances page or in Settings to list them in creation and upgrade pickers. Loader support is checked live per version, and missing loader builds are reported plainly.
- **Launch repair:** Play now repairs missing version metadata automatically (reinstalling the loader profile and game files) instead of stopping with a path error. This covers instances whose metadata was never downloaded or was removed.
- **Java for new version schemes:** The required Java major comes from the version metadata for 26.x releases. The fallback table no longer guesses Java 21 for unknown future schemes.

## Sandbox Mode

- **Optional per-instance sandbox** in Edit Instance, Launch options, plus a "default for new instances" setting. Off by default.
- **Linux:** Bubblewrap confinement. The game can read system libraries and the MONORYX data folder, and write only inside the instance folder and its sandbox home. Wayland and X11 sockets pass through when present. Network stays shared unless the optional isolation switch is on. Missing Bubblewrap produces a clear install message.
- **Windows and macOS:** HOME is pointed at the instance sandbox home and injection-prone environment variables are removed (`LD_PRELOAD`, `DYLD_INSERT_LIBRARIES`, `JAVA_TOOL_OPTIONS`, agent sockets, and secret-looking variables by suffix).

## Linux In-App Updates

- Linux updates now download and install inside the launcher, matching how MONORYX was installed: `.deb` via dpkg, `.rpm` via dnf or rpm, Arch via pacman, all through the system `pkexec` password prompt. Tarball, installer-script, AppImage, and portable installs swap the binary with the companion updater.
- Packages now ship `monoryx-updater` next to the main binary. The release assets add `monoryx-v1.8.0-linux-x64.pkg.tar.zst` for Arch Linux, with checksums published as usual.
- SHA-256 verification and official-host filename checks cover Linux package and binary assets the same way they cover Windows assets, and downloaded files must match the expected package magic bytes.

## Frosted Aurora Theme and Companions

- **Frosted Aurora winter theme:** deep navy surfaces with ice-cyan accents, aurora skies, frosted glass cards, and optional gentle snowfall (Settings, Appearance). Fresh installs between December 1 and 26 start with it. Existing users keep their saved theme and get a one-time preview card. Snow pauses in Eco Mode and when the window loses focus.
- **Background ambient music:** optional gentle built-in ambient synthesizer with four mood presets (`Aether Drift`, `Winter Chimes`, `Hearthside`, `Midnight Calm`) that pair with your active theme by default, plus custom `.wav` playback from `<data_root>/music/`. Configure volume, soundtrack, and auto-pause (while Minecraft runs or when unfocused) in **Settings -> Appearance**, toggle quickly via the navigation `♪` control, or run `/music`.
- **Species companions:** Pip (cat), Mochi (bunny), Sprout (fox), Lumi (owl), Kiko (bear), and Nori (penguin) replace the single generic avatar in the tour and onboarding. Pick any companion in setup or Settings; existing hash matches stay the suggestion.
- **Seasonal accessories and greetings:** companions wear a winter beanie through December, a party hat at New Year, and a pumpkin hood on Halloween. Each holiday is greeted once per year on the local date.
- **Playtime Wrapped:** around New Year, your companion summarizes hours played, most played instance, and favourite server from local playtime records.
- **Home dashboard:** the selected instance uses its latest screenshot as a thumbnail, the screenshot card fills its frame, and a Recent worlds card lists your three newest saves with a link to Worlds & Files. Quick join servers and secondary actions use a soft accent style so Play stays the one bright control.

## Discover, Library, and Tour

- **Discover:** compatibility and installed badges on result cards, save-to-favourites with a favourites filter, and collection chips for all projects, favourites, the one-click performance pack, and winter shaders.
- **Library:** sorting by name, size, newest, and updates first; a "Needs attention" filter and badges for mods built for a different Minecraft version; bulk disable for incompatible mods after upgrades.
- **Tour:** quests now detect real completion (instance exists, mod installed, instance played), persist per quest, and offer "Try it" actions that open the actual dialog, search, or page. Eco Mode disables the spotlight blur effect.

## Memory & Stability

- Linux builds trim the allocator on cache eviction and game launch (`malloc_trim`), matching the existing Windows working-set trim.
- Settings, About shows live launcher memory use, separate from per-instance game allocation.
- Windows taskbar and window icons keep persistent icon handles across hide/restore, minimize, and live theme switches.

---

# MONORYX 1.7.2

Linux-only packaging and X11 dependency fix release. Windows and macOS remain on v1.7.0.

> See [INSTALLATION.md](INSTALLATION.md) for Linux package installation (`.deb`, `.rpm`, and `.sh`) and [v1.7.0](https://github.com/DemonZ-Development/Monoryx/releases/tag/v1.7.0) for Windows and macOS downloads.

## Linux X11 Dependency Fix & Native Packages

- **Native `.deb` and `.rpm` Packages:** Added `monoryx-v1.7.2-linux-x64.deb` (Debian, Ubuntu, Linux Mint, Pop!_OS) and `monoryx-v1.7.2-linux-x64.rpm` (Fedora, RHEL, openSUSE) so desktop users can install with a graphical click and automatic dependency resolution, alongside the universal `monoryx-installer-linux.sh` and `monoryx-v1.7.2-linux-x64.tar.gz`.
- **Fixed Missing `libxkbcommon-x11-0` Detection on Debian/Ubuntu:** Updated `monoryx-installer-linux.sh` to probe `/sbin` and `/usr/sbin` when locating `ldconfig` (fixing non-root Debian `PATH` lookups), check all runtime `dlopen` libraries including `libxkbcommon-x11.so.0`, `libX11-xcb.so.1`, `libXcursor.so.1`, `libXi.so.6`, `libXrender.so.1`, `libGL.so.1`, and `libEGL.so.1`, and install `libxkbcommon-x11-0` + `libgl1-mesa-dri` via `apt`, `dnf`, `pacman`, or `zypper` (including `libasound2t64` detection on Debian 13 and Ubuntu 24.04+).
- **Accurate Launch Verification:** The `.sh` installer now checks whether `monoryx` stays running after launch and prints diagnostic startup output if it exits early instead of reporting false success.
- **Interactive Pipe Prompts:** `curl ... | bash` runs now read confirmation and `sudo` prompts from `/dev/tty` when invoked in an interactive terminal.

---

# MONORYX 1.7.1

Linux-only compatibility and installer release. Windows and macOS remain on v1.7.0.

> See [INSTALLATION.md](INSTALLATION.md) for Linux setup instructions and [v1.7.0](https://github.com/DemonZ-Development/Monoryx/releases/tag/v1.7.0) for Windows and macOS downloads.

## Linux Compatibility & Standalone Installer

- **Broad Distro Compatibility (glibc 2.35+):** Built the Linux release binary on Ubuntu 22.04 instead of newer rolling runners, removing the `GLIBC_2.43` symbol dependency so MONORYX launches on Ubuntu 22.04+, Ubuntu 24.04, Debian 12+, Fedora, and Arch Linux.
- **CI Baseline Guard:** Added a release workflow verification step that inspects `monoryx` ELF dynamic symbols and blocks any build requiring glibc symbols newer than `2.35`.
- **Self-Contained `.sh` Installer:** Rebuilt `monoryx-installer-linux.sh` to work directly on its own (`./monoryx-installer-linux.sh`) or as a one-line command (`curl -fsSL ... | bash`). When run outside an extracted tarball, the script downloads `monoryx-v1.7.1-linux-x64.tar.gz` with a progress bar and verifies its SHA-256 hash against `SHA256SUMS.txt`.
- **Smooth Desktop & Dependency Setup:** The Linux installer now checks `glibc` and required runtime shared libraries (offering to install missing packages via `apt`, `dnf`, `pacman`, or `zypper`), stops older hidden launcher instances cleanly on upgrade, installs icons and the `monoryx://` URL handler, registers a desktop shortcut when `~/Desktop` exists (`--no-desktop` to skip), and configures `~/.local/bin` in your shell `PATH`.

---

# MONORYX 1.7.0

Aether flagship default theme, dark and light themes with custom accents, dynamic system and custom font loading, optional Studio UI and Icon Rail navigation, on-screen What's New changelog reader, Custom Software import, 1-click instance folder access, and workflow upgrades across Home, Library, Worlds, and Logs.

> See [INSTALLATION.md](INSTALLATION.md) for platform setup guides and [wiki/Home.md](wiki/Home.md) for launcher documentation.

## New Themes & Interface Preview

| Aether Theme (Studio UI) | Paper Light Theme |
| :---: | :---: |
| ![Aether Theme Studio UI](https://raw.githubusercontent.com/DemonZ-Development/Monoryx/v1.7.0/assets/screenshots/studio-home-aether.png) | ![Paper Light Theme](https://raw.githubusercontent.com/DemonZ-Development/Monoryx/v1.7.0/assets/screenshots/home-paper-light.png) |

| Frost Light Theme | Emerald Theme & Icon Rail |
| :---: | :---: |
| ![Frost Light Theme](https://raw.githubusercontent.com/DemonZ-Development/Monoryx/v1.7.0/assets/screenshots/home-frost-light.png) | ![Emerald Theme Icon Rail](https://raw.githubusercontent.com/DemonZ-Development/Monoryx/v1.7.0/assets/screenshots/rail-home-emerald.png) |

| Dedicated Servers Page | Interactive Spotlight Tour |
| :---: | :---: |
| ![Dedicated Servers Page](https://raw.githubusercontent.com/DemonZ-Development/Monoryx/v1.7.0/assets/screenshots/servers-aether.png) | ![Interactive Spotlight Tour](https://raw.githubusercontent.com/DemonZ-Development/Monoryx/v1.7.0/assets/screenshots/tour-home-aether.png) |

## Themes, Colors & Typography

- **Aether Default Theme:** Deep obsidian-slate surfaces paired with an indigo-blue accent now serve as the default theme for fresh installations. Existing saved themes remain untouched, and Halloween stays selectable in Settings.
- **Expanded Dark & Light Themes:** Added Obsidian, Emerald, Crimson, and Nord dark themes alongside Paper Light and Frost Light themes. Every page, shell chrome bar, modal, and markdown view adapts dynamically to light and dark palettes.
- **Custom Accent Color & Theme Share Codes:** Pick curated accent swatches or any custom RGB accent in Settings -> Appearance. Button foreground text automatically computes WCAG contrast so labels remain legible. Copy or paste portable `MXY1:...` theme share codes to share your exact theme, custom accent, UI style, layout, density, and font scale with friends.
- **Theme-Dynamic Window & Desktop Icon:** Changing your theme or custom accent tints MONORYX's live window and taskbar icon immediately and refreshes the Windows Desktop and Start Menu shortcut icon to match.
- **Dynamic Fonts & Text Scaling:** Switch between curated font presets, search and load installed OS system fonts, or import custom `.ttf` and `.otf` files into the launcher `fonts/` directory. Adjust UI text scale between 85% and 130% with a live preview card while preserving CJK fallback coverage.

## Optional Studio UI & Icon Rail Layout

- **Studio UI Mode:** Opt into Studio style under Settings -> Appearance (or via `/studio`) for a full-bleed Home hero banner driven by your instance screenshots, rounded surfaces, and subtle top sheen borders. Classic UI remains the default.
- **Icon Rail Navigation:** Added a third navigation layout (`Icon Rail`) that collapses to a narrow 64px vertical bar and expands on demand, alongside Top Bar and Sidebar.
- **Layout Density:** Choose between Comfortable and Compact padding across cards and pages.

## On-Screen Changelog & Update Reader

- **What's New Screen:** Upgrading MONORYX now opens an on-screen release notes modal once per version with full Markdown formatting, a version history switcher, and quick links to new appearance settings.
- **Update Notifications:** Available updates display a dismissible floating card with a direct Read Changelog action, plus a Read Changelog button in the top update banner, About page, version badge, and `/changelog` command.

## Custom Software & 1-Click File Manager Access

- **Custom Software Instances:** Added a `Custom Software` option in the New Instance wizard and Edit Instance dialog. Attach custom Minecraft version `.json` profiles (including local-only libraries) and prepend custom `.jar` files from `<instance>/custom-libs/` directly to the launch classpath.
- **1-Click Open Folder & Subfolder Menu:** Added an Open Folder split button with direct jumps to `mods/`, `resourcepacks/`, `shaderpacks/`, `saves/`, `config/`, `logs/`, and `screenshots/` on Home, Instances, Library, Worlds, Edit Instance, and `Ctrl+O`.
- **Drag-and-Drop Installer:** Drop `.jar` mods, `.zip` shaders, resource packs, or instance exports, `.mrpack` modpacks, custom `.json` version profiles, or `.ttf`/`.otf` fonts directly onto the launcher window.

## Onboarding, Interactive Spotlight Tour & Memory Footprint

- **Redesigned Theme-Adaptive Onboarding:** Replaced the legacy static onboarding backdrop with a lightweight procedural theme-aware canvas, live Theme and Classic/Studio preview pickers on Step 1, and a live deterministic companion preview during account setup.
- **Interactive Spotlight Blur Tutorial with Curved Pointer Arrows:** On first launch after onboarding (and replayable anytime via `/tour` or Settings -> Launcher), a cute companion chosen deterministically from your username greets you personally, introduces its squad, and highlights key controls across Home, Instances, Discover, Skins, Worlds & Files, and Settings. Spotlight steps blur everything outside the highlighted control and draw a curved pointer arrow straight to it, while whole-screen overviews stay crisp and unblurred. Skip anytime via `Skip` or `Esc`.
- **Lower Memory Usage:** Switched CJK fallback fonts to on-demand per-script loading, removed the embedded onboarding JPEG texture, tightened thumbnail decode and LRU cache budgets, bounded worker thread pools, and added Windows working-set trimming on cache eviction and game launch without removing any features.
- **3D Skin Viewer & Home Layout Fixes:** Fixed Slim (3px) vs. Classic (4px) auto-detection on local skin imports, added per-part/layer depth sorting, directional studio shading, subpixel UV clamping, empty left-limb mirroring for partial 64x64 skins, repaired bundled `steve.png` 4px arm UVs, and fixed overlapping instance list rows on Home.

## Multiplayer, Playtime, Export & Quality of Life

- **Dedicated Servers Page, Live Server Ping & Per-Server Playtime:** Added a top-level **Servers** page (right below Instances in navigation and via `/servers`) plus a **Quick Join** bar on Home. Reads each instance's `servers.dat` automatically with live Minecraft Server List Ping status (latency, player counts, version, MOTD, decoded icons), tracks per-server playtime automatically, and launches straight into servers via `--quickPlayMultiplayer` (1.20+) or `--server`/`--port` on older versions.
- **Upgraded World Importer:** **Import world** now supports both folders (including nested extracted map folders and multi-world `saves/` folders) and `.zip` world archives (skipping `session.lock` and `__MACOSX/`, and falling back to `level.dat_old` when needed), plus direct drag-and-drop of world folders and world `.zip` files onto MONORYX.
- **Per-Instance Session History Sparkline:** Displays a recent sessions sparkline bar chart and last played world/server right on the Home card.
- **Quick Play Singleplayer (1.20+):** Launch directly into singleplayer worlds from Worlds & Files using Minecraft's `--quickPlaySingleplayer` flag.
- **Modpack Export to `.mrpack`:** Export any instance directly to a Modrinth v1 `.mrpack` archive (`modrinth.index.json` + `overrides/`) from **Edit Instance**.
- **One-Click Screenshot Copy to Clipboard:** Copy screenshots straight to your OS clipboard from Home's Latest Screenshot card, the Screenshots gallery, or the full Screenshot viewer.
- **Smart Crash Auto-Fix Suggestions:** Crash diagnostics now surface 1-click recovery actions directly inside the crash dialog, including searching missing dependency mods in Discover, raising instance RAM after an out-of-memory error, switching to Automatic Java, toggling Eco Mode, and repairing game files.
- **Rich Discord Presence Enabled by Default:** Discord Rich Presence now activates by default on fresh installs and upgrades to v1.7.0, displaying active launcher page status, instance version and loader, mod count, allocated memory, Eco Mode status, and playtime summary.
- **Custom Instance Icons & Pinned Favorites:** Set a custom `.png`/`.jpg` icon for any instance and pin favorite instances to the top of Home, Instances, and navigation pickers.
- **1-Click Performance Pack:** Install Sodium, Lithium, and Iris Shaders from Modrinth in one click on Fabric and NeoForge instances in Library.
- **Enhanced Logs & Shortcuts Guide:** Filter live logs by severity (`All`, `Info`, `Warn`, `Error`), search output, toggle auto-scroll, and press `Ctrl+/` to open the Keyboard Shortcuts reference.
- **Stability-First Dependencies:** Refreshed compatible crate patch releases while keeping `eframe`/`egui 0.32`, `keyring 3.6`, and `reqwest 0.12` locked to preserve saved credentials and cross-platform stability.

---

# MONORYX 1.6.2

Direct in-launcher Discover navigation for CustomSkinLoader installation and macOS application bundle packaging fixes.

> See [INSTALLATION.md](INSTALLATION.md) for platform setup guides and tutorials.

## Discover & Skins Integration

- **In-Launcher Mod Discovery:** Clicking "Get CustomSkinLoader" from the Skins page now opens the in-launcher Discover search directly for `CustomSkinLoader`, so you can browse, select, and install the mod directly into your instances without leaving the launcher.

## Packaging & Platform Fixes

- **macOS Application Versioning:** Fixed a release packaging issue where `Info.plist` retained stale bundle version strings. Automated dynamic semver replacement now ensures accurate version metadata in `.dmg` and `.tar.gz` releases.
- **Packaging Scripts & Proxies:** Synchronized version fallbacks across local installer scripts and backend service proxies.

---

# MONORYX 1.6.1

Interactive 3D skin viewer, offline skin management with skin server upload, SkinsRestorer command generation, and automatic mod loader skin sync across instances.

> See [INSTALLATION.md](INSTALLATION.md) for platform setup guides and tutorials.

## Skin System & 3D Viewer

- **Interactive 3D Skin Viewer:** Preview your character model in real time with smooth drag rotation, scroll zoom, camera reset, outer layer toggling, capes, and elytra rendering. Supports both Classic (4px) and Slim (3px) arm models. Contributed by @as7ar in PR #5.
- **Offline Skin Management:** Offline profiles can now load custom `.png` skins, switch between default character presets, and manage appearance directly in the launcher.
- **Skin Server Upload & SkinsRestorer Support:** Upload your offline skin to generate a public CDN texture URL and ready-to-use `/skin url` multiplayer commands with a single click.
- **Mod Loader Synchronization:** Automatically syncs offline skins and capes to `CustomSkinLoader` and `OfflineSkins` directories across Fabric, Forge, NeoForge, and Quilt instances. Pre-launch sync ensures modded clients load your custom skin on boot.
- **Instance Mod Detection:** The Skins page now inspects installed instance mods and highlights whether skin compatibility mods are present.
- **Account Separation:** Keeps offline skins isolated from official Microsoft accounts so online Mojang skins and capes remain untouched.

## Interface Improvements

- **Full-Width Play Action:** The launch button on the Home page now spans the full action column width for a cleaner, more responsive layout.
- **Responsive Skins Layout:** The Skins page adapts between a split two-column view on wide displays and a stacked view on smaller windows.

## Community & Credits

- Huge thanks to **@as7ar** (ASTAR) for contributing the initial 3D skin viewer implementation (PR #5) and helping bring native character previews to MONORYX.

---

# MONORYX 1.6.0

New top bar navigation enabled by default, a refreshed launch flow, and lower memory use while browsing screenshots.

> See [INSTALLATION.md](INSTALLATION.md) for platform setup guides and tutorials.

## Navigation & Interface

- **Top Bar Navigation:** The launcher now defaults to a horizontal top bar with adaptive page tabs, quick play, instance switching, global search, account and activity shortcuts, and a live status strip. The classic sidebar remains available in Settings, the header menu, or via the `/sidebar` command.
- **Startup Page:** MONORYX opens on Home by default; enable "Resume last page on launch" in Settings → Launcher to pick up where you left off.
- **Sidebar Account Badge:** Fixed the account badge chevron rendering as a missing glyph.
- **Appearance Previews:** Theme and navigation layout options now show mini previews so you can pick colors and layout at a glance.
- **Aurora Theme:** Added an optional pine-teal theme with a mint accent and a matching `🌌` sidebar badge.
- **Non-English Instance Names:** Instance names now count characters instead of bytes, so full Korean, Chinese, and Japanese names are accepted up to the 48-character limit.

## Performance & Memory

- **Streamed Image Decoding:** Screenshot and image previews now decode directly from disk instead of loading the entire file into memory first.
- **Connection Pooling:** Idle network connections are released sooner with a tighter keep-alive cap.
- **Fallback Font Mapping:** System fallback fonts are now memory-mapped and the full Korean, Chinese, and Japanese sets are installed, so non-English names render correctly without extra memory cost.

## Reliability

- **Update Checks Can't Hang:** Instance update checks now have a hard time limit plus a watchdog, so a stalled request can no longer leave "Checking compatible updates…" spinning forever. Affected checks are stopped and retried automatically.

---

# MONORYX 1.5.6

- Switched default Microsoft OAuth registration to the official Monoryx Azure Application ID (`e6fe0b23-f185-4bbb-a6e1-7e72ed727a6f`) following official approval and allow-listing by Mojang Enforcement.
- Microsoft device code logins now display MONORYX on account consent screens.
- Hardened avatar profile request dispatch and resolved CodeQL static analysis security alerts.

---

# MONORYX 1.5.5

- Fixed standard Modrinth modpack fields, client override ordering, and cleanup after failed imports.
- Opening a `.mrpack` file now imports it in the launcher, including when the launcher is already running.
- Downloads targeting the same file now wait for each other and reuse verified completed files. Cancellation waits for pending disk work before releasing files for retries or import cleanup. Download speed uses the current reporting interval.
- Metadata responses now enforce size limits while streaming, including responses without a content length.
- New instances and Modrinth packs use the saved RAM defaults. Existing instance settings remain intact.
- Instance duplication preserves content metadata and removes incomplete copies after a failure.
- Instance duplication and export run in the background to keep the interface responsive.
- Manual release builds validate the package version and existing tag before packaging assets.
- Removed unused dependencies, imports, and obsolete helper code.

---

# MONORYX 1.5.4

Patch release restoring Microsoft authentication using an approved Azure client registration ID.

> See [INSTALLATION.md](INSTALLATION.md) for platform setup guides and tutorials.

## Authentication & Profiles

- **Microsoft Account Login**: Restored the default Microsoft OAuth client identifier to an approved application registration (`c36a9fb6-4f2a-41ff-90bd-ae7cc92031eb`). This resolves the 403 Forbidden error during token exchange with Mojang services (`login_with_xbox`), allowing out-of-the-box Microsoft logins without requiring manual client configuration in Settings.

---

# MONORYX 1.5.3

Patch release ensuring silent Windows installer updates automatically relaunch Monoryx upon completion.

> See [INSTALLATION.md](INSTALLATION.md) for platform setup guides and tutorials.

## Windows Installer & Updater

- **Silent Update Relaunch**: Resolved an issue where in-app updates downloaded via silent installer execution (`/VERYSILENT`) completed on disk without restarting the launcher. Inno Setup now triggers an automatic application restart in post-installation phase during silent installs, ensuring the new version opens immediately after clicking Restart.
- **Update Workflow Continuity**: Streamlined the update path for existing installations so in-app update checks transition smoothly into the updated release.

---

# MONORYX 1.5.2

Patch release resolving Windows in-place update swap failures, file locking conflicts during companion launcher restarts, and improving update process recovery.

> See [INSTALLATION.md](INSTALLATION.md) for platform setup guides and tutorials.

## Updater & System Reliability

- **Windows File Lock Resolution**: Resolved an issue on Windows where in-app updates failed to restart into the new version. The atomic file replacement now drops active file write descriptors before spawning the updated executable, eliminating Windows sharing violations (`ERROR_SHARING_VIOLATION` / OS Error 32).
- **Process Execution Resilience**: Added retry handling with backoff when launching the updated binary to accommodate transient antivirus PE file inspections and disk flush delays.
- **Collision-Free Update Backups**: Switched from static backup filenames to process- and timestamp-unique backup paths, avoiding `ERROR_ACCESS_DENIED` errors on NTFS file systems when replacing previous versions.
- **Kernel Image Unmap Grace Period**: Added a brief delay after the parent launcher process exits to ensure the Windows kernel has completely unmapped previous binary sections before in-place file replacement begins.
- **Updater Diagnostic Logging**: Added localized error logging (`monoryx-updater.log`) to track file swap operations and surfaced background updater launch errors directly to the launcher UI status banner.

---

# MONORYX 1.5.1

Quick patch fixing a startup crash after signing into Microsoft, switching Microsoft login to our official Azure Application registration, and adding build timeouts to CI.

> See [INSTALLATION.md](INSTALLATION.md) for platform setup guides and tutorials.

## Authentication & Profiles

- **Official Azure Application Registration**: Swapped out the placeholder client ID for our official Monoryx Azure Application ID (`e6fe0b23-f185-4bbb-a6e1-7e72ed727a6f`). Microsoft device logins now display **MONORYX** rather than Prism Launcher.
- **Startup Crash Fix for Microsoft Accounts**: Fixed a crash that closed the launcher a split second after opening when an active Microsoft account was present. The avatar image fetcher now safely checks for an active Tokio runtime handle before dispatching tasks, preventing thread panics on the UI thread.

## Build Pipelines & CI

- **Workflow Timeouts**: Added a 15-minute cap to CI test jobs so hung package mirrors cannot run for hours.
- **Workflow Concurrency**: Pushing fresh commits now cancels older in-flight test runs automatically to save runner minutes.
- **Resilient Package Downloads**: Linux package steps now use retry and timeout flags to avoid stalling on dead mirrors.

---

# MONORYX 1.5.0

Major UI overhaul, seasonal Halloween theme with procedural artwork, comprehensive world backup and screenshot viewer suites, dual-source Discover architecture, streamlined onboarding, and memory optimizations.

> See [INSTALLATION.md](INSTALLATION.md) for platform setup guides and tutorials.

## Interface, Theming & Visuals

- **Home Rework:** Redesigned Home around the primary instance hero card with square action buttons (`Play Minecraft`, `Mods & packs`, `Worlds & backups`, `Instance settings`), instance stats (mods, memory, last played, playtime), clean subtle non-glowing borders, and secondary maintenance actions consolidated under the `More` menu.
- **Seasonal Spooky Theme:** Added the Halloween theme featuring procedural silhouetted vector backdrop artwork (haunted castle, glowing full moon, flying bats, and misty pine forest), custom bat header wordmark, carved pumpkin corner accents, and spiderweb card flourishes.
- **Theme Palette Expansion:** Added distinct theme options (Halloween, Gloss, High Contrast, Dark, Light) with refined accent palettes, crisp text contrast ratios, and persistent bottom-sidebar access for Accounts, Settings, and Logs.
- **Modernized Modal Dialogs:** Project and pack detail pages now open as centered floating dialogs with a dual-texture GPU blur effect and background dimming.
- **Windows Subsystem Configuration:** Attached `#![windows_subsystem = "windows"]` to production builds, eliminating command prompt console windows when launching `monoryx.exe` on Windows.
- **Onboarding Experience:** Streamlined initial onboarding into a compact three-step wizard with automatic memory allocation, detected GPU preference selection, high-contrast dropdown text styling, and reliable Back/Continue navigation.

## Discovery, Downloads & Mod Management

- **Dual-Source Content Discovery:** Browse, filter, and search both Modrinth and CurseForge catalogs directly from Discover, complete with dynamic context-aware search placeholders.
- **Installation Safety Guardrails:** Discover detects when instance core game files are still pending download and guides the user before allowing mod or pack installs.
- **Compact Library View:** Compacted mod list rows by 25% for high-density information display, featuring update indicators, direct version selection, and an integrated dependency hierarchy tree.
- **Isolated Multi-Stage Downloads:** Downloads page provides animated phase-by-phase tracking for client jars, libraries, assets, and third-party packs, with independent failure recovery and single-item retry.
- **Background Update Scanning:** Selected instances check for compatible package and loader updates on launch and every 30 minutes, presenting update notifications without intrusive popups.

## Worlds, Screenshots & System Tools

- **World Backup & Explorer:** Added a dedicated Worlds manager supporting ZIP-compressed backups, restore-as-copy capabilities, in-app folder browsing, and world metadata previews.
- **Integrated Screenshot Gallery:** Added full-size screenshot viewer with navigation controls, alongside a filmstrip preview strip directly on the Home page.
- **Diagnostic Crash Reporting:** Redesigned crash report modal with automated stack trace parsing, problem diagnosis summaries, and one-click log export.
- **Advanced Compatibility:** Relocated technical UUID RFC4122 specifications and hash details behind an Advanced Compatibility accordion on the Accounts page for a cleaner interface.

## Performance & Resource Utilization

- **Bounded Image Caching:** Implemented bounded texture capacities and aggressive negative thumbnail caching, pruning queues when switching views to conserve system RAM.
- **Persistent Font Fallback Cache:** CJK and system fallback fonts resolve once on startup and cache across theme switches, avoiding repetitive font file reads.
- **Reduced Idle Repaints:** Removed persistent per-download repaint threads and restricted frame requests strictly to active animations, maintaining a lightweight runtime footprint during idle states.

---

# MONORYX 1.4.1

CJK font support, asynchronous player skin avatar rendering, and stability improvements.

This patch shipped while 1.5.0 was in development, so the community fixes in [PR #3](https://github.com/DemonZ-Development/Monoryx/pull/3) could reach users sooner. These fixes are also included in 1.5.0.

> See [INSTALLATION.md](INSTALLATION.md) for platform setup guides and tutorials.

## Internationalization & Fonts
- **System fallback fonts for CJK characters:** Added automatic system font fallbacks (`Segoe UI`, `Malgun Gothic`, `Microsoft YaHei`, `MS Gothic` on Windows, with macOS and Linux fallbacks) to resolve missing glyphs on non-English / CJK systems (#3).
- **One-time font initialization:** Fallback font resolution is cached and executed once per session on startup rather than during theme switches, keeping UI theme changes instant.

## Player Profiles & Avatars
- **Async Mojang skin avatar rendering:** Microsoft account profiles now render the player's actual skin head avatar in the sidebar and accounts manager.
- **Non-blocking skin pipeline:** Player skins and head textures are fetched and decoded asynchronously in Tokio background tasks with an instant placeholder fallback, eliminating UI frame freezes during network calls.

## Maintenance
- Cleaned up backend dependencies and removed unused blocking network features.

---

# MONORYX 1.4.0

Universal macOS builds, integrated CurseForge browser with smart update scanning, in-place companion updater, Microsoft device authentication in the onboarding, and visual refinements.

> See [INSTALLATION.md](INSTALLATION.md) for platform setup guides and tutorials.

## macOS Package Release
- Universal 2 binary packages monoryx-v1.4.0-macos-universal.dmg built for Apple Silicon (M1/M2/M3/M4) and Intel Macs alike.
- Drag-and-drop .dmg contains MONORYX.app with Retina icons, app metadata and /Applications shortcut.
- Portable command-line and Homebrew-friendly monoryx-v1.4.0-macos.tar.gz for CLI-centric users.

## CurseForge Integration + Smart Updates
- Browse both Modrinth and CurseForge directly in Discover tab with dual-source filtering.
- Built-in MONORYX proxy transparently caches CurseForge resources with optional API key auth in Settings.
- Detect existing mods in instance folders via Murmur2 checksums even if copied manually.
- Smart update engine cross-references all installed jars with update sources and offers Update All.
- Forge CDN fallback on failed download attempts for jars and resource packs from both sources.
- Mods installed from CurseForge marked with source badge in the Library.

## Authentication and Onboarding
- Microsoft authentication via Step 2 of the initial onboarding wizard.
- OAuth 2.0 Device Code flow via microsoft.com/link is used for browser-based sign-ins and doesn't require local ports to be open or trigger any firewall prompts.
- Offline profiles can be created with custom username, but will have deterministic offline UUIDs.
- Tokens are automatically refreshed before starting any instance to keep in-memory and disk states in sync.
- Error conditions while refreshing tokens are shown as actionable errors explaining why account isn't working: license not claimed, no java profile name set on the account, or account banned.
- "Replay Onboarding Tour" action in the Settings menu allows restarting the onboarding wizard at any time.

## Companion Updater (monoryx-updater)
- Standalone helper binary hot-swaps the launcher executable after it exits.
- Native process synchronization waits for the main process to exit cleanly, implemented as WaitForSingleObject on Windows and /proc fs reading on Linux.
- Updates are downloaded to background and atomically applied through the companion updater.
- Update banner and Settings > General > Restart to apply update.

## Interface and Visuals
- Procedural vector avatars allow rendering glinting eyes, blushing cheeks, cat ears or any other accessories with no disk assets.
- Procedural 3D isometric block generation for instance thumbnails by mod loader type (Fabric, NeoForge, Forge, Quilt, Vanilla).
- Right-aligned Library context actions keep Remove | Disable | Open Folder in a single column.
- Settings page has columns stretched to equal width for easier visual scanning across tabs.
- Custom memory allocation UI reverts to -Xmx when auto-memory option is selected during onboarding.
- Full UI setup instructions moved to [INSTALLATION.md](INSTALLATION.md).

---

# MONORYX 1.3.1

Faster launches, less memory held for no reason, and several interface fixes.

## Startup speed

- **Faster pre-launch check.** The default `Fast check` verifies that game files exist and
  are the right size, and no longer hashes every jar before each launch. Set
  `Before launching, verify` to `Full check` in Settings to hash everything as before.
  `Repair game files` always does a complete hash check, so a repair is still a real audit.
- **No more asset index parsing at launch.** The multi-megabyte asset index is no longer
  read during the pre-launch check. It is only parsed during a full verification.
- **JVM tuning preset, on by default.** An Aikar-style G1 flag set for smoother play. It is
  only applied to instances that have no arguments of their own, so it can never override a
  choice you made. `AlwaysPreTouch` is deliberately left out, because committing the whole
  heap up front makes startup slower.
- **Startup archive (AppCDS), off by default.** Lets the JVM reuse class files it has already
  loaded. It is offered in Settings but not enabled, because it never demonstrated a win on a
  real Fabric instance: an archive binds to one exact classpath order and to the JVM's module
  flags, so it silently stops applying after a mod or library changes. When it is enabled,
  MONORYX now records the classpath order alongside the mod list, and asks the JVM to log its
  own verdict, so a rejected archive produces a visible message instead of nothing.

## Fixes

- **Eco mode actually works now.** It only applied when the memory field was left at the
  default, so for anyone with a hand-set value the toggle displayed "Eco Mode ON" while the
  game launched with the uncapped number. It is a cap, and now behaves like one. The Home
  page also explains when Eco is what is limiting the number on screen.
- **Stale startup archives are detected.** An archive only matches the exact mod set it was
  recorded against. Changing your mods used to make the JVM quietly fall back with no
  visible sign, so the speed-up just disappeared. Settings now compares a fingerprint of
  your mods and config and offers to re-record.
- **Long error messages are no longer cut off.** Download failures carry a file name, and the
  dialog clipped the tail at the window edge.
- **The startup archive no longer fails silently.** When the JVM cannot archive a classpath,
  the reason is shown in the app instead of only going to a log file.
- **Clicking outside a dialog now closes it** for the screenshot viewer, project images,
  content removal, error dialog, crash dialog and Edit Instance. `Escape` now closes the
  same set, which it previously did not.
- **Backup compression is saved.** The setting applied for the session and reverted on exit.
- **Installer log tails are read once** from the end of the file instead of loading a
  multi-megabyte log in full on every frame of the Logs page.

## Downloads and updates

- **A correct download is no longer rejected over a stale size.** Modrinth metadata and the
  CDN can disagree. The hash is now the deciding check, and a size that differs by a small
  amount is logged rather than turned into a hard "Download failed" that left the mod
  uninstalled. A large discrepancy is still refused, since that means a different file.
- **One failed update no longer cancels the rest.** `Update All` used to stop at the first
  error, so a single bad file left every later mod unapplied. Failures are now collected, the
  successful updates are applied, and the outcome is reported.
- **`Update All` clears its work when it succeeds.** The Library no longer keeps offering an
  update for a version that was just installed.
- **An update whose version id has been superseded falls back** to the newest compatible
  build instead of failing, since the version list can change between checking and installing.

## Interface

- The duplicate Screenshots shortcut was removed from Worlds & Files; the sidebar's
  Screenshots page already covers it.
- Selecting an image in the file browser no longer says "Archive error".

## Memory

- Screenshot thumbnails (up to 96 textures) and Discover thumbnails are released when you
  leave those pages, along with the Mojang changelog index and the Worlds file listing.
- The theme is rebuilt only when it actually changes, rather than every frame.
- The crash report held in memory is truncated to a readable tail.

## Not changed

- **A third JVM preset was not added.** The candidate flag, `TieredStopAtLevel=1`, was
  measured on a real JVM: it cut throughput roughly 10x for no measurable startup gain, so
  it was not worth shipping. The two presets remain `None` and `Aikar`.

# MONORYX 1.3.0

This release introduces a redesigned onboarding experience, full keyboard navigation with a global command palette, enhanced content safety and updater verification, flexible world backup compression, and comprehensive data management during uninstallation.

## Onboarding and navigation

- Redesigned the onboarding wizard into a focused, centered modal with a themed backdrop graphic and a step rail (`Step N of 3`) tracking your progress.
- Added profile preview cards for offline accounts with clean badge placement.
- Added complete keyboard navigation for the wizard: `Enter` to continue, `Escape` to step back.
- Introduced a global Command Palette (`Ctrl+K`) to quickly search and jump between pages, instances, and common launcher actions.
- Added keyboard shortcuts (`Ctrl+1` through `Ctrl+9` for direct page navigation, `F2` to open the screenshot gallery).

## Discover and content safety

- Added one-click loader filter pills (Fabric, Forge, NeoForge, Quilt, Vanilla) directly above the search bar for faster filtering.
- Prevented installing mods into instances whose base game files have not been downloaded, with clear guidance on creating or downloading the instance first.
- Loader filter pills now adapt to the loaders you actually have installed locally.
- Rebuilt the search field into a unified control with an integrated search icon, quick-clear button, and accented focus styling.
- Discover now displays a "CurseForge coming soon" indicator while backend integration is prepared.

## Security and data protection

- Self-updater downloads are now cryptographically validated against published SHA-256 checksums before launching the installer.
- Modpack overrides extraction now enforces safety caps (up to 10,000 files and 4 GiB uncompressed) to protect against decompression bomb archives.
- The Windows uninstaller now prompts before deleting user data, giving clear choice between keeping saves and configs (default) or performing a complete wipe.
- The About tab now displays the app data storage location with details on what is stored there.

## World backups

- Added backup compression modes in Settings: Fast (standard deflate), Maximum (deflate 9), and Smallest (zstd).
- World backups now use a streaming zip writer to handle large worlds efficiently without excessive memory overhead.

## Interface and quality of life

- Added character limits and real-time visual capacity indicators (`used/max`) across all text fields (usernames, instance names, JVM arguments, paths, server addresses, search).
- The sidebar width now scales adaptively with the window size.
- Pages now preserve their scroll positions when switching tabs.
- Progress bars now report transfer speeds, downloaded bytes, throughput, and estimated time remaining.
- Improved contrast between secondary and disabled text tones across all themes.

## Performance and engineering

- Cut executable size in half (from ~41 MB down to ~19 MB) for faster downloads and a lighter desktop footprint.
- Added automated CI workflows covering formatting, strict Clippy checks, and test suites across Windows and Linux.
- Added automated UI flow test coverage for the onboarding sequence and installer integrity verification.

## Community and documentation

- Added an end-to-end installation walkthrough to the README with step-by-step instructions for Windows. Special thanks to @SniffBakaSniff for contributing the guide!

# MONORYX 1.2.2

Another quick hotfix because updating wasn't feeling as seamless as it should be.

## Fixes

- The installer now actually opens itself automatically once the update finishes downloading, so you're not left staring at the screen wondering if it did anything.
- Swapped the main button to "Run installer" once the download finishes, just in case you closed the installer wizard and need to run it again.
- Bumped the update download timeout to 10 minutes so slower connections don't randomly cut off with "error decoding response body" near the end.

# MONORYX 1.2.1

Well... turns out our GPU preference logic was doing the exact opposite of what it was supposed to do. Quick patch so your actual graphics card gets used.

## Fixes

- Fixed Minecraft ignoring your dedicated graphics card and maxing out integrated graphics instead. Turns out Windows DirectX uses `2` for High Performance and `1` for Power Saving, and we had them backwards. So clicking "High performance" was essentially begging Windows to run the game on Intel UHD/integrated graphics. That should actually be fixed now.
- Added a trailing semicolon to the DirectX GPU registry value so Windows doesn't get confused reading it.

# MONORYX 1.2.0

This release makes it easier to get back into a game, manage its files, and see what went wrong when Minecraft closes unexpectedly.

## Home and instances

- Home puts the selected instance beside its latest screenshot. The rest of your instances stay in a compact list below, and selecting one no longer moves the cards around.
- The new instance form walks through the name, Minecraft version, and loader. Version search includes Mojang's changelog when one is available.
- Worlds & Files shows each world's saved name, icon, game mode, version, last-played time, and size. Backups sit beside the selected world; restoring one creates a separate save.
- The screenshot gallery collects images from MONORYX instances. You can open the gallery from Home or the sidebar.
- Library shows the instance you are editing, gives installed content room to breathe, and asks before removing it. Downloads focuses on completed installs and failures instead of every successful file transfer.

## Discover and servers

- Discover uses two columns on wide screens. Project details expand in the results list with a version picker, full rendered description, and image viewer.
- The installer explains when a project has no compatible build. Downloads, image decoding, and metadata requests now have tighter limits so browsing stays responsive.
- Nexeu Servers has a native dashboard for server status, resource use, console output, power controls, and backups.

## Discord and game performance

- Discord activity is on by default for new settings. It shows the current instance and, when detected, the active world or the name saved in Minecraft's server list. Privacy switches and elapsed time remain in Settings.
- Discord profiles include fixed links to MONORYX and DemonZ Development. Activity now updates while the launcher is hidden, and a renderer reload no longer looks like a disconnect.
- On Windows, Minecraft's generic third-party server title uses the saved multiplayer server name when the address matches your list.
- Eco mode is now a lower-memory preset without extra JVM tuning flags. It is off by default for new settings because a lower memory limit can reduce FPS in demanding games. Existing instance choices remain in place.

## Interface and fixes

- Buttons have consistent sizing and stronger contrast across themes. Monochrome, Gloss, Soft pink, and Soft brown now cover more of the interface.
- Hover and page transitions are smoother. The instance loader picker animates its selection, and update checks and downloads show activity and progress in the app.
- Crash reports lead with a plain explanation and useful next steps; the full log is still available below.
- Windows startup no longer mistakes an older installed launcher for this release. The default window size is 1280×720, and the sidebar and dialogs fit smaller screens better.
- Update checks include eligible beta releases. On Windows, MONORYX downloads the matching installer and lets you choose when to run it.

# MONORYX 1.1.0 beta

## Loaders and content

- Fabric metadata handling accepts the API's flat and nested responses and picks a stable loader release.
- Forge and NeoForge version lists are parsed and sorted more reliably, including older version suffixes. Installer dependency checks catch more broken installs before launch.
- Discover filters mods by the selected instance's loader. Temporary metadata and server errors are retried.

## Launcher

- The sidebar, instance cards, Settings, and update controls received a simpler layout. Idle rendering and texture cleanup were reduced to use fewer resources.
- Window positioning was fixed for scaled Windows displays. Maximized and windowed startup, single-instance restore, and running installer updates work more reliably.
- Nexeu Servers gained power controls, streaming logs, and remote backup creation.
- Crash diagnostics gained checks for Java setup, JVM arguments, memory limits, and graphics driver problems.
