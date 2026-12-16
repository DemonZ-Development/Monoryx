use crate::app::state::AppState;
use crate::content::{ContentKind, InstalledEntry};
use crate::instance::config::LoaderKind;
use crate::ui::components::{
    badge, badge_accent, badge_ok, badge_warning, card_frame, compact_action_button_with_feedback,
    compact_danger_button, compact_hover_card_frame, compact_secondary_button,
    content_primary_button, content_secondary_button, empty_state, open_folder_split_button,
    page_header,
};
use crate::ui::theme::{format_bytes, palette};
use egui::RichText;

pub fn show(state: &mut AppState, _ctx: &egui::Context, ui: &mut egui::Ui) {
    let p = palette(ui.ctx());
    page_header(ui, "Library", "Content installed in the selected instance.");
    ui.horizontal(|ui| {
        ui.label(RichText::new("Instance:").strong().color(p.text));
        let mut selection = state.selected_instance.clone();
        egui::ComboBox::from_id_salt("library-target-instance")
            .selected_text(
                state
                    .selected()
                    .as_ref()
                    .map_or("Choose an instance", |instance| instance.name.as_str()),
            )
            .show_ui(ui, |ui| {
                for instance in &state.instance_list {
                    ui.selectable_value(
                        &mut selection,
                        Some(instance.id.clone()),
                        format!(
                            "{} · MC {} · {}",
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
        }
    });
    ui.add_space(8.0);
    let Some(cfg) = state.selected() else {
        card_frame(ui, |ui| {
            empty_state(ui, "No instance selected", "Create an instance first.");
        });
        return;
    };
    if let Some((id, version)) = state.loader_update_candidate.clone() {
        if id == cfg.id {
            card_frame(ui, |ui| {
                ui.label(
                    RichText::new(format!(
                        "{} update: {} → {}",
                        cfg.loader.display_name(),
                        cfg.loader_version,
                        version
                    ))
                    .strong()
                    .color(p.text),
                );
                ui.label(
                    RichText::new(format!(
                        "Supports Minecraft {}. Close the game before installing.",
                        cfg.minecraft_version
                    ))
                    .size(11.5)
                    .color(p.text2),
                );
                let busy = state.playing.get(&cfg.id).copied().unwrap_or(false)
                    || state
                        .operations
                        .values()
                        .any(|operation| operation.instance_id.as_ref() == Some(&cfg.id));
                ui.add_enabled_ui(!busy, |ui| {
                    if content_primary_button(ui, "Install loader update").clicked() {
                        crate::app::tasks::install_loader_update(state, cfg.id.clone(), version);
                    }
                });
            });
            ui.add_space(6.0);
        }
    }
    if state.loader_update_instance.as_deref() == Some(&cfg.id)
        && !state.loader_update_error.is_empty()
    {
        ui.label(
            RichText::new(format!(
                "Could not check loader updates: {}",
                state.loader_update_error
            ))
            .size(11.5)
            .color(p.text2),
        );
    }
    let skin_support_missing = {
        let account = state
            .config
            .active_account_ref()
            .map(|a| a.username().to_string());
        let offline = state
            .config
            .active_account_ref()
            .is_some_and(|a| a.is_offline());
        let skin_path = account
            .as_ref()
            .map(|name| state.paths.root().join("skins").join(format!("{name}.png")));
        offline
            && state.config.offline_skin_mod_compat
            && skin_path.is_some_and(|p| p.is_file())
            && !matches!(cfg.loader, LoaderKind::Vanilla | LoaderKind::Custom)
            && !crate::ui::skins::instance_has_skin_mod(&state.instances.game_dir(&cfg.id))
    };
    if skin_support_missing {
        card_frame(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("See your own skin in game")
                            .size(13.5)
                            .strong()
                            .color(p.text),
                    );
                    ui.label(
                        RichText::new(
                            "Your offline skin is copied into this instance on launch. Minecraft only renders it with a skin loader mod installed; other players still see the default skin, so this is your view only.",
                        )
                        .size(11.5)
                        .color(p.text2),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if content_primary_button(ui, "Install CustomSkinLoader").clicked() {
                        crate::app::tasks::install_skin_support(state);
                    }
                });
            });
        });
        ui.add_space(6.0);
    }
    ui.horizontal_wrapped(|ui| {
        for (k, label) in [
            (ContentKind::Mod, "Mods"),
            (ContentKind::Resourcepack, "Resource Packs"),
            (ContentKind::Shader, "Shaders"),
        ] {
            if crate::ui::components::pill_tab_button(ui, label, state.library_filter == k)
                .clicked()
            {
                state.library_filter = k;
            }
        }

        if state.library_filter == ContentKind::Mod {
            ui.separator();
            if crate::ui::components::pill_tab_button(ui, "☰ List", !state.library_view_hierarchy)
                .clicked()
            {
                state.library_view_hierarchy = false;
            }
            if crate::ui::components::pill_tab_button(
                ui,
                "Dependency tree",
                state.library_view_hierarchy,
            )
            .clicked()
            {
                state.library_view_hierarchy = true;
                state.ensure_hierarchy();
            }
        }
    });
    ui.horizontal_wrapped(|ui| {
        let (folder_sub, folder_btn, add_filter_name, add_exts): (&str, &str, &str, &[&str]) =
            match state.library_filter {
                ContentKind::Mod => ("mods", "Open mods/", "Mod JAR", &["jar"]),
                ContentKind::Resourcepack => (
                    "resourcepacks",
                    "Open resourcepacks/",
                    "Resource Pack",
                    &["zip"],
                ),
                ContentKind::Shader => {
                    ("shaderpacks", "Open shaderpacks/", "Shader Pack", &["zip"])
                }
            };
        open_folder_split_button(
            ui,
            "library-open-folder",
            &state.instances.game_dir(&cfg.id),
            Some(folder_sub),
            folder_btn,
        );
        if content_secondary_button(ui, "+ Add Local File...").clicked() {
            if let Some(files) = rfd::FileDialog::new()
                .add_filter(add_filter_name, add_exts)
                .pick_files()
            {
                let mut added = 0usize;
                for file in files {
                    match crate::app::tasks::add_local_content_file(
                        state,
                        state.library_filter,
                        &file,
                    ) {
                        Ok(_) => added += 1,
                        Err(err) => state.fail(err),
                    }
                }
                if added > 0 {
                    state.notify(format!("Added {added} local file(s)"));
                }
            }
        }
        if ui
            .add_enabled_ui(!state.updates_loading, |ui| {
                content_secondary_button(ui, "Check updates")
            })
            .inner
            .clicked()
        {
            crate::app::tasks::check_updates(state);
        }
        if !state.updates.is_empty()
            && content_primary_button(ui, &format!("Update All ({})", state.updates.len()))
                .clicked()
        {
            crate::app::tasks::update_all_mods(state);
        }

        ui.menu_button("Export", |ui| {
            crate::ui::components::styled_menu(ui, |ui| {
                if crate::ui::components::menu_item_button(ui, "Instance pack (.zip)", false)
                    .clicked()
                {
                    state.export_pack(cfg.clone());
                    ui.close();
                }
                if crate::ui::components::menu_item_button(ui, "Copy Markdown Table", false)
                    .clicked()
                {
                    let md = crate::instance::export::export_mod_list_markdown(
                        &cfg,
                        &state.library_entries,
                    );
                    ui.ctx().copy_text(md);
                    state.notify("Copied Markdown mod list to clipboard");
                    ui.close();
                }
                if crate::ui::components::menu_item_button(ui, "Copy Plain Text", false).clicked() {
                    let txt =
                        crate::instance::export::export_mod_list_text(&cfg, &state.library_entries);
                    ui.ctx().copy_text(txt);
                    state.notify("Copied plain text mod list to clipboard");
                    ui.close();
                }
                if crate::ui::components::menu_item_button(
                    ui,
                    "Save modlist.txt to exports/",
                    false,
                )
                .clicked()
                {
                    let exports_dir = crate::storage::paths::data_root().join("exports");
                    let _ = crate::utils::fs::ensure_dir(&exports_dir);
                    let safe_name = cfg
                        .name
                        .chars()
                        .map(|c| {
                            if c.is_alphanumeric() || c == '-' || c == '_' {
                                c
                            } else {
                                '_'
                            }
                        })
                        .collect::<String>();
                    let file = exports_dir.join(format!("{safe_name}-mods.txt"));
                    let txt =
                        crate::instance::export::export_mod_list_text(&cfg, &state.library_entries);
                    match std::fs::write(&file, txt) {
                        Ok(()) => {
                            state.notify(format!(
                                "Saved {}",
                                file.file_name().unwrap_or_default().to_string_lossy()
                            ));
                            let _ = open::that_detached(&file);
                        }
                        Err(error) => state.fail(format!(
                            "Could not save the mod list to {}: {error}",
                            file.display()
                        )),
                    }
                    ui.close();
                }
            });
        });
    });

    if state.library_filter == ContentKind::Mod
        && matches!(cfg.loader, LoaderKind::Fabric | LoaderKind::Neoforge)
    {
        let has_all_perf = ["sodium", "lithium", "iris"].iter().all(|slug| {
            state.library_entries.iter().any(|entry| {
                entry.kind == ContentKind::Mod
                    && (entry.project_slug.as_deref() == Some(*slug)
                        || entry.file_name.to_ascii_lowercase().starts_with(slug))
            })
        });
        if !has_all_perf {
            ui.add_space(6.0);
            card_frame(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("1-Click Performance & Shaders Pack")
                                .size(13.5)
                                .strong()
                                .color(p.text),
                        );
                        ui.label(
                            RichText::new(
                                "Install Sodium, Lithium, and Iris Shaders from Modrinth for higher FPS and shader support.",
                            )
                            .size(11.5)
                            .color(p.text2),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if content_primary_button(ui, "Install Sodium + Lithium + Iris").clicked() {
                            crate::app::tasks::install_performance_bundle(state);
                        }
                    });
                });
            });
        }
    }

    if state.updates_loading {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label("Checking installed content...");
        });
    }
    if state.updates_checked && !state.updates_summary.is_empty() {
        ui.label(RichText::new(&state.updates_summary).color(p.text2));
    }
    if !state.updates_error.is_empty() {
        ui.colored_label(p.danger, &state.updates_error);
    }
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2((ui.available_width() - 170.0).min(300.0), 34.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                crate::ui::components::compact_search_field(
                    ui,
                    "library-search",
                    &mut state.library_query,
                    80,
                    "Search installed content…",
                );
            },
        );
        egui::ComboBox::from_id_salt("library-status")
            .selected_text(
                [
                    "All content",
                    "Enabled",
                    "Disabled",
                    "Updates available",
                    "Needs attention",
                ][state.library_status.min(4) as usize],
            )
            .show_ui(ui, |ui| {
                for (status, label) in [
                    "All content",
                    "Enabled",
                    "Disabled",
                    "Updates available",
                    "Needs attention",
                ]
                .into_iter()
                .enumerate()
                {
                    ui.selectable_value(&mut state.library_status, status as u8, label);
                }
            });
        egui::ComboBox::from_id_salt("library-sort")
            .selected_text(
                [
                    "Sort: Default",
                    "Sort: Name",
                    "Sort: Size",
                    "Sort: Newest",
                    "Sort: Updates first",
                ][state.library_sort.min(4) as usize],
            )
            .show_ui(ui, |ui| {
                for (sort, label) in [
                    "Sort: Default",
                    "Sort: Name",
                    "Sort: Size",
                    "Sort: Newest",
                    "Sort: Updates first",
                ]
                .into_iter()
                .enumerate()
                {
                    ui.selectable_value(&mut state.library_sort, sort as u8, label);
                }
            });
        let incompatible_count = state
            .library_entries
            .iter()
            .filter(|e| {
                e.kind == ContentKind::Mod
                    && e.enabled
                    && !e.game_version.is_empty()
                    && e.game_version != cfg.minecraft_version
            })
            .count();
        if incompatible_count > 0
            && content_secondary_button(
                ui,
                &format!("Disable {incompatible_count} incompatible mod(s)"),
            )
            .clicked()
        {
            let mut disabled = 0usize;
            for entry in state.library_entries.clone() {
                if entry.kind == ContentKind::Mod
                    && entry.enabled
                    && !entry.game_version.is_empty()
                    && entry.game_version != cfg.minecraft_version
                    && state
                        .instances
                        .set_mod_enabled(&cfg.id, &entry.file_name, false)
                        .is_ok()
                {
                    disabled += 1;
                }
            }
            if disabled > 0 {
                state.refresh_library();
                state.notify(format!("Disabled {disabled} incompatible mod(s)"));
            }
        }
    });
    let query = state.library_query.trim().to_lowercase();
    let mut entries: Vec<_> = state
        .library_entries
        .iter()
        .filter(|e| {
            e.kind == state.library_filter
                && (query.is_empty()
                    || e.file_name.to_lowercase().contains(&query)
                    || e.project_title
                        .as_ref()
                        .is_some_and(|title| title.to_lowercase().contains(&query)))
                && match state.library_status {
                    1 => e.enabled,
                    2 => !e.enabled,
                    3 => state
                        .updates
                        .iter()
                        .any(|update| update.file_name == e.file_name),
                    4 => {
                        e.enabled
                            && !e.game_version.is_empty()
                            && e.game_version != cfg.minecraft_version
                    }
                    _ => true,
                }
        })
        .cloned()
        .collect();
    match state.library_sort {
        1 => entries.sort_by(|a, b| {
            let an = a.project_title.as_deref().unwrap_or(&a.file_name);
            let bn = b.project_title.as_deref().unwrap_or(&b.file_name);
            an.to_lowercase().cmp(&bn.to_lowercase())
        }),
        2 => entries.sort_by_key(|e| std::cmp::Reverse(e.size)),
        3 => entries.sort_by(|a, b| b.installed_at.cmp(&a.installed_at)),
        4 => {
            let updates = state.updates.clone();
            entries.sort_by_key(|e| {
                std::cmp::Reverse(
                    updates
                        .iter()
                        .any(|u| u.file_name == e.file_name && u.kind == e.kind),
                )
            });
        }
        _ => {}
    }
    if entries.is_empty() {
        card_frame(ui, |ui| {
            empty_state(
                ui,
                "No matching content",
                "Try another search or filter, or install content from Discover.",
            );
        });
        return;
    }
    if state.library_view_hierarchy && state.library_filter == ContentKind::Mod {
        ui.label(
            RichText::new(
                "Shows which mods are required by other mods. Expand a mod to see its dependencies.",
            )
            .color(p.text2),
        );
        render_hierarchy_view(state, ui, &cfg);
        return;
    }
    let enabled_count = entries.iter().filter(|entry| entry.enabled).count();
    let curseforge_count = entries
        .iter()
        .filter(|entry| {
            entry
                .project_id
                .as_deref()
                .map(crate::curseforge::is_curseforge_slug)
                .unwrap_or(false)
        })
        .count();
    let modrinth_count = entries
        .iter()
        .filter(|entry| {
            entry
                .project_id
                .as_deref()
                .map(|id| !crate::curseforge::is_curseforge_slug(id))
                .unwrap_or(false)
        })
        .count();
    let manual_count = entries
        .len()
        .saturating_sub(curseforge_count + modrinth_count);
    let kind_label = match state.library_filter {
        ContentKind::Mod => "mods",
        ContentKind::Resourcepack => "resource packs",
        ContentKind::Shader => "shaders",
    };
    let source_summary = if curseforge_count > 0 {
        format!(
            "{} from Modrinth  ·  {} from CurseForge  ·  {} manual",
            modrinth_count, curseforge_count, manual_count
        )
    } else {
        format!(
            "{} from Modrinth  ·  {} manual",
            modrinth_count, manual_count
        )
    };
    ui.label(
        RichText::new(format!(
            "{} {}  ·  {} enabled  ·  {}",
            entries.len(),
            kind_label,
            enabled_count,
            source_summary
        ))
        .size(11.5)
        .color(p.text2),
    );
    ui.add_space(2.0);
    for e in entries {
        compact_hover_card_frame(ui, format!("lib_entry_{}", e.file_name), |ui| {
            let has_update = state
                .updates
                .iter()
                .any(|update| update.file_name == e.file_name && update.kind == e.kind);
            let width = ui.available_width();
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(46.0, 40.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| draw_entry_icon(state, ui, &cfg, &e),
                );
                ui.allocate_ui_with_layout(
                    egui::vec2((width - 284.0).max(120.0), 56.0),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        ui.set_width((width - 284.0).max(120.0));
                        entry_identity(ui, &e);
                        entry_details(ui, &e, has_update, &cfg);
                    },
                );
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), 56.0),
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| entry_actions(ui, state, &cfg.id, &e, true),
                );
            });
            if state.row_is_busy(&e.file_name) {
                crate::ui::components::activity_indicator(ui, "Downloading files…");
                crate::ui::components::thin_progress(
                    ui,
                    state.row_activity.get(&e.file_name).and_then(|activity| {
                        activity
                            .total
                            .map(|total| activity.downloaded as f32 / total.max(1) as f32)
                    }),
                );
            }
        });
        ui.add_space(3.0);
    }
}

