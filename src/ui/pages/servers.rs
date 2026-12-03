use crate::app::state::AppState;
use crate::ui::components::{
    badge, badge_accent, badge_ok, card_frame, compact_secondary_button, content_primary_button,
    open_folder_split_button, page_header, secondary_button,
};
use crate::ui::theme::{format_playtime, palette, type_scale};
use egui::{Color32, CornerRadius, RichText, Stroke};

pub fn show(state: &mut AppState, _ctx: &egui::Context, ui: &mut egui::Ui) {
    let p = palette(ui.ctx());
    page_header(
        ui,
        "Servers",
        "Check live server status, track multiplayer playtime, and join in one click.",
    );

    ui.horizontal_wrapped(|ui| {
        let mut selection = state.selected_instance.clone();
        let selected = state
            .selected()
            .map(|instance| {
                format!(
                    "{} · {} · {}",
                    instance.name,
                    instance.minecraft_version,
                    instance.loader_badge()
                )
            })
            .unwrap_or_else(|| "Choose an instance".to_string());
        egui::ComboBox::from_id_salt("servers-instance")
            .width(270.0)
            .selected_text(selected)
            .show_ui(ui, |ui| {
                for instance in &state.instance_list {
                    ui.selectable_value(
                        &mut selection,
                        Some(instance.id.clone()),
                        format!(
                            "{} · {} · {}",
                            instance.name,
                            instance.minecraft_version,
                            instance.loader_badge()
                        ),
                    );
                }
            });
        if selection != state.selected_instance {
            state.selected_instance = selection;
            state.save_config();
            state.refresh_library();
            if let Some(id) = state.selected_instance.clone() {
                state.refresh_saved_servers(&id);
                state.ping_all_saved_servers(&id);
            }
        }
        if let Some(cfg) = state.selected() {
            if secondary_button(ui, "Ping all").clicked() {
                state.ping_all_saved_servers(&cfg.id);
            }
            if secondary_button(ui, "Refresh").clicked() {
                state.refresh_saved_servers(&cfg.id);
                state.ping_all_saved_servers(&cfg.id);
            }
            open_folder_split_button(
                ui,
                "servers-open-folder",
                &state.instances.game_dir(&cfg.id),
                None,
                "Open Folder",
            );
        }
        if !state.pending_server_pings.is_empty() {
            ui.spinner();
            ui.label(
                RichText::new("Pinging servers…")
                    .size(type_scale::CAPTION)
                    .color(p.text2),
            );
        }
    });

    ui.add_space(10.0);

    let Some(cfg) = state.selected() else {
        card_frame(ui, |ui| {
            ui.label(
                RichText::new("Create or select an instance to view its saved servers.")
                    .color(p.text2),
            );
        });
        return;
    };

    if !state.saved_servers.contains_key(&cfg.id) {
        state.refresh_saved_servers(&cfg.id);
    }

    let servers = state
        .saved_servers
        .get(&cfg.id)
        .cloned()
        .unwrap_or_default();
    let playing_any = state.playing.values().any(|running| *running);

    if servers.is_empty() {
        card_frame(ui, |ui| {
            ui.add_space(16.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new("No saved multiplayer servers yet")
                        .size(16.0)
                        .strong()
                        .color(p.text),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Servers saved in this instance's servers.dat appear here automatically with live pings, player counts, and playtime.",
                    )
                    .size(12.5)
                    .color(p.text2),
                );
            });
            ui.add_space(16.0);
        });
        return;
    }

    let online_count = servers
        .iter()
        .filter(|s| {
            state
                .server_pings
                .get(&s.normalized_ip)
                .is_some_and(|r| r.online)
        })
        .count();
    let total_server_secs: u64 = cfg.server_playtime_secs.values().copied().sum();

    let query_id = egui::Id::new("servers-search-query");
    let mut query = ui
        .ctx()
        .data(|data| data.get_temp::<String>(query_id).unwrap_or_default());

    card_frame(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("Saved multiplayer servers")
                    .size(17.0)
                    .strong()
                    .color(p.text),
            );
            badge(ui, &format!("{} saved", servers.len()));
            if online_count > 0 {
                badge_ok(ui, &format!("{online_count} online"));
            }
            if total_server_secs >= 60 {
                badge_accent(ui, &format!("⏱ {}", format_playtime(total_server_secs)));
            }
        });

        if servers.len() >= 4 {
            ui.add_space(8.0);
            let _ = crate::ui::components::compact_search_field(
                ui,
                "servers-filter-input",
                &mut query,
                crate::ui::components::limits::SEARCH,
                "Filter servers by name or IP…",
            );
            ui.ctx()
                .data_mut(|data| data.insert_temp(query_id, query.clone()));
        }

        ui.add_space(10.0);

        let filter = query.trim().to_ascii_lowercase();
        let filtered: Vec<_> = servers
            .iter()
            .filter(|server| {
                filter.is_empty()
                    || server.name.to_ascii_lowercase().contains(&filter)
                    || server.ip.to_ascii_lowercase().contains(&filter)
            })
            .cloned()
            .collect();

        if filtered.is_empty() {
            ui.label(
                RichText::new("No servers match your filter.")
                    .size(type_scale::CAPTION)
                    .color(p.muted),
            );
            return;
        }

        for server in &filtered {
            if let Some(icon_b64) = &server.icon_base64 {
                state.ensure_server_icon(&server.normalized_ip, icon_b64);
            }
            let ping = state.server_pings.get(&server.normalized_ip).cloned();
            let pinging = state.pending_server_pings.contains(&server.normalized_ip);
            let playtime_secs = cfg.server_playtime(&server.ip);
            let online = ping.as_ref().is_some_and(|res| res.online);

            egui::Frame::new()
                .fill(p.elevated2)
                .stroke(Stroke::new(1.0_f32, p.border))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (icon_rect, _) =
                            ui.allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::hover());
                        if let Some(tex) = state.server_icons.get(&server.normalized_ip) {
                            ui.painter().image(
                                tex.id(),
                                icon_rect,
                                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                                Color32::WHITE,
                            );
                        } else {
                            ui.painter().rect_filled(icon_rect, 8, p.elevated);
                            ui.painter().rect_stroke(
                                icon_rect,
                                8,
                                Stroke::new(1.0_f32, p.border),
                                egui::StrokeKind::Inside,
                            );
                            let initial = server
                                .name
                                .chars()
                                .next()
                                .unwrap_or('S')
                                .to_ascii_uppercase()
                                .to_string();
                            ui.painter().text(
                                icon_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                initial,
                                egui::FontId::proportional(19.0),
                                p.accent,
                            );
                        }

                        ui.add_space(10.0);

                        ui.vertical(|ui| {
                            ui.horizontal_wrapped(|ui| {
                                let dot_color = if online {
                                    Color32::from_rgb(34, 197, 94)
                                } else if ping.is_some() {
                                    p.danger
                                } else {
                                    p.muted
                                };
                                let (dot_rect, _) = ui.allocate_exact_size(
                                    egui::vec2(8.0, 14.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter()
                                    .circle_filled(dot_rect.center(), 3.5, dot_color);
                                ui.label(
                                    RichText::new(&server.name)
                                        .size(14.5)
                                        .strong()
                                        .color(p.text),
                                );
                                if pinging {
                                    ui.spinner();
                                } else if let Some(ref res) = ping {
                                    if res.online {
                                        badge_ok(ui, &format!("{} ms", res.latency_ms));
                                        if let (Some(on), Some(max)) =
                                            (res.players_online, res.players_max)
                                        {
                                            badge(ui, &format!("{on}/{max} players"));
                                        }
                                        if let Some(ref ver) = res.version {
                                            if !ver.is_empty() {
                                                badge(ui, ver);
                                            }
                                        }
                                    } else {
                                        badge(ui, "Offline");
                                    }
                                }
                                if playtime_secs >= 60 {
                                    badge_accent(
                                        ui,
                                        &format!("⏱ {}", format_playtime(playtime_secs)),
                                    );
                                }
                            });
                            ui.label(
                                RichText::new(&server.ip)
                                    .monospace()
                                    .size(type_scale::MICRO)
                                    .color(p.muted),
                            );
                            if let Some(ref res) = ping {
                                if !res.motd.is_empty() {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(&res.motd)
                                                .size(type_scale::MICRO)
                                                .color(p.text2),
                                        )
                                        .truncate(),
                                    );
                                }
                            }
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_enabled_ui(!playing_any, |ui| {
                                if content_primary_button(ui, "▶ Join")
                                    .on_hover_text(format!(
                                        "Launch {} and connect straight to {}",
                                        cfg.name, server.ip
                                    ))
                                    .clicked()
                                {
                                    crate::app::tasks::play_instance_server(
                                        state,
                                        cfg.id.clone(),
                                        server.ip.clone(),
                                    );
                                }
                            });
                            if compact_secondary_button(ui, "Ping").clicked() {
                                state.ping_server_async(&server.ip);
                            }
                            if compact_secondary_button(ui, "Copy IP").clicked() {
                                ui.ctx().copy_text(server.ip.clone());
                                state.notify(format!("Copied {}", server.ip));
                            }
                        });
                    });
                });
            ui.add_space(6.0);
        }
    });
}
