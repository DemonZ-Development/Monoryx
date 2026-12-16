use crate::app::events::Page;
use crate::app::state::AppState;
use crate::ui::components::{
    badge_accent, compact_secondary_button, draw_companion_avatar, primary_button, secondary_button,
};
use crate::ui::theme::{card_radius, control_radius, palette, type_scale};
use egui::{Color32, CornerRadius, Pos2, Rect, RichText, Stroke, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TourAnchor {
    HomePlay,
    InstancesNew,
    DiscoverSearch,
    SkinsStage,
    WorldsTabs,
    SettingsAppearance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompanionInfo {
    pub name: &'static str,
    pub archetype: &'static str,
    pub species: &'static str,
    pub group_name: &'static str,
    pub group_badge: &'static str,
    pub group_intro: &'static str,
    pub intro_lead: &'static str,
    pub farewell_lead: &'static str,
    pub accent: Color32,
}

impl CompanionInfo {
    #[must_use]
    pub fn personal_greeting(self, username: &str) -> String {
        format!("Hi {username}! I'm {} — {}", self.name, self.intro_lead)
    }

    #[must_use]
    pub fn personal_farewell(self, username: &str) -> String {
        format!("{} {username}!", self.farewell_lead)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct QuestStep {
    pub page: Page,
    pub anchor: Option<TourAnchor>,
    pub arrow_hint: &'static str,
    pub quest_tag: &'static str,
    pub title: &'static str,
    pub objective: &'static str,
    pub body: &'static str,
    pub tip: &'static str,
}

pub const QUEST_STEPS: [QuestStep; 7] = [
    QuestStep {
        page: Page::Home,
        anchor: None,
        arrow_hint: "",
        quest_tag: "WELCOME · MEET YOUR GUIDE",
        title: "Your New Companion",
        objective: "",
        body: "",
        tip: "Skip anytime with Esc, or summon me back later with /tour.",
    },
    QuestStep {
        page: Page::Home,
        anchor: Some(TourAnchor::HomePlay),
        arrow_hint: "Launch right from here",
        quest_tag: "QUEST 1 OF 6 · HOME",
        title: "Your Launchpad",
        objective: "Pick an instance and press Play, or jump directly into a saved server.",
        body: "Home puts your active instance front and center with playtime, session history, saved multiplayer servers, screenshots, and 1-click folder access.",
        tip: "Click the arrow beside Open Folder to jump straight to mods/, saves/, or shaderpacks/.",
    },
    QuestStep {
        page: Page::Instances,
        anchor: Some(TourAnchor::InstancesNew),
        arrow_hint: "Create Vanilla, modded or Custom setups",
        quest_tag: "QUEST 2 OF 6 · INSTANCES",
        title: "Isolated Setups & Custom Software",
        objective: "Create separate profiles for Vanilla, Fabric, Forge, NeoForge, Quilt, or Custom JARs.",
        body: "Each instance keeps its own worlds, mods, configs, and memory limits so versions never conflict. Export setups anytime to .mrpack or .zip archives.",
        tip: "Drag and drop .mrpack, .jar, or .zip files straight onto MONORYX to install them.",
    },
    QuestStep {
        page: Page::Discover,
        anchor: Some(TourAnchor::DiscoverSearch),
        arrow_hint: "Search Modrinth & CurseForge here",
        quest_tag: "QUEST 3 OF 6 · DISCOVER",
        title: "One-Click Mods, Shaders & Packs",
        objective: "Browse Modrinth and CurseForge with automatic dependency downloads.",
        body: "Discover filters mods, modpacks, shaders, and resource packs to match your active instance. In Library, you can also install the 1-click Sodium + Lithium + Iris Performance Pack.",
        tip: "Switch between Modrinth and CurseForge right from the source selector above.",
    },
    QuestStep {
        page: Page::Skins,
        anchor: Some(TourAnchor::SkinsStage),
        arrow_hint: "Drag to rotate · scroll to zoom",
        quest_tag: "QUEST 4 OF 6 · SKINS",
        title: "3D Skin Studio & Sync",
        objective: "Preview your character in 3D, import .png skins, and sync across servers.",
        body: "Drag to rotate and scroll to zoom. MONORYX auto-detects Slim (3 px) and Classic (4 px) arms, uploads offline skins for SkinsRestorer /skin url commands, and syncs CustomSkinLoader.",
        tip: "Use Reset view to recenter the camera anytime while checking sleeves and overlays.",
    },
    QuestStep {
        page: Page::Worlds,
        anchor: Some(TourAnchor::WorldsTabs),
        arrow_hint: "Switch Worlds & Files",
        quest_tag: "QUEST 5 OF 6 · WORLDS & SERVERS",
        title: "Worlds, Backups & Multiplayer Servers",
        objective: "Import worlds from folders or .zip archives, back up saves, and jump into Servers.",
        body: "Back up survival worlds or browse configs right here in Worlds & Files. For multiplayer, open the dedicated Servers page in navigation to ping servers.dat, track server playtime, and join in one click.",
        tip: "Press Ctrl+O anytime to open the selected instance folder in your system file manager.",
    },
    QuestStep {
        page: Page::Settings,
        anchor: None,
        arrow_hint: "",
        quest_tag: "QUEST 6 OF 6 · APPEARANCE & PRO TIPS",
        title: "Themes, Fonts & Share Codes",
        objective: "Personalize themes, custom accents, Studio UI, Icon Rail, fonts, and desktop icon.",
        body: "Pick from 14 dark and light themes (which even tint your MONORYX window and desktop icon), copy or paste MXY1 theme share codes, and tune RAM or Discord presence.",
        tip: "Press Ctrl+K for the Command Palette or Ctrl+/ for the full keyboard shortcuts guide.",
    },
];

pub fn register_anchor(ctx: &egui::Context, anchor: TourAnchor, rect: Rect) {
    if rect.width() <= 2.0 || rect.height() <= 2.0 {
        return;
    }
    let frame = ctx.cumulative_frame_nr();
    ctx.data_mut(|data| {
        data.insert_temp(
            egui::Id::new(("monoryx-tour-anchor", anchor)),
            (frame, rect),
        );
    });
}

fn resolve_anchor(ctx: &egui::Context, anchor: TourAnchor) -> Option<Rect> {
    let now = ctx.cumulative_frame_nr();
    ctx.data(|data| data.get_temp::<(u64, Rect)>(egui::Id::new(("monoryx-tour-anchor", anchor))))
        .and_then(|(frame, rect)| {
            if frame + 1 >= now && rect.width() > 2.0 && rect.height() > 2.0 {
                Some(rect)
            } else {
                None
            }
        })
}

#[must_use]
pub fn is_visible(state: &AppState) -> bool {
    if !state.tour_active || state.page == Page::Onboarding {
        return false;
    }
    let modal_open = state.changelog_modal.is_some()
        || state.shortcuts_modal_open
        || state.command_palette_open
        || state.show_new_instance
        || state.edit_instance.is_some()
        || state.crash_report.is_some()
        || !state.error_dialog.is_empty()
        || state.screenshot_viewer.is_some()
        || state.project_image_url.is_some()
        || state.detail_slug.is_some()
        || state.confirm_sign_out
        || state.confirm_delete.is_some()
        || state.pending_content_delete.is_some();
    !modal_open
}

#[must_use]
pub fn is_blur_active(state: &AppState, ctx: &egui::Context) -> bool {
    if !is_visible(state) || state.config.boost_mode {
        return false;
    }
    ctx.data(|data| {
        data.get_temp::<bool>(egui::Id::new("monoryx-tour-blur-active"))
            .unwrap_or(false)
    })
}

pub const COMPANIONS: [CompanionInfo; 6] = [
        CompanionInfo {
            name: "Pip",
            archetype: "Sky Cub",
            species: "cat",
            group_name: "Cloud Drifters",
            group_badge: "★ Cloud Drifters",
            group_intro: "Cloud Drifters are breezy little sky-buds who adore smooth FPS, lightweight launches, and floating cloud bases. Wherever you soar next, we keep things light as air!",
            intro_lead: "your breezy Sky Cub buddy! Your name matched us up, and I'd love to give you a quick 6-stop tour of MONORYX.",
            farewell_lead: "Clear skies and smooth frames ahead,",
            accent: Color32::from_rgb(140, 185, 245),
        },
        CompanionInfo {
            name: "Mochi",
            archetype: "Berry Cub",
            species: "bunny",
            group_name: "Sweet Paws",
            group_badge: "🌸 Sweet Paws",
            group_intro: "Sweet Paws are cozy little cubs who love pretty shaders, tidy modpacks, and warm cottage worlds. Pick a favorite theme and make this launcher feel like home!",
            intro_lead: "your cozy Berry Cub guide! Your username paired us together, so let me show you around MONORYX in a snap.",
            farewell_lead: "Stay cozy and have fun out there,",
            accent: Color32::from_rgb(245, 155, 175),
        },
        CompanionInfo {
            name: "Sprout",
            archetype: "Moss Cub",
            species: "fox",
            group_name: "Leaf Keepers",
            group_badge: "♦ Leaf Keepers",
            group_intro: "Leaf Keepers are curious woodland cubs who watch over survival saves, world backups, and lush starter bases. Together we'll keep every world safe and thriving!",
            intro_lead: "your friendly Moss Cub trail guide! Your name sprouted our little team—come see what MONORYX can do.",
            farewell_lead: "Happy exploring—your worlds are in safe paws,",
            accent: Color32::from_rgb(145, 212, 155),
        },
        CompanionInfo {
            name: "Lumi",
            archetype: "Star Cub",
            species: "owl",
            group_name: "Dream Weavers",
            group_badge: "✨ Dream Weavers",
            group_intro: "Dream Weavers are starry-eyed night cubs who adore glowing themes, dreamy shaders, and custom mod setups. Let's make your Minecraft sessions look magical!",
            intro_lead: "your starry-eyed Star Cub guide! Your username sparked our match—let's take a quick stroll through MONORYX.",
            farewell_lead: "Shine bright out in your worlds,",
            accent: Color32::from_rgb(198, 155, 232),
        },
        CompanionInfo {
            name: "Kiko",
            archetype: "Honey Cub",
            species: "bear",
            group_name: "Sun Builders",
            group_badge: "☀ Sun Builders",
            group_intro: "Sun Builders are cheerful tinkerer cubs who love custom setups, clever redstone, and snappy shortcuts. Let's get your workshop humming in no time!",
            intro_lead: "your cheerful Honey Cub buddy! Your username picked me as your guide—ready for a super quick tour?",
            farewell_lead: "Go build something amazing,",
            accent: Color32::from_rgb(245, 194, 128),
        },
        CompanionInfo {
            name: "Nori",
            archetype: "Frost Cub",
            species: "penguin",
            group_name: "Snow Scouts",
            group_badge: "❄ Snow Scouts",
            group_intro: "Snow Scouts are crisp little explorer cubs who keep things fast and cool under pressure—from live server pings to 1-click crash fixes!",
            intro_lead: "your chill Frost Cub scout! Your username brought us together—let me show you the coolest spots in MONORYX.",
            farewell_lead: "Stay cool and enjoy the adventure,",
            accent: Color32::from_rgb(132, 218, 232),
        },
];

#[must_use]
pub fn companion_for_username(username: &str) -> CompanionInfo {
    let trimmed = username.trim();
    let effective = if trimmed.is_empty() {
        "Explorer"
    } else {
        trimmed
    };
    let hash = effective
        .bytes()
        .fold(0u32, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u32));
    COMPANIONS[(hash as usize) % COMPANIONS.len()]
}

#[must_use]
pub const fn all_companions() -> [CompanionInfo; 6] {
    COMPANIONS
}

#[must_use]
pub fn companion_by_name(name: &str) -> Option<CompanionInfo> {
    let wanted = name.trim();
    if wanted.is_empty() {
        return None;
    }
    COMPANIONS
        .iter()
        .find(|info| info.name.eq_ignore_ascii_case(wanted))
        .copied()
}

#[must_use]
pub fn active_companion(username: &str, choice: Option<&str>) -> CompanionInfo {
    choice
        .and_then(companion_by_name)
        .unwrap_or_else(|| companion_for_username(username))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holiday {
    Christmas,
    NewYear,
    Halloween,
}

impl Holiday {
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Christmas => "christmas",
            Self::NewYear => "new_year",
            Self::Halloween => "halloween",
        }
    }

    #[must_use]
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Christmas => "Christmas",
            Self::NewYear => "the New Year",
            Self::Halloween => "Halloween",
        }
    }
}