fn fallback_icon_tile(ui: &mut egui::Ui, entry: &InstalledEntry, enabled: bool) {
    let p = palette(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::hover());
    let choices = [p.accent, p.info, p.warning, p.ok, p.danger];
    let hash = entry
        .file_name
        .bytes()
        .fold(0u32, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u32));
    let fill = if enabled {
        choices[(hash as usize) % choices.len()].gamma_multiply(0.55)
    } else {
        p.elevated2
    };
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(9), fill);
    ui.painter().rect_stroke(
        rect,
        egui::CornerRadius::same(9),
        egui::Stroke::new(1.0_f32, p.border),
        egui::StrokeKind::Inside,
    );
    let glyph = entry
        .project_title
        .as_deref()
        .unwrap_or(&entry.file_name)
        .chars()
        .find(|c| c.is_alphanumeric())
        .unwrap_or('M')
        .to_ascii_uppercase();
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph.to_string(),
        egui::FontId::proportional(16.0),
        if enabled { p.accent_text } else { p.muted },
    );
}

fn draw_entry_icon_image(ui: &mut egui::Ui, tex: &egui::TextureHandle) {
    let size = tex.size();
    let tex_w = size[0].max(1) as f32;
    let tex_h = size[1].max(1) as f32;
    let scale = (40.0 / tex_w).min(40.0 / tex_h);
    let display = egui::vec2(
        (tex_w * scale).round().max(1.0),
        (tex_h * scale).round().max(1.0),
    );
    ui.add(
        egui::Image::new((tex.id(), display))
            .fit_to_exact_size(display)
            .corner_radius(9),
    );
}

