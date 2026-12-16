use crate::config::{FontChoice, ThemeKind, UiDensity, UiStyle};
use egui::{Color32, CornerRadius, RichText, Stroke, Visuals};
use std::path::Path;

pub mod metrics {
    pub const BUTTON_H: f32 = 36.0;
    pub const BUTTON_W: f32 = 100.0;
    pub const WIZARD_CARD_W: f32 = 460.0;
    pub const SIDEBAR_MIN: f32 = 200.0;
    pub const SIDEBAR_MAX: f32 = 236.0;
    pub const RAIL_COLLAPSED: f32 = 64.0;
    pub const RAIL_EXPANDED: f32 = 212.0;

    pub const CARD_RADIUS: u8 = 10;
    pub const STUDIO_CARD_RADIUS: u8 = 14;
    pub const FROSTED_CARD_RADIUS: u8 = 18;
    pub const CONTROL_RADIUS: u8 = 8;
    pub const STUDIO_CONTROL_RADIUS: u8 = 10;
    pub const FROSTED_CONTROL_RADIUS: u8 = 14;
    pub const PILL_RADIUS: u8 = 6;
    pub const CARD_MARGIN: i8 = 16;
    pub const COMPACT_CARD_MARGIN: i8 = 12;
    pub const PAGE_MARGIN: i8 = 26;
    pub const COMPACT_PAGE_MARGIN: i8 = 16;
}

pub mod type_scale {
    pub const DISPLAY: f32 = 26.0;
    pub const TITLE: f32 = 20.0;
    pub const HEADING: f32 = 19.0;
    pub const BODY: f32 = 13.5;
    pub const LABEL: f32 = 12.0;
    pub const CAPTION: f32 = 11.5;
    pub const MICRO: f32 = 10.5;
}

#[must_use]
pub fn display(text: impl Into<String>) -> RichText {
    RichText::new(text)
        .size(type_scale::DISPLAY)
        .strong()
        .color(TEXT)
}

#[must_use]
pub fn title(text: impl Into<String>) -> RichText {
    RichText::new(text)
        .size(type_scale::TITLE)
        .strong()
        .color(TEXT)
}

#[must_use]
pub fn heading(text: impl Into<String>) -> RichText {
    RichText::new(text)
        .size(type_scale::HEADING)
        .strong()
        .color(TEXT)
}

#[must_use]
pub fn body(text: impl Into<String>) -> RichText {
    RichText::new(text).size(type_scale::BODY).color(TEXT)
}

#[must_use]
pub fn label(text: impl Into<String>) -> RichText {
    RichText::new(text).size(type_scale::LABEL).color(TEXT2)
}

#[must_use]
pub fn caption(text: impl Into<String>) -> RichText {
    RichText::new(text).size(type_scale::CAPTION).color(MUTED)
}

#[must_use]
pub fn section_label(text: impl Into<String>) -> RichText {
    RichText::new(text)
        .size(type_scale::MICRO)
        .strong()
        .color(MUTED)
}

#[must_use]
pub fn caption_for(ctx: &egui::Context, text: impl Into<String>) -> RichText {
    let p = palette(ctx);
    RichText::new(text).size(type_scale::CAPTION).color(p.muted)
}

#[must_use]
pub fn section_label_for(ctx: &egui::Context, text: impl Into<String>) -> RichText {
    let p = palette(ctx);
    RichText::new(text)
        .size(type_scale::MICRO)
        .strong()
        .color(p.muted)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub is_light: bool,
    pub bg: Color32,
    pub elevated: Color32,
    pub elevated2: Color32,
    pub border: Color32,
    pub hover: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_text: Color32,
    pub text: Color32,
    pub text2: Color32,
    pub muted: Color32,
    pub text_disabled: Color32,
    pub ok: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub info: Color32,
}

impl Palette {
    #[allow(clippy::too_many_arguments)]
    const fn dark(
        bg: Color32,
        elevated: Color32,
        elevated2: Color32,
        border: Color32,
        hover: Color32,
        accent: Color32,
        accent_hover: Color32,
        accent_text: Color32,
    ) -> Self {
        Self {
            is_light: false,
            bg,
            elevated,
            elevated2,
            border,
            hover,
            accent,
            accent_hover,
            accent_text,
            text: TEXT,
            text2: TEXT2,
            muted: MUTED,
            text_disabled: TEXT_DISABLED,
            ok: OK,
            warning: WARNING,
            danger: DANGER,
            info: INFO,
        }
    }
}

