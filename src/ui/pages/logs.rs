use crate::app::state::AppState;
use crate::ui::components::{card_frame, compact_search_field, page_header, pill_tab_button};
use crate::ui::theme::palette;
use egui::RichText;

fn line_severity(line: &str) -> u8 {
    let upper = line.to_ascii_uppercase();
    if upper.contains("ERROR")
        || upper.contains("FATAL")
        || upper.contains("EXCEPTION")
        || upper.contains("CRASH")
    {
        3
    } else if upper.contains("WARN") {
        2
    } else {
        1
    }
}

pub fn show(state: &mut AppState, ctx: &egui::Context, ui: &mut egui::Ui) {
    let p = palette(ui.ctx());
    page_header(ui, "Logs", "Launcher activity and the last game output.");

    let query = state.log_search.trim().to_ascii_lowercase();
    let filter = state.log_level_filter;
    let filtered_indices: Vec<usize> = state
        .log_lines
        .iter()
        .enumerate()
        .filter_map(|(idx, line)| {
            let sev_ok = match filter {
                1 => line_severity(line) == 1,
                2 => line_severity(line) == 2,
                3 => line_severity(line) == 3,
                _ => true,
            };
            let q_ok = query.is_empty() || line.to_ascii_lowercase().contains(&query);
            (sev_ok && q_ok).then_some(idx)
        })
        .collect();

    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(
                !filtered_indices.is_empty(),
                egui::Button::new("Copy visible log"),
            )
            .clicked()
        {
            let text = filtered_indices
                .iter()
                .filter_map(|&idx| state.log_lines.get(idx).map(|s| s.as_str()))
                .collect::<Vec<_>>()
                .join("\n");
            ctx.copy_text(text);
            state.notify("Visible log copied to clipboard");
        }
        if ui.button("Clear view").clicked() {
            state.log_lines.clear();
        }
        if ui.button("Open logs folder").clicked() {
            let _ = open::that(state.paths.logs_dir());
        }
        if let Some(cfg) = state.selected() {
            if ui.button("Open instance logs").clicked() {
                let _ = open::that(state.instances.game_dir(&cfg.id).join("logs"));
            }
        }
        ui.checkbox(&mut state.log_auto_scroll, "Auto-scroll");
    });

    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        for (id, label) in [(0, "All"), (1, "Info"), (2, "Warn"), (3, "Error")] {
            if pill_tab_button(ui, label, state.log_level_filter == id).clicked() {
                state.log_level_filter = id;
            }
        }
        ui.add_space(6.0);
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width().clamp(140.0, 260.0), 30.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                compact_search_field(
                    ui,
                    "logs-filter-search",
                    &mut state.log_search,
                    96,
                    "Filter log output...",
                );
            },
        );
        ui.label(
            RichText::new(format!(
                "{} / {} lines",
                filtered_indices.len(),
                state.log_lines.len()
            ))
            .size(11.5)
            .color(p.muted),
        );
    });

    ui.add_space(6.0);
    card_frame(ui, |ui| {
        if filtered_indices.is_empty() {
            egui::ScrollArea::vertical()
                .max_height(420.0)
                .stick_to_bottom(state.log_auto_scroll)
                .show(ui, |ui| {
                    let msg = if state.log_lines.is_empty() {
                        "No log lines yet. Launch the game or install content."
                    } else {
                        "No log lines match the current filter."
                    };
                    ui.label(RichText::new(msg).color(p.text2));
                });
        } else {
            let row_height = 15.0_f32;
            let total = filtered_indices.len();
            egui::ScrollArea::vertical()
                .max_height(420.0)
                .stick_to_bottom(state.log_auto_scroll)
                .show_rows(ui, row_height, total, |ui, range| {
                    for row in range {
                        let Some(&idx) = filtered_indices.get(row) else {
                            continue;
                        };
                        let Some(line) = state.log_lines.get(idx) else {
                            continue;
                        };
                        let color = match line_severity(line) {
                            3 => p.danger,
                            2 => p.warning,
                            _ => p.text,
                        };
                        ui.add(
                            egui::Label::new(
                                RichText::new(line).size(11.0).color(color).monospace(),
                            )
                            .selectable(true),
                        );
                    }
                });
        }
        if !state.last_exit.is_empty() {
            ui.label(RichText::new(&state.last_exit).color(p.danger));
        }
    });
    for (name, file) in [
        ("Forge installer", "forge-installer.log"),
        ("NeoForge installer", "neoforge-installer.log"),
    ] {
        let path = state.paths.logs_dir().join(file);
        if !path.exists() {
            continue;
        }
        ui.collapsing(name, |ui| {
            let tail = read_log_tail(&path);
            ui.horizontal(|ui| {
                if ui.button("Open file").clicked() {
                    let _ = open::that(&path);
                }
                if ui.button("Copy log").clicked() {
                    if let Some(text) = tail.as_deref() {
                        ctx.copy_text(text.to_string());
                        state.notify(format!("{name} log copied to clipboard"));
                    }
                }
            });
            if let Some(text) = tail.as_deref() {
                for line in text
                    .lines()
                    .rev()
                    .take(80)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                {
                    let color = match line_severity(line) {
                        3 => p.danger,
                        2 => p.warning,
                        _ => p.text,
                    };
                    ui.add(
                        egui::Label::new(RichText::new(line).size(11.0).color(color).monospace())
                            .selectable(true)
                            .wrap(),
                    );
                }
            }
        });
    }
}

const LOG_TAIL_BYTES: u64 = 64 * 1024;

fn read_log_tail(path: &std::path::Path) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = std::fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    if len == 0 {
        return Some(String::new());
    }
    let start = len.saturating_sub(LOG_TAIL_BYTES);
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut buf = Vec::new();
    file.read_to_end(&mut buf).ok()?;
    if start > 0 {
        if let Some(nl) = buf.iter().position(|&b| b == b'\n') {
            buf.drain(..=nl);
        }
    }
    String::from_utf8(buf).ok()
}