fn draw_entry_icon(
    state: &mut AppState,
    ui: &mut egui::Ui,
    cfg: &crate::instance::config::InstanceConfig,
    entry: &InstalledEntry,
) {
    let key = format!("{}|{}", cfg.id, entry.file_name);
    if let Some(tex) = state.content_icons.get(&key) {
        draw_entry_icon_image(ui, tex);
        return;
    }
    if !state.attempted_content_icons.contains(&key) {
        state.attempted_content_icons.insert(key.clone());
        let subdir = entry.kind.subdir();
        let enabled_path = state
            .instances
            .game_dir(&cfg.id)
            .join(subdir)
            .join(&entry.file_name);
        let disabled_path = state
            .instances
            .disabled_dir(&cfg.id)
            .join(subdir)
            .join(format!("{}.disabled", entry.file_name));
        let legacy_path = state
            .instances
            .game_dir(&cfg.id)
            .join(subdir)
            .join(format!("{}.disabled", entry.file_name));
        let path = [enabled_path, disabled_path, legacy_path]
            .into_iter()
            .find(|p| p.is_file());
        if let Some(path) = path {
            if let Some(icon) = crate::content::icon::extract_content_icon(&path, entry.kind) {
                let cimg = egui::ColorImage::from_rgba_unmultiplied(
                    [icon.width as usize, icon.height as usize],
                    &icon.rgba,
                );
                let tex = ui
                    .ctx()
                    .load_texture(key.clone(), cimg, egui::TextureOptions::LINEAR);
                state.content_icons.insert(key.clone(), tex);
                state.content_icon_order.push_back(key.clone());
                while state.content_icons.len() > 128 {
                    let Some(old) = state.content_icon_order.pop_front() else {
                        break;
                    };
                    state.content_icons.remove(&old);
                }
                if let Some(tex) = state.content_icons.get(&key) {
                    draw_entry_icon_image(ui, tex);
                    return;
                }
            }
        }
    }
    fallback_icon_tile(ui, entry, entry.enabled);
}

