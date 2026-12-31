use crate::account::offline::OfflineProfile;
use crate::error::{MonoryxError, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;
mod secrets;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MusicTrack {
    #[default]
    MatchTheme,
    AetherDrift,
    WinterChimes,
    Hearthside,
    MidnightCalm,
    Custom(String),
}

impl MusicTrack {
    #[must_use]
    pub const fn presets() -> [Self; 5] {
        [
            Self::MatchTheme,
            Self::AetherDrift,
            Self::WinterChimes,
            Self::Hearthside,
            Self::MidnightCalm,
        ]
    }

    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Self::MatchTheme => "Match active theme".to_string(),
            Self::AetherDrift => "Aether Drift".to_string(),
            Self::WinterChimes => "Winter Chimes".to_string(),
            Self::Hearthside => "Hearthside".to_string(),
            Self::MidnightCalm => "Midnight Calm".to_string(),
            Self::Custom(name) => format!("Custom: {name}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum CloseAction {
    Never,
    Minimize,
    #[default]
    #[serde(
        alias = "close",
        alias = "Close",
        alias = "Hide",
        alias = "hide",
        alias = "keep_open",
        alias = "keepopen",
        alias = "keep-open"
    )]
    Hide,
}

impl CloseAction {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Never => "Keep launcher open",
            Self::Minimize => "Minimize",
            Self::Hide => "Close / Hide (restore after game exits)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum GpuPreference {
    #[default]
    System,
    HighPerformance,
    PowerSaving,
}