#[must_use]
pub const fn holiday_for(month: u32, day: u32) -> Option<Holiday> {
    match (month, day) {
        (12, 24..=26) => Some(Holiday::Christmas),
        (12, 31) | (1, 1) => Some(Holiday::NewYear),
        (10, 31) => Some(Holiday::Halloween),
        _ => None,
    }
}

#[must_use]
pub const fn seasonal_accessory_key(month: u32, day: u32) -> Option<&'static str> {
    match (month, day) {
        (12, _) => Some("christmas"),
        (1, 1) => Some("new_year"),
        (10, 31) => Some("halloween"),
        _ => None,
    }
}

#[must_use]
pub fn seasonal_accessory_key_today() -> Option<&'static str> {
    use chrono::Datelike as _;
    let today = chrono::Local::now().date_naive();
    seasonal_accessory_key(today.month(), today.day())
}

#[must_use]
pub fn holiday_today() -> Option<Holiday> {
    use chrono::Datelike as _;
    let today = chrono::Local::now().date_naive();
    holiday_for(today.month(), today.day())
}

impl CompanionInfo {
    #[must_use]
    pub fn holiday_greeting(self, holiday: Holiday, username: &str) -> String {
        match holiday {
            Holiday::Christmas => format!(
                "Merry Christmas, {username}! I'm {} in my winter scarf. May your worlds stay snowy and your frames stay high.",
                self.name
            ),
            Holiday::NewYear => format!(
                "Happy New Year, {username}! {} here, ready for a fresh year of building, exploring, and high FPS.",
                self.name
            ),
            Holiday::Halloween => format!(
                "Happy Halloween, {username}! {} brought a pumpkin hood. Watch out for creepers tonight.",
                self.name
            ),
        }
    }
}

