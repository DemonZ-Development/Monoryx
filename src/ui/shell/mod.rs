use crate::app::events::Page;
use crate::app::state::AppState;
use crate::ui::theme::palette;
use egui::{Color32, CornerRadius, RichText, Stroke};

mod rail;
mod sidebar;
mod topbar;

pub fn app_update(state: &mut AppState, ctx: &egui::Context, _frame: &mut eframe::Frame) {
    let startup_window_id = egui::Id::new("startup-window-size-applied");
    let startup_passes = ctx.data_mut(|data| data.get_temp::<u8>(startup_window_id).unwrap_or(0));
    if startup_passes < 5 {
        ctx.data_mut(|data| data.insert_temp(startup_window_id, startup_passes + 1));
        if state.page == Page::Onboarding || state.config.start_maximized {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
            #[cfg(target_os = "windows")]
            crate::utils::system::ensure_window_positioned(true, false);
        } else {
            let (w, h) = (
                state.config.window_width.clamp(850.0, 2560.0),
                state.config.window_height.clamp(560.0, 1440.0),
            );
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
            #[cfg(target_os = "windows")]
            crate::utils::system::ensure_window_positioned(false, startup_passes == 0);
        }
    } else if startup_passes == 5 {
        ctx.data_mut(|data| data.insert_temp(startup_window_id, 6_u8));
        crate::utils::system::trim_process_memory();
    }
    let any_playing = state.playing.values().any(|p| *p);
    if state.launcher_hidden {
        ctx.request_repaint_after(std::time::Duration::from_millis(1000));
    } else if any_playing {
        ctx.request_repaint_after(std::time::Duration::from_millis(300));
    } else {
        ctx.request_repaint_after(std::time::Duration::from_millis(5000));
    }

    state.poll_events(ctx);
    state.poll_instance_updates();
    state.sync_discord();
    state.sync_music(ctx);

    if state.launcher_hidden {
        return;
    }

    let pending_icon_id = egui::Id::new("pending-window-icon-reapply");
    let pending_icon_passes =
        ctx.data_mut(|data| data.get_temp::<u8>(pending_icon_id).unwrap_or(0));
    if pending_icon_passes > 0 {
        if pending_icon_passes == 1 {
            crate::ui::icon::reapply_windows_window_icon();
            ctx.data_mut(|data| data.remove::<u8>(pending_icon_id));
        } else {
            ctx.data_mut(|data| data.insert_temp(pending_icon_id, pending_icon_passes - 1));
            ctx.request_repaint();
        }
    }

    crate::ui::fonts::note_cjk_scripts(ctx, state.detect_active_cjk_scripts());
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
    crate::ui::icon::sync_theme_icon(
        ctx,
        state.config.theme,
        state.config.custom_accent,
        state.paths.root(),
    );
    let theme = palette(ctx);

    crate::ui::palette::handle_shortcuts(state, ctx);

    if state.page != Page::Onboarding {
        crate::ui::pages::onboarding::release_background(ctx);
    }
    if state.page != Page::Settings {
        crate::ui::components::release_theme_emblem_atlas(ctx);
        ctx.data_mut(|data| {
            data.remove::<u8>(egui::Id::new("appearance-tab-trim-pass"));
            data.remove::<Vec<String>>(egui::Id::new("cached-custom-fonts"));
            data.remove::<bool>(egui::Id::new("custom-music-checked"));
        });
    }
    crate::ui::components::release_inactive_surface_textures(
        ctx,
        state.config.theme == crate::config::ThemeKind::Christmas,
        matches!(state.page, Page::Home | Page::Instances),
    );

    if state.page == Page::Onboarding {
        egui::CentralPanel::default().show(ctx, |ui| {
            crate::ui::pages::onboarding::show(state, ctx, ui);
        });
        handle_overlays(state, ctx);
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
        return;
    }

    crate::ui::pages::onboarding::release_background(ctx);

    if let Some(update) = state.launcher_update.clone() {
        if update.has_update && state.show_update_banner {
            egui::TopBottomPanel::top("launcher_update_banner")
                .frame(
                    egui::Frame::new()
                        .fill(theme.elevated2)
                        .stroke(Stroke::new(1.0_f32, theme.border))
                        .inner_margin(egui::Margin::symmetric(16, 8)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "Update Available: MONORYX v{} is out! (Current: v{})",
                                update.latest_version, update.current_version
                            ))
                            .strong()
                            .color(theme.info),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Dismiss").clicked() {
                                state.show_update_banner = false;
                            }
                            let banner_btn_corner =
                                CornerRadius::same(crate::ui::theme::control_radius(ctx));
                            if let Some(path) = state.launcher_update_downloaded.clone() {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("Restart to Update")
                                                .color(theme.accent_text)
                                                .strong(),
                                        )
                                        .fill(theme.accent)
                                        .corner_radius(banner_btn_corner),
                                    )
                                    .clicked()
                                {
                                    if let Err(error) =
                                        crate::app::updater::apply_update_and_restart(&path)
                                    {
                                        state.fail(format!("Could not apply update: {error}"));
                                    }
                                }
                            } else {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("Read Changelog")
                                                .color(theme.accent_text)
                                                .strong(),
                                        )
                                        .fill(theme.accent)
                                        .corner_radius(banner_btn_corner),
                                    )
                                    .clicked()
                                {
                                    crate::ui::changelog::open_available_update(state);
                                }
                                if let Some(dl) = &update.download_url {
                                    if crate::ui::components::secondary_button(ui, "Download")
                                        .clicked()
                                    {
                                        if update.download_asset.is_some() {
                                            state.download_launcher_update();
                                            state.set_page(Page::Settings);
                                        } else {
                                            let _ = open::that(dl);
                                        }
                                    }
                                }
                            }
                        });
                    });
                });
        }
    }

    match state.config.ui_layout {
        crate::config::UiLayout::Sidebar => sidebar::show(state, ctx, theme),
        crate::config::UiLayout::Topbar => topbar::show(state, ctx, theme),
        crate::config::UiLayout::Rail => rail::show(state, ctx, theme),
    }

    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(theme.bg)
                .inner_margin(egui::Margin::same(crate::ui::theme::page_margin(ctx))),
        )
        .show(ctx, |ui| {
            if crate::ui::theme::current_theme(ctx) == crate::config::ThemeKind::Halloween {
                crate::ui::components::draw_halloween_shell_artwork(ui.painter(), ui.max_rect());
            }
            if crate::ui::theme::current_theme(ctx) == crate::config::ThemeKind::Christmas {
                if let Some(tex) = crate::ui::components::aurora_texture(
                    ui.ctx(),
                    "aurora-hero",
                    crate::ui::components::AURORA_HERO_BYTES,
                ) {
                    let panel = ui.painter().clip_rect();
                    let banner_w = (panel.width() * 0.46).clamp(300.0, 660.0);
                    let banner_h = (panel.height() * 0.30).clamp(150.0, 230.0);
                    let banner_rect = egui::Rect::from_min_size(
                        egui::pos2(panel.right() - banner_w, panel.top()),
                        egui::vec2(banner_w, banner_h),
                    );
                    crate::ui::components::draw_feathered_image(
                        ui.painter(),
                        banner_rect,
                        &tex,
                        0.58,
                        0.20,
                        |u, v| {
                            let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
                            let left = smooth((u / 0.74).clamp(0.0, 1.0));
                            let bottom = smooth(((1.0 - v) / 0.80).clamp(0.0, 1.0));
                            0.90 * left.powf(1.1) * bottom.powf(1.3)
                        },
                    );
                }
            }
            if crate::ui::theme::current_theme(ctx) == crate::config::ThemeKind::Christmas {
                let panel = ui.painter().clip_rect();
                let scrim_height = 96.0_f32;
                let steps = 24;
                for step in 0..steps {
                    let t = step as f32 / steps as f32;
                    let alpha = ((1.0 - t) * (1.0 - t) * 118.0).round() as u8;
                    if alpha == 0 {
                        continue;
                    }
                    let strip = egui::Rect::from_min_size(
                        egui::pos2(panel.left(), panel.top() + t * scrim_height),
                        egui::vec2(panel.width(), scrim_height / steps as f32 + 0.5),
                    );
                    ui.painter().rect_filled(
                        strip,
                        0,
                        Color32::from_rgba_unmultiplied(8, 18, 34, alpha),
                    );
                }
            }
            if crate::ui::theme::current_theme(ctx) == crate::config::ThemeKind::Christmas
                && state.config.snowfall_enabled
                && !state.config.boost_mode
            {
                crate::ui::components::draw_snowfall(ui.painter(), ui.max_rect(), ui.ctx());
            }
            let page_id = egui::Id::new("page-transition");
            let changed = ctx.data_mut(|data| {
                let previous = data.get_temp::<Page>(page_id);
                data.insert_temp(page_id, state.page);
                previous != Some(state.page)
            });
            if crate::ui::tour::is_visible(state) {
                ctx.animate_bool_with_time(page_id.with("enter"), true, 0.0);
                ui.set_opacity(1.0);
            } else {
                if changed {
                    ctx.animate_bool_with_time(page_id.with("enter"), false, 0.0);
                }
                let enter = ctx.animate_bool_with_time(page_id.with("enter"), true, 0.22);
                let t = enter * enter * (3.0 - 2.0 * enter);
                ui.set_opacity(0.35 + t * 0.65);
                if enter > 0.001 && enter < 0.999 {
                    ctx.request_repaint();
                }
            }

            let mut scroll_area = egui::ScrollArea::vertical()
                .id_salt(("page-scroll", state.page.as_str()))
                .auto_shrink([false, false]);
            if state.page == Page::Discover && state.reset_discover_scroll {
                scroll_area = scroll_area.vertical_scroll_offset(0.0);
                state.reset_discover_scroll = false;
            }

            let content_width = ui.available_width();
            scroll_area.show(ui, |ui| {
                ui.set_width(content_width);
                match state.page {
                    Page::Home => crate::ui::pages::home::show(state, ctx, ui),
                    Page::Instances => crate::ui::pages::instances::show(state, ctx, ui),
                    Page::Servers => crate::ui::pages::servers::show(state, ctx, ui),
                    Page::Skins => crate::ui::pages::skins::show(state, ctx, ui),
                    Page::Worlds => crate::ui::pages::worlds::show(state, ctx, ui),
                    Page::Discover => crate::ui::pages::discover::show(state, ctx, ui),
                    Page::Library => crate::ui::pages::library::show(state, ctx, ui),
                    Page::Screenshots => crate::ui::pages::screenshots::show(state, ctx, ui),
                    Page::Downloads => crate::ui::pages::downloads::show(state, ctx, ui),
                    Page::Nexeu => crate::ui::pages::nexeu::show(state, ctx, ui),
                    Page::Accounts => crate::ui::pages::accounts::show(state, ctx, ui),
                    Page::Settings => crate::ui::pages::settings::show(state, ctx, ui),
                    Page::Logs => crate::ui::pages::logs::show(state, ctx, ui),
                    Page::Onboarding => {}
                }
            });
        });

    crate::ui::palette::show(state, ctx);
    maybe_seasonal_card(state);
    show_seasonal_card(state, ctx);
    crate::ui::tour::show(state, ctx);
    crate::ui::changelog::show_floating_update_toast(state, ctx);
    handle_drag_and_drop(state, ctx);
    handle_overlays(state, ctx);

    if !state.downloads.is_empty()
        || state.search_loading
        || !state.busy_install.is_empty()
        || !state.operations.is_empty()
        || state.java_loading
        || state.launcher_update_loading
    {
        ctx.request_repaint_after(std::time::Duration::from_millis(120));
    } else if state.notice_at.is_some() {
        ctx.request_repaint_after(std::time::Duration::from_millis(400));
    }
}

