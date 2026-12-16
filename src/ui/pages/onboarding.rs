use crate::app::state::AppState;
use crate::config::{ThemeKind, UiStyle};
use crate::ui::components::{
    badge, badge_accent, button_row, pill_tab_button, provider_card, step_rail, wizard_frame,
};
use crate::ui::theme::{control_radius, palette, palette_for, type_scale};
use egui::{Color32, CornerRadius, RichText, Stroke};

const STEPS: usize = 3;

const INTRO_FEATURES: [(&str, &str, &str); 3] = [
    (
        "★",
        "Isolated instances",
        "Keep every Minecraft version, loader, world, and modpack cleanly separated.",
    ),
    (
        "⚡",
        "One-click mods & shaders",
        "Install from Modrinth or CurseForge with dependencies resolved automatically.",
    ),
    (
        "●",
        "Lightweight & offline ready",
        "Native desktop speed, low memory footprint, and full singleplayer or Microsoft support.",
    ),
];

const QUICK_THEMES: [(ThemeKind, &str); 6] = [
    (ThemeKind::Aether, "Aether"),
    (ThemeKind::Christmas, "Frosted"),
    (ThemeKind::Obsidian, "OLED"),
    (ThemeKind::Emerald, "Emerald"),
    (ThemeKind::PaperLight, "Paper"),
    (ThemeKind::FrostLight, "Frost"),
];

pub fn background_id() -> egui::Id {
    egui::Id::new("onboarding-background")
}

pub fn release_background(ctx: &egui::Context) {
    let released_id = egui::Id::new("onboarding-background-released");
    ctx.data_mut(|d| {
        d.remove::<egui::TextureHandle>(background_id());
        d.insert_temp(released_id, true);
    });
}

pub fn reset_background(ctx: &egui::Context) {
    let released_id = egui::Id::new("onboarding-background-released");
    ctx.data_mut(|d| {
        d.remove::<egui::TextureHandle>(background_id());
        d.remove::<bool>(released_id);
    });
}

