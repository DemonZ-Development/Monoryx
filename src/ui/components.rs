use crate::ui::theme::{metrics, type_scale};
use base64::Engine;
use egui::{Color32, CornerRadius, RichText, Stroke};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Mutex;

pub fn page_header(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    let p = crate::ui::theme::palette(ui.ctx());
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(26.0).strong().color(p.text));
    });
    if !subtitle.is_empty() {
        ui.label(RichText::new(subtitle).size(12.5).color(p.text2));
    }
    ui.add_space(
        if crate::ui::theme::current_density(ui.ctx()) == crate::config::UiDensity::Compact {
            10.0
        } else {
            14.0
        },
    );
}

pub fn card_frame(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let p = crate::ui::theme::palette(ui.ctx());
    let corner = CornerRadius::same(crate::ui::theme::card_radius(ui.ctx()));
    let margin = crate::ui::theme::card_margin(ui.ctx());
    let mut frame = egui::Frame::new()
        .fill(p.elevated)
        .stroke(Stroke::new(1.0_f32, card_border(ui.ctx(), p)))
        .corner_radius(corner)
        .inner_margin(egui::Margin::same(margin));
    if let Some(shadow) = frosted_card_shadow(ui.ctx()) {
        frame = frame.shadow(shadow);
    }
    let frame = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
    gloss_highlight(ui, frame.response.rect);
}

fn card_border(ctx: &egui::Context, p: crate::ui::theme::Palette) -> Color32 {
    if crate::ui::theme::current_theme(ctx) == crate::config::ThemeKind::Christmas {
        Color32::from_rgba_unmultiplied(p.border.r(), p.border.g(), p.border.b(), 150)
    } else {
        p.border
    }
}

fn frosted_card_shadow(ctx: &egui::Context) -> Option<egui::Shadow> {
    (crate::ui::theme::current_theme(ctx) == crate::config::ThemeKind::Christmas).then_some(
        egui::Shadow {
            offset: [0, 10],
            blur: 26,
            spread: 0,
            color: Color32::from_black_alpha(58),
        },
    )
}

pub fn nav_selected_fill(p: crate::ui::theme::Palette) -> Color32 {
    Color32::from_rgba_unmultiplied(
        p.accent.r(),
        p.accent.g(),
        p.accent.b(),
        if p.is_light { 48 } else { 40 },
    )
}

pub fn nav_selected_stroke(p: crate::ui::theme::Palette) -> Stroke {
    Stroke::new(
        1.0_f32,
        Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 120),
    )
}

pub fn primary_gloss(painter: &egui::Painter, rect: egui::Rect) {
    let inset = rect.width().mul_add(0.04, 4.0).clamp(8.0, 18.0);
    if rect.width() > inset * 2.0 + 2.0 {
        painter.line_segment(
            [
                rect.left_top() + egui::vec2(inset, 1.5),
                rect.right_top() + egui::vec2(-inset, 1.5),
            ],
            Stroke::new(1.0_f32, Color32::from_white_alpha(72)),
        );
        painter.line_segment(
            [
                rect.left_bottom() + egui::vec2(inset, -1.5),
                rect.right_bottom() + egui::vec2(-inset, -1.5),
            ],
            Stroke::new(1.0_f32, Color32::from_black_alpha(30)),
        );
    }
}

pub use crate::ui::theme::format_last_played;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StepState {
    Done,
    Active,
    Todo,
}

#[must_use]
pub fn step_state(index: usize, active: usize) -> StepState {
    if index < active {
        StepState::Done
    } else if index == active {
        StepState::Active
    } else {
        StepState::Todo
    }
}

pub fn step_rail(ui: &mut egui::Ui, total: usize, active: usize) {
    let total = total.max(1);
    let active = active.min(total - 1);
    let p = crate::ui::theme::palette(ui.ctx());
    let spacing = 14.0_f32;
    let dot = 10.0_f32;
    let connector = 30.0_f32;
    let total_width = dot * total as f32 + connector * (total.saturating_sub(1)) as f32;

    ui.vertical_centered(|ui| {
        let (rail, response) =
            ui.allocate_exact_size(egui::vec2(total_width, dot), egui::Sense::hover());
        for index in 0..total {
            let center = egui::pos2(
                rail.min.x + dot / 2.0 + (dot + connector) * index as f32,
                rail.center().y,
            );
            if index + 1 < total {
                let line = egui::Rect::from_min_max(
                    egui::pos2(center.x + dot / 2.0, center.y - 1.0),
                    egui::pos2(
                        rail.min.x + dot / 2.0 + (dot + connector) * (index + 1) as f32 - dot / 2.0,
                        center.y + 1.0,
                    ),
                );
                ui.painter().rect_filled(
                    line,
                    1,
                    if step_state(index, active) == StepState::Done {
                        p.accent
                    } else {
                        p.border
                    },
                );
            }
            let fill = match step_state(index, active) {
                StepState::Done | StepState::Active => p.accent,
                StepState::Todo => p.elevated2,
            };
            ui.painter().circle_filled(center, dot / 2.0, fill);
            if step_state(index, active) == StepState::Todo {
                ui.painter()
                    .circle_stroke(center, dot / 2.0, Stroke::new(1.0_f32, p.border));
            }
        }
        response.on_hover_text(format!("Step {} of {total}", active + 1));
        ui.add_space(spacing);
        ui.label(crate::ui::theme::caption(format!(
            "Step {} of {total}",
            active + 1
        )));
    });
}

pub fn wizard_frame(
    ui: &mut egui::Ui,
    step: usize,
    _panel_height: f32,
    _content_key: u64,
    mut add: impl FnMut(&mut egui::Ui, bool),
) {
    let p = crate::ui::theme::palette(ui.ctx());

    let cache_id = egui::Id::new(("wizard-height", step));

    ui.add_space(14.0);
    ui.vertical_centered(|ui| {
        let corner = CornerRadius::same(16);
        let frame = egui::Frame::new()
            .fill(p.elevated)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(corner)
            .inner_margin(egui::Margin::same(24))
            .show(ui, |ui| {
                ui.set_width(metrics::WIZARD_CARD_W.min(ui.available_width()));
                let cap = (ui.available_height() - 64.0).max(120.0);
                egui::ScrollArea::vertical()
                    .id_salt(("wizard-body", step))
                    .max_height(cap)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        add(ui, false);
                    });
                ui.add_space(12.0);
                add(ui, true);
            });
        if crate::ui::theme::current_theme(ui.ctx()) == crate::config::ThemeKind::Halloween {
            draw_spiderweb(ui.painter(), frame.response.rect);
        }
        let height = frame.response.rect.height();
        ui.ctx().data_mut(|d| d.insert_temp(cache_id, height));
    });
}

pub fn provider_card(ui: &mut egui::Ui, name: &str, detail: &str, status: &str) {
    let p = crate::ui::theme::palette(ui.ctx());
    let corner = CornerRadius::same(8);
    let tile_corner = CornerRadius::same(6);
    egui::Frame::new()
        .fill(p.elevated2)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(corner)
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (tile, _) =
                    ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
                ui.painter().rect_filled(tile, tile_corner, p.hover);
                ui.painter().text(
                    tile.center(),
                    egui::Align2::CENTER_CENTER,
                    name.chars()
                        .next()
                        .unwrap_or('?')
                        .to_uppercase()
                        .to_string(),
                    egui::FontId::proportional(14.0),
                    p.accent,
                );
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(name)
                            .size(type_scale::BODY)
                            .strong()
                            .color(p.text),
                    );
                    ui.label(
                        RichText::new(detail)
                            .size(type_scale::CAPTION)
                            .color(p.text2),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(status).size(type_scale::MICRO).color(p.muted));
                });
            });
        });
}
pub fn hero_card_frame(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let p = crate::ui::theme::palette(ui.ctx());
    let corner = CornerRadius::same(if crate::ui::theme::is_studio(ui.ctx()) {
        16
    } else {
        14
    });
    let border_stroke = Stroke::new(1.0_f32, card_border(ui.ctx(), p));
    let mut frame = egui::Frame::new()
        .fill(p.elevated)
        .stroke(border_stroke)
        .corner_radius(corner)
        .inner_margin(egui::Margin::same(
            if crate::ui::theme::current_density(ui.ctx()) == crate::config::UiDensity::Compact {
                18
            } else {
                24
            },
        ));
    if let Some(shadow) = frosted_card_shadow(ui.ctx()) {
        frame = frame.shadow(shadow);
    }
    let frame = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
    gloss_highlight(ui, frame.response.rect);
    halloween_accent(ui, frame.response.rect);
}

fn gloss_highlight(ui: &egui::Ui, rect: egui::Rect) {
    let theme = crate::ui::theme::current_theme(ui.ctx());
    let p = crate::ui::theme::palette(ui.ctx());
    if theme == crate::config::ThemeKind::Gloss {
        ui.painter().line_segment(
            [
                rect.left_top() + egui::vec2(14.0, 1.0),
                rect.right_top() + egui::vec2(-14.0, 1.0),
            ],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(190, 225, 255, 65)),
        );
    } else if theme == crate::config::ThemeKind::Christmas {
        ui.painter().line_segment(
            [
                rect.left_top() + egui::vec2(18.0, 1.0),
                rect.right_top() + egui::vec2(-18.0, 1.0),
            ],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(226, 245, 255, 42)),
        );
        ui.painter().line_segment(
            [
                rect.left_top() + egui::vec2(30.0, 3.0),
                rect.right_top() + egui::vec2(-30.0, 3.0),
            ],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(125, 211, 252, 14)),
        );
    } else if crate::ui::theme::is_studio(ui.ctx()) {
        let sheen = if p.is_light {
            Color32::from_rgba_unmultiplied(255, 255, 255, 160)
        } else {
            p.accent.gamma_multiply(0.18)
        };
        ui.painter().line_segment(
            [
                rect.left_top() + egui::vec2(18.0, 1.0),
                rect.right_top() + egui::vec2(-18.0, 1.0),
            ],
            Stroke::new(1.0_f32, sheen),
        );
    }
}

fn halloween_accent(ui: &egui::Ui, rect: egui::Rect) {
    if crate::ui::theme::current_theme(ui.ctx()) == crate::config::ThemeKind::Halloween {
        if rect.width() < 120.0 || rect.height() < 80.0 {
            return;
        }
        draw_spiderweb(ui.painter(), rect);
        draw_small_pumpkin(
            ui.painter(),
            rect.left_top() + egui::vec2(16.0, 4.0),
            22.0,
            -0.20,
            true,
        );
        draw_small_pumpkin(
            ui.painter(),
            rect.right_bottom() + egui::vec2(-12.0, -8.0),
            20.0,
            0.18,
            true,
        );
        draw_small_pumpkin(
            ui.painter(),
            rect.right_bottom() + egui::vec2(6.0, -1.0),
            15.0,
            -0.14,
            true,
        );
    }
}

pub fn draw_spiderweb(painter: &egui::Painter, rect: egui::Rect) {
    if rect.width() < 120.0 || rect.height() < 80.0 {
        return;
    }
    let origin = rect.right_top();
    let web_color = Color32::from_rgba_unmultiplied(255, 140, 45, 18);
    let stroke = Stroke::new(1.0_f32, web_color);

    let angles: [f32; 5] = [0.0, 0.38, 0.785, 1.18, 1.57];
    let lengths: [f32; 5] = [36.0, 32.0, 38.0, 32.0, 36.0];
    let mut spokes = Vec::with_capacity(5);
    for (angle, len) in angles.iter().zip(lengths.iter()) {
        let pt = origin + egui::vec2(-len * angle.cos(), len * angle.sin());
        painter.line_segment([origin, pt], stroke);
        spokes.push(pt);
    }

    for frac in [0.35_f32, 0.65_f32, 0.95_f32] {
        for i in 0..(spokes.len() - 1) {
            let p1 = origin.lerp(spokes[i], frac);
            let p2 = origin.lerp(spokes[i + 1], frac);
            painter.line_segment([p1, p2], stroke);
        }
    }
}

pub fn draw_bat_scaled(painter: &egui::Painter, center: egui::Pos2, scale: f32, color: Color32) {
    let s = scale.max(0.15);
    let left_wing = vec![
        center,
        center + egui::vec2(-4.0 * s, -2.5 * s),
        center + egui::vec2(-10.0 * s, -3.5 * s),
        center + egui::vec2(-15.0 * s, -2.5 * s),
        center + egui::vec2(-11.0 * s, 1.0 * s),
        center + egui::vec2(-6.0 * s, 2.0 * s),
    ];
    let right_wing = vec![
        center,
        center + egui::vec2(4.0 * s, -2.5 * s),
        center + egui::vec2(10.0 * s, -3.5 * s),
        center + egui::vec2(15.0 * s, -2.5 * s),
        center + egui::vec2(11.0 * s, 1.0 * s),
        center + egui::vec2(6.0 * s, 2.0 * s),
    ];
    painter.add(egui::epaint::PathShape::convex_polygon(
        left_wing,
        color,
        Stroke::NONE,
    ));
    painter.add(egui::epaint::PathShape::convex_polygon(
        right_wing,
        color,
        Stroke::NONE,
    ));
    painter.circle_filled(center + egui::vec2(-2.0 * s, -3.2 * s), 1.3 * s, color);
    painter.circle_filled(center + egui::vec2(2.0 * s, -3.2 * s), 1.3 * s, color);
    painter.circle_filled(center, 3.2 * s, color);
}

pub fn draw_glowing_bat(painter: &egui::Painter, center: egui::Pos2, color: Color32) {
    draw_bat_scaled(painter, center, 1.0, color);
}

pub fn draw_pine_tree(
    painter: &egui::Painter,
    base: egui::Pos2,
    height: f32,
    width: f32,
    color: Color32,
) {
    let half_w = width * 0.5;
    let trunk_w = (width * 0.18).clamp(1.5, 4.0);
    let trunk_top_y = base.y - height * 0.22;
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(base.x - trunk_w * 0.5, trunk_top_y),
            egui::pos2(base.x + trunk_w * 0.5, base.y),
        ),
        CornerRadius::ZERO,
        color,
    );

    let tier1 = vec![
        egui::pos2(base.x - half_w, base.y - height * 0.18),
        egui::pos2(base.x + half_w, base.y - height * 0.18),
        egui::pos2(base.x, base.y - height * 0.55),
    ];
    painter.add(egui::epaint::PathShape::convex_polygon(
        tier1,
        color,
        Stroke::NONE,
    ));

    let tier2 = vec![
        egui::pos2(base.x - half_w * 0.78, base.y - height * 0.44),
        egui::pos2(base.x + half_w * 0.78, base.y - height * 0.44),
        egui::pos2(base.x, base.y - height * 0.8),
    ];
    painter.add(egui::epaint::PathShape::convex_polygon(
        tier2,
        color,
        Stroke::NONE,
    ));

    let tier3 = vec![
        egui::pos2(base.x - half_w * 0.55, base.y - height * 0.68),
        egui::pos2(base.x + half_w * 0.55, base.y - height * 0.68),
        egui::pos2(base.x, base.y - height),
    ];
    painter.add(egui::epaint::PathShape::convex_polygon(
        tier3,
        color,
        Stroke::NONE,
    ));

    painter.line_segment(
        [
            egui::pos2(base.x, base.y - height),
            egui::pos2(base.x, base.y - height - 3.0),
        ],
        Stroke::new(1.0_f32, color),
    );
}

pub fn draw_decorated_pine(painter: &egui::Painter, base: egui::Pos2, height: f32, width: f32) {
    let green = Color32::from_rgb(22, 92, 58);
    let green_dark = Color32::from_rgb(14, 64, 40);
    let _ = ((base.x * 10.0) as i32)
        .unsigned_abs()
        .wrapping_add(height as u32);
    draw_pine_tree(painter, base, height, width, green);
    let snow = Color32::from_rgba_unmultiplied(255, 255, 255, 200);
    for (y_frac, w_frac) in [(0.18_f32, 1.0_f32), (0.44, 0.78), (0.68, 0.55)] {
        let y = base.y - height * y_frac;
        let half = width * 0.5 * w_frac;
        painter.line_segment(
            [egui::pos2(base.x - half, y), egui::pos2(base.x + half, y)],
            Stroke::new(2.0_f32, snow.gamma_multiply(0.55)),
        );
    }
    let baubles = [
        Color32::from_rgb(214, 48, 49),
        Color32::from_rgb(245, 196, 81),
        Color32::from_rgb(125, 211, 252),
        Color32::from_rgb(255, 240, 200),
    ];
    let spots: [(f32, f32); 9] = [
        (-0.34, 0.30),
        (0.30, 0.36),
        (-0.12, 0.48),
        (0.38, 0.52),
        (-0.36, 0.58),
        (0.08, 0.62),
        (-0.18, 0.72),
        (0.20, 0.78),
        (0.0, 0.88),
    ];
    for (i, (fx, fy)) in spots.iter().enumerate() {
        let spread = width * 0.5 * (1.05 - fy * 0.75);
        let pos = egui::pos2(base.x + fx * spread * 2.0, base.y - height * fy);
        painter.circle_filled(
            pos,
            (height * 0.022).clamp(2.5, 6.0),
            baubles[i % baubles.len()],
        );
    }
    let _ = green_dark;
    let star = egui::pos2(base.x, base.y - height - height * 0.045);
    let sr = height * 0.075;
    painter.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(star.x, star.y - sr),
            egui::pos2(star.x + sr * 0.28, star.y - sr * 0.28),
            egui::pos2(star.x + sr, star.y),
            egui::pos2(star.x + sr * 0.28, star.y + sr * 0.28),
            egui::pos2(star.x, star.y + sr),
            egui::pos2(star.x - sr * 0.28, star.y + sr * 0.28),
            egui::pos2(star.x - sr, star.y),
            egui::pos2(star.x - sr * 0.28, star.y - sr * 0.28),
        ],
        Color32::from_rgb(245, 196, 81),
        Stroke::NONE,
    ));
}