pub fn go_to_step(state: &mut AppState, step: usize) {
    let clamped = step.min(QUEST_STEPS.len() - 1);
    state.tour_step = clamped;
    let target_page = QUEST_STEPS[clamped].page;
    let should_navigate = match target_page {
        Page::Skins => state.config.active_account_ref().is_some(),
        _ => true,
    };
    if target_page == Page::Settings {
        crate::ui::pages::settings::select_appearance_tab(&state.egui_ctx);
    }
    if should_navigate && state.page != target_page {
        state.set_page(target_page);
    }
}

pub fn show(state: &mut AppState, ctx: &egui::Context) {
    let blur_flag_id = egui::Id::new("monoryx-tour-blur-active");
    if !is_visible(state) {
        ctx.data_mut(|data| data.insert_temp(blur_flag_id, false));
        return;
    }

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        ctx.data_mut(|data| data.insert_temp(blur_flag_id, false));
        state.finish_tour(true);
        return;
    }

    let step_idx = state.tour_step.min(QUEST_STEPS.len() - 1);
    let quest = QUEST_STEPS[step_idx];
    let is_intro = step_idx == 0;
    let is_last = step_idx + 1 >= QUEST_STEPS.len();
    let p = palette(ctx);

    let (username, is_ms) = state
        .config
        .active_account_ref()
        .map(|acc| (acc.username().to_string(), !acc.is_offline()))
        .unwrap_or_else(|| {
            let fallback = if state.onboarding_user.trim().is_empty() {
                "Explorer".to_string()
            } else {
                state.onboarding_user.trim().to_string()
            };
            (fallback, false)
        });
    let companion = active_companion(&username, state.config.companion_choice.as_deref());
    let this_quest_done = quest_completed(state, step_idx);
    if this_quest_done {
        mark_quest_completed(state, step_idx);
    }
    let try_label: Option<&str> = match step_idx {
        1 => Some("Try it: pick an instance"),
        2 => Some("Try it: create an instance"),
        3 => Some("Try it: search Sodium"),
        4 => Some("Try it: open the 3D studio"),
        5 => Some("Try it: open Worlds & Files"),
        6 => Some("Try it: change your theme"),
        _ => None,
    };

    let screen = ctx.screen_rect();
    let spotlight = quest
        .anchor
        .and_then(|anchor| resolve_anchor(ctx, anchor))
        .map(|raw| raw.expand(7.0).intersect(screen.shrink(4.0)))
        .filter(|r| r.width() > 6.0 && r.height() > 6.0);

    let backdrop_painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("tour-spotlight-backdrop"),
    ));

    if let Some(hole) = spotlight {
        ctx.data_mut(|data| data.insert_temp(blur_flag_id, true));

        let settle_id = egui::Id::new("monoryx-tour-blur-settle");
        let settle_tick = ctx.data_mut(|data| {
            let key = (step_idx, state.page);
            let (prev_key, prev_tick) = data
                .get_temp::<((usize, Page), u8)>(settle_id)
                .unwrap_or(((usize::MAX, Page::Onboarding), 0));
            let next_tick = if prev_key == key {
                prev_tick.saturating_add(1).min(2)
            } else {
                0
            };
            data.insert_temp(settle_id, (key, next_tick));
            next_tick
        });
        if settle_tick < 2 {
            ctx.request_repaint();
        }
        let revision = ((step_idx as u64 + 1) << 16)
            | ((state.page as u64) << 8)
            | (settle_tick as u64)
            | (1 << 32);

        crate::ui::backdrop::paint_spotlight(ctx, &backdrop_painter, Some(hole), 12.0, revision);

        let scrim = if p.is_light {
            Color32::from_rgba_unmultiplied(15, 20, 32, 112)
        } else {
            Color32::from_rgba_unmultiplied(4, 6, 12, 152)
        };
        let bands = [
            Rect::from_min_max(screen.min, Pos2::new(screen.max.x, hole.min.y)),
            Rect::from_min_max(Pos2::new(screen.min.x, hole.max.y), screen.max),
            Rect::from_min_max(
                Pos2::new(screen.min.x, hole.min.y),
                Pos2::new(hole.min.x, hole.max.y),
            ),
            Rect::from_min_max(
                Pos2::new(hole.max.x, hole.min.y),
                Pos2::new(screen.max.x, hole.max.y),
            ),
        ];
        for band in bands {
            if band.width() > 0.0 && band.height() > 0.0 {
                backdrop_painter.rect_filled(band, 0, scrim);
            }
        }
        backdrop_painter.rect_stroke(
            hole.expand(4.0),
            CornerRadius::same(15),
            Stroke::new(
                5.0_f32,
                Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 68),
            ),
            egui::StrokeKind::Outside,
        );
        backdrop_painter.rect_stroke(
            hole,
            CornerRadius::same(11),
            Stroke::new(2.2_f32, p.accent),
            egui::StrokeKind::Outside,
        );

        egui::Area::new(egui::Id::new("monoryx-tour-shield"))
            .order(egui::Order::Middle)
            .fixed_pos(screen.min)
            .interactable(true)
            .show(ctx, |ui| {
                let _ = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            });
    } else {
        ctx.data_mut(|data| data.insert_temp(blur_flag_id, false));
        crate::ui::backdrop::paint(ctx, &backdrop_painter, false);
    }

    let max_card_w = if is_intro { 468.0 } else { 416.0 };
    let card_w = (screen.width() - 36.0).clamp(306.0, max_card_w);
    let height_id = egui::Id::new(("monoryx-tour-card-height", is_intro));
    let cached_h = ctx
        .data(|data| data.get_temp::<f32>(height_id))
        .unwrap_or(if is_intro { 370.0 } else { 340.0 });
    let card_pos = if is_intro {
        choose_intro_pos(screen, Vec2::new(card_w, cached_h))
    } else {
        choose_card_pos(screen, spotlight, Vec2::new(card_w, cached_h))
    };

    let corner = CornerRadius::same(card_radius(ctx).max(14));
    let inner_corner = CornerRadius::same(control_radius(ctx).max(8));

    let mut action: Option<TourAction> = None;

    let card_resp = egui::Area::new(egui::Id::new("monoryx-quest-tour"))
        .order(egui::Order::Foreground)
        .fixed_pos(card_pos)
        .interactable(true)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(p.elevated)
                .stroke(Stroke::new(1.5_f32, p.accent.gamma_multiply(0.85)))
                .corner_radius(corner)
                .shadow(egui::Shadow {
                    offset: [0, 10],
                    blur: 28,
                    spread: 0,
                    color: Color32::from_black_alpha(if p.is_light { 50 } else { 155 }),
                })
                .inner_margin(egui::Margin::same(16))
                .show(ui, |ui| {
                    ui.set_width(card_w - 32.0);

                    ui.horizontal(|ui| {
                        let avatar_dim = if is_intro { 62.0 } else { 52.0 };
                        let (avatar_slot, _) = ui.allocate_exact_size(
                            egui::vec2(avatar_dim, avatar_dim),
                            egui::Sense::hover(),
                        );
                        let halo_center = avatar_slot.center();
                        let halo_r = avatar_dim * 0.48;
                        ui.painter().circle_filled(
                            halo_center,
                            halo_r,
                            Color32::from_rgba_unmultiplied(
                                companion.accent.r(),
                                companion.accent.g(),
                                companion.accent.b(),
                                if p.is_light { 50 } else { 38 },
                            ),
                        );
                        ui.painter().circle_stroke(
                            halo_center,
                            halo_r,
                            Stroke::new(
                                1.3_f32,
                                Color32::from_rgba_unmultiplied(
                                    companion.accent.r(),
                                    companion.accent.g(),
                                    companion.accent.b(),
                                    165,
                                ),
                            ),
                        );
                        let avatar_rect = avatar_slot.shrink(4.0);
                        let _ = is_ms;
                        draw_companion_avatar(
                            ui.painter(),
                            avatar_rect,
                            companion.species,
                            companion.accent,
                            seasonal_accessory_key_today(),
                        );

                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new(companion.name)
                                        .size(if is_intro { 17.0 } else { 15.0 })
                                        .strong()
                                        .color(p.text),
                                );
                                badge_accent(ui, companion.archetype);
                            });
                            ui.label(
                                RichText::new(format!(
                                    "{} · Guide for {username}",
                                    companion.group_badge
                                ))
                                .size(type_scale::MICRO)
                                .color(p.muted),
                            );
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                            if compact_secondary_button(ui, "Skip")
                                .on_hover_text("Skip the guided tour (Esc · replay in Settings)")
                                .clicked()
                            {
                                action = Some(TourAction::Skip);
                            }
                        });
                    });

                    ui.add_space(10.0);

                    ui.horizontal(|ui| {
                        let step_count = QUEST_STEPS.len();
                        let gap = 5.0_f32;
                        let seg_w = ((ui.available_width() - gap * (step_count as f32 - 1.0))
                            / step_count as f32)
                            .max(14.0);
                        ui.spacing_mut().item_spacing.x = gap;
                        for (idx, step) in QUEST_STEPS.iter().enumerate() {
                            let (seg_rect, seg_resp) = ui
                                .allocate_exact_size(egui::vec2(seg_w, 6.0), egui::Sense::click());
                            let fill = if idx < step_idx || quest_completed(state, idx) {
                                p.accent
                            } else if seg_resp.hovered() {
                                p.hover
                            } else {
                                p.elevated2
                            };
                            ui.painter().rect_filled(seg_rect, 3, fill);
                            if seg_resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            let label = if idx == 0 {
                                format!("Meet {}", companion.name)
                            } else {
                                format!("{idx}. {}", step.title)
                            };
                            if seg_resp.on_hover_text(label).clicked() {
                                action = Some(TourAction::Jump(idx));
                            }
                        }
                    });

                    ui.add_space(10.0);

                    ui.label(
                        RichText::new(quest.quest_tag)
                            .size(type_scale::MICRO)
                            .strong()
                            .color(p.accent),
                    );
                    if this_quest_done {
                        ui.label(
                            RichText::new("✓ Quest complete. You already did this one!")
                                .size(type_scale::MICRO)
                                .strong()
                                .color(p.ok),
                        );
                    }
                    ui.add_space(2.0);

                    if is_intro {
                        ui.label(
                            RichText::new(format!("Nice to meet you, {username}!"))
                                .size(17.5)
                                .strong()
                                .color(p.text),
                        );
                        ui.add_space(5.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(companion.personal_greeting(&username))
                                    .size(type_scale::CAPTION)
                                    .color(p.text2),
                            )
                            .wrap(),
                        );
                        ui.add_space(10.0);
                        egui::Frame::new()
                            .fill(Color32::from_rgba_unmultiplied(
                                companion.accent.r(),
                                companion.accent.g(),
                                companion.accent.b(),
                                if p.is_light { 34 } else { 22 },
                            ))
                            .stroke(Stroke::new(
                                1.0_f32,
                                Color32::from_rgba_unmultiplied(
                                    companion.accent.r(),
                                    companion.accent.g(),
                                    companion.accent.b(),
                                    if p.is_light { 125 } else { 95 },
                                ),
                            ))
                            .corner_radius(inner_corner)
                            .inner_margin(egui::Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("Squad: {}", companion.group_badge))
                                            .size(type_scale::CAPTION)
                                            .strong()
                                            .color(p.text),
                                    );
                                });
                                ui.add_space(3.0);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(companion.group_intro)
                                            .size(type_scale::MICRO)
                                            .color(p.text2),
                                    )
                                    .wrap(),
                                );
                            });
                        ui.add_space(8.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!("★ {}", quest.tip))
                                    .size(type_scale::MICRO)
                                    .color(p.muted),
                            )
                            .wrap(),
                        );
                    } else {
                        ui.label(RichText::new(quest.title).size(16.5).strong().color(p.text));
                        ui.add_space(4.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(quest.objective)
                                    .size(type_scale::CAPTION)
                                    .strong()
                                    .color(p.text2),
                            )
                            .wrap(),
                        );
                        ui.add_space(6.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(quest.body)
                                    .size(type_scale::CAPTION)
                                    .color(p.text2),
                            )
                            .wrap(),
                        );

                        ui.add_space(8.0);
                        egui::Frame::new()
                            .fill(p.elevated2)
                            .stroke(Stroke::new(1.0_f32, p.border))
                            .corner_radius(inner_corner)
                            .inner_margin(egui::Margin::symmetric(10, 8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                let tip_text = if is_last {
                                    format!(
                                        "★ {} · {}",
                                        companion.personal_farewell(&username),
                                        quest.tip
                                    )
                                } else {
                                    format!("★ Tip: {}", quest.tip)
                                };
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(tip_text)
                                            .size(type_scale::MICRO)
                                            .color(p.muted),
                                    )
                                    .wrap(),
                                );
                            });
                    }

                    ui.add_space(12.0);

                    ui.horizontal(|ui| {
                        let footer_label = if is_intro {
                            format!("Meet {} · 6 quick stops", companion.name)
                        } else {
                            format!("Quest {step_idx}/{}", QUEST_STEPS.len() - 1)
                        };
                        ui.label(
                            RichText::new(footer_label)
                                .size(type_scale::MICRO)
                                .color(p.muted),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let next_label = if is_intro {
                                "Let's go! →"
                            } else if is_last {
                                "Finish tour ★"
                            } else {
                                "Next quest →"
                            };
                            if primary_button(ui, next_label).clicked() {
                                if is_last {
                                    action = Some(TourAction::Finish);
                                } else {
                                    action = Some(TourAction::Jump(step_idx + 1));
                                }
                            }
                            if step_idx > 0 && secondary_button(ui, "Back").clicked() {
                                action = Some(TourAction::Jump(step_idx - 1));
                            }
                            if let Some(label) = try_label {
                                if secondary_button(ui, label).clicked() {
                                    action = Some(TourAction::TryNow(step_idx));
                                }
                            }
                        });
                    });
                });
        });

    let card_rect = card_resp.response.rect;
    if card_rect.height() > 100.0 {
        ctx.data_mut(|data| data.insert_temp(height_id, card_rect.height()));
    }

    if let Some(hole) = spotlight {
        let arrow_painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            egui::Id::new("tour-pointer-arrow"),
        ));
        draw_curved_pointer_arrow(
            &arrow_painter,
            screen,
            card_rect,
            hole,
            p.accent,
            p.elevated,
            p.text,
            quest.arrow_hint,
        );
    }

    if let Some(act) = action {
        match act {
            TourAction::Skip => {
                ctx.data_mut(|data| data.insert_temp(blur_flag_id, false));
                state.finish_tour(true);
            }
            TourAction::Finish => {
                ctx.data_mut(|data| data.insert_temp(blur_flag_id, false));
                state.finish_tour(false);
            }
            TourAction::Jump(next) => go_to_step(state, next),
            TourAction::TryNow(step) => match step {
                2 => {
                    state.set_page(Page::Instances);
                    crate::ui::pages::instances::open_new_dialog(state);
                }
                3 => {
                    state.set_page(Page::Discover);
                    state.search.query = "sodium".to_string();
                    state.search.offset = 0;
                    state.run_search();
                }
                4 => state.set_page(Page::Skins),
                5 => state.set_page(Page::Worlds),
                6 => {
                    crate::ui::pages::settings::select_appearance_tab(&state.egui_ctx);
                    state.set_page(Page::Settings);
                }
                _ => go_to_step(state, step),
            },
        }
    }
}