fn paint_background(ui: &mut egui::Ui, rect: egui::Rect) {
    let ctx = ui.ctx().clone();
    let p = palette(&ctx);
    let is_halloween = crate::ui::theme::current_theme(&ctx) == ThemeKind::Halloween;
    let painter = ui.painter().with_clip_rect(rect);

    painter.rect_filled(rect, 0, p.bg);

    if is_halloween {
        let moon_x = (rect.right() - 170.0).max(rect.left() + 200.0);
        let moon_y = rect.top() + 130.0;
        let moon_pos = egui::pos2(moon_x, moon_y);
        painter.circle_filled(moon_pos, 25.0, Color32::from_rgb(250, 235, 208));
        painter.circle_filled(
            moon_pos + egui::vec2(-6.0, 5.0),
            6.0,
            Color32::from_rgba_unmultiplied(220, 200, 170, 50),
        );
        painter.circle_filled(
            moon_pos + egui::vec2(8.0, -4.0),
            4.0,
            Color32::from_rgba_unmultiplied(220, 200, 170, 40),
        );

        painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(moon_x - 340.0, moon_y + 20.0),
                egui::vec2(220.0, 10.0),
            ),
            CornerRadius::same(5),
            Color32::from_rgba_unmultiplied(120, 100, 140, 20),
        );
        painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(moon_x - 200.0, moon_y + 44.0),
                egui::vec2(170.0, 8.0),
            ),
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(120, 100, 140, 16),
        );
        painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(moon_x - 70.0, moon_y - 6.0),
                egui::vec2(95.0, 6.0),
            ),
            CornerRadius::same(3),
            Color32::from_rgba_unmultiplied(230, 210, 180, 25),
        );

        let left_hill = vec![
            egui::pos2(rect.center().x - 180.0, moon_y + 170.0),
            egui::pos2(rect.center().x - 60.0, moon_y + 122.0),
            egui::pos2(moon_x - 180.0, moon_y + 96.0),
            egui::pos2(moon_x - 70.0, moon_y + 112.0),
            egui::pos2(moon_x + 60.0, moon_y + 170.0),
        ];
        painter.add(egui::epaint::PathShape::convex_polygon(
            left_hill,
            Color32::from_rgb(22, 24, 33),
            Stroke::NONE,
        ));

        let moon_hill = vec![
            egui::pos2(moon_x - 260.0, moon_y + 170.0),
            egui::pos2(moon_x - 140.0, moon_y + 82.0),
            egui::pos2(moon_x - 50.0, moon_y + 68.0),
            egui::pos2(moon_x + 30.0, moon_y + 74.0),
            egui::pos2(moon_x + 130.0, moon_y + 64.0),
            egui::pos2(moon_x + 240.0, moon_y + 100.0),
            egui::pos2(moon_x + 240.0, moon_y + 170.0),
        ];
        painter.add(egui::epaint::PathShape::convex_polygon(
            moon_hill,
            Color32::from_rgb(26, 28, 38),
            Stroke::NONE,
        ));

        crate::ui::components::draw_bat_scaled(
            &painter,
            moon_pos + egui::vec2(-40.0, -32.0),
            1.15,
            Color32::from_rgb(14, 15, 20),
        );
        crate::ui::components::draw_bat_scaled(
            &painter,
            moon_pos + egui::vec2(-85.0, 18.0),
            0.85,
            Color32::from_rgb(16, 17, 24),
        );
        crate::ui::components::draw_bat_scaled(
            &painter,
            moon_pos + egui::vec2(55.0, -38.0),
            0.65,
            Color32::from_rgb(18, 19, 27),
        );
        crate::ui::components::draw_bat_scaled(
            &painter,
            moon_pos + egui::vec2(-150.0, -12.0),
            0.95,
            Color32::from_rgb(15, 16, 22),
        );

        let bot_y = rect.bottom();
        let step_x = 42.0_f32;
        let mut cur_x = rect.left() + 18.0;
        let mut idx = 0_usize;
        while cur_x < rect.right() - 10.0 {
            let tree_h = 55.0 + ((idx * 37) % 55) as f32;
            let tree_w = 20.0 + ((idx * 19) % 16) as f32;
            let tree_color = if idx.is_multiple_of(2) {
                Color32::from_rgb(32, 34, 46)
            } else {
                Color32::from_rgb(24, 25, 35)
            };
            if idx.is_multiple_of(3) {
                crate::ui::components::draw_dead_tree(
                    &painter,
                    egui::pos2(cur_x, bot_y),
                    tree_h * 0.9,
                    tree_color,
                );
            } else {
                crate::ui::components::draw_pine_tree(
                    &painter,
                    egui::pos2(cur_x, bot_y),
                    tree_h,
                    tree_w,
                    tree_color,
                );
            }
            cur_x += step_x;
            idx += 1;
        }

        let fog_rect = egui::Rect::from_min_max(
            egui::pos2(rect.left(), bot_y - 35.0),
            egui::pos2(rect.right(), bot_y),
        );
        painter.rect_filled(fog_rect, 0, Color32::from_rgba_unmultiplied(28, 25, 38, 90));
        return;
    }

    if crate::ui::theme::current_theme(&ctx) == ThemeKind::Christmas {
        if let Some(tex) = crate::ui::components::aurora_texture(
            &ctx,
            "aurora-onboarding",
            crate::ui::components::AURORA_ONBOARDING_BYTES,
        ) {
            crate::ui::components::draw_cover_image(&painter, rect, &tex);
            painter.rect_filled(rect, 0, Color32::from_rgba_unmultiplied(4, 10, 22, 72));
            let lower = egui::Rect::from_min_max(
                egui::pos2(rect.left(), rect.top() + rect.height() * 0.55),
                rect.right_bottom(),
            );
            painter.rect_filled(lower, 0, Color32::from_rgba_unmultiplied(4, 10, 22, 66));
            crate::ui::components::draw_snowfall(&painter, rect, &ctx);
            return;
        }
        crate::ui::components::draw_aurora_scene(&painter, rect, true);
        let bot_y = rect.bottom();
        let hero_h = (rect.height() * 0.36).clamp(150.0, 280.0);
        crate::ui::components::draw_decorated_pine(
            &painter,
            egui::pos2(rect.left() + 72.0, bot_y - 14.0),
            hero_h,
            (hero_h * 0.58).max(110.0),
        );
        crate::ui::components::draw_decorated_pine(
            &painter,
            egui::pos2(rect.right() - 80.0, bot_y - 12.0),
            hero_h * 0.8,
            (hero_h * 0.48).max(96.0),
        );
        crate::ui::components::draw_snowfall(&painter, rect, &ctx);
        return;
    }

    let min_dim = rect.width().min(rect.height()).max(400.0);
    let primary_orb = egui::pos2(
        rect.left() + rect.width() * 0.22,
        rect.top() + rect.height() * 0.20,
    );
    let secondary_orb = egui::pos2(
        rect.right() - rect.width() * 0.18,
        rect.bottom() - rect.height() * 0.16,
    );
    let secondary_tint = p.accent_hover.lerp_to_gamma(p.info, 0.45);

    let orb_alphas: [(f32, u8); 7] = if p.is_light {
        [
            (0.72, 3),
            (0.60, 4),
            (0.49, 4),
            (0.39, 5),
            (0.30, 5),
            (0.22, 4),
            (0.14, 4),
        ]
    } else {
        [
            (0.74, 2),
            (0.62, 3),
            (0.50, 3),
            (0.40, 4),
            (0.30, 4),
            (0.21, 4),
            (0.13, 3),
        ]
    };
    for (radius, alpha) in orb_alphas {
        painter.circle_filled(
            primary_orb,
            min_dim * radius,
            Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), alpha),
        );
        painter.circle_filled(
            secondary_orb,
            min_dim * (radius * 0.86),
            Color32::from_rgba_unmultiplied(
                secondary_tint.r(),
                secondary_tint.g(),
                secondary_tint.b(),
                alpha.saturating_sub(1),
            ),
        );
    }

    let dot_step = 40.0_f32;
    let dot_color = Color32::from_rgba_unmultiplied(
        p.text2.r(),
        p.text2.g(),
        p.text2.b(),
        if p.is_light { 24 } else { 18 },
    );
    let center = rect.center();
    let max_dist = (rect.width() * 0.5).hypot(rect.height() * 0.5).max(1.0);
    let mut y = rect.top() + 20.0;
    while y < rect.bottom() - 12.0 {
        let mut x = rect.left() + 20.0;
        while x < rect.right() - 12.0 {
            let dist_norm = (egui::pos2(x, y) - center).length() / max_dist;
            if dist_norm > 0.34 {
                painter.circle_filled(egui::pos2(x, y), 1.15, dot_color);
            }
            x += dot_step;
        }
        y += dot_step;
    }

    painter.line_segment(
        [
            egui::pos2(rect.left(), rect.top() + 1.0),
            egui::pos2(rect.right(), rect.top() + 1.0),
        ],
        Stroke::new(
            2.0_f32,
            Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 120),
        ),
    );
}