pub fn fill_heightfield(
    painter: &egui::Painter,
    top_points: &[egui::Pos2],
    bottom_y: f32,
    color: Color32,
) {
    if top_points.len() < 2 {
        return;
    }
    let anchor = egui::pos2(
        (top_points.first().unwrap().x + top_points.last().unwrap().x) * 0.5,
        bottom_y,
    );
    for pair in top_points.windows(2) {
        painter.add(egui::epaint::PathShape::convex_polygon(
            vec![pair[0], pair[1], anchor],
            color,
            Stroke::NONE,
        ));
    }
}

pub fn banner_styles() -> [&'static str; 7] {
    [
        "auto",
        "pine",
        "aurora",
        "ember",
        "deepsea",
        "sakura",
        "goldnight",
    ]
}

fn banner_seed(text: &str) -> u32 {
    text.bytes().fold(2166136261_u32, |acc, b| {
        (acc ^ b as u32).wrapping_mul(16777619)
    })
}

fn banner_rand(seed: u32, index: u32) -> f32 {
    let mut x = seed ^ index.wrapping_mul(2654435761);
    x ^= x >> 13;
    x = x.wrapping_mul(2246822519);
    x ^= x >> 15;
    x as f32 / u32::MAX as f32
}

pub fn draw_instance_banner(
    painter: &egui::Painter,
    rect: egui::Rect,
    instance_id: &str,
    name: &str,
    style: &str,
    corner: CornerRadius,
) {
    if rect.width() < 40.0 || rect.height() < 20.0 {
        return;
    }
    let seed = banner_seed(&format!("{instance_id}:{name}"));
    let styles = banner_styles();
    let chosen = if style == "auto" || style.is_empty() {
        styles[1 + (seed as usize % (styles.len() - 1))]
    } else {
        style
    };
    let banner_asset: Option<(&'static str, &'static [u8])> = match chosen {
        "pine" => Some(("banner-pine", BANNER_PINE_BYTES)),
        "aurora" => Some(("banner-aurora", BANNER_AURORA_BYTES)),
        "ember" => Some(("banner-ember", BANNER_EMBER_BYTES)),
        "deepsea" => Some(("banner-deepsea", BANNER_DEEPSEA_BYTES)),
        "sakura" => Some(("banner-sakura", BANNER_SAKURA_BYTES)),
        "goldnight" => Some(("banner-goldnight", BANNER_GOLDNIGHT_BYTES)),
        _ => None,
    };
    if let Some((tex_name, bytes)) = banner_asset {
        if let Some(tex) = aurora_texture(painter.ctx(), tex_name, bytes) {
            let focal_y = match chosen {
                "pine" => 0.24,
                "aurora" => 0.40,
                "ember" => 0.43,
                "deepsea" => 0.58,
                "sakura" => 0.42,
                "goldnight" => 0.24,
                _ => 0.45,
            };
            let tex_size = tex.size();
            let tex_aspect = tex_size[0].max(1) as f32 / tex_size[1].max(1) as f32;
            let rect_aspect = rect.width() / rect.height().max(1.0);
            let visible_h = if rect_aspect > tex_aspect {
                (tex_aspect / rect_aspect).clamp(0.05, 1.0)
            } else {
                1.0
            };
            let shift_y = if visible_h < 0.999 {
                ((focal_y - visible_h * 0.5) / (1.0 - visible_h)).clamp(0.0, 1.0)
            } else {
                0.5
            };
            draw_rounded_cover_image(painter, rect, &tex, 0.5, shift_y, corner);
            return;
        }
    }
    let (top_color, mid_color, bottom_color, accent_color, silhouette): (
        Color32,
        Color32,
        Color32,
        Color32,
        Color32,
    ) = match chosen {
        "aurora" => (
            Color32::from_rgb(8, 18, 38),
            Color32::from_rgb(10, 44, 52),
            Color32::from_rgb(8, 30, 28),
            Color32::from_rgb(110, 231, 205),
            Color32::from_rgb(6, 20, 20),
        ),
        "ember" => (
            Color32::from_rgb(38, 14, 18),
            Color32::from_rgb(88, 28, 20),
            Color32::from_rgb(28, 12, 16),
            Color32::from_rgb(251, 146, 60),
            Color32::from_rgb(20, 8, 12),
        ),
        "deepsea" => (
            Color32::from_rgb(8, 28, 58),
            Color32::from_rgb(10, 64, 92),
            Color32::from_rgb(6, 24, 48),
            Color32::from_rgb(125, 211, 252),
            Color32::from_rgb(4, 16, 34),
        ),
        "sakura" => (
            Color32::from_rgb(52, 24, 44),
            Color32::from_rgb(92, 36, 66),
            Color32::from_rgb(30, 18, 38),
            Color32::from_rgb(249, 168, 212),
            Color32::from_rgb(24, 12, 28),
        ),
        "goldnight" => (
            Color32::from_rgb(10, 12, 28),
            Color32::from_rgb(18, 20, 44),
            Color32::from_rgb(8, 10, 22),
            Color32::from_rgb(245, 196, 81),
            Color32::from_rgb(6, 8, 18),
        ),
        _ => (
            Color32::from_rgb(8, 32, 24),
            Color32::from_rgb(14, 62, 42),
            Color32::from_rgb(6, 24, 18),
            Color32::from_rgb(245, 196, 81),
            Color32::from_rgb(5, 20, 14),
        ),
    };

    let strips = 14;
    for i in 0..strips {
        let t = i as f32 / (strips - 1) as f32;
        let color = if t < 0.5 {
            top_color.lerp_to_gamma(mid_color, t * 2.0)
        } else {
            mid_color.lerp_to_gamma(bottom_color, (t - 0.5) * 2.0)
        };
        let y0 = rect.top() + rect.height() * t;
        let y1 = rect.top() + rect.height() * ((i + 1) as f32 / strips as f32) + 1.0;
        painter.rect_filled(
            egui::Rect::from_min_max(egui::pos2(rect.left(), y0), egui::pos2(rect.right(), y1)),
            0,
            color,
        );
    }

    for i in 0..26 {
        let x = rect.left() + banner_rand(seed, i * 3 + 1) * rect.width();
        let y = rect.top() + banner_rand(seed, i * 3 + 2) * rect.height() * 0.55;
        let r = 1.0 + banner_rand(seed, i * 3 + 3) * 1.6;
        painter.circle_filled(
            egui::pos2(x, y),
            r,
            Color32::from_rgba_unmultiplied(255, 255, 255, 150),
        );
    }

    let sun_x = rect.left() + rect.width() * (0.12 + banner_rand(seed, 77) * 0.7);
    let sun_y = rect.top() + rect.height() * 0.36;
    let sun_r = rect.height() * 0.20;
    painter.circle_filled(
        egui::pos2(sun_x, sun_y),
        sun_r * 1.8,
        Color32::from_rgba_unmultiplied(accent_color.r(), accent_color.g(), accent_color.b(), 36),
    );
    painter.circle_filled(
        egui::pos2(sun_x, sun_y),
        sun_r,
        Color32::from_rgba_unmultiplied(accent_color.r(), accent_color.g(), accent_color.b(), 210),
    );

    if chosen == "aurora" {
        for band in 0..3_u8 {
            let mut prev: Option<egui::Pos2> = None;
            let base_y = rect.top() + rect.height() * (0.20 + band as f32 * 0.14);
            let mut x = rect.left();
            while x <= rect.right() {
                let frac = (x - rect.left()) / rect.width().max(1.0);
                let pos = egui::pos2(
                    x,
                    base_y
                        + (frac * 9.0
                            + band as f32 * 1.7
                            + banner_rand(seed, 40 + band as u32) * 3.0)
                            .sin()
                            * 7.0,
                );
                if let Some(prev_pos) = prev {
                    painter.line_segment(
                        [prev_pos, pos],
                        Stroke::new(
                            5.0 - band as f32,
                            Color32::from_rgba_unmultiplied(110, 231, 205, 90 - band * 22),
                        ),
                    );
                }
                prev = Some(pos);
                x += 14.0;
            }
        }
    }

    let layer_count = 3;
    for layer in 0..layer_count {
        let base_frac = 0.62 + layer as f32 * 0.13;
        let amp = rect.height() * (0.10 + layer as f32 * 0.045);
        let mut pts = Vec::new();
        let steps = 14;
        for step in 0..=steps {
            let frac = step as f32 / steps as f32;
            let jitter = banner_rand(seed, 100 + layer * 31 + step * 7) - 0.5;
            let y = rect.top()
                + rect.height() * base_frac
                + jitter * amp
                + (frac * std::f32::consts::TAU * (1.0 + layer as f32 * 0.4)).sin() * amp * 0.35;
            pts.push(egui::pos2(rect.left() + rect.width() * frac, y));
        }
        let shade = silhouette.gamma_multiply(1.0 + layer as f32 * 0.35);
        fill_heightfield(painter, &pts, rect.bottom(), shade);
    }

    if chosen == "pine" || chosen == "auto" {
        let mut x = rect.left() + 14.0 + banner_rand(seed, 900) * 30.0;
        let mut idx = 0_u32;
        while x < rect.right() - 12.0 {
            let h = rect.height() * (0.42 + banner_rand(seed, 910 + idx) * 0.3);
            let w = h * 0.52;
            draw_pine_tree(
                painter,
                egui::pos2(x, rect.bottom() - 2.0),
                h,
                w,
                silhouette,
            );
            x += w * 1.5 + 8.0;
            idx += 1;
        }
    }

    if chosen == "sakura" {
        for i in 0..18 {
            let x = rect.left() + banner_rand(seed, 500 + i * 5) * rect.width();
            let y = rect.top() + banner_rand(seed, 501 + i * 5) * rect.height() * 0.8;
            painter.circle_filled(
                egui::pos2(x, y),
                2.2,
                Color32::from_rgba_unmultiplied(249, 168, 212, 170),
            );
        }
    }
}

pub fn draw_dead_tree(painter: &egui::Painter, base: egui::Pos2, height: f32, color: Color32) {
    let stroke = Stroke::new(1.5_f32, color);
    let thin_stroke = Stroke::new(1.0_f32, color);
    let top = base + egui::vec2(2.0, -height);
    let mid = base + egui::vec2(-2.0, -height * 0.55);
    painter.line_segment([base, mid], Stroke::new(2.2_f32, color));
    painter.line_segment([mid, top], stroke);

    let b1 = mid + egui::vec2(-8.0, -height * 0.2);
    painter.line_segment([mid, b1], stroke);
    painter.line_segment([b1, b1 + egui::vec2(-4.0, -6.0)], thin_stroke);
    painter.line_segment([b1, b1 + egui::vec2(-1.0, -8.0)], thin_stroke);

    let b2 = base + egui::vec2(5.0, -height * 0.42);
    painter.line_segment([base + egui::vec2(0.0, -height * 0.35), b2], stroke);
    painter.line_segment([b2, b2 + egui::vec2(6.0, -7.0)], thin_stroke);
    painter.line_segment([b2, b2 + egui::vec2(3.0, -10.0)], thin_stroke);

    painter.line_segment([top, top + egui::vec2(-3.0, -6.0)], thin_stroke);
    painter.line_segment([top, top + egui::vec2(4.0, -5.0)], thin_stroke);
}

pub fn draw_external_link_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    size: f32,
    color: Color32,
) {
    let half = size * 0.5;
    let left = center.x - half;
    let right = center.x + half;
    let top = center.y - half;
    let bot = center.y + half;
    let stroke = Stroke::new(1.2_f32, color);

    let box_pts = [
        egui::pos2(center.x - 0.5, top),
        egui::pos2(left, top),
        egui::pos2(left, bot),
        egui::pos2(right, bot),
        egui::pos2(right, center.y + 0.5),
    ];
    for w in box_pts.windows(2) {
        painter.line_segment([w[0], w[1]], stroke);
    }

    let arrow_start = egui::pos2(center.x - 1.0, center.y + 1.0);
    let arrow_end = egui::pos2(right, top);
    painter.line_segment([arrow_start, arrow_end], stroke);
    painter.line_segment([egui::pos2(right - 3.5, top), arrow_end], stroke);
    painter.line_segment([egui::pos2(right, top + 3.5), arrow_end], stroke);
}

pub fn draw_small_pumpkin(
    painter: &egui::Painter,
    center: egui::Pos2,
    size: f32,
    angle: f32,
    has_face: bool,
) {
    let rot = |v: egui::Vec2| -> egui::Vec2 {
        let cos = angle.cos();
        let sin = angle.sin();
        egui::vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
    };

    let half_w = size * 0.5;
    let half_h = size * 0.42;
    let stem_h = (size * 0.35).clamp(2.5, 6.0);
    let stem_w = (size * 0.18).clamp(1.4, 3.0);
    let stem_top = center + rot(egui::vec2(0.8, -half_h - stem_h));
    let stem_base = center + rot(egui::vec2(-0.4, -half_h + 0.6));

    let outline_color = Color32::from_rgb(32, 16, 10);
    let outline_width = (size * 0.06).clamp(0.8, 1.4);

    let left_center = center + rot(egui::vec2(-half_w * 0.42, 0.0));
    let right_center = center + rot(egui::vec2(half_w * 0.42, 0.0));

    painter.circle_filled(left_center, half_h * 0.90 + outline_width, outline_color);
    painter.circle_filled(right_center, half_h * 0.90 + outline_width, outline_color);
    painter.circle_filled(center, half_h * 0.98 + outline_width, outline_color);

    painter.line_segment(
        [stem_base, stem_top],
        Stroke::new(stem_w + outline_width * 1.5, outline_color),
    );
    painter.line_segment(
        [stem_base, stem_top],
        Stroke::new(stem_w, Color32::from_rgb(62, 85, 38)),
    );

    let side_color = Color32::from_rgb(215, 92, 18);
    let mid_color = Color32::from_rgb(248, 124, 26);

    painter.circle_filled(left_center, half_h * 0.90, side_color);
    painter.circle_filled(right_center, half_h * 0.90, side_color);
    painter.circle_filled(center, half_h * 0.98, mid_color);

    let rib_stroke = Stroke::new(0.8_f32, Color32::from_rgb(180, 72, 12));
    painter.line_segment(
        [
            center + rot(egui::vec2(-half_w * 0.22, -half_h * 0.70)),
            center + rot(egui::vec2(-half_w * 0.22, half_h * 0.70)),
        ],
        rib_stroke,
    );
    painter.line_segment(
        [
            center + rot(egui::vec2(half_w * 0.22, -half_h * 0.70)),
            center + rot(egui::vec2(half_w * 0.22, half_h * 0.70)),
        ],
        rib_stroke,
    );

    if has_face {
        let eye_color = Color32::from_rgb(28, 14, 10);
        let eye_size = (size * 0.16).clamp(1.2, 3.0);
        let eye_y = -half_h * 0.16;

        let left_eye = vec![
            center + rot(egui::vec2(-half_w * 0.32, eye_y)),
            center + rot(egui::vec2(-half_w * 0.12, eye_y)),
            center + rot(egui::vec2(-half_w * 0.22, eye_y - eye_size)),
        ];
        painter.add(egui::epaint::PathShape::convex_polygon(
            left_eye,
            eye_color,
            Stroke::NONE,
        ));

        let right_eye = vec![
            center + rot(egui::vec2(half_w * 0.12, eye_y)),
            center + rot(egui::vec2(half_w * 0.32, eye_y)),
            center + rot(egui::vec2(half_w * 0.22, eye_y - eye_size)),
        ];
        painter.add(egui::epaint::PathShape::convex_polygon(
            right_eye,
            eye_color,
            Stroke::NONE,
        ));

        let mouth_y = half_h * 0.32;
        let mouth_pts = [
            center + rot(egui::vec2(-half_w * 0.30, mouth_y)),
            center + rot(egui::vec2(-half_w * 0.10, mouth_y + eye_size * 0.6)),
            center + rot(egui::vec2(half_w * 0.10, mouth_y + eye_size * 0.6)),
            center + rot(egui::vec2(half_w * 0.30, mouth_y)),
        ];
        for w in mouth_pts.windows(2) {
            painter.line_segment([w[0], w[1]], Stroke::new(eye_size * 0.9, eye_color));
        }
    }
}

pub fn draw_logo_mark(painter: &egui::Painter, rect: egui::Rect) {
    let theme = crate::ui::theme::current_theme(painter.ctx());
    if let Some(tex) = theme_emblem_texture(painter.ctx(), theme) {
        painter.image(
            tex.id(),
            rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        return;
    }
    let p = crate::ui::theme::palette(painter.ctx());
    let bg = if p.is_light {
        p.elevated2
    } else {
        Color32::from_rgb(9, 26, 38)
    };
    painter.rect_filled(rect, CornerRadius::same(7), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(7),
        Stroke::new(1.2_f32, p.accent.gamma_multiply(0.75)),
        egui::StrokeKind::Inside,
    );
    let x0 = rect.left() + rect.width() * 0.18;
    let x1 = rect.right() - rect.width() * 0.18;
    let yt = rect.top() + rect.height() * 0.30;
    let yb = rect.bottom() - rect.height() * 0.22;
    let cx = (x0 + x1) * 0.5;
    let valley = rect.top() + rect.height() * 0.56;
    painter.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(x0, yb),
            egui::pos2(x0, yt),
            egui::pos2(x0 + (x1 - x0) * 0.25, valley - rect.height() * 0.06),
            egui::pos2(cx, valley + rect.height() * 0.04),
            egui::pos2(cx, yb),
        ],
        p.accent_hover,
        Stroke::NONE,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(x1, yb),
            egui::pos2(x1, yt),
            egui::pos2(x1 - (x1 - x0) * 0.25, valley - rect.height() * 0.06),
            egui::pos2(cx, valley + rect.height() * 0.04),
            egui::pos2(cx, yb),
        ],
        p.accent,
        Stroke::NONE,
    ));
    let _ = p;
}

