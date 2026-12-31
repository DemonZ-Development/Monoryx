use crate::app::{events::Page, state::AppState};
use crate::instance::InstanceConfig;
use crate::ui::components::{
    badge, card_frame, compact_search_field, draw_instance_banner, draw_rounded_cover_image,
    format_last_played, hero_card_frame, open_folder_split_button, page_header, primary_gloss,
    render_instance_thumbnail, square_action_button, square_button, square_primary_button, stat,
    thin_progress, Tone,
};
use crate::ui::theme::{
    card_radius, control_corner, control_radius, is_studio, metrics, palette, type_scale,
};
use egui::{Color32, CornerRadius, RichText, Stroke};

pub fn show(state: &mut AppState, ctx: &egui::Context, ui: &mut egui::Ui) {
    const MAX_COLUMN_WIDTH: f32 = 1440.0;
    let extra = ui.available_width() - MAX_COLUMN_WIDTH;
    if extra <= 16.0 {
        show_inner(state, ctx, ui);
        return;
    }
    let pad = (extra * 0.5).floor();
    ui.horizontal_top(|ui| {
        ui.add_space(pad);
        ui.allocate_ui_with_layout(
            egui::vec2(MAX_COLUMN_WIDTH, 0.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.set_width(MAX_COLUMN_WIDTH);
                show_inner(state, ctx, ui);
            },
        );
    });
}

fn show_inner(state: &mut AppState, ctx: &egui::Context, ui: &mut egui::Ui) {
    let p = palette(ctx);
    let studio = is_studio(ctx);
    if !studio {
        page_header(ui, "Home", "Pick an instance and jump back in.");
    }
    if !state.last_exit.is_empty() {
        card_frame(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("The last game session ended unexpectedly.").color(p.warning),
                );
                if square_action_button(ui, "View logs").clicked() {
                    state.set_page(Page::Logs);
                }
                if square_action_button(ui, "Dismiss").clicked() {
                    state.last_exit.clear();
                }
            });
        });
        ui.add_space(10.0);
    }
    let Some(cfg) = state.selected() else {
        hero_card_frame(ui, |ui| {
            ui.label(
                RichText::new("Let's set up your first game")
                    .size(22.0)
                    .color(p.text),
            );
            ui.label(
                RichText::new(
                    "An instance keeps a Minecraft version, its worlds, and its mods together.",
                )
                .color(p.text2),
            );
            ui.add_space(12.0);
            if square_primary_button(ui, "Create an instance").clicked() {
                crate::ui::pages::instances::open_new_dialog(state);
                state.set_page(Page::Instances);
            }
        });
        return;
    };
    state.ensure_home_recent_worlds(&cfg.id);

    if studio {
        studio_hero(state, &cfg, ui);
        ui.add_space(16.0);
        if ui.available_width() >= 920.0 {
            let total_w = ui.available_width();
            let spacing = 14.0_f32;
            let left_w = ((total_w - spacing) * 0.58).clamp(440.0, 760.0);
            let right_w = total_w - left_w - spacing;
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(left_w, 0.0),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        ui.set_max_width(left_w);
                        instance_list(state, ui);
                    },
                );
                ui.add_space(spacing);
                ui.allocate_ui_with_layout(
                    egui::vec2(right_w, 0.0),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        ui.set_max_width(right_w);
                        screenshots(state, &cfg, ui);
                        ui.add_space(10.0);
                        recent_worlds(state, ui);
                    },
                );
            });
        } else {
            instance_list(state, ui);
            ui.add_space(14.0);
            screenshots(state, &cfg, ui);
            ui.add_space(10.0);
            recent_worlds(state, ui);
        }
        return;
    }

    if ui.available_width() >= 900.0 {
        let total_w = ui.available_width();
        let spacing = 14.0_f32;
        let left_w = ((total_w - spacing) * 0.52).clamp(440.0, 680.0);
        let right_w = total_w - left_w - spacing;
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(left_w, 0.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.set_max_width(left_w);
                    selected_instance(state, &cfg, ui);
                    ui.add_space(14.0);
                    instance_list(state, ui);
                },
            );
            ui.add_space(spacing);
            ui.allocate_ui_with_layout(
                egui::vec2(right_w, 0.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.set_max_width(right_w);
                    screenshots(state, &cfg, ui);
                    ui.add_space(10.0);
                    recent_worlds(state, ui);
                },
            );
        });
    } else {
        selected_instance(state, &cfg, ui);
        ui.add_space(12.0);
        instance_list(state, ui);
        ui.add_space(18.0);
        screenshots(state, &cfg, ui);
        ui.add_space(10.0);
        recent_worlds(state, ui);
    }
}

fn selection_border(ctx: &egui::Context, p: crate::ui::theme::Palette, selected: bool) -> Color32 {
    if selected {
        if crate::ui::theme::current_theme(ctx) == crate::config::ThemeKind::Christmas {
            Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 150)
        } else {
            p.accent
        }
    } else {
        p.border
    }
}

fn draw_instance_avatar(state: &mut AppState, ui: &mut egui::Ui, cfg: &InstanceConfig, size: f32) {
    state.ensure_instance_icon(&cfg.id);
    if let Some(tex) = state.instance_icons.get(&cfg.id) {
        ui.add(
            egui::Image::new((tex.id(), egui::vec2(size, size)))
                .corner_radius(CornerRadius::same(if is_studio(ui.ctx()) { 12 } else { 8 })),
        );
        return;
    }
    let corner = CornerRadius::same(if is_studio(ui.ctx()) { 12 } else { 8 });
    let shot = state
        .screenshots
        .iter()
        .find(|shot| shot.instance_id == cfg.id)
        .map(|shot| shot.path.clone());
    if let Some(path) = shot {
        state.ensure_screenshot_thumb(&path);
        if let Some(tex) = state.screenshot_thumbnails.get(&path).cloned() {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
            draw_rounded_cover_image(ui.painter(), rect, &tex, 0.5, 0.5, corner);
            ui.painter().rect_stroke(
                rect,
                corner,
                Stroke::new(1.0_f32, palette(ui.ctx()).border),
                egui::StrokeKind::Inside,
            );
            return;
        }
    }
    render_instance_thumbnail(ui, size, &cfg.name, cfg.loader_badge(), false);
}

