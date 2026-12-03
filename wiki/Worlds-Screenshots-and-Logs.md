# Worlds, Screenshots & Logs

MONORYX includes built-in tools for managing singleplayer worlds, browsing instance files, viewing screenshots, and diagnosing game output.

## Worlds & Files

Open **Worlds & Files** (`Ctrl+3`) to switch between **Worlds & backups** and **Files** for the active instance:

### Worlds & Backups

- **World list:** Reads `level.dat` metadata (world name, game mode, Minecraft version, last played timestamp, folder size, and world icon) directly from `<instance>/game/saves/`.
- **Quick Play Direct-Join (Minecraft 1.20+):** Select any world on a Minecraft 1.20 or newer instance and click **▶ Play World**. MONORYX launches Minecraft with `--quickPlaySingleplayer <folder_name>`, skipping the title screen and loading straight into that save.
- **World Backups:** Click **Back up now** to archive a world into `<instance>/backups/`. Choose your compression mode under **Settings -> Minecraft -> Backup compression**:
  - **Fast:** Low CPU overhead, fastest backup times.
  - **Maximum:** Smaller ZIP files for saves with many loose datapacks or files.
  - **Zstd:** Modern high-speed, high-ratio `.tar.zst` compression.
- **Safe Non-Destructive Restore:** Clicking **Restore as a new world** unpacks the backup into a separate new world folder so your existing save is never overwritten.
- **Import World (Folders, Nested Maps & `.zip` Archives):** Click **Import world** to choose **From folder…** (handles direct world folders, nested extracted map folders, or full `saves/` folders) or **From archive (.zip)…** (handles zipped Minecraft maps and MONORYX backups, automatically skipping `session.lock` and `__MACOSX/`). You can also drag and drop world folders or `.zip` worlds directly onto MONORYX.
- **Instance Folders Card:** Quick jump buttons for `saves`, `mods`, `resourcepacks`, `shaderpacks`, and `config` inside the built-in file browser, plus the top-bar **Open Folder** split button for your OS file manager.

## Dedicated Servers Page (`servers.dat`)

Open **Servers** directly from the main navigation (below **Instances**), via `/servers` in `Ctrl+K`, or by clicking **All servers →** on **Home** to manage servers saved in `<instance>/game/servers.dat`:

- **Live Server List Ping:** Shows server icon, ping latency (`ms`), live `online/max` player counts, version, and MOTD. Click **Ping** on any row or **Ping all** to refresh status.
- **Per-Server Playtime Tracking:** Automatically records time spent on each saved server while Minecraft runs and shows your cumulative playtime badge on each server card and on Home's **Quick Join** bar.
- **1-Click Multiplayer Join:** Click **▶ Join** (or a server chip in **Quick join** on **Home**) to launch Minecraft straight into that server using `--quickPlayMultiplayer` on 1.20+ or `--server`/`--port` on earlier versions.

### Built-In Files Browser

Switch to the **Files** tab to navigate `<instance>/game/` directly inside MONORYX and preview text files (`.toml`, `.json`, `.properties`, `.txt`, `.cfg`, `.log`) without opening an external editor.

## Screenshots Gallery

Open **Screenshots** from navigation or the **Home** screenshot card:

- Indexes screenshots across all instances automatically and lets you filter by instance.
- Uses off-thread thumbnail decoding with strict memory caps so large screenshot folders stay fast.
- Click **Copy** on any screenshot card, on Home's **Latest screenshot** header, or inside the full viewer to copy the image straight to your system clipboard.
- Click any screenshot to open the centered viewer with **Previous** / **Next** navigation, **Copy image**, **Open file**, and **Open folder**.
- On **Home**, browse your active instance's recent screenshots right in the card (or see the newest screenshot featured across the **Studio UI** hero banner) alongside your **Recent sessions** playtime sparkline.

## Live Logs & Crash Diagnostics

Open **Logs** from navigation or the **More** menu:

- **Severity Filters:** Filter live output by **All**, **Info**, **Warn**, or **Error**. Error, fatal, exception, and crash lines highlight in danger red; warnings highlight in amber.
- **Search Filter:** Type any mod ID, class name, or keyword into the search field to narrow visible lines instantly.
- **Auto-Scroll Toggle:** Turn off **Auto-scroll** while reading earlier output during a live session, and turn it back on to pin to the newest line.
- **Copy & Folder Shortcuts:** Copy only the currently filtered lines, clear the view, open `<data_root>/logs/`, or open `<instance>/game/logs/`.
- **Loader Installer Logs:** Collapsible tail viewers appear automatically when Forge or NeoForge installer logs exist.

### Guided Crash Report Dialog & One-Click Auto-Fix

When Minecraft exits with a non-zero exit code, MONORYX inspects the latest crash report and log tail and displays a plain-language **Let's get you back in game** dialog:

- Identifies the likely cause (memory limit, Java mismatch, missing dependency, mixin failure, OpenGL issue, etc.) with concrete numbered steps.
- Surfaces **One-Click Auto-Fix** actions tailored to the error—such as searching missing dependency mods directly in **Discover**, raising instance memory after an `OutOfMemoryError`, switching to Automatic Java, disabling Eco Mode, or repairing game files.
- Lets you copy the formatted report or upload it to **mclo.gs** for sharing a clean link when asking for help.