pub fn draw_aurora_scene(painter: &egui::Painter, rect: egui::Rect, with_cabin: bool) {
    if rect.width() < 80.0 || rect.height() < 50.0 {
        return;
    }
    let sky_top = Color32::from_rgb(5, 12, 30);
    let sky_mid = Color32::from_rgb(10, 32, 58);
    let sky_low = Color32::from_rgb(16, 58, 84);
    let strips = 56;
    for i in 0..strips {
        let t = i as f32 / (strips - 1) as f32;
        let color = if t < 0.55 {
            sky_top.lerp_to_gamma(sky_mid, t / 0.55)
        } else {
            sky_mid.lerp_to_gamma(sky_low, (t - 0.55) / 0.45)
        };
        let y0 = rect.top() + rect.height() * t;
        let y1 = rect.top() + rect.height() * ((i + 1) as f32 / strips as f32) + 1.0;
        painter.rect_filled(
            egui::Rect::from_min_max(egui::pos2(rect.left(), y0), egui::pos2(rect.right(), y1)),
            0,
            color,
        );
    }
    for band in 0..3_u32 {
        let mut prev: Option<egui::Pos2> = None;
        let base_y = rect.top() + rect.height() * (0.16 + band as f32 * 0.10);
        let mut x = rect.left();
        while x <= rect.right() {
            let frac = (x - rect.left()) / rect.width().max(1.0);
            let pos = egui::pos2(
                x,
                base_y
                    + (frac * 8.0 + band as f32 * 1.9).sin() * rect.height() * 0.045
                    + (frac * 23.0 + band as f32).sin() * rect.height() * 0.012,
            );
            if let Some(prev_pos) = prev {
                for (offset, width, alpha) in [(0.0_f32, 6.0_f32, 30_u8), (5.0, 3.0, 52)] {
                    let shifted = |p: egui::Pos2| egui::pos2(p.x, p.y + offset);
                    painter.line_segment(
                        [shifted(prev_pos), shifted(pos)],
                        Stroke::new(
                            width * (rect.height() / 300.0).clamp(0.4, 1.2),
                            Color32::from_rgba_unmultiplied(74, 222, 190, alpha - (band as u8) * 8),
                        ),
                    );
                }
            }
            prev = Some(pos);
            x += 6.0;
        }
    }
    for i in 0..46_u32 {
        let fx = banner_rand(4242, i * 3 + 1);
        let fy = banner_rand(4242, i * 3 + 2);
        painter.circle_filled(
            egui::pos2(
                rect.left() + fx * rect.width(),
                rect.top() + fy * rect.height() * 0.5,
            ),
            1.0 + banner_rand(4242, i * 3 + 3) * 1.3,
            Color32::from_rgba_unmultiplied(255, 255, 255, 150),
        );
    }
    let moon = egui::pos2(
        rect.right() - rect.width() * 0.16,
        rect.top() + rect.height() * 0.22,
    );
    let moon_r = (rect.height() * 0.11).clamp(7.0, 26.0);
    painter.circle_filled(
        moon,
        moon_r * 1.9,
        Color32::from_rgba_unmultiplied(226, 240, 255, 12),
    );
    painter.circle_filled(
        moon,
        moon_r * 1.4,
        Color32::from_rgba_unmultiplied(226, 240, 255, 20),
    );
    painter.circle_filled(moon, moon_r, Color32::from_rgb(232, 242, 252));
    painter.circle_filled(
        moon + egui::vec2(-moon_r * 0.3, moon_r * 0.2),
        moon_r * 0.22,
        Color32::from_rgba_unmultiplied(190, 208, 226, 160),
    );

    let horizon = rect.bottom();
    let mut ridge: Vec<egui::Pos2> = Vec::new();
    let steps = 16;
    for step in 0..=steps {
        let frac = step as f32 / steps as f32;
        let y = rect.top()
            + rect.height() * 0.62
            + (banner_rand(777, step * 5) - 0.5) * rect.height() * 0.14
            + (frac * 12.0).sin() * rect.height() * 0.035;
        ridge.push(egui::pos2(rect.left() + rect.width() * frac, y));
    }
    fill_heightfield(painter, &ridge, horizon, Color32::from_rgb(14, 36, 58));

    let ground_y = rect.top() + rect.height() * 0.82;
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(rect.left(), ground_y),
            egui::pos2(rect.right(), horizon),
        ),
        0,
        Color32::from_rgb(196, 216, 228),
    );
    for i in 0..34_u32 {
        let fx = banner_rand(99, i * 2 + 1);
        let fy = banner_rand(99, i * 2 + 2);
        painter.circle_filled(
            egui::pos2(
                rect.left() + fx * rect.width(),
                ground_y + fy * (horizon - ground_y),
            ),
            1.3,
            Color32::from_rgba_unmultiplied(255, 255, 255, 150),
        );
    }

    let mut x = rect.left() + rect.width() * 0.03;
    let mut idx = 0_u32;
    while x < rect.right() - 8.0 {
        let h = rect.height() * (0.26 + banner_rand(31, idx * 4) * 0.16);
        let w = h * 0.55;
        draw_pine_tree(
            painter,
            egui::pos2(x, horizon - rect.height() * 0.04),
            h,
            w,
            Color32::from_rgb(10, 42, 38),
        );
        x += w * 1.35 + 6.0;
        idx += 1;
    }

    if with_cabin {
        let cw = rect.width() * 0.16;
        let ch = rect.height() * 0.20;
        let cx0 = rect.left() + rect.width() * 0.62;
        let cy0 = horizon - ch;
        painter.rect_filled(
            egui::Rect::from_min_size(egui::pos2(cx0, cy0), egui::vec2(cw, ch)),
            2,
            Color32::from_rgb(52, 32, 22),
        );
        painter.add(egui::Shape::convex_polygon(
            vec![
                egui::pos2(cx0 - cw * 0.14, cy0 + 2.0),
                egui::pos2(cx0 + cw * 0.5, cy0 - ch * 0.52),
                egui::pos2(cx0 + cw * 1.14, cy0 + 2.0),
            ],
            Color32::from_rgb(238, 246, 252),
            Stroke::NONE,
        ));
        for (wx, wy) in [(0.18_f32, 0.32_f32), (0.62, 0.32), (0.40, 0.62)] {
            painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(cx0 + cw * wx, cy0 + ch * wy),
                    egui::vec2(cw * 0.16, ch * 0.22),
                ),
                1,
                Color32::from_rgb(255, 196, 96),
            );
        }
        painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(cx0 + cw * 0.42, cy0 + ch * 0.55),
                egui::vec2(cw * 0.16, ch * 0.45),
            ),
            1,
            Color32::from_rgb(30, 20, 14),
        );
    }
}

pub const AURORA_ONBOARDING_BYTES: &[u8] =
    include_bytes!("../../assets/backgrounds/aurora-onboarding.jpg");
pub const AURORA_HERO_BYTES: &[u8] = include_bytes!("../../assets/backgrounds/aurora-hero.jpg");
pub const THEME_EMBLEM_BYTES: [(&str, &[u8]); 14] = [
    (
        "theme-emblem-aether",
        include_bytes!("../../assets/brand/themes/app/aether.png"),
    ),
    (
        "theme-emblem-monochrome",
        include_bytes!("../../assets/brand/themes/app/monochrome.png"),
    ),
    (
        "theme-emblem-obsidian",
        include_bytes!("../../assets/brand/themes/app/obsidian.png"),
    ),
    (
        "theme-emblem-gloss",
        include_bytes!("../../assets/brand/themes/app/gloss.png"),
    ),
    (
        "theme-emblem-aurora",
        include_bytes!("../../assets/brand/themes/app/aurora.png"),
    ),
    (
        "theme-emblem-emerald",
        include_bytes!("../../assets/brand/themes/app/emerald.png"),
    ),
    (
        "theme-emblem-nord",
        include_bytes!("../../assets/brand/themes/app/nord.png"),
    ),
    (
        "theme-emblem-crimson",
        include_bytes!("../../assets/brand/themes/app/crimson.png"),
    ),
    (
        "theme-emblem-halloween",
        include_bytes!("../../assets/brand/themes/app/halloween.png"),
    ),
    (
        "theme-emblem-christmas",
        include_bytes!("../../assets/brand/themes/app/christmas.png"),
    ),
    (
        "theme-emblem-softpink",
        include_bytes!("../../assets/brand/themes/app/softpink.png"),
    ),
    (
        "theme-emblem-softbrown",
        include_bytes!("../../assets/brand/themes/app/softbrown.png"),
    ),
    (
        "theme-emblem-paperlight",
        include_bytes!("../../assets/brand/themes/app/paperlight.png"),
    ),
    (
        "theme-emblem-frostlight",
        include_bytes!("../../assets/brand/themes/app/frostlight.png"),
    ),
];
pub const BANNER_PINE_BYTES: &[u8] = include_bytes!("../../assets/banners/pine.jpg");
pub const BANNER_AURORA_BYTES: &[u8] = include_bytes!("../../assets/banners/aurora.jpg");
pub const BANNER_EMBER_BYTES: &[u8] = include_bytes!("../../assets/banners/ember.jpg");
pub const BANNER_DEEPSEA_BYTES: &[u8] = include_bytes!("../../assets/banners/deepsea.jpg");
pub const BANNER_SAKURA_BYTES: &[u8] = include_bytes!("../../assets/banners/sakura.jpg");
pub const BANNER_GOLDNIGHT_BYTES: &[u8] = include_bytes!("../../assets/banners/goldnight.jpg");

pub fn theme_emblem_texture(
    ctx: &egui::Context,
    theme: crate::config::ThemeKind,
) -> Option<egui::TextureHandle> {
    let index = crate::config::ThemeKind::all()
        .iter()
        .position(|candidate| *candidate == theme)?;
    let (name, bytes) = THEME_EMBLEM_BYTES[index];
    let active_id = egui::Id::new("active-theme-emblem-name");
    let prev = ctx.data(|data| data.get_temp::<&'static str>(active_id));
    if prev != Some(name) {
        ctx.data_mut(|data| {
            for &(candidate_name, _) in &THEME_EMBLEM_BYTES {
                if candidate_name != name {
                    data.remove::<egui::TextureHandle>(egui::Id::new(candidate_name));
                }
            }
            data.insert_temp(active_id, name);
        });
    }
    aurora_texture_capped(ctx, name, bytes, 96)
}

pub fn theme_emblem_preview(
    ctx: &egui::Context,
    theme: crate::config::ThemeKind,
) -> Option<(egui::TextureHandle, egui::Rect)> {
    let index = crate::config::ThemeKind::all()
        .iter()
        .position(|candidate| *candidate == theme)?;
    let atlas_id = egui::Id::new("theme-emblem-atlas");
    let tex =
        if let Some(existing) = ctx.data(|data| data.get_temp::<egui::TextureHandle>(atlas_id)) {
            existing
        } else {
            const TILE: usize = 64;
            const COLS: usize = 4;
            const ATLAS_W: usize = TILE * COLS;
            const ATLAS_H: usize = TILE * COLS;
            let mut pixels = vec![0u8; ATLAS_W * ATLAS_H * 4];
            for (idx, &(_, bytes)) in THEME_EMBLEM_BYTES.iter().enumerate() {
                let Ok(img) = image::load_from_memory(bytes) else {
                    continue;
                };
                let resized = img
                    .resize_exact(
                        (TILE - 2) as u32,
                        (TILE - 2) as u32,
                        image::imageops::FilterType::Triangle,
                    )
                    .to_rgba8();
                let col = idx % COLS;
                let row = idx / COLS;
                let base_x = col * TILE + 1;
                let base_y = row * TILE + 1;
                let src_raw = resized.as_raw();
                let row_bytes = (TILE - 2) * 4;
                for y in 0..(TILE - 2) {
                    let src_start = y * row_bytes;
                    let dst_start = ((base_y + y) * ATLAS_W + base_x) * 4;
                    pixels[dst_start..dst_start + row_bytes]
                        .copy_from_slice(&src_raw[src_start..src_start + row_bytes]);
                }
            }
            let cimg = egui::ColorImage::from_rgba_unmultiplied([ATLAS_W, ATLAS_H], &pixels);
            let handle = ctx.load_texture("theme-emblem-atlas", cimg, egui::TextureOptions::LINEAR);
            ctx.data_mut(|data| data.insert_temp(atlas_id, handle.clone()));
            handle
        };
    let col = (index % 4) as f32;
    let row = (index / 4) as f32;
    let u0 = (col * 64.0 + 1.0) / 256.0;
    let v0 = (row * 64.0 + 1.0) / 256.0;
    let u1 = (col * 64.0 + 63.0) / 256.0;
    let v1 = (row * 64.0 + 63.0) / 256.0;
    Some((
        tex,
        egui::Rect::from_min_max(egui::pos2(u0, v0), egui::pos2(u1, v1)),
    ))
}

pub fn release_theme_emblem_atlas(ctx: &egui::Context) {
    ctx.data_mut(|data| {
        data.remove::<egui::TextureHandle>(egui::Id::new("theme-emblem-atlas"));
    });
}

pub fn release_inactive_surface_textures(ctx: &egui::Context, keep_hero: bool, keep_banners: bool) {
    if keep_hero && keep_banners {
        return;
    }
    ctx.data_mut(|data| {
        if !keep_hero {
            data.remove::<egui::TextureHandle>(egui::Id::new("aurora-hero"));
        }
        if !keep_banners {
            for name in [
                "banner-pine",
                "banner-aurora",
                "banner-ember",
                "banner-deepsea",
                "banner-sakura",
                "banner-goldnight",
            ] {
                data.remove::<egui::TextureHandle>(egui::Id::new(name));
            }
        }
    });
}

pub fn aurora_texture(
    ctx: &egui::Context,
    name: &'static str,
    bytes: &'static [u8],
) -> Option<egui::TextureHandle> {
    aurora_texture_capped(ctx, name, bytes, 1280)
}

pub fn aurora_texture_capped(
    ctx: &egui::Context,
    name: &'static str,
    bytes: &'static [u8],
    max_dim: u32,
) -> Option<egui::TextureHandle> {
    let id = egui::Id::new(name);
    if let Some(tex) = ctx.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
        return Some(tex);
    }
    let img = image::load_from_memory(bytes).ok()?;
    let thumb = img.thumbnail(max_dim, max_dim);
    let rgba = thumb.to_rgba8();
    let (width, height) = rgba.dimensions();
    let cimg = egui::ColorImage::from_rgba_unmultiplied([width as usize, height as usize], &rgba);
    let tex = ctx.load_texture(name, cimg, egui::TextureOptions::LINEAR);
    ctx.data_mut(|data| data.insert_temp(id, tex.clone()));
    Some(tex)
}

pub fn draw_cover_image(painter: &egui::Painter, rect: egui::Rect, tex: &egui::TextureHandle) {
    draw_cover_image_shifted(painter, rect, tex, 0.5, 0.5);
}

pub fn cover_uv(
    tex: &egui::TextureHandle,
    rect: egui::Rect,
    shift_x: f32,
    shift_y: f32,
) -> egui::Rect {
    let tex_size = tex.size();
    let tex_aspect = tex_size[0].max(1) as f32 / tex_size[1].max(1) as f32;
    let rect_aspect = rect.width() / rect.height().max(1.0);
    if rect_aspect > tex_aspect {
        let visible_h = tex_aspect / rect_aspect;
        let top = (1.0 - visible_h) * shift_y.clamp(0.0, 1.0);
        egui::Rect::from_min_max(egui::pos2(0.0, top), egui::pos2(1.0, top + visible_h))
    } else {
        let visible_w = rect_aspect / tex_aspect;
        let left = (1.0 - visible_w) * shift_x.clamp(0.0, 1.0);
        egui::Rect::from_min_max(egui::pos2(left, 0.0), egui::pos2(left + visible_w, 1.0))
    }
}

pub fn draw_cover_image_shifted(
    painter: &egui::Painter,
    rect: egui::Rect,
    tex: &egui::TextureHandle,
    shift_x: f32,
    shift_y: f32,
) {
    let uv = cover_uv(tex, rect, shift_x, shift_y);
    painter.image(tex.id(), rect, uv, Color32::WHITE);
}

pub fn draw_rounded_cover_image(
    painter: &egui::Painter,
    rect: egui::Rect,
    tex: &egui::TextureHandle,
    shift_x: f32,
    shift_y: f32,
    corner: CornerRadius,
) {
    let uv = cover_uv(tex, rect, shift_x, shift_y);
    let shape =
        egui::epaint::RectShape::filled(rect, corner, Color32::WHITE).with_texture(tex.id(), uv);
    painter.add(shape);
}