fn wrapped_lines(state: &AppState) -> Vec<String> {
    let total_secs: u64 = state.instance_list.iter().map(|i| i.play_time_secs).sum();
    if total_secs < 60 {
        return Vec::new();
    }
    let mut lines = vec![format!(
        "You played {} this year across {} instance(s).",
        crate::ui::theme::format_playtime(total_secs),
        state.instance_list.len()
    )];
    if let Some(fav) = state
        .instance_list
        .iter()
        .max_by_key(|i| i.play_time_secs)
        .filter(|i| i.play_time_secs > 0)
    {
        lines.push(format!(
            "Most played: {} ({})",
            fav.name,
            crate::ui::theme::format_playtime(fav.play_time_secs)
        ));
    }
    let mut top_server: Option<(&str, u64)> = None;
    for inst in &state.instance_list {
        for (addr, secs) in &inst.server_playtime_secs {
            if top_server.is_none_or(|(_, best)| *secs > best) {
                top_server = Some((addr, *secs));
            }
        }
    }
    if let Some((addr, secs)) = top_server {
        lines.push(format!(
            "Favourite server: {addr} ({})",
            crate::ui::theme::format_playtime(secs)
        ));
    }
    lines
}

fn maybe_seasonal_card(state: &mut AppState) {
    if state.holiday_card.is_some() || state.page == Page::Onboarding {
        return;
    }
    use chrono::Datelike as _;
    let today = chrono::Local::now().date_naive();
    let (year, month, day) = (today.year(), today.month(), today.day());
    let username = state
        .config
        .active_account_ref()
        .map(|a| a.username().to_string())
        .unwrap_or_else(|| "Explorer".to_string());
    let companion =
        crate::ui::tour::active_companion(&username, state.config.companion_choice.as_deref());
    if let Some(holiday) = crate::ui::tour::holiday_for(month, day) {
        let key = format!("{year}-{}", holiday.key());
        if state.config.last_holiday_greeting.as_deref() == Some(key.as_str()) {
            return;
        }
        let mut lines = vec![companion.holiday_greeting(holiday, &username)];
        if holiday == crate::ui::tour::Holiday::NewYear {
            lines.extend(wrapped_lines(state));
        }
        state.holiday_card = Some(crate::app::state::SeasonalCard {
            key,
            title: format!("{} wishes you well", companion.name),
            lines,
            suggestion: false,
        });
        return;
    }
    let wrapped_window = (month == 12 && day >= 26) || (month == 1 && day <= 7);
    if wrapped_window {
        let key = format!("wrapped-{year}");
        if state.config.last_holiday_greeting.as_deref() != Some(key.as_str()) {
            let lines = wrapped_lines(state);
            if !lines.is_empty() {
                state.holiday_card = Some(crate::app::state::SeasonalCard {
                    key,
                    title: format!("Your year with {}", companion.name),
                    lines,
                    suggestion: false,
                });
                return;
            }
        }
    }
    let christmas_window = month == 12 && (1..=26).contains(&day);
    if christmas_window
        && state.config.theme != crate::config::ThemeKind::Christmas
        && !state.config.dismissed_christmas_suggestion
    {
        state.holiday_card = Some(crate::app::state::SeasonalCard {
            key: format!("christmas-suggestion-{year}"),
            title: "The Frosted Aurora winter theme is here".to_string(),
            lines: vec![
                format!(
                    "{} has a deep-navy frosted look with ice-cyan accents, aurora skies, and gentle snow.",
                    companion.name
                ),
                "Preview it now, or keep your current theme. Your saved theme stays yours either way."
                    .to_string(),
            ],
            suggestion: true,
        });
    }
}

fn show_seasonal_card(state: &mut AppState, ctx: &egui::Context) {
    let Some(card) = state.holiday_card.clone() else {
        return;
    };
    let p = palette(ctx);
    let mut dismiss = false;
    let mut apply_christmas = false;
    egui::Window::new(card.title.clone())
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-14.0, -14.0))
        .frame(
            egui::Frame::new()
                .fill(p.elevated)
                .stroke(Stroke::new(1.0_f32, p.border))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::same(14))
                .shadow(egui::Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 0,
                    color: Color32::from_black_alpha(120),
                }),
        )
        .show(ctx, |ui| {
            ui.set_width(330.0);
            for line in &card.lines {
                ui.add(egui::Label::new(RichText::new(line).size(12.5).color(p.text2)).wrap());
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                if card.suggestion {
                    if crate::ui::components::primary_button(ui, "Preview Frosted Aurora").clicked()
                    {
                        apply_christmas = true;
                    }
                    if crate::ui::components::secondary_button(ui, "Not now").clicked() {
                        dismiss = true;
                    }
                } else if crate::ui::components::primary_button(ui, "Nice, thanks!").clicked() {
                    dismiss = true;
                }
            });
        });
    if apply_christmas {
        state.config.theme = crate::config::ThemeKind::Christmas;
        state.config.last_holiday_greeting = Some(card.key.clone());
        state.save_config();
        state.holiday_card = None;
        state.notify("Frosted Aurora theme applied");
    } else if dismiss {
        if card.suggestion {
            state.config.dismissed_christmas_suggestion = true;
        }
        state.config.last_holiday_greeting = Some(card.key);
        state.save_config();
        state.holiday_card = None;
    }
}