#[must_use]
pub fn relative_luminance(color: Color32) -> f32 {
    fn channel(v: u8) -> f32 {
        let s = f32::from(v) / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

#[must_use]
pub fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    let l1 = relative_luminance(a);
    let l2 = relative_luminance(b);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

#[must_use]
pub fn palette_for(theme: ThemeKind) -> Palette {
    match theme {
        ThemeKind::Aether => Palette::dark(
            Color32::from_rgb(12, 14, 20),
            Color32::from_rgb(20, 24, 34),
            Color32::from_rgb(29, 35, 50),
            Color32::from_rgb(43, 51, 71),
            Color32::from_rgb(37, 45, 64),
            Color32::from_rgb(124, 156, 255),
            Color32::from_rgb(160, 184, 255),
            Color32::from_rgb(11, 16, 32),
        ),
        ThemeKind::Monochrome => Palette::dark(
            BG,
            ELEVATED,
            ELEVATED2,
            BORDER,
            HOVER,
            ACCENT,
            ACCENT_HOVER,
            SELECTED_FG,
        ),
        ThemeKind::Obsidian => Palette::dark(
            Color32::from_rgb(5, 6, 8),
            Color32::from_rgb(12, 14, 18),
            Color32::from_rgb(20, 23, 30),
            Color32::from_rgb(36, 42, 54),
            Color32::from_rgb(30, 35, 46),
            Color32::from_rgb(103, 232, 249),
            Color32::from_rgb(165, 243, 252),
            Color32::from_rgb(6, 22, 28),
        ),
        ThemeKind::Gloss => Palette::dark(
            Color32::from_rgb(10, 15, 24),
            Color32::from_rgb(22, 30, 44),
            Color32::from_rgb(31, 42, 59),
            Color32::from_rgb(71, 95, 125),
            Color32::from_rgb(42, 58, 79),
            Color32::from_rgb(179, 223, 255),
            Color32::from_rgb(215, 240, 255),
            Color32::from_rgb(10, 23, 40),
        ),
        ThemeKind::Aurora => Palette::dark(
            Color32::from_rgb(9, 17, 19),
            Color32::from_rgb(17, 28, 31),
            Color32::from_rgb(25, 39, 43),
            Color32::from_rgb(56, 82, 85),
            Color32::from_rgb(35, 53, 57),
            Color32::from_rgb(110, 231, 205),
            Color32::from_rgb(167, 243, 227),
            Color32::from_rgb(5, 32, 28),
        ),
        ThemeKind::Emerald => Palette::dark(
            Color32::from_rgb(10, 16, 14),
            Color32::from_rgb(17, 26, 22),
            Color32::from_rgb(24, 37, 31),
            Color32::from_rgb(42, 66, 55),
            Color32::from_rgb(32, 50, 42),
            Color32::from_rgb(52, 211, 153),
            Color32::from_rgb(110, 231, 183),
            Color32::from_rgb(6, 28, 20),
        ),
        ThemeKind::Nord => Palette::dark(
            Color32::from_rgb(26, 31, 41),
            Color32::from_rgb(35, 41, 54),
            Color32::from_rgb(46, 52, 64),
            Color32::from_rgb(67, 76, 94),
            Color32::from_rgb(59, 66, 82),
            Color32::from_rgb(136, 192, 208),
            Color32::from_rgb(163, 210, 224),
            Color32::from_rgb(22, 27, 36),
        ),
        ThemeKind::Crimson => Palette::dark(
            Color32::from_rgb(17, 11, 13),
            Color32::from_rgb(26, 17, 20),
            Color32::from_rgb(38, 24, 29),
            Color32::from_rgb(72, 43, 52),
            Color32::from_rgb(52, 32, 39),
            Color32::from_rgb(248, 113, 113),
            Color32::from_rgb(252, 165, 165),
            Color32::from_rgb(28, 10, 12),
        ),
        ThemeKind::Halloween => Palette::dark(
            Color32::from_rgb(12, 13, 17),
            Color32::from_rgb(19, 21, 28),
            Color32::from_rgb(27, 29, 39),
            Color32::from_rgb(42, 38, 48),
            Color32::from_rgb(38, 36, 52),
            Color32::from_rgb(255, 120, 20),
            Color32::from_rgb(255, 148, 48),
            Color32::from_rgb(18, 12, 10),
        ),
        ThemeKind::Christmas => Palette::dark(
            Color32::from_rgb(8, 18, 34),
            Color32::from_rgb(13, 30, 52),
            Color32::from_rgb(19, 43, 68),
            Color32::from_rgb(33, 64, 92),
            Color32::from_rgb(26, 58, 88),
            Color32::from_rgb(56, 189, 248),
            Color32::from_rgb(125, 211, 252),
            Color32::from_rgb(6, 24, 40),
        ),
        ThemeKind::SoftPink => Palette::dark(
            Color32::from_rgb(30, 20, 30),
            Color32::from_rgb(44, 30, 44),
            Color32::from_rgb(57, 38, 57),
            Color32::from_rgb(94, 63, 88),
            Color32::from_rgb(70, 45, 68),
            Color32::from_rgb(246, 177, 210),
            Color32::from_rgb(255, 210, 231),
            Color32::from_rgb(47, 22, 39),
        ),
        ThemeKind::SoftBrown => Palette::dark(
            Color32::from_rgb(29, 23, 19),
            Color32::from_rgb(43, 33, 27),
            Color32::from_rgb(57, 43, 34),
            Color32::from_rgb(95, 73, 56),
            Color32::from_rgb(70, 52, 40),
            Color32::from_rgb(221, 183, 143),
            Color32::from_rgb(242, 208, 169),
            Color32::from_rgb(45, 29, 20),
        ),
        ThemeKind::PaperLight => Palette {
            is_light: true,
            bg: Color32::from_rgb(244, 241, 234),
            elevated: Color32::from_rgb(253, 252, 248),
            elevated2: Color32::from_rgb(235, 231, 223),
            border: Color32::from_rgb(203, 197, 186),
            hover: Color32::from_rgb(224, 219, 209),
            accent: Color32::from_rgb(59, 91, 219),
            accent_hover: Color32::from_rgb(43, 72, 196),
            accent_text: Color32::from_rgb(252, 253, 255),
            text: Color32::from_rgb(24, 27, 34),
            text2: Color32::from_rgb(74, 81, 95),
            muted: Color32::from_rgb(98, 105, 118),
            text_disabled: Color32::from_rgb(154, 159, 168),
            ok: Color32::from_rgb(21, 128, 61),
            warning: Color32::from_rgb(168, 98, 0),
            danger: Color32::from_rgb(194, 38, 38),
            info: Color32::from_rgb(37, 99, 235),
        },
        ThemeKind::FrostLight => Palette {
            is_light: true,
            bg: Color32::from_rgb(238, 243, 250),
            elevated: Color32::from_rgb(251, 253, 255),
            elevated2: Color32::from_rgb(225, 234, 244),
            border: Color32::from_rgb(189, 204, 222),
            hover: Color32::from_rgb(211, 224, 239),
            accent: Color32::from_rgb(3, 105, 161),
            accent_hover: Color32::from_rgb(7, 89, 133),
            accent_text: Color32::from_rgb(252, 254, 255),
            text: Color32::from_rgb(15, 23, 42),
            text2: Color32::from_rgb(60, 74, 98),
            muted: Color32::from_rgb(88, 103, 126),
            text_disabled: Color32::from_rgb(148, 163, 184),
            ok: Color32::from_rgb(15, 134, 82),
            warning: Color32::from_rgb(174, 96, 0),
            danger: Color32::from_rgb(198, 36, 52),
            info: Color32::from_rgb(2, 112, 184),
        },
    }
}

#[must_use]
pub fn apply_custom_accent(mut base: Palette, custom_accent: Option<[u8; 3]>) -> Palette {
    let Some([r, g, b]) = custom_accent else {
        return base;
    };
    let accent = Color32::from_rgb(r, g, b);
    let accent_hover = if base.is_light {
        accent.lerp_to_gamma(Color32::from_rgb(15, 18, 28), 0.18)
    } else {
        accent.lerp_to_gamma(Color32::WHITE, 0.22)
    };
    let accent_text = if relative_luminance(accent) > 0.188 {
        Color32::from_rgb(12, 14, 20)
    } else {
        Color32::from_rgb(250, 252, 255)
    };
    base.accent = accent;
    base.accent_hover = accent_hover;
    base.accent_text = accent_text;
    base
}

#[must_use]
pub fn accent_presets() -> &'static [(&'static str, [u8; 3])] {
    &[
        ("Aether Indigo", [124, 156, 255]),
        ("Electric Cyan", [56, 189, 248]),
        ("Emerald", [52, 211, 153]),
        ("Mint Aurora", [110, 231, 205]),
        ("Amber Gold", [245, 158, 11]),
        ("Spooky Orange", [255, 120, 20]),
        ("Crimson Rose", [244, 63, 94]),
        ("Sakura Pink", [244, 143, 197]),
        ("Violet Pulse", [167, 139, 250]),
        ("Pure White", [238, 240, 244]),
    ]
}

