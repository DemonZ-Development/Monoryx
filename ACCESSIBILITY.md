# Accessibility Statement

## Commitment

DemonZDevelopment aims to keep MONORYX readable, predictable, and practical to navigate across displays, vision preferences, and keyboard-first workflows.

## What MONORYX Provides Today

### Display Contrast, Themes, and Density

- **Fourteen built-in themes:** Twelve dark palettes (including `Aether`, `Obsidian`, `Monochrome`, `Nord`, and `Frosted Aurora`) and two light palettes (`Paper light` and `Frost light`) in **Settings -> Appearance**.
- **Custom accent colors:** Built-in accent presets and reset control in **Settings -> Appearance**.
- **Layout and density:** Switch between **Top bar**, **Sidebar**, and **Icon rail** navigation, and choose between **Comfortable** and **Compact** spacing.

### Typography and Text Scaling

- **Text scale:** Resize launcher text between `85%` and `130%` in **Settings -> Appearance**.
- **Typeface options:** Pick built-in presets (`Default`, `System Sans`, `Geometric`, `Classic Serif`, `Monospace`), any installed system font, or import your own `.ttf` / `.otf` file (up to 24 MB).

### Motion and Audio Controls

- **Snowfall toggle:** Turn off **Gentle snowfall in the Frosted Aurora theme** in **Settings -> Launcher**.
- **Eco mode:** Enable **Use Eco mode by default** in **Settings -> Minecraft** (or toggle Eco mode per instance) to pause decorative tour/launcher effects and reduce game memory targets.
- **Audio controls:** Mute music from the top bar, disable **Play ambient background music** or adjust the `0%`–`100%` volume slider in **Settings -> Appearance**, run `/music` in the Command Palette, and pause playback when Minecraft runs or when the launcher loses focus.

### Keyboard Navigation, Focus, and Assistive Support

- **Platform accessibility tree:** MONORYX builds on `eframe` and `egui` with `accesskit` (`accesskit_winit`) enabled for standard controls, while custom buttons register accessible labels (`WidgetInfo`) alongside two-ring keyboard focus outlines.
- **Keyboard shortcuts:**
  - `Ctrl+K` / `Cmd+K` or `/` (outside text inputs): Open the Command Palette and slash commands (`/tour`, `/studio`, `/rail`, `/folder`, `/mods`, `/shaders`, `/music`, `/changelog`, and theme commands).
  - `Ctrl+1` through `Ctrl+9` / `Cmd+1` through `Cmd+9`: Jump between primary pages (`Home`, `Instances`, `Worlds`, `Discover`, `Library`, `Screenshots`, `Downloads`, `Accounts`, `Settings`).
  - `Ctrl+O` / `Cmd+O`: Open the selected instance directory.
  - `Ctrl+/` / `Cmd+/`: Open the Keyboard Shortcuts dialog (also available in **Settings -> About**).
  - `F2`: Jump to the **Screenshots** page.
  - `Esc`: Close open modals, dismiss the Command Palette, or skip the guided tour.

## Supported Environments

MONORYX ships desktop builds for **Windows 10/11** (`x64`), **Linux** (`x64`, X11 and Wayland, `glibc 2.35+`), and **macOS 11.0+** (`arm64` Apple Silicon and `x64` Intel).

## Known Limitations

- **Custom canvas and pointer interactions:** While standard widgets and labeled controls participate in `accesskit` and tab focus, custom graphics surfaces such as the 3D Skin Viewer rotation, screenshot filmstrip gestures, and drag-and-drop import still assume pointer input.
- **OS preference detection:** MONORYX does not read operating system High Contrast or Reduced Motion flags automatically at startup; switch to `Obsidian` or `Paper light`, adjust text scale (`85%`–`130%`), or turn off Snowfall in Settings.

## Reporting Accessibility Barriers

If part of MONORYX is hard to read, reach by keyboard, or use with assistive software:

- Open an [Accessibility Report](https://github.com/DemonZ-Development/Monoryx/issues/new?template=accessibility.yml) or [Bug Report](https://github.com/DemonZ-Development/Monoryx/issues/new?template=bug_report.yml) on GitHub.
- Email `support@demonzdevelopment.online` with `MONORYX Accessibility` in the subject line.
- Contact maintainers in the [DemonZ Discord](https://discord.gg/GYsTt96ypf).

Include your operating system, display resolution and scaling percentage, active theme and font scale setting, and a brief note describing what blocked you.