fn handle_overlays(state: &mut AppState, ctx: &egui::Context) {
    let p = palette(ctx);
    let dismissible = state.edit_instance.is_some()
        || !state.error_dialog.is_empty()
        || state.pending_content_delete.is_some()
        || state.crash_report.is_some()
        || state.screenshot_viewer.is_some()
        || state.project_image_url.is_some()
        || state.detail_slug.is_some()
        || state.show_new_instance
        || state.confirm_sign_out
        || state.confirm_delete.is_some()
        || state.changelog_modal.is_some()
        || state.shortcuts_modal_open;
    if dismissible && crate::ui::components::dialog_backdrop(ctx) {
        if matches!(
            state.changelog_modal,
            Some(crate::ui::changelog::ChangelogModal::WhatsNew(_))
        ) {
            crate::ui::changelog::dismiss_whats_new(state);
        } else {
            state.changelog_modal = None;
        }
        state.shortcuts_modal_open = false;
        state.edit_instance = None;
        state.error_dialog.clear();
        state.pending_content_delete = None;
        state.crash_report = None;
        state.screenshot_viewer = None;
        state.confirm_sign_out = false;
        state.screenshot_full_image = None;
        state.show_new_instance = false;
        state.new_draft = Default::default();
        state.confirm_delete = None;
        crate::ui::pages::discover::close_detail(state);
        state.project_image_url = None;
        state.project_image = None;
        state.project_image_loading = false;
        state.project_image_error.clear();
        crate::utils::system::trim_process_memory();
    }

    let tour_backdrop = crate::ui::tour::is_blur_active(state, ctx);
    if !dismissible && !tour_backdrop {
        ctx.animate_bool_with_time(egui::Id::new("dialog-shade-enter"), false, 0.0);
        ctx.animate_bool_with_time(egui::Id::new("dialog-content-enter"), false, 0.0);
        crate::ui::backdrop::paint(
            ctx,
            &ctx.layer_painter(egui::LayerId::new(
                egui::Order::Middle,
                egui::Id::new("dialog-backdrop"),
            )),
            false,
        );
    }

    if let Some(current) = state.screenshot_viewer.clone() {
        let index = state
            .screenshots
            .iter()
            .position(|entry| entry.path == current);
        let mut close = ctx.input(|input| input.key_pressed(egui::Key::Escape));
        let mut next = None;
        egui::Window::new("Screenshot")
            .order(egui::Order::Foreground)
            .collapsible(false)
            .resizable(true)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .min_width(520.0)
            .max_width(ctx.available_rect().width() * 0.95)
            .show(ctx, |ui| {
                crate::ui::components::dialog_content(ui);
                ui.horizontal(|ui| {
                    if let Some(index) = index {
                        ui.label(format!("{} of {}", index + 1, state.screenshots.len()));
                    }
                    ui.label(
                        RichText::new(current.file_name().unwrap_or_default().to_string_lossy())
                            .strong(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Close").clicked() {
                            close = true;
                        }
                    });
                });
                ui.add_space(8.0);
                if state.screenshot_full_loading {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Loading image...");
                    });
                } else if let Some(texture) = &state.screenshot_full_image {
                    let size = texture.size_vec2();
                    let max = egui::vec2(
                        ctx.available_rect().width() * 0.84,
                        ctx.available_rect().height() * 0.76,
                    );
                    let scale = (max.x / size.x).min(max.y / size.y).min(1.0);
                    ui.image((texture.id(), size * scale));
                } else if !state.screenshot_full_error.is_empty() {
                    ui.colored_label(p.danger, &state.screenshot_full_error);
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if let Some(index) = index.filter(|_| state.screenshots.len() > 1) {
                        if ui.button("Previous").clicked() {
                            next = Some(
                                state.screenshots[(index + state.screenshots.len() - 1)
                                    % state.screenshots.len()]
                                .path
                                .clone(),
                            );
                        }
                        if ui.button("Next").clicked() {
                            next = Some(
                                state.screenshots[(index + 1) % state.screenshots.len()]
                                    .path
                                    .clone(),
                            );
                        }
                    }
                    if ui.button("Copy image").clicked() {
                        match crate::utils::system::copy_image_file_to_clipboard(&current) {
                            Ok(()) => state.notify("Screenshot copied to clipboard!"),
                            Err(err) => state.fail(err),
                        }
                    }
                    if ui.button("Open file").clicked() {
                        let _ = open::that(&current);
                    }
                    if ui.button("Open folder").clicked() {
                        if let Some(parent) = current.parent() {
                            let _ = open::that(parent);
                        }
                    }
                    if crate::ui::components::danger_button(ui, "Delete").clicked() {
                        state.pending_screenshot_delete = Some(current.clone());
                    }
                });
                if state.pending_screenshot_delete.as_deref() == Some(current.as_path()) {
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new("Move this screenshot to the instance trash folder?")
                                .color(p.text2),
                        );
                        if crate::ui::components::danger_button(ui, "Move to trash").clicked() {
                            match state.delete_screenshot(&current) {
                                Ok(()) => {
                                    state.pending_screenshot_delete = None;
                                    state.notify("Screenshot moved to trash");
                                }
                                Err(error) => {
                                    state.pending_screenshot_delete = None;
                                    state.fail(error);
                                }
                            }
                        }
                        if crate::ui::components::secondary_button(ui, "Cancel").clicked() {
                            state.pending_screenshot_delete = None;
                        }
                    });
                }
            });
        if close {
            state.screenshot_viewer = None;
            state.screenshot_full_image = None;
            crate::utils::system::trim_process_memory();
        } else if let Some(path) = next {
            state.open_screenshot(&path);
        }
    }
    if let Some(current_url) = state.project_image_url.clone() {
        let gallery: Vec<String> = state
            .detail_project
            .as_ref()
            .map_or_else(Vec::new, |project| {
                project
                    .gallery
                    .iter()
                    .map(|image| image.url.clone())
                    .collect()
            });
        let current_index = gallery.iter().position(|url| url == &current_url);
        let mut next_image = None;
        let mut close = ctx.input(|input| input.key_pressed(egui::Key::Escape));
        egui::Window::new("Project images")
            .order(egui::Order::Foreground)
            .collapsible(false)
            .resizable(true)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .min_width(480.0)
            .max_width(ctx.available_rect().width() * 0.9)
            .show(ctx, |ui| {
                crate::ui::components::dialog_content(ui);
                ui.horizontal(|ui| {
                    if let Some(index) = current_index {
                        ui.label(format!("{} of {}", index + 1, gallery.len()));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Close").clicked() {
                            close = true;
                        }
                    });
                });
                ui.add_space(8.0);
                if state.project_image_loading {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Loading image...");
                    });
                } else if let Some(texture) = &state.project_image {
                    let size = texture.size_vec2();
                    let max_width = (ctx.available_rect().width() * 0.8).min(1200.0);
                    let max_height = (ctx.available_rect().height() * 0.72).min(800.0);
                    let scale = (max_width / size.x).min(max_height / size.y).min(1.0);
                    ui.image((texture.id(), size * scale));
                } else if !state.project_image_error.is_empty() {
                    ui.colored_label(p.danger, &state.project_image_error);
                }
                if let Some(current_index) = current_index.filter(|_| gallery.len() > 1) {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Previous").clicked() {
                            next_image = Some(
                                gallery[(current_index + gallery.len() - 1) % gallery.len()]
                                    .clone(),
                            );
                        }
                        if ui.button("Next").clicked() {
                            next_image = Some(gallery[(current_index + 1) % gallery.len()].clone());
                        }
                    });
                }
            });
        if close {
            state.project_image_url = None;
            state.project_image = None;
            state.project_image_loading = false;
            state.project_image_error.clear();
            crate::utils::system::trim_process_memory();
        } else if let Some(url) = next_image {
            state.open_project_image(&url);
        }
    }
    if let Some((instance_id, kind, file_name, title)) = state.pending_content_delete.clone() {
        egui::Window::new("Remove installed content?")
            .order(egui::Order::Foreground)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .min_width(420.0)
            .max_width(420.0)
            .show(ctx, |ui| {
                crate::ui::components::dialog_content(ui);
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!("Remove {title} from this instance?")).color(p.text),
                );
                ui.label(RichText::new(&file_name).size(12.0).color(p.text2));
                ui.add_space(14.0);
                ui.columns(2, |columns| {
                    let width = columns[1].available_width();
                    if columns[0]
                        .add_sized(
                            [columns[0].available_width(), 36.0],
                            egui::Button::new("Cancel"),
                        )
                        .clicked()
                    {
                        state.pending_content_delete = None;
                    }
                    if crate::ui::components::sized_danger_button(&mut columns[1], "Remove", width)
                        .clicked()
                    {
                        state.pending_content_delete = None;
                        match crate::modrinth::install::remove_project_blocking(
                            &state.instances,
                            &instance_id,
                            kind,
                            &file_name,
                        ) {
                            Ok(()) => {
                                state.refresh_library();
                                state.notify("Content removed");
                            }
                            Err(error) => state.fail(error),
                        }
                    }
                });
                ui.add_space(4.0);
            });
    }
    if !state.notice.is_empty() {
        let fresh = state
            .notice_at
            .map(|t| t.elapsed() < std::time::Duration::from_secs(4))
            .unwrap_or(false);
        if fresh {
            egui::TopBottomPanel::bottom("notice")
                .frame(
                    egui::Frame::new()
                        .fill(crate::ui::theme::palette(ctx).elevated)
                        .stroke(Stroke::new(1.0_f32, crate::ui::theme::palette(ctx).border))
                        .inner_margin(egui::Margin::same(10)),
                )
                .show(ctx, |ui| {
                    crate::ui::components::dialog_content(ui);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&state.notice).color(p.text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Dismiss").clicked() {
                                state.notice.clear();
                                state.notice_at = None;
                            }
                        });
                    });
                });
        } else {
            state.notice.clear();
            state.notice_at = None;
        }
    }

    if !state.error_dialog.is_empty() {
        let msg = state.error_dialog.clone();
        egui::Window::new("Something went wrong")
            .order(egui::Order::Foreground)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                crate::ui::components::dialog_content(ui);
                ui.add(
                    egui::Label::new(RichText::new(&msg).color(p.text))
                        .selectable(true)
                        .wrap(),
                );
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if crate::ui::components::secondary_button(ui, "Copy error").clicked() {
                        ctx.copy_text(msg.clone());
                        state.notify("Error message copied to clipboard");
                    }
                    if crate::ui::components::primary_button(ui, "Close").clicked() {
                        state.error_dialog.clear();
                    }
                    if state.downloads_history.iter().any(|history| {
                        history.state == "failed" && state.retry_actions.contains_key(&history.id)
                    }) && crate::ui::components::secondary_button(ui, "Downloads & retry")
                        .clicked()
                    {
                        state.error_dialog.clear();
                        state.set_page(Page::Downloads);
                    }
                    if crate::ui::components::secondary_button(ui, "View Logs").clicked() {
                        state.error_dialog.clear();
                        state.set_page(Page::Logs);
                    }
                });
            });
    }

    if state.edit_instance.is_some() {
        let max_w = (ctx.screen_rect().width() - 40.0).clamp(360.0, 520.0);
        egui::Window::new("Edit Instance")
            .order(egui::Order::Foreground)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(max_w)
            .min_width(max_w)
            .max_width(max_w)
            .show(ctx, |ui| {
                crate::ui::components::dialog_content(ui);
                ui.set_width(max_w);
                show_edit_dialog(state, ui);
            });
    } else {
        ctx.data_mut(|data| {
            data.remove::<(String, bool, f64)>(egui::Id::new("edit-dh-detected"));
        });
    }

    if state.crash_report.is_some() {
        show_crash_dialog(state, ctx);
    }

    if state.changelog_modal.is_some() {
        crate::ui::changelog::show_modal(state, ctx);
    }

    if state.shortcuts_modal_open {
        show_shortcuts_dialog(state, ctx);
    }

    if !egui::Popup::is_any_open(ctx) && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        if matches!(
            state.changelog_modal,
            Some(crate::ui::changelog::ChangelogModal::WhatsNew(_))
        ) {
            crate::ui::changelog::dismiss_whats_new(state);
        } else {
            state.changelog_modal = None;
        }
        state.shortcuts_modal_open = false;
        state.error_dialog.clear();
        state.show_new_instance = false;
        crate::ui::pages::discover::close_detail(state);
        state.crash_report = None;
        state.edit_instance = None;
        state.pending_content_delete = None;
        state.screenshot_viewer = None;
        state.screenshot_full_image = None;
        state.project_image_url = None;
        state.project_image = None;
        state.project_image_loading = false;
        state.project_image_error.clear();
    }
}