#[derive(Clone, PartialEq)]
struct AppliedAppearance {
    theme: ThemeKind,
    custom_accent: Option<[u8; 3]>,
    ui_style: UiStyle,
    ui_density: UiDensity,
    font_scale_bits: u32,
    palette: Palette,
}

pub fn format_playtime(secs: u64) -> String {
    if secs == 0 {
        return "0m".to_string();
    }
    let mins = (secs / 60) % 60;
    let hours = secs / 3600;
    if hours == 0 {
        format!("{mins}m")
    } else if mins == 0 {
        format!("{hours}h")
    } else {
        format!("{hours}h {mins}m")
    }
}

#[must_use]
pub fn palette(ctx: &egui::Context) -> Palette {
    ctx.data(|data| {
        data.get_temp::<AppliedAppearance>(egui::Id::new("active-appearance"))
            .map(|state| state.palette)
    })
    .unwrap_or_else(|| palette_for(current_theme(ctx)))
}

#[must_use]
pub fn current_theme(ctx: &egui::Context) -> ThemeKind {
    ctx.data(|data| data.get_temp::<ThemeKind>(egui::Id::new("active-theme")))
        .unwrap_or_default()
}

#[must_use]
pub fn current_ui_style(ctx: &egui::Context) -> UiStyle {
    ctx.data(|data| {
        data.get_temp::<AppliedAppearance>(egui::Id::new("active-appearance"))
            .map(|state| state.ui_style)
    })
    .unwrap_or_default()
}

#[must_use]
pub fn is_studio(ctx: &egui::Context) -> bool {
    current_ui_style(ctx) == UiStyle::Studio
}

#[must_use]
pub fn current_density(ctx: &egui::Context) -> UiDensity {
    ctx.data(|data| {
        data.get_temp::<AppliedAppearance>(egui::Id::new("active-appearance"))
            .map(|state| state.ui_density)
    })
    .unwrap_or_default()
}

#[must_use]
pub fn card_radius(ctx: &egui::Context) -> u8 {
    if current_theme(ctx) == ThemeKind::Christmas {
        metrics::FROSTED_CARD_RADIUS
    } else if is_studio(ctx) {
        metrics::STUDIO_CARD_RADIUS
    } else {
        metrics::CARD_RADIUS
    }
}