fn studio_hero(state: &mut AppState, cfg: &InstanceConfig, ui: &mut egui::Ui) {
    let p = palette(ui.ctx());
    let running = state.playing.get(&cfg.id).copied().unwrap_or(false);
    let installing = state.busy_install.contains_key(&cfg.id);
    let eco = cfg.boost_mode.unwrap_or(state.config.boost_mode);
    let radius = CornerRadius::same(metrics::STUDIO_CARD_RADIUS);

    let hero_shot = state
        .screenshots
        .iter()
        .find(|s| s.instance_id == cfg.id)
        .map(|s| s.path.clone());
    if let Some(path) = &hero_shot {
        state.ensure_screenshot_thumb(path);
    }
    let hero_tex = hero_shot
        .as_ref()
        .and_then(|path| state.screenshot_thumbnails.get(path).cloned());

    let frame_resp = egui::Frame::new()
        .fill(p.elevated)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(radius)
        .inner_margin(egui::Margin::same(0))
        .show(ui, |ui| {
            let banner_w = ui.available_width();
            let banner_h = 124.0_f32;
            let (banner_rect, _) =
                ui.allocate_exact_size(egui::vec2(banner_w, banner_h), egui::Sense::hover());
            let top_corners = CornerRadius {
                nw: metrics::STUDIO_CARD_RADIUS,
                ne: metrics::STUDIO_CARD_RADIUS,
                sw: 0,
                se: 0,
            };
            let painter = ui.painter().with_clip_rect(banner_rect);
            if let Some(tex) = hero_tex {
                let native = tex.size_vec2();
                let scale = (banner_rect.width() / native.x).max(banner_rect.height() / native.y);
                let draw_rect = egui::Rect::from_center_size(banner_rect.center(), native * scale);
                painter.image(
                    tex.id(),
                    draw_rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
                let scrim = if p.is_light {
                    Color32::from_rgba_unmultiplied(15, 20, 32, 118)
                } else {
                    Color32::from_rgba_unmultiplied(10, 12, 18, 138)
                };
                painter.rect_filled(banner_rect, top_corners, scrim);
            } else {
                painter.rect_filled(banner_rect, top_corners, p.elevated2);
                let glow_center = egui::pos2(
                    banner_rect.left() + banner_rect.width() * 0.22,
                    banner_rect.top() + banner_rect.height() * 0.15,
                );
                painter.circle_filled(
                    glow_center,
                    banner_rect.width() * 0.34,
                    p.accent
                        .gamma_multiply(if p.is_light { 0.18 } else { 0.22 }),
                );
                let glow2_center = egui::pos2(
                    banner_rect.right() - banner_rect.width() * 0.14,
                    banner_rect.bottom(),
                );
                painter.circle_filled(
                    glow2_center,
                    banner_rect.width() * 0.26,
                    p.accent_hover
                        .gamma_multiply(if p.is_light { 0.12 } else { 0.14 }),
                );
            }

            let over_text = if hero_shot.is_some() {
                Color32::from_rgb(246, 248, 252)
            } else {
                p.text
            };
            let over_sub = if hero_shot.is_some() {
                Color32::from_rgb(212, 218, 232)
            } else {
                p.text2
            };

            let inner_banner = banner_rect.shrink2(egui::vec2(20.0, 16.0));
            let mut banner_ui = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt(("studio-hero-banner", &cfg.id))
                    .max_rect(inner_banner),
            );
            banner_ui.horizontal_centered(|ui| {
                draw_instance_avatar(state, ui, cfg, 60.0);
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(&cfg.name)
                                .size(24.0)
                                .strong()
                                .color(over_text),
                        );
                        if eco {
                            crate::ui::components::badge_boost(ui, "Eco Mode");
                        }
                        if running || installing {
                            let (status_text, dot_color) = if running {
                                ("• Running", Color32::from_rgb(34, 197, 94))
                            } else {
                                ("• Preparing", Color32::from_rgb(251, 146, 60))
                            };
                            ui.label(RichText::new(status_text).size(12.0).color(dot_color));
                        }
                    });
                    ui.label(
                        RichText::new(format!(
                            "Minecraft {} · {}",
                            cfg.minecraft_version,
                            cfg.loader_badge()
                        ))
                        .size(13.0)
                        .color(over_sub),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let pin_label = if cfg.pinned { "★ Pinned" } else { "☆ Pin" };
                    if crate::ui::components::secondary_button(ui, pin_label).clicked() {
                        state.toggle_pin_instance(&cfg.id);
                    }
                });
            });

            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(20, 14))
                .show(ui, |ui| {
                    let default_ram = ui.ctx().data_mut(|data| {
                        *data.get_temp_mut_or_insert_with(
                            egui::Id::new("home-default-memory"),
                            || {
                                (
                                    crate::utils::system::default_max_memory_mb(),
                                    crate::utils::system::default_boost_max_memory_mb(),
                                )
                            },
                        )
                    });
                    let ram = crate::utils::system::game_memory_limit_mb(
                        cfg.memory_max_mb,
                        eco,
                        default_ram.0,
                        default_ram.1,
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 24.0;
                        stat(
                            ui,
                            "Mods",
                            &state
                                .mod_counts
                                .get(&cfg.id)
                                .copied()
                                .unwrap_or(0)
                                .to_string(),
                        );
                        stat(ui, "Memory", &format!("{:.1} GB", ram as f64 / 1024.0));
                        stat(
                            ui,
                            "Last played",
                            &format_last_played(cfg.last_played_at.as_deref()),
                        );
                        stat(
                            ui,
                            "Playtime",
                            &crate::ui::theme::format_playtime(cfg.play_time_secs),
                        );
                        if state.instance_update_count() > 0 {
                            crate::ui::components::badge_accent(
                                ui,
                                &format!("{} update(s)", state.instance_update_count()),
                            );
                        }
                    });
                    ui.add_space(12.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.add_enabled_ui(!running && !installing, |ui| {
                            let play_text = if running {
                                "Game is running"
                            } else if installing {
                                "Preparing..."
                            } else {
                                "▶ Play Minecraft"
                            };
                            let btn = ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(play_text)
                                            .size(14.5)
                                            .strong()
                                            .color(p.accent_text),
                                    )
                                    .fill(p.accent)
                                    .corner_radius(CornerRadius::same(control_radius(ui.ctx())))
                                    .min_size(egui::vec2(190.0, 40.0)),
                                )
                                .on_hover_cursor(egui::CursorIcon::PointingHand);
                            if btn.clicked() {
                                crate::app::tasks::play_instance(state, cfg.id.clone());
                            }
                            crate::ui::tour::register_anchor(
                                ui.ctx(),
                                crate::ui::tour::TourAnchor::HomePlay,
                                btn.rect,
                            );
                        });
                        let folder_resp = open_folder_split_button(
                            ui,
                            "studio-home-folder",
                            &state.instances.game_dir(&cfg.id),
                            None,
                            "Open Folder",
                        );
                        let _ = folder_resp;
                        if crate::ui::components::secondary_button(ui, "Mods & packs").clicked() {
                            state.set_page(Page::Library);
                        }
                        if crate::ui::components::secondary_button(ui, "Worlds & backups").clicked()
                        {
                            state.set_page(Page::Worlds);
                        }
                        if crate::ui::components::secondary_button(ui, "Instance settings")
                            .clicked()
                        {
                            state.edit_instance = Some(cfg.clone());
                        }
                    });
                    render_quick_join_servers(state, cfg, ui, running || installing);
                    render_playtime_sparkline(cfg, ui);
                    if let Some((phase, completed, total)) = state.busy_install.get(&cfg.id) {
                        ui.add_space(8.0);
                        thin_progress(
                            ui,
                            (*total > 1).then_some(*completed as f32 / *total as f32),
                        );
                        ui.label(
                            RichText::new(if *total > 1 {
                                format!("{phase} · {completed}/{total}")
                            } else {
                                phase.clone()
                            })
                            .size(12.0)
                            .color(p.text2),
                        );
                    }
                });
        });
    let r = frame_resp.response.rect;
    ui.painter().line_segment(
        [
            egui::pos2(r.left() + 14.0, r.top() + 1.0),
            egui::pos2(r.right() - 14.0, r.top() + 1.0),
        ],
        Stroke::new(
            1.0_f32,
            if p.is_light {
                Color32::from_white_alpha(150)
            } else {
                Color32::from_white_alpha(26)
            },
        ),
    );
}

