# Troubleshooting & FAQ

Answers to common questions and quick fixes for launch, Java, graphics, and appearance issues.

## Game Launch & Java

### "Found Java X but Minecraft Y needs Java Z"
Minecraft requires different Java major versions depending on release era:
- **Minecraft 1.16.5 and older:** Java 8
- **Minecraft 1.17 to 1.20.4:** Java 17
- **Minecraft 1.20.5 and newer:** Java 21

**Fix:** Open **Settings -> Java & GPU** (or **Edit Instance -> Performance**) and set **Java Mode** to **Automatic**. On the next launch, MONORYX will pick a compatible installed runtime or download a managed Adoptium Temurin runtime automatically.

### Minecraft Crashes Right After Clicking Play
1. Read the **Let's get you back in game** crash report modal that opens after a non-zero exit.
2. Check **What to try** and click the suggested action (for example, **Review mods** if a required library mod is missing, or **Repair game files** if a download was interrupted).
3. Open **Logs**, filter by **Error**, and inspect the first exception in the trace.
4. If asking for help in a community server, expand **Share a link for help** in the crash dialog and click **Upload to mclo.gs**.

### AppCDS Startup Archive Says "Out of Date"
JVM AppCDS archives snapshot class metadata for a specific classpath. Whenever you add, remove, or update mods or change your loader version, the classpath changes and the JVM skips the old archive safely. Open **Settings -> Minecraft -> Advanced launch & backups** and click **Re-record startup archive**, then launch and quit Minecraft normally once.

### Game Runs on Integrated Graphics Instead of Dedicated GPU (Windows)
Open **Settings -> Java & GPU**, check **Detected GPUs**, and set **GPU preference** to **High Performance**. MONORYX registers the active Java executable for high-performance GPU selection before launching.

## Mods, Loaders & Custom Software

### Can I Drop Mod JARs Manually Without Using Discover?
Yes. Either drag and drop `.jar` files straight onto the MONORYX window, click **+ Add Local File...** on the **Library** page, or press `Ctrl+O` (or click **Open Folder -> mods/**) to drop them into `mods/` directly.

### Why Is My Mod Not Loading in a Vanilla Instance?
Vanilla Minecraft ignores `mods/`. Create a **Fabric**, **Quilt**, **Forge**, **NeoForge**, or **Custom Software** instance instead.

### What Happened to OptiFine Support?
Automated OptiFine installation is deferred to a later release because `optifine.net` uses ad-interstitial download gates (`adloadx`) and forbids automated scraping or redistribution. For shaders and FPS boosts on modern Minecraft, use **Fabric** or **NeoForge** with the **1-Click Performance & Shaders Pack** (`Sodium + Lithium + Iris`) in **Library**.

## Appearance, Fonts & Updates

### I Imported a Font or Text Scale That Looks Strange. How Do I Reset It?
- Open **Settings -> Appearance -> Typography & Fonts** and click **Default** under Font Presets and **Reset** next to Text Size Scale.
- If the UI is too large to reach Settings, close MONORYX, open `<data_root>/config.toml` in a text editor, and remove the `font` and `font_scale` lines. MONORYX will fall back to its built-in default font at `100%` scale on next launch.

### How Do I Re-Read the Release Notes After Closing What's New?
Click the version pill (`v1.7.0`) in the Sidebar, click the sparkle (`✨`) button in the Top Bar or Icon Rail, go to **Settings -> About -> View Changelog / What's New**, or run `/changelog` in the Command Palette (`Ctrl+K`).

### Where Are Launcher Logs Stored?
- **Launcher logs:** `<data_root>/logs/` (click **Settings -> About -> Open Logs Folder**).
- **Per-instance game logs:** `<data_root>/instances/<id>/game/logs/` (press `Ctrl+O` -> open `logs/`).

### Windows SmartScreen or macOS Gatekeeper Warning
MONORYX is an open-source project distributed without an expensive commercial EV signing certificate. On Windows, click **More info -> Run anyway** after verifying the SHA-256 checksum from the release page. On macOS, right-click `MONORYX.app` and click **Open**.

### MONORYX Does Not Open on Linux or No Desktop Shortcut Appeared
- **Use v1.7.1+:** Earlier `v1.7.0` Linux builds required `GLIBC_2.43`, which caused silent loader aborts on Ubuntu 22.04/24.04 and Debian 12/13. Update to **v1.7.1** using `monoryx-installer-linux.sh`.
- **Check runtime dependencies & logs:** Run `~/.local/bin/monoryx` from a terminal to view any loader or graphics errors, or run `ldd ~/.local/bin/monoryx` to verify `libdbus-1.so.3` and OpenGL/X11 libraries are present.
- **Desktop & PATH:** Re-running `./monoryx-installer-linux.sh` automatically configures `~/.local/bin` in `~/.profile`, creates a `~/Desktop/monoryx.desktop` shortcut when `~/Desktop` exists, and refreshes the applications menu database.