impl GpuPreference {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::HighPerformance => "High performance",
            Self::PowerSaving => "Power saving",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThemeKind {
    #[default]
    Aether,
    Monochrome,
    Gloss,
    Aurora,
    Halloween,
    SoftPink,
    SoftBrown,
    Obsidian,
    Emerald,
    Crimson,
    Nord,
    Christmas,
    PaperLight,
    FrostLight,
}

impl ThemeKind {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Aether => "Aether",
            Self::Monochrome => "Monochrome",
            Self::Gloss => "Gloss",
            Self::Aurora => "Aurora",
            Self::Halloween => "Halloween",
            Self::SoftPink => "Soft pink",
            Self::SoftBrown => "Soft brown",
            Self::Obsidian => "Obsidian",
            Self::Emerald => "Emerald",
            Self::Crimson => "Crimson",
            Self::Nord => "Nord",
            Self::Christmas => "Frosted Aurora",
            Self::PaperLight => "Paper light",
            Self::FrostLight => "Frost light",
        }
    }

    #[must_use]
    pub const fn short_badge(self) -> (&'static str, &'static str) {
        match self {
            Self::Aether => ("★", "Aether"),
            Self::Monochrome => ("○", "Mono"),
            Self::Gloss => ("✨", "Gloss"),
            Self::Aurora => ("🌌", "Aurora"),
            Self::Halloween => ("🎃", "Spooky"),
            Self::SoftPink => ("🌸", "Pink"),
            Self::SoftBrown => ("🍂", "Brown"),
            Self::Obsidian => ("●", "OLED"),
            Self::Emerald => ("♦", "Emerald"),
            Self::Crimson => ("♦", "Crimson"),
            Self::Nord => ("❄", "Nord"),
            Self::Christmas => ("❄", "Frosted"),
            Self::PaperLight => ("☀", "Paper"),
            Self::FrostLight => ("❄", "Frost"),
        }
    }

    #[must_use]
    pub const fn is_light(self) -> bool {
        matches!(self, Self::PaperLight | Self::FrostLight)
    }

    #[must_use]
    pub const fn dark_themes() -> [Self; 12] {
        [
            Self::Aether,
            Self::Monochrome,
            Self::Obsidian,
            Self::Gloss,
            Self::Aurora,
            Self::Emerald,
            Self::Nord,
            Self::Crimson,
            Self::Halloween,
            Self::Christmas,
            Self::SoftPink,
            Self::SoftBrown,
        ]
    }

    #[must_use]
    pub const fn seasonal_default(month: u32, day: u32) -> Self {
        if month == 12 && day >= 1 && day <= 26 {
            Self::Christmas
        } else {
            Self::Aether
        }
    }

    #[must_use]
    pub fn seasonal_default_today() -> Self {
        use chrono::Datelike as _;
        let today = chrono::Local::now().date_naive();
        Self::seasonal_default(today.month(), today.day())
    }

    #[must_use]
    pub const fn light_themes() -> [Self; 2] {
        [Self::PaperLight, Self::FrostLight]
    }

    #[must_use]
    pub const fn all() -> [Self; 14] {
        [
            Self::Aether,
            Self::Monochrome,
            Self::Obsidian,
            Self::Gloss,
            Self::Aurora,
            Self::Emerald,
            Self::Nord,
            Self::Crimson,
            Self::Halloween,
            Self::Christmas,
            Self::SoftPink,
            Self::SoftBrown,
            Self::PaperLight,
            Self::FrostLight,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum UiStyle {
    #[default]
    Classic,
    Studio,
}

impl UiStyle {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classic",
            Self::Studio => "Studio",
        }
    }

    #[must_use]
    pub const fn hint(self) -> &'static str {
        match self {
            Self::Classic => "Clean, crisp cards and the familiar MONORYX home layout.",
            Self::Studio => {
                "Full-bleed screenshot hero banner, unified rounded surfaces, and modern polish."
            }
        }
    }

    #[must_use]
    pub const fn all() -> [Self; 2] {
        [Self::Classic, Self::Studio]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum UiDensity {
    #[default]
    Comfortable,
    Compact,
}

impl UiDensity {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Comfortable => "Comfortable",
            Self::Compact => "Compact",
        }
    }

    #[must_use]
    pub const fn hint(self) -> &'static str {
        match self {
            Self::Comfortable => "Generous breathing room for cards and lists.",
            Self::Compact => "Tighter margins to fit more instances and mods on screen.",
        }
    }

    #[must_use]
    pub const fn all() -> [Self; 2] {
        [Self::Comfortable, Self::Compact]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FontChoice {
    #[default]
    Default,
    SystemSans,
    Geometric,
    ClassicSerif,
    Monospace,
    SystemFamily(String),
    CustomFile(String),
}

impl FontChoice {
    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Self::Default => "Default".to_string(),
            Self::SystemSans => "System Sans".to_string(),
            Self::Geometric => "Geometric".to_string(),
            Self::ClassicSerif => "Classic Serif".to_string(),
            Self::Monospace => "Monospace".to_string(),
            Self::SystemFamily(name) => name.clone(),
            Self::CustomFile(file) => file
                .trim_end_matches(".ttf")
                .trim_end_matches(".otf")
                .trim_end_matches(".TTF")
                .trim_end_matches(".OTF")
                .to_string(),
        }
    }

    #[must_use]
    pub fn presets() -> [Self; 5] {
        [
            Self::Default,
            Self::SystemSans,
            Self::Geometric,
            Self::ClassicSerif,
            Self::Monospace,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum UiLayout {
    Sidebar,
    #[default]
    Topbar,
    Rail,
}

impl UiLayout {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Sidebar => "Sidebar",
            Self::Topbar => "Top bar",
            Self::Rail => "Icon rail",
        }
    }

    #[must_use]
    pub const fn hint(self) -> &'static str {
        match self {
            Self::Sidebar => "Classic vertical navigation with every page one click away.",
            Self::Topbar => "Compact header with quick play, global search, and a status strip.",
            Self::Rail => "Sleek collapsible icon rail that maximizes workspace width.",
        }
    }

    #[must_use]
    pub const fn all() -> [Self; 3] {
        [Self::Topbar, Self::Sidebar, Self::Rail]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryDefaults {
    #[serde(default = "crate::utils::system::default_min_memory_mb")]
    pub min_mb: u64,
    #[serde(default = "crate::utils::system::default_max_memory_mb")]
    pub max_mb: u64,
}

impl Default for MemoryDefaults {
    fn default() -> Self {
        Self {
            min_mb: crate::utils::system::default_min_memory_mb(),
            max_mb: crate::utils::system::default_max_memory_mb(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct JavaDefaults {
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub custom_path: String,
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct CurseForgeSettings {
    #[serde(default, skip_serializing)]
    pub api_key: String,
    #[serde(default)]
    pub custom_endpoint: String,
}

impl std::fmt::Debug for CurseForgeSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CurseForgeSettings")
            .field("custom_endpoint", &self.custom_endpoint)
            .finish_non_exhaustive()
    }
}

impl CurseForgeSettings {
    #[must_use]
    pub fn has_custom_key(&self) -> bool {
        !self.api_key.trim().is_empty()
    }

    #[must_use]
    pub fn is_configured(&self) -> bool {
        true
    }

    pub fn clear_custom(&mut self) {
        self.api_key.clear();
        self.custom_endpoint.clear();
    }
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct NexeuSettings {
    #[serde(default, skip_serializing)]
    pub api_key: String,
}

impl std::fmt::Debug for NexeuSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("NexeuSettings")
            .finish_non_exhaustive()
    }
}

impl NexeuSettings {
    #[must_use]
    pub fn has_key(&self) -> bool {
        !self.api_key.trim().is_empty()
    }

    pub fn clear(&mut self) {
        self.api_key.clear();
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum BackupCompression {
    #[default]
    Fast,

    Maximum,

    Zstd,
}

impl BackupCompression {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Fast => "Fast (default deflate)",
            Self::Maximum => "Maximum (deflate 9)",
            Self::Zstd => "Smallest (zstd)",
        }
    }

    #[must_use]
    pub const fn hint(self) -> &'static str {
        match self {
            Self::Fast => "Quickest to write. Choose this if you back up often.",
            Self::Maximum => "Smaller files, slower to write and read.",
            Self::Zstd => {
                "Smallest files and still fast. MONORYX restores these fine, but Windows \
                 Explorer cannot open them."
            }
        }
    }

    #[must_use]
    pub const fn deflate_level(self) -> Option<i64> {
        match self {
            Self::Fast => None,
            Self::Maximum | Self::Zstd => Some(9),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum VerifyLevel {
    #[default]
    Quick,
    Full,
}

impl VerifyLevel {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Quick => "Fast check (size only)",
            Self::Full => "Full check (hash every file)",
        }
    }

    #[must_use]
    pub const fn hint(self) -> &'static str {
        match self {
            Self::Quick => {
                "Recommended. Repair game files still does a complete hash check whenever you ask for it."
            }
            Self::Full => "Safest, but adds seconds to every launch on a heavily modded instance.",
        }
    }

    pub const fn as_verify(self) -> crate::minecraft::installer::Verify {
        match self {
            Self::Quick => crate::minecraft::installer::Verify::Quick,
            Self::Full => crate::minecraft::installer::Verify::Full,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum JvmPreset {
    None,
    #[default]
    Aikar,
    Shenandoah,
    GenerationalZgc,
    LowMemory,
    HighThroughput,
}

impl JvmPreset {
    #[must_use]
    pub const fn all() -> [Self; 6] {
        [
            Self::Aikar,
            Self::Shenandoah,
            Self::GenerationalZgc,
            Self::HighThroughput,
            Self::LowMemory,
            Self::None,
        ]
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "Vanilla (no extra flags)",
            Self::Aikar => "Aikar's G1GC (recommended)",
            Self::Shenandoah => "Shenandoah GC (ultra-low pause)",
            Self::GenerationalZgc => "Generational ZGC (Java 21+)",
            Self::HighThroughput => "High Throughput G1GC (modpacks 8GB+)",
            Self::LowMemory => "Low Memory / Budget (<4GB RAM)",
        }
    }

    #[must_use]
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Aikar => "Aikar",
            Self::Shenandoah => "Shenandoah",
            Self::GenerationalZgc => "ZGC",
            Self::HighThroughput => "High Throughput",
            Self::LowMemory => "Low RAM",
        }
    }

    #[must_use]
    pub const fn flags(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Aikar => concat!(
                "-XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=200 ",
                "-XX:+UnlockExperimentalVMOptions -XX:+DisableExplicitGC ",
                "-XX:G1NewSizePercent=30 -XX:G1MaxNewSizePercent=40 -XX:G1HeapRegionSize=8M ",
                "-XX:G1ReservePercent=20 -XX:G1HeapWastePercent=5 -XX:G1MixedGCCountTarget=4 ",
                "-XX:InitiatingHeapOccupancyPercent=15 -XX:G1MixedGCLiveThresholdPercent=90 ",
                "-XX:G1RSetUpdatingPauseTimePercent=5 -XX:SurvivorRatio=32 ",
                "-XX:+PerfDisableSharedMem -XX:MaxTenuringThreshold=1 ",
                "-Dusing.aikars.flags=https://mcflags.emc.gs -Daikarsnewflags=true"
            ),
            Self::Shenandoah => concat!(
                "-XX:+UseShenandoahGC -XX:+UnlockExperimentalVMOptions ",
                "-XX:ShenandoahGCMode=satb -XX:ShenandoahGCHeuristics=adaptive ",
                "-XX:+AlwaysPreTouch -XX:+DisableExplicitGC"
            ),
            Self::GenerationalZgc => concat!(
                "-XX:+UseZGC -XX:+ZGenerational -XX:+UnlockExperimentalVMOptions ",
                "-XX:+AlwaysPreTouch -XX:+DisableExplicitGC"
            ),
            Self::HighThroughput => concat!(
                "-XX:+UseG1GC -XX:+ParallelRefProcEnabled -XX:MaxGCPauseMillis=130 ",
                "-XX:+UnlockExperimentalVMOptions -XX:+DisableExplicitGC -XX:+AlwaysPreTouch ",
                "-XX:G1NewSizePercent=28 -XX:G1MaxNewSizePercent=38 -XX:G1ReservePercent=15 ",
                "-XX:G1HeapRegionSize=16M -XX:InitiatingHeapOccupancyPercent=20"
            ),
            Self::LowMemory => "-XX:+UseSerialGC -XX:+DisableExplicitGC -XX:+AlwaysPreTouch",
        }
    }

    #[must_use]
    pub const fn flags_for_java(self, java_major: u32) -> &'static str {
        if matches!(self, Self::GenerationalZgc) && java_major >= 24 {
            return concat!(
                "-XX:+UseZGC -XX:+UnlockExperimentalVMOptions ",
                "-XX:+AlwaysPreTouch -XX:+DisableExplicitGC"
            );
        }
        self.flags()
    }

    #[must_use]
    pub const fn hint(self) -> &'static str {
        match self {
            Self::None => "Vanilla launcher behavior. No extra garbage collector flags injected.",
            Self::Aikar => {
                "The community standard for Minecraft. Optimizes G1GC to prevent garbage collection lag spikes during long sessions."
            }
            Self::Shenandoah => {
                "Reduces GC pause times down to single-digit milliseconds. Excellent for Java 11, 17, and 21 on multi-core CPUs."
            }
            Self::GenerationalZgc => {
                "Next-generation ultra-low latency collector for Java 21+. Keeps GC pause times under 1ms even with high memory heaps."
            }
            Self::HighThroughput => {
                "Aggressively tuned for heavy 200+ modpacks with 8GB or more allocated RAM to maximize FPS stability."
            }
            Self::LowMemory => {
                "Uses lightweight Serial GC to minimize memory overhead on budget PCs or laptops with less than 4GB allocated."
            }
        }
    }
}