fn entry_identity(ui: &mut egui::Ui, entry: &InstalledEntry) {
    let p = palette(ui.ctx());
    ui.spacing_mut().item_spacing.y = 2.0;
    let title = entry.project_title.as_deref().unwrap_or(&entry.file_name);
    ui.add(egui::Label::new(RichText::new(title).size(14.0).strong().color(p.text)).truncate())
        .on_hover_text(title);
    let sub = match (title != entry.file_name, entry.size > 0) {
        (true, true) => Some(format!(
            "{} · {}",
            entry.file_name,
            format_bytes(entry.size)
        )),
        (true, false) => Some(entry.file_name.clone()),
        (false, true) => Some(format_bytes(entry.size)),
        (false, false) => None,
    };
    let sub = sub.map(|text| match entry.version_number.as_deref() {
        Some(version) => format!("{text} · v{version}"),
        None => text,
    });
    if let Some(text) = sub {
        ui.add(egui::Label::new(RichText::new(&text).size(11.0).color(p.text2)).truncate())
            .on_hover_text(text);
    }
}

fn entry_details(
    ui: &mut egui::Ui,
    entry: &InstalledEntry,
    has_update: bool,
    cfg: &crate::instance::config::InstanceConfig,
) {
    let p = palette(ui.ctx());
    ui.spacing_mut().item_spacing.y = 2.0;
    let source = if let Some(pid) = entry.project_id.as_deref() {
        if crate::curseforge::is_curseforge_slug(pid) {
            "CURSEFORGE"
        } else {
            "MODRINTH"
        }
    } else {
        "MANUAL"
    };
    let mismatch = !entry.game_version.is_empty() && entry.game_version != cfg.minecraft_version;
    let (status, color): (String, _) = if mismatch && entry.enabled {
        (format!("Built for MC {}", entry.game_version), p.danger)
    } else if has_update {
        ("Update available".to_string(), p.warning)
    } else if entry.enabled {
        ("Enabled".to_string(), p.text2)
    } else {
        ("Disabled".to_string(), p.muted)
    };
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = 16.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.label(RichText::new(source).size(10.5).strong().color(p.muted));
            ui.label(RichText::new("·").size(10.5).color(p.muted));
            ui.label(RichText::new(status).size(11.0).color(color));
        });
    });
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EntryAction {
    Update,
    Reinstall,
    Toggle,
    OpenFolder,
    Remove,
}