#[must_use]
pub fn control_radius(ctx: &egui::Context) -> u8 {
    if current_theme(ctx) == ThemeKind::Christmas {
        metrics::FROSTED_CONTROL_RADIUS
    } else if is_studio(ctx) {
        metrics::STUDIO_CONTROL_RADIUS
    } else {
        metrics::CONTROL_RADIUS
    }
}

#[must_use]
pub fn control_corner(ctx: &egui::Context) -> CornerRadius {
    if is_studio(ctx) || current_theme(ctx) == ThemeKind::Christmas {
        CornerRadius::same(control_radius(ctx))
    } else {
        CornerRadius::ZERO
    }
}

#[must_use]
pub fn card_margin(ctx: &egui::Context) -> i8 {
    if current_density(ctx) == UiDensity::Compact {
        metrics::COMPACT_CARD_MARGIN
    } else {
        metrics::CARD_MARGIN
    }
}

#[must_use]
pub fn page_margin(ctx: &egui::Context) -> i8 {
    if current_density(ctx) == UiDensity::Compact {
        metrics::COMPACT_PAGE_MARGIN
    } else {
        metrics::PAGE_MARGIN
    }
}

pub const BG: Color32 = Color32::from_rgb(13, 14, 16);
pub const ELEVATED: Color32 = Color32::from_rgb(20, 22, 26);
pub const ELEVATED2: Color32 = Color32::from_rgb(28, 31, 38);
pub const BORDER: Color32 = Color32::from_rgb(38, 41, 50);
pub const HOVER: Color32 = Color32::from_rgb(36, 40, 49);

pub const ACCENT: Color32 = Color32::from_rgb(238, 240, 244);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(252, 253, 255);

pub const TEXT: Color32 = Color32::from_rgb(243, 244, 247);

pub const TEXT2: Color32 = Color32::from_rgb(156, 163, 175);

pub const MUTED: Color32 = Color32::from_rgb(156, 163, 175);

pub const TEXT_DISABLED: Color32 = Color32::from_rgb(75, 80, 92);

pub const SELECTED_FG: Color32 = Color32::from_rgb(15, 16, 20);

pub const DANGER: Color32 = Color32::from_rgb(235, 87, 87);
pub const OK: Color32 = Color32::from_rgb(160, 168, 180);
pub const WARNING: Color32 = Color32::from_rgb(234, 179, 8);
pub const INFO: Color32 = Color32::from_rgb(195, 202, 214);

pub fn apply_theme(ctx: &egui::Context) {
    apply_selected_theme(ctx, ThemeKind::default());
}

pub fn apply_selected_theme(ctx: &egui::Context, theme: ThemeKind) {
    apply_appearance(
        ctx,
        theme,
        None,
        UiStyle::default(),
        UiDensity::default(),
        &FontChoice::Default,
        1.0,
        Path::new(""),
    );
}