pub fn show(state: &mut AppState, ctx: &egui::Context, ui: &mut egui::Ui) {
    let step = (state.onboarding_step as usize).min(STEPS - 1);
    let panel_height = ui.available_height();
    let enter = ctx.animate_bool_with_time(egui::Id::new("onboarding-enter"), true, 0.18);
    if enter < 0.999 {
        ctx.request_repaint();
    }

    paint_background(ui, ui.max_rect());

    let is_halloween = crate::ui::theme::current_theme(ui.ctx()) == ThemeKind::Halloween;
    let cache_id = egui::Id::new(("wizard-height", step));
    let default_h = match step {
        0 => 320.0,
        1 => 340.0,
        _ => 380.0,
    };
    let known_card_height = ui
        .ctx()
        .data(|d| d.get_temp::<f32>(cache_id).unwrap_or(default_h));
    let header_height = if is_halloween { 142.0 } else { 126.0 };
    let total_block = header_height + known_card_height + 24.0;
    let available_space = panel_height - total_block;
    if available_space > 24.0 {
        ui.add_space(((available_space / 2.0) - 26.0).clamp(0.0, 150.0));
    }

    wordmark(ui);
    step_rail(ui, STEPS, step);

    let content_key = onboarding_content_key(state, step);
    wizard_frame(ui, step, panel_height, content_key, |ui, footer| {
        if footer {
            onboarding_footer(state, ui, step);
        } else {
            match step {
                0 => intro(state, ctx, ui),
                1 => username(state, ui),
                _ => defaults(state, ui),
            }
        }
    });

    if step == 0 && ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
        state.onboarding_step = 1;
    }
    if step == 1
        && state.onboarding_use_microsoft
        && state.config.microsoft_profile.is_some()
        && ctx.input(|i| i.key_pressed(egui::Key::Enter))
    {
        state.config.use_microsoft_auth = true;
        state.onboarding_step = 2;
    }
    if step == 2 && ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
        let _ = complete_onboarding(state, ctx);
    }
    if step > 0 && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        if step == 1 {
            state.cancel_microsoft_login();
        }
        state.onboarding_step = (step - 1) as u32;
    }
}

fn wordmark(ui: &mut egui::Ui) {
    let is_halloween = crate::ui::theme::current_theme(ui.ctx()) == ThemeKind::Halloween;
    let p = palette(ui.ctx());

    ui.vertical_centered(|ui| {
        if is_halloween {
            let (bat_rect, _) =
                ui.allocate_exact_size(egui::vec2(28.0, 16.0), egui::Sense::hover());
            crate::ui::components::draw_glowing_bat(ui.painter(), bat_rect.center(), p.accent);
            ui.add_space(4.0);
        } else {
            let (pill_rect, _) =
                ui.allocate_exact_size(egui::vec2(104.0, 22.0), egui::Sense::hover());
            ui.painter().rect(
                pill_rect,
                CornerRadius::same(11),
                p.elevated2.lerp_to_gamma(p.accent, 0.14),
                Stroke::new(1.0_f32, p.accent.gamma_multiply(0.45)),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                pill_rect.center(),
                egui::Align2::CENTER_CENTER,
                format!("★ v{}", env!("CARGO_PKG_VERSION")),
                egui::FontId::proportional(type_scale::MICRO),
                p.accent,
            );
            ui.add_space(6.0);
        }
        ui.allocate_ui_with_layout(
            egui::vec2(176.0, 30.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                let (mark_rect, _) =
                    ui.allocate_exact_size(egui::vec2(30.0, 30.0), egui::Sense::hover());
                crate::ui::components::draw_logo_mark(ui.painter(), mark_rect);
                ui.add_space(8.0);
                ui.label(
                    RichText::new("MONORYX")
                        .size(24.0)
                        .strong()
                        .color(if is_halloween {
                            Color32::from_rgb(255, 235, 215)
                        } else {
                            p.text
                        }),
                );
            },
        );
        ui.label(
            RichText::new("Play. Modify. Nothing else.")
                .size(type_scale::LABEL)
                .color(if is_halloween {
                    Color32::from_rgb(175, 155, 140)
                } else {
                    p.muted
                }),
        );
        ui.add_space(8.0);
    });
}

fn heading(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    let is_halloween = crate::ui::theme::current_theme(ui.ctx()) == ThemeKind::Halloween;
    let p = palette(ui.ctx());
    ui.label(
        RichText::new(title)
            .size(type_scale::TITLE)
            .strong()
            .color(if is_halloween {
                Color32::from_rgb(255, 240, 225)
            } else {
                p.text
            }),
    );
    ui.label(
        RichText::new(subtitle)
            .size(type_scale::LABEL)
            .color(if is_halloween {
                Color32::from_rgb(195, 180, 170)
            } else {
                p.text2
            }),
    );
    ui.add_space(10.0);
}

