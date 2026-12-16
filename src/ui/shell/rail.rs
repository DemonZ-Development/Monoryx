use crate::app::events::Page;
use crate::app::state::AppState;
use crate::ui::theme::{metrics, type_scale, Palette};
use egui::{CornerRadius, RichText, Stroke};

pub(super) fn show(state: &mut AppState, ctx: &egui::Context, theme: Palette) {
    let expanded = state.rail_expanded;
    let width = if expanded {
        metrics::RAIL_EXPANDED
    } else {
        metrics::RAIL_COLLAPSED
    };

    egui::SidePanel::left("nav_rail")
        .exact_width(width)
        .resizable(false)
        .show_separator_line(false)
        .frame(
            egui::Frame::new()
                .fill(theme.elevated)
                .stroke(Stroke::new(1.0_f32, theme.border))
                .inner_margin(egui::Margin::symmetric(if expanded { 12 } else { 8 }, 12)),
        )
        .show(ctx, |ui| {
            if crate::ui::theme::current_theme(ctx) == crate::config::ThemeKind::Halloween {
                let mut artwork = ui.painter().clone();
                artwork.set_opacity(0.35);
                crate::ui::components::draw_halloween_sidebar_artwork(&artwork, ui.max_rect());
            }

            ui.horizontal(|ui| {
                let (brand_rect, brand_resp) = ui.allocate_exact_size(
                    egui::vec2(if expanded { 140.0 } else { 36.0 }, 34.0),
                    egui::Sense::click(),
                );
                if expanded {
                    ui.painter().text(
                        brand_rect.left_center() + egui::vec2(4.0, 0.0),
                        egui::Align2::LEFT_CENTER,
                        "MONORYX",
                        egui::FontId::proportional(17.5),
                        theme.text,
                    );
                } else {
                    ui.painter().rect_filled(
                        brand_rect,
                        CornerRadius::same(10),
                        theme.accent.gamma_multiply(0.16),
                    );
                    ui.painter().rect_stroke(
                        brand_rect,
                        CornerRadius::same(10),
                        Stroke::new(1.0_f32, theme.accent.gamma_multiply(0.5)),
                        egui::StrokeKind::Inside,
                    );
                    ui.painter().text(
                        brand_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "M",
                        egui::FontId::proportional(16.0),
                        theme.accent,
                    );
                }
                if brand_resp.hovered() {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if brand_resp.on_hover_text("Go home").clicked() {
                    state.set_page(Page::Home);
                }

                if expanded {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        rail_toggle_btn(ui, state, theme);
                    });
                }
            });

            if !expanded {
                ui.add_space(4.0);
                ui.vertical_centered(|ui| {
                    rail_toggle_btn(ui, state, theme);
                });
            }

            ui.add_space(10.0);
            rail_play_button(state, ui, theme, expanded);
            ui.add_space(12.0);

            egui::ScrollArea::vertical()
                .id_salt("rail-navigation")
                .max_height((ui.available_height() - 186.0).max(80.0))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    for page in Page::all()
                        .into_iter()
                        .filter(|page| !matches!(page, Page::Accounts | Page::Settings))
                    {
                        if page == Page::Skins && state.config.active_account_ref().is_none() {
                            continue;
                        }
                        let selected = state.page == page;
                        let badge = page == Page::Library && state.instance_update_count() > 0;
                        if rail_item(ui, ctx, page, selected, badge, expanded, theme).clicked() {
                            state.set_page(page);
                        }
                    }
                });

            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                rail_account_footer(state, ui, theme, expanded);
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    let changelog_label = if expanded {
                        format!("✨ v{}", env!("CARGO_PKG_VERSION"))
                    } else {
                        "✨".to_string()
                    };
                    let (rect, resp) = ui.allocate_exact_size(
                        egui::vec2(
                            if expanded {
                                ui.available_width() * 0.56
                            } else {
                                46.0
                            },
                            28.0,
                        ),
                        egui::Sense::click(),
                    );
                    if resp.hovered() {
                        ui.painter()
                            .rect_filled(rect, CornerRadius::same(8), theme.hover);
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        changelog_label,
                        egui::FontId::proportional(type_scale::CAPTION),
                        theme.text2,
                    );
                    if resp
                        .on_hover_text("What's New — read launcher changelog")
                        .clicked()
                    {
                        crate::ui::changelog::open_whats_new(state);
                    }
                    if expanded {
                        let (k_rect, k_resp) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), 28.0),
                            egui::Sense::click(),
                        );
                        ui.painter().rect(
                            k_rect,
                            CornerRadius::same(8),
                            if k_resp.hovered() {
                                theme.hover
                            } else {
                                theme.elevated2
                            },
                            Stroke::new(1.0_f32, theme.border),
                            egui::StrokeKind::Inside,
                        );
                        ui.painter().text(
                            k_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "Ctrl+K",
                            egui::FontId::proportional(type_scale::MICRO),
                            theme.text2,
                        );
                        if k_resp.hovered() {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if k_resp.on_hover_text("Command palette (Ctrl+K)").clicked() {
                            state.command_palette_open = true;
                        }
                    }
                });

                ui.add_space(4.0);
                let music_active = state.is_music_playing_now(ctx);
                let music_enabled = state.config.music_enabled;
                let (m_rect, m_resp) = ui.allocate_exact_size(
                    egui::vec2(if expanded { ui.available_width() } else { 46.0 }, 26.0),
                    egui::Sense::click(),
                );
                if m_resp.hovered() {
                    ui.painter()
                        .rect_filled(m_rect, CornerRadius::same(8), theme.hover);
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let m_label = if expanded {
                    if music_enabled {
                        "♪  Music on"
                    } else {
                        "♪  Music off"
                    }
                } else {
                    "♪"
                };
                ui.painter().text(
                    m_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    m_label,
                    egui::FontId::proportional(type_scale::CAPTION),
                    if music_active {
                        theme.accent
                    } else if music_enabled {
                        theme.text2
                    } else {
                        theme.muted
                    },
                );
                if !expanded && !music_enabled {
                    ui.painter().line_segment(
                        [
                            egui::pos2(m_rect.center().x - 6.0, m_rect.center().y + 6.0),
                            egui::pos2(m_rect.center().x + 6.0, m_rect.center().y - 6.0),
                        ],
                        Stroke::new(1.3_f32, theme.muted),
                    );
                }
                let m_tip = if music_active {
                    format!(
                        "Music: {} — click to mute (right-click for settings)",
                        state.active_music_label()
                    )
                } else if music_enabled {
                    "Music paused — click to mute (right-click for settings)".to_string()
                } else {
                    "Music muted — click to play (right-click for settings)".to_string()
                };
                if m_resp.secondary_clicked() {
                    crate::ui::pages::settings::show_appearance(ctx);
                    state.set_page(Page::Settings);
                } else if m_resp.on_hover_text(m_tip).clicked() {
                    state.toggle_music();
                }

                ui.add_space(4.0);
                for page in [Page::Settings, Page::Accounts] {
                    let badge = page == Page::Settings
                        && state.launcher_update.as_ref().is_some_and(|u| u.has_update);
                    if rail_item(ui, ctx, page, state.page == page, badge, expanded, theme)
                        .clicked()
                    {
                        state.set_page(page);
                    }
                }
            });
        });
}