fn handle_drag_and_drop(state: &mut AppState, ctx: &egui::Context) {
    let hovered = ctx.input(|i| !i.raw.hovered_files.is_empty());
    let dropped: Vec<std::path::PathBuf> = ctx.input(|i| {
        i.raw
            .dropped_files
            .iter()
            .filter_map(|f| f.path.clone())
            .collect()
    });
    if !dropped.is_empty() {
        crate::app::tasks::install_dropped_files(state, dropped);
    }
    if hovered {
        let p = palette(ctx);
        let screen = ctx.screen_rect();
        egui::Area::new(egui::Id::new("drag-drop-overlay"))
            .fixed_pos(screen.min)
            .order(egui::Order::Tooltip)
            .interactable(false)
            .show(ctx, |ui| {
                let painter = ui.painter();
                painter.rect_filled(screen, 0, Color32::from_black_alpha(155));
                let card = screen.shrink2(egui::vec2(
                    (screen.width() * 0.22).max(40.0),
                    (screen.height() * 0.30).max(40.0),
                ));
                painter.rect(
                    card,
                    CornerRadius::same(16),
                    p.elevated,
                    Stroke::new(2.0_f32, p.accent),
                    egui::StrokeKind::Inside,
                );
                let title = state
                    .selected()
                    .map(|c| format!("Drop files to install into {}", c.name))
                    .unwrap_or_else(|| "Drop files to import into MONORYX".to_string());
                painter.text(
                    card.center() - egui::vec2(0.0, 14.0),
                    egui::Align2::CENTER_CENTER,
                    title,
                    egui::FontId::proportional(19.0),
                    p.text,
                );
                painter.text(
                    card.center() + egui::vec2(0.0, 16.0),
                    egui::Align2::CENTER_CENTER,
                    "Supports .jar mods, world folders / .zip worlds, shaders, resource packs, .mrpack, custom .json profiles, and .ttf / .otf fonts",
                    egui::FontId::proportional(12.5),
                    p.text2,
                );
            });
    }
}

fn show_shortcuts_dialog(state: &mut AppState, ctx: &egui::Context) {
    let p = palette(ctx);
    let mut open = true;
    egui::Window::new("Keyboard Shortcuts")
        .order(egui::Order::Foreground)
        .collapsible(false)
        .resizable(false)
        .open(&mut open)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .min_width(420.0)
        .max_width(500.0)
        .show(ctx, |ui| {
            crate::ui::components::dialog_content(ui);
            ui.label(
                RichText::new("Global navigation and power-user shortcuts")
                    .size(12.0)
                    .color(p.text2),
            );
            ui.add_space(10.0);
            let rows = [
                ("Ctrl + K", "Open Command Palette & slash commands"),
                ("Ctrl + O", "Open active instance folder in File Manager"),
                ("Ctrl + /", "Open this Keyboard Shortcuts guide"),
                ("Ctrl + 1 .. 9", "Jump to Home, Instances, Worlds, Discover, Library, Screenshots, Downloads, Accounts, Settings"),
                ("F2", "Open Screenshots gallery"),
                ("Esc", "Close active modal or dialog"),
            ];
            for (keys, desc) in rows {
                ui.horizontal(|ui| {
                    egui::Frame::new()
                        .fill(p.elevated2)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(8, 3))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(keys)
                                    .monospace()
                                    .size(11.5)
                                    .strong()
                                    .color(p.accent),
                            );
                        });
                    ui.add_space(6.0);
                    ui.label(RichText::new(desc).size(12.5).color(p.text));
                });
                ui.add_space(4.0);
            }
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);
            ui.label(
                RichText::new("Command Palette slash tips: /studio, /rail, /folder, /mods, /shaders, /changelog, /aether, /paper")
                    .size(11.5)
                    .color(p.muted),
            );
        });
    if !open {
        state.shortcuts_modal_open = false;
    }
}

fn show_edit_dialog(state: &mut AppState, ui: &mut egui::Ui) {
    let Some(mut cfg) = state.edit_instance.clone() else {
        return;
    };

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 0.0);
        for (tab_idx, tab_name) in [(0, "General"), (1, "Performance"), (2, "Launch options")] {
            let is_selected = state.edit_tab == tab_idx;
            if crate::ui::components::pill_tab_button(ui, tab_name, is_selected).clicked() {
                state.edit_tab = tab_idx;
            }
        }
    });

    ui.add_space(12.0);

    let max_body_h = (ui.ctx().screen_rect().height() - 200.0).clamp(160.0, 420.0);
    egui::ScrollArea::vertical()
        .max_height(max_body_h)
        .auto_shrink([false, true])
        .show(ui, |ui| match state.edit_tab {
            0 => show_edit_general(state, ui, &mut cfg),
            1 => show_edit_performance(state, ui, &mut cfg),
            _ => show_edit_launch(ui, &mut cfg),
        });

    ui.add_space(14.0);
    ui.separator();
    ui.add_space(8.0);

    ui.horizontal(|ui| {
        if crate::ui::components::secondary_button(ui, "Cancel").clicked() {
            state.edit_instance = None;
            state.edit_error.clear();
        }
        if crate::ui::components::secondary_button(ui, "Manage content").clicked() {
            state.selected_instance = Some(cfg.id.clone());
            state.edit_instance = None;
            state.refresh_library();
            state.set_page(Page::Library);
        }
        if crate::ui::components::secondary_button(ui, "Export .zip").clicked() {
            state.export_instance(cfg.clone(), true);
        }
        if crate::ui::components::secondary_button(ui, "Export .mrpack")
            .on_hover_text("Export as a Modrinth .mrpack modpack shareable with friends.")
            .clicked()
        {
            state.export_instance_mrpack(cfg.clone());
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if crate::ui::components::primary_button(ui, "Save changes").clicked() {
                match cfg.validate() {
                    Ok(()) => {
                        if let Err(e) = state.instances.save(&cfg) {
                            state.edit_error = e.user_message();
                        } else {
                            state.edit_instance = None;
                            state.edit_error.clear();
                            state.refresh_instances();
                            state.notify("Instance saved");
                        }
                    }
                    Err(e) => state.edit_error = e.user_message(),
                }
            }
            if !state.edit_error.is_empty() {
                ui.label(
                    RichText::new(&state.edit_error)
                        .size(11.5)
                        .color(palette(ui.ctx()).danger),
                );
            }
        });
    });

    if state.edit_instance.is_some() {
        state.edit_instance = Some(cfg);
    }
}