#[must_use]
pub fn normalize_jvm_args_for_java(args: &str, java_major: u32) -> String {
    if java_major < 24
        || (!args.contains("-XX:+ZGenerational") && !args.contains("-XX:-ZGenerational"))
    {
        return args.to_string();
    }
    let mut kept = Vec::new();
    let mut in_quotes = false;
    let mut escaped = false;
    let mut token_start = None;
    for (idx, ch) in args.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' && in_quotes {
            escaped = true;
            continue;
        }
        if ch == '"' {
            in_quotes = !in_quotes;
            if token_start.is_none() {
                token_start = Some(idx);
            }
            continue;
        }
        if ch.is_whitespace() && !in_quotes {
            if let Some(start) = token_start.take() {
                let token = &args[start..idx];
                if token != "-XX:+ZGenerational" && token != "-XX:-ZGenerational" {
                    kept.push(token);
                }
            }
        } else if token_start.is_none() {
            token_start = Some(idx);
        }
    }
    if let Some(start) = token_start {
        let token = &args[start..];
        if token != "-XX:+ZGenerational" && token != "-XX:-ZGenerational" {
            kept.push(token);
        }
    }
    kept.join(" ")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LauncherConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credentials_id: Option<String>,
    #[serde(default)]
    pub discord: crate::discord::Settings,
    #[serde(default)]
    pub discord_v17_default_applied: bool,
    #[serde(default)]
    pub theme: ThemeKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_accent: Option<[u8; 3]>,
    #[serde(default)]
    pub ui_layout: UiLayout,
    #[serde(default)]
    pub ui_style: UiStyle,
    #[serde(default)]
    pub ui_density: UiDensity,
    #[serde(default)]
    pub font: FontChoice,
    #[serde(default = "default_font_scale")]
    pub font_scale: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_seen_changelog_version: Option<String>,
    #[serde(default = "default_true")]
    pub show_changelog_on_update: bool,
    #[serde(default)]
    pub profile: Option<OfflineProfile>,
    #[serde(default)]
    pub close_action: CloseAction,
    #[serde(default = "default_true")]
    pub remember_instance: bool,
    #[serde(default)]
    pub selected_instance: Option<String>,
    #[serde(default = "default_last_page")]
    pub last_page: String,
    #[serde(default)]
    pub resume_last_page: bool,
    #[serde(default)]
    pub memory: MemoryDefaults,
    #[serde(default)]
    pub java: JavaDefaults,
    #[serde(default)]
    pub gpu_preference: GpuPreference,
    #[serde(default)]
    pub default_jvm_args: String,
    #[serde(default)]
    pub default_game_args: String,
    #[serde(default = "default_width")]
    pub window_width: f32,
    #[serde(default = "default_height")]
    pub window_height: f32,
    #[serde(default = "default_true")]
    pub start_maximized: bool,
    #[serde(default = "default_true")]
    pub completed_onboarding: bool,
    #[serde(default = "default_true")]
    pub completed_tour: bool,
    #[serde(default = "default_parallel")]
    pub parallel_downloads: usize,
    #[serde(default)]
    pub show_snapshots: bool,
    #[serde(default)]
    pub show_betas: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub companion_choice: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub completed_tour_quests: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub favorite_projects: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_holiday_greeting: Option<String>,
    #[serde(default)]
    pub dismissed_christmas_suggestion: bool,
    #[serde(default)]
    pub default_sandbox: bool,
    #[serde(default = "default_true")]
    pub snowfall_enabled: bool,
    #[serde(default = "default_true")]
    pub music_enabled: bool,
    #[serde(default = "default_music_volume")]
    pub music_volume: f32,
    #[serde(default)]
    pub music_track: MusicTrack,
    #[serde(default = "default_true")]
    pub music_pause_in_game: bool,
    #[serde(default)]
    pub music_pause_unfocused: bool,
    #[serde(default)]
    pub boost_mode: bool,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default = "default_true")]
    pub auto_check_instance_updates: bool,
    #[serde(default = "default_true")]
    pub skins_restorer_compat: bool,
    #[serde(default = "default_true")]
    pub offline_skin_mod_compat: bool,
    #[serde(default)]
    pub skin_server_url: String,
    #[serde(default)]
    pub last_uploaded_skin_url: Option<String>,
    #[serde(default)]
    pub curseforge: CurseForgeSettings,
    #[serde(default)]
    pub nexeu: NexeuSettings,
    #[serde(default)]
    pub microsoft_profile: Option<crate::account::microsoft::MicrosoftProfile>,
    #[serde(default)]
    pub microsoft_client_id: String,
    #[serde(default)]
    pub use_microsoft_auth: bool,
    #[serde(default)]
    pub backup_compression: BackupCompression,
    #[serde(default)]
    pub verify_level: VerifyLevel,
    #[serde(default)]
    pub jvm_preset: JvmPreset,
    #[serde(default)]
    pub appcds: bool,
}

