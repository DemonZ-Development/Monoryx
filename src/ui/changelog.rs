use crate::app::events::Page;
use crate::app::state::AppState;
use crate::config::{LauncherConfig, UiStyle};
use crate::ui::theme::{metrics, type_scale};
use egui::{CornerRadius, RichText, Stroke};
use std::sync::OnceLock;

const EMBEDDED_CHANGELOG: &str = include_str!("../../CHANGELOG.md");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseEntry {
    pub version: String,
    pub summary: String,
    pub markdown: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangelogModal {
    WhatsNew(String),
    AvailableUpdate,
}

#[must_use]
pub fn parse_changelog(raw: &str) -> Vec<ReleaseEntry> {
    let mut entries = Vec::new();
    let mut current_version: Option<String> = None;
    let mut current_lines: Vec<&str> = Vec::new();

    for line in raw.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("# MONORYX ") {
            if let Some(version) = current_version.take() {
                entries.push(build_entry(version, &current_lines));
                current_lines.clear();
            }
            let version = rest.trim().trim_start_matches('v').to_string();
            if !version.is_empty() {
                current_version = Some(version);
            }
            continue;
        }
        if current_version.is_some() {
            current_lines.push(line);
        }
    }

    if let Some(version) = current_version {
        entries.push(build_entry(version, &current_lines));
    }

    entries
}

fn build_entry(version: String, lines: &[&str]) -> ReleaseEntry {
    let mut end = lines.len();
    while end > 0 {
        let trimmed = lines[end - 1].trim();
        if trimmed.is_empty() || trimmed == "---" {
            end -= 1;
        } else {
            break;
        }
    }
    let trimmed_lines = &lines[..end];
    let summary = trimmed_lines
        .iter()
        .map(|l| l.trim())
        .find(|l| {
            !l.is_empty()
                && !l.starts_with('#')
                && !l.starts_with('>')
                && !l.starts_with('-')
                && !l.starts_with('*')
        })
        .unwrap_or("Release notes and improvements.")
        .to_string();
    let markdown = trimmed_lines.join("\n").trim().to_string();
    ReleaseEntry {
        version,
        summary,
        markdown,
    }
}

#[must_use]
pub fn embedded_releases() -> &'static [ReleaseEntry] {
    static RELEASES: OnceLock<Vec<ReleaseEntry>> = OnceLock::new();
    RELEASES.get_or_init(|| parse_changelog(EMBEDDED_CHANGELOG))
}

#[must_use]
pub fn current_version_entry() -> Option<&'static ReleaseEntry> {
    let current = env!("CARGO_PKG_VERSION");
    let releases = embedded_releases();
    releases
        .iter()
        .find(|entry| entry.version == current)
        .or_else(|| releases.first())
}

#[must_use]
pub fn should_auto_show_whats_new(config: &LauncherConfig, current_version: &str) -> bool {
    !config.is_first_run()
        && config.show_changelog_on_update
        && config.last_seen_changelog_version.as_deref() != Some(current_version)
}

pub fn dismiss_whats_new(state: &mut AppState) {
    state.changelog_modal = None;
    let current = env!("CARGO_PKG_VERSION").to_string();
    if state.config.last_seen_changelog_version.as_deref() != Some(current.as_str()) {
        state.config.last_seen_changelog_version = Some(current);
        state.save_config();
    }
}

pub fn open_whats_new(state: &mut AppState) {
    let version = current_version_entry()
        .map(|entry| entry.version.clone())
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
    state.changelog_modal = Some(ChangelogModal::WhatsNew(version));
}

pub fn open_available_update(state: &mut AppState) {
    state.changelog_modal = Some(ChangelogModal::AvailableUpdate);
}