fn intro(state: &mut AppState, ctx: &egui::Context, ui: &mut egui::Ui) {
    let p = palette(ctx);
    heading(
        ui,
        "Welcome to MONORYX",
        "Pick your look and get playing in under a minute.",
    );

    let tile_corner = CornerRadius::same(control_radius(ctx).max(8));
    for (icon_index, (_icon, title, detail)) in INTRO_FEATURES.iter().enumerate() {
        egui::Frame::new()
            .fill(p.elevated2)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(tile_corner)
            .inner_margin(egui::Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (badge_rect, _) =
                        ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::hover());
                    ui.painter().rect_filled(
                        badge_rect,
                        CornerRadius::same(7),
                        p.elevated.lerp_to_gamma(p.accent, 0.16),
                    );
                    let bc = badge_rect.center();
                    match icon_index {
                        0 => {
                            let r = 7.0;
                            ui.painter().add(egui::Shape::convex_polygon(
                                vec![
                                    egui::pos2(bc.x, bc.y - r),
                                    egui::pos2(bc.x + r * 0.3, bc.y - r * 0.3),
                                    egui::pos2(bc.x + r, bc.y),
                                    egui::pos2(bc.x + r * 0.3, bc.y + r * 0.3),
                                    egui::pos2(bc.x, bc.y + r),
                                    egui::pos2(bc.x - r * 0.3, bc.y + r * 0.3),
                                    egui::pos2(bc.x - r, bc.y),
                                    egui::pos2(bc.x - r * 0.3, bc.y - r * 0.3),
                                ],
                                p.accent,
                                Stroke::NONE,
                            ));
                        }
                        1 => {
                            ui.painter().add(egui::Shape::convex_polygon(
                                vec![
                                    egui::pos2(bc.x + 2.5, bc.y - 8.0),
                                    egui::pos2(bc.x - 3.5, bc.y + 1.5),
                                    egui::pos2(bc.x - 0.5, bc.y + 1.5),
                                    egui::pos2(bc.x - 2.5, bc.y + 8.0),
                                    egui::pos2(bc.x + 3.5, bc.y - 1.5),
                                    egui::pos2(bc.x + 0.5, bc.y - 1.5),
                                ],
                                p.accent,
                                Stroke::NONE,
                            ));
                        }
                        _ => {
                            ui.painter().circle_filled(bc, 5.5, p.accent);
                            ui.painter().circle_filled(
                                bc + egui::vec2(-1.5, -1.5),
                                1.8,
                                p.elevated2,
                            );
                        }
                    }
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(*title)
                                .size(type_scale::LABEL)
                                .strong()
                                .color(p.text),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(*detail)
                                    .size(type_scale::MICRO)
                                    .color(p.text2),
                            )
                            .wrap(),
                        );
                    });
                });
            });
        ui.add_space(6.0);
    }

    ui.add_space(6.0);
    ui.label(
        RichText::new("THEME & INTERFACE STYLE")
            .size(type_scale::MICRO)
            .strong()
            .color(p.muted),
    );
    ui.add_space(5.0);

    let mut appearance_changed = false;
    let chip_gap = 5.0_f32;
    let chip_w = ((ui.available_width() - chip_gap * (QUICK_THEMES.len() as f32 - 1.0))
        / QUICK_THEMES.len() as f32)
        .floor()
        .clamp(58.0, 74.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(chip_gap, 5.0);
        for (theme, label) in QUICK_THEMES {
            let selected = state.config.theme == theme;
            let tp = palette_for(theme);
            let (chip_rect, resp) =
                ui.allocate_exact_size(egui::vec2(chip_w, 28.0), egui::Sense::click());
            let fill = if selected {
                p.elevated2.lerp_to_gamma(p.accent, 0.18)
            } else if resp.hovered() {
                p.hover
            } else {
                p.elevated2
            };
            let stroke = if selected {
                Stroke::new(1.5_f32, p.accent)
            } else {
                Stroke::new(1.0_f32, p.border)
            };
            ui.painter()
                .rect(chip_rect, 8, fill, stroke, egui::StrokeKind::Inside);
            let dot_center = egui::pos2(chip_rect.left() + 11.0, chip_rect.center().y);
            ui.painter().circle_filled(dot_center, 5.0, tp.bg);
            ui.painter().circle_filled(dot_center, 2.8, tp.accent);
            ui.painter()
                .circle_stroke(dot_center, 5.0, Stroke::new(1.0_f32, tp.border));
            ui.painter().text(
                egui::pos2(chip_rect.left() + 21.0, chip_rect.center().y),
                egui::Align2::LEFT_CENTER,
                label,
                egui::FontId::proportional(type_scale::MICRO),
                if selected { p.text } else { p.text2 },
            );
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.on_hover_text(theme.label()).clicked() {
                state.config.theme = theme;
                appearance_changed = true;
            }
        }
    });

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Home style:")
                .size(type_scale::MICRO)
                .color(p.muted),
        );
        for style in UiStyle::all() {
            if pill_tab_button(ui, style.label(), state.config.ui_style == style)
                .on_hover_text(style.hint())
                .clicked()
            {
                state.config.ui_style = style;
                appearance_changed = true;
            }
        }
    });

    if appearance_changed {
        crate::ui::theme::apply_appearance(
            ctx,
            state.config.theme,
            state.config.custom_accent,
            state.config.ui_style,
            state.config.ui_density,
            &state.config.font,
            state.config.font_scale,
            &state.paths.fonts_dir(),
        );
        state.save_config();
    }
}