fn show_edit_general(
    state: &mut AppState,
    ui: &mut egui::Ui,
    cfg: &mut crate::instance::config::InstanceConfig,
) {
    let p = palette(ui.ctx());
    state.ensure_instance_icon(&cfg.id);

    ui.horizontal(|ui| {
        let icon_size = egui::vec2(52.0, 52.0);
        if let Some(tex) = state.instance_icons.get(&cfg.id) {
            ui.add(egui::Image::new((tex.id(), icon_size)).corner_radius(CornerRadius::same(10)));
        } else {
            let (rect, _) = ui.allocate_exact_size(icon_size, egui::Sense::hover());
            ui.painter().rect(
                rect,
                CornerRadius::same(10),
                p.elevated2,
                Stroke::new(1.0_f32, p.border),
                egui::StrokeKind::Inside,
            );
            let initial = cfg
                .name
                .chars()
                .next()
                .unwrap_or('M')
                .to_ascii_uppercase()
                .to_string();
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                initial,
                egui::FontId::proportional(20.0),
                p.accent,
            );
        }
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                if crate::ui::components::secondary_button(ui, "Set icon...").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Image", &["png", "jpg", "jpeg", "webp"])
                        .pick_file()
                    {
                        match state.set_instance_icon(&cfg.id, &path) {
                            Ok(()) => state.notify("Instance icon updated"),
                            Err(err) => state.edit_error = err,
                        }
                    }
                }
                if state.instance_icons.contains_key(&cfg.id)
                    && crate::ui::components::secondary_button(ui, "Reset icon").clicked()
                {
                    state.clear_instance_icon(&cfg.id);
                    state.notify("Instance icon reset");
                }
            });
            ui.add_space(4.0);
            ui.checkbox(&mut cfg.pinned, "Pin this instance to top of lists");
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Banner:").size(12.0).color(p.text2));
                let current = if cfg.banner_style.is_empty() {
                    "auto".to_string()
                } else {
                    cfg.banner_style.clone()
                };
                let mut pick = current.clone();
                egui::ComboBox::from_id_salt("edit-instance-banner")
                    .selected_text(if current == "auto" {
                        "Auto".to_string()
                    } else {
                        current.clone()
                    })
                    .show_ui(ui, |ui| {
                        for style in crate::ui::components::banner_styles() {
                            let label = if style == "auto" {
                                "Auto (per instance)".to_string()
                            } else {
                                style.to_string()
                            };
                            ui.selectable_value(&mut pick, style.to_string(), label);
                        }
                    });
                if pick != current {
                    cfg.banner_style = if pick == "auto" { String::new() } else { pick };
                }
                ui.label(
                    RichText::new("Original generated artwork, no screenshots needed.")
                        .size(11.0)
                        .color(p.muted),
                );
            });
        });
    });

    ui.add_space(12.0);
    crate::ui::components::field_label(ui, "INSTANCE NAME");
    crate::ui::components::limited_text_edit(
        ui,
        "edit-instance-name",
        &mut cfg.name,
        crate::ui::components::limits::INSTANCE_NAME,
        "Instance name",
    );
    ui.add_space(3.0);
    ui.label(
        RichText::new("This name appears in Home and Library.")
            .size(11.5)
            .color(p.text2),
    );
    ui.add_space(14.0);

    crate::ui::components::field_label(ui, "VERSION & RUNTIME");
    egui::Frame::new()
        .fill(p.elevated2)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                crate::ui::components::badge(ui, &format!("Minecraft {}", cfg.minecraft_version));
                let loader_text = if cfg.loader == crate::instance::config::LoaderKind::Custom {
                    cfg.loader_badge().to_string()
                } else if cfg.loader_version.is_empty() {
                    cfg.loader.display_name().to_string()
                } else {
                    format!("{} {}", cfg.loader.display_name(), cfg.loader_version)
                };
                crate::ui::components::badge(ui, &loader_text);
            });

            ui.add_space(10.0);
            ui.label(
                RichText::new("UPGRADE MINECRAFT VERSION")
                    .size(11.0)
                    .strong()
                    .color(p.text),
            );
            if cfg.loader == crate::instance::config::LoaderKind::Custom {
                ui.label(
                    RichText::new(
                        "Custom Software instances cannot be upgraded automatically. Create a new instance for the target version and copy your saves and mods over.",
                    )
                    .size(11.5)
                    .color(p.text2),
                );
            } else {
                let options: Vec<String> = state
                    .selected_version_list()
                    .into_iter()
                    .filter(|v| v != &cfg.minecraft_version)
                    .collect();
                if state.upgrade_target.is_empty()
                    || state
                        .upgrade_assessment
                        .as_ref()
                        .is_some_and(|a| a.from_version != cfg.minecraft_version)
                {
                    if let Some(first) = options.first() {
                        state.upgrade_target.clone_from(first);
                    }
                }
                ui.horizontal_wrapped(|ui| {
                    if !options.is_empty() {
                        let mut pick = state.upgrade_target.clone();
                        egui::ComboBox::from_id_salt("mc-upgrade-target")
                            .selected_text(pick.clone())
                            .show_ui(ui, |ui| {
                                for option in options.iter().take(60) {
                                    ui.selectable_value(&mut pick, option.clone(), option.clone());
                                }
                            });
                        if pick != state.upgrade_target {
                            state.upgrade_target = pick;
                            state.upgrade_assessment = None;
                            state.upgrade_confirm_for = None;
                        }
                    }
                    ui.add(
                        egui::TextEdit::singleline(&mut state.upgrade_target)
                            .desired_width(110.0)
                            .hint_text("e.g. 26.4"),
                    );
                });
                ui.label(
                    RichText::new(
                        "Type any version ID here, including betas when enabled. Upgrading keeps your worlds, quarantines mods built for other versions instead of deleting them, and can be rolled back.",
                    )
                    .size(11.5)
                    .color(p.text2),
                );
                if let Some(report) = &state.upgrade_assessment {
                    if report.from_version == cfg.minecraft_version
                        && report.to_version == state.upgrade_target.trim()
                    {
                        ui.add_space(4.0);
                        for line in report.summary_lines() {
                            ui.label(RichText::new(line).size(11.5).color(p.text2));
                        }
                    }
                }
                let busy = state.mc_upgrade_busy.as_deref() == Some(&cfg.id)
                    || state.upgrade_checking
                    || state.playing.get(&cfg.id).copied().unwrap_or(false);
                let mut check_compat = false;
                ui.horizontal_wrapped(|ui| {
                    ui.add_enabled_ui(!busy, |ui| {
                        if crate::ui::components::secondary_button(
                            ui,
                            if state.upgrade_checking {
                                "Checking..."
                            } else {
                                "Check compatibility"
                            },
                        )
                        .clicked()
                        {
                            check_compat = true;
                        }
                    });
                    if busy {
                        ui.spinner();
                    } else if state.upgrade_confirm_for.as_deref() == Some(&cfg.id) {
                        if crate::ui::components::primary_button(
                            ui,
                            &format!("Confirm upgrade to {}", state.upgrade_target.trim()),
                        )
                        .clicked()
                        {
                            crate::app::tasks::upgrade_instance_mc(
                                state,
                                cfg.id.clone(),
                                state.upgrade_target.trim().to_string(),
                            );
                        }
                        if crate::ui::components::secondary_button(ui, "Cancel upgrade").clicked()
                        {
                            state.upgrade_confirm_for = None;
                        }
                    } else if crate::ui::components::primary_button(
                        ui,
                        &format!("Upgrade to {}", state.upgrade_target.trim()),
                    )
                    .clicked()
                    {
                        state.upgrade_confirm_for = Some(cfg.id.clone());
                    }
                });
                if check_compat {
                    crate::app::tasks::check_upgrade_compatibility(
                        state,
                        cfg.clone(),
                        state.upgrade_target.clone(),
                    );
                }
                if !cfg.upgrade_history.is_empty() {
                    if let Some(last) = cfg.upgrade_history.last() {
                        ui.label(
                            RichText::new(format!(
                                "Last upgrade: {} to {} ({})",
                                last.from_version, last.to_version, last.at
                            ))
                            .size(11.5)
                            .color(p.text2),
                        );
                        if crate::ui::components::secondary_button(ui, "Roll back last upgrade")
                            .clicked()
                        {
                            match crate::instance::upgrade::rollback_last_upgrade(
                                &state.instances,
                                &cfg.id,
                            ) {
                                Ok(rolled) => {
                                    *cfg = rolled;
                                    state.upgrade_assessment = None;
                                    state.upgrade_confirm_for = None;
                                    state.notify("Upgrade rolled back");
                                }
                                Err(error) => state.edit_error = error.user_message(),
                            }
                        }
                    }
                }
            }

            if !matches!(
                cfg.loader,
                crate::instance::config::LoaderKind::Vanilla
                    | crate::instance::config::LoaderKind::Custom
            ) {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let checking = state.loader_update_checking.as_deref() == Some(&cfg.id);
                    let installing = state.loader_update_busy.as_deref() == Some(&cfg.id);
                    let mut check_clicked = false;
                    ui.add_enabled_ui(!checking && !installing, |ui| {
                        if crate::ui::components::secondary_button(ui, "Check for loader updates")
                            .clicked()
                        {
                            check_clicked = true;
                        }
                    });
                    if check_clicked {
                        state.loader_update_checking = Some(cfg.id.clone());
                        state.loader_update_candidate = None;
                        state.loader_update_error.clear();
                        crate::app::tasks::check_loader_update(state, cfg.id.clone());
                    }
                    if checking || installing {
                        ui.spinner();
                        ui.label(
                            RichText::new(if checking {
                                "Checking..."
                            } else {
                                "Installing..."
                            })
                            .size(11.5)
                            .color(p.text2),
                        );
                    }
                    if let Some((id, version)) = state.loader_update_candidate.clone() {
                        if id == cfg.id {
                            let mut install_clicked = false;
                            ui.add_enabled_ui(!installing, |ui| {
                                if crate::ui::components::primary_button(
                                    ui,
                                    &format!("Install {version}"),
                                )
                                .clicked()
                                {
                                    install_clicked = true;
                                }
                            });
                            if install_clicked {
                                state.loader_update_busy = Some(cfg.id.clone());
                                state.loader_update_error.clear();
                                crate::app::tasks::install_loader_update(
                                    state,
                                    cfg.id.clone(),
                                    version,
                                );
                            }
                        }
                    }
                });
                if !state.loader_update_error.is_empty() {
                    ui.add_space(4.0);
                    ui.colored_label(p.danger, &state.loader_update_error);
                }
            }
        });

    if cfg.loader == crate::instance::config::LoaderKind::Custom {
        ui.add_space(14.0);
        crate::ui::components::field_label(ui, "CUSTOM SOFTWARE");
        crate::ui::components::limited_text_edit(
            ui,
            "edit-custom-software-label",
            &mut cfg.custom_software_label,
            64,
            "e.g. Custom Client, Babric, Cleanroom...",
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Version JSON:").size(12.0).color(p.text2));
            let active_profile = if cfg.custom_version_json.is_empty() {
                "Vanilla base (default)".to_string()
            } else {
                cfg.custom_version_json.clone()
            };
            ui.label(
                RichText::new(active_profile)
                    .size(12.0)
                    .strong()
                    .color(p.text),
            );
            if crate::ui::components::secondary_button(ui, "Import .json...").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Version JSON", &["json"])
                    .pick_file()
                {
                    match crate::loaders::custom::import_custom_version_json(&state.paths, &path) {
                        Ok(id) => {
                            cfg.custom_version_json = id.clone();
                            cfg.loader_version = id;
                            cfg.resolved_version_id.clear();
                            state.notify("Imported custom version profile. Save changes to apply.");
                        }
                        Err(err) => state.edit_error = err.user_message(),
                    }
                }
            }
            if !cfg.custom_version_json.is_empty()
                && crate::ui::components::secondary_button(ui, "Clear").clicked()
            {
                cfg.custom_version_json.clear();
                cfg.loader_version = "custom".to_string();
                cfg.resolved_version_id.clear();
            }
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Extra classpath JARs:")
                    .size(12.0)
                    .color(p.text2),
            );
            if crate::ui::components::secondary_button(ui, "+ Add JAR...").clicked() {
                if let Some(files) = rfd::FileDialog::new()
                    .add_filter("Java Archive", &["jar", "zip"])
                    .pick_files()
                {
                    let inst_dir = state.instances.instance_dir(&cfg.id);
                    for file in files {
                        match crate::loaders::custom::attach_custom_jar(&inst_dir, &file) {
                            Ok(name) => {
                                if !cfg.custom_extra_jars.contains(&name) {
                                    cfg.custom_extra_jars.push(name);
                                }
                            }
                            Err(err) => state.edit_error = err.user_message(),
                        }
                    }
                }
            }
        });
        let mut remove_jar: Option<String> = None;
        for jar in &cfg.custom_extra_jars {
            ui.horizontal(|ui| {
                ui.label(RichText::new(jar).size(11.5).monospace().color(p.text));
                if ui.small_button("Remove").clicked() {
                    remove_jar = Some(jar.clone());
                }
            });
        }
        if let Some(jar) = remove_jar {
            let inst_dir = state.instances.instance_dir(&cfg.id);
            let _ = crate::loaders::custom::remove_custom_jar(&inst_dir, &jar);
            cfg.custom_extra_jars.retain(|item| item != &jar);
        }
    }

    ui.add_space(14.0);
    crate::ui::components::field_label(ui, "QUICK ACTIONS");
    ui.horizontal_wrapped(|ui| {
        crate::ui::components::open_folder_split_button(
            ui,
            "edit-inst-folder",
            &state.instances.game_dir(&cfg.id),
            None,
            "Open Folder",
        );
        if crate::ui::components::secondary_button(ui, "Manage mods & files").clicked() {
            state.selected_instance = Some(cfg.id.clone());
            state.edit_instance = None;
            state.refresh_library();
            state.set_page(Page::Library);
        }
    });
}