fn choose_intro_pos(screen: Rect, size: Vec2) -> Pos2 {
    let margin = 18.0_f32;
    let min_x = screen.left() + margin;
    let max_x = (screen.right() - size.x - margin).max(min_x);
    let x = (screen.center().x - size.x * 0.5).clamp(min_x, max_x);
    let min_y = screen.top() + 58.0;
    let max_y = (screen.bottom() - size.y - margin).max(min_y);
    let y = (screen.top() + 68.0).clamp(min_y, max_y);
    Pos2::new(x, y)
}

fn choose_card_pos(screen: Rect, spotlight: Option<Rect>, size: Vec2) -> Pos2 {
    let margin = 22.0_f32;
    let top_inset = 58.0_f32;
    let min_x = screen.left() + margin;
    let max_x = (screen.right() - size.x - margin).max(min_x);
    let min_y = screen.top() + top_inset;
    let max_y = (screen.bottom() - size.y - margin).max(min_y);

    let candidates = [
        Pos2::new(max_x, min_y),
        Pos2::new(min_x, min_y),
        Pos2::new(max_x, max_y),
        Pos2::new(min_x, max_y),
    ];

    let Some(hole) = spotlight else {
        return candidates[0];
    };
    let padded_hole = hole.expand(28.0);

    let mut best_pos = candidates[0];
    let mut best_overlap = f32::MAX;
    for pos in candidates {
        let rect = Rect::from_min_size(pos, size);
        let inter = rect.intersect(padded_hole);
        let area = if inter.width() > 0.0 && inter.height() > 0.0 {
            inter.width() * inter.height()
        } else {
            0.0
        };
        if area < best_overlap {
            best_overlap = area;
            best_pos = pos;
            if area == 0.0 {
                break;
            }
        }
    }
    best_pos
}