#[allow(clippy::too_many_arguments)]
pub fn apply_appearance(
    ctx: &egui::Context,
    theme: ThemeKind,
    custom_accent: Option<[u8; 3]>,
    ui_style: UiStyle,
    ui_density: UiDensity,
    font: &FontChoice,
    font_scale: f32,
    fonts_dir: &Path,
) {
    let clamped_scale = crate::ui::fonts::clamp_font_scale(font_scale);
    crate::ui::fonts::apply_fonts(ctx, font, fonts_dir);

    let p = apply_custom_accent(palette_for(theme), custom_accent);
    let desired = AppliedAppearance {
        theme,
        custom_accent,
        ui_style,
        ui_density,
        font_scale_bits: clamped_scale.to_bits(),
        palette: p,
    };
    let same = ctx.data(|data| {
        data.get_temp::<AppliedAppearance>(egui::Id::new("active-appearance"))
            .is_some_and(|existing| existing == desired)
    });
    if same {
        return;
    }

    ctx.data_mut(|data| {
        data.insert_temp(egui::Id::new("active-theme"), theme);
        data.insert_temp(egui::Id::new("active-appearance"), desired);
    });

    let mut visuals = if p.is_light {
        Visuals::light()
    } else {
        Visuals::dark()
    };
    let active_fg = if p.is_light { p.text } else { Color32::WHITE };

    visuals.dark_mode = !p.is_light;
    visuals.override_text_color = Some(p.text);
    visuals.panel_fill = p.bg;
    visuals.window_fill = p.elevated;
    visuals.extreme_bg_color = p.bg;
    visuals.code_bg_color = p.elevated2;
    visuals.faint_bg_color = p.elevated;

    visuals.widgets.noninteractive.bg_fill = p.elevated;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text2);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);

    visuals.widgets.inactive.bg_fill = p.elevated2;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);

    visuals.widgets.hovered.bg_fill = p.hover;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, active_fg);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border);

    visuals.widgets.active.bg_fill = p.hover.lerp_to_gamma(p.accent, 0.12);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, active_fg);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.border);

    visuals.selection.bg_fill = p
        .elevated2
        .lerp_to_gamma(p.accent, if p.is_light { 0.24 } else { 0.22 });
    visuals.selection.stroke = Stroke::new(1.0_f32, active_fg);

    visuals.widgets.inactive.weak_bg_fill = p.elevated2;
    visuals.widgets.hovered.weak_bg_fill = p.hover;
    visuals.widgets.active.weak_bg_fill = visuals.widgets.active.bg_fill;
    visuals.widgets.hovered.expansion = 0.0;
    visuals.widgets.active.expansion = 0.0;

    visuals.widgets.open.bg_fill = p.elevated2;
    visuals.widgets.open.weak_bg_fill = p.elevated2;
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, active_fg);
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.border);

    let radius = if theme == ThemeKind::Christmas {
        metrics::FROSTED_CONTROL_RADIUS
    } else if ui_style == UiStyle::Studio {
        metrics::STUDIO_CONTROL_RADIUS
    } else {
        metrics::CONTROL_RADIUS
    };
    let control_radius = CornerRadius::same(radius);
    visuals.window_stroke = Stroke::new(1.0_f32, p.border);
    visuals.window_corner_radius = CornerRadius::same(if theme == ThemeKind::Christmas {
        20
    } else if ui_style == UiStyle::Studio {
        16
    } else {
        12
    });
    visuals.menu_corner_radius = CornerRadius::same(if theme == ThemeKind::Christmas {
        14
    } else if ui_style == UiStyle::Studio {
        10
    } else {
        8
    });
    visuals.widgets.noninteractive.corner_radius = control_radius;
    visuals.widgets.inactive.corner_radius = control_radius;
    visuals.widgets.hovered.corner_radius = control_radius;
    visuals.widgets.active.corner_radius = control_radius;
    visuals.widgets.open.corner_radius = control_radius;

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.animation_time = 0.12;
    style.spacing.item_spacing = if ui_density == UiDensity::Compact {
        egui::vec2(6.0, 6.0)
    } else {
        egui::vec2(8.0, 8.0)
    };
    style.spacing.button_padding = if ui_density == UiDensity::Compact {
        egui::vec2(12.0, 6.0)
    } else {
        egui::vec2(14.0, 8.0)
    };
    style.spacing.interact_size = egui::vec2(
        38.0,
        if ui_density == UiDensity::Compact {
            32.0
        } else {
            metrics::BUTTON_H
        },
    );
    style.spacing.text_edit_width = 260.0;
    style.spacing.combo_height = 260.0;

    for (kind, size) in [
        (egui::TextStyle::Body, type_scale::BODY),
        (egui::TextStyle::Button, type_scale::BODY),
        (egui::TextStyle::Small, type_scale::CAPTION),
    ] {
        style
            .text_styles
            .insert(kind, egui::FontId::proportional(size));
    }
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::new(type_scale::TITLE, egui::FontFamily::Proportional),
    );
    ctx.set_style(style);
    ctx.set_zoom_factor(clamped_scale);
}

pub fn wordmark(ui: &mut egui::Ui) {
    let p = palette(ui.ctx());
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("MONORYX")
                .size(20.0)
                .strong()
                .color(p.text),
        );
    });
    ui.label(
        egui::RichText::new("Play. Modify. Nothing else.")
            .size(11.0)
            .color(p.muted),
    );
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThemeShareBundle {
    pub theme: ThemeKind,
    pub ui_style: UiStyle,
    pub ui_layout: crate::config::UiLayout,
    pub ui_density: UiDensity,
    pub custom_accent: Option<[u8; 3]>,
    pub font: FontChoice,
    pub font_scale: f32,
}

#[must_use]
pub fn encode_share_code(bundle: &ThemeShareBundle) -> String {
    let theme_key = match bundle.theme {
        ThemeKind::Aether => "aether",
        ThemeKind::Monochrome => "monochrome",
        ThemeKind::Gloss => "gloss",
        ThemeKind::Aurora => "aurora",
        ThemeKind::Halloween => "halloween",
        ThemeKind::SoftPink => "soft_pink",
        ThemeKind::SoftBrown => "soft_brown",
        ThemeKind::Obsidian => "obsidian",
        ThemeKind::Emerald => "emerald",
        ThemeKind::Crimson => "crimson",
        ThemeKind::Nord => "nord",
        ThemeKind::PaperLight => "paper_light",
        ThemeKind::FrostLight => "frost_light",
        ThemeKind::Christmas => "christmas",
    };
    let style_key = match bundle.ui_style {
        UiStyle::Classic => "classic",
        UiStyle::Studio => "studio",
    };
    let layout_key = match bundle.ui_layout {
        crate::config::UiLayout::Sidebar => "sidebar",
        crate::config::UiLayout::Topbar => "topbar",
        crate::config::UiLayout::Rail => "rail",
    };
    let density_key = match bundle.ui_density {
        UiDensity::Comfortable => "comfortable",
        UiDensity::Compact => "compact",
    };
    let accent_key = match bundle.custom_accent {
        Some([r, g, b]) => format!("{r:02X}{g:02X}{b:02X}"),
        None => "none".to_string(),
    };
    let font_key = match &bundle.font {
        FontChoice::Default => "default",
        FontChoice::SystemSans => "system_sans",
        FontChoice::Geometric => "geometric",
        FontChoice::ClassicSerif => "classic_serif",
        FontChoice::Monospace => "monospace",
        FontChoice::SystemFamily(_) | FontChoice::CustomFile(_) => "default",
    };
    let scale_pct = (crate::ui::fonts::clamp_font_scale(bundle.font_scale) * 100.0).round() as u32;
    format!(
        "MXY1:{theme_key}:{style_key}:{layout_key}:{density_key}:{accent_key}:{font_key}:{scale_pct}"
    )
}