fn show_edit_performance(
    state: &mut AppState,
    ui: &mut egui::Ui,
    cfg: &mut crate::instance::config::InstanceConfig,
) {
    let p = palette(ui.ctx());
    crate::ui::components::field_label(ui, "MEMORY ALLOCATION");
    let mut boost_val = cfg.boost_mode.unwrap_or(state.config.boost_mode);
    if ui
        .checkbox(&mut boost_val, "Eco mode (lower game memory limit)")
        .changed()
    {
        cfg.boost_mode = Some(boost_val);
    }
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        for (label, value) in [
            ("Minimum", &mut cfg.memory_min_mb),
            ("Maximum", &mut cfg.memory_max_mb),
        ] {
            ui.label(RichText::new(label).size(12.0).color(p.text2));
            let mut gb = *value as f64 / 1024.0;
            if ui
                .add(
                    egui::DragValue::new(&mut gb)
                        .range(0.5..=128.0)
                        .speed(0.25)
                        .suffix(" GB"),
                )
                .changed()
            {
                *value = (gb * 1024.0).round() as u64;
            }
        }
    });
    ui.add_space(3.0);
    ui.label(
        RichText::new("Allocated memory dynamically scales up to the maximum during gameplay.")
            .size(11.0)
            .color(p.text2),
    );

    ui.add_space(14.0);
    crate::ui::components::field_label(ui, "JAVA RUNTIME");
    ui.label(
        RichText::new("Choose the Java installation used to launch Minecraft.")
            .size(11.5)
            .color(p.text2),
    );
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt("edit-instance-java-mode")
            .selected_text(match cfg.java_mode {
                crate::instance::config::JavaMode::Automatic => "Automatic",
                crate::instance::config::JavaMode::System => "System",
                crate::instance::config::JavaMode::Custom => "Custom",
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut cfg.java_mode,
                    crate::instance::config::JavaMode::Automatic,
                    "Automatic",
                );
                ui.selectable_value(
                    &mut cfg.java_mode,
                    crate::instance::config::JavaMode::System,
                    "System",
                );
                ui.selectable_value(
                    &mut cfg.java_mode,
                    crate::instance::config::JavaMode::Custom,
                    "Custom",
                );
            });
        if cfg.java_mode == crate::instance::config::JavaMode::Custom {
            crate::ui::components::limited_text_edit(
                ui,
                "edit-instance-java-path",
                &mut cfg.java_path,
                crate::ui::components::limits::PATH,
                "C:\\Program Files\\Java\\bin\\javaw.exe",
            );
            if crate::ui::components::secondary_button(ui, "Browse").clicked() {
                if let Some(p) = rfd::FileDialog::new().pick_file() {
                    cfg.java_path = p.display().to_string();
                }
            }
        }
    });

    ui.add_space(14.0);
    crate::ui::components::field_label(ui, "JVM PRESETS");
    ui.label(
        RichText::new("Apply garbage collector optimizations suited for your hardware.")
            .size(11.5)
            .color(p.text2),
    );
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        let java_major =
            crate::java::runtime::required_major_for_version(&cfg.minecraft_version, None)
                .unwrap_or(21);
        for preset in [
            crate::config::JvmPreset::Aikar,
            crate::config::JvmPreset::Shenandoah,
            crate::config::JvmPreset::GenerationalZgc,
            crate::config::JvmPreset::HighThroughput,
            crate::config::JvmPreset::LowMemory,
        ] {
            let is_active =
                cfg.jvm_args == preset.flags() || cfg.jvm_args == preset.flags_for_java(java_major);
            if crate::ui::components::pill_tab_button(ui, preset.short_name(), is_active)
                .on_hover_text(preset.label())
                .clicked()
            {
                cfg.jvm_args = preset.flags_for_java(java_major).to_string();
            }
        }
        if !cfg.jvm_args.is_empty() && ui.button("Clear").clicked() {
            cfg.jvm_args.clear();
        }
    });

    ui.add_space(6.0);
    crate::ui::components::limited_text_edit_with_hint(
        ui,
        "edit-instance-jvm",
        &mut cfg.jvm_args,
        crate::ui::components::limits::JVM_ARGS,
        "-Xmx4G",
        "Passed to the JVM before the game class.",
    );

    show_distant_horizons_hint(state, ui, cfg, boost_val);
}