fn anchor_edge_point(from_rect: Rect, toward: Pos2, outset: f32) -> Pos2 {
    let center = from_rect.center();
    let delta = toward - center;
    if delta.length_sq() < 1.0 {
        return from_rect.center_top();
    }
    let half_w = (from_rect.width() * 0.5 + outset).max(1.0);
    let half_h = (from_rect.height() * 0.5 + outset).max(1.0);
    let tx = if delta.x.abs() > 0.001 {
        half_w / delta.x.abs()
    } else {
        f32::MAX
    };
    let ty = if delta.y.abs() > 0.001 {
        half_h / delta.y.abs()
    } else {
        f32::MAX
    };
    let t = tx.min(ty);
    center + delta * t
}

#[allow(clippy::too_many_arguments)]
fn draw_curved_pointer_arrow(
    painter: &egui::Painter,
    screen: Rect,
    card_rect: Rect,
    hole: Rect,
    accent: Color32,
    pill_bg: Color32,
    pill_text: Color32,
    hint: &str,
) {
    let start = anchor_edge_point(card_rect, hole.center(), 4.0);
    let end = anchor_edge_point(hole, start, 6.0);
    let delta = end - start;
    let dist = delta.length();
    if dist < 24.0 {
        return;
    }

    let dir = delta / dist;
    let perp_a = Vec2::new(-dir.y, dir.x);
    let perp_b = Vec2::new(dir.y, -dir.x);
    let mid = Pos2::new((start.x + end.x) * 0.5, (start.y + end.y) * 0.5);
    let curve_mag = (dist * 0.22).clamp(26.0, 92.0);
    let cand_a = mid + perp_a * curve_mag;
    let cand_b = mid + perp_b * curve_mag;
    let ctrl = if cand_a.distance_sq(screen.center()) <= cand_b.distance_sq(screen.center()) {
        cand_a
    } else {
        cand_b
    };

    let segments = 28usize;
    let mut points = Vec::with_capacity(segments + 1);
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let inv = 1.0 - t;
        let x = inv * inv * start.x + 2.0 * inv * t * ctrl.x + t * t * end.x;
        let y = inv * inv * start.y + 2.0 * inv * t * ctrl.y + t * t * end.y;
        points.push(Pos2::new(x, y));
    }

    let glow = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 64);
    painter.add(egui::epaint::PathShape::line(
        points.clone(),
        Stroke::new(6.8_f32, glow),
    ));
    painter.add(egui::epaint::PathShape::line(
        points,
        Stroke::new(2.6_f32, accent),
    ));

    painter.circle_filled(start, 7.5, glow);
    painter.circle_filled(start, 4.2, accent);

    let tangent_raw = end - ctrl;
    let tangent = if tangent_raw.length_sq() > 0.01 {
        tangent_raw.normalized()
    } else {
        dir
    };
    let side = Vec2::new(-tangent.y, tangent.x);
    let head_len = 15.0_f32;
    let head_half_w = 7.2_f32;
    let base = end - tangent * head_len;
    let left_wing = base + side * head_half_w;
    let right_wing = base - side * head_half_w;

    painter.add(egui::epaint::PathShape::convex_polygon(
        vec![end, left_wing, right_wing],
        accent,
        Stroke::new(1.0_f32, accent),
    ));

    if dist >= 105.0 && !hint.is_empty() {
        let apex = Pos2::new(
            0.25 * start.x + 0.5 * ctrl.x + 0.25 * end.x,
            0.25 * start.y + 0.5 * ctrl.y + 0.25 * end.y,
        );
        let font = egui::FontId::proportional(type_scale::MICRO);
        let galley = painter.layout_no_wrap(hint.to_string(), font, pill_text);
        let pill_size = galley.size() + Vec2::new(18.0, 10.0);
        let pill_rect = Rect::from_center_size(apex, pill_size);
        let safe_pill = Rect::from_min_size(
            Pos2::new(
                pill_rect.min.x.clamp(
                    screen.left() + 12.0,
                    (screen.right() - pill_size.x - 12.0).max(screen.left() + 12.0),
                ),
                pill_rect.min.y.clamp(
                    screen.top() + 44.0,
                    (screen.bottom() - pill_size.y - 12.0).max(screen.top() + 44.0),
                ),
            ),
            pill_size,
        );
        if !safe_pill.intersects(card_rect.expand(4.0)) && !safe_pill.intersects(hole.expand(4.0)) {
            painter.rect_filled(safe_pill, CornerRadius::same(9), pill_bg);
            painter.rect_stroke(
                safe_pill,
                CornerRadius::same(9),
                Stroke::new(1.2_f32, accent.gamma_multiply(0.85)),
                egui::StrokeKind::Inside,
            );
            painter.galley(safe_pill.min + Vec2::new(9.0, 5.0), galley, pill_text);
        }
    }
}

