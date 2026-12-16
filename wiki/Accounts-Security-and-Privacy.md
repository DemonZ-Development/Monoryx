# Accounts, Security & Privacy

MONORYX supports both official Microsoft accounts and local offline profiles while keeping credentials protected in your operating system's native secret store.

## Account Modes

### Microsoft Accounts

1. Open **Accounts** (or the first-run onboarding wizard) and click **Sign in with Microsoft**.
2. MONORYX starts an official OAuth 2.0 Device Code flow using its Mojang-approved Azure Application ID (`e6fe0b23-f185-4bbb-a6e1-7e72ed727a6f`).
3. Copy the displayed code and open `https://www.microsoft.com/link` in your browser to authorize access.
4. MONORYX exchanges the token chain (Microsoft OAuth -> Xbox Live -> XSTS -> Minecraft Services) and fetches your Minecraft profile, UUID, and official Mojang skin.
5. Before every launch, if your session token expires within 5 minutes, MONORYX refreshes it automatically using the stored refresh token.

### Offline Accounts

Offline profiles let you play singleplayer worlds or offline-mode LAN servers using any valid Minecraft username without signing in to Microsoft. Offline profiles use standard deterministic offline UUIDs and remain completely isolated from Microsoft account sessions and skins.

## Skins & 3D Skin Viewer

Open **Skins** to manage your appearance:

- **Interactive 3D Viewer:** Drag to rotate, scroll to zoom, toggle outer armor/hat layers, switch between Classic (`4px`) and Slim (`3px`) arms, and preview capes or elytra.
- **Offline Skin Management:** Load custom `.png` skins or choose default presets for offline profiles.
- **Automatic Mod Sync:** When enabled in **Settings -> Minecraft**, MONORYX synchronizes your offline skin into `CustomSkinLoader` and `OfflineSkins` directories before launching modded instances.
- **Multiplayer SkinsRestorer Support:** Upload your offline skin PNG to generate a CDN URL and copy a ready-to-paste `/skin url` command.

## Credential Vault Storage

MONORYX never writes Microsoft access tokens, refresh tokens, or custom CurseForge API keys in plain text inside `config.toml`. Instead, secrets are stored in your OS native credential manager via `keyring`:

- **Windows:** Windows Credential Manager
- **macOS:** Apple Keychain
- **Linux:** Secret Service / libsecret (`gnome-keyring`, `kwallet`)

## Security & Hardening Measures

- **Verified Downloads:** Mojang client JARs, libraries, assets, and Modrinth files verify cryptographic hashes (`SHA-1`, `SHA-512`) before being trusted.
- **Verified Self-Updates (Windows & Linux):** In-app launcher updates validate the official release endpoint, verify executable/archive magic headers (`MZ` on Windows, Debian `!<arch>`, RPM lead, tar/gzip/zstd), check expected file size, and verify the SHA-256 checksum before applying updates.
- **Per-Instance Sandbox Mode (Optional):** Enable **Sandbox** in **Edit instance -> Launch options** to launch Linux instances under Bubblewrap (`bwrap`) filesystem isolation and confine `HOME` / strip loader-injection variables on Windows and macOS.
- **Safe Archive Imports:** Importing `.mrpack` or MONORYX `.zip` exports enforces strict filename/path sanitization (`safe_file_name`) to block directory traversal, and strips dangerous JVM/game injection flags (such as `-javaagent`, `-agentlib`, `-Xbootclasspath`, `--patch-module`, and Log4j overrides) from untrusted instance archives.
- **Bounded Decoding:** Remote and local image decoding enforces file-size, pixel-dimension, and memory-allocation limits.
- **No Telemetry or Ad Trackers:** MONORYX only contacts Mojang, Microsoft/Xbox authentication, Modrinth, CurseForge (or its proxy), Adoptium Temurin (when installing managed Java), mclo.gs (only when you explicitly click Upload), and the DemonZ release update endpoint (if auto-check updates is enabled).