fn username(state: &mut AppState, ui: &mut egui::Ui) {
    if state.onboarding_use_microsoft {
        heading(
            ui,
            "Sign in with Microsoft",
            "Use your official Microsoft account to join multiplayer servers and sync skins.",
        );
    } else {
        heading(
            ui,
            "Choose an offline username",
            "Works for singleplayer and offline-mode servers. You can add a Microsoft account later.",
        );
    }

    ui.horizontal(|ui| {
        let offline = !state.onboarding_use_microsoft;
        if pill_tab_button(ui, "Play Offline", offline).clicked() && state.onboarding_use_microsoft
        {
            state.onboarding_use_microsoft = false;
            state.cancel_microsoft_login();
            state.onboarding_error.clear();
        }
        if pill_tab_button(ui, "Sign in with Microsoft", state.onboarding_use_microsoft).clicked()
            && !state.onboarding_use_microsoft
        {
            state.onboarding_use_microsoft = true;
            state.onboarding_error.clear();
            if !state.ms_login_loading
                && state.ms_device_code.is_none()
                && state.config.microsoft_profile.is_none()
            {
                state.start_microsoft_login();
            }
        }
    });

    ui.add_space(12.0);

    if state.onboarding_use_microsoft {
        microsoft_flow(state, ui);
    } else {
        offline_flow(state, ui);
    }
}

fn companion_preview_card(
    state: &mut AppState,
    ui: &mut egui::Ui,
    username: &str,
    is_microsoft: bool,
) {
    let p = palette(ui.ctx());
    let display_name = if username.trim().is_empty() {
        "Explorer"
    } else {
        username.trim()
    };
    let companion =
        crate::ui::tour::active_companion(display_name, state.config.companion_choice.as_deref());
    let corner = CornerRadius::same(control_radius(ui.ctx()).max(8));

    egui::Frame::new()
        .fill(p.elevated2)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(corner)
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (avatar_rect, _) =
                    ui.allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::hover());
                let _ = is_microsoft;
                crate::ui::components::draw_companion_avatar(
                    ui.painter(),
                    avatar_rect,
                    companion.species,
                    companion.accent,
                    crate::ui::tour::seasonal_accessory_key_today(),
                );
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("Meet {}", companion.name))
                                .size(type_scale::LABEL)
                                .strong()
                                .color(p.text),
                        );
                        badge_accent(ui, companion.archetype);
                        badge(ui, companion.group_badge);
                    });
                    ui.label(
                        RichText::new(format!(
                            "{} · matched from \"{display_name}\". Pick anyone you like instead.",
                            companion.group_name
                        ))
                        .size(type_scale::MICRO)
                        .color(p.text2),
                    );
                });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for candidate in crate::ui::tour::all_companions() {
                    if pill_tab_button(ui, candidate.name, candidate.name == companion.name)
                        .clicked()
                    {
                        state.config.companion_choice = Some(candidate.name.to_string());
                    }
                }
            });
        });
}

fn microsoft_flow(state: &mut AppState, ui: &mut egui::Ui) {
    let p = palette(ui.ctx());
    let microsoft_username = state
        .config
        .microsoft_profile
        .as_ref()
        .map(|profile| profile.username.clone());
    if let Some(username) = microsoft_username {
        provider_card(ui, &username, "Microsoft Account", "Connected");
        ui.add_space(8.0);
        companion_preview_card(state, ui, &username, true);
        ui.add_space(8.0);
        if ui.button("Sign into different account").clicked() {
            state.config.microsoft_profile = None;
            state.config.use_microsoft_auth = false;
            state.start_microsoft_login();
            return;
        }
        ui.add_space(8.0);
        return;
    }

    if let Some(code) = state.ms_device_code.clone() {
        egui::Frame::new()
            .fill(p.elevated2)
            .stroke(Stroke::new(1.0_f32, p.accent))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Microsoft Device Login Flow")
                        .size(14.0)
                        .strong()
                        .color(p.text),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("1. Open in browser:")
                            .size(12.5)
                            .color(p.text2),
                    );
                    let uri = if code.verification_uri.trim().is_empty() {
                        "https://www.microsoft.com/link"
                    } else {
                        code.verification_uri.as_str()
                    };
                    if ui.button("microsoft.com/link").on_hover_text(uri).clicked() {
                        let _ = open::that(uri);
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("2. Enter Code:").size(12.5).color(p.text2));
                    ui.label(
                        RichText::new(&code.user_code)
                            .size(16.0)
                            .strong()
                            .monospace()
                            .color(p.info),
                    );
                    if ui.button("Copy Code").clicked() {
                        ui.ctx().copy_text(code.user_code.clone());
                        state.notify("Code copied to clipboard!");
                    }
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(
                        RichText::new("Waiting for sign-in approval in browser...")
                            .size(12.0)
                            .color(p.muted),
                    );
                    if ui.button("Cancel").clicked() {
                        state.cancel_microsoft_login();
                    }
                });
            });
    } else if state.ms_login_loading {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(
                RichText::new("Requesting Microsoft login code...")
                    .size(12.5)
                    .color(p.text2),
            );
            if ui.button("Cancel").clicked() {
                state.cancel_microsoft_login();
            }
        });
    } else {
        ui.horizontal(|ui| {
            if crate::ui::components::primary_button(ui, "Sign in with Microsoft").clicked() {
                state.start_microsoft_login();
            }
        });
    }

    if let Some(err) = &state.ms_login_error {
        ui.add_space(8.0);
        ui.label(
            RichText::new(format!("Error: {err}"))
                .size(12.0)
                .color(p.danger),
        );
        ui.add_space(4.0);
        if ui.button("Try Again").clicked() {
            state.start_microsoft_login();
        }
    }

    if !state.onboarding_error.is_empty() {
        ui.add_space(8.0);
        ui.label(
            RichText::new(&state.onboarding_error)
                .size(12.0)
                .color(p.danger),
        );
    }

    ui.add_space(14.0);
}