fn default_last_page() -> String {
    "home".to_string()
}
fn default_width() -> f32 {
    1280.0
}
fn default_height() -> f32 {
    720.0
}
fn default_parallel() -> usize {
    6
}
fn default_font_scale() -> f32 {
    1.0
}
fn default_music_volume() -> f32 {
    0.25
}

impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            credentials_id: None,
            theme: ThemeKind::seasonal_default_today(),
            custom_accent: None,
            ui_layout: UiLayout::default(),
            ui_style: UiStyle::default(),
            ui_density: UiDensity::default(),
            font: FontChoice::default(),
            font_scale: default_font_scale(),
            last_seen_changelog_version: None,
            show_changelog_on_update: true,
            discord: crate::discord::Settings::default(),
            discord_v17_default_applied: true,
            profile: None,
            close_action: CloseAction::Hide,
            remember_instance: true,
            selected_instance: None,
            last_page: "home".to_string(),
            resume_last_page: false,
            memory: MemoryDefaults::default(),
            java: JavaDefaults {
                mode: "automatic".to_string(),
                custom_path: String::new(),
            },
            gpu_preference: GpuPreference::default(),
            default_jvm_args: String::new(),
            default_game_args: String::new(),
            window_width: default_width(),
            window_height: default_height(),
            start_maximized: true,
            completed_onboarding: false,
            completed_tour: false,
            parallel_downloads: 6,
            show_snapshots: false,
            show_betas: false,
            companion_choice: None,
            completed_tour_quests: Vec::new(),
            favorite_projects: Vec::new(),
            last_holiday_greeting: None,
            dismissed_christmas_suggestion: false,
            default_sandbox: false,
            snowfall_enabled: true,
            music_enabled: true,
            music_volume: default_music_volume(),
            music_track: MusicTrack::default(),
            music_pause_in_game: true,
            music_pause_unfocused: false,
            boost_mode: false,
            auto_check_updates: true,
            auto_check_instance_updates: true,
            skins_restorer_compat: true,
            offline_skin_mod_compat: true,
            skin_server_url: String::new(),
            last_uploaded_skin_url: None,
            curseforge: CurseForgeSettings {
                api_key: String::new(),
                custom_endpoint: String::new(),
            },
            nexeu: NexeuSettings::default(),
            microsoft_profile: None,
            microsoft_client_id: String::new(),
            use_microsoft_auth: false,
            backup_compression: BackupCompression::default(),
            verify_level: VerifyLevel::default(),
            jvm_preset: JvmPreset::default(),
            appcds: false,
        }
    }
}

impl LauncherConfig {
    #[must_use]
    pub fn active_account(&self) -> Option<crate::account::Account> {
        self.active_account_ref().map(|account| account.to_owned())
    }