pub fn draw_feathered_image(
    painter: &egui::Painter,
    rect: egui::Rect,
    tex: &egui::TextureHandle,
    shift_x: f32,
    shift_y: f32,
    alpha: impl Fn(f32, f32) -> f32,
) {
    let (cols, rows) = (28_usize, 14_usize);
    if rect.width() < 2.0 || rect.height() < 2.0 {
        return;
    }
    let uv = cover_uv(tex, rect, shift_x, shift_y);
    let mut mesh = egui::Mesh::with_texture(tex.id());
    for iy in 0..=rows {
        let v = iy as f32 / rows as f32;
        for ix in 0..=cols {
            let u = ix as f32 / cols as f32;
            let a = (alpha(u, v).clamp(0.0, 1.0) * 255.0).round() as u8;
            let pos = egui::pos2(
                rect.left() + rect.width() * u,
                rect.top() + rect.height() * v,
            );
            let tex_uv = egui::pos2(uv.left() + uv.width() * u, uv.top() + uv.height() * v);
            mesh.vertices.push(egui::epaint::Vertex {
                pos,
                uv: tex_uv,
                color: Color32::from_white_alpha(a),
            });
        }
    }
    let stride = cols + 1;
    for iy in 0..rows {
        for ix in 0..cols {
            let i0 = (iy * stride + ix) as u32;
            let i1 = i0 + 1;
            let i2 = i0 + stride as u32;
            let i3 = i2 + 1;
            mesh.indices.extend_from_slice(&[i0, i1, i2, i1, i3, i2]);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

pub fn draw_snowfall(painter: &egui::Painter, rect: egui::Rect, ctx: &egui::Context) {
    if rect.width() < 200.0 || rect.height() < 160.0 {
        return;
    }
    if !ctx.input(|i| i.focused) {
        return;
    }
    let t = ctx.input(|i| i.time) as f32;
    ctx.request_repaint_after(std::time::Duration::from_millis(120));
    let color = Color32::from_rgba_unmultiplied(255, 255, 255, 110);
    for i in 0..70_u32 {
        let seed = (i.wrapping_mul(2654435761)) % 10000;
        let fx = seed as f32 / 10000.0;
        let fy = ((seed.wrapping_mul(40503) % 10000) as f32) / 10000.0;
        let speed = 14.0 + (seed % 28) as f32;
        let mut y = fy * rect.height() + t * speed;
        y %= rect.height();
        let sway = ((t * 0.7) + i as f32).sin() * 6.0;
        let x = (fx * rect.width() + sway).rem_euclid(rect.width());
        let radius = 1.0 + ((seed % 3) as f32) * 0.55;
        painter.circle_filled(egui::pos2(rect.left() + x, rect.top() + y), radius, color);
    }
}

pub fn draw_halloween_shell_artwork(painter: &egui::Painter, rect: egui::Rect) {
    if rect.width() < 300.0 || rect.height() < 200.0 {
        return;
    }
    let anchor_x = rect.right() + 8.0;
    let anchor_y = rect.top() - 26.0;

    let mountain_pts = vec![
        egui::pos2(anchor_x - 440.0, anchor_y + 92.0),
        egui::pos2(anchor_x - 360.0, anchor_y + 66.0),
        egui::pos2(anchor_x - 290.0, anchor_y + 56.0),
        egui::pos2(anchor_x - 230.0, anchor_y + 64.0),
        egui::pos2(anchor_x - 170.0, anchor_y + 58.0),
        egui::pos2(anchor_x - 110.0, anchor_y + 74.0),
        egui::pos2(anchor_x - 110.0, anchor_y + 110.0),
        egui::pos2(anchor_x - 440.0, anchor_y + 110.0),
    ];
    painter.add(egui::epaint::PathShape::convex_polygon(
        mountain_pts,
        Color32::from_rgb(20, 15, 24),
        Stroke::NONE,
    ));

    let mountain_trees: &[(f32, f32, f32, f32)] = &[
        (-380.0, 72.0, 16.0, 7.5),
        (-350.0, 68.0, 18.0, 8.0),
        (-320.0, 62.0, 20.0, 8.5),
        (-290.0, 58.0, 22.0, 9.0),
        (-265.0, 61.0, 19.0, 8.0),
        (-240.0, 63.0, 21.0, 9.0),
        (-215.0, 64.0, 18.0, 8.0),
        (-190.0, 62.0, 20.0, 8.5),
        (-165.0, 64.0, 17.0, 7.5),
    ];
    for &(dx, dy, h, w) in mountain_trees {
        draw_pine_tree(
            painter,
            egui::pos2(anchor_x + dx, anchor_y + dy),
            h,
            w,
            Color32::from_rgb(16, 12, 18),
        );
    }

    let moon_center = egui::pos2(anchor_x - 105.0, anchor_y + 36.0);
    painter.circle_filled(moon_center, 21.0, Color32::from_rgb(224, 106, 26));

    painter.circle_filled(
        moon_center + egui::vec2(-6.5, -3.5),
        4.5,
        Color32::from_rgba_unmultiplied(190, 82, 18, 85),
    );
    painter.circle_filled(
        moon_center + egui::vec2(-2.0, 5.5),
        5.5,
        Color32::from_rgba_unmultiplied(190, 82, 18, 75),
    );
    painter.circle_filled(
        moon_center + egui::vec2(6.5, -4.5),
        3.5,
        Color32::from_rgba_unmultiplied(190, 82, 18, 80),
    );

    let hill_pts = vec![
        egui::pos2(anchor_x - 260.0, anchor_y + 98.0),
        egui::pos2(anchor_x - 190.0, anchor_y + 90.0),
        egui::pos2(anchor_x - 120.0, anchor_y + 82.0),
        egui::pos2(anchor_x - 45.0, anchor_y + 78.0),
        egui::pos2(anchor_x, anchor_y + 84.0),
        egui::pos2(anchor_x, anchor_y + 150.0),
        egui::pos2(anchor_x - 260.0, anchor_y + 150.0),
    ];
    painter.add(egui::epaint::PathShape::convex_polygon(
        hill_pts,
        Color32::from_rgb(12, 10, 14),
        Stroke::NONE,
    ));

    let hill_trees: &[(f32, f32, f32, f32)] = &[
        (-240.0, 94.0, 18.0, 8.0),
        (-215.0, 90.0, 21.0, 9.0),
        (-190.0, 87.0, 19.0, 8.5),
        (-165.0, 84.0, 23.0, 9.5),
        (-140.0, 81.0, 20.0, 8.5),
    ];
    for &(dx, dy, h, w) in hill_trees {
        draw_pine_tree(
            painter,
            egui::pos2(anchor_x + dx, anchor_y + dy),
            h,
            w,
            Color32::from_rgb(14, 11, 16),
        );
    }

    let castle_color = Color32::from_rgb(9, 7, 11);
    let window_color = Color32::from_rgb(255, 155, 30);

    let tower_center_x = anchor_x - 52.0;
    let tower_base_y = anchor_y + 78.0;
    let tower_roof_base_y = anchor_y + 32.0;
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(tower_center_x - 10.0, tower_roof_base_y),
            egui::pos2(tower_center_x + 10.0, tower_base_y),
        ),
        CornerRadius::ZERO,
        castle_color,
    );
    let spire_pts = vec![
        egui::pos2(tower_center_x - 11.5, tower_roof_base_y),
        egui::pos2(tower_center_x + 11.5, tower_roof_base_y),
        egui::pos2(tower_center_x, anchor_y + 8.0),
    ];
    painter.add(egui::epaint::PathShape::convex_polygon(
        spire_pts,
        castle_color,
        Stroke::NONE,
    ));
    painter.line_segment(
        [
            egui::pos2(tower_center_x, anchor_y + 8.0),
            egui::pos2(tower_center_x, anchor_y + 2.0),
        ],
        Stroke::new(1.0_f32, castle_color),
    );
    painter.line_segment(
        [
            egui::pos2(tower_center_x - 2.5, anchor_y + 5.0),
            egui::pos2(tower_center_x + 2.5, anchor_y + 5.0),
        ],
        Stroke::new(1.0_f32, castle_color),
    );

    let win1_center = egui::pos2(tower_center_x, anchor_y + 42.0);
    let win1_rect = egui::Rect::from_center_size(win1_center, egui::vec2(4.8, 7.5));
    painter.rect_filled(win1_rect, CornerRadius::same(1), window_color);
    painter.line_segment(
        [
            egui::pos2(win1_rect.left(), win1_rect.center().y),
            egui::pos2(win1_rect.right(), win1_rect.center().y),
        ],
        Stroke::new(0.8_f32, castle_color),
    );
    painter.line_segment(
        [
            egui::pos2(win1_rect.center().x, win1_rect.top()),
            egui::pos2(win1_rect.center().x, win1_rect.bottom()),
        ],
        Stroke::new(0.8_f32, castle_color),
    );

    let win2_center = egui::pos2(tower_center_x, anchor_y + 58.0);
    let win2_rect = egui::Rect::from_center_size(win2_center, egui::vec2(4.5, 6.5));
    painter.rect_filled(win2_rect, CornerRadius::same(1), window_color);

    let left_tower_x = anchor_x - 76.0;
    let left_roof_base_y = anchor_y + 42.0;
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(left_tower_x - 8.0, left_roof_base_y),
            egui::pos2(left_tower_x + 8.0, tower_base_y),
        ),
        CornerRadius::ZERO,
        castle_color,
    );
    let left_spire = vec![
        egui::pos2(left_tower_x - 9.5, left_roof_base_y),
        egui::pos2(left_tower_x + 9.5, left_roof_base_y),
        egui::pos2(left_tower_x, anchor_y + 18.0),
    ];
    painter.add(egui::epaint::PathShape::convex_polygon(
        left_spire,
        castle_color,
        Stroke::NONE,
    ));
    painter.line_segment(
        [
            egui::pos2(left_tower_x, anchor_y + 18.0),
            egui::pos2(left_tower_x, anchor_y + 12.0),
        ],
        Stroke::new(1.0_f32, castle_color),
    );
    let win_left_center = egui::pos2(left_tower_x, anchor_y + 50.0);
    painter.rect_filled(
        egui::Rect::from_center_size(win_left_center, egui::vec2(4.0, 6.5)),
        CornerRadius::same(1),
        window_color,
    );

    let far_left_x = anchor_x - 95.0;
    let far_left_roof_y = anchor_y + 52.0;
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(far_left_x - 6.0, far_left_roof_y),
            egui::pos2(far_left_x + 6.0, tower_base_y),
        ),
        CornerRadius::ZERO,
        castle_color,
    );
    let far_left_spire = vec![
        egui::pos2(far_left_x - 7.5, far_left_roof_y),
        egui::pos2(far_left_x + 7.5, far_left_roof_y),
        egui::pos2(far_left_x, anchor_y + 32.0),
    ];
    painter.add(egui::epaint::PathShape::convex_polygon(
        far_left_spire,
        castle_color,
        Stroke::NONE,
    ));

    let wall_y = anchor_y + 56.0;
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(left_tower_x + 8.0, wall_y),
            egui::pos2(tower_center_x - 10.0, tower_base_y),
        ),
        CornerRadius::ZERO,
        castle_color,
    );
    for cx in [left_tower_x + 10.0, left_tower_x + 15.0] {
        painter.rect_filled(
            egui::Rect::from_min_size(egui::pos2(cx, wall_y - 3.0), egui::vec2(2.5, 3.0)),
            CornerRadius::ZERO,
            castle_color,
        );
    }

    let right_wing_x = anchor_x - 34.0;
    let right_wall_y = anchor_y + 58.0;
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(tower_center_x + 10.0, right_wall_y),
            egui::pos2(right_wing_x + 6.0, tower_base_y),
        ),
        CornerRadius::ZERO,
        castle_color,
    );
    for cx in [tower_center_x + 12.0, tower_center_x + 17.0] {
        painter.rect_filled(
            egui::Rect::from_min_size(egui::pos2(cx, right_wall_y - 3.0), egui::vec2(2.5, 3.0)),
            CornerRadius::ZERO,
            castle_color,
        );
    }
    let win_right_center = egui::pos2(right_wing_x, anchor_y + 66.0);
    painter.rect_filled(
        egui::Rect::from_center_size(win_right_center, egui::vec2(3.5, 5.5)),
        CornerRadius::same(1),
        window_color,
    );

    draw_dead_tree(
        painter,
        egui::pos2(anchor_x - 20.0, anchor_y + 78.0),
        54.0,
        castle_color,
    );

    let bat_color = Color32::from_rgb(16, 12, 18);
    draw_bat_scaled(
        painter,
        egui::pos2(anchor_x - 148.0, anchor_y + 26.0),
        0.72,
        bat_color,
    );
    draw_bat_scaled(
        painter,
        egui::pos2(anchor_x - 124.0, anchor_y + 44.0),
        0.52,
        bat_color,
    );
    draw_bat_scaled(
        painter,
        egui::pos2(anchor_x - 180.0, anchor_y + 36.0),
        0.42,
        bat_color,
    );
    draw_bat_scaled(
        painter,
        egui::pos2(anchor_x - 245.0, anchor_y + 50.0),
        0.36,
        bat_color,
    );
}

pub fn draw_halloween_sidebar_artwork(painter: &egui::Painter, rect: egui::Rect) {
    if rect.height() < 240.0 {
        return;
    }
    let bot = rect.bottom();
    let left = rect.left();
    let right = rect.right();
    let w = rect.width();

    let back_tree_color = Color32::from_rgb(18, 14, 22);
    let back_trees: &[(f32, f32, f32, f32)] = &[
        (0.88, 130.0, 180.0, 32.0),
        (0.72, 110.0, 150.0, 28.0),
        (0.50, 100.0, 120.0, 24.0),
        (0.30, 95.0, 100.0, 22.0),
        (0.12, 90.0, 80.0, 18.0),
    ];
    for &(fx, dy, h, tw) in back_trees {
        draw_pine_tree(
            painter,
            egui::pos2(left + w * fx, bot - dy),
            h,
            tw,
            back_tree_color,
        );
    }

    let mist_color1 = Color32::from_rgba_unmultiplied(42, 26, 44, 28);
    painter.rect_filled(
        egui::Rect::from_min_max(egui::pos2(left, bot - 110.0), egui::pos2(right, bot - 86.0)),
        CornerRadius::same(6),
        mist_color1,
    );

    let house_color = Color32::from_rgb(10, 8, 12);
    let roof_color = Color32::from_rgb(8, 6, 10);
    let house_center_x = right - 44.0;
    let house_base_y = bot - 98.0;
    let house_roof_y = bot - 128.0;
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(house_center_x - 22.0, house_roof_y),
            egui::pos2(house_center_x + 22.0, house_base_y),
        ),
        CornerRadius::ZERO,
        house_color,
    );
    let roof_pts = vec![
        egui::pos2(house_center_x - 26.0, house_roof_y),
        egui::pos2(house_center_x + 26.0, house_roof_y),
        egui::pos2(house_center_x, bot - 158.0),
    ];
    painter.add(egui::epaint::PathShape::convex_polygon(
        roof_pts,
        roof_color,
        Stroke::NONE,
    ));
    painter.rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(house_center_x + 12.0, bot - 154.0),
            egui::vec2(4.0, 10.0),
        ),
        CornerRadius::ZERO,
        roof_color,
    );
    painter.line_segment(
        [
            egui::pos2(house_center_x, bot - 158.0),
            egui::pos2(house_center_x, bot - 164.0),
        ],
        Stroke::new(1.0_f32, roof_color),
    );

    let win_fill = Color32::from_rgb(255, 150, 30);

    let win_upper_center = egui::pos2(house_center_x + 13.0, bot - 132.0);
    let win_upper = egui::Rect::from_center_size(win_upper_center, egui::vec2(6.0, 10.0));
    painter.rect_filled(win_upper, CornerRadius::same(1), win_fill);
    painter.line_segment(
        [
            egui::pos2(win_upper.left(), win_upper.center().y),
            egui::pos2(win_upper.right(), win_upper.center().y),
        ],
        Stroke::new(0.8_f32, house_color),
    );
    painter.line_segment(
        [
            egui::pos2(win_upper.center().x, win_upper.top()),
            egui::pos2(win_upper.center().x, win_upper.bottom()),
        ],
        Stroke::new(0.8_f32, house_color),
    );

    let win_lower_center = egui::pos2(house_center_x - 12.0, bot - 110.0);
    let win_lower = egui::Rect::from_center_size(win_lower_center, egui::vec2(7.0, 11.0));
    painter.rect_filled(win_lower, CornerRadius::same(1), win_fill);
    painter.line_segment(
        [
            egui::pos2(win_lower.left(), win_lower.center().y),
            egui::pos2(win_lower.right(), win_lower.center().y),
        ],
        Stroke::new(0.8_f32, house_color),
    );
    painter.line_segment(
        [
            egui::pos2(win_lower.center().x, win_lower.top()),
            egui::pos2(win_lower.center().x, win_lower.bottom()),
        ],
        Stroke::new(0.8_f32, house_color),
    );

    let front_tree_color = Color32::from_rgb(13, 10, 15);
    let front_trees: &[(f32, f32, f32, f32)] = &[
        (0.92, 94.0, 160.0, 30.0),
        (0.66, 94.0, 130.0, 24.0),
        (0.44, 94.0, 95.0, 20.0),
        (0.24, 94.0, 72.0, 17.0),
        (0.08, 94.0, 52.0, 15.0),
    ];
    for &(fx, dy, h, tw) in front_trees {
        draw_pine_tree(
            painter,
            egui::pos2(left + w * fx, bot - dy),
            h,
            tw,
            front_tree_color,
        );
    }

    let bat_color = Color32::from_rgb(18, 14, 22);
    draw_bat_scaled(
        painter,
        egui::pos2(left + w * 0.62, bot - 225.0),
        0.55,
        bat_color,
    );
    draw_bat_scaled(
        painter,
        egui::pos2(left + w * 0.44, bot - 270.0),
        0.45,
        bat_color,
    );

    draw_small_pumpkin(
        painter,
        egui::pos2(house_center_x - 16.0, house_base_y + 1.0),
        9.0,
        -0.10,
        true,
    );
    draw_small_pumpkin(
        painter,
        egui::pos2(house_center_x + 15.0, house_base_y + 2.0),
        8.0,
        0.08,
        false,
    );
}