fn rail_toggle_btn(ui: &mut egui::Ui, state: &mut AppState, theme: Palette) {
    let icon = if state.rail_expanded { "«" } else { "»" };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(6), theme.hover);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        icon,
        egui::FontId::proportional(14.0),
        theme.text2,
    );
    if resp
        .on_hover_text(if state.rail_expanded {
            "Collapse icon rail"
        } else {
            "Expand icon rail"
        })
        .clicked()
    {
        state.rail_expanded = !state.rail_expanded;
    }
}

fn rail_play_button(state: &mut AppState, ui: &mut egui::Ui, theme: Palette, expanded: bool) {
    let Some(cfg) = state.selected() else {
        return;
    };
    let running = state.playing.get(&cfg.id).copied().unwrap_or(false);
    let installing = state.busy_install.contains_key(&cfg.id);
    let w = if expanded { ui.available_width() } else { 46.0 };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 36.0), egui::Sense::click());
    let fill = if running || installing {
        theme.elevated2
    } else if resp.hovered() {
        theme.accent_hover
    } else {
        theme.accent
    };
    let fg = if running || installing {
        theme.text2
    } else {
        theme.accent_text
    };
    ui.painter().rect_filled(rect, CornerRadius::same(10), fill);
    let text = if expanded {
        if running {
            "• Running"
        } else if installing {
            "Preparing…"
        } else {
            "▶  Play"
        }
    } else if running {
        "■"
    } else if installing {
        "…"
    } else {
        "▶"
    };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        egui::FontId::proportional(13.5),
        fg,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let tip = if running {
        format!("{} is running", cfg.name)
    } else if installing {
        format!("Preparing {}", cfg.name)
    } else {
        format!("Play {}", cfg.name)
    };
    if resp.on_hover_text(tip).clicked() && !running && !installing {
        crate::app::tasks::play_instance(state, cfg.id);
    }
}