    #[must_use]
    pub fn active_account_ref(&self) -> Option<crate::account::AccountRef<'_>> {
        if self.use_microsoft_auth {
            if let Some(ms) = &self.microsoft_profile {
                return Some(crate::account::AccountRef::Microsoft(ms));
            }
        }
        self.profile
            .as_ref()
            .map(crate::account::AccountRef::Offline)
    }

    #[must_use]
    pub fn is_offline_active(&self) -> bool {
        self.active_account_ref()
            .is_some_and(|account| account.is_offline())
    }

    #[must_use]
    pub fn effective_skin_server_url(&self) -> &str {
        let trimmed = self.skin_server_url.trim();
        if trimmed.is_empty() {
            crate::utils::links::DEFAULT_SKIN_SERVER_URL
        } else {
            trimmed
        }
    }

    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = std::fs::read_to_string(path)?;
        let mut config: Self = match toml::from_str(&text) {
            Ok(config) => config,
            Err(error) => {
                let backup = path.with_extension("toml.bak");
                let backup_text = std::fs::read_to_string(&backup).map_err(|_| {
                    MonoryxError::TomlDe(format!(
                        "{error}. Configuration was preserved at {}",
                        path.display()
                    ))
                })?;
                let recovered: Self = toml::from_str(&backup_text).map_err(|_| {
                    MonoryxError::TomlDe(format!(
                        "{error}. Configuration and its backup were preserved."
                    ))
                })?;
                let preserved =
                    path.with_extension(format!("corrupt-{}.toml", uuid::Uuid::new_v4()));
                std::fs::copy(path, &preserved)?;
                crate::utils::fs::atomic_write_str(path, &backup_text)?;
                tracing::warn!("Recovered launcher settings from backup; damaged configuration preserved at {}", preserved.display());
                recovered
            }
        };
        let legacy_secrets = secrets::Secrets::from_config(&config);
        if !legacy_secrets.is_empty() {
            config.save(path)?;
            config.credentials_id = toml::from_str::<Self>(&std::fs::read_to_string(path)?)
                .map_err(|e| MonoryxError::TomlDe(e.to_string()))?
                .credentials_id;
        } else if let Some(id) = &config.credentials_id {
            secrets::Secrets::read(id)?.apply(&mut config);
        }
        if text.contains("keep_open") || text.contains("keepopen") || text.contains("keep-open") {
            config.save(path)?;
        }
        Ok(config)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(parent)?;
        let lock = crate::utils::fs::path_lock(parent);
        let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        let previous = match std::fs::read_to_string(path) {
            Ok(text) => Some(toml::from_str::<Self>(&text).map_err(|_| MonoryxError::InvalidConfig(format!("Refusing to overwrite damaged settings at {}. Restore the file or its backup first.", path.display())))?),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.into()),
        };
        let old_id = previous
            .as_ref()
            .and_then(|config| config.credentials_id.clone());
        let old_secrets = if let Some(id) = &old_id {
            secrets::Secrets::read(id)?
        } else {
            previous
                .as_ref()
                .map(secrets::Secrets::from_config)
                .unwrap_or_default()
        };
        let new_secrets = secrets::Secrets::from_config(self);
        let mut persisted = self.clone();
        persisted.credentials_id = if new_secrets.is_empty() {
            None
        } else if new_secrets == old_secrets && old_id.is_some() {
            old_id.clone()
        } else {
            Some(uuid::Uuid::new_v4().to_string())
        };
        let text =
            toml::to_string_pretty(&persisted).map_err(|e| MonoryxError::TomlSer(e.to_string()))?;
        let changed = old_id != persisted.credentials_id;
        if changed {
            if let Some(id) = &persisted.credentials_id {
                if let Err(error) = new_secrets.write(id) {
                    secrets::Secrets::delete(id);
                    return Err(error);
                }
            }
        }
        let write_result = (|| {
            if let Some(mut backup) = previous {
                backup.credentials_id = None;
                backup.microsoft_profile = None;
                backup.use_microsoft_auth = false;
                let backup_text = toml::to_string_pretty(&backup)
                    .map_err(|e| MonoryxError::TomlSer(e.to_string()))?;
                crate::utils::fs::atomic_write_str(&path.with_extension("toml.bak"), &backup_text)?;
            }
            crate::storage::atomic::atomic_write_str(path, &text)
        })();
        if let Err(error) = write_result {
            if changed {
                if let Some(id) = &persisted.credentials_id {
                    secrets::Secrets::delete(id);
                }
            }
            return Err(error);
        }
        if let Some(id) = old_id.filter(|id| persisted.credentials_id.as_ref() != Some(id)) {
            secrets::Secrets::delete(&id);
        }
        Ok(())
    }

    #[must_use]
    pub fn is_first_run(&self) -> bool {
        (self.profile.is_none() && self.microsoft_profile.is_none()) || !self.completed_onboarding
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_preferences_enable_compatible_instance_checks_by_default() {
        let config: LauncherConfig = toml::from_str("auto_check_updates = false").unwrap();
        assert!(!config.auto_check_updates);
        assert!(config.auto_check_instance_updates);
        let config: LauncherConfig = toml::from_str("auto_check_instance_updates = false").unwrap();
        assert!(!config.auto_check_instance_updates);
    }

    fn signed_in_config() -> LauncherConfig {
        LauncherConfig {
            microsoft_profile: Some(crate::account::microsoft::MicrosoftProfile {
                username: "Player".into(),
                uuid: uuid::Uuid::new_v4(),
                access_token: "private-access-token".into(),
                refresh_token: "private-refresh-token".into(),
                expires_at: 100,
            }),
            curseforge: CurseForgeSettings {
                api_key: "private-api-key".into(),
                ..Default::default()
            },
            nexeu: NexeuSettings {
                api_key: "private-nexeu-key".into(),
            },
            ..Default::default()
        }
    }

    #[test]
    fn credentials_roundtrip_without_plaintext_in_settings_or_backup() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let config = signed_in_config();
        config.save(&path).unwrap();
        config.save(&path).unwrap();
        for file in [&path, &path.with_extension("toml.bak")] {
            let text = std::fs::read_to_string(file).unwrap();
            assert!(!text.contains("private-"));
            assert!(!text.contains("access_token"));
            assert!(!text.contains("refresh_token"));
            assert!(!text.contains("api_key"));
        }
        let loaded = LauncherConfig::load(&path).unwrap();
        assert_eq!(loaded.microsoft_profile, config.microsoft_profile);
        assert_eq!(loaded.curseforge.api_key, config.curseforge.api_key);
        assert_eq!(loaded.nexeu.api_key, config.nexeu.api_key);
    }

    #[test]
    fn legacy_plaintext_credentials_migrate_only_after_vault_accepts_them() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let text = format!("[microsoft_profile]\nusername = 'Player'\nuuid = '{}'\naccess_token = 'private-access-token'\nrefresh_token = 'private-refresh-token'\nexpires_at = 100\n[curseforge]\napi_key = 'private-api-key'\n", uuid::Uuid::new_v4());
        std::fs::write(&path, &text).unwrap();
        secrets::backend::FAIL.set(true);
        let failed = LauncherConfig::load(&path);
        secrets::backend::FAIL.set(false);
        assert!(failed.is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        let loaded = LauncherConfig::load(&path).unwrap();
        assert_eq!(loaded.curseforge.api_key, "private-api-key");
        assert_eq!(
            loaded.microsoft_profile.unwrap().refresh_token,
            "private-refresh-token"
        );
        assert!(!std::fs::read_to_string(&path).unwrap().contains("private-"));
        assert!(!std::fs::read_to_string(path.with_extension("toml.bak"))
            .unwrap()
            .contains("private-"));
    }

    #[test]
    fn unavailable_vault_preserves_saved_settings() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        signed_in_config().save(&path).unwrap();
        let before = std::fs::read(&path).unwrap();
        secrets::backend::FAIL.set(true);
        let loaded = LauncherConfig::load(&path);
        let saved = LauncherConfig::default().save(&path);
        secrets::backend::FAIL.set(false);
        assert!(loaded.is_err() && saved.is_err());
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }

    #[test]
    fn damaged_config_is_preserved_and_recovers_last_saved_settings() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let mut config = LauncherConfig {
            last_page: "library".into(),
            ..Default::default()
        };
        config.save(&path).unwrap();
        config.last_page = "settings".into();
        config.save(&path).unwrap();
        std::fs::write(&path, b"broken = [").unwrap();
        assert!(LauncherConfig::default().save(&path).is_err());
        let recovered = LauncherConfig::load(&path).unwrap();
        assert_eq!(recovered.last_page, "library");
        assert!(std::fs::read_dir(dir.path())
            .unwrap()
            .flatten()
            .any(
                |file| file.file_name().to_string_lossy().contains("corrupt-")
                    && std::fs::read(file.path()).unwrap() == b"broken = ["
            ));
    }

    #[test]
    fn resume_last_page_defaults_off_and_roundtrips() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        assert!(!LauncherConfig::default().resume_last_page);
        let config = LauncherConfig {
            resume_last_page: true,
            last_page: "instances".into(),
            ..Default::default()
        };
        config.save(&path).unwrap();
        let loaded = LauncherConfig::load(&path).unwrap();
        assert!(loaded.resume_last_page);
        assert_eq!(loaded.last_page, "instances");
    }

    #[test]
    fn sign_out_removes_saved_credentials() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        signed_in_config().save(&path).unwrap();
        let id = LauncherConfig::load(&path).unwrap().credentials_id.unwrap();
        LauncherConfig::default().save(&path).unwrap();
        assert!(secrets::Secrets::read(&id).is_err());
        assert!(LauncherConfig::load(&path)
            .unwrap()
            .credentials_id
            .is_none());
    }

    #[test]
    fn changed_credentials_use_a_new_reference_after_successful_save() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let mut config = signed_in_config();
        config.save(&path).unwrap();
        let original_id = LauncherConfig::load(&path).unwrap().credentials_id.unwrap();
        config.microsoft_profile.as_mut().unwrap().refresh_token =
            "new-private-refresh-token".into();
        config.save(&path).unwrap();
        let loaded = LauncherConfig::load(&path).unwrap();
        assert_ne!(loaded.credentials_id.as_deref(), Some(original_id.as_str()));
        assert_eq!(
            loaded.microsoft_profile.unwrap().refresh_token,
            "new-private-refresh-token"
        );
        assert!(secrets::Secrets::read(&original_id).is_err());
    }

    #[test]
    fn failed_settings_write_keeps_the_previous_credential_reference_valid() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let mut config = signed_in_config();
        config.save(&path).unwrap();
        let before = std::fs::read(&path).unwrap();
        let original_id = LauncherConfig::load(&path).unwrap().credentials_id.unwrap();
        std::fs::create_dir(path.with_extension("toml.bak")).unwrap();
        config.microsoft_profile.as_mut().unwrap().refresh_token =
            "new-private-refresh-token".into();
        assert!(config.save(&path).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), before);
        let loaded = LauncherConfig::load(&path).unwrap();
        assert_eq!(loaded.credentials_id.as_deref(), Some(original_id.as_str()));
        assert_eq!(
            loaded.microsoft_profile.unwrap().refresh_token,
            "private-refresh-token"
        );
    }

    #[test]
    fn roundtrip() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("config.toml");
        let c = LauncherConfig {
            last_page: "library".to_string(),
            ..Default::default()
        };
        c.save(&p).unwrap();
        let back = LauncherConfig::load(&p).unwrap();
        assert_eq!(back.last_page, "library");
    }

    #[test]
    fn missing_file_gives_default() {
        let d = tempfile::tempdir().unwrap();
        let c = LauncherConfig::load(&d.path().join("nope.toml")).unwrap();
        assert!(c.is_first_run());
    }

    #[test]
    fn gpu_preference_defaults_to_system() {
        assert_eq!(GpuPreference::default(), GpuPreference::System);
        assert_eq!(
            toml::from_str::<LauncherConfig>("").unwrap().gpu_preference,
            GpuPreference::System
        );
    }

    #[test]
    fn gpu_preference_serialization_roundtrip() {
        for (text, value) in [
            ("system", GpuPreference::System),
            ("high_performance", GpuPreference::HighPerformance),
            ("power_saving", GpuPreference::PowerSaving),
        ] {
            let json = serde_json::to_string(&value).unwrap();
            assert_eq!(json, format!("\"{text}\""));
            assert_eq!(serde_json::from_str::<GpuPreference>(&json).unwrap(), value);
        }
    }

    #[test]
    fn gpu_preference_persists_in_config() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("config.toml");
        let c = LauncherConfig {
            gpu_preference: GpuPreference::HighPerformance,
            ..Default::default()
        };
        c.save(&p).unwrap();
        let back = LauncherConfig::load(&p).unwrap();
        assert_eq!(back.gpu_preference, GpuPreference::HighPerformance);
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(text.contains("gpu_preference = \"high_performance\""));
    }

    #[test]
    fn theme_roundtrip_and_window_defaults() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("config.toml");
        let config = LauncherConfig {
            theme: ThemeKind::SoftPink,
            ..Default::default()
        };
        config.save(&path).unwrap();
        let loaded = LauncherConfig::load(&path).unwrap();
        assert_eq!(loaded.theme, ThemeKind::SoftPink);
        assert!(LauncherConfig::default().start_maximized);
        assert!(
            toml::from_str::<LauncherConfig>("")
                .unwrap()
                .start_maximized
        );
        assert_eq!(LauncherConfig::default().window_width, 1280.0);
    }

    #[test]
    fn theme_options_default_to_aether_and_include_dark_and_light() {
        assert_eq!(ThemeKind::default(), ThemeKind::Aether);
        assert_eq!(ThemeKind::seasonal_default(12, 20), ThemeKind::Christmas);
        assert_eq!(ThemeKind::seasonal_default(12, 27), ThemeKind::Aether);
        assert_eq!(ThemeKind::seasonal_default(1, 10), ThemeKind::Aether);
        assert!(ThemeKind::all().contains(&ThemeKind::Christmas));
        assert!(!ThemeKind::Christmas.is_light());
        assert!(ThemeKind::all().contains(&ThemeKind::Aurora));
        assert!(ThemeKind::all().contains(&ThemeKind::Halloween));
        assert!(ThemeKind::all().contains(&ThemeKind::PaperLight));
        assert!(ThemeKind::all().contains(&ThemeKind::FrostLight));
        assert_eq!(ThemeKind::Aether.label(), "Aether");
        assert!(ThemeKind::PaperLight.is_light());
        assert!(ThemeKind::FrostLight.is_light());
        assert!(!ThemeKind::Aether.is_light());
        assert_eq!(
            ThemeKind::dark_themes().len() + ThemeKind::light_themes().len(),
            ThemeKind::all().len()
        );
    }

    #[test]
    fn ui_layout_roundtrip_and_default() {
        assert_eq!(UiLayout::default(), UiLayout::Topbar);
        assert_eq!(LauncherConfig::default().ui_layout, UiLayout::Topbar);

        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("config.toml");
        let config = LauncherConfig {
            ui_layout: UiLayout::Rail,
            ui_style: UiStyle::Studio,
            ui_density: UiDensity::Compact,
            custom_accent: Some([100, 210, 180]),
            font: FontChoice::SystemSans,
            font_scale: 1.15,
            last_seen_changelog_version: Some("1.7.0".to_string()),
            show_changelog_on_update: false,
            ..Default::default()
        };
        config.save(&path).unwrap();
        let loaded = LauncherConfig::load(&path).unwrap();
        assert_eq!(loaded.ui_layout, UiLayout::Rail);
        assert_eq!(loaded.ui_style, UiStyle::Studio);
        assert_eq!(loaded.ui_density, UiDensity::Compact);
        assert_eq!(loaded.custom_accent, Some([100, 210, 180]));
        assert_eq!(loaded.font, FontChoice::SystemSans);
        assert!((loaded.font_scale - 1.15).abs() < 0.001);
        assert_eq!(loaded.last_seen_changelog_version.as_deref(), Some("1.7.0"));
        assert!(!loaded.show_changelog_on_update);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("ui_layout = \"rail\""));

        let legacy: LauncherConfig = toml::from_str("theme = \"halloween\"\n").unwrap();
        assert_eq!(legacy.theme, ThemeKind::Halloween);
        assert_eq!(legacy.ui_layout, UiLayout::Topbar);
        assert_eq!(legacy.ui_style, UiStyle::Classic);
        assert_eq!(legacy.ui_density, UiDensity::Comfortable);
        assert_eq!(legacy.font, FontChoice::Default);
        assert!((legacy.font_scale - 1.0).abs() < 0.001);
        assert!(legacy.show_changelog_on_update);
        assert_eq!(UiLayout::all().len(), 3);
    }

    #[test]
    fn boost_and_update_defaults() {
        let def = LauncherConfig::default();
        assert!(!def.boost_mode);
        assert!(def.auto_check_updates);
        assert!(def.skins_restorer_compat);
        assert!(def.offline_skin_mod_compat);
        assert_eq!(def.skin_server_url, "");
        assert_eq!(def.last_uploaded_skin_url, None);
        assert_eq!(
            def.effective_skin_server_url(),
            crate::utils::links::DEFAULT_SKIN_SERVER_URL
        );

        let parsed: LauncherConfig = toml::from_str("").unwrap();
        assert!(!parsed.boost_mode);
        assert!(parsed.auto_check_updates);
        assert!(parsed.skins_restorer_compat);
        assert!(parsed.offline_skin_mod_compat);
        assert_eq!(parsed.skin_server_url, "");
        assert_eq!(parsed.last_uploaded_skin_url, None);
        assert_eq!(
            parsed.effective_skin_server_url(),
            crate::utils::links::DEFAULT_SKIN_SERVER_URL
        );
    }

    #[test]
    fn close_action_defaults_to_hide() {
        assert_eq!(CloseAction::default(), CloseAction::Hide);
        assert_eq!(LauncherConfig::default().close_action, CloseAction::Hide);

        let parsed: LauncherConfig = toml::from_str("").unwrap();
        assert_eq!(parsed.close_action, CloseAction::Hide);

        let parsed_empty_table: LauncherConfig = toml::from_str("[memory]\n").unwrap();
        assert_eq!(parsed_empty_table.close_action, CloseAction::Hide);

        let parsed_legacy_close: LauncherConfig =
            toml::from_str("close_action = \"close\"\n").unwrap();
        assert_eq!(parsed_legacy_close.close_action, CloseAction::Hide);

        let parsed_legacy_close_cap: LauncherConfig =
            toml::from_str("close_action = \"Close\"\n").unwrap();
        assert_eq!(parsed_legacy_close_cap.close_action, CloseAction::Hide);

        let parsed_hide: LauncherConfig = toml::from_str("close_action = \"hide\"\n").unwrap();
        assert_eq!(parsed_hide.close_action, CloseAction::Hide);

        let parsed_hide_cap: LauncherConfig = toml::from_str("close_action = \"Hide\"\n").unwrap();
        assert_eq!(parsed_hide_cap.close_action, CloseAction::Hide);

        let parsed_never: LauncherConfig = toml::from_str("close_action = \"never\"\n").unwrap();
        assert_eq!(parsed_never.close_action, CloseAction::Never);

        let parsed_minimize: LauncherConfig =
            toml::from_str("close_action = \"minimize\"\n").unwrap();
        assert_eq!(parsed_minimize.close_action, CloseAction::Minimize);

        let parsed_keep_open: LauncherConfig =
            toml::from_str("close_action = \"keep_open\"\n").unwrap();
        assert_eq!(parsed_keep_open.close_action, CloseAction::Hide);

        let parsed_keepopen: LauncherConfig =
            toml::from_str("close_action = \"keepopen\"\n").unwrap();
        assert_eq!(parsed_keepopen.close_action, CloseAction::Hide);

        let parsed_keep_dash_open: LauncherConfig =
            toml::from_str("close_action = \"keep-open\"\n").unwrap();
        assert_eq!(parsed_keep_dash_open.close_action, CloseAction::Hide);
    }

    #[test]
    fn keep_open_migrates_on_load() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("config.toml");
        std::fs::write(&p, "close_action = \"keep_open\"\n").unwrap();
        let loaded = LauncherConfig::load(&p).unwrap();
        assert_eq!(loaded.close_action, CloseAction::Hide);
        let migrated_text = std::fs::read_to_string(&p).unwrap();
        assert!(migrated_text.contains("close_action = \"hide\""));
    }

    #[test]
    fn jvm_presets_flags() {
        assert_eq!(JvmPreset::None.flags(), "");
        assert!(JvmPreset::Aikar.flags().contains("UseG1GC"));
        assert!(JvmPreset::Shenandoah.flags().contains("UseShenandoahGC"));
        assert!(JvmPreset::GenerationalZgc.flags().contains("UseZGC"));
        assert!(JvmPreset::HighThroughput.flags().contains("UseG1GC"));
        assert!(JvmPreset::HighThroughput
            .flags()
            .contains("G1HeapRegionSize=16M"));
        assert!(JvmPreset::LowMemory.flags().contains("UseSerialGC"));

        assert_eq!(JvmPreset::all().len(), 6);
        for preset in JvmPreset::all() {
            assert!(!preset.label().is_empty());
            assert!(!preset.hint().is_empty());
        }
    }

    #[test]
    fn zgc_flags_adapt_to_java_version() {
        assert!(JvmPreset::GenerationalZgc
            .flags_for_java(21)
            .contains("-XX:+ZGenerational"));
        assert!(JvmPreset::GenerationalZgc
            .flags_for_java(23)
            .contains("-XX:+ZGenerational"));
        let java24 = JvmPreset::GenerationalZgc.flags_for_java(24);
        assert!(java24.contains("-XX:+UseZGC"));
        assert!(!java24.contains("-XX:+ZGenerational"));
        let java25 = JvmPreset::GenerationalZgc.flags_for_java(25);
        assert!(java25.contains("-XX:+UseZGC"));
        assert!(!java25.contains("-XX:+ZGenerational"));
        assert_eq!(
            JvmPreset::Aikar.flags_for_java(25),
            JvmPreset::Aikar.flags()
        );
        let raw = "-XX:+UseZGC -XX:+ZGenerational -Dlabel=\"hello world\"";
        assert_eq!(normalize_jvm_args_for_java(raw, 21), raw);
        assert_eq!(
            normalize_jvm_args_for_java(raw, 25),
            "-XX:+UseZGC -Dlabel=\"hello world\""
        );
        let raw_disabled = "-XX:+UseZGC -XX:-ZGenerational -XX:+ZGenerational -XX:+AlwaysPreTouch";
        assert_eq!(normalize_jvm_args_for_java(raw_disabled, 23), raw_disabled);
        assert_eq!(
            normalize_jvm_args_for_java(raw_disabled, 24),
            "-XX:+UseZGC -XX:+AlwaysPreTouch"
        );
    }

    #[test]
    fn is_offline_active_checks() {
        let mut cfg = LauncherConfig::default();
        assert!(!cfg.is_offline_active());
        cfg.profile = Some(crate::account::offline::OfflineProfile::new("Player").unwrap());
        assert!(cfg.is_offline_active());
        cfg.use_microsoft_auth = true;
        cfg.microsoft_profile = Some(crate::account::microsoft::MicrosoftProfile {
            username: "PlayerMS".into(),
            uuid: uuid::Uuid::nil(),
            access_token: "token".into(),
            refresh_token: "refresh".into(),
            expires_at: 0,
        });
        assert!(!cfg.is_offline_active());
    }
}