pub fn badge(ui: &mut egui::Ui, text: &str) {
    let p = crate::ui::theme::palette(ui.ctx());
    let corner = CornerRadius::same(metrics::PILL_RADIUS);
    egui::Frame::new()
        .fill(p.elevated2)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(corner)
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(type_scale::CAPTION).color(p.text2));
        });
}

pub fn content_primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    button(ui, text, Tone::Primary)
}

pub fn compact_action_button_with_feedback(
    ui: &mut egui::Ui,
    text: &str,
    busy: bool,
) -> egui::Response {
    if !busy {
        return compact_button(ui, text, Tone::Primary);
    }
    let p = crate::ui::theme::palette(ui.ctx());
    ui.add_enabled(
        false,
        egui::Button::new(RichText::new(text).size(type_scale::BODY))
            .min_size(egui::vec2(160.0, 28.0))
            .fill(p.accent),
    )
    .on_hover_cursor(egui::CursorIcon::Wait)
}

pub fn spinner(ui: &mut egui::Ui, size: f32) {
    let p = crate::ui::theme::palette(ui.ctx());
    let origin = ui.cursor().min;
    let rect = egui::Rect::from_min_size(origin, egui::vec2(size, size));
    let painter = ui.painter_at(rect);
    let center = rect.center();
    let radius = size / 2.0 - 1.2;
    for i in 0..8_u32 {
        let angle = std::f32::consts::FRAC_PI_2 * (i as f32) / 4.0;
        let alpha = 0.15 + 0.85 * ((i as f32) / 8.0).min(1.0);
        let dir = egui::pos2(angle.cos(), angle.sin());
        painter.line_segment(
            [
                center + dir.to_vec2() * (radius - 2.2),
                center + dir.to_vec2() * radius,
            ],
            egui::Stroke::new(1.8_f32, p.accent.gamma_multiply(alpha)),
        );
    }
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(90));
}

pub fn content_secondary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    secondary_button(ui, text)
}

pub fn badge_accent(ui: &mut egui::Ui, text: &str) {
    let p = crate::ui::theme::palette(ui.ctx());
    let corner = CornerRadius::same(metrics::PILL_RADIUS);
    egui::Frame::new()
        .fill(p.elevated2)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(corner)
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text)
                    .size(type_scale::CAPTION)
                    .strong()
                    .color(p.accent),
            );
        });
}

pub fn badge_boost(ui: &mut egui::Ui, text: &str) {
    let p = crate::ui::theme::palette(ui.ctx());
    let corner = CornerRadius::same(metrics::PILL_RADIUS);
    egui::Frame::new()
        .fill(p.elevated2)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(corner)
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text)
                    .size(type_scale::CAPTION)
                    .strong()
                    .color(p.accent),
            );
        });
}

pub fn badge_ok(ui: &mut egui::Ui, text: &str) {
    let p = crate::ui::theme::palette(ui.ctx());
    let corner = CornerRadius::same(metrics::PILL_RADIUS);
    egui::Frame::new()
        .fill(p.elevated2)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(corner)
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text)
                    .size(type_scale::CAPTION)
                    .strong()
                    .color(p.ok),
            );
        });
}

pub fn badge_warning(ui: &mut egui::Ui, text: &str) {
    let p = crate::ui::theme::palette(ui.ctx());
    let corner = CornerRadius::same(metrics::PILL_RADIUS);
    egui::Frame::new()
        .fill(p.warning.gamma_multiply(0.14))
        .stroke(Stroke::new(1.0_f32, p.warning))
        .corner_radius(corner)
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text)
                    .size(type_scale::CAPTION)
                    .color(p.warning),
            );
        });
}

pub fn stat(ui: &mut egui::Ui, label: &str, value: &str) {
    let p = crate::ui::theme::palette(ui.ctx());
    ui.vertical(|ui| {
        ui.label(crate::ui::theme::caption_for(ui.ctx(), label));
        ui.label(
            RichText::new(value)
                .size(type_scale::BODY)
                .strong()
                .color(p.text),
        );
    });
}

pub fn hover_card_frame(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    add: impl FnOnce(&mut egui::Ui),
) -> egui::Response {
    let id = ui.make_persistent_id(id_salt);
    let hovered = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(false));
    let fade = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), hovered, 0.15);
    let p = crate::ui::theme::palette(ui.ctx());
    let fill = p.elevated.lerp_to_gamma(p.elevated2, fade);
    let border_color = if crate::ui::theme::is_studio(ui.ctx()) {
        p.border.lerp_to_gamma(p.accent, fade * 0.28)
    } else {
        card_border(ui.ctx(), p)
    };

    let corner = CornerRadius::same(crate::ui::theme::card_radius(ui.ctx()));
    let margin = crate::ui::theme::card_margin(ui.ctx());
    let frame_resp = egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border_color))
        .corner_radius(corner)
        .inner_margin(egui::Margin::same(margin))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
    gloss_highlight(ui, frame_resp.response.rect);

    let resp = ui.interact(frame_resp.response.rect, id, egui::Sense::hover());
    ui.ctx().data_mut(|d| d.insert_temp(id, resp.hovered()));
    if fade > 0.001 && fade < 0.999 {
        ui.ctx().request_repaint();
    }
    resp
}

pub fn compact_hover_card_frame(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    add: impl FnOnce(&mut egui::Ui),
) -> egui::Response {
    let id = ui.make_persistent_id(id_salt);
    let hovered = ui.ctx().data(|d| d.get_temp::<bool>(id).unwrap_or(false));
    let fade = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), hovered, 0.15);
    let p = crate::ui::theme::palette(ui.ctx());
    let fill = p.elevated.lerp_to_gamma(p.elevated2, fade);
    let border_color = card_border(ui.ctx(), p);

    let corner = CornerRadius::same(crate::ui::theme::card_radius(ui.ctx()));
    let frame_resp = egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border_color))
        .corner_radius(corner)
        .inner_margin(egui::Margin::symmetric(14, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
    gloss_highlight(ui, frame_resp.response.rect);

    let resp = ui.interact(frame_resp.response.rect, id, egui::Sense::hover());
    ui.ctx().data_mut(|d| d.insert_temp(id, resp.hovered()));
    if fade > 0.001 && fade < 0.999 {
        ui.ctx().request_repaint();
    }
    resp
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Primary,
    Accent,
    Secondary,
    Ghost,
    Danger,
}

pub fn button(ui: &mut egui::Ui, text: &str, tone: Tone) -> egui::Response {
    button_sized(ui, text, tone, egui::vec2(0.0, metrics::BUTTON_H))
}

pub fn compact_button(ui: &mut egui::Ui, text: &str, tone: Tone) -> egui::Response {
    button_sized(ui, text, tone, egui::vec2(0.0, 28.0))
}

pub fn compact_secondary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    compact_button(ui, text, Tone::Secondary)
}

pub fn compact_danger_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    compact_button(ui, text, Tone::Danger)
}

pub fn button_with_corner(
    ui: &mut egui::Ui,
    text: &str,
    tone: Tone,
    size: egui::Vec2,
    corner: CornerRadius,
) -> egui::Response {
    let p = crate::ui::theme::palette(ui.ctx());
    let (normal, hover, pressed, foreground, border) = match tone {
        Tone::Primary => (
            p.accent,
            p.accent_hover,
            p.accent.lerp_to_gamma(p.accent_text, 0.14),
            p.accent_text,
            p.accent,
        ),
        Tone::Accent => (
            Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 34),
            Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 66),
            Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 92),
            p.accent,
            Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 135),
        ),
        Tone::Secondary => (
            p.elevated2,
            p.hover,
            p.hover.lerp_to_gamma(p.accent, 0.12),
            p.text,
            p.border,
        ),
        Tone::Ghost => (
            Color32::TRANSPARENT,
            p.elevated2,
            p.elevated2,
            p.text2,
            Color32::TRANSPARENT,
        ),
        Tone::Danger => (
            p.elevated.lerp_to_gamma(p.danger, 0.12),
            p.elevated.lerp_to_gamma(p.danger, 0.24),
            p.elevated.lerp_to_gamma(p.danger, 0.32),
            p.danger,
            p.border.lerp_to_gamma(p.danger, 0.55),
        ),
    };
    ui.scope(|ui| {
        let widgets = &mut ui.style_mut().visuals.widgets;
        for (widget, fill, stroke) in [
            (&mut widgets.inactive, normal, border),
            (
                &mut widgets.hovered,
                hover,
                if border == Color32::TRANSPARENT {
                    p.border
                } else {
                    border.lerp_to_gamma(foreground, 0.30)
                },
            ),
            (&mut widgets.active, pressed, border),
        ] {
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.fg_stroke = Stroke::new(1.0_f32, foreground);
            widget.bg_stroke = Stroke::new(1.0_f32, stroke);
            widget.corner_radius = corner;
            widget.expansion = 0.0;
        }
        let response = ui
            .add(
                egui::Button::new(RichText::new(text).size(type_scale::BODY).color(foreground))
                    .wrap_mode(egui::TextWrapMode::Extend)
                    .min_size(size)
                    .fill(normal)
                    .corner_radius(corner),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        if tone == Tone::Primary {
            primary_gloss(ui.painter(), response.rect);
        }
        response
    })
    .inner
}

pub fn button_sized(ui: &mut egui::Ui, text: &str, tone: Tone, size: egui::Vec2) -> egui::Response {
    button_with_corner(
        ui,
        text,
        tone,
        size,
        CornerRadius::same(crate::ui::theme::control_radius(ui.ctx())),
    )
}

pub fn square_button_sized(
    ui: &mut egui::Ui,
    text: &str,
    tone: Tone,
    size: egui::Vec2,
) -> egui::Response {
    let corner = crate::ui::theme::control_corner(ui.ctx());
    button_with_corner(ui, text, tone, size, corner)
}

pub fn square_button(ui: &mut egui::Ui, text: &str, tone: Tone) -> egui::Response {
    square_button_sized(
        ui,
        text,
        tone,
        egui::vec2(metrics::BUTTON_W, metrics::BUTTON_H),
    )
}

pub fn square_primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    square_button(ui, text, Tone::Primary)
}

pub fn square_action_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    square_button(ui, text, Tone::Secondary)
}

pub fn button_row(
    ui: &mut egui::Ui,
    cancel: &str,
    confirm: &str,
    confirm_tone: Tone,
) -> (egui::Response, egui::Response) {
    let width = ((ui.available_width() - ui.spacing().item_spacing.x) / 2.0).max(96.0);
    let left = button_sized(
        ui,
        cancel,
        Tone::Secondary,
        egui::vec2(width, metrics::BUTTON_H),
    );
    let right = button_sized(
        ui,
        confirm,
        confirm_tone,
        egui::vec2(width, metrics::BUTTON_H),
    );
    (left, right)
}

pub fn primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    button_sized(
        ui,
        text,
        Tone::Primary,
        egui::vec2(metrics::BUTTON_W, metrics::BUTTON_H),
    )
}

pub fn secondary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    button(ui, text, Tone::Secondary)
}

pub fn danger_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    button(ui, text, Tone::Danger)
}

pub fn menu_item_button(ui: &mut egui::Ui, text: &str, danger: bool) -> egui::Response {
    let p = crate::ui::theme::palette(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(196.0, 32.0), egui::Sense::click());
    if resp.is_pointer_button_down_on() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(6), p.elevated2);
    } else if resp.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(6), p.hover);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let color = if danger {
        p.danger
    } else if resp.hovered() {
        p.text
    } else {
        p.text2
    };
    ui.painter().text(
        egui::pos2(rect.left() + 10.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        egui::FontId::proportional(12.5),
        color,
    );
    resp
}

pub fn styled_menu(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let p = crate::ui::theme::palette(ui.ctx());
    egui::Frame::new()
        .fill(p.elevated)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(6))
        .show(ui, |ui| {
            ui.set_min_width(200.0);
            add(ui);
        });
}

pub fn sized_danger_button(ui: &mut egui::Ui, text: &str, width: f32) -> egui::Response {
    button_sized(ui, text, Tone::Danger, egui::vec2(width, metrics::BUTTON_H))
}

pub fn tab_button(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
    button_sized(
        ui,
        label,
        if selected {
            Tone::Primary
        } else {
            Tone::Secondary
        },
        egui::vec2(110.0, 34.0),
    )
}

pub fn pill_tab_button(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
    let p = crate::ui::theme::palette(ui.ctx());
    let corner = CornerRadius::same(if crate::ui::theme::is_studio(ui.ctx()) {
        16
    } else {
        metrics::PILL_RADIUS
    });
    let fill = if selected { p.accent } else { p.elevated2 };
    let text_color = if selected { p.accent_text } else { p.text2 };
    let stroke = if selected {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, p.border)
    };

    ui.scope(|ui| {
        let widgets = &mut ui.style_mut().visuals.widgets;
        widgets.inactive.bg_fill = fill;
        widgets.inactive.weak_bg_fill = fill;
        widgets.inactive.bg_stroke = stroke;
        widgets.inactive.fg_stroke = Stroke::new(1.0_f32, text_color);
        widgets.inactive.corner_radius = corner;

        widgets.hovered.bg_fill = if selected { p.accent_hover } else { p.hover };
        widgets.hovered.weak_bg_fill = widgets.hovered.bg_fill;
        widgets.hovered.bg_stroke = if selected {
            Stroke::NONE
        } else {
            Stroke::new(1.0_f32, p.border.lerp_to_gamma(Color32::WHITE, 0.2))
        };
        widgets.hovered.fg_stroke = Stroke::new(
            1.0_f32,
            if selected {
                p.accent_text
            } else {
                Color32::WHITE
            },
        );
        widgets.hovered.corner_radius = corner;

        widgets.active.bg_fill = fill;
        widgets.active.weak_bg_fill = fill;
        widgets.active.bg_stroke = stroke;
        widgets.active.fg_stroke = Stroke::new(1.0_f32, text_color);
        widgets.active.corner_radius = corner;

        ui.style_mut().spacing.button_padding = egui::vec2(12.0, 5.0);
        let btn_text = if selected {
            RichText::new(label)
                .size(type_scale::CAPTION)
                .strong()
                .color(text_color)
        } else {
            RichText::new(label)
                .size(type_scale::CAPTION)
                .color(text_color)
        };
        ui.add(
            egui::Button::new(btn_text)
                .wrap_mode(egui::TextWrapMode::Extend)
                .fill(fill)
                .stroke(stroke)
                .corner_radius(corner)
                .min_size(egui::vec2(0.0, 26.0)),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
    })
    .inner
}

pub fn sized_action_button(
    ui: &mut egui::Ui,
    label: &str,
    primary: bool,
    width: f32,
) -> egui::Response {
    button_sized(
        ui,
        label,
        if primary {
            Tone::Primary
        } else {
            Tone::Secondary
        },
        egui::vec2(width, metrics::BUTTON_H),
    )
}

pub const AVATAR_CAT_BYTES: &[u8] = include_bytes!("../../assets/avatars/cat.png");
pub const AVATAR_BUNNY_BYTES: &[u8] = include_bytes!("../../assets/avatars/bunny.png");
pub const AVATAR_FOX_BYTES: &[u8] = include_bytes!("../../assets/avatars/fox.png");
pub const AVATAR_OWL_BYTES: &[u8] = include_bytes!("../../assets/avatars/owl.png");
pub const AVATAR_BEAR_BYTES: &[u8] = include_bytes!("../../assets/avatars/bear.png");
pub const AVATAR_PENGUIN_BYTES: &[u8] = include_bytes!("../../assets/avatars/penguin.png");

pub fn species_avatar_texture(ctx: &egui::Context, species: &str) -> Option<egui::TextureHandle> {
    let (name, bytes): (&'static str, &'static [u8]) = match species {
        "cat" => ("avatar-cat", AVATAR_CAT_BYTES),
        "bunny" => ("avatar-bunny", AVATAR_BUNNY_BYTES),
        "fox" => ("avatar-fox", AVATAR_FOX_BYTES),
        "owl" => ("avatar-owl", AVATAR_OWL_BYTES),
        "bear" => ("avatar-bear", AVATAR_BEAR_BYTES),
        "penguin" => ("avatar-penguin", AVATAR_PENGUIN_BYTES),
        _ => return None,
    };
    aurora_texture_capped(ctx, name, bytes, 160)
}