fn entry_actions(
    ui: &mut egui::Ui,
    state: &mut AppState,
    instance_id: &str,
    entry: &InstalledEntry,
    _right_aligned: bool,
) {
    let update = state
        .updates
        .iter()
        .find(|update| update.file_name == entry.file_name && update.kind == entry.kind)
        .cloned();
    ui.spacing_mut().item_spacing.x = 6.0;
    ui.menu_button("More", |ui| {
        crate::ui::components::styled_menu(ui, |ui| {
            entry_action(
                ui,
                state,
                instance_id,
                entry,
                EntryAction::Reinstall,
                &update,
                true,
            );
            entry_action(
                ui,
                state,
                instance_id,
                entry,
                EntryAction::OpenFolder,
                &update,
                true,
            );
            ui.separator();
            entry_action(
                ui,
                state,
                instance_id,
                entry,
                EntryAction::Remove,
                &update,
                true,
            );
        });
    });
    let busy = state.row_is_busy(&entry.file_name);
    ui.add_enabled_ui(!busy, |ui| {
        entry_action(
            ui,
            state,
            instance_id,
            entry,
            EntryAction::Toggle,
            &update,
            false,
        );
        if update.is_some() {
            entry_action(
                ui,
                state,
                instance_id,
                entry,
                EntryAction::Update,
                &update,
                false,
            );
        }
    });
}