fn onboarding_content_key(state: &AppState, step: usize) -> u64 {
    let mut key = (step as u64) << 8;
    if state.onboarding_use_microsoft {
        key |= 1 << 6;
        if state.ms_login_loading {
            key |= 1 << 5;
        }
        if state.ms_device_code.is_some() {
            key |= 1 << 4;
        }
        if state.ms_login_error.is_some() {
            key |= 1 << 3;
        }
    }
    if !state.onboarding_error.is_empty() {
        key |= 1 << 2;
    }
    key
}

fn offline_flow(state: &mut AppState, ui: &mut egui::Ui) {
    let p = palette(ui.ctx());
    crate::ui::components::field_label(ui, "Username");
    crate::ui::components::limited_text_edit(
        ui,
        "onboarding-username",
        &mut state.onboarding_user,
        crate::ui::components::limits::USERNAME,
        "3 to 16 letters, numbers or _",
    );
    ui.add_space(8.0);
    let preview_name: String = if state.onboarding_user.trim().is_empty() {
        state
            .config
            .profile
            .as_ref()
            .map(|p| p.username.clone())
            .unwrap_or_else(|| "Explorer".to_string())
    } else {
        state.onboarding_user.trim().to_string()
    };
    companion_preview_card(state, ui, &preview_name, false);
    if !state.onboarding_error.is_empty() {
        ui.add_space(8.0);
        ui.label(RichText::new(&state.onboarding_error).color(p.danger));
    }
    ui.add_space(10.0);
}

pub fn complete_onboarding(state: &mut AppState, ctx: &egui::Context) -> bool {
    if !state.onboarding_mem_auto {
        match state.onboarding_mem_max.trim().parse::<u64>() {
            Ok(value) if value >= 512 => {
                if let Err(error) = crate::utils::system::validate_memory(
                    state.config.memory.min_mb.min(value),
                    value,
                ) {
                    state.onboarding_error = error;
                    return false;
                }
                state.config.memory.min_mb = state.config.memory.min_mb.min(value);
                state.config.memory.max_mb = value;
            }
            _ => {
                state.onboarding_error = "Choose at least 0.5 GB of game memory.".to_string();
                return false;
            }
        }
    } else {
        state.config.memory.max_mb = crate::utils::system::default_max_memory_mb();
    }
    if state.config.profile.is_none() {
        if let Some(ms) = &state.config.microsoft_profile {
            if let Ok(off) = crate::account::offline::OfflineProfile::new(&ms.username) {
                state.config.profile = Some(off);
            }
        }
    }
    state.onboarding_error.clear();
    state.config.completed_onboarding = true;
    if state.onboarding_start_tour {
        state.config.completed_tour = false;
        state.tour_active = true;
        state.tour_step = 0;
    } else {
        state.config.completed_tour = true;
        state.tour_active = false;
        state.tour_step = 0;
    }
    state.save_config();
    state.page = crate::app::events::Page::Home;

    if state.config.start_maximized {
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
    } else {
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
            state.config.window_width.clamp(850.0, 2560.0),
            state.config.window_height.clamp(560.0, 1440.0),
        )));
    }
    state.notify("Welcome to MONORYX");
    true
}

