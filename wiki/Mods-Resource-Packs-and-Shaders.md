# Mods, Resource Packs & Shaders

MONORYX includes built-in browsing, installation, dependency resolution, and update management for **Modrinth** and **CurseForge** content.

## Discovering Content

Open **Discover** (`Ctrl+3`) to search across four categories:

- **Mods**
- **Modpacks**
- **Resource Packs**
- **Shaders**

Switch between **Modrinth** and **CurseForge** using the source toggle at the top of the page.

### Automatic Compatibility Filtering

When an instance is selected, Discover automatically prefills your search filters with that instance's Minecraft version and mod loader (`fabric`, `quilt`, `forge`, or `neoforge`). Resource packs and shaders automatically ignore the mod loader filter so compatible packs always appear.

### CurseForge Proxy & Optional API Key

Out of the box, CurseForge searches route through MONORYX's official Cloudflare Worker proxy (`https://services.demonz.org/curseforge/v1`), so you do not need to create an API key. If you prefer to use your own CurseForge for Studios developer key or self-hosted proxy, configure it under **Settings -> Launcher -> Advanced CurseForge connection**. MONORYX only sends a custom API key to the official endpoint and stores it securely in your OS credential vault.

## 1-Click Performance & Shaders Pack

On any **Fabric** or **NeoForge** instance, open **Library** (`Ctrl+4`) on the **Mods** tab. If you have not yet installed the performance trio, MONORYX displays a **1-Click Performance & Shaders Pack** banner:

- **Sodium:** Modern OpenGL rendering engine replacement for significantly higher frame rates and lower frame-time stutter.
- **Lithium:** General-purpose server and client game logic optimization mod that preserves vanilla mechanics.
- **Iris Shaders:** Shader mod built to work alongside Sodium, supporting popular OptiFine shader packs.

Clicking **Install Sodium + Lithium + Iris** resolves the newest compatible versions for your Minecraft release and loader from Modrinth and skips any of the three that are already installed.

## Managing Installed Content (Library)

The **Library** page organizes everything installed in the active instance into **Mods**, **Resource Packs**, and **Shaders**:

- **Enable / Disable:** Toggles a file on or off cleanly (renaming with `.disabled`) without deleting it, updating `content.json` tracking at the same time.
- **Add Local File:** Click **+ Add Local File...** to pick `.jar` or `.zip` files from disk, or drag and drop files anywhere onto the launcher window.
- **Open Folder:** Click **Open mods/** (or `resourcepacks/` / `shaderpacks/`) to open the current content directory directly, or use the dropdown arrow to jump to any other instance folder.
- **Dependency Tree:** On the **Mods** tab, switch from **List** to **Dependency tree** to inspect which mods depend on which shared libraries and highlight missing required dependencies with one-click **Search on Discover** links.
- **Export Mod Lists:** Use **Export** to create an instance `.zip` pack, copy a formatted Markdown table or plain-text mod list to your clipboard, or save a `.txt` list into `exports/`.

## Compatible Update Checking

- MONORYX checks the selected instance for compatible mod, pack, and loader updates automatically on startup and every 30 minutes (toggleable in **Settings -> Launcher**).
- You can also run a manual scan anytime from **Library -> Check updates**.
- Update scans enforce a strict timeout and watchdog so slow upstream APIs never stall the UI.
- Only updates matching your instance's Minecraft version and loader are offered, and MONORYX never auto-installs mod updates without your click.