fn entry_action(
    ui: &mut egui::Ui,
    state: &mut AppState,
    instance_id: &str,
    entry: &InstalledEntry,
    action: EntryAction,
    update: &Option<crate::modrinth::updates::UpdateInfo>,
    in_menu: bool,
) {
    match action {
        EntryAction::Update => {
            if let Some(update) = &update {
                let busy = state.row_is_busy(&entry.file_name);
                if compact_action_button_with_feedback(ui, "Update", busy).clicked() {
                    state.begin_row_activity(&entry.file_name, "Updating");
                    crate::app::tasks::update_one(state, update.clone());
                }
            }
        }
        EntryAction::Reinstall => {
            if let Some(project_id) = entry.project_id.clone() {
                let busy = state.row_is_busy(&entry.file_name);
                let mut clicked = false;
                ui.add_enabled_ui(!busy, |ui| {
                    let hit = if in_menu {
                        crate::ui::components::menu_item_button(ui, "Reinstall", false).clicked()
                    } else {
                        compact_secondary_button(ui, "Reinstall").clicked()
                    };
                    if hit {
                        clicked = true;
                    }
                });
                if clicked {
                    state.begin_row_activity(&entry.file_name, "Installing");
                    crate::app::tasks::install_content(
                        state,
                        project_id.clone(),
                        entry.project_slug.clone().unwrap_or(project_id),
                        entry
                            .project_title
                            .clone()
                            .unwrap_or_else(|| entry.file_name.clone()),
                        entry.kind,
                        None,
                    );
                }
            }
        }
        EntryAction::Toggle => {
            if compact_secondary_button(ui, if entry.enabled { "Disable" } else { "Enable" })
                .clicked()
            {
                let target = !entry.enabled;
                match state.instances.set_content_enabled(
                    instance_id,
                    &entry.file_name,
                    entry.kind,
                    target,
                ) {
                    Ok(_) => {
                        let store = crate::content::ContentStore::for_instance(
                            &state.instances.instance_dir(instance_id),
                        );
                        if let Err(err) = store.set_enabled(entry.kind, &entry.file_name, target) {
                            state.fail(err.user_message());
                        }
                        state.refresh_library();
                    }
                    Err(err) => state.fail(err.user_message()),
                }
            }
        }
        EntryAction::OpenFolder => {
            let open_clicked = if in_menu {
                crate::ui::components::menu_item_button(ui, "Open folder", false).clicked()
            } else {
                compact_secondary_button(ui, "Open folder").clicked()
            };
            if open_clicked {
                let dir = match entry.kind {
                    ContentKind::Mod => state.instances.mods_dir(instance_id),
                    ContentKind::Resourcepack => state.instances.resourcepacks_dir(instance_id),
                    ContentKind::Shader => state.instances.shaderpacks_dir(instance_id),
                };
                let _ = open::that(dir);
            }
        }
        EntryAction::Remove => {
            let remove_clicked = if in_menu {
                crate::ui::components::menu_item_button(ui, "Remove…", true).clicked()
            } else {
                compact_danger_button(ui, "Remove").clicked()
            };
            if remove_clicked {
                state.pending_content_delete = Some((
                    instance_id.to_string(),
                    entry.kind,
                    entry.file_name.clone(),
                    entry
                        .project_title
                        .clone()
                        .unwrap_or_else(|| entry.file_name.clone()),
                ));
            }
        }
    }
}