pub fn decode_share_code(raw: &str) -> Result<ThemeShareBundle, String> {
    let parts: Vec<&str> = raw.trim().split(':').collect();
    if parts.len() != 8 || parts[0] != "MXY1" {
        return Err("Invalid share code. Expected format starting with MXY1:...".to_string());
    }
    let theme = match parts[1].to_ascii_lowercase().as_str() {
        "aether" => ThemeKind::Aether,
        "monochrome" => ThemeKind::Monochrome,
        "gloss" => ThemeKind::Gloss,
        "aurora" => ThemeKind::Aurora,
        "halloween" => ThemeKind::Halloween,
        "soft_pink" => ThemeKind::SoftPink,
        "soft_brown" => ThemeKind::SoftBrown,
        "obsidian" => ThemeKind::Obsidian,
        "emerald" => ThemeKind::Emerald,
        "crimson" => ThemeKind::Crimson,
        "nord" => ThemeKind::Nord,
        "paper_light" => ThemeKind::PaperLight,
        "frost_light" => ThemeKind::FrostLight,
        "christmas" => ThemeKind::Christmas,
        other => return Err(format!("Unknown theme '{other}' in share code.")),
    };
    let ui_style = match parts[2].to_ascii_lowercase().as_str() {
        "classic" => UiStyle::Classic,
        "studio" => UiStyle::Studio,
        other => return Err(format!("Unknown UI style '{other}' in share code.")),
    };
    let ui_layout = match parts[3].to_ascii_lowercase().as_str() {
        "sidebar" => crate::config::UiLayout::Sidebar,
        "topbar" => crate::config::UiLayout::Topbar,
        "rail" => crate::config::UiLayout::Rail,
        other => return Err(format!("Unknown layout '{other}' in share code.")),
    };
    let ui_density = match parts[4].to_ascii_lowercase().as_str() {
        "comfortable" => UiDensity::Comfortable,
        "compact" => UiDensity::Compact,
        other => return Err(format!("Unknown density '{other}' in share code.")),
    };
    let custom_accent = if parts[5].eq_ignore_ascii_case("none") {
        None
    } else if parts[5].len() == 6 {
        let r = u8::from_str_radix(&parts[5][0..2], 16)
            .map_err(|_| "Invalid accent hex color.".to_string())?;
        let g = u8::from_str_radix(&parts[5][2..4], 16)
            .map_err(|_| "Invalid accent hex color.".to_string())?;
        let b = u8::from_str_radix(&parts[5][4..6], 16)
            .map_err(|_| "Invalid accent hex color.".to_string())?;
        Some([r, g, b])
    } else {
        return Err("Accent must be 'none' or a 6-digit hex color.".to_string());
    };
    let font = match parts[6].to_ascii_lowercase().as_str() {
        "default" => FontChoice::Default,
        "system_sans" => FontChoice::SystemSans,
        "geometric" => FontChoice::Geometric,
        "classic_serif" => FontChoice::ClassicSerif,
        "monospace" => FontChoice::Monospace,
        _ => FontChoice::Default,
    };
    let pct: u32 = parts[7]
        .parse()
        .map_err(|_| "Invalid font scale percentage.".to_string())?;
    if !(85..=130).contains(&pct) {
        return Err("Font scale percentage must be between 85 and 130.".to_string());
    }
    Ok(ThemeShareBundle {
        theme,
        ui_style,
        ui_layout,
        ui_density,
        custom_accent,
        font,
        font_scale: pct as f32 / 100.0,
    })
}

pub fn format_bytes(n: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
    let mut v = n as f64;
    let mut u = 0;
    while v >= 1024.0 && u + 1 < UNITS.len() {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{} {}", n, UNITS[u])
    } else {
        format!("{:.1} {}", v, UNITS[u])
    }
}

pub fn format_speed(bps: f64) -> String {
    format!("{}/s", format_bytes(bps as u64))
}