fn render_quick_join_servers(
    state: &mut AppState,
    cfg: &InstanceConfig,
    ui: &mut egui::Ui,
    busy: bool,
) {
    let p = palette(ui.ctx());
    if !state.saved_servers.contains_key(&cfg.id) {
        state.refresh_saved_servers(&cfg.id);
    }
    let servers: Vec<_> = state
        .saved_servers
        .get(&cfg.id)
        .map(|list| list.iter().take(4).cloned().collect())
        .unwrap_or_default();
    if servers.is_empty() {
        return;
    }
    ui.add_space(10.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("Quick join:")
                .size(type_scale::MICRO)
                .strong()
                .color(p.muted),
        );
        for server in &servers {
            let pt = cfg.server_playtime(&server.ip);
            let label = if pt >= 60 {
                format!(
                    "▶ {} · {}",
                    server.name,
                    crate::ui::theme::format_playtime(pt)
                )
            } else {
                format!("▶ {}", server.name)
            };
            ui.add_enabled_ui(!busy, |ui| {
                if crate::ui::components::button_with_corner(
                    ui,
                    &label,
                    Tone::Secondary,
                    egui::vec2(0.0, 26.0),
                    CornerRadius::same(13),
                )
                .on_hover_text(format!("Direct join {} ({})", server.name, server.ip))
                .clicked()
                {
                    crate::app::tasks::play_instance_server(
                        state,
                        cfg.id.clone(),
                        server.ip.clone(),
                    );
                }
            });
        }
        if crate::ui::components::button_with_corner(
            ui,
            "All servers →",
            Tone::Ghost,
            egui::vec2(0.0, 26.0),
            CornerRadius::same(13),
        )
        .clicked()
        {
            state.set_page(Page::Servers);
        }
    });
}

fn render_playtime_sparkline(cfg: &InstanceConfig, ui: &mut egui::Ui) {
    if cfg.recent_sessions.is_empty() {
        return;
    }
    let p = palette(ui.ctx());
    let sessions: Vec<_> = cfg.recent_sessions.iter().rev().take(10).rev().collect();
    let max_secs = sessions
        .iter()
        .map(|s| s.duration_secs)
        .max()
        .unwrap_or(1)
        .max(60);

    ui.add_space(10.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("Recent sessions:")
                .size(type_scale::MICRO)
                .strong()
                .color(p.muted),
        );
        let bar_w = 8.0_f32;
        let gap = 3.0_f32;
        let total_w = sessions.len() as f32 * (bar_w + gap);
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(total_w, 20.0), egui::Sense::hover());
        for (idx, session) in sessions.iter().enumerate() {
            let frac = (session.duration_secs as f32 / max_secs as f32).clamp(0.18, 1.0);
            let h = (rect.height() * frac).max(4.0);
            let x = rect.left() + idx as f32 * (bar_w + gap);
            let bar = egui::Rect::from_min_max(
                egui::pos2(x, rect.bottom() - h),
                egui::pos2(x + bar_w, rect.bottom()),
            );
            let alpha = if idx + 1 == sessions.len() { 235 } else { 155 };
            ui.painter().rect_filled(
                bar,
                2,
                Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), alpha),
            );
        }
        if let Some(last) = sessions.last() {
            let summary = match &last.target {
                Some(target) => format!(
                    "Last: {} ({target})",
                    crate::ui::theme::format_playtime(last.duration_secs)
                ),
                None => format!(
                    "Last: {}",
                    crate::ui::theme::format_playtime(last.duration_secs)
                ),
            };
            resp.on_hover_text(format!(
                "{} recorded sessions · {summary}",
                cfg.recent_sessions.len()
            ));
            ui.label(
                RichText::new(summary)
                    .size(type_scale::MICRO)
                    .color(p.text2),
            );
        }
    });
}

fn selected_instance(state: &mut AppState, cfg: &InstanceConfig, ui: &mut egui::Ui) {
    let p = palette(ui.ctx());
    let running = state.playing.get(&cfg.id).copied().unwrap_or(false);
    let installing = state.busy_install.contains_key(&cfg.id);
    let eco = cfg.boost_mode.unwrap_or(state.config.boost_mode);
    hero_card_frame(ui, |ui| {
        ui.set_min_height(230.0);
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.horizontal(|ui| {
            draw_instance_avatar(state, ui, cfg, 50.0);
            ui.add_space(10.0);
            let identity_width = (ui.available_width() - 110.0).max(120.0);
            ui.allocate_ui_with_layout(
                egui::vec2(identity_width, 50.0),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.set_width(identity_width);
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(&cfg.name).size(21.0).strong().color(p.text),
                            )
                            .truncate(),
                        )
                        .on_hover_text(&cfg.name);
                        if cfg.pinned {
                            ui.label(RichText::new("★").size(14.0).color(p.accent));
                        }
                        if eco {
                            crate::ui::components::badge_boost(ui, "Eco Mode");
                        }
                    });
                    ui.label(
                        RichText::new(format!(
                            "Minecraft {} · {}",
                            cfg.minecraft_version,
                            cfg.loader_badge()
                        ))
                        .size(12.0)
                        .color(p.text2),
                    );
                },
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.scope(|ui| {
                    let corner = control_corner(ui.ctx());
                    let widgets = &mut ui.style_mut().visuals.widgets;
                    widgets.inactive.corner_radius = corner;
                    widgets.hovered.corner_radius = corner;
                    widgets.active.corner_radius = corner;
                    widgets.open.corner_radius = corner;
                    let menu_resp = ui.menu_button("More", |ui| {
                        crate::ui::components::styled_menu(ui, |ui| {
                            if crate::ui::components::menu_item_button(
                                ui,
                                if cfg.pinned {
                                    "Unpin instance"
                                } else {
                                    "Pin instance"
                                },
                                false,
                            )
                            .clicked()
                            {
                                state.toggle_pin_instance(&cfg.id);
                                ui.close();
                            }
                            if crate::ui::components::menu_item_button(
                                ui,
                                "Open game folder",
                                false,
                            )
                            .clicked()
                            {
                                let _ = open::that(state.instances.game_dir(&cfg.id));
                                ui.close();
                            }
                            if crate::ui::components::menu_item_button(ui, "View logs", false)
                                .clicked()
                            {
                                state.set_page(Page::Logs);
                                ui.close();
                            }
                            ui.separator();
                            ui.add_enabled_ui(!running && !installing, |ui| {
                                if crate::ui::components::menu_item_button(
                                    ui,
                                    "Repair game files",
                                    false,
                                )
                                .on_hover_text(
                                    "Check and re-download missing or damaged game files.",
                                )
                                .clicked()
                                {
                                    crate::app::tasks::repair_instance(state, cfg.id.clone());
                                    ui.close();
                                }
                            });
                            if crate::ui::components::menu_item_button(
                                ui,
                                if eco {
                                    "Turn off Eco mode"
                                } else {
                                    "Turn on Eco mode"
                                },
                                false,
                            )
                            .on_hover_text(
                                "Eco mode uses less memory and may lower FPS in demanding worlds.",
                            )
                            .clicked()
                            {
                                state.toggle_boost();
                                ui.close();
                            }
                        });
                    });
                    menu_resp.response.on_hover_text("More instance options");
                });
                if running || installing {
                    ui.add_space(6.0);
                    let (status_text, dot_color) = if running {
                        ("• Running", Color32::from_rgb(34, 197, 94))
                    } else {
                        ("• Preparing", Color32::from_rgb(251, 146, 60))
                    };
                    ui.label(RichText::new(status_text).size(12.0).color(dot_color));
                }
            });
        });
        ui.add_space(10.0);
        let available_updates = state.instance_update_count();
        if state.updates_loading && state.updates_instance.as_deref() == Some(&cfg.id) {
            crate::ui::components::activity_indicator(ui, "Checking compatible updates…");
        }
        if available_updates > 0 {
            ui.horizontal_wrapped(|ui| {
                crate::ui::components::badge_accent(
                    ui,
                    &format!("{available_updates} compatible update(s)"),
                );
                if square_action_button(ui, "Review updates").clicked() {
                    state.set_page(Page::Library);
                }
            });
        }
        let default_ram = ui.ctx().data_mut(|data| {
            *data.get_temp_mut_or_insert_with(egui::Id::new("home-default-memory"), || {
                (
                    crate::utils::system::default_max_memory_mb(),
                    crate::utils::system::default_boost_max_memory_mb(),
                )
            })
        });
        let ram = crate::utils::system::game_memory_limit_mb(
            cfg.memory_max_mb,
            eco,
            default_ram.0,
            default_ram.1,
        );
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 22.0;
            stat(
                ui,
                "Mods",
                &state
                    .mod_counts
                    .get(&cfg.id)
                    .copied()
                    .unwrap_or(0)
                    .to_string(),
            );
            stat(ui, "Memory", &format!("{:.1} GB", ram as f64 / 1024.0));
            stat(
                ui,
                "Last played",
                &format_last_played(cfg.last_played_at.as_deref()),
            );
            stat(
                ui,
                "Playtime",
                &crate::ui::theme::format_playtime(cfg.play_time_secs),
            );
        });
        if crate::utils::system::eco_memory_limited(cfg.memory_max_mb, eco, default_ram.1) {
            ui.label(
                RichText::new(format!(
                    "Eco mode is capping this launch to {:.1} GB, below the {} set on the \
                     instance.",
                    ram as f64 / 1024.0,
                    cfg.memory_max_mb as f64 / 1024.0
                ))
                .size(11.0)
                .color(p.muted),
            );
        }
        ui.add_space(10.0);
        ui.add_enabled_ui(!running && !installing, |ui| {
            let play_text = if running {
                "Game is running"
            } else if installing {
                "Getting things ready…"
            } else {
                "▶ Play Minecraft"
            };
            let play_btn = hero_play_button(ui, play_text);
            crate::ui::tour::register_anchor(
                ui.ctx(),
                crate::ui::tour::TourAnchor::HomePlay,
                play_btn.rect,
            );
            if play_btn
                .on_hover_text(if running {
                    "Game is currently running"
                } else {
                    "Play Minecraft"
                })
                .clicked()
            {
                crate::app::tasks::play_instance(state, cfg.id.clone());
            }
        });
        if let Some((phase, completed, total)) = state.busy_install.get(&cfg.id) {
            thin_progress(
                ui,
                (*total > 1).then_some(*completed as f32 / *total as f32),
            );
            ui.label(
                RichText::new(if *total > 1 {
                    format!("{phase} · {completed}/{total}")
                } else {
                    phase.clone()
                })
                .size(12.0)
                .color(p.text2),
            );
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let spacing = ui.spacing().item_spacing.x;
            let item_w = ((ui.available_width() - spacing * 2.0) / 3.0).max(40.0);
            let btn_size = egui::vec2(item_w, metrics::BUTTON_H);
            if action_card_button(ui, "Mods & packs", btn_size)
                .on_hover_text("Manage mods, resource packs, and shaders")
                .clicked()
            {
                state.set_page(Page::Library);
            }
            if action_card_button(ui, "Worlds & backups", btn_size)
                .on_hover_text("View and back up world saves")
                .clicked()
            {
                state.set_page(Page::Worlds);
            }
            if action_card_button(ui, "Instance settings", btn_size)
                .on_hover_text("Configure instance settings and Java memory")
                .clicked()
            {
                state.edit_instance = Some(cfg.clone());
            }
        });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            open_folder_split_button(
                ui,
                "classic-home-folder",
                &state.instances.game_dir(&cfg.id),
                None,
                "Open Folder",
            );
        });
        render_quick_join_servers(state, cfg, ui, running || installing);
        render_playtime_sparkline(cfg, ui);
    });
}