pub fn draw_cute_avatar(
    painter: &egui::Painter,
    rect: egui::Rect,
    username: &str,
    is_microsoft: bool,
) {
    let species = crate::ui::tour::active_companion(username, None).species;
    if let Some(tex) = species_avatar_texture(painter.ctx(), species) {
        painter.image(
            tex.id(),
            rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        if is_microsoft {
            let badge_r = (rect.width().min(rect.height()) * 0.44 * 0.30).clamp(2.5, 7.0);
            let badge_pos = rect.center()
                + egui::vec2(
                    rect.width().min(rect.height()) * 0.44 * 0.65,
                    -rect.width().min(rect.height()) * 0.44 * 0.65,
                );
            painter.circle_filled(badge_pos, badge_r, Color32::from_rgb(255, 204, 0));
            painter.circle_stroke(
                badge_pos,
                badge_r,
                Stroke::new(1.0_f32, Color32::from_rgb(180, 140, 0)),
            );
            painter.text(
                badge_pos,
                egui::Align2::CENTER_CENTER,
                "★",
                egui::FontId::proportional((badge_r * 1.3).max(4.0)),
                Color32::from_rgb(60, 45, 0),
            );
        }
        return;
    }
    let center = rect.center();
    let size = rect.width().min(rect.height());
    let r = size * 0.44;

    let hash = username
        .bytes()
        .fold(0u32, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u32));
    let base_colors = [
        Color32::from_rgb(180, 205, 237),
        Color32::from_rgb(255, 195, 205),
        Color32::from_rgb(200, 230, 201),
        Color32::from_rgb(225, 190, 231),
        Color32::from_rgb(255, 224, 178),
        Color32::from_rgb(178, 235, 242),
    ];
    let bg_color = base_colors[(hash as usize) % base_colors.len()];

    let ear_dx = r * 0.55;
    let ear_dy = r * 0.62;
    let ear_r = r * 0.32;
    painter.circle_filled(center + egui::vec2(-ear_dx, -ear_dy), ear_r, bg_color);
    painter.circle_filled(
        center + egui::vec2(-ear_dx, -ear_dy),
        ear_r * 0.52,
        Color32::from_rgba_unmultiplied(255, 140, 160, 200),
    );
    painter.circle_filled(center + egui::vec2(ear_dx, -ear_dy), ear_r, bg_color);
    painter.circle_filled(
        center + egui::vec2(ear_dx, -ear_dy),
        ear_r * 0.52,
        Color32::from_rgba_unmultiplied(255, 140, 160, 200),
    );

    painter.circle_filled(center, r, bg_color);
    painter.circle_stroke(
        center,
        r,
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 45)),
    );

    let eye_dx = r * 0.34;
    let eye_y = center.y - r * 0.04;
    let eye_r = (r * 0.16).max(1.8);
    let eye_color = Color32::from_rgb(28, 30, 42);

    let left_eye = egui::pos2(center.x - eye_dx, eye_y);
    painter.circle_filled(left_eye, eye_r, eye_color);
    painter.circle_filled(
        left_eye + egui::vec2(eye_r * 0.3, -eye_r * 0.3),
        (eye_r * 0.36).max(1.0),
        Color32::WHITE,
    );

    let right_eye = egui::pos2(center.x + eye_dx, eye_y);
    painter.circle_filled(right_eye, eye_r, eye_color);
    painter.circle_filled(
        right_eye + egui::vec2(eye_r * 0.3, -eye_r * 0.3),
        (eye_r * 0.36).max(1.0),
        Color32::WHITE,
    );

    let blush_r = (r * 0.17).max(1.5);
    let blush_y = eye_y + eye_r * 1.45;
    painter.circle_filled(
        egui::pos2(center.x - eye_dx * 1.25, blush_y),
        blush_r,
        Color32::from_rgba_unmultiplied(255, 120, 150, 160),
    );
    painter.circle_filled(
        egui::pos2(center.x + eye_dx * 1.25, blush_y),
        blush_r,
        Color32::from_rgba_unmultiplied(255, 120, 150, 160),
    );

    let nose_pos = egui::pos2(center.x, center.y + r * 0.13);
    painter.circle_filled(
        nose_pos,
        (r * 0.08).max(1.0),
        Color32::from_rgb(240, 100, 130),
    );

    let mouth_y = center.y + r * 0.26;
    let mouth_w = (r * 0.16).max(1.5);
    painter.line_segment(
        [
            egui::pos2(center.x - mouth_w, mouth_y),
            egui::pos2(center.x, mouth_y + (r * 0.08).max(1.0)),
        ],
        Stroke::new(1.2_f32, Color32::from_rgb(60, 45, 55)),
    );
    painter.line_segment(
        [
            egui::pos2(center.x, mouth_y + (r * 0.08).max(1.0)),
            egui::pos2(center.x + mouth_w, mouth_y),
        ],
        Stroke::new(1.2_f32, Color32::from_rgb(60, 45, 55)),
    );

    draw_seasonal_accessory(
        painter,
        center,
        r,
        crate::ui::tour::seasonal_accessory_key_today(),
    );

    if is_microsoft {
        let badge_r = (r * 0.30).clamp(2.5, 7.0);
        let badge_pos = center + egui::vec2(r * 0.65, -r * 0.65);
        painter.circle_filled(badge_pos, badge_r, Color32::from_rgb(255, 204, 0));
        painter.circle_stroke(
            badge_pos,
            badge_r,
            Stroke::new(1.0_f32, Color32::from_rgb(180, 140, 0)),
        );
        painter.text(
            badge_pos,
            egui::Align2::CENTER_CENTER,
            "★",
            egui::FontId::proportional((badge_r * 1.3).max(4.0)),
            Color32::from_rgb(60, 45, 0),
        );
    }
}

pub fn draw_seasonal_accessory(
    painter: &egui::Painter,
    center: egui::Pos2,
    r: f32,
    holiday_key: Option<&str>,
) {
    match holiday_key {
        Some("christmas") => {
            let dome_top = center.y - r * 1.12;
            let dome = egui::pos2(center.x, center.y - r * 0.38);
            painter.circle_filled(dome, r * 0.74, Color32::from_rgb(56, 160, 220));
            painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(center.x - r * 0.74, dome_top + r * 0.52),
                    egui::pos2(center.x + r * 0.74, center.y - r * 0.30),
                ),
                CornerRadius::same(3),
                Color32::from_rgb(186, 230, 253),
            );
            painter.circle_filled(
                egui::pos2(center.x, dome_top + r * 0.06),
                r * 0.20,
                Color32::WHITE,
            );
            for offset in [-0.34_f32, 0.05, 0.40] {
                painter.circle_filled(
                    egui::pos2(center.x + r * offset, center.y - r * 0.62),
                    (r * 0.07).max(1.2),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 210),
                );
            }
        }
        Some("new_year") => {
            let tip = egui::pos2(center.x + r * 0.25, center.y - r * 1.35);
            painter.add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(center.x - r * 0.55, center.y - r * 0.5),
                    egui::pos2(center.x + r * 0.55, center.y - r * 0.5),
                    tip,
                ],
                Color32::from_rgb(245, 196, 81),
                egui::Stroke::NONE,
            ));
            painter.circle_filled(tip, r * 0.17, Color32::from_rgb(214, 48, 49));
        }
        Some("halloween") => {
            painter.circle_filled(
                egui::pos2(center.x, center.y - r * 0.72),
                r * 0.55,
                Color32::from_rgb(234, 88, 12),
            );
            painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(center.x - r * 0.12, center.y - r * 1.42),
                    egui::pos2(center.x + r * 0.12, center.y - r * 1.12),
                ),
                CornerRadius::same(2),
                Color32::from_rgb(22, 101, 52),
            );
        }
        _ => {}
    }
}

pub fn draw_companion_avatar(
    painter: &egui::Painter,
    rect: egui::Rect,
    species: &str,
    accent: Color32,
    holiday_key: Option<&str>,
) {
    if let Some(tex) = species_avatar_texture(painter.ctx(), species) {
        let _ = (accent, holiday_key);
        painter.image(
            tex.id(),
            rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        return;
    }
    let center = rect.center();
    let size = rect.width().min(rect.height());
    let r = size * 0.42;
    let bg = accent.lerp_to_gamma(Color32::WHITE, 0.45);
    let cream = Color32::from_rgb(255, 248, 235);

    match species {
        "cat" | "fox" => {
            let ear_dx = r * 0.58;
            let ear_y = center.y - r * 0.78;
            let ear_h = r * 0.52;
            for side in [-1.0_f32, 1.0] {
                let base_x = center.x + side * ear_dx;
                let tip_x = center.x + side * ear_dx * 1.06;
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        egui::pos2(base_x - r * 0.26, ear_y + r * 0.3),
                        egui::pos2(base_x + r * 0.26, ear_y + r * 0.3),
                        egui::pos2(tip_x, ear_y - ear_h),
                    ],
                    bg,
                    egui::Stroke::NONE,
                ));
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        egui::pos2(base_x - r * 0.13, ear_y + r * 0.22),
                        egui::pos2(base_x + r * 0.13, ear_y + r * 0.22),
                        egui::pos2(tip_x, ear_y - ear_h * 0.55),
                    ],
                    Color32::from_rgba_unmultiplied(255, 150, 170, 210),
                    egui::Stroke::NONE,
                ));
            }
        }
        "bunny" => {
            for side in [-1.0_f32, 1.0] {
                let x = center.x + side * r * 0.4;
                painter.circle_filled(egui::pos2(x, center.y - r * 1.05), r * 0.2, bg);
                painter.circle_filled(egui::pos2(x, center.y - r * 0.78), r * 0.22, bg);
                painter.circle_filled(
                    egui::pos2(x, center.y - r * 0.9),
                    r * 0.1,
                    Color32::from_rgba_unmultiplied(255, 150, 170, 210),
                );
            }
        }
        "bear" => {
            for side in [-1.0_f32, 1.0] {
                let ear = center + egui::vec2(side * r * 0.62, -r * 0.66);
                painter.circle_filled(ear, r * 0.3, bg);
                painter.circle_filled(
                    ear,
                    r * 0.15,
                    Color32::from_rgba_unmultiplied(255, 150, 170, 200),
                );
            }
        }
        "owl" => {
            for side in [-1.0_f32, 1.0] {
                let base_x = center.x + side * r * 0.55;
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        egui::pos2(base_x - r * 0.2, center.y - r * 0.6),
                        egui::pos2(base_x + r * 0.2, center.y - r * 0.6),
                        egui::pos2(base_x, center.y - r * 1.0),
                    ],
                    bg,
                    egui::Stroke::NONE,
                ));
            }
        }
        "axolotl" => {
            for side in [-1.0_f32, 1.0] {
                for row in 0..3 {
                    let y = center.y - r * 0.25 + row as f32 * r * 0.28;
                    painter.line_segment(
                        [
                            egui::pos2(center.x + side * r * 0.85, y),
                            egui::pos2(center.x + side * r * 1.25, y - r * 0.12),
                        ],
                        Stroke::new(2.2_f32, Color32::from_rgb(245, 130, 170)),
                    );
                }
            }
        }
        _ => {}
    }

    painter.circle_filled(center, r, bg);
    painter.circle_stroke(
        center,
        r,
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 45)),
    );

    if species == "penguin" || species == "owl" {
        painter.circle_filled(center + egui::vec2(0.0, r * 0.22), r * 0.62, cream);
    }
    if species == "fox" {
        painter.circle_filled(center + egui::vec2(0.0, r * 0.42), r * 0.4, cream);
    }

    let eye_dx = r * 0.34;
    let eye_y = center.y - r * 0.04;
    let eye_r = (r * 0.15).max(1.8);
    let eye_color = Color32::from_rgb(28, 30, 42);
    for side in [-1.0_f32, 1.0] {
        let eye = egui::pos2(center.x + side * eye_dx, eye_y);
        painter.circle_filled(eye, eye_r, eye_color);
        painter.circle_filled(
            eye + egui::vec2(eye_r * 0.3, -eye_r * 0.3),
            (eye_r * 0.36).max(1.0),
            Color32::WHITE,
        );
    }
    if species == "owl" {
        for side in [-1.0_f32, 1.0] {
            painter.circle_stroke(
                egui::pos2(center.x + side * eye_dx, eye_y),
                eye_r * 1.7,
                Stroke::new(1.2_f32, accent),
            );
        }
    }
    let blush_r = (r * 0.16).max(1.5);
    for side in [-1.0_f32, 1.0] {
        painter.circle_filled(
            egui::pos2(center.x + side * eye_dx * 1.3, eye_y + eye_r * 1.5),
            blush_r,
            Color32::from_rgba_unmultiplied(255, 120, 150, 140),
        );
    }
    match species {
        "penguin" | "owl" => {
            painter.add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(center.x - r * 0.14, center.y + r * 0.18),
                    egui::pos2(center.x + r * 0.14, center.y + r * 0.18),
                    egui::pos2(center.x, center.y + r * 0.34),
                ],
                Color32::from_rgb(245, 158, 11),
                egui::Stroke::NONE,
            ));
        }
        "fox" => {
            painter.circle_filled(
                egui::pos2(center.x, center.y + r * 0.3),
                (r * 0.09).max(1.2),
                Color32::from_rgb(40, 36, 40),
            );
        }
        _ => {
            painter.circle_filled(
                egui::pos2(center.x, center.y + r * 0.14),
                (r * 0.08).max(1.0),
                Color32::from_rgb(240, 100, 130),
            );
            let mouth_y = center.y + r * 0.27;
            let mouth_w = (r * 0.15).max(1.5);
            painter.line_segment(
                [
                    egui::pos2(center.x - mouth_w, mouth_y),
                    egui::pos2(center.x, mouth_y + r * 0.08),
                ],
                Stroke::new(1.2_f32, Color32::from_rgb(60, 45, 55)),
            );
            painter.line_segment(
                [
                    egui::pos2(center.x, mouth_y + r * 0.08),
                    egui::pos2(center.x + mouth_w, mouth_y),
                ],
                Stroke::new(1.2_f32, Color32::from_rgb(60, 45, 55)),
            );
        }
    }

    draw_seasonal_accessory(painter, center, r, holiday_key);
}

static AVATAR_DECODED: Mutex<Option<HashMap<String, egui::ColorImage>>> = Mutex::new(None);
static AVATAR_PENDING: Mutex<Option<std::collections::HashSet<String>>> = Mutex::new(None);

pub fn draw_avatar(painter: &egui::Painter, rect: egui::Rect, username: &str, uuid: &str) {
    let ctx = painter.ctx();

    if let Ok(mut lock) = AVATAR_DECODED.lock() {
        if let Some(map) = lock.as_mut() {
            if let Some(cimg) = map.remove(uuid) {
                let texture = ctx.load_texture(
                    format!("avatar_{uuid}"),
                    cimg,
                    egui::TextureOptions::NEAREST,
                );
                ctx.data_mut(|data| {
                    let mut textures = data
                        .get_persisted::<HashMap<String, egui::TextureHandle>>(egui::Id::new(
                            "avatar_textures",
                        ))
                        .unwrap_or_default();
                    textures.insert(uuid.to_string(), texture);
                    data.insert_persisted(egui::Id::new("avatar_textures"), textures);
                });
            }
        }
    }

    let texture = ctx.data_mut(|data| {
        data.get_persisted::<HashMap<String, egui::TextureHandle>>(egui::Id::new("avatar_textures"))
            .and_then(|textures| textures.get(uuid).cloned())
    });

    if let Some(texture) = texture {
        painter.image(
            texture.id(),
            rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        return;
    }

    draw_cute_avatar(painter, rect, username, true);

    let profile_key = uuid.replace('-', "");
    if profile_key.len() != 32 {
        return;
    }

    let should_fetch = if let Ok(mut lock) = AVATAR_PENDING.lock() {
        let set = lock.get_or_insert_with(std::collections::HashSet::new);
        set.insert(uuid.to_string())
    } else {
        false
    };

    if should_fetch {
        let ctx = ctx.clone();
        let target_uuid = uuid.to_string();
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            handle.spawn(async move {
                let result = fetch_player_skin_head(&profile_key).await;
                if let Some(cimg) = result {
                    if let Ok(mut lock) = AVATAR_DECODED.lock() {
                        let map = lock.get_or_insert_with(HashMap::new);
                        map.insert(target_uuid, cimg);
                    }
                    ctx.request_repaint();
                }
            });
        } else {
            let _ = std::thread::Builder::new()
                .name("avatar-fetch".to_string())
                .spawn(move || {
                    if let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                    {
                        let result = rt.block_on(fetch_player_skin_head(&profile_key));
                        if let Some(cimg) = result {
                            if let Ok(mut lock) = AVATAR_DECODED.lock() {
                                let map = lock.get_or_insert_with(HashMap::new);
                                map.insert(target_uuid, cimg);
                            }
                            ctx.request_repaint();
                        }
                    }
                });
        }
    }
}

async fn fetch_player_skin_head(profile_key: &str) -> Option<egui::ColorImage> {
    let parsed_uuid = uuid::Uuid::parse_str(profile_key).ok()?;
    let id_num = parsed_uuid.as_u128();
    let profile_id = format!("{id_num:032x}");

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .build()
        .ok()?;

    let endpoint = reqwest::Url::parse(&format!(
        "https://sessionserver.mojang.com/session/minecraft/profile/{profile_id}"
    ))
    .ok()?;
    let response = client.get(endpoint).send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }

    let profile: Value = response.json().await.ok()?;
    let value = profile["properties"]
        .as_array()?
        .iter()
        .find(|property| property["name"].as_str() == Some("textures"))?
        .get("value")?
        .as_str()?;

    let decoded = base64::engine::general_purpose::STANDARD
        .decode(value)
        .ok()?;
    let textures: Value = serde_json::from_slice(&decoded).ok()?;
    let raw_skin_url = textures["textures"]["SKIN"]["url"].as_str()?;
    let skin_url = if let Some(stripped) = raw_skin_url.strip_prefix("http://") {
        format!("https://{stripped}")
    } else {
        raw_skin_url.to_string()
    };

    if !skin_url.starts_with("https://textures.minecraft.net/") {
        return None;
    }

    let response = client.get(&skin_url).send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }

    let bytes = response.bytes().await.ok()?;
    let skin = image::load_from_memory(&bytes).ok()?.to_rgba8();

    if skin.width() < 48 || skin.height() < 16 {
        return None;
    }

    let mut face = image::RgbaImage::new(8, 8);
    for y in 0..8 {
        for x in 0..8 {
            face.put_pixel(x, y, *skin.get_pixel(8 + x, 8 + y));
        }
    }
    for y in 0..8 {
        for x in 0..8 {
            let pixel = skin.get_pixel(40 + x, 8 + y);
            if pixel.0[3] > 0 {
                face.put_pixel(x, y, *pixel);
            }
        }
    }

    let raw = face.into_raw();
    Some(egui::ColorImage::from_rgba_unmultiplied([8, 8], &raw))
}