pub fn show_modal(state: &mut AppState, ctx: &egui::Context) {
    let Some(mode) = state.changelog_modal.clone() else {
        ctx.data_mut(|data| {
            data.remove::<(String, Vec<crate::ui::markdown::Block>)>(egui::Id::new(
                "changelog-parsed-markdown",
            ));
        });
        return;
    };
    let p = crate::ui::theme::palette(ctx);
    let screen = ctx.screen_rect();
    let width = (screen.width() - 64.0).clamp(440.0, 680.0);
    let max_body_h = (screen.height() - 250.0).clamp(220.0, 440.0);

    let mut close_whats_new = false;
    let mut close_only = false;
    let mut switch_version: Option<String> = None;
    let mut enable_studio = false;
    let mut open_appearance = false;

    let title = match &mode {
        ChangelogModal::WhatsNew(version) => format!("What's New in MONORYX v{version}"),
        ChangelogModal::AvailableUpdate => {
            if let Some(update) = &state.launcher_update {
                format!("Update Available — MONORYX v{}", update.latest_version)
            } else {
                "MONORYX Release Notes".to_string()
            }
        }
    };

    egui::Window::new(&title)
        .id(egui::Id::new("monoryx-changelog-modal"))
        .order(egui::Order::Foreground)
        .collapsible(false)
        .resizable(false)
        .title_bar(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .min_width(width)
        .max_width(width)
        .frame(
            egui::Frame::new()
                .fill(p.elevated)
                .stroke(Stroke::new(1.0_f32, p.border))
                .corner_radius(CornerRadius::same(16))
                .inner_margin(egui::Margin::same(22)),
        )
        .show(ctx, |ui| {
            crate::ui::components::dialog_content(ui);
            ui.set_width(width - 44.0);

            ui.horizontal(|ui| {
                let (mark_rect, _) =
                    ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                crate::ui::components::draw_logo_mark(ui.painter(), mark_rect);
                ui.add_space(8.0);
                match &mode {
                    ChangelogModal::WhatsNew(ver) => {
                        crate::ui::components::badge_accent(ui, &format!("v{ver}"));
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("What's New in MONORYX")
                                .size(19.0)
                                .strong()
                                .color(p.text),
                        );
                    }
                    ChangelogModal::AvailableUpdate => {
                        if let Some(update) = &state.launcher_update {
                            crate::ui::components::badge_accent(
                                ui,
                                &format!("v{} ready", update.latest_version),
                            );
                        }
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("Release Notes & Update")
                                .size(19.0)
                                .strong()
                                .color(p.text),
                        );
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::ui::components::button_sized(
                        ui,
                        "✕",
                        crate::ui::components::Tone::Ghost,
                        egui::vec2(30.0, 30.0),
                    )
                    .on_hover_text("Close (Esc)")
                    .clicked()
                    {
                        if matches!(mode, ChangelogModal::WhatsNew(_)) {
                            close_whats_new = true;
                        } else {
                            close_only = true;
                        }
                    }
                    if let ChangelogModal::WhatsNew(selected_ver) = &mode {
                        let releases = embedded_releases();
                        if releases.len() > 1 {
                            let mut picked = selected_ver.clone();
                            egui::ComboBox::from_id_salt("changelog-version-picker")
                                .width(110.0)
                                .selected_text(format!("v{picked}"))
                                .show_ui(ui, |ui| {
                                    for entry in releases {
                                        ui.selectable_value(
                                            &mut picked,
                                            entry.version.clone(),
                                            format!("v{}", entry.version),
                                        );
                                    }
                                });
                            if &picked != selected_ver {
                                switch_version = Some(picked);
                            }
                        }
                    }
                });
            });

            ui.add_space(6.0);
            let subtitle = match &mode {
                ChangelogModal::WhatsNew(ver) => embedded_releases()
                    .iter()
                    .find(|e| &e.version == ver)
                    .map(|e| e.summary.clone())
                    .unwrap_or_else(|| "Highlights and improvements in this release.".to_string()),
                ChangelogModal::AvailableUpdate => state
                    .launcher_update
                    .as_ref()
                    .map(|u| {
                        format!(
                            "You are currently on v{}. Review what's new in v{} below.",
                            u.current_version, u.latest_version
                        )
                    })
                    .unwrap_or_default(),
            };
            ui.label(
                RichText::new(subtitle)
                    .size(type_scale::LABEL)
                    .color(p.text2),
            );

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(8.0);

            let (cache_key, raw_markdown) = match &mode {
                ChangelogModal::WhatsNew(ver) => {
                    let md = embedded_releases()
                        .iter()
                        .find(|e| &e.version == ver)
                        .map(|e| {
                            if !e.summary.is_empty() {
                                e.markdown
                                    .strip_prefix(e.summary.as_str())
                                    .unwrap_or(e.markdown.as_str())
                                    .trim_start()
                            } else {
                                e.markdown.as_str()
                            }
                        })
                        .unwrap_or("No release notes recorded for this version.");
                    (format!("local:{ver}"), md.to_string())
                }
                ChangelogModal::AvailableUpdate => {
                    let md = state
                        .launcher_update
                        .as_ref()
                        .map(|u| u.release_notes.clone())
                        .unwrap_or_else(|| "No release notes available.".to_string());
                    let ver = state
                        .launcher_update
                        .as_ref()
                        .map(|u| u.latest_version.as_str())
                        .unwrap_or("remote");
                    (format!("remote:{ver}"), md)
                }
            };

            let cache_id = egui::Id::new("changelog-parsed-markdown");
            let blocks = ctx.data_mut(|data| {
                if let Some((stored_key, stored_blocks)) =
                    data.get_temp::<(String, Vec<crate::ui::markdown::Block>)>(cache_id)
                {
                    if stored_key == cache_key {
                        return stored_blocks;
                    }
                }
                let parsed = crate::ui::markdown::parse(&raw_markdown);
                data.insert_temp(cache_id, (cache_key, parsed.clone()));
                parsed
            });

            egui::Frame::new()
                .fill(p.bg)
                .stroke(Stroke::new(1.0_f32, p.border))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::same(14))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("changelog-modal-scroll")
                        .min_scrolled_height(280.0_f32.min(max_body_h))
                        .max_height(max_body_h)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let _ = crate::ui::markdown::show(ui, &blocks);
                        });
                });

            ui.add_space(12.0);
            match &mode {
                ChangelogModal::WhatsNew(_) => {
                    ui.horizontal_wrapped(|ui| {
                        let prev = state.config.show_changelog_on_update;
                        ui.checkbox(
                            &mut state.config.show_changelog_on_update,
                            RichText::new("Show release notes after updates")
                                .size(type_scale::CAPTION)
                                .color(p.text2),
                        );
                        if state.config.show_changelog_on_update != prev {
                            state.save_config();
                        }
                    });
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if state.config.ui_style != UiStyle::Studio
                            && crate::ui::components::secondary_button(ui, "Try Studio UI")
                                .clicked()
                        {
                            enable_studio = true;
                        }
                        if crate::ui::components::secondary_button(ui, "Themes & Fonts").clicked() {
                            open_appearance = true;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if crate::ui::components::primary_button(ui, "Got it").clicked() {
                                close_whats_new = true;
                            }
                        });
                    });
                }
                ChangelogModal::AvailableUpdate => {
                    if state.launcher_update_download_loading {
                        crate::ui::components::thin_progress(
                            ui,
                            state.launcher_update_download_progress,
                        );
                        ui.add_space(6.0);
                    }
                    if let Some(error) = &state.launcher_update_download_error {
                        ui.label(
                            RichText::new(error)
                                .size(type_scale::CAPTION)
                                .color(p.danger),
                        );
                        ui.add_space(6.0);
                    }
                    ui.horizontal_wrapped(|ui| {
                        if let Some(update) = state.launcher_update.clone() {
                            if let Some(path) = state.launcher_update_downloaded.clone() {
                                if crate::ui::components::primary_button(ui, "Restart to Update")
                                    .clicked()
                                {
                                    if let Err(error) =
                                        crate::app::updater::apply_update_and_restart(&path)
                                    {
                                        state.fail(format!("Could not apply update: {error}"));
                                    }
                                }
                            } else if update.download_asset.is_some()
                                && update.download_url.is_some()
                            {
                                let label = if state.launcher_update_download_loading {
                                    "Downloading…"
                                } else {
                                    "Download Update"
                                };
                                if crate::ui::components::primary_button(ui, label).clicked()
                                    && !state.launcher_update_download_loading
                                {
                                    state.download_launcher_update();
                                }
                            } else if let Some(dl) = &update.download_url {
                                if crate::ui::components::primary_button(ui, "Download Update")
                                    .clicked()
                                {
                                    let _ = open::that(dl);
                                }
                            }
                            if crate::ui::components::secondary_button(ui, "Official Website")
                                .clicked()
                            {
                                let _ = open::that(&update.html_url);
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if crate::ui::components::secondary_button(ui, "Close").clicked() {
                                close_only = true;
                            }
                        });
                    });
                }
            }
        });

    if let Some(ver) = switch_version {
        state.changelog_modal = Some(ChangelogModal::WhatsNew(ver));
    } else if enable_studio {
        state.config.ui_style = UiStyle::Studio;
        dismiss_whats_new(state);
        state.notify("Studio UI enabled! Switch back anytime in Settings → Appearance.");
    } else if open_appearance {
        dismiss_whats_new(state);
        crate::ui::pages::settings::show_appearance(ctx);
        state.set_page(Page::Settings);
    } else if close_whats_new {
        dismiss_whats_new(state);
    } else if close_only {
        state.changelog_modal = None;
    }
}