fn hero_play_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let p = palette(ui.ctx());
    let corner = control_corner(ui.ctx());
    let width = ui.available_width();
    ui.scope(|ui| {
        let widgets = &mut ui.style_mut().visuals.widgets;
        widgets.inactive.bg_fill = p.accent;
        widgets.hovered.bg_fill = p.accent_hover;
        widgets.active.bg_fill = p.accent_hover;
        widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.accent_text);
        widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.accent_text);
        widgets.active.fg_stroke = Stroke::new(1.0_f32, p.accent_text);
        widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.accent);
        widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent_hover);
        widgets.inactive.corner_radius = corner;
        widgets.hovered.corner_radius = corner;
        widgets.active.corner_radius = corner;
        ui.style_mut().spacing.button_padding = egui::vec2(16.0, 10.0);
        let response = ui
            .add(
                egui::Button::new(
                    RichText::new(text)
                        .size(type_scale::BODY)
                        .strong()
                        .color(p.accent_text),
                )
                .wrap_mode(egui::TextWrapMode::Extend)
                .min_size(egui::vec2(width, 42.0))
                .fill(p.accent)
                .corner_radius(corner),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        primary_gloss(ui.painter(), response.rect);
        response
    })
    .inner
}

fn action_card_button(ui: &mut egui::Ui, text: &str, size: egui::Vec2) -> egui::Response {
    let p = palette(ui.ctx());
    let corner = control_corner(ui.ctx());
    ui.scope(|ui| {
        let widgets = &mut ui.style_mut().visuals.widgets;
        widgets.inactive.bg_fill = p.elevated2;
        widgets.hovered.bg_fill = p.hover;
        widgets.active.bg_fill = p.hover;
        widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, p.text);
        widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, p.text);
        widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, p.text);
        widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, p.border);
        widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, p.border.lerp_to_gamma(p.text, 0.3));
        widgets.inactive.corner_radius = corner;
        widgets.hovered.corner_radius = corner;
        ui.style_mut().spacing.button_padding = egui::vec2(6.0, 4.0);
        ui.add(
            egui::Button::new(RichText::new(text).size(type_scale::CAPTION))
                .min_size(size)
                .fill(p.elevated2)
                .corner_radius(corner),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
    })
    .inner
}

fn instance_list(state: &mut AppState, ui: &mut egui::Ui) {
    let p = palette(ui.ctx());
    let search_q = state.home_instance_search.trim().to_lowercase();
    let filtered: Vec<_> = state
        .instance_list
        .iter()
        .filter(|inst| {
            if search_q.is_empty() {
                true
            } else {
                inst.name.to_lowercase().contains(&search_q)
                    || inst.minecraft_version.to_lowercase().contains(&search_q)
                    || inst.loader_badge().to_lowercase().contains(&search_q)
            }
        })
        .cloned()
        .collect();

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Your instances")
                .size(17.0)
                .strong()
                .color(p.text),
        );
        badge(ui, &filtered.len().to_string());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if square_button(ui, "+ New instance", Tone::Accent).clicked() {
                crate::ui::pages::instances::open_new_dialog(state);
                state.set_page(Page::Instances);
            }
        });
    });
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2((ui.available_width() - 88.0).min(280.0), 32.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                compact_search_field(
                    ui,
                    "home-instances-search",
                    &mut state.home_instance_search,
                    48,
                    "Search instances…",
                );
            },
        );
        if view_toggle_btn(ui, !state.home_grid_view, "☰", "List view").clicked() {
            state.home_grid_view = false;
        }
        if view_toggle_btn(ui, state.home_grid_view, "⊞", "Grid view").clicked() {
            state.home_grid_view = true;
        }
    });
    ui.add_space(8.0);

    if filtered.is_empty() {
        ui.add_space(16.0);
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new(format!(
                    "No instances match \"{}\"",
                    state.home_instance_search
                ))
                .color(p.text2),
            );
            if square_action_button(ui, "Clear search")
                .on_hover_text("Clear search query")
                .clicked()
            {
                state.home_instance_search.clear();
            }
        });
        return;
    }

    if state.home_grid_view {
        let count = if ui.available_width() >= 1150.0 {
            3
        } else if ui.available_width() >= 750.0 {
            2
        } else {
            1
        };
        egui::ScrollArea::vertical()
            .id_salt("home-instances-grid")
            .min_scrolled_height(240.0)
            .max_height(320.0)
            .show(ui, |ui| {
                for chunk in filtered.chunks(count) {
                    ui.columns(count, |columns| {
                        for (instance, col_ui) in chunk.iter().zip(columns.iter_mut()) {
                            let is_selected =
                                state.selected_instance.as_deref() == Some(&instance.id);
                            render_instance_banner_card(state, col_ui, instance, is_selected);
                        }
                    });
                    ui.add_space(8.0);
                }
            });
    } else {
        egui::ScrollArea::vertical()
            .id_salt("home-instance-list")
            .min_scrolled_height(240.0)
            .max_height(320.0)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                for instance in &filtered {
                    let is_selected = state.selected_instance.as_deref() == Some(&instance.id);
                    render_instance_list_row(state, ui, instance, is_selected);
                }
            });
    }
}