pub fn draw_instance_thumbnail(
    painter: &egui::Painter,
    rect: egui::Rect,
    _name: &str,
    loader: &str,
    is_selected: bool,
) {
    let p = rect.min;
    let w = rect.width();
    let h = rect.height();

    let block_rect = rect.shrink(1.0);
    painter.rect(
        block_rect,
        CornerRadius::ZERO,
        Color32::from_rgb(32, 35, 44),
        Stroke::new(
            if is_selected { 1.5_f32 } else { 1.0_f32 },
            if is_selected {
                Color32::from_rgb(140, 175, 255)
            } else {
                Color32::from_rgb(60, 65, 80)
            },
        ),
        egui::StrokeKind::Inside,
    );

    let loader_lower = loader.to_ascii_lowercase();
    let (top_color, side_color, symbol) = if loader_lower.contains("fabric") {
        (
            Color32::from_rgb(215, 195, 160),
            Color32::from_rgb(70, 130, 180),
            "F",
        )
    } else if loader_lower.contains("neoforge") {
        (
            Color32::from_rgb(255, 140, 60),
            Color32::from_rgb(180, 70, 20),
            "N",
        )
    } else if loader_lower.contains("forge") {
        (
            Color32::from_rgb(220, 110, 50),
            Color32::from_rgb(140, 55, 25),
            "⚙",
        )
    } else if loader_lower.contains("quilt") {
        (
            Color32::from_rgb(180, 140, 220),
            Color32::from_rgb(110, 60, 160),
            "Q",
        )
    } else {
        (
            Color32::from_rgb(92, 160, 54),
            Color32::from_rgb(134, 96, 67),
            "⛏",
        )
    };

    let pad = 2.0_f32;
    let inner_w = (w - pad * 2.0).max(1.0);
    let inner_h = (h - pad * 2.0).max(1.0);
    let top_h = inner_h * 0.38;

    let top_rect = egui::Rect::from_min_size(p + egui::vec2(pad, pad), egui::vec2(inner_w, top_h));
    painter.rect_filled(top_rect, CornerRadius::ZERO, top_color);

    let fringe_y = p.y + pad + top_h;
    let bot_rect = egui::Rect::from_min_size(
        egui::pos2(p.x + pad, fringe_y),
        egui::vec2(inner_w, (inner_h - top_h).max(1.0)),
    );
    painter.rect_filled(bot_rect, CornerRadius::ZERO, side_color);

    let step = inner_w / 4.0;
    for i in 0..4 {
        let fx = p.x + pad + (i as f32) * step;
        let drop = if i % 2 == 0 { 3.0 } else { 1.5 };
        painter.rect_filled(
            egui::Rect::from_min_size(egui::pos2(fx, fringe_y), egui::vec2(step, drop)),
            0,
            top_color,
        );
    }

    painter.text(
        rect.center() + egui::vec2(0.0, 1.0),
        egui::Align2::CENTER_CENTER,
        symbol,
        egui::FontId::proportional((h * 0.36).max(10.0)),
        Color32::from_rgba_unmultiplied(255, 255, 255, 230),
    );
}

pub fn render_instance_thumbnail(
    ui: &mut egui::Ui,
    size: f32,
    name: &str,
    loader: &str,
    is_selected: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    draw_instance_thumbnail(ui.painter(), rect, name, loader, is_selected);
    resp
}

#[allow(clippy::too_many_arguments)]
pub fn instance_choice(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    title: &str,
    subtitle: &str,
    selected: bool,
) -> egui::Response {
    ui.push_id(id_salt, |ui| {
        let p = crate::ui::theme::palette(ui.ctx());
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 72.0), egui::Sense::click());
        let fill = if response.is_pointer_button_down_on() {
            p.hover
        } else if selected {
            p.elevated2
        } else if response.hovered() {
            p.elevated.lerp_to_gamma(p.hover, 0.65)
        } else {
            p.elevated
        };
        ui.painter().rect(
            rect,
            metrics::CARD_RADIUS,
            fill,
            Stroke::new(
                if selected { 1.5_f32 } else { 1.0_f32 },
                if selected { p.accent } else { p.border },
            ),
            egui::StrokeKind::Inside,
        );
        if selected {
            let mark = egui::Rect::from_min_size(
                rect.left_top() + egui::vec2(0.0, 19.0),
                egui::vec2(3.0, 34.0),
            );
            ui.painter().rect_filled(mark, 2, p.accent);
        }
        let icon = egui::Rect::from_min_size(
            rect.left_top() + egui::vec2(13.0, 17.0),
            egui::vec2(38.0, 38.0),
        );
        draw_instance_thumbnail(ui.painter(), icon, title, subtitle, selected);
        let text_rect = egui::Rect::from_min_max(
            rect.left_top() + egui::vec2(63.0, 10.0),
            rect.right_bottom() - egui::vec2(88.0, 8.0),
        );
        let painter = ui.painter().with_clip_rect(text_rect);
        painter.text(
            rect.left_top() + egui::vec2(63.0, 16.0),
            egui::Align2::LEFT_TOP,
            title,
            egui::FontId::proportional(14.0),
            p.text,
        );
        painter.text(
            rect.left_top() + egui::vec2(63.0, 40.0),
            egui::Align2::LEFT_TOP,
            subtitle,
            egui::FontId::proportional(type_scale::CAPTION),
            p.text2,
        );
        if selected {
            let selected_text = if crate::ui::theme::current_theme(ui.ctx())
                == crate::config::ThemeKind::Halloween
            {
                "Selected 🎃"
            } else {
                "Selected"
            };
            ui.painter().text(
                rect.right_center() - egui::vec2(15.0, 0.0),
                egui::Align2::RIGHT_CENTER,
                selected_text,
                egui::FontId::proportional(type_scale::CAPTION),
                p.accent,
            );
        }
        response.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::SelectableLabel,
                ui.is_enabled(),
                selected,
                title,
            )
        });
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    })
    .inner
}

#[must_use]
pub fn elide(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
    out.push('\u{2026}');
    out
}

pub fn thin_progress(ui: &mut egui::Ui, frac: Option<f32>) {
    let p = crate::ui::theme::palette(ui.ctx());
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 6.0), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    ui.painter().rect_filled(rect, 3, p.elevated2);
    match frac {
        Some(f) => {
            let target = f.clamp(0.0, 1.0);
            let id = resp.id.with("thin_progress_val");
            let val = ui.ctx().animate_value_with_time(id, target, 0.12);
            if val > 0.001 {
                let w = rect.width() * val;
                let r = egui::Rect::from_min_size(rect.min, egui::vec2(w, rect.height()));
                ui.painter().rect_filled(r, 3, p.accent);
            }
            if (val - target).abs() > 0.002 {
                ui.ctx().request_repaint();
            }
        }
        None => {
            let t = ui.ctx().input(|i| i.time);
            let w = (rect.width() * 0.35).max(28.0);
            let span = (rect.width() - w).max(0.0);
            let x = rect.min.x + (0.5 - 0.5 * (t * 2.2).cos()) as f32 * span;
            let r =
                egui::Rect::from_min_size(egui::pos2(x, rect.min.y), egui::vec2(w, rect.height()));
            ui.painter().rect_filled(r, 3, p.accent);
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(33));
        }
    }
}

pub fn progress_row(ui: &mut egui::Ui, frac: Option<f32>, detail: Option<ProgressDetail<'_>>) {
    thin_progress(ui, frac);
    let Some(detail) = detail else {
        return;
    };
    let left = match (frac, detail.completed, detail.total) {
        (Some(f), _, _) => crate::ui::theme::format_percent(f),
        (None, Some(c), Some(t)) if t > 0 => format!("{c}/{t}"),
        _ => String::new(),
    };
    let p = crate::ui::theme::palette(ui.ctx());
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(left)
                .size(type_scale::CAPTION)
                .strong()
                .color(p.text2),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(eta) = detail.eta {
                if !eta.is_empty() {
                    ui.label(
                        RichText::new(eta.to_string())
                            .size(type_scale::CAPTION)
                            .color(p.muted),
                    );
                }
            }
            if let Some(speed) = detail.speed_bps {
                if speed > 0.0 {
                    ui.label(
                        RichText::new(crate::ui::theme::format_speed(speed))
                            .size(type_scale::CAPTION)
                            .color(p.muted),
                    );
                }
            }
            if let (Some(downloaded), Some(total)) = (detail.downloaded, detail.total) {
                ui.label(
                    RichText::new(format!(
                        "{} / {}",
                        crate::ui::theme::format_bytes(downloaded),
                        crate::ui::theme::format_bytes(total)
                    ))
                    .size(type_scale::CAPTION)
                    .color(p.text2),
                );
            }
        });
    });
}

#[derive(Clone, Copy, Default)]
pub struct ProgressDetail<'a> {
    pub downloaded: Option<u64>,
    pub total: Option<u64>,
    pub speed_bps: Option<f64>,
    pub completed: Option<usize>,
    pub eta: Option<&'a str>,
}

pub fn empty_state(ui: &mut egui::Ui, title: &str, hint: &str) {
    let p = crate::ui::theme::palette(ui.ctx());
    ui.vertical_centered(|ui| {
        ui.add_space(28.0);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(54.0, 54.0), egui::Sense::hover());
        let center = rect.center();
        ui.painter().circle_filled(center, 26.0_f32, p.elevated2);
        ui.painter()
            .circle_stroke(center, 26.0_f32, Stroke::new(1.0_f32, p.border));

        ui.add_space(14.0);
        magnifier(ui.painter(), center + egui::vec2(3.0, 3.0), 9.0, p.text2);
        ui.add_space(14.0);
        ui.label(RichText::new(title).size(19.0).strong().color(p.text));
        ui.label(RichText::new(hint).size(12.5).color(p.text2));
        ui.add_space(18.0);
    });
}

pub mod limits {

    pub const USERNAME: usize = 16;

    pub const INSTANCE_NAME: usize = 48;

    pub const JVM_ARGS: usize = 512;

    pub const GAME_ARGS: usize = 512;

    pub const SEARCH: usize = 128;

    pub const ADDRESS: usize = 255;

    pub const PATH: usize = 512;

    pub const WORLD_NAME: usize = 64;

    pub const CHECKSUM: usize = 128;
}

pub fn magnifier(painter: &egui::Painter, center: egui::Pos2, radius: f32, color: Color32) {
    let stroke = Stroke::new(radius * 0.22, color);
    painter.circle_stroke(
        center - egui::vec2(radius * 0.25, radius * 0.25),
        radius,
        stroke,
    );
    painter.line_segment(
        [
            center + egui::vec2(radius * 0.55, radius * 0.55),
            center + egui::vec2(radius * 1.15, radius * 1.15),
        ],
        stroke,
    );
}

pub fn search_field(
    ui: &mut egui::Ui,
    id: &str,
    value: &mut String,
    max: usize,
    hint: &str,
) -> (egui::Response, bool) {
    let p = crate::ui::theme::palette(ui.ctx());
    let corner = CornerRadius::same(10);
    let response = egui::Frame::new()
        .fill(p.elevated2)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(corner)
        .inner_margin(egui::Margin::symmetric(12, 0))
        .show(ui, |ui| {
            ui.set_height(44.0);
            ui.horizontal_centered(|ui| {
                let (glass, _) =
                    ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                magnifier(ui.painter(), glass.center(), 5.0, p.muted);
                ui.add_space(10.0);
                let field = ui.add(
                    egui::TextEdit::singleline(value)
                        .id(egui::Id::new(id))
                        .hint_text(hint)
                        .char_limit(max)
                        .font(egui::TextStyle::Heading)
                        .frame(false)
                        .desired_width((ui.available_width() - 24.0).max(80.0)),
                );
                if !value.is_empty() {
                    let (clear, _) =
                        ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
                    if ui
                        .interact(clear, egui::Id::new((id, "clear")), egui::Sense::click())
                        .on_hover_text("Clear")
                        .clicked()
                    {
                        value.clear();
                    }
                    ui.painter().text(
                        clear.center(),
                        egui::Align2::CENTER_CENTER,
                        "\u{2715}",
                        egui::FontId::proportional(11.0),
                        p.muted,
                    );
                }
                field
            })
        })
        .response;
    let enter = response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    (response, enter)
}

pub fn compact_search_field(
    ui: &mut egui::Ui,
    id: &str,
    value: &mut String,
    max: usize,
    hint: &str,
) -> (egui::Response, bool) {
    let p = crate::ui::theme::palette(ui.ctx());
    let field_corner = CornerRadius::same(crate::ui::theme::control_radius(ui.ctx()));
    let response = egui::Frame::new()
        .fill(p.elevated2)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(field_corner)
        .inner_margin(egui::Margin::symmetric(10, 0))
        .show(ui, |ui| {
            ui.set_height(32.0);
            ui.horizontal_centered(|ui| {
                let (glass, _) =
                    ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                magnifier(ui.painter(), glass.center(), 4.0, p.muted);
                ui.add_space(6.0);
                let field = ui.add(
                    egui::TextEdit::singleline(value)
                        .id(egui::Id::new(id))
                        .hint_text(hint)
                        .char_limit(max)
                        .font(egui::TextStyle::Body)
                        .frame(false)
                        .desired_width((ui.available_width() - 20.0).max(60.0)),
                );
                if !value.is_empty() {
                    let (clear, _) =
                        ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::click());
                    if ui
                        .interact(
                            clear,
                            egui::Id::new((id, "compact_clear")),
                            egui::Sense::click(),
                        )
                        .on_hover_text("Clear")
                        .clicked()
                    {
                        value.clear();
                    }
                    ui.painter().text(
                        clear.center(),
                        egui::Align2::CENTER_CENTER,
                        "\u{2715}",
                        egui::FontId::proportional(10.0),
                        p.muted,
                    );
                }
                field
            })
        })
        .response;
    let enter = response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    (response, enter)
}

pub fn loader_pills(
    ui: &mut egui::Ui,
    selected: &str,
    available: &[crate::instance::LoaderKind],
) -> Option<String> {
    if available.is_empty() {
        return None;
    }
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        for kind in available.iter().copied() {
            let id = kind.as_str();
            let label = kind.display_name();
            let active = selected == id;
            let width = 40.0 + label.len() as f32 * 8.5;
            let p = crate::ui::theme::palette(ui.ctx());
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(width, 36.0), egui::Sense::click());
            if active {
                ui.painter().rect_filled(rect, 18, p.accent);
            } else if response.hovered() {
                ui.painter().rect_stroke(
                    rect,
                    18,
                    Stroke::new(1.0_f32, p.border),
                    egui::StrokeKind::Inside,
                );
            }
            let color = if active { p.accent_text } else { p.text2 };
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                label,
                egui::FontId::proportional(type_scale::BODY),
                color,
            );
            focus_ring(ui, &response, label);
            if response.clicked() {
                picked = Some(id.to_string());
            }
            if response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
        }
    });
    picked
}
pub fn field_label(ui: &mut egui::Ui, text: &str) {
    let p = crate::ui::theme::palette(ui.ctx());
    ui.label(RichText::new(text).size(12.0).color(p.text2));
}

#[must_use]
pub fn dialog_backdrop(ctx: &egui::Context) -> bool {
    let mut clicked = false;
    ctx.memory_mut(|memory| {
        memory.set_modal_layer(egui::LayerId::new(
            egui::Order::Middle,
            egui::Id::new("dialog-backdrop"),
        ))
    });
    egui::Area::new(egui::Id::new("dialog-backdrop"))
        .order(egui::Order::Middle)
        .fixed_pos(egui::Pos2::ZERO)
        .interactable(true)
        .show(ctx, |ui| {
            let rect = ui.ctx().screen_rect();
            crate::ui::backdrop::paint(ctx, ui.painter(), true);
            let fade = ctx.animate_bool_with_time(egui::Id::new("dialog-shade-enter"), true, 0.14);
            ui.painter()
                .rect_filled(rect, 0, Color32::from_black_alpha((110.0 * fade) as u8));
            let response = ui.interact(rect, ui.id().with("hit"), egui::Sense::click());
            if response.clicked() {
                clicked = true;
            }
        });
    clicked
}

pub fn limited_text_edit(
    ui: &mut egui::Ui,
    id: &str,
    value: &mut String,
    max: usize,
    hint: &str,
) -> egui::Response {
    let used = value.chars().count();
    let response = ui.add(
        egui::TextEdit::singleline(value)
            .id(egui::Id::new(id))
            .hint_text(hint)
            .char_limit(max)
            .desired_width(ui.available_width())
            .margin(egui::vec2(10.0, 8.0))
            .min_size(egui::vec2(0.0, 34.0)),
    );
    let p = crate::ui::theme::palette(ui.ctx());
    if used >= max.saturating_mul(4) / 5 {
        let near_limit = used as f64 / max as f64 > 0.9;
        let colour = if used >= max {
            p.danger
        } else if near_limit {
            p.warning
        } else {
            p.muted
        };
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            ui.label(
                RichText::new(format!("{used}/{max}"))
                    .size(11.0)
                    .color(colour),
            );
        });
    }
    response
}

pub fn limited_text_edit_with_hint(
    ui: &mut egui::Ui,
    id: &str,
    value: &mut String,
    max: usize,
    hint: &str,
    below: &str,
) -> egui::Response {
    let p = crate::ui::theme::palette(ui.ctx());
    let response = limited_text_edit(ui, id, value, max, hint);
    ui.label(RichText::new(below).size(11.0).color(p.muted));
    response
}

pub fn focus_ring(ui: &egui::Ui, response: &egui::Response, label: &str) {
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
    });
    if response.has_focus() {
        let radius = crate::ui::theme::control_radius(ui.ctx());
        ui.painter().rect_stroke(
            response.rect.shrink(3.0),
            radius,
            Stroke::new(2.0_f32, crate::ui::theme::palette(ui.ctx()).bg),
            egui::StrokeKind::Inside,
        );
        ui.painter().rect_stroke(
            response.rect.shrink(1.0),
            radius,
            Stroke::new(2.0_f32, crate::ui::theme::palette(ui.ctx()).accent),
            egui::StrokeKind::Inside,
        );
    }
}