fn rail_item(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    page: Page,
    selected: bool,
    has_badge: bool,
    expanded: bool,
    theme: Palette,
) -> egui::Response {
    let label = page.label();
    let icon = super::page_icon(page);
    let id = ui.make_persistent_id(("rail_item", page.as_str()));
    let width = if expanded { ui.available_width() } else { 46.0 };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 36.0), egui::Sense::click());
    let fade = ctx.animate_bool_with_time(id.with("hover"), response.hovered(), 0.14);
    if fade > 0.001 && fade < 0.999 {
        ctx.request_repaint();
    }

    let corner = CornerRadius::same(10);
    if selected {
        ui.painter().rect(
            rect,
            corner,
            crate::ui::components::nav_selected_fill(theme),
            crate::ui::components::nav_selected_stroke(theme),
            egui::StrokeKind::Inside,
        );
        ui.painter().rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(rect.left() + 4.0, rect.center().y - 9.0),
                egui::vec2(3.0, 18.0),
            ),
            CornerRadius::same(2),
            theme.accent,
        );
    } else if fade > 0.01 {
        ui.painter().rect_filled(
            rect,
            corner,
            theme.elevated.lerp_to_gamma(theme.hover, fade),
        );
    }
    let fg = if selected {
        theme.text
    } else {
        theme.text2.lerp_to_gamma(theme.text, fade)
    };
    let icon_color = if selected { theme.accent } else { fg };

    if expanded {
        ui.painter().text(
            egui::pos2(rect.min.x + 12.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            icon,
            egui::FontId::proportional(super::page_icon_size(page, 13.0)),
            icon_color,
        );
        ui.painter().text(
            egui::pos2(rect.min.x + 34.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(13.0),
            fg,
        );
    } else {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            icon,
            egui::FontId::proportional(super::page_icon_size(page, 15.0)),
            icon_color,
        );
    }

    if has_badge && !selected {
        ui.painter().circle_filled(
            egui::pos2(rect.right() - 8.0, rect.top() + 8.0),
            3.5,
            theme.accent,
        );
    }

    if response.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    crate::ui::components::focus_ring(ui, &response, label);
    response.on_hover_text(super::page_tooltip(page))
}

fn rail_account_footer(state: &mut AppState, ui: &mut egui::Ui, theme: Palette, expanded: bool) {
    let account = super::AccountView::from_state(state);
    let width = if expanded { ui.available_width() } else { 46.0 };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 38.0), egui::Sense::click());
    ui.painter().rect(
        rect,
        CornerRadius::same(10),
        if resp.hovered() {
            theme.hover
        } else {
            theme.elevated2
        },
        Stroke::new(1.0_f32, theme.border),
        egui::StrokeKind::Inside,
    );
    if let Some(acc) = account {
        let avatar_rect = if expanded {
            egui::Rect::from_center_size(
                egui::pos2(rect.left() + 19.0, rect.center().y),
                egui::vec2(24.0, 24.0),
            )
        } else {
            egui::Rect::from_center_size(rect.center(), egui::vec2(24.0, 24.0))
        };
        if acc.offline {
            crate::ui::components::draw_cute_avatar(
                ui.painter(),
                avatar_rect,
                &acc.username,
                false,
            );
        } else {
            crate::ui::components::draw_avatar(
                ui.painter(),
                avatar_rect,
                &acc.username,
                &acc.uuid.to_string(),
            );
        }
        if expanded {
            ui.painter().text(
                egui::pos2(rect.left() + 38.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                crate::ui::components::elide(&acc.username, 14),
                egui::FontId::proportional(type_scale::LABEL),
                theme.text,
            );
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp
            .on_hover_text(format!(
                "{} ({}) — Manage account",
                acc.username,
                acc.kind_label()
            ))
            .clicked()
        {
            state.set_page(Page::Accounts);
        }
    } else {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            if expanded { "Sign in" } else { "👤" },
            egui::FontId::proportional(13.0),
            theme.text2,
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.on_hover_text("Configure account").clicked() {
            state.set_page(Page::Accounts);
        }
    }
    let _ = RichText::new("");
}