fn defaults(state: &mut AppState, ui: &mut egui::Ui) {
    let p = palette(ui.ctx());
    heading(
        ui,
        "Launcher defaults",
        "Everything here can be changed later in Settings.",
    );

    ui.checkbox(
        &mut state.onboarding_mem_auto,
        RichText::new("Automatic memory").strong().color(p.text),
    );
    if state.onboarding_mem_auto {
        ui.label(
            RichText::new(format!(
                "{:.1} GB recommended for this system",
                crate::utils::system::default_max_memory_mb() as f64 / 1024.0
            ))
            .size(type_scale::CAPTION)
            .color(p.text2),
        );
    } else {
        ui.add_space(4.0);
        crate::ui::components::field_label(ui, "Game memory (GB)");
        let mut memory = state.onboarding_mem_max.parse::<u64>().unwrap_or(3072) as f64 / 1024.0;
        if ui
            .add(
                egui::DragValue::new(&mut memory)
                    .range(0.5..=64.0)
                    .speed(0.25)
                    .suffix(" GB"),
            )
            .changed()
        {
            state.onboarding_mem_max = ((memory * 1024.0).round() as u64).to_string();
        }
    }

    ui.add_space(12.0);

    ui.label(RichText::new("Java runtime").strong().color(p.text));
    ui.label(
        RichText::new("Automatic (Temurin) — downloaded only when needed.")
            .size(type_scale::CAPTION)
            .color(p.text2),
    );

    ui.add_space(12.0);

    ui.label(RichText::new("GPU preference").strong().color(p.text));
    ui.add_space(2.0);
    ui.add_enabled_ui(cfg!(target_os = "windows"), |ui| {
        egui::ComboBox::from_id_salt("onboarding-gpu-preference")
            .selected_text(state.config.gpu_preference.as_str())
            .show_ui(ui, |ui| {
                for value in [
                    crate::config::GpuPreference::System,
                    crate::config::GpuPreference::HighPerformance,
                    crate::config::GpuPreference::PowerSaving,
                ] {
                    ui.selectable_value(&mut state.config.gpu_preference, value, value.as_str());
                }
            });
    });
    ui.label(
        RichText::new("Windows only. System default lets Windows choose the GPU.")
            .size(type_scale::CAPTION)
            .color(p.text2),
    );

    ui.add_space(12.0);
    let guide_name = state
        .config
        .active_account_ref()
        .map(|acc| acc.username().to_string())
        .unwrap_or_else(|| state.onboarding_user.clone());
    let companion = crate::ui::tour::companion_for_username(&guide_name);
    ui.checkbox(
        &mut state.onboarding_start_tour,
        RichText::new(format!(
            "Start quick guided tour with {} (skippable anytime)",
            companion.name
        ))
        .strong()
        .color(p.text),
    );

    if !state.onboarding_error.is_empty() {
        ui.add_space(8.0);
        ui.label(RichText::new(&state.onboarding_error).color(p.danger));
    }
}

