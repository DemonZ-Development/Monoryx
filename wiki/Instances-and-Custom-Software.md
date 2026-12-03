# Instances & Custom Software

MONORYX manages every Minecraft installation as an independent instance. Each instance keeps its own game directory (`mods/`, `saves/`, `config/`, `resourcepacks/`, `shaderpacks/`, `screenshots/`, `logs/`) so switching between modpacks, loaders, or Minecraft versions never causes file conflicts.

## Supported Mod Loaders

When creating an instance under **Instances -> + New instance**, you can choose from:

- **Vanilla:** Official Mojang Minecraft client with no mod loader.
- **Fabric:** Lightweight mod loader with fast updates for modern Minecraft versions.
- **Quilt:** Fabric-compatible mod loader with community tooling extensions.
- **Forge:** Classic mod loader used by many legacy and large content modpacks.
- **NeoForge:** Modern fork of Forge for Minecraft 1.20.2+.
- **Custom Software:** Flexible runtime mode for custom Minecraft version `.json` profiles, custom mod loaders, experimental clients, or extra classpath JARs.

## Using Custom Software

Use **Custom Software** when you want to run software that is not listed among the built-in loaders (such as Babric, Cleanroom, custom launcher profiles, or developer test builds).

### Creating a Custom Software Instance

1. Click **+ New instance**, enter an instance name, and choose the base Minecraft version.
2. On Step 2, select **Custom Software**.
3. Optional fields:
   - **Software name:** Display label shown on Home, Instances, and Library badges (for example, `Babric`, `Cleanroom`, or `Dev Client`).
   - **Version JSON:** Pick an existing profile already stored under `<data_root>/versions/`, click **Import version .json...** to copy and validate a Mojang-format version JSON file, or leave it at `Vanilla base (default)`.
   - **Extra classpath JARs:** Click **+ Attach .jar...** to attach one or more `.jar` or `.zip` archives. MONORYX copies them into `<instance>/custom-libs/` and prepends them to the Java classpath ahead of standard libraries.
4. Click **Create and install**.

### Local Libraries in Custom Version JSONs

Custom version profiles often reference locally built libraries that do not have an upstream Maven download URL. MONORYX recognizes `"local": true` (or an empty download URL) on any library entry inside a version JSON: the installer skips remote HTTP downloading for those libraries while still verifying they exist on disk and adding them to the launch classpath.

### Editing Custom Software Later

Open **Edit Instance -> General** on any Custom Software instance to rename the software label, swap or clear the imported version `.json`, or add/remove extra JARs in `custom-libs/`.

## 1-Click File Manager Access

Players and mod developers frequently need to drop files into instance folders directly. MONORYX provides a **1-click Open Folder split button** across **Home**, **Instances**, **Library**, **Worlds & Files**, and **Edit Instance**:

- Click the main **Open Folder** button to open the instance `game/` folder (or the active content tab's folder in **Library**, such as `mods/`, `resourcepacks/`, or `shaderpacks/`) in Windows Explorer, macOS Finder, or your Linux file manager.
- Click the dropdown arrow (`▾`) next to it to jump directly into any subfolder:
  - `mods/`
  - `resourcepacks/`
  - `shaderpacks/`
  - `saves/`
  - `config/`
  - `logs/`
  - `screenshots/`
- MONORYX creates the target subfolder automatically if it does not exist yet.
- From anywhere in the launcher, press `Ctrl+O` (or type `/folder`, `/mods`, `/shaders`, `/resourcepacks`, `/saves`, `/config` in the Command Palette) to open folders without clicking through menus.

## Window-Wide Drag-and-Drop Installer

Drag files from your desktop or file manager directly onto the MONORYX window:

| File Extension | Behavior |
| :--- | :--- |
| `.jar` | Copies the mod into the active instance's `mods/` folder and refreshes **Library**. |
| `.zip` (shader pack) | Detects `shaders/` entries inside the archive and installs it into `shaderpacks/`. |
| `.zip` (resource pack) | Copies the archive into `resourcepacks/`. |
| `.zip` (MONORYX export) | Detects `monoryx-instance.json`, sanitizes launch arguments, and imports it as a new instance. |
| `.mrpack` | Imports a Modrinth modpack as a new instance. |
| `.json` | Validates and imports a custom Minecraft version JSON profile into `versions/`. |
| `.ttf` / `.otf` | Imports the font into `fonts/` and activates it immediately in the UI. |

## Custom Icons & Pinned Favorites

- **Custom Icons:** Open **Edit Instance -> General** and click **Set icon...** to assign any `.png`, `.jpg`, or `.webp` image. MONORYX resizes it cleanly to `128x128` PNG and saves it at `<instance>/icon.png`.
- **Pinned Favorites:** Click **Pin** (`☆` / `★`) on Home, Instances, or Edit Instance to pin favorite instances to the top of Home, Instances, and the Top Bar switcher.

## Exporting, Duplicating & Importing Instances

- **Duplicate:** Copies the instance config, mods, worlds, and content tracking metadata in the background.
- **Export (.mrpack):** Creates a Modrinth v1 `.mrpack` modpack archive (`modrinth.index.json` + `overrides/` for mods, config, resource packs, and shaders) directly from **Edit Instance**.
- **Export (.zip):** Creates a portable MONORYX archive containing `monoryx-instance.json` plus mods, resource packs, and shaders.
- **Import (.mrpack / .zip / existing game folder):** Import Modrinth packs and MONORYX exports from **Instances -> Import**, or copy an existing `.minecraft` folder from **Worlds & Files -> Import instance**.

## Note on OptiFine

Built-in automated OptiFine installation is deferred to a future version because `optifine.net` gates downloads behind short-lived `adloadx` interstitial tokens and prohibits automated scraping or redistribution.

Today you have two options:

1. **Recommended for Minecraft 1.16+:** Use **Fabric** or **NeoForge** with the **1-Click Performance & Shaders Pack** (`Sodium` + `Lithium` + `Iris Shaders`) on the **Library** page, which supports modern shaders with higher frame rates and full mod compatibility.
2. **Manual / Custom setup:** Create a **Custom Software** instance (or open your Forge instance's `mods/` folder with `Ctrl+O`) and place files you downloaded directly from the official site.
