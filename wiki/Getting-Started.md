# Getting Started

This guide walks through installing MONORYX, completing first-run setup, and launching your first Minecraft instance.

## System Requirements

- **Operating System:** Windows 10/11 (64-bit), macOS 11+ (Intel or Apple Silicon), or 64-bit Linux (X11 or Wayland).
- **Graphics:** OpenGL 3.2+ compatible GPU driver.
- **Java:** Optional. MONORYX automatically detects installed Java runtimes and downloads a managed Adoptium Temurin runtime when a Minecraft version requires one you do not have.
- **Account:** A Microsoft account that owns Minecraft: Java Edition, or an offline username for local singleplayer and offline-mode LAN play.

## Installation

### Windows

1. Download `MONORYX-Setup-1.8.0.exe` (installer) or `monoryx-v1.8.0-windows-x64.zip` (portable).
2. Run the setup executable to install per-user without administrator rights, or extract the portable archive anywhere you have write permission.
3. Optional: check the `.mrpack` file association option during setup so double-clicking Modrinth modpacks opens them directly in MONORYX.

### macOS

1. Download `monoryx-v1.8.0-macos-universal.dmg` (or architecture tarballs `monoryx-v1.8.0-macos-arm64.tar.gz` / `monoryx-v1.8.0-macos-x64.tar.gz`).
2. Open the disk image and drag `MONORYX.app` into your `Applications` folder.
3. If macOS Gatekeeper warns about an unsigned binary on first launch, right-click `MONORYX.app` and select **Open**.

### Linux

1. **Debian / Ubuntu / Mint:** Download `monoryx-v1.8.0-linux-x64.deb` and install via Software/GDebi or `sudo apt install ./monoryx-v1.8.0-linux-x64.deb`.
2. **Fedora / openSUSE:** Download `monoryx-v1.8.0-linux-x64.rpm` and install via `sudo dnf install ./monoryx-v1.8.0-linux-x64.rpm`.
3. **Arch Linux:** Download `monoryx-v1.8.0-linux-x64.pkg.tar.zst` and install via `sudo pacman -U monoryx-v1.8.0-linux-x64.pkg.tar.zst`.
4. **All Linux distros (`glibc 2.35+`):** Run the standalone installer directly:
   ```bash
   curl -fsSL https://github.com/DemonZ-Development/Monoryx/releases/download/v1.8.0/monoryx-installer-linux.sh | bash
   ```
5. For manual offline installation, download `monoryx-v1.8.0-linux-x64.tar.gz`, extract it, and run `./install.sh` or `./monoryx`.

## First-Run Onboarding & Guided Quest Tour

When you open MONORYX for the first time, the onboarding wizard guides you through three steps:

1. **Welcome & Look:** Preview and pick a color theme (`Aether` outside December, `Frosted Aurora` December 1–26, plus 12 more dark and light themes) and choose between the **Classic** or **Studio** home style live.
2. **Account setup:** Sign in with Microsoft via the Device Code flow (opens `microsoft.com/link` in your browser) or enter an offline username. Choose or preview a companion avatar (`Pip`, `Mochi`, `Sprout`, `Lumi`, `Kiko`, `Nori`).
3. **Performance & Tour:** Accept the hardware-aware automatic RAM recommendation (or enter a custom limit), pick a Windows GPU preference, and optionally keep **Start quick guided tour** checked.

After finishing setup, your companion opens an interactive spotlight walkthrough across six quests covering **Home**, **Instances**, **Discover**, **Skins**, **Worlds & Files**, and **Settings**. Everything outside the highlighted control blurs softly while a curved pointer arrow guides your eye right to it. Click **Skip** (or press `Esc`) anytime, and replay either wizard later from **Settings -> Launcher** (`Replay Onboarding Wizard` / `Start Guided Avatar Tour`) or `/tour` in the Command Palette (`Ctrl+K`).

## Creating Your First Instance

1. Open **Instances** (or press `Ctrl+2`) and click **+ New instance**.
2. **Step 1 (Basics):** Give the instance a name (for example, `Survival 1.21`) and select a Minecraft version. Enable **Show snapshots and older versions** if you want snapshots or legacy releases.
3. **Step 2 (Loader):** Pick **Vanilla**, **Fabric**, **Quilt**, **Forge**, **NeoForge**, or **Custom Software**. For mod loaders, MONORYX picks the newest compatible loader version automatically.
4. Click **Create and install**. MONORYX downloads the client JAR, libraries, and game assets on the **Downloads** page.
5. Once ready, click **Play Minecraft** on **Home** or **Play** on the instance card.

## Next Steps

- Press `Ctrl+K` to search instances, switch pages, or run quick slash commands.
- Press `Ctrl+O` to open your active instance folder in your system file manager.
- Open **Settings -> Appearance** to try the **Studio** UI, **Icon Rail** layout, **Paper Light** or **Frost Light** themes, or custom fonts.