fn onboarding_footer(state: &mut AppState, ui: &mut egui::Ui, step: usize) {
    if step == 0 {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::ui::components::primary_button(ui, "Continue").clicked() {
                    state.onboarding_step = 1;
                }
            });
        });
        return;
    }
    ui.horizontal(|ui| {
        let (back, next) = button_row(
            ui,
            "Back",
            if step == 2 {
                "Open MONORYX"
            } else {
                "Continue"
            },
            crate::ui::components::Tone::Primary,
        );
        if back.clicked() {
            state.cancel_microsoft_login();
            state.onboarding_step = (step - 1) as u32;
        }
        if next.clicked() {
            match step {
                0 => state.onboarding_step = 1,
                1 if state.onboarding_use_microsoft => {
                    if state.config.microsoft_profile.is_some() {
                        state.config.use_microsoft_auth = true;
                        state.onboarding_step = 2;
                    } else {
                        state.onboarding_error =
                            "Finish signing in, or choose Play Offline.".into();
                    }
                }
                1 => {
                    match crate::account::offline::OfflineProfile::new(state.onboarding_user.trim())
                    {
                        Ok(profile) => {
                            state.config.profile = Some(profile);
                            state.config.use_microsoft_auth = false;
                            state.onboarding_error.clear();
                            state.onboarding_step = 2;
                        }
                        Err(error) => state.onboarding_error = error.user_message(),
                    }
                }
                _ => {
                    let _ = complete_onboarding(state, ui.ctx());
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find_label_point(output: &egui::FullOutput, label: &str) -> egui::Pos2 {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text.as_str() == label => {
                    Some(text.pos + egui::vec2(3.0, 9.0))
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("no button labelled {label:?} was rendered"))
    }

    struct Harness {
        state: AppState,
        ctx: egui::Context,
    }

    impl Harness {
        fn new(step: u32, username: &str) -> Self {
            let ctx = egui::Context::default();
            crate::ui::theme::apply_theme(&ctx);
            let temp = tempfile::tempdir().unwrap();
            let paths = crate::storage::paths::MonoryxPaths::new(temp.path().into());
            let cc = eframe::CreationContext::_new_kittest(ctx.clone());
            let mut state = AppState::new_for_preview(&cc, paths);
            state.onboarding_step = step;
            state.onboarding_user = username.to_string();
            Self { state, ctx }
        }

        fn frame(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
            self.ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(880.0, 660.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        show(&mut self.state, ctx, ui);
                    });
                },
            )
        }

        fn click(&mut self, label: &str) -> u32 {
            let output = self.frame(Vec::new());
            let at = find_label_point(&output, label);
            self.frame(vec![
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::default(),
                },
            ]);
            self.frame(vec![egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::default(),
            }]);
            self.state.onboarding_step
        }
    }

    #[test]
    fn intro_continue_button_advances_to_the_username_step() {
        let mut h = Harness::new(0, "");
        assert_eq!(h.click("Continue"), 1);
        assert_eq!(h.state.page, crate::app::events::Page::Onboarding);
    }

    #[test]
    fn intro_theme_picker_switches_theme_live() {
        let mut h = Harness::new(0, "");
        assert_eq!(h.state.config.theme, ThemeKind::seasonal_default_today());
        h.click("Paper");
        assert_eq!(h.state.config.theme, ThemeKind::PaperLight);
        h.click("Studio");
        assert_eq!(h.state.config.ui_style, UiStyle::Studio);
    }

    #[test]
    fn username_step_advance_requires_a_valid_name() {
        let mut h = Harness::new(1, "ab");
        assert_eq!(
            h.click("Continue"),
            1,
            "a 2-character name must not advance"
        );
        assert!(!h.state.onboarding_error.is_empty());

        let mut h = Harness::new(1, "Not_Subaka");
        assert_eq!(h.click("Continue"), 2);
        assert_eq!(
            h.state.config.profile.as_ref().map(|p| p.username.as_str()),
            Some("Not_Subaka")
        );
    }

    #[test]
    fn back_returns_to_the_previous_step() {
        let mut h = Harness::new(1, "Not_Subaka");
        assert_eq!(h.click("Back"), 0);
        let mut h = Harness::new(2, "Not_Subaka");
        assert_eq!(h.click("Back"), 1);
    }

    #[test]
    fn finishing_the_wizard_lands_on_home_and_starts_tour_by_default() {
        let mut h = Harness::new(2, "Not_Subaka");
        assert_eq!(
            h.click("Open MONORYX"),
            2,
            "step stays put, it completes instead"
        );
        assert!(h.state.config.completed_onboarding);
        assert!(h.state.tour_active);
        assert_eq!(h.state.page, crate::app::events::Page::Home);
    }

    #[test]
    fn finishing_the_wizard_respects_skipped_tour_checkbox() {
        let mut h = Harness::new(2, "Not_Subaka");
        h.state.onboarding_start_tour = false;
        h.click("Open MONORYX");
        assert!(h.state.config.completed_onboarding);
        assert!(!h.state.tour_active);
        assert!(h.state.config.completed_tour);
    }

    #[test]
    fn switching_to_microsoft_and_completing_login() {
        let mut h = Harness::new(1, "");
        assert!(!h.state.onboarding_use_microsoft);
        h.click("Sign in with Microsoft");
        assert!(h.state.onboarding_use_microsoft);

        h.state.config.microsoft_profile = Some(crate::account::microsoft::MicrosoftProfile {
            username: "SteveOnline".into(),
            uuid: uuid::Uuid::nil(),
            access_token: "token".into(),
            refresh_token: "refresh".into(),
            expires_at: 0,
        });
        h.state.config.use_microsoft_auth = true;
        assert_eq!(h.click("Continue"), 2);
    }

    #[test]
    fn switching_back_to_offline_from_microsoft() {
        let mut h = Harness::new(1, "Steve");
        h.state.config.use_microsoft_auth = true;
        h.click("Sign in with Microsoft");
        assert!(h.state.onboarding_use_microsoft);
        h.click("Play Offline");
        assert!(!h.state.onboarding_use_microsoft);
        assert_eq!(h.click("Continue"), 2);
        assert!(!h.state.config.use_microsoft_auth);
        assert_eq!(
            h.state.config.profile.as_ref().map(|p| p.username.as_str()),
            Some("Steve")
        );
    }

    #[test]
    fn microsoft_step_continue_without_login_shows_error() {
        let mut h = Harness::new(1, "");
        h.click("Sign in with Microsoft");
        assert!(h.state.onboarding_use_microsoft);
        assert_eq!(h.click("Continue"), 1);
        assert_eq!(
            h.state.onboarding_error,
            "Finish signing in, or choose Play Offline."
        );
    }

    #[test]
    fn microsoft_device_code_cancel_clears_state() {
        let mut h = Harness::new(1, "");
        h.click("Sign in with Microsoft");
        h.state.ms_login_loading = true;
        h.state.ms_device_code = Some(crate::account::microsoft::DeviceCodeResponse {
            device_code: "dev123".into(),
            user_code: "ABCD-EFGH".into(),
            verification_uri: "https://microsoft.com/link".into(),
            expires_in: 900,
            interval: 5,
            message: None,
        });
        h.click("Cancel");
        assert!(!h.state.ms_login_loading);
        assert!(h.state.ms_device_code.is_none());
    }

    #[test]
    fn defaults_step_custom_memory_validation() {
        let mut h = Harness::new(2, "Steve");
        h.state.onboarding_mem_auto = false;
        h.state.onboarding_mem_max = "256".to_string();
        assert!(!complete_onboarding(&mut h.state, &h.ctx));
        assert!(!h.state.config.completed_onboarding);
        assert!(h.state.onboarding_error.contains("0.5 GB"));

        h.state.onboarding_mem_max = "4096".to_string();
        h.click("Open MONORYX");
        assert!(h.state.config.completed_onboarding);
        assert_eq!(h.state.config.memory.max_mb, 4096);
    }

    #[test]
    fn defaults_step_auto_memory_resets_custom_mb() {
        let mut h = Harness::new(2, "Steve");
        h.state.config.memory.max_mb = 9999;
        h.state.onboarding_mem_auto = true;
        h.click("Open MONORYX");
        assert!(h.state.config.completed_onboarding);
        assert_eq!(
            h.state.config.memory.max_mb,
            crate::utils::system::default_max_memory_mb()
        );
    }

    #[test]
    fn reset_background_clears_texture_cache() {
        let ctx = egui::Context::default();
        let released_id = egui::Id::new("onboarding-background-released");
        let id = background_id();
        ctx.data_mut(|d| {
            d.insert_temp(released_id, true);
        });
        assert!(ctx.data(|d| d.get_temp::<bool>(released_id).unwrap_or(false)));
        reset_background(&ctx);
        assert!(!ctx.data(|d| d.get_temp::<bool>(released_id).unwrap_or(false)));
        assert!(ctx.data(|d| d.get_temp::<egui::TextureHandle>(id).is_none()));
    }
}
