# Themes, Fonts & UI Layouts

All visual settings live in **Settings -> Appearance** (`Ctrl+9`, then **Appearance**) and apply live with zero restart required.

## Interface Style: Classic vs. Studio

- **Classic (Default):** MONORYX's crisp, minimal utility layout with compact sharp-cornered controls and a balanced two-column Home view.
- **Studio (Optional):** A richer visual presentation featuring:
  - A full-bleed **Home Hero Banner** that uses your active instance's latest in-game screenshot (or a theme-harmonized gradient backdrop when no screenshot exists yet) with an adaptive text scrim.
  - Rounded card surfaces (`14px`) and controls (`9px`) with subtle top-edge sheen lines.
  - Inline stats, pin toggle, Play CTA, and 1-click Open Folder access directly on the hero card.

Toggle anytime from **Settings -> Appearance**, or type `/studio` or `/classic` in the Command Palette (`Ctrl+K`).

## Layout Density

Choose between two spacing modes:

- **Comfortable (Default):** Standard card padding (`18px`) and outer margins (`24px`).
- **Compact:** Tighter card padding (`12px`), outer margins (`14px`), and trimmer controls for smaller screens or high-density workflows.

Switch via **Settings -> Appearance** or `/compact` and `/comfortable`.

## Navigation Layouts

MONORYX supports three navigation layouts:

| Layout | Description | Slash Command |
| :--- | :--- | :--- |
| **Top Bar (Default)** | Horizontal header bar with adaptive page tabs, instance switcher, quick play, What's New sparkle button, and `Ctrl+K` search trigger. | `/topbar` |
| **Sidebar** | Full-height left sidebar (`212px`) with full labels, quick Play button, theme badge, clickable version pill, and account footer. | `/sidebar` |
| **Icon Rail** | Slim `64px` vertical icon rail that maximizes main canvas space and expands to `212px` on demand via the top toggle button. | `/rail` |

## Color Themes (Dark & Light)

### Dark Themes

| Theme | Palette Direction |
| :--- | :--- |
| **Aether** *(Default for new installs)* | Deep obsidian-slate surfaces (`#0C0E14`) with crisp indigo-blue accent (`#7C9CFF`). |
| **Obsidian** | Pure OLED near-black surfaces (`#07080A`) with neutral monochrome highlight. |
| **Emerald** | Deep pine charcoal with vivid emerald accent (`#34D399`). |
| **Crimson** | Dark volcanic slate with rose-crimson accent (`#F43F5E`). |
| **Nord** | Arctic polar slate (`#2E3440`) with frost-cyan accent (`#88C0D0`). |
| **Aurora** | Deep teal-slate with mint-aqua accent. |
| **Halloween** | Warm pumpkin-amber dark theme with subtle seasonal shell artwork. |
| **Monochrome** | Clean neutral dark gray with bright neutral accent. |
| **Midnight** | Deep navy-indigo dark surface with soft sky highlight. |
| **Forest** | Muted woodland slate with soft sage accent. |
| **Carbon** | Neutral graphite with warm sand-gold highlight. |

### Light Themes

| Theme | Palette Direction |
| :--- | :--- |
| **Paper Light** | Warm off-white paper canvas (`#F7F7F5`) with deep slate ink and royal blue accent. |
| **Frost Light** | Crisp cool-white canvas (`#F3F6FA`) with crisp slate borders and electric blue accent. |

Existing users upgrading from an earlier version keep their previously saved theme automatically.

## Custom Accent Color, Theme Share Codes & Dynamic Desktop Icon

- **Custom Accent Color:** Under **Settings -> Appearance -> Custom Accent Color**, click any preset color swatch or open the RGB color picker to override the active theme's accent color. MONORYX calculates WCAG 2.1 relative luminance for your chosen accent color and automatically chooses high-contrast dark or light foreground text on primary buttons, pills, and badges. Click **Reset accent** to return to the theme's built-in accent.
- **Theme Share Codes (`MXY1:...`):** Click **Copy share code** under **Share Theme** to copy a compact string encoding your active theme, custom accent, UI style, layout, density, and font scale. Paste any `MXY1:...` code from a friend and click **Apply code** to match their setup instantly.
- **Theme-Dynamic Window & Desktop Icon:** Whenever you switch themes or customize your accent color, MONORYX regenerates its monogram icon in the active palette, updates the running window and taskbar icon live, writes `<data_root>/theme-icon.ico`, and refreshes Windows Desktop and Start Menu shortcuts automatically.

## Fonts & Text Scaling

Under **Settings -> Appearance -> Typography & Fonts**, you can customize launcher typography in three ways:

1. **Font Presets:** Quick curated styles (`Default`, `System Sans`, `Geometric`, `Classic Serif`, `Monospace`).
2. **Installed System Fonts:** Search and pick any `.ttf` or `.otf` font family installed on Windows (`C:\Windows\Fonts`, `%LOCALAPPDATA%\Microsoft\Windows\Fonts`), macOS (`/System/Library/Fonts`, `/Library/Fonts`, `~/Library/Fonts`), or Linux (`/usr/share/fonts`, `~/.local/share/fonts`).
3. **Custom Fonts:** Click **Import .ttf / .otf...** (or drag a font file directly onto MONORYX). MONORYX validates the TrueType/OpenType header, copies it into `<data_root>/fonts/`, and applies it immediately. Delete unused imported fonts directly from the same section.

### CJK & Symbol Fallback Preservation

Changing your primary UI font never removes MONORYX's system fallback fonts. Chinese, Japanese, Korean, and Unicode symbol glyphs continue rendering properly across instance names and mod descriptions.

### Text Size Scale

Drag the **Text Size Scale** slider from `85%` to `130%` (or click `90%`, `100%`, `115%`, `125%`). MONORYX scales the interface cleanly via `egui` zoom factor and displays a **Live Typography Preview** card right below the slider.