pub fn activity_indicator(ui: &mut egui::Ui, label: &str) {
    let p = crate::ui::theme::palette(ui.ctx());
    ui.horizontal_wrapped(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
        if ui.is_rect_visible(rect) {
            let angle = ui.input(|input| input.time) as f32 * 4.0;
            let color = p.accent;
            for index in 0..8 {
                let theta = angle + index as f32 * std::f32::consts::TAU / 8.0;
                let position = rect.center() + egui::vec2(theta.cos(), theta.sin()) * 6.0;
                ui.painter().circle_filled(
                    position,
                    1.6,
                    color.gamma_multiply((index + 1) as f32 / 8.0),
                );
            }
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(33));
        }
        ui.label(RichText::new(label).strong().color(p.text));
    });
}

pub fn dialog_content(ui: &mut egui::Ui) {
    let enter = ui
        .ctx()
        .animate_bool_with_time(egui::Id::new("dialog-content-enter"), true, 0.14);
    ui.set_opacity(0.65 + enter * 0.35);
}

pub fn open_instance_subfolder(
    game_dir: &std::path::Path,
    subfolder: Option<&str>,
) -> std::io::Result<()> {
    let target = match subfolder {
        Some(sub) if !sub.is_empty() => game_dir.join(sub),
        _ => game_dir.to_path_buf(),
    };
    std::fs::create_dir_all(&target)?;
    open::that(&target)
}

pub fn open_folder_split_button(
    ui: &mut egui::Ui,
    id_salt: impl std::hash::Hash,
    game_dir: &std::path::Path,
    default_subpath: Option<&str>,
    label: &str,
) -> Option<String> {
    let mut error_msg = None;
    let p = crate::ui::theme::palette(ui.ctx());
    let radius = crate::ui::theme::control_radius(ui.ctx());
    let h = if crate::ui::theme::current_density(ui.ctx()) == crate::config::UiDensity::Compact {
        30.0
    } else {
        metrics::BUTTON_H
    };
    ui.push_id(id_salt, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let font = egui::FontId::proportional(type_scale::CAPTION);
            let galley = ui
                .painter()
                .layout_no_wrap(label.to_string(), font.clone(), p.text);
            let main_w = (galley.size().x + 22.0).max(86.0);
            let drop_w = 24.0;
            let (rect, _) =
                ui.allocate_exact_size(egui::vec2(main_w + drop_w, h), egui::Sense::hover());
            let main_rect = egui::Rect::from_min_size(rect.min, egui::vec2(main_w, h));
            let drop_rect =
                egui::Rect::from_min_max(egui::pos2(main_rect.max.x, rect.min.y), rect.max);
            let main_resp =
                ui.interact(main_rect, ui.id().with("folder-main"), egui::Sense::click());
            let drop_resp =
                ui.interact(drop_rect, ui.id().with("folder-drop"), egui::Sense::click());

            let main_fill = if main_resp.hovered() {
                p.hover
            } else {
                p.elevated2
            };
            let drop_fill = if drop_resp.hovered() {
                p.hover
            } else {
                p.elevated2
            };
            ui.painter().rect(
                main_rect,
                CornerRadius {
                    nw: radius,
                    sw: radius,
                    ne: 0,
                    se: 0,
                },
                main_fill,
                Stroke::new(1.0_f32, p.border),
                egui::StrokeKind::Inside,
            );
            ui.painter().rect(
                drop_rect,
                CornerRadius {
                    nw: 0,
                    sw: 0,
                    ne: radius,
                    se: radius,
                },
                drop_fill,
                Stroke::new(1.0_f32, p.border),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                main_rect.center(),
                egui::Align2::CENTER_CENTER,
                label,
                font,
                p.text,
            );
            ui.painter().text(
                drop_rect.center(),
                egui::Align2::CENTER_CENTER,
                "⏷",
                egui::FontId::proportional(11.0),
                p.text2,
            );
            if main_resp.hovered() || drop_resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if main_resp
                .on_hover_text("Open folder in your system file manager")
                .clicked()
            {
                if let Err(err) = open_instance_subfolder(game_dir, default_subpath) {
                    error_msg = Some(format!("Could not open folder: {err}"));
                }
            }
            egui::Popup::menu(&drop_resp.on_hover_text("Jump to an instance subfolder")).show(
                |ui| {
                    ui.set_min_width(180.0);
                    ui.label(crate::ui::theme::section_label_for(
                        ui.ctx(),
                        "OPEN IN FILE MANAGER",
                    ));
                    for (entry_label, sub) in [
                        ("Instance folder", None),
                        ("mods/", Some("mods")),
                        ("resourcepacks/", Some("resourcepacks")),
                        ("shaderpacks/", Some("shaderpacks")),
                        ("saves/ (Worlds)", Some("saves")),
                        ("config/", Some("config")),
                        ("logs/", Some("logs")),
                        ("screenshots/", Some("screenshots")),
                    ] {
                        if menu_item_button(ui, entry_label, false).clicked() {
                            if let Err(err) = open_instance_subfolder(game_dir, sub) {
                                error_msg = Some(format!("Could not open folder: {err}"));
                            }
                            ui.close();
                        }
                    }
                },
            );
        });
    });
    error_msg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hovering_another_instance_keeps_selection_and_geometry() {
        let ctx = egui::Context::default();
        crate::ui::theme::apply_theme(&ctx);
        let draw = |selected: usize, pointer: Option<egui::Pos2>| {
            let mut rects = [egui::Rect::NOTHING; 2];
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(600.0, 400.0),
                )),
                events: pointer
                    .map(|pos| vec![egui::Event::PointerMoved(pos)])
                    .unwrap_or_default(),
                ..Default::default()
            };
            let output = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    for (index, rect) in rects.iter_mut().enumerate() {
                        *rect = instance_choice(
                            ui,
                            index,
                            "Test instance",
                            "Minecraft 1.21 · Fabric",
                            selected == index,
                        )
                        .rect;
                    }
                });
            });
            let strokes: Vec<_> = output
                .shapes
                .iter()
                .filter_map(|shape| {
                    if let egui::Shape::Rect(shape) = &shape.shape {
                        if rects.contains(&shape.rect) {
                            return Some(shape.stroke.color);
                        }
                    }
                    None
                })
                .collect();
            (rects, strokes)
        };
        let (initial, _) = draw(0, None);
        let (hovered, strokes) = draw(0, Some(initial[1].center()));
        assert_eq!(initial, hovered);
        assert_eq!(strokes[0], crate::ui::theme::palette(&ctx).accent);
        assert_ne!(strokes[1], crate::ui::theme::palette(&ctx).accent);
        let (switched, _) = draw(1, Some(initial[1].center()));
        assert_eq!(initial, switched);
    }

    #[test]
    fn button_tones_render_distinct_fills() {
        let ctx = egui::Context::default();
        crate::ui::theme::apply_theme(&ctx);
        let fills = |tone: Tone| {
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(400.0, 200.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        button(ui, "Go", tone);
                    });
                },
            );
            output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Rect(r) if r.fill.is_opaque() => Some(r.fill),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let palette = crate::ui::theme::palette(&ctx);
        let primary = fills(Tone::Primary);
        let secondary = fills(Tone::Secondary);
        let danger = fills(Tone::Danger);
        let ghost = fills(Tone::Ghost);

        assert_eq!(
            primary.last().copied(),
            Some(palette.accent),
            "primary must use the accent"
        );
        assert_eq!(
            secondary.last().copied(),
            Some(palette.elevated2),
            "secondary must use the raised surface"
        );
        assert_ne!(
            danger.last().copied(),
            Some(palette.accent),
            "danger must not read as the primary accent"
        );
        assert_eq!(ghost.len() + 1, secondary.len(), "ghost paints no fill");
    }

    #[test]
    fn button_row_gives_both_buttons_the_same_width() {
        let ctx = egui::Context::default();
        crate::ui::theme::apply_theme(&ctx);
        let mut widths = Vec::new();
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 200.0),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.set_width(320.0);
                    let (back, next) = button_row(ui, "Back", "Continue", Tone::Primary);
                    widths.push((back.rect.width(), next.rect.width()));
                });
            },
        );
        let (back, next) = widths[0];
        assert_eq!(back, next, "Back and Continue must be the same width");
        assert!(next > 96.0);
    }

    #[test]
    fn step_state_tracks_progress() {
        assert_eq!(step_state(0, 0), StepState::Active);
        assert_eq!(step_state(1, 0), StepState::Todo);
        assert_eq!(step_state(0, 2), StepState::Done);
        assert_eq!(step_state(2, 2), StepState::Active);
        assert_eq!(step_state(1, 2), StepState::Done);
    }

    #[test]
    fn step_rail_renders_one_dot_per_step() {
        let ctx = egui::Context::default();
        crate::ui::theme::apply_theme(&ctx);
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(600.0, 300.0),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    step_rail(ui, 3, 1);
                });
            },
        );
        let dots = output
            .shapes
            .iter()
            .filter(|s| match &s.shape {
                egui::Shape::Circle(circle) => circle.stroke == egui::Stroke::NONE,
                _ => false,
            })
            .count();
        assert_eq!(dots, 3, "one filled dot per step");
    }

    #[test]
    fn wizard_frame_caches_a_usable_card_height() {
        let ctx = egui::Context::default();
        crate::ui::theme::apply_theme(&ctx);
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(900.0, 700.0),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let panel_height = ui.available_height();
                    wizard_frame(ui, 0, panel_height, 0, |ui, _| {
                        ui.label("content");
                    });
                });
            },
        );
        let cached = ctx.data(|d| d.get_temp::<f32>(egui::Id::new(("wizard-height", 0usize))));
        assert!(
            cached.is_some_and(|h| h > 0.0),
            "wizard_frame must cache its card height so later frames can centre it"
        );
    }

    #[test]
    fn progress_row_renders_bar_and_status() {
        let ctx = egui::Context::default();
        crate::ui::theme::apply_theme(&ctx);
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(600.0, 300.0),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.set_width(360.0);
                    progress_row(
                        ui,
                        Some(0.5),
                        Some(ProgressDetail {
                            downloaded: Some(50 * 1024),
                            total: Some(100 * 1024),
                            speed_bps: Some(1024.0),
                            completed: None,
                            eta: Some("50s left"),
                        }),
                    );
                });
            },
        );

        let rects = output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Rect(r) => Some(r.rect),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert!(
            rects.len() >= 3,
            "bar track, bar fill and status rows expected"
        );
        assert!(rects.iter().any(|r| r.width() > 10.0));
    }

    #[test]
    fn elide_respects_char_boundaries() {
        assert_eq!(elide("short", 12), "short");
        assert_eq!(elide("exactly-12!", 12), "exactly-12!");
        assert_eq!(elide("abcdefgh", 4), "abc\u{2026}");

        assert_eq!(elide("\u{65e5}\u{672c}\u{8a9e}", 2), "\u{65e5}\u{2026}");
        assert_eq!(elide("\u{65e5}\u{672c}\u{8a9e}", 1), "\u{2026}");
    }

    fn run_through_limit(value: &str, max: usize) -> String {
        let ctx = egui::Context::default();
        crate::ui::theme::apply_theme(&ctx);
        let mut stored = String::new();
        let mut focus_at = egui::Pos2::ZERO;

        let draw = |ctx: &egui::Context, stored: &mut String, focus_at: &mut egui::Pos2| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.set_width(400.0);
                let response = limited_text_edit(ui, "limit-probe", stored, max, "");
                focus_at.x = response.rect.center().x;
                focus_at.y = response.rect.center().y;
            });
        };

        let screen = |events| egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(600.0, 300.0),
            )),
            events,
            ..Default::default()
        };

        let _ = ctx.run(screen(Vec::new()), |ctx| {
            draw(ctx, &mut stored, &mut focus_at)
        });
        for pressed in [true, false] {
            let _ = ctx.run(
                screen(vec![
                    egui::Event::PointerMoved(focus_at),
                    egui::Event::PointerButton {
                        pos: focus_at,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::default(),
                    },
                ]),
                |ctx| draw(ctx, &mut stored, &mut focus_at),
            );
        }
        let _ = ctx.run(screen(vec![egui::Event::Text(value.to_string())]), |ctx| {
            draw(ctx, &mut stored, &mut focus_at)
        });
        stored
    }

    #[test]
    fn limited_fields_cap_overlong_pastes() {
        assert_eq!(
            run_through_limit("Not_Subaka", limits::USERNAME),
            "Not_Subaka"
        );
        let long = "a".repeat(200);
        assert_eq!(
            run_through_limit(&long, limits::USERNAME).chars().count(),
            limits::USERNAME
        );
    }

    #[test]
    fn limits_are_ordered_by_purpose() {
        let checks: Vec<(&str, usize, usize)> = vec![
            ("USERNAME", limits::USERNAME, 16),
            ("INSTANCE_NAME", limits::INSTANCE_NAME, 48),
            ("JVM_ARGS", limits::JVM_ARGS, 1024),
            ("GAME_ARGS", limits::GAME_ARGS, 1024),
            ("SEARCH", limits::SEARCH, 256),
            ("ADDRESS", limits::ADDRESS, 512),
            ("PATH", limits::PATH, 1024),
            ("WORLD_NAME", limits::WORLD_NAME, 128),
            ("CHECKSUM", limits::CHECKSUM, 128),
        ];
        for (name, value, ceiling) in checks {
            assert!(value > 0, "{name} must allow at least one character");
            assert!(
                value <= ceiling,
                "{name} ({value}) exceeds its ceiling {ceiling}"
            );
        }

        let floors: Vec<(&str, usize, usize)> = vec![
            ("USERNAME", limits::USERNAME, 16),
            ("CHECKSUM", limits::CHECKSUM, 128),
        ];
        for (name, value, floor) in floors {
            assert!(
                value >= floor,
                "{name} ({value}) is below the required {floor}"
            );
        }
        let ordered: Vec<(&str, usize)> =
            vec![("SEARCH", limits::SEARCH), ("ADDRESS", limits::ADDRESS)];
        assert!(
            ordered[0].1 < ordered[1].1,
            "a search query must be shorter than an address"
        );
    }

    #[test]
    fn search_field_is_taller_than_a_plain_text_edit() {
        let ctx = egui::Context::default();
        crate::ui::theme::apply_theme(&ctx);
        let measure = |big: bool| {
            let mut out = 0.0_f32;
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(600.0, 300.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        ui.set_width(400.0);
                        let mut value = String::new();
                        if big {
                            let (response, _) = search_field(ui, "big", &mut value, 128, "Search");
                            out = response.rect.height();
                        } else {
                            out = ui.add(egui::TextEdit::singleline(&mut value)).rect.height();
                        }
                    });
                },
            );
            out
        };
        let (big, plain) = (measure(true), measure(false));
        assert!(
            big > plain,
            "the search field ({big}) must read larger than a standard input ({plain})"
        );
    }

    #[test]
    fn pumpkins_draw_without_panicking() {
        let ctx = egui::Context::default();
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    draw_halloween_shell_artwork(ui.painter(), ui.max_rect());
                    draw_halloween_sidebar_artwork(ui.painter(), ui.max_rect());
                    draw_small_pumpkin(ui.painter(), egui::pos2(100.0, 100.0), 10.0, 0.0, true);
                    draw_small_pumpkin(ui.painter(), egui::pos2(120.0, 100.0), 8.0, 0.15, false);
                });
            },
        );
    }

    #[test]
    fn compact_hover_card_frame_is_denser_than_standard() {
        let ctx = egui::Context::default();
        let measure = |compact: bool| -> f32 {
            let mut h = 0.0;
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(800.0, 600.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let resp = if compact {
                            compact_hover_card_frame(ui, "card", |ui| {
                                ui.label("content");
                            })
                        } else {
                            hover_card_frame(ui, "card", |ui| {
                                ui.label("content");
                            })
                        };
                        h = resp.rect.height();
                    });
                },
            );
            h
        };
        let compact_h = measure(true);
        let standard_h = measure(false);
        assert!(
            compact_h < standard_h,
            "compact {compact_h} must be less than standard {standard_h}"
        );
    }

    #[test]
    fn draw_avatar_without_ambient_tokio_runtime_does_not_panic() {
        let ctx = egui::Context::default();
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let rect =
                        egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(22.0, 22.0));
                    draw_avatar(
                        ui.painter(),
                        rect,
                        "Player",
                        "4566e69f-c907-48ee-8d71-d7ba5aa00d20",
                    );
                });
            },
        );
    }

    #[test]
    fn theme_emblem_preview_atlas_covers_all_themes_and_releases() {
        let ctx = egui::Context::default();
        let themes = crate::config::ThemeKind::all();
        assert_eq!(themes.len(), 14);
        for theme in themes {
            let (tex, uv) = theme_emblem_preview(&ctx, theme).unwrap();
            assert_eq!(tex.size(), [256, 256]);
            assert!(uv.min.x >= 0.0 && uv.max.x <= 1.0);
            assert!(uv.min.y >= 0.0 && uv.max.y <= 1.0);
            assert!(uv.width() > 0.2 && uv.height() > 0.2);
        }
        assert!(ctx
            .data(|d| d.get_temp::<egui::TextureHandle>(egui::Id::new("theme-emblem-atlas")))
            .is_some());
        release_theme_emblem_atlas(&ctx);
        assert!(ctx
            .data(|d| d.get_temp::<egui::TextureHandle>(egui::Id::new("theme-emblem-atlas")))
            .is_none());
    }
}