fn render_instance_banner_card(
    state: &mut AppState,
    ui: &mut egui::Ui,
    instance: &InstanceConfig,
    is_selected: bool,
) {
    let p = palette(ui.ctx());
    let card_height = 96.0_f32;
    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), card_height),
        egui::Sense::click(),
    );

    let fill = if resp.hovered() {
        p.elevated.lerp_to_gamma(p.hover, 0.5)
    } else {
        p.elevated
    };
    let border_stroke = Stroke::new(1.0_f32, selection_border(ui.ctx(), p, is_selected));

    let card_corner = CornerRadius::same(card_radius(ui.ctx()));
    let pill_corner = CornerRadius::same(metrics::PILL_RADIUS);
    let btn_corner = control_corner(ui.ctx());

    ui.painter().rect_filled(rect, card_corner, fill);

    let banner_width = (rect.width() * 0.32).clamp(90.0, 150.0);
    let banner_rect = egui::Rect::from_min_max(
        rect.left_top(),
        egui::pos2(rect.left() + banner_width, rect.bottom()),
    );

    let banner_painter = ui.painter().with_clip_rect(rect);
    let shot_path = state
        .screenshots
        .iter()
        .find(|s| s.instance_id == instance.id)
        .map(|s| s.path.clone());
    let mut banner_drawn = false;
    if let Some(path) = shot_path {
        state.ensure_screenshot_thumb(&path);
        if let Some(tex) = state.screenshot_thumbnails.get(&path) {
            banner_painter.image(
                tex.id(),
                banner_rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
            banner_drawn = true;
        }
    }
    if !banner_drawn {
        draw_instance_banner(
            &banner_painter,
            banner_rect,
            &instance.id,
            &instance.name,
            &instance.banner_style,
            CornerRadius {
                nw: card_corner.nw,
                sw: card_corner.sw,
                ne: 0,
                se: 0,
            },
        );
    }
    banner_painter.line_segment(
        [banner_rect.right_top(), banner_rect.right_bottom()],
        Stroke::new(1.0_f32, p.border),
    );

    ui.painter()
        .rect_stroke(rect, card_corner, border_stroke, egui::StrokeKind::Inside);

    if is_selected {
        let badge_text = "• Selected";
        let badge_w = 68.0;
        let badge_rect = egui::Rect::from_min_size(
            banner_rect.left_top() + egui::vec2(6.0, 6.0),
            egui::vec2(badge_w, 18.0),
        );
        ui.painter()
            .rect_filled(badge_rect, pill_corner, Color32::from_black_alpha(180));
        ui.painter().text(
            badge_rect.center(),
            egui::Align2::CENTER_CENTER,
            badge_text,
            egui::FontId::proportional(type_scale::MICRO),
            p.accent,
        );
    }

    let play_btn_size = 32.0_f32;
    let play_btn_rect = egui::Rect::from_center_size(
        egui::pos2(rect.right() - 24.0, rect.center().y),
        egui::vec2(play_btn_size, play_btn_size),
    );
    let play_id = ui.make_persistent_id(format!("home_card_play_{}", instance.id));
    let play_resp = ui
        .interact(play_btn_rect, play_id, egui::Sense::click())
        .on_hover_text(format!("Launch {}", instance.name));
    let play_hovered = play_resp.hovered();

    if play_hovered {
        ui.painter()
            .rect_filled(play_btn_rect, btn_corner, p.accent);
    }
    ui.painter().rect_stroke(
        play_btn_rect,
        btn_corner,
        Stroke::new(
            1.0_f32,
            if play_hovered {
                p.accent
            } else {
                Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 130)
            },
        ),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        play_btn_rect.center(),
        egui::Align2::CENTER_CENTER,
        "▶",
        egui::FontId::proportional(14.0),
        if play_hovered {
            p.accent_text
        } else {
            p.accent
        },
    );

    let content_left = banner_rect.right() + 10.0;
    let content_right = play_btn_rect.left() - 8.0;
    let clip_rect = egui::Rect::from_min_max(
        egui::pos2(content_left, rect.top()),
        egui::pos2(content_right.max(content_left + 40.0), rect.bottom()),
    );
    let text_painter = ui.painter().with_clip_rect(clip_rect);

    let text_y = rect.top() + 14.0;
    let display_name = if instance.pinned {
        format!("★ {}", instance.name)
    } else {
        instance.name.clone()
    };
    text_painter.text(
        egui::pos2(content_left, text_y),
        egui::Align2::LEFT_TOP,
        display_name,
        egui::FontId::proportional(15.0),
        p.text,
    );

    let badges_y = text_y + 22.0;
    let eco = instance.boost_mode.unwrap_or(state.config.boost_mode);
    let badges_text = format!(
        "Minecraft {} · {}{}",
        instance.minecraft_version,
        instance.loader_badge(),
        if eco { " · Eco" } else { "" }
    );
    text_painter.text(
        egui::pos2(content_left, badges_y),
        egui::Align2::LEFT_TOP,
        badges_text,
        egui::FontId::proportional(type_scale::CAPTION),
        p.text2,
    );

    let stats_y = badges_y + 18.0;
    let mods = state.mod_counts.get(&instance.id).copied().unwrap_or(0);
    let stats_text = format!(
        "📦 {} mods · ⏱ {}",
        mods,
        crate::ui::theme::format_playtime(instance.play_time_secs)
    );
    text_painter.text(
        egui::pos2(content_left, stats_y),
        egui::Align2::LEFT_TOP,
        stats_text,
        egui::FontId::proportional(type_scale::MICRO),
        p.muted,
    );

    crate::ui::components::focus_ring(ui, &resp, &format!("Select {}", instance.name));
    crate::ui::components::focus_ring(ui, &play_resp, &format!("Play {}", instance.name));
    if play_resp.clicked() {
        state.home_screenshot_index = 0;
        state.selected_instance = Some(instance.id.clone());
        state.save_config();
        crate::app::tasks::play_instance(state, instance.id.clone());
    } else if resp.clicked() && !is_selected {
        state.home_screenshot_index = 0;
        state.selected_instance = Some(instance.id.clone());
        state.save_config();
        state.refresh_library();
    }

    if !play_hovered {
        resp.on_hover_text(if is_selected {
            format!("{} (currently selected)", instance.name)
        } else {
            format!("Click to select {}", instance.name)
        });
    }
}