pub fn format_last_played(raw: Option<&str>) -> String {
    let Some(raw) = raw else {
        return "Never".to_string();
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("never") {
        return "Never".to_string();
    }

    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(trimmed) {
        use chrono::Datelike;
        let local_dt = dt.with_timezone(&chrono::Local);
        let now = chrono::Local::now();
        let duration = now.signed_duration_since(local_dt);

        if duration.num_seconds().abs() < 60 {
            "Just now".to_string()
        } else if duration.num_minutes() > 0 && duration.num_minutes() < 60 {
            format!("{}m ago", duration.num_minutes())
        } else if now.date_naive() == local_dt.date_naive() {
            format!("Today at {}", local_dt.format("%I:%M %p"))
        } else if (now.date_naive() - chrono::Duration::days(1)) == local_dt.date_naive() {
            format!("Yesterday at {}", local_dt.format("%I:%M %p"))
        } else if duration.num_days() > 0 && duration.num_days() < 7 {
            local_dt.format("%a at %I:%M %p").to_string()
        } else if now.year() == local_dt.year() {
            local_dt.format("%b %d, %I:%M %p").to_string()
        } else {
            local_dt.format("%b %d, %Y").to_string()
        }
    } else if let Some(head) = trimmed.get(..10) {
        let bytes = trimmed.as_bytes();
        if bytes[4] == b'-'
            && bytes[7] == b'-'
            && head.bytes().all(|b| b.is_ascii_digit() || b == b'-')
        {
            head.to_string()
        } else {
            trimmed.to_string()
        }
    } else {
        trimmed.to_string()
    }
}

#[must_use]
pub fn sidebar_width(ctx: &egui::Context) -> f32 {
    let fraction = ctx.available_rect().width() * 0.155;
    fraction.clamp(metrics::SIDEBAR_MIN, metrics::SIDEBAR_MAX)
}

#[must_use]
pub fn format_eta(downloaded: u64, total: u64, speed_bps: f64) -> String {
    if speed_bps <= 1.0 || total == 0 || downloaded >= total {
        return String::new();
    }
    let seconds = (total - downloaded) as f64 / speed_bps;
    if !seconds.is_finite() || seconds > 86_400.0 {
        return String::new();
    }
    let seconds = seconds as u64;
    if seconds < 60 {
        format!("{seconds}s left")
    } else if seconds < 3600 {
        format!("{}m left", seconds / 60)
    } else {
        format!("{}h {}m left", seconds / 3600, (seconds % 3600) / 60)
    }
}

#[must_use]
pub fn format_percent(fraction: f32) -> String {
    format!("{:.0}%", (fraction.clamp(0.0, 1.0) * 100.0).round())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_share_code_roundtrips_and_rejects_invalid_codes() {
        let bundle = ThemeShareBundle {
            theme: ThemeKind::Emerald,
            ui_style: UiStyle::Studio,
            ui_layout: crate::config::UiLayout::Rail,
            ui_density: UiDensity::Compact,
            custom_accent: Some([0x7C, 0x9C, 0xFF]),
            font: FontChoice::Geometric,
            font_scale: 1.15,
        };
        let code = encode_share_code(&bundle);
        assert!(code.starts_with("MXY1:"));
        let decoded = decode_share_code(&code).unwrap();
        assert_eq!(decoded.theme, bundle.theme);
        assert_eq!(decoded.ui_style, bundle.ui_style);
        assert_eq!(decoded.ui_layout, bundle.ui_layout);
        assert_eq!(decoded.ui_density, bundle.ui_density);
        assert_eq!(decoded.custom_accent, bundle.custom_accent);
        assert_eq!(decoded.font, bundle.font);
        assert!((decoded.font_scale - 1.15).abs() < 0.01);
        assert!(decode_share_code("INVALID").is_err());
        assert!(decode_share_code("MXY1:nope:studio:topbar:comfortable:none:default:100").is_err());
    }

    #[test]
    fn format_last_played_empty_or_none() {
        assert_eq!(format_last_played(None), "Never");
        assert_eq!(format_last_played(Some("")), "Never");
        assert_eq!(format_last_played(Some("   ")), "Never");
        assert_eq!(format_last_played(Some("Never")), "Never");
        assert_eq!(format_last_played(Some("never")), "Never");
    }

    #[test]
    fn format_last_played_past_date() {
        let past = "2020-05-15T14:30:00.000000000+00:00";
        let formatted = format_last_played(Some(past));
        assert!(formatted.contains("2020"));
        assert!(formatted.contains("May"));
    }

    #[test]
    fn format_last_played_raw_nanosecond_utc_collapsing() {
        let raw = "2026-09-22T10:41:13.902901900+00:00";
        let formatted = format_last_played(Some(raw));
        assert!(!formatted.contains("902901900"));
        assert!(!formatted.contains("+00:00"));
        assert!(formatted.len() < 24);
    }

    #[test]
    fn format_last_played_survives_multibyte_date_shaped_values() {
        for raw in [
            "日日日日-ab-01",
            "日本語日-01-01",
            "éééé-ab-01",
            "𝕄𝕄𝕄𝕄-ab-01",
            "2020-05-15",
        ] {
            let formatted = format_last_played(Some(raw));
            assert!(!formatted.is_empty(), "{raw} produced empty output");
        }
        assert_eq!(format_last_played(Some("2020-05-15")), "2020-05-15");
    }

    #[test]
    fn format_eta_scales_with_speed() {
        assert_eq!(format_eta(0, 1_000, 100.0), "10s left");
        assert_eq!(format_eta(0, 6_000, 100.0), "1m left");
        assert_eq!(format_eta(0, 36_000, 100.0), "6m left");
        assert_eq!(format_eta(0, 540_000, 100.0), "1h 30m left");
    }

    #[test]
    fn format_eta_is_blank_when_useless() {
        assert_eq!(format_eta(0, 1_000, 0.0), "");
        assert_eq!(format_eta(0, 0, 500.0), "");
        assert_eq!(format_eta(1_000, 1_000, 500.0), "");
        assert_eq!(format_eta(0, u64::MAX, 1.0), "");
    }

    #[test]
    fn format_percent_clamps() {
        assert_eq!(format_percent(0.0), "0%");
        assert_eq!(format_percent(0.5), "50%");
        assert_eq!(format_percent(1.0), "100%");
        assert_eq!(format_percent(-1.0), "0%");
        assert_eq!(format_percent(4.0), "100%");
    }

    #[test]
    fn secondary_and_tertiary_text_are_distinguishable() {
        let gap = (TEXT2.r() as i32 - TEXT_DISABLED.r() as i32).abs()
            + (TEXT2.g() as i32 - TEXT_DISABLED.g() as i32).abs()
            + (TEXT2.b() as i32 - TEXT_DISABLED.b() as i32).abs();
        assert!(
            gap >= 120,
            "TEXT2 and TEXT_DISABLED must not read as the same tone"
        );
        let tertiary = (MUTED.r() as i32 - TEXT_DISABLED.r() as i32).abs()
            + (MUTED.g() as i32 - TEXT_DISABLED.g() as i32).abs()
            + (MUTED.b() as i32 - TEXT_DISABLED.b() as i32).abs();
        assert!(tertiary >= 30);
    }

    #[test]
    fn sidebar_width_stays_inside_bounds() {
        let ctx = egui::Context::default();
        for width in [850.0_f32, 1280.0, 1920.0, 2560.0] {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, 800.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    let w = sidebar_width(ctx);
                    assert!(
                        (metrics::SIDEBAR_MIN..=metrics::SIDEBAR_MAX).contains(&w),
                        "sidebar {w} out of range at window width {width}"
                    );
                },
            );
        }
    }

    #[test]
    fn format_playtime_scales() {
        assert_eq!(format_playtime(0), "0m");
        assert_eq!(format_playtime(45), "0m");
        assert_eq!(format_playtime(60), "1m");
        assert_eq!(format_playtime(3599), "59m");
        assert_eq!(format_playtime(3600), "1h");
        assert_eq!(format_playtime(3660), "1h 1m");
        assert_eq!(format_playtime(48 * 3600 + 12 * 60), "48h 12m");
    }

    #[test]
    fn halloween_palette_accent_distinct() {
        let p = palette_for(ThemeKind::Halloween);
        assert_eq!(p.accent, Color32::from_rgb(255, 120, 20));
        assert!(p.accent.r() > p.bg.r());
    }

    #[test]
    fn all_themes_and_custom_accents_meet_contrast_thresholds() {
        for theme in ThemeKind::all() {
            let p = palette_for(theme);
            assert_eq!(p.is_light, theme.is_light());
            let body_contrast = contrast_ratio(p.text, p.bg);
            assert!(
                body_contrast >= 7.0,
                "{:?} body contrast {body_contrast:.2} is too low",
                theme
            );
            let card_contrast = contrast_ratio(p.text, p.elevated);
            assert!(
                card_contrast >= 7.0,
                "{:?} card contrast {card_contrast:.2} is too low",
                theme
            );
            let secondary_contrast = contrast_ratio(p.text2, p.elevated);
            assert!(
                secondary_contrast >= 4.2,
                "{:?} secondary text contrast {secondary_contrast:.2} is too low",
                theme
            );
            let accent_contrast = contrast_ratio(p.accent, p.accent_text);
            assert!(
                accent_contrast >= 4.5,
                "{:?} accent contrast {accent_contrast:.2} is too low",
                theme
            );
        }

        let base = palette_for(ThemeKind::Aether);
        for rgb in [
            [0, 0, 0],
            [255, 255, 255],
            [255, 220, 40],
            [30, 64, 175],
            [220, 38, 38],
            [16, 185, 129],
        ] {
            let custom = apply_custom_accent(base, Some(rgb));
            let ratio = contrast_ratio(custom.accent, custom.accent_text);
            assert!(
                ratio >= 4.4,
                "custom accent {:?} contrast {ratio:.2} is too low",
                rgb
            );
        }
    }

    #[test]
    fn selection_visuals_have_high_legibility() {
        let ctx = egui::Context::default();
        apply_theme(&ctx);
        let visuals = ctx.style().visuals.clone();
        assert_eq!(visuals.selection.stroke.color, Color32::WHITE);
        assert_eq!(visuals.widgets.hovered.fg_stroke.color, Color32::WHITE);
        assert_eq!(visuals.widgets.active.fg_stroke.color, Color32::WHITE);
        assert_eq!(visuals.widgets.open.fg_stroke.color, Color32::WHITE);
        assert_eq!(visuals.menu_corner_radius, CornerRadius::same(8));

        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let dummy_resp = ui.allocate_response(egui::vec2(10.0, 10.0), egui::Sense::click());
                let sel_vis = ui.style().interact_selectable(&dummy_resp, true);
                assert_eq!(sel_vis.text_color(), Color32::WHITE);
                assert_eq!(sel_vis.bg_fill, visuals.selection.bg_fill);

                let unsel_vis = ui.style().interact_selectable(&dummy_resp, false);
                assert_eq!(unsel_vis.text_color(), TEXT);
            });
        });

        apply_selected_theme(&ctx, ThemeKind::PaperLight);
        let light_visuals = ctx.style().visuals.clone();
        assert!(!light_visuals.dark_mode);
        let light_p = palette_for(ThemeKind::PaperLight);
        assert_eq!(light_visuals.selection.stroke.color, light_p.text);
    }
}