fn render_hierarchy_view(
    state: &mut AppState,
    ui: &mut egui::Ui,
    cfg: &crate::instance::config::InstanceConfig,
) {
    let p = palette(ui.ctx());
    state.ensure_hierarchy();
    let hierarchy = match &state.cached_hierarchy {
        Some(h) => h.clone(),
        None => return,
    };

    if !hierarchy.all_missing.is_empty() {
        card_frame(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Missing dependencies")
                        .size(13.0)
                        .strong()
                        .color(p.warning),
                );
                badge_warning(ui, &format!("{} Missing", hierarchy.all_missing.len()));
            });
            ui.add_space(4.0);
            for item in &hierarchy.all_missing {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("• {} requires", item.mod_name)).color(p.text2));
                    ui.label(RichText::new(&item.display_dep).strong().color(p.warning));
                    let dep_query = item.search_query.clone();
                    if ui.small_button("Search on Discover").clicked() {
                        state.search.query = dep_query;
                        state.set_page(crate::app::Page::Discover);
                        state.run_search();
                    }
                });
            }
        });
        ui.add_space(8.0);
    }

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("PRIMARY MODS")
                .size(11.0)
                .strong()
                .color(p.muted),
        );
        badge(ui, &hierarchy.root_mods.len().to_string());
    });
    ui.add_space(4.0);

    if hierarchy.root_mods.is_empty() {
        card_frame(ui, |ui| {
            ui.label(
                RichText::new("No standalone mods detected.")
                    .size(12.0)
                    .color(p.muted),
            );
        });
    }

    for node in &hierarchy.root_mods {
        let e = &node.entry;
        compact_hover_card_frame(ui, format!("h_root_{}", e.file_name), |ui| {
            let has_update = state
                .updates
                .iter()
                .any(|u| u.file_name == e.file_name && u.kind == e.kind);

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&node.display_name)
                                .size(14.0)
                                .strong()
                                .color(p.text),
                        );
                        if let Some(ver) = &e.version_number {
                            badge(ui, ver);
                        }
                    });
                    if node.display_name != e.file_name {
                        ui.label(RichText::new(&e.file_name).size(11.0).color(p.muted));
                    }
                    if !node.dependencies.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("↳ Depends on:").size(11.0).color(p.text2));
                            for dep in &node.dependencies {
                                badge_ok(ui, dep);
                            }
                        });
                    }
                    if !node.missing_dependencies.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("↳ Missing:").size(11.0).color(p.warning));
                            for m in &node.missing_dependencies {
                                badge_warning(ui, m);
                            }
                        });
                    }
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    entry_actions(ui, state, &cfg.id, e, true);
                    if has_update {
                        entry_details(ui, e, true, cfg);
                    }
                });
            });
        });
        ui.add_space(4.0);
    }

    if !hierarchy.shared_libraries.is_empty() {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("SHARED LIBRARIES & APIS")
                    .size(11.0)
                    .strong()
                    .color(p.muted),
            );
            badge(ui, &hierarchy.shared_libraries.len().to_string());
        });
        ui.add_space(4.0);

        for node in &hierarchy.shared_libraries {
            let e = &node.entry;
            compact_hover_card_frame(ui, format!("h_lib_{}", e.file_name), |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(&node.display_name)
                                    .size(14.0)
                                    .strong()
                                    .color(p.text),
                            );
                            if let Some(ver) = &e.version_number {
                                badge(ui, ver);
                            }
                            if !node.required_by.is_empty() {
                                badge_accent(
                                    ui,
                                    &format!("Used by {} mods", node.required_by.len()),
                                );
                            } else {
                                badge(ui, "Library");
                            }
                        });
                        if !node.required_by.is_empty() {
                            let used_summary = node.required_by.join(", ");
                            ui.label(
                                RichText::new(format!("Required by: {used_summary}"))
                                    .size(11.0)
                                    .color(p.text2),
                            );
                        }
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        entry_actions(ui, state, &cfg.id, e, true);
                    });
                });
            });
            ui.add_space(4.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{ContentKind, InstalledEntry};
    use crate::storage::paths::MonoryxPaths;

    #[test]
    fn library_renders_without_panicking_wide_and_narrow() {
        let temp = tempfile::tempdir().unwrap();
        let paths = MonoryxPaths::new(temp.path().into());
        let manager = crate::instance::InstanceManager::new(paths.clone());
        let inst = manager
            .create(
                "Test Instance".into(),
                "1.21.1".into(),
                crate::instance::LoaderKind::Fabric,
                "0.16.14".into(),
            )
            .unwrap();

        let ctx = egui::Context::default();
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut state = AppState::new_for_preview(&cc, paths);
        state.selected_instance = Some(inst.id.clone());
        state.instance_list = vec![inst];
        state.library_entries = vec![
            InstalledEntry {
                file_name: "test-mod-1.0.jar".to_string(),
                kind: ContentKind::Mod,
                enabled: true,
                project_id: Some("test-mod".to_string()),
                project_slug: Some("test-mod".to_string()),
                project_title: Some("Test Mod".to_string()),
                version_id: Some("v1".to_string()),
                version_number: Some("1.0.0".to_string()),
                file_hash_sha512: None,
                file_hash_sha1: None,
                installed_at: "2026-01-01".to_string(),
                game_version: "1.21.1".to_string(),
                loader: "fabric".to_string(),
                size: 1024 * 1024,
            },
            InstalledEntry {
                file_name: "manual-addon.jar".to_string(),
                kind: ContentKind::Mod,
                enabled: false,
                project_id: None,
                project_slug: None,
                project_title: None,
                version_id: None,
                version_number: None,
                file_hash_sha512: None,
                file_hash_sha1: None,
                installed_at: "2026-01-01".to_string(),
                game_version: "".to_string(),
                loader: "".to_string(),
                size: 2048,
            },
        ];

        state.updates = vec![crate::modrinth::updates::UpdateInfo {
            file_name: "test-mod-1.0.jar".to_string(),
            kind: ContentKind::Mod,
            project_id: "test-mod".to_string(),
            title: "Test Mod".to_string(),
            current_version: "1.0.0".to_string(),
            new_version: "1.1.0+fabric".to_string(),
            new_version_id: "v2".to_string(),
        }];

        for width in [1536.0, 960.0, 860.0, 800.0, 480.0] {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, 800.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            show(&mut state, ctx, ui);
                        });
                    });
                },
            );
        }
    }
}
