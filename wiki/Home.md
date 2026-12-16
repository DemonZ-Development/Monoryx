# MONORYX Wiki

MONORYX is a native desktop launcher for Minecraft: Java Edition built in Rust with `eframe` and `egui`. It keeps each Minecraft setup isolated in its own instance folder, downloads and verifies official game files and mod loaders automatically, and stays lightweight on memory and CPU.

This wiki covers installation, daily workflows, customization, security, and how the launcher works under the hood.

## Documentation Index

| Guide | What You Will Find |
| :--- | :--- |
| [Getting Started](Getting-Started.md) | Installing MONORYX on Windows, macOS, and Linux, first-run onboarding, adding an account, and launching your first instance. |
| [Architecture & How It Works](Architecture-and-How-It-Works.md) | Internal design, data directory layout, Mojang manifest resolution, Java discovery, classpath assembly, AppCDS, and crash diagnostics. |
| [Instances & Custom Software](Instances-and-Custom-Software.md) | Managing isolated instances, Fabric/Quilt/Forge/NeoForge loaders, Custom Software profiles and extra JARs, 1-click folder access, and drag-and-drop imports. |
| [Mods, Resource Packs & Shaders](Mods-Resource-Packs-and-Shaders.md) | Searching Modrinth and CurseForge, 1-click Sodium + Lithium + Iris performance pack, dependency trees, and mod update checks. |
| [Themes, Fonts & UI Layouts](Themes-Fonts-and-UI-Layouts.md) | Classic vs Studio UI, Top Bar / Sidebar / Icon Rail layouts, 14 dark and light themes, custom accent colors, system/custom fonts, text scaling, and ambient music. |
| [Worlds, Screenshots & Logs](Worlds-Screenshots-and-Logs.md) | World saves, Quick Play direct-join (1.20+), compressed world backups, screenshots gallery, and live log filtering. |
| [Accounts, Security & Privacy](Accounts-Security-and-Privacy.md) | Microsoft OAuth Device Code sign-in, OS credential vault storage, offline accounts, 3D skin viewer, and import/update safety checks. |
| [Shortcuts & Command Palette](Shortcuts-and-Command-Palette.md) | Global keyboard shortcuts (`Ctrl+K`, `Ctrl+O`, `Ctrl+/`) and every Command Palette slash command. |
| [Troubleshooting & FAQ](Troubleshooting-and-FAQ.md) | Fixing Java mismatches, inspecting crash reports, resetting appearance settings, and answers to common questions. |

## Core Design Principles

- **Native performance:** Compiled Rust binary with direct OpenGL/WGPU rendering and no embedded browser runtime.
- **Isolated instances:** Every instance owns its own `mods/`, `saves/`, `config/`, `resourcepacks/`, `shaderpacks/`, `screenshots/`, and `logs/` folders while sharing immutable Minecraft assets and libraries.
- **Verified downloads:** Game assets, libraries, mods, and Windows/Linux updates validate SHA-1, SHA-512, or SHA-256 hashes before use.
- **Local-first storage:** Configuration, instances, and logs stay on your machine. Credentials live in your operating system's native secret store rather than plain text files.