fn show_distant_horizons_hint(
    state: &AppState,
    ui: &mut egui::Ui,
    cfg: &mut crate::instance::config::InstanceConfig,
    boost_on: bool,
) {
    let cache_id = egui::Id::new("edit-dh-detected");
    let now = ui.ctx().input(|input| input.time);
    let has_dh = match ui
        .ctx()
        .data(|data| data.get_temp::<(String, bool, f64)>(cache_id))
    {
        Some((id, detected, checked_at))
            if id == cfg.id && now >= checked_at && now - checked_at < 1.0 =>
        {
            detected
        }
        _ => {
            let detected = state.instances.has_distant_horizons(&cfg.id);
            ui.ctx()
                .data_mut(|data| data.insert_temp(cache_id, (cfg.id.clone(), detected, now)));
            detected
        }
    };
    if !has_dh {
        return;
    }

    let eco_limit = crate::utils::system::default_boost_max_memory_mb();
    let effective_max_mb = crate::utils::system::game_memory_limit_mb(
        cfg.memory_max_mb,
        boost_on,
        crate::utils::system::default_max_memory_mb(),
        eco_limit,
    );
    let total_mb = crate::utils::system::total_memory_mb();
    let can_recommend_4gb = total_mb == 0 || total_mb >= 6144;
    let low_ram = can_recommend_4gb && effective_max_mb < 4096;

    let java_major = crate::java::runtime::required_major_for_version(&cfg.minecraft_version, None)
        .unwrap_or(21);
    let effective_jvm = if !cfg.jvm_args.trim().is_empty() {
        cfg.jvm_args.as_str()
    } else if state.config.jvm_preset != crate::config::JvmPreset::None {
        state.config.jvm_preset.flags_for_java(java_major)
    } else {
        state.config.default_jvm_args.as_str()
    };
    let java_21_plus = java_major >= 21;
    let needs_zgc = java_21_plus
        && !effective_jvm.contains("UseZGC")
        && !effective_jvm.contains("UseShenandoahGC");

    if !low_ram && !needs_zgc {
        return;
    }

    let p = palette(ui.ctx());
    let (message, action_label) = match (low_ram, needs_zgc) {
        (true, true) => (
            "Distant Horizons detected. Allocate at least 4 GB RAM and switch to ZGC to reduce stutter.",
            "Use 4 GB + ZGC",
        ),
        (true, false) => (
            "Distant Horizons detected. Allocate at least 4 GB RAM to avoid low-memory stutter.",
            "Use 4 GB RAM",
        ),
        (false, true) => (
            "Distant Horizons detected. ZGC reduces GC stutter compared with G1GC on Java 21+.",
            "Use ZGC",
        ),
        (false, false) => return,
    };

    ui.add_space(10.0);
    egui::Frame::new()
        .fill(p.elevated2)
        .stroke(Stroke::new(1.0_f32, p.warning))
        .corner_radius(CornerRadius::same(crate::ui::theme::control_radius(
            ui.ctx(),
        )))
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.label(RichText::new(message).size(11.5).color(p.text));
            ui.add_space(6.0);
            if crate::ui::components::secondary_button(ui, action_label).clicked() {
                if low_ram {
                    cfg.memory_max_mb = cfg.memory_max_mb.max(4096);
                    if boost_on && eco_limit < 4096 {
                        cfg.boost_mode = Some(false);
                    }
                }
                if needs_zgc {
                    cfg.jvm_args = crate::config::JvmPreset::GenerationalZgc
                        .flags_for_java(java_major)
                        .to_string();
                }
            }
        });
}

fn show_edit_launch(ui: &mut egui::Ui, cfg: &mut crate::instance::config::InstanceConfig) {
    let p = palette(ui.ctx());
    crate::ui::components::field_label(ui, "WINDOW SIZE");
    ui.label(
        RichText::new("Initial window resolution when Minecraft starts.")
            .size(11.5)
            .color(p.text2),
    );
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let mut w = cfg.width.map(|v| v.to_string()).unwrap_or_default();
        let mut h = cfg.height.map(|v| v.to_string()).unwrap_or_default();
        ui.label(RichText::new("Width:").size(12.0).color(p.text2));
        if ui
            .add(
                egui::TextEdit::singleline(&mut w)
                    .margin(egui::vec2(10.0, 8.0))
                    .min_size(egui::vec2(0.0, 34.0))
                    .desired_width(75.0)
                    .hint_text("Default"),
            )
            .changed()
        {
            cfg.width = w.parse().ok();
        }
        ui.add_space(14.0);
        ui.label(RichText::new("Height:").size(12.0).color(p.text2));
        if ui
            .add(
                egui::TextEdit::singleline(&mut h)
                    .margin(egui::vec2(10.0, 8.0))
                    .min_size(egui::vec2(0.0, 34.0))
                    .desired_width(75.0)
                    .hint_text("Default"),
            )
            .changed()
        {
            cfg.height = h.parse().ok();
        }
    });
    ui.add_space(6.0);
    ui.checkbox(&mut cfg.fullscreen, "Start in fullscreen mode");

    ui.add_space(14.0);
    crate::ui::components::field_label(ui, "GAME ARGUMENTS");
    ui.label(
        RichText::new("Custom command line arguments passed directly to Minecraft.")
            .size(11.5)
            .color(p.text2),
    );
    ui.add_space(4.0);
    crate::ui::components::limited_text_edit_with_hint(
        ui,
        "edit-instance-game-args",
        &mut cfg.game_args,
        crate::ui::components::limits::GAME_ARGS,
        "--username Steve",
        "Appended to the game command line.",
    );

    ui.add_space(14.0);
    crate::ui::components::field_label(ui, "SANDBOX");
    ui.label(
        RichText::new(
            "Runs Minecraft with a confined home folder and a scrubbed environment. On Linux this uses a bubblewrap filesystem sandbox when installed; on Windows and macOS it confines HOME and removes loader-injection variables. Worlds, mods, and saves stay in this instance either way.",
        )
        .size(11.5)
        .color(p.text2),
    );
    ui.add_space(4.0);
    ui.checkbox(&mut cfg.sandbox, "Run this instance in a sandbox");
    if cfg.sandbox {
        ui.checkbox(
            &mut cfg.sandbox_isolate_network,
            "Block network access in the sandbox (breaks servers and account refresh)",
        );
    }
}

pub(super) fn page_icon_size(page: Page, base: f32) -> f32 {
    match page {
        Page::Accounts | Page::Settings => base * 1.15,
        Page::Home => base * 0.95,
        _ => base,
    }
}

pub(super) fn page_icon(page: Page) -> &'static str {
    match page {
        Page::Onboarding => "✨",
        Page::Home => "🏠",
        Page::Instances => "📦",
        Page::Servers => "⚡",
        Page::Skins => "🎨",
        Page::Worlds => "📁",
        Page::Discover => "🔍",
        Page::Library => "🔖",
        Page::Screenshots => "🖼",
        Page::Downloads => "📥",
        Page::Nexeu => "🔗",
        Page::Accounts => "👤",
        Page::Settings => "⚙",
        Page::Logs => "📄",
    }
}

pub(super) fn page_tooltip(page: Page) -> &'static str {
    match page {
        Page::Home => "Home · Your selected instance, quick actions, and recent activity",
        Page::Instances => "Instances · Create, configure, and manage Minecraft installations",
        Page::Servers => {
            "Servers · Saved multiplayer servers, live status, playtime, and 1-click join"
        }
        Page::Skins => "Skins · Preview Minecraft skins and manage your appearance.",
        Page::Worlds => "Worlds & Files · Browse world saves, resource packs, and instance files",
        Page::Discover => "Discover · Search and install mods, modpacks, and shaders",
        Page::Library => "Library · Installed mods and content across your instances",
        Page::Screenshots => "Screenshots · View, organize, and export in-game screenshots",
        Page::Downloads => "Downloads · Active game and mod downloads",
        Page::Nexeu => "Nexeu Servers · Partner Minecraft community servers",
        Page::Accounts => "Accounts · Switch player accounts or manage offline mode",
        Page::Settings => "Settings · Launcher preferences, Java runtimes, and themes",
        Page::Logs => "Logs · Launcher and game crash diagnostic logs",
        Page::Onboarding => "Setup",
    }
}

pub(super) struct AccountView {
    pub username: String,
    pub uuid: uuid::Uuid,
    pub offline: bool,
}

impl AccountView {
    pub(super) fn from_state(state: &AppState) -> Option<Self> {
        state.config.active_account_ref().map(|account| Self {
            username: account.username().to_string(),
            uuid: account.uuid(),
            offline: account.is_offline(),
        })
    }