fn view_toggle_btn(ui: &mut egui::Ui, active: bool, icon: &str, tooltip: &str) -> egui::Response {
    let p = palette(ui.ctx());
    let theme = crate::ui::theme::current_theme(ui.ctx());
    let size = egui::vec2(32.0, 32.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let (fill, stroke, text_color) = if active {
        if theme == crate::config::ThemeKind::Halloween {
            (
                Color32::from_rgb(52, 28, 14),
                Stroke::new(1.0_f32, p.border),
                Color32::from_rgb(255, 140, 30),
            )
        } else {
            (
                p.elevated2.lerp_to_gamma(p.accent, 0.2),
                Stroke::new(1.0_f32, p.border),
                p.accent,
            )
        }
    } else {
        let bg = if resp.hovered() { p.hover } else { p.elevated2 };
        (bg, Stroke::new(1.0_f32, p.border), p.text2)
    };
    let corner = control_corner(ui.ctx());
    ui.painter()
        .rect(rect, corner, fill, stroke, egui::StrokeKind::Inside);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        icon,
        egui::FontId::proportional(15.0),
        text_color,
    );
    crate::ui::components::focus_ring(ui, &resp, tooltip);
    resp.on_hover_text(tooltip)
}

fn render_instance_list_row(
    state: &mut AppState,
    ui: &mut egui::Ui,
    instance: &InstanceConfig,
    is_selected: bool,
) {
    let p = palette(ui.ctx());
    let row_height = 68.0_f32;
    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), row_height),
        egui::Sense::click(),
    );
    let fill = if resp.hovered() {
        p.elevated.lerp_to_gamma(p.hover, 0.5)
    } else {
        p.elevated
    };
    let border_stroke = Stroke::new(1.0_f32, selection_border(ui.ctx(), p, is_selected));
    let card_corner = CornerRadius::same(card_radius(ui.ctx()));
    let thumb_corner = CornerRadius::same(6);
    let btn_corner = control_corner(ui.ctx());
    ui.painter().rect(
        rect,
        card_corner,
        fill,
        border_stroke,
        egui::StrokeKind::Inside,
    );

    let thumb_size = egui::vec2(96.0, 52.0);
    let thumb_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 10.0 + thumb_size.x * 0.5, rect.center().y),
        thumb_size,
    );
    let thumb_painter = ui.painter().with_clip_rect(thumb_rect);
    let shot_path = state
        .screenshots
        .iter()
        .find(|s| s.instance_id == instance.id)
        .map(|s| s.path.clone());
    let mut thumb_drawn = false;
    if let Some(path) = shot_path {
        state.ensure_screenshot_thumb(&path);
        if let Some(tex) = state.screenshot_thumbnails.get(&path) {
            let tex_size = tex.size_vec2();
            let s = (thumb_rect.width() / tex_size.x).min(thumb_rect.height() / tex_size.y);
            let sub_draw = egui::Rect::from_center_size(thumb_rect.center(), tex_size * s);
            thumb_painter.image(
                tex.id(),
                sub_draw,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
            thumb_drawn = true;
        }
    }
    if !thumb_drawn {
        draw_instance_banner(
            &thumb_painter,
            thumb_rect,
            &instance.id,
            &instance.name,
            &instance.banner_style,
            thumb_corner,
        );
    }
    ui.painter().rect_stroke(
        thumb_rect,
        thumb_corner,
        Stroke::new(1.0_f32, p.border),
        egui::StrokeKind::Inside,
    );

    let menu_btn_size = 32.0_f32;
    let menu_btn_rect = egui::Rect::from_center_size(
        egui::pos2(rect.right() - 24.0, rect.center().y),
        egui::vec2(menu_btn_size, menu_btn_size),
    );
    let running = state.playing.get(&instance.id).copied().unwrap_or(false);
    let installing = state.busy_install.contains_key(&instance.id);
    let eco = instance.boost_mode.unwrap_or(state.config.boost_mode);

    let mut menu_ui = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(("home-row-menu", &instance.id))
            .max_rect(menu_btn_rect),
    );
    {
        let ui = &mut menu_ui;
        let p = palette(ui.ctx());
        let widgets = &mut ui.style_mut().visuals.widgets;
        widgets.inactive.bg_fill = p.elevated2;
        widgets.hovered.bg_fill = p.hover;
        widgets.active.bg_fill = p.hover;
        widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, p.text);
        widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, p.text);
        widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, p.text);
        widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, p.border);
        widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, p.border.lerp_to_gamma(p.text, 0.3));
        widgets.inactive.corner_radius = btn_corner;
        widgets.hovered.corner_radius = btn_corner;
        ui.style_mut().spacing.button_padding = egui::vec2(4.0, 4.0);
        let menu_resp = ui.menu_button("•••", |ui| {
            crate::ui::components::styled_menu(ui, |ui| {
                if crate::ui::components::menu_item_button(
                    ui,
                    if instance.pinned {
                        "Unpin instance"
                    } else {
                        "Pin instance"
                    },
                    false,
                )
                .clicked()
                {
                    state.toggle_pin_instance(&instance.id);
                    ui.close();
                }
                if crate::ui::components::menu_item_button(ui, "Edit instance", false).clicked() {
                    state.edit_instance = Some(instance.clone());
                    ui.close();
                }
                if crate::ui::components::menu_item_button(ui, "Open game folder", false).clicked()
                {
                    let _ = open::that(state.instances.game_dir(&instance.id));
                    ui.close();
                }
                if crate::ui::components::menu_item_button(ui, "Open mods folder", false).clicked()
                {
                    let _ = crate::ui::components::open_instance_subfolder(
                        &state.instances.game_dir(&instance.id),
                        Some("mods"),
                    );
                    ui.close();
                }
                if crate::ui::components::menu_item_button(ui, "View logs", false).clicked() {
                    state.set_page(Page::Logs);
                    ui.close();
                }
                ui.separator();
                ui.add_enabled_ui(!running && !installing, |ui| {
                    if crate::ui::components::menu_item_button(ui, "Repair game files", false)
                        .on_hover_text("Check and re-download missing or damaged game files.")
                        .clicked()
                    {
                        crate::app::tasks::repair_instance(state, instance.id.clone());
                        ui.close();
                    }
                });
                if crate::ui::components::menu_item_button(
                    ui,
                    if eco {
                        "Turn off Eco mode"
                    } else {
                        "Turn on Eco mode"
                    },
                    false,
                )
                .on_hover_text("Eco mode uses less memory and may lower FPS in demanding worlds.")
                .clicked()
                {
                    state.toggle_boost();
                    ui.close();
                }
            });
        });
        menu_resp.response.on_hover_text("Instance options");
    }

    let play_btn_size = 32.0_f32;
    let play_btn_rect = egui::Rect::from_center_size(
        egui::pos2(menu_btn_rect.left() - 22.0, rect.center().y),
        egui::vec2(play_btn_size, play_btn_size),
    );
    let play_id = ui.make_persistent_id(format!("home_row_play_{}", instance.id));
    let play_resp = ui
        .interact(play_btn_rect, play_id, egui::Sense::click())
        .on_hover_text(format!("Launch {}", instance.name));
    let play_hovered = play_resp.hovered();

    if play_hovered {
        ui.painter()
            .rect_filled(play_btn_rect, btn_corner, p.accent);
    }
    ui.painter().rect_stroke(
        play_btn_rect,
        btn_corner,
        Stroke::new(
            1.0_f32,
            if play_hovered {
                p.accent
            } else {
                Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 130)
            },
        ),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        play_btn_rect.center(),
        egui::Align2::CENTER_CENTER,
        "▶",
        egui::FontId::proportional(13.0),
        if play_hovered {
            p.accent_text
        } else {
            p.accent
        },
    );

    if running || installing {
        let (status_str, status_color) = if running {
            ("• Running", Color32::from_rgb(34, 197, 94))
        } else {
            ("• Preparing", Color32::from_rgb(251, 146, 60))
        };
        ui.painter().text(
            egui::pos2(play_btn_rect.left() - 14.0, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            status_str,
            egui::FontId::proportional(type_scale::CAPTION),
            status_color,
        );
    }

    let text_start_x = thumb_rect.right() + 14.0;
    let text_max_x = if running || installing {
        play_btn_rect.left() - 110.0
    } else {
        play_btn_rect.left() - 14.0
    };
    let clip_rect = egui::Rect::from_min_max(
        egui::pos2(text_start_x, rect.top()),
        egui::pos2(text_max_x.max(text_start_x + 60.0), rect.bottom()),
    );
    let text_painter = ui.painter().with_clip_rect(clip_rect);

    let display_name = if instance.pinned {
        format!("★ {}", instance.name)
    } else {
        instance.name.clone()
    };
    text_painter.text(
        egui::pos2(text_start_x, rect.center().y - 17.0),
        egui::Align2::LEFT_CENTER,
        display_name,
        egui::FontId::proportional(15.0),
        p.text,
    );

    let sub_text = format!(
        "Minecraft {} · {}",
        instance.minecraft_version,
        instance.loader_badge(),
    );
    text_painter.text(
        egui::pos2(text_start_x, rect.center().y + 1.0),
        egui::Align2::LEFT_CENTER,
        sub_text,
        egui::FontId::proportional(type_scale::CAPTION),
        p.text2,
    );

    let mods = state.mod_counts.get(&instance.id).copied().unwrap_or(0);
    let stats_text = format!(
        "📦 {} mods  ⏱ {}",
        mods,
        crate::ui::theme::format_playtime(instance.play_time_secs)
    );
    text_painter.text(
        egui::pos2(text_start_x, rect.center().y + 18.0),
        egui::Align2::LEFT_CENTER,
        stats_text,
        egui::FontId::proportional(type_scale::MICRO),
        p.muted,
    );

    crate::ui::components::focus_ring(ui, &resp, &format!("Select {}", instance.name));
    crate::ui::components::focus_ring(ui, &play_resp, &format!("Play {}", instance.name));
    if play_resp.clicked() {
        state.home_screenshot_index = 0;
        state.selected_instance = Some(instance.id.clone());
        state.save_config();
        crate::app::tasks::play_instance(state, instance.id.clone());
    } else if resp.clicked() && !is_selected {
        state.home_screenshot_index = 0;
        state.selected_instance = Some(instance.id.clone());
        state.save_config();
        state.refresh_library();
    }

    let menu_hovered =
        menu_btn_rect.contains(ui.input(|i| i.pointer.hover_pos().unwrap_or(egui::Pos2::ZERO)));
    if !play_hovered && !menu_hovered {
        resp.on_hover_text(if is_selected {
            format!("{} (currently selected)", instance.name)
        } else {
            format!("Click to select {}", instance.name)
        });
    }
}

