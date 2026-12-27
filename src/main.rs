#![windows_subsystem = "windows"]
pub mod account;
pub mod app;
pub mod audio;
pub mod config;
pub mod content;

#[allow(dead_code)]
pub mod curseforge;
pub mod discord;
pub mod downloads;
pub mod error;
pub mod instance;
pub mod java;
pub mod loaders;
pub mod minecraft;
pub mod modrinth;
pub mod nexeu;
mod startup;
pub mod storage;
pub mod ui;
mod update_swap;
pub mod utils;

use crate::app::state::AppState;

fn monoryx_icon(theme: crate::config::ThemeKind, custom_accent: Option<[u8; 3]>) -> egui::IconData {
    crate::ui::icon::render_window_icon(theme, custom_accent)
}

fn main() -> eframe::Result<()> {
    if std::env::args().any(|arg| arg == "--update-source" || arg == "--source") {
        if let Err(error) = update_swap::run() {
            eprintln!("monoryx-updater: {error}");
            std::process::exit(1);
        }
        return Ok(());
    }
    init_logging();
    tracing::info!("MONORYX {} starting", env!("CARGO_PKG_VERSION"));

    let startup_packs = crate::startup::modpack_arguments(std::env::args_os().skip(1));
    let single_instance = match crate::utils::system::try_acquire_single_instance(&startup_packs) {
        crate::utils::system::SingleInstanceStatus::Primary(l) => Some(l),
        crate::utils::system::SingleInstanceStatus::AlreadyRunning => {
            #[cfg(target_os = "windows")]
            crate::utils::system::restore_any_running_monoryx_window();
            tracing::info!("MONORYX is already running. Signal sent to restore primary window; exiting duplicate.");
            return Ok(());
        }
        crate::utils::system::SingleInstanceStatus::Standalone => {
            tracing::warn!("Could not acquire single-instance lock; running standalone.");
            None
        }
    };

    let startup_config = crate::config::LauncherConfig::load(
        &crate::storage::paths::MonoryxPaths::global().config_file(),
    )
    .unwrap_or_default();
    let app_title = format!("MONORYX v{}", env!("CARGO_PKG_VERSION"));

    let start_max = startup_config.start_maximized;
    let mut viewport = egui::ViewportBuilder::default()
        .with_min_inner_size([850.0, 560.0])
        .with_maximized(start_max)
        .with_title(app_title.clone())
        .with_icon(monoryx_icon(
            startup_config.theme,
            startup_config.custom_accent,
        ));
    if !start_max {
        let (width, height) = (
            startup_config.window_width.clamp(850.0, 2560.0),
            startup_config.window_height.clamp(560.0, 1440.0),
        );
        viewport = viewport.with_inner_size([width, height]);
    }
    let options = eframe::NativeOptions {
        viewport,
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        &app_title,
        options,
        Box::new(|cc| {
            let state = AppState::new(cc);
            crate::ui::theme::apply_appearance(
                &cc.egui_ctx,
                state.config.theme,
                state.config.custom_accent,
                state.config.ui_style,
                state.config.ui_density,
                &state.config.font,
                state.config.font_scale,
                &state.paths.fonts_dir(),
            );

            for path in startup_packs {
                let _ = state
                    .tx
                    .send(crate::app::events::AppEvent::OpenModpack(path));
            }

            #[cfg(target_os = "windows")]
            crate::utils::system::ensure_window_positioned(start_max, !start_max);

            if let Some(listener) = single_instance {
                let tx = state.tx.clone();
                let ctx = cc.egui_ctx.clone();
                std::thread::Builder::new()
                    .name("monoryx-single-instance".to_string())
                    .spawn(move || crate::startup::serve_requests(listener, tx, ctx))
                    .ok();
            }

            Ok(Box::new(MonoryxApp { state }))
        }),
    )
}

struct MonoryxApp {
    state: AppState,
}

impl eframe::App for MonoryxApp {
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        visuals.panel_fill.to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        crate::ui::shell::app_update(&mut self.state, ctx, frame);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.state.music.stop();
        crate::ui::backdrop::destroy(&self.state.egui_ctx);
        self.state.save_config();
    }
}

fn init_logging() {
    use tracing_subscriber::{fmt, prelude::*, EnvFilter};
    let data_root = crate::storage::paths::data_root();
    let logs_dir = data_root.join("logs");
    let file_layer = tracing_appender::rolling::RollingFileAppender::builder()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix("monoryx.log")
        .build(&logs_dir)
        .map(|appender| {
            let (file_writer, guard) = tracing_appender::non_blocking(appender);
            std::mem::forget(guard);
            fmt::layer().with_writer(file_writer).with_ansi(false)
        })
        .map_err(|error| eprintln!("MONORYX: file logging unavailable: {error}"))
        .ok();
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("monoryx=info,eframe=warn"));
    tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer().with_writer(std::io::stderr))
        .with(file_layer)
        .try_init()
        .ok();
}