enum TourAction {
    Skip,
    Finish,
    Jump(usize),
    TryNow(usize),
}

#[must_use]
pub fn quest_id(step_idx: usize) -> &'static str {
    match step_idx {
        0 => "welcome",
        1 => "home",
        2 => "instances",
        3 => "discover",
        4 => "skins",
        5 => "worlds",
        6 => "appearance",
        _ => "welcome",
    }
}

#[must_use]
pub fn quest_completed(state: &AppState, step_idx: usize) -> bool {
    if state
        .config
        .completed_tour_quests
        .iter()
        .any(|q| q == quest_id(step_idx))
    {
        return true;
    }
    match step_idx {
        1 => state
            .selected()
            .is_some_and(|cfg| cfg.total_plays > 0 || cfg.play_time_secs > 0),
        2 => !state.instance_list.is_empty(),
        3 => {
            state
                .selected_instance
                .as_ref()
                .and_then(|id| state.mod_counts.get(id))
                .copied()
                .unwrap_or(0)
                > 0
        }
        _ => false,
    }
}

pub fn mark_quest_completed(state: &mut AppState, step_idx: usize) {
    let id = quest_id(step_idx).to_string();
    if !state.config.completed_tour_quests.contains(&id) {
        state.config.completed_tour_quests.push(id);
        state.save_config();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::account::offline::OfflineProfile;

    #[test]
    fn companion_selection_is_deterministic_per_username() {
        let a = companion_for_username("Cyrusbye720");
        let b = companion_for_username("Cyrusbye720");
        assert_eq!(a, b);
        assert!(!a.name.is_empty());
        assert!(!a.archetype.is_empty());
        assert!(!a.group_name.is_empty());
        assert!(!a.group_intro.is_empty());
        assert!(a.personal_greeting("Cyrusbye720").contains("Cyrusbye720"));
        assert!(a.personal_greeting("Cyrusbye720").contains(a.name));

        let fallback = companion_for_username("   ");
        assert_eq!(fallback, companion_for_username("Explorer"));
    }

    #[test]
    fn choose_card_pos_prefers_top_and_avoids_spotlight_overlap() {
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 760.0));
        let card_size = Vec2::new(380.0, 340.0);

        let tl_hole = Rect::from_min_size(Pos2::new(240.0, 210.0), Vec2::new(180.0, 44.0));
        let pos_tl = choose_card_pos(screen, Some(tl_hole), card_size);
        let placed_tl = Rect::from_min_size(pos_tl, card_size);
        assert!(!placed_tl.intersects(tl_hole));
        assert!(placed_tl.left() > 600.0);
        assert!(placed_tl.top() < 100.0);

        let tr_hole = Rect::from_min_size(Pos2::new(960.0, 120.0), Vec2::new(180.0, 44.0));
        let pos_tr = choose_card_pos(screen, Some(tr_hole), card_size);
        let placed_tr = Rect::from_min_size(pos_tr, card_size);
        assert!(!placed_tr.intersects(tr_hole));
        assert!(placed_tr.top() < 100.0);
    }

    #[test]
    fn tour_navigation_anchors_and_blur_rules_work_cleanly() {
        let dir = tempfile::tempdir().unwrap();
        let ctx = egui::Context::default();
        crate::ui::theme::apply_theme(&ctx);
        let cc = eframe::CreationContext::_new_kittest(ctx.clone());
        let mut state = AppState::new_for_preview(
            &cc,
            crate::storage::paths::MonoryxPaths::new(dir.path().into()),
        );
        state.config.profile = Some(OfflineProfile::new("Cyrusbye720").unwrap());

        state.start_tour();
        assert!(state.tour_active);
        assert!(is_visible(&state));
        assert_eq!(state.tour_step, 0);
        assert_eq!(state.page, Page::Home);

        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 760.0))),
                ..Default::default()
            },
            |ctx| {
                show(&mut state, ctx);
                assert!(!is_blur_active(&state, ctx));
            },
        );

        go_to_step(&mut state, 1);
        assert_eq!(state.tour_step, 1);
        assert_eq!(state.page, Page::Home);

        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 760.0))),
                ..Default::default()
            },
            |ctx| {
                register_anchor(
                    ctx,
                    TourAnchor::HomePlay,
                    Rect::from_min_size(Pos2::new(260.0, 220.0), Vec2::new(180.0, 40.0)),
                );
                show(&mut state, ctx);
                assert!(is_blur_active(&state, ctx));
            },
        );

        go_to_step(&mut state, 6);
        assert_eq!(state.tour_step, 6);
        assert_eq!(state.page, Page::Settings);

        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 760.0))),
                ..Default::default()
            },
            |ctx| {
                show(&mut state, ctx);
                assert!(!is_blur_active(&state, ctx));
            },
        );

        state.finish_tour(false);
        assert!(!state.tour_active);
        assert!(!is_visible(&state));
        assert!(state.config.completed_tour);
    }

    #[test]
    fn holiday_calendar_and_companion_lookup() {
        assert_eq!(holiday_for(12, 25), Some(Holiday::Christmas));
        assert_eq!(holiday_for(12, 24), Some(Holiday::Christmas));
        assert_eq!(holiday_for(12, 26), Some(Holiday::Christmas));
        assert_eq!(holiday_for(12, 27), None);
        assert_eq!(holiday_for(1, 1), Some(Holiday::NewYear));
        assert_eq!(holiday_for(12, 31), Some(Holiday::NewYear));
        assert_eq!(holiday_for(10, 31), Some(Holiday::Halloween));
        assert_eq!(holiday_for(6, 15), None);
        assert_eq!(
            companion_by_name("nori").map(|c| c.species),
            Some("penguin")
        );
        assert_eq!(companion_by_name("").map(|c| c.name), None);
        assert_eq!(active_companion("Somebody", Some("Kiko")).name, "Kiko");
        assert_eq!(all_companions().len(), 6);
        let greeting = companion_by_name("Pip")
            .unwrap()
            .holiday_greeting(Holiday::Christmas, "Alex");
        assert!(greeting.contains("Merry Christmas, Alex"));
    }
}