fn recent_worlds(state: &mut AppState, ui: &mut egui::Ui) {
    let p = palette(ui.ctx());
    let worlds = state.home_recent_worlds.clone();
    let mut open_worlds = false;
    card_frame(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Recent worlds")
                    .size(15.0)
                    .strong()
                    .color(p.text),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let link = ui.add(
                    egui::Button::new(
                        RichText::new("All worlds →")
                            .size(type_scale::MICRO)
                            .color(p.accent),
                    )
                    .frame(false),
                );
                if link.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if link.clicked() {
                    open_worlds = true;
                }
            });
        });
        if worlds.is_empty() {
            ui.add_space(2.0);
            ui.label(
                RichText::new("No worlds yet")
                    .size(type_scale::CAPTION)
                    .color(p.text2),
            );
            ui.label(
                RichText::new("Create one in Minecraft and it will show up here.")
                    .size(type_scale::MICRO)
                    .color(p.muted),
            );
            return;
        }
        ui.add_space(2.0);
        let corner = CornerRadius::same(control_radius(ui.ctx()));
        for world in worlds.iter().take(3) {
            let (rect, resp) = ui
                .allocate_exact_size(egui::vec2(ui.available_width(), 28.0), egui::Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(rect, corner, p.hover);
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let tile = egui::Rect::from_center_size(
                egui::pos2(rect.left() + 12.0, rect.center().y),
                egui::vec2(20.0, 20.0),
            );
            ui.painter()
                .rect_filled(tile, CornerRadius::same(6), p.elevated2);
            let initial = world
                .display_name
                .chars()
                .next()
                .unwrap_or('W')
                .to_uppercase()
                .to_string();
            ui.painter().text(
                tile.center(),
                egui::Align2::CENTER_CENTER,
                initial,
                egui::FontId::proportional(11.0),
                p.accent,
            );
            let last = world.last_played.unwrap_or(world.modified);
            let date: chrono::DateTime<chrono::Local> = last.into();
            let detail = format!(
                "{} · {}",
                world.mode.as_deref().unwrap_or("World"),
                date.format("%b %d")
            );
            let detail_galley = ui.painter().layout_no_wrap(
                detail,
                egui::FontId::proportional(type_scale::MICRO),
                p.muted,
            );
            let detail_w = detail_galley.size().x;
            let detail_left = rect.right() - 18.0 - detail_w;
            ui.painter().galley(
                egui::pos2(detail_left, rect.center().y - detail_galley.size().y * 0.5),
                detail_galley,
                p.muted,
            );
            let name_clip = egui::Rect::from_min_max(
                egui::pos2(tile.right() + 8.0, rect.top()),
                egui::pos2((detail_left - 8.0).max(tile.right() + 40.0), rect.bottom()),
            );
            ui.painter().with_clip_rect(name_clip).text(
                egui::pos2(tile.right() + 8.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                &world.display_name,
                egui::FontId::proportional(type_scale::CAPTION),
                p.text2.lerp_to_gamma(p.text, 0.55),
            );
            ui.painter().text(
                egui::pos2(rect.right() - 4.0, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                "›",
                egui::FontId::proportional(15.0),
                if resp.hovered() { p.accent } else { p.muted },
            );
            if resp
                .on_hover_text(format!("Open worlds for {}", world.display_name))
                .clicked()
            {
                open_worlds = true;
            }
        }
    });
    if open_worlds {
        state.set_page(Page::Worlds);
    }
}