    pub(super) fn kind_label(&self) -> &'static str {
        if self.offline {
            "Offline"
        } else {
            "Microsoft"
        }
    }
}

fn show_crash_dialog(state: &mut AppState, ctx: &egui::Context) {
    use crate::minecraft::diagnostics::NextStep;
    use crate::ui::components::{card_frame, primary_button, secondary_button};
    let p = palette(ctx);
    let Some(info) = state.crash_report.clone() else {
        return;
    };
    let mut open = true;
    let mut close = false;
    let mut next = None;
    let mut fix_action: Option<crate::minecraft::diagnostics::FixAction> = None;
    let screen = ctx.input(|input| input.screen_rect());
    egui::Area::new(egui::Id::new("crash_modal_backdrop"))
        .fixed_pos(screen.min)
        .order(egui::Order::Middle)
        .show(ctx, |ui| {
            crate::ui::components::dialog_content(ui);
            ui.allocate_rect(screen, egui::Sense::click());
            ui.painter()
                .rect_filled(screen, 0, Color32::from_black_alpha(150));
        });
    egui::Window::new("Let's get you back in game")
        .order(egui::Order::Foreground)
        .id(egui::Id::new("friendly-crash-report"))
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_width((screen.width() * 0.8).clamp(600.0, 1020.0))
        .max_size(screen.size() - egui::vec2(28.0, 28.0))
        .vscroll(true)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .show(ctx, |ui| {
            crate::ui::components::dialog_content(ui);
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&info.instance_name).strong().color(p.text2));
                crate::ui::components::badge(
                    ui,
                    &format!(
                        "Exit {}",
                        crate::minecraft::crash::format_exit_code(info.exit_code)
                    ),
                );
            });
            ui.label(
                RichText::new(&info.advice.title)
                    .size(24.0)
                    .strong()
                    .color(p.text),
            );
            ui.label(
                RichText::new(&info.advice.explanation)
                    .size(14.0)
                    .color(p.text2),
            );
            ui.add_space(12.0);
            card_frame(ui, |ui| {
                ui.label(
                    RichText::new("What to try")
                        .size(16.0)
                        .strong()
                        .color(p.text),
                );
                for (index, step) in info.advice.steps.iter().enumerate() {
                    ui.label(
                        RichText::new(format!("{}. {step}", index + 1))
                            .size(13.0)
                            .color(p.text),
                    );
                }
                if !info.advice.actions.is_empty() {
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("ONE-CLICK AUTO-FIX")
                            .size(11.0)
                            .strong()
                            .color(p.accent),
                    );
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for action in &info.advice.actions {
                            let btn_label = match action {
                                crate::minecraft::diagnostics::FixAction::SearchMod(name) => {
                                    format!("Search & install {name}")
                                }
                                crate::minecraft::diagnostics::FixAction::IncreaseMemoryMb(mb) => {
                                    format!("Increase RAM to {:.1} GB", *mb as f64 / 1024.0)
                                }
                                crate::minecraft::diagnostics::FixAction::UseAutomaticJava => {
                                    "Switch to Automatic Java".to_string()
                                }
                                crate::minecraft::diagnostics::FixAction::RepairInstance => {
                                    "Repair game files now".to_string()
                                }
                                crate::minecraft::diagnostics::FixAction::DisableEcoMode => {
                                    "Turn off Eco mode".to_string()
                                }
                            };
                            if primary_button(ui, &btn_label).clicked() {
                                fix_action = Some(action.clone());
                            }
                        }
                    });
                }
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    let label = match info.advice.next {
                        NextStep::Mods => "Review mods",
                        NextStep::Settings => "Open instance settings",
                        NextStep::Repair => "Repair game files",
                        NextStep::Logs => "View full logs",
                    };
                    if primary_button(ui, label).clicked() {
                        next = Some(info.advice.next);
                    }
                    if secondary_button(ui, "Copy report")
                        .on_hover_text("Copy the explanation and log to your clipboard.")
                        .clicked()
                    {
                        ctx.copy_text(format!(
                            "MONORYX crash report\nInstance: {}\nExit: {}\n{}\n{}\n\n{}\n\n{}",
                            info.instance_name,
                            info.exit_code,
                            info.advice.title,
                            info.advice.explanation,
                            info.summary,
                            info.details
                        ));
                        state.notify("Report copied. You can paste it when asking for help.");
                    }
                    if secondary_button(ui, "Close").clicked() {
                        close = true;
                    }
                });
            });
            if !info.advice.evidence.is_empty() {
                ui.add_space(8.0);
                ui.label(
                    RichText::new("From the game log")
                        .size(12.0)
                        .strong()
                        .color(p.text2),
                );
                for evidence in &info.advice.evidence {
                    ui.add(
                        egui::Label::new(RichText::new(evidence).size(12.0).color(p.text2))
                            .wrap()
                            .selectable(true),
                    );
                }
            }
            ui.add_space(10.0);
            egui::CollapsingHeader::new("Technical details")
                .id_salt("crash-technical")
                .show(ui, |ui| {
                    ui.label(RichText::new(&info.source_label).size(11.5).color(p.muted));
                    ui.label(RichText::new(&info.summary).color(p.text2));
                    egui::ScrollArea::both()
                        .id_salt("crash-log-text")
                        .max_height((screen.height() * 0.36).max(160.0))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&info.details)
                                        .monospace()
                                        .size(12.0)
                                        .color(p.text),
                                )
                                .selectable(true),
                            );
                        });
                    ui.horizontal_wrapped(|ui| {
                        if secondary_button(ui, "View full logs").clicked() {
                            next = Some(NextStep::Logs);
                        }
                        if secondary_button(ui, "Open reports folder").clicked() {
                            let _ = std::fs::create_dir_all(&info.crash_reports_dir);
                            let _ = open::that(&info.crash_reports_dir);
                        }
                    });
                });
            egui::CollapsingHeader::new("Share a link for help")
                .id_salt("crash-sharing")
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(
                            "This uploads the log to mclo.gs. Anyone with the link can read it.",
                        )
                        .size(12.0)
                        .color(p.text2),
                    );
                    ui.add_enabled_ui(!state.crash_share_loading, |ui| {
                        if secondary_button(ui, "Upload to mclo.gs").clicked() {
                            state.share_crash_log();
                        }
                    });
                    if state.crash_share_loading {
                        ui.spinner();
                    }
                    if let Some(url) = state.crash_share_url.clone() {
                        ui.hyperlink_to(&url, &url);
                        if secondary_button(ui, "Copy link").clicked() {
                            ctx.copy_text(url);
                            state.notify("Link copied");
                        }
                    }
                    if !state.crash_share_error.is_empty() {
                        ui.colored_label(p.danger, &state.crash_share_error);
                    }
                });
            ui.add_space(6.0);
        });
    if let Some(action) = fix_action {
        state.selected_instance = Some(info.instance_id.clone());
        match action {
            crate::minecraft::diagnostics::FixAction::SearchMod(mod_name) => {
                state.search.query = mod_name;
                state.sync_search_filters();
                state.set_page(Page::Discover);
                state.run_search();
            }
            crate::minecraft::diagnostics::FixAction::IncreaseMemoryMb(mb) => {
                if let Ok(mut cfg) = state.instances.get(&info.instance_id) {
                    cfg.memory_max_mb = cfg.memory_max_mb.max(mb);
                    let _ = state.instances.save(&cfg);
                    state.refresh_instances();
                    state.notify(format!(
                        "Raised {} memory limit to {:.1} GB.",
                        cfg.name,
                        cfg.memory_max_mb as f64 / 1024.0
                    ));
                }
            }
            crate::minecraft::diagnostics::FixAction::UseAutomaticJava => {
                if let Ok(mut cfg) = state.instances.get(&info.instance_id) {
                    cfg.java_mode = crate::instance::config::JavaMode::Automatic;
                    cfg.java_path.clear();
                    let _ = state.instances.save(&cfg);
                    state.refresh_instances();
                    state.notify(format!("Switched {} to Automatic Java.", cfg.name));
                }
            }
            crate::minecraft::diagnostics::FixAction::DisableEcoMode => {
                if let Ok(mut cfg) = state.instances.get(&info.instance_id) {
                    cfg.boost_mode = Some(false);
                    let _ = state.instances.save(&cfg);
                    state.refresh_instances();
                    state.notify(format!("Disabled Eco mode for {}.", cfg.name));
                }
            }
            crate::minecraft::diagnostics::FixAction::RepairInstance => {
                crate::app::tasks::repair_instance(state, info.instance_id.clone());
            }
        }
        close = true;
    } else if let Some(next) = next {
        state.selected_instance = Some(info.instance_id.clone());
        state.save_config();
        state.refresh_library();
        match next {
            NextStep::Mods => state.set_page(Page::Library),
            NextStep::Settings => {
                state.edit_instance = state.selected();
            }
            NextStep::Logs => state.set_page(Page::Logs),
            NextStep::Repair => crate::app::tasks::repair_instance(state, info.instance_id),
        }
        close = true;
    }
    if !open || close || ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
        state.crash_report = None;
    }
}