pub fn show_floating_update_toast(state: &mut AppState, ctx: &egui::Context) {
    if !state.show_update_toast || state.changelog_modal.is_some() {
        return;
    }
    let Some(update) = state.launcher_update.clone() else {
        return;
    };
    if !update.has_update {
        return;
    }
    let p = crate::ui::theme::palette(ctx);
    let corner = CornerRadius::same(metrics::STUDIO_CARD_RADIUS);

    egui::Area::new(egui::Id::new("floating-update-changelog-toast"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-18.0, -44.0))
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(p.elevated)
                .stroke(Stroke::new(1.5_f32, p.accent.gamma_multiply(0.7)))
                .corner_radius(corner)
                .inner_margin(egui::Margin::same(14))
                .show(ui, |ui| {
                    ui.set_width(310.0);
                    ui.horizontal(|ui| {
                        crate::ui::components::badge_accent(
                            ui,
                            &format!("v{}", update.latest_version),
                        );
                        ui.label(
                            RichText::new("Update ready")
                                .size(type_scale::BODY)
                                .strong()
                                .color(p.text),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("✕").size(11.0).color(p.muted))
                                        .frame(false),
                                )
                                .on_hover_text("Dismiss notification")
                                .clicked()
                            {
                                state.show_update_toast = false;
                            }
                        });
                    });
                    ui.add_space(4.0);
                    let snippet = update
                        .release_notes
                        .lines()
                        .map(str::trim)
                        .find(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with('>'))
                        .unwrap_or("New features, fixes, and polish are ready to install.");
                    ui.label(
                        RichText::new(crate::ui::components::elide(snippet, 96))
                            .size(type_scale::CAPTION)
                            .color(p.text2),
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if crate::ui::components::compact_button(
                            ui,
                            "Read Changelog",
                            crate::ui::components::Tone::Primary,
                        )
                        .clicked()
                        {
                            state.show_update_toast = false;
                            open_available_update(state);
                        }
                        if state.launcher_update_downloaded.is_some() {
                            if crate::ui::components::compact_secondary_button(ui, "Restart")
                                .clicked()
                            {
                                if let Some(path) = state.launcher_update_downloaded.clone() {
                                    if let Err(err) =
                                        crate::app::updater::apply_update_and_restart(&path)
                                    {
                                        state.fail(format!("Could not apply update: {err}"));
                                    }
                                }
                            }
                        } else if update.download_url.is_some()
                            && crate::ui::components::compact_secondary_button(ui, "Download")
                                .clicked()
                        {
                            if update.download_asset.is_some() {
                                state.download_launcher_update();
                                open_available_update(state);
                            } else if let Some(dl) = &update.download_url {
                                let _ = open::that(dl);
                            }
                        }
                    });
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_embedded_changelog_entries() {
        let releases = embedded_releases();
        assert!(!releases.is_empty());
        assert!(releases.iter().any(|entry| entry.version == "1.6.2"));
        assert!(releases.iter().any(|entry| entry.version == "1.6.0"));
        for entry in releases {
            assert!(!entry.version.is_empty());
            assert!(!entry.markdown.is_empty());
        }
    }

    #[test]
    fn auto_show_triggers_only_after_onboarding_on_version_change() {
        let mut cfg = LauncherConfig::default();
        assert!(!should_auto_show_whats_new(&cfg, "1.7.0"));

        cfg.completed_onboarding = true;
        cfg.profile = Some(crate::account::offline::OfflineProfile::new("Steve").unwrap());
        assert!(should_auto_show_whats_new(&cfg, "1.7.0"));

        cfg.last_seen_changelog_version = Some("1.6.2".to_string());
        assert!(should_auto_show_whats_new(&cfg, "1.7.0"));

        cfg.last_seen_changelog_version = Some("1.7.0".to_string());
        assert!(!should_auto_show_whats_new(&cfg, "1.7.0"));

        cfg.last_seen_changelog_version = Some("1.6.2".to_string());
        cfg.show_changelog_on_update = false;
        assert!(!should_auto_show_whats_new(&cfg, "1.7.0"));
    }
}