fn screenshots(state: &mut AppState, cfg: &InstanceConfig, ui: &mut egui::Ui) {
    let p = palette(ui.ctx());
    card_frame(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("Latest screenshot")
                    .size(17.0)
                    .strong()
                    .color(p.text),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(first_shot) = state
                    .screenshots
                    .iter()
                    .filter(|s| s.instance_id == cfg.id)
                    .nth(state.home_screenshot_index)
                    .cloned()
                {
                    if ui
                        .add(egui::Button::new(RichText::new("⛶").size(14.0)).frame(false))
                        .on_hover_text("Fullscreen viewer")
                        .clicked()
                    {
                        state.open_screenshot(&first_shot.path);
                    }
                    if crate::ui::components::compact_secondary_button(ui, "Copy")
                        .on_hover_text("Copy screenshot image to clipboard")
                        .clicked()
                    {
                        match crate::utils::system::copy_image_file_to_clipboard(&first_shot.path) {
                            Ok(()) => state.notify("Screenshot copied to clipboard!"),
                            Err(err) => state.fail(err),
                        }
                    }
                }
                if open_gallery_button(ui)
                    .on_hover_text("Open screenshots gallery")
                    .clicked()
                {
                    state.set_page(Page::Screenshots);
                }
            });
        });

        let instance_shots: Vec<_> = state
            .screenshots
            .iter()
            .filter(|shot| shot.instance_id == cfg.id)
            .cloned()
            .collect();
        let available_shots = instance_shots;

        if !available_shots.is_empty() {
            let idx = state
                .home_screenshot_index
                .min(available_shots.len().saturating_sub(1));
            let current = &available_shots[idx];
            state.ensure_screenshot_thumb(&current.path);

            ui.add_space(6.0);
            let max_w = ui.available_width().max(120.0);
            if let Some(texture) = state.screenshot_thumbnails.get(&current.path) {
                let native = texture.size_vec2();
                let aspect = if native.y > 0.0 {
                    native.x / native.y
                } else {
                    16.0 / 9.0
                };
                let target_h = (max_w / aspect).round().clamp(120.0, 220.0);
                let (img_rect, img_resp) =
                    ui.allocate_exact_size(egui::vec2(max_w, target_h), egui::Sense::click());
                let p = crate::ui::theme::palette(ui.ctx());
                let shot_corner = CornerRadius::same(6);
                ui.painter().rect_filled(img_rect, shot_corner, p.elevated2);
                draw_rounded_cover_image(ui.painter(), img_rect, texture, 0.5, 0.5, shot_corner);
                ui.painter().rect_stroke(
                    img_rect,
                    shot_corner,
                    Stroke::new(1.0_f32, p.border),
                    egui::StrokeKind::Inside,
                );
                if img_resp
                    .on_hover_text("Click to view full screenshot")
                    .clicked()
                {
                    state.open_screenshot(&current.path);
                }
                if available_shots.len() > 1 {
                    let prev_center = egui::pos2(img_rect.left() + 20.0, img_rect.center().y);
                    let prev_rect =
                        egui::Rect::from_center_size(prev_center, egui::vec2(28.0, 28.0));
                    let prev_id = ui.make_persistent_id("home_shot_prev");
                    let prev_resp = ui.interact(prev_rect, prev_id, egui::Sense::click());
                    ui.painter().circle_filled(
                        prev_center,
                        13.0,
                        if prev_resp.hovered() {
                            Color32::from_black_alpha(220)
                        } else {
                            Color32::from_black_alpha(150)
                        },
                    );
                    ui.painter().text(
                        prev_center,
                        egui::Align2::CENTER_CENTER,
                        "⏴",
                        egui::FontId::proportional(12.0),
                        Color32::WHITE,
                    );
                    if prev_resp.on_hover_text("Previous screenshot").clicked() {
                        state.home_screenshot_index =
                            (idx + available_shots.len() - 1) % available_shots.len();
                    }

                    let next_center = egui::pos2(img_rect.right() - 20.0, img_rect.center().y);
                    let next_rect =
                        egui::Rect::from_center_size(next_center, egui::vec2(28.0, 28.0));
                    let next_id = ui.make_persistent_id("home_shot_next");
                    let next_resp = ui.interact(next_rect, next_id, egui::Sense::click());
                    ui.painter().circle_filled(
                        next_center,
                        13.0,
                        if next_resp.hovered() {
                            Color32::from_black_alpha(220)
                        } else {
                            Color32::from_black_alpha(150)
                        },
                    );
                    ui.painter().text(
                        next_center,
                        egui::Align2::CENTER_CENTER,
                        "⏵",
                        egui::FontId::proportional(12.0),
                        Color32::WHITE,
                    );
                    if next_resp.on_hover_text("Next screenshot").clicked() {
                        state.home_screenshot_index = (idx + 1) % available_shots.len();
                    }
                }
            } else {
                ui.spinner();
            }

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let p = crate::ui::theme::palette(ui.ctx());
                let thumb_corner = CornerRadius::same(4);
                for (i, entry) in available_shots.iter().enumerate().take(5) {
                    state.ensure_screenshot_thumb(&entry.path);
                    let is_cur = i == idx;
                    let thumb_size = egui::vec2(52.0, 32.0);
                    let (rect, resp) = ui.allocate_exact_size(thumb_size, egui::Sense::click());
                    ui.painter().rect_filled(rect, thumb_corner, p.elevated2);
                    if let Some(tex) = state.screenshot_thumbnails.get(&entry.path) {
                        let tex_size = tex.size_vec2();
                        let s = (rect.width() / tex_size.x).min(rect.height() / tex_size.y);
                        let sub_draw = egui::Rect::from_center_size(rect.center(), tex_size * s);
                        ui.painter().with_clip_rect(rect).image(
                            tex.id(),
                            sub_draw,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    if is_cur {
                        ui.painter().rect_stroke(
                            rect,
                            thumb_corner,
                            Stroke::new(1.5_f32, p.border),
                            egui::StrokeKind::Outside,
                        );
                    } else if resp.hovered() {
                        ui.painter().rect_stroke(
                            rect,
                            thumb_corner,
                            Stroke::new(1.0_f32, p.hover),
                            egui::StrokeKind::Outside,
                        );
                    }
                    if resp
                        .on_hover_text(format!(
                            "View screenshot {} of {}",
                            i + 1,
                            available_shots.len()
                        ))
                        .clicked()
                    {
                        state.home_screenshot_index = i;
                    }
                }
                if available_shots.len() > 5 {
                    let overflow = available_shots.len() - 5;
                    let (rect, resp) =
                        ui.allocate_exact_size(egui::vec2(40.0, 32.0), egui::Sense::click());
                    ui.painter().rect_filled(rect, thumb_corner, p.elevated2);
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        format!("+{overflow}"),
                        egui::FontId::proportional(12.0),
                        p.text2,
                    );
                    if resp
                        .on_hover_text(format!("+{overflow} more screenshots · Open gallery"))
                        .clicked()
                    {
                        state.set_page(Page::Screenshots);
                    }
                }
            });

            let date: chrono::DateTime<chrono::Local> = current.modified.into();
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "{} · {}",
                    cfg.name,
                    date.format("%b %d at %I:%M %p")
                ))
                .size(12.0)
                .color(p.text2),
            );
        } else {
            ui.add_space(16.0);
            ui.vertical_centered(|ui| {
                let (mark, _) =
                    ui.allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::hover());
                let mut painter = ui.painter().clone();
                painter.set_opacity(0.55);
                crate::ui::components::draw_logo_mark(&painter, mark.shrink(3.0));
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Keep a moment from your world")
                        .size(17.0)
                        .color(p.text),
                );
                ui.label(
                    RichText::new("Press F2 while playing to take a screenshot.").color(p.text2),
                );
                ui.label(
                    RichText::new("You'll find it here when you come back.")
                        .size(12.0)
                        .color(p.muted),
                );
            });
            ui.add_space(16.0);
        }
    });
}

fn open_gallery_button(ui: &mut egui::Ui) -> egui::Response {
    let p = palette(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(116.0, 30.0), egui::Sense::click());
    let (bg, border, fg) = if resp.is_pointer_button_down_on() {
        (p.hover.lerp_to_gamma(p.accent, 0.12), p.border, p.text)
    } else if resp.hovered() {
        (p.hover, p.border.lerp_to_gamma(p.text, 0.30), p.text)
    } else {
        (p.elevated2, p.border, p.text)
    };
    let corner = control_corner(ui.ctx());
    ui.painter().rect(
        rect,
        corner,
        bg,
        Stroke::new(1.0_f32, border),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        egui::pos2(rect.left() + 10.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        "Open gallery",
        egui::FontId::proportional(type_scale::CAPTION),
        fg,
    );
    crate::ui::components::draw_external_link_icon(
        ui.painter(),
        egui::pos2(rect.right() - 14.0, rect.center().y),
        9.0,
        fg,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}
