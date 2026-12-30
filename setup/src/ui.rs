use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId,
    Layout, Margin, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, TextEdit, Vec2,
};

use crate::installer::{
    default_laptop_name, has_hub_login, is_elevated, mask_secret, needs_join_code, open_url,
    relaunch_elevated, sanitize_node_id, spawn_install, InstallOptions, ProgressEvent, StageState,
    STAGE_LABELS,
};
use crate::theme::{Palette, ThemeMode};

pub const WIN_W: f32 = 580.0;
pub const WIN_H: f32 = 544.0;
pub const WIN_H_EXT: f32 = 612.0;

const FONT_GEIST_REGULAR: &[u8] = include_bytes!("../assets/fonts/Geist-Regular.ttf");
const FONT_GEIST_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Geist-Medium.ttf");
const FONT_GEIST_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Geist-SemiBold.ttf");
const FONT_GEIST_MONO: &[u8] = include_bytes!("../assets/fonts/GeistMono-Regular.ttf");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Setup,
    Working,
    Done,
}

pub struct SetupApp {
    pub theme: ThemeMode,
    pub screen: Screen,
    pub demo_mode: bool,

    // Screen 01 inputs
    pub node_id: String,
    pub auth_key: String,
    pub show_join_code: bool,
    pub keep_awake: bool,
    pub hub_only: bool,
    pub show_hub_only: bool,
    pub auto_update: bool,
    pub hub_login: String,
    pub port: u16,
    auto_start: bool,

    // Screen 02 progress
    stages: [StageState; 4],
    progress: f32,
    display_progress: f32,
    rx: Option<Receiver<ProgressEvent>>,
    cancel_flag: Arc<AtomicBool>,
    working_started: Option<Instant>,
    error_state: Option<(String, String, String)>,
    show_error_detail: bool,

    // Screen 03 result
    done_node: String,
    done_url: String,
    done_token: String,
    reveal_secret: bool,
    copied_secret_until: Option<Instant>,
    copied_link_until: Option<Instant>,
}

impl SetupApp {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        theme: ThemeMode,
        demo_mode: bool,
        cli_node_id: Option<String>,
        hub_login: Option<String>,
        cli_auth_key: Option<String>,
        keep_awake: bool,
        hub_only: bool,
        auto_update: bool,
        auto_start: bool,
        initial_step: u8,
    ) -> Self {
        install_fonts(&cc.egui_ctx);

        let had_cli_node = cli_node_id
            .as_deref()
            .map(|s| !sanitize_node_id(s).is_empty())
            .unwrap_or(false);
        let mut node_id = cli_node_id
            .map(|raw| sanitize_node_id(&raw))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(default_laptop_name);
        if demo_mode && !had_cli_node && node_id != "spain-1" {
            node_id = "spain-1".to_string();
        }

        let show_join_code = !demo_mode && needs_join_code(cli_auth_key.as_deref());
        let auth_key = cli_auth_key.unwrap_or_default();

        let (screen, stages, progress) = match initial_step {
            2 => (
                Screen::Working,
                [
                    StageState::Done,
                    StageState::Done,
                    StageState::Active,
                    StageState::Pending,
                ],
                0.72,
            ),
            3 => (
                Screen::Done,
                [
                    StageState::Done,
                    StageState::Done,
                    StageState::Done,
                    StageState::Done,
                ],
                1.0,
            ),
            _ => (
                Screen::Setup,
                [
                    StageState::Pending,
                    StageState::Pending,
                    StageState::Pending,
                    StageState::Pending,
                ],
                0.0,
            ),
        };

        let show_hub_only = demo_mode || has_hub_login(hub_login.as_deref());
        let effective_hub_only = hub_only && show_hub_only;

        Self {
            theme,
            screen,
            demo_mode,
            node_id: node_id.clone(),
            auth_key,
            show_join_code,
            keep_awake,
            hub_only: effective_hub_only,
            show_hub_only,
            auto_update,
            hub_login: hub_login.unwrap_or_default(),
            port: 8765,
            auto_start,
            stages,
            progress,
            display_progress: progress,
            rx: None,
            cancel_flag: Arc::new(AtomicBool::new(false)),
            working_started: (screen == Screen::Working).then(Instant::now),
            error_state: None,
            show_error_detail: false,
            done_node: node_id.clone(),
            done_url: format!("https://{node_id}.ts.net"),
            done_token: "9f4c82d17b0e4431a92c65e0b8f12c94d7a035e28f4c19a760b2e5d41234a81e"
                .to_string(),
            reveal_secret: false,
            copied_secret_until: None,
            copied_link_until: None,
        }
    }

    fn window_height(&self) -> f32 {
        if self.show_join_code {
            WIN_H_EXT
        } else {
            WIN_H
        }
    }

    fn trigger_install(&mut self, ctx: &egui::Context) {
        if !self.demo_mode && cfg!(windows) && !is_elevated() {
            let cleaned = sanitize_node_id(&self.node_id);
            let node = if cleaned.is_empty() {
                "my-laptop".to_string()
            } else {
                cleaned
            };
            let mut args = vec!["--node-id".to_string(), node, "--auto-start".to_string()];
            if !self.hub_login.trim().is_empty() {
                args.push("--hub".to_string());
                args.push(self.hub_login.trim().to_string());
            }
            if !self.keep_awake {
                args.push("--no-keep-awake".to_string());
            }
            if !self.hub_only {
                args.push("--allow-tagged".to_string());
            }
            if !self.auto_update {
                args.push("--no-auto-update".to_string());
            }
            if self.theme == ThemeMode::Light {
                args.push("--light".to_string());
            }
            let mut temp_key_path = None;
            let trimmed_key = self.auth_key.trim();
            if !trimmed_key.is_empty() {
                let p = std::env::temp_dir().join(format!("antico-key-{}.tmp", std::process::id()));
                match std::fs::write(&p, trimmed_key) {
                    Ok(()) => {
                        args.push("--auth-key-file".to_string());
                        args.push(p.to_string_lossy().into_owned());
                        temp_key_path = Some(p);
                    }
                    Err(e) => {
                        self.error_state = Some((
                            "Couldn't prepare join code".into(),
                            "Failed to pass the join code to the admin prompt. Hit Retry.".into(),
                            format!("write temp auth key file {}: {e}", p.display()),
                        ));
                        self.screen = Screen::Working;
                        return;
                    }
                }
            }
            if relaunch_elevated(&args) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
            if let Some(p) = temp_key_path {
                let _ = std::fs::remove_file(p);
            }
            self.error_state = Some((
                "Needs admin permission".into(),
                "Hit Retry and click Yes on the Windows prompt to finish setup.".into(),
                "UAC elevation declined or failed".into(),
            ));
            self.screen = Screen::Working;
            return;
        }
        self.start_install();
    }

    fn start_install(&mut self) {
        let cleaned = sanitize_node_id(&self.node_id);
        self.node_id = if cleaned.is_empty() {
            "my-laptop".to_string()
        } else {
            cleaned
        };
        self.error_state = None;
        self.show_error_detail = false;
        self.stages = [
            StageState::Active,
            StageState::Pending,
            StageState::Pending,
            StageState::Pending,
        ];
        self.progress = 0.05;
        self.display_progress = 0.05;
        self.working_started = Some(Instant::now());
        self.cancel_flag = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.screen = Screen::Working;

        let opts = InstallOptions {
            node_id: self.node_id.clone(),
            auth_key: self.auth_key.trim().to_string(),
            keep_awake: self.keep_awake,
            hub_only: self.hub_only,
            auto_update: self.auto_update,
            hub_login: self.hub_login.clone(),
            port: self.port,
            demo_mode: self.demo_mode,
        };
        spawn_install(opts, tx, self.cancel_flag.clone());
    }

    fn poll_events(&mut self) {
        let Some(ref rx) = self.rx else {
            return;
        };
        let mut disconnect = false;
        while let Ok(evt) = rx.try_recv() {
            match evt {
                ProgressEvent::Stage {
                    index,
                    state,
                    progress,
                } => {
                    if index < self.stages.len() {
                        self.stages[index] = state;
                    }
                    self.progress = progress.clamp(0.0, 1.0);
                }
                ProgressEvent::Finished {
                    node_id,
                    peer_url,
                    token,
                } => {
                    self.done_node = node_id;
                    self.done_url = peer_url;
                    self.done_token = token;
                    self.progress = 1.0;
                    self.display_progress = 1.0;
                    for s in &mut self.stages {
                        *s = StageState::Done;
                    }
                    self.screen = Screen::Done;
                    disconnect = true;
                }
                ProgressEvent::Cancelled => {
                    self.screen = Screen::Setup;
                    self.error_state = None;
                    disconnect = true;
                }
                ProgressEvent::Failed {
                    title,
                    message,
                    detail,
                } => {
                    self.error_state = Some((title, message, detail));
                    disconnect = true;
                }
            }
        }
        if disconnect {
            self.rx = None;
        }
    }
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts
        .font_data
        .insert("Geist".to_owned(), FontData::from_static(FONT_GEIST_REGULAR).into());
    fonts.font_data.insert(
        "GeistMedium".to_owned(),
        FontData::from_static(FONT_GEIST_MEDIUM).into(),
    );
    fonts.font_data.insert(
        "GeistSemiBold".to_owned(),
        FontData::from_static(FONT_GEIST_SEMIBOLD).into(),
    );
    fonts.font_data.insert(
        "GeistMono".to_owned(),
        FontData::from_static(FONT_GEIST_MONO).into(),
    );

    fonts
        .families
        .insert(FontFamily::Proportional, vec!["Geist".to_owned()]);
    fonts.families.insert(
        FontFamily::Name("medium".into()),
        vec!["GeistMedium".to_owned(), "Geist".to_owned()],
    );
    fonts.families.insert(
        FontFamily::Name("semibold".into()),
        vec!["GeistSemiBold".to_owned(), "GeistMedium".to_owned()],
    );
    fonts
        .families
        .insert(FontFamily::Monospace, vec!["GeistMono".to_owned()]);

    ctx.set_fonts(fonts);
}

fn font_regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
fn font_medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("medium".into()))
}
fn font_semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}
fn font_mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

impl eframe::App for SetupApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // Transparent around rounded window corners on OSes that support it
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_events();

        if self.auto_start {
            self.auto_start = false;
            self.trigger_install(ctx);
        }

        // Smooth progress interpolation on Screen 02
        if self.screen == Screen::Working && self.error_state.is_none() {
            let diff = self.progress - self.display_progress;
            if diff.abs() > 0.002 {
                self.display_progress += diff * 0.14;
                ctx.request_repaint_after(Duration::from_millis(16));
            } else {
                self.display_progress = self.progress;
                ctx.request_repaint_after(Duration::from_millis(32));
            }
        }

        let p = self.theme.palette();
        apply_visuals(ctx, &p);

        let outer_frame = egui::Frame::NONE
            .fill(p.bg)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::ZERO);

        let win_h = self.window_height();
        egui::CentralPanel::default()
            .frame(outer_frame)
            .show(ctx, |ui| {
                ui.set_min_size(Vec2::new(WIN_W, win_h));
                ui.set_max_size(Vec2::new(WIN_W, win_h));

                // Top window chrome bar (48px tall)
                self.draw_titlebar(ui, ctx, &p);

                // Divider hairline under chrome
                let (sep_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
                ui.painter().rect_filled(sep_rect, 0.0, p.border);

                // Body area
                let body_rect = Rect::from_min_max(
                    Pos2::new(sep_rect.min.x, sep_rect.max.y),
                    Pos2::new(sep_rect.max.x, sep_rect.max.y + (win_h - 49.0)),
                );
                let mut body_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(body_rect.shrink2(Vec2::new(36.0, 24.0)))
                        .layout(Layout::top_down(Align::LEFT)),
                );
                body_ui.spacing_mut().item_spacing.y = 0.0;
                match self.screen {
                    Screen::Setup => self.draw_setup(&mut body_ui, ctx, &p),
                    Screen::Working => self.draw_working(&mut body_ui, ctx, &p),
                    Screen::Done => self.draw_done(&mut body_ui, ctx, &p),
                }
            });
    }
}

fn apply_visuals(ctx: &egui::Context, p: &Palette) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = p.bg;
    visuals.panel_fill = p.bg;
    visuals.override_text_color = Some(p.ink);
    visuals.selection.bg_fill = p.strong_border;
    visuals.selection.stroke = Stroke::new(1.0, p.ink);
    visuals.widgets.noninteractive.bg_fill = p.card;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.ink);
    visuals.widgets.inactive.bg_fill = p.card;
    visuals.widgets.hovered.bg_fill = p.hover_fill;
    visuals.widgets.active.bg_fill = p.chip;
    ctx.set_visuals(visuals);
}

impl SetupApp {
    fn draw_titlebar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
        let (bar_rect, bar_resp) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 48.0), Sense::drag());
        if bar_resp.dragged() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }

        let painter = ui.painter();
        let left_x = bar_rect.min.x + 20.0;
        let cy = bar_rect.center().y;

        // Mini interlocking ring mark
        draw_mini_mark(painter, Pos2::new(left_x + 11.0, cy), 1.0, p.ink);

        // Wordmark
        painter.text(
            Pos2::new(left_x + 29.0, cy),
            Align2::LEFT_CENTER,
            "antico",
            font_medium(14.0),
            p.ink,
        );

        // Step dash rail + `1 / 3`
        let active_step = match self.screen {
            Screen::Setup => 0,
            Screen::Working => 1,
            Screen::Done => 2,
        };
        let rail_x = left_x + 92.0;
        for i in 0..3 {
            let filled = i <= active_step;
            let w = if i == active_step { 16.0 } else { 10.0 };
            let offset = match i {
                0 => 0.0,
                1 => {
                    if active_step == 0 {
                        20.0
                    } else {
                        14.0
                    }
                }
                _ => {
                    if active_step == 2 {
                        28.0
                    } else {
                        34.0
                    }
                }
            };
            let seg = Rect::from_min_size(
                Pos2::new(rail_x + offset, cy - 1.0),
                Vec2::new(w, 2.0),
            );
            painter.rect_filled(seg, 1.0, if filled { p.ink } else { p.strong_border });
        }
        painter.text(
            Pos2::new(rail_x + 56.0, cy),
            Align2::LEFT_CENTER,
            format!("{} / 3", active_step + 1),
            font_mono(12.0),
            p.subtle,
        );

        // Right controls: theme toggle (`sun`/`moon`), minimize `−`, close `×`
        let close_rect = Rect::from_center_size(
            Pos2::new(bar_rect.max.x - 24.0, cy),
            Vec2::new(26.0, 26.0),
        );
        let min_rect = Rect::from_center_size(
            Pos2::new(bar_rect.max.x - 54.0, cy),
            Vec2::new(26.0, 26.0),
        );
        let theme_rect = Rect::from_center_size(
            Pos2::new(bar_rect.max.x - 90.0, cy),
            Vec2::new(28.0, 28.0),
        );

        // Theme button
        let t_resp = ui.interact(theme_rect, ui.id().with("theme_toggle"), Sense::click());
        let t_bg = if t_resp.hovered() { p.hover_fill } else { p.chip };
        painter.rect_filled(theme_rect, CornerRadius::same(7), t_bg);
        painter.rect_stroke(
            theme_rect,
            CornerRadius::same(7),
            Stroke::new(1.0, p.border),
            StrokeKind::Inside,
        );
        match self.theme {
            ThemeMode::Dark => draw_sun_icon(painter, theme_rect.center(), p.ink),
            ThemeMode::Light => draw_moon_icon(painter, theme_rect.center(), p.ink, t_bg),
        }
        if t_resp.clicked() {
            self.theme = self.theme.toggle();
        }
        if t_resp.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        // Minimize button
        let m_resp = ui.interact(min_rect, ui.id().with("win_min"), Sense::click());
        if m_resp.hovered() {
            painter.rect_filled(min_rect, CornerRadius::same(6), p.hover_fill);
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        painter.line_segment(
            [
                Pos2::new(min_rect.center().x - 5.0, cy),
                Pos2::new(min_rect.center().x + 5.0, cy),
            ],
            Stroke::new(1.3, p.muted),
        );
        if m_resp.clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }

        // Close button
        let c_resp = ui.interact(close_rect, ui.id().with("win_close"), Sense::click());
        if c_resp.hovered() {
            painter.rect_filled(close_rect, CornerRadius::same(6), p.hover_fill);
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let d = 4.5;
        let cc = close_rect.center();
        painter.line_segment(
            [Pos2::new(cc.x - d, cc.y - d), Pos2::new(cc.x + d, cc.y + d)],
            Stroke::new(1.3, p.muted),
        );
        painter.line_segment(
            [Pos2::new(cc.x + d, cc.y - d), Pos2::new(cc.x - d, cc.y + d)],
            Stroke::new(1.3, p.muted),
        );
        if c_resp.clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn draw_setup(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
        let w = ui.available_width();

        ui.add_space(14.0);
        ui.label(
            egui::RichText::new("Yo, let's link this laptop")
                .font(font_semibold(26.0))
                .color(p.ink),
        );
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new("Links this whole laptop in two clicks.")
                .font(font_regular(14.0))
                .color(p.muted),
        );

        ui.add_space(24.0);

        // Field 1: Laptop name
        ui.label(
            egui::RichText::new("Laptop name")
                .font(font_medium(13.0))
                .color(p.ink),
        );
        ui.add_space(8.0);
        let input_frame = egui::Frame::NONE
            .fill(p.card)
            .stroke(Stroke::new(1.0_f32, p.strong_border))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(14, 11));
        input_frame.show(ui, |ui| {
            ui.set_min_size(Vec2::new(w - 28.0, 22.0));
            ui.set_max_size(Vec2::new(w - 28.0, 22.0));
            ui.allocate_ui_with_layout(
                Vec2::new(w - 28.0, 22.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    let (icon_r, _) =
                        ui.allocate_exact_size(Vec2::new(18.0, 22.0), Sense::hover());
                    draw_laptop_icon(ui.painter(), icon_r.center(), p.muted);
                    ui.add_space(8.0);
                    ui.add_sized(
                        Vec2::new(ui.available_width() - 20.0, 22.0),
                        TextEdit::singleline(&mut self.node_id)
                            .font(font_mono(15.0))
                            .vertical_align(Align::Center)
                            .frame(false)
                            .text_color(p.ink)
                            .hint_text(egui::RichText::new("spain-1").color(p.subtle)),
                    );
                    let (dot_r, _) =
                        ui.allocate_exact_size(Vec2::new(12.0, 22.0), Sense::hover());
                    ui.painter().circle_filled(dot_r.center(), 2.5, p.ink);
                },
            );
        });

        // Optional Field 2: Join code (only on bare PC with no login & no pre-baked/sidecar/CLI key)
        if self.show_join_code {
            ui.add_space(16.0);
            ui.label(
                egui::RichText::new("Join code")
                    .font(font_medium(13.0))
                    .color(p.ink),
            );
            ui.add_space(8.0);
            let join_frame = egui::Frame::NONE
                .fill(p.card)
                .stroke(Stroke::new(1.0_f32, p.strong_border))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(14, 11));
            join_frame.show(ui, |ui| {
                ui.set_min_size(Vec2::new(w - 28.0, 22.0));
                ui.set_max_size(Vec2::new(w - 28.0, 22.0));
                ui.allocate_ui_with_layout(
                    Vec2::new(w - 28.0, 22.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        let (icon_r, _) =
                            ui.allocate_exact_size(Vec2::new(18.0, 22.0), Sense::hover());
                        draw_key_icon(ui.painter(), icon_r.center(), p.muted);
                        ui.add_space(8.0);
                        ui.add_sized(
                            Vec2::new(ui.available_width(), 22.0),
                            TextEdit::singleline(&mut self.auth_key)
                                .password(true)
                                .font(font_mono(14.0))
                                .vertical_align(Align::Center)
                                .frame(false)
                                .text_color(p.ink)
                                .hint_text(egui::RichText::new("tskey-auth-...").color(p.subtle)),
                        );
                    },
                );
            });
            ui.add_space(22.0);
        } else {
            ui.add_space(34.0);
        }

        // Hairline separator before toggles
        let (sep, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
        ui.painter().rect_filled(sep, 0.0, p.border);
        ui.add_space(18.0);

        // Toggle 1
        draw_toggle_row(
            ui,
            "toggle_awake",
            "Keep it always on (no sleep)",
            &mut self.keep_awake,
            p,
        );
        ui.add_space(14.0);
        // Toggle 2 (only shown when a hub login is embedded or supplied via --hub)
        if self.show_hub_only {
            draw_toggle_row(
                ui,
                "toggle_hub",
                "Only let the hub connect",
                &mut self.hub_only,
                p,
            );
            ui.add_space(14.0);
        }
        // Toggle 3
        draw_toggle_row(
            ui,
            "toggle_auto_update",
            "Auto-update from GitHub",
            &mut self.auto_update,
            p,
        );

        ui.add_space(if self.show_join_code { 28.0 } else { 34.0 });

        // Primary CTA button (full width)
        if draw_primary_button(ui, "cta_setup", "Set it up", true, w, 46.0, p).clicked() {
            self.trigger_install(ctx);
        }

        ui.add_space(18.0);
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            ui.label(
                egui::RichText::new("Takes about 10 seconds · Easy to undo anytime")
                    .font(font_regular(12.0))
                    .color(p.subtle),
            );
        });
    }

    fn draw_working(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
        let w = ui.available_width();

        if let Some((title, message, detail)) = self.error_state.clone() {
            ui.add_space(if self.show_error_detail { 20.0 } else { 40.0 });
            ui.with_layout(Layout::top_down(Align::Center), |ui| {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&title)
                            .font(font_semibold(24.0))
                            .color(p.ink),
                    )
                    .wrap(),
                );
                ui.add_space(8.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&message)
                            .font(font_regular(14.0))
                            .color(p.muted),
                    )
                    .wrap(),
                );
                ui.add_space(if self.show_error_detail { 14.0 } else { 20.0 });

                if !detail.is_empty() {
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(if self.show_error_detail {
                                    "Hide details"
                                } else {
                                    "Show details"
                                })
                                .font(font_regular(12.0))
                                .color(p.subtle),
                            )
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE),
                        )
                        .clicked()
                    {
                        self.show_error_detail = !self.show_error_detail;
                    }
                    if self.show_error_detail {
                        ui.add_space(8.0);
                        egui::Frame::NONE
                            .fill(p.card)
                            .stroke(Stroke::new(1.0, p.border))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.set_max_width(w - 40.0);
                                egui::ScrollArea::vertical()
                                    .max_height(136.0)
                                    .auto_shrink([false, true])
                                    .show(ui, |ui| {
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(&detail)
                                                    .font(font_mono(11.5))
                                                    .color(p.muted),
                                            )
                                            .wrap(),
                                        );
                                    });
                            });
                    }
                }

                ui.add_space(24.0);
                ui.horizontal(|ui| {
                    if draw_secondary_button(ui, "err_back", "Back", 120.0, 40.0, p).clicked() {
                        if is_auth_key_failure(&title, &message, &detail) {
                            self.show_join_code = true;
                            self.auth_key.clear();
                            let target = Vec2::new(WIN_W, WIN_H_EXT);
                            ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(target));
                            ctx.send_viewport_cmd(egui::ViewportCommand::MaxInnerSize(target));
                            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(target));
                        }
                        self.error_state = None;
                        self.show_error_detail = false;
                        self.screen = Screen::Setup;
                    }
                    ui.add_space(10.0);
                    if draw_primary_button(ui, "err_retry", "Retry", false, 140.0, 40.0, p).clicked()
                    {
                        self.trigger_install(ctx);
                    }
                });
            });
            return;
        }

        // Calm centered hero animation: interlocking two-circle mark
        ui.add_space(6.0);
        let (hero_r, _) = ui.allocate_exact_size(Vec2::new(w, 84.0), Sense::hover());
        let elapsed = self
            .working_started
            .map(|t| t.elapsed().as_secs_f32())
            .unwrap_or(0.0);
        // Subtle breathing slide of the two rings (never jarring)
        let drift = (elapsed * 1.8).sin() * 2.5 * (1.0 - self.display_progress * 0.6);
        draw_hero_mark(ui.painter(), hero_r.center(), drift, p);

        ui.add_space(10.0);
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            ui.label(
                egui::RichText::new("Doing my thing…")
                    .font(font_semibold(24.0))
                    .color(p.ink),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new("Hang tight bro, takes like 10 seconds.")
                    .font(font_regular(14.0))
                    .color(p.muted),
            );
        });

        ui.add_space(22.0);

        // Razor-thin 2px progress track + percentage
        let track_w = 340.0f32.min(w);
        let (track_r, _) = ui.allocate_exact_size(Vec2::new(w, 10.0), Sense::hover());
        let x0 = track_r.center().x - track_w * 0.5;
        let ty = track_r.center().y;
        let full = Rect::from_min_size(Pos2::new(x0, ty - 1.0), Vec2::new(track_w, 2.0));
        ui.painter().rect_filled(full, 1.0, p.border);
        let fill_w = (track_w * self.display_progress).max(6.0).min(track_w);
        let done_r = Rect::from_min_size(Pos2::new(x0, ty - 1.0), Vec2::new(fill_w, 2.0));
        ui.painter().rect_filled(done_r, 1.0, p.ink);
        ui.painter()
            .circle_filled(Pos2::new(x0 + fill_w, ty), 3.0, p.ink);

        ui.add_space(6.0);
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            ui.label(
                egui::RichText::new(format!("{:.0}%", (self.display_progress * 100.0).round()))
                    .font(font_mono(12.0))
                    .color(p.subtle),
            );
        });

        ui.add_space(18.0);

        // 4 clean stage lines centered in a 260px column
        let list_x = (w - 240.0).max(0.0) * 0.5;
        for (idx, label) in STAGE_LABELS.iter().enumerate() {
            let (row_r, _) = ui.allocate_exact_size(Vec2::new(w, 28.0), Sense::hover());
            let cy = row_r.center().y;
            let cx = row_r.min.x + list_x + 9.0;
            let st = &self.stages[idx];
            match st {
                StageState::Done => {
                    ui.painter().circle_filled(Pos2::new(cx, cy), 8.0, p.ink);
                    draw_check_glyph(ui.painter(), Pos2::new(cx, cy), p.ink_on_cta);
                    ui.painter().text(
                        Pos2::new(cx + 20.0, cy),
                        Align2::LEFT_CENTER,
                        *label,
                        font_regular(13.5),
                        p.ink,
                    );
                }
                StageState::Active => {
                    ui.painter().circle_stroke(
                        Pos2::new(cx, cy),
                        7.5,
                        Stroke::new(1.5, p.ink),
                    );
                    ui.painter().circle_filled(Pos2::new(cx, cy), 3.0, p.ink);
                    ui.painter().text(
                        Pos2::new(cx + 20.0, cy),
                        Align2::LEFT_CENTER,
                        *label,
                        font_medium(13.5),
                        p.ink,
                    );
                }
                StageState::Pending => {
                    ui.painter().circle_stroke(
                        Pos2::new(cx, cy),
                        7.5,
                        Stroke::new(1.2, p.pending_ring),
                    );
                    ui.painter().text(
                        Pos2::new(cx + 20.0, cy),
                        Align2::LEFT_CENTER,
                        *label,
                        font_regular(13.5),
                        p.subtle,
                    );
                }
            }
        }

        // Bottom hairline + footer row
        ui.add_space((ui.available_height() - 52.0).max(20.0));
        let (sep, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
        ui.painter().rect_filled(sep, 0.0, p.border);
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Keep this window open for a sec.")
                    .font(font_regular(12.0))
                    .color(p.subtle),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if draw_secondary_button(ui, "btn_cancel", "Cancel", 86.0, 32.0, p).clicked() {
                    self.cancel_flag.store(true, Ordering::Relaxed);
                    if self.rx.is_none() {
                        self.screen = Screen::Setup;
                    }
                    ctx.request_repaint();
                }
            });
        });
    }

    fn draw_done(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
        let w = ui.available_width();

        ui.add_space(4.0);
        let (check_r, _) = ui.allocate_exact_size(Vec2::new(34.0, 34.0), Sense::hover());
        ui.painter()
            .circle_filled(check_r.center(), 16.0, p.ink);
        draw_check_glyph_lg(ui.painter(), check_r.center(), p.ink_on_cta);

        ui.add_space(16.0);
        ui.label(
            egui::RichText::new("You're all set, bro")
                .font(font_semibold(26.0))
                .color(p.ink),
        );
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new("Send the secret code to the hub and you're good to go.")
                .font(font_regular(14.0))
                .color(p.muted),
        );

        ui.add_space(22.0);

        // Monochrome Keycard
        egui::Frame::NONE
            .fill(p.card)
            .stroke(Stroke::new(1.0_f32, p.strong_border))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::symmetric(18, 14))
            .show(ui, |ui| {
                ui.set_width(w - 36.0);
                // Top row: mini mark + node id + ● Ready
                ui.horizontal(|ui| {
                    let (mr, _) = ui.allocate_exact_size(Vec2::new(22.0, 16.0), Sense::hover());
                    draw_mini_mark(ui.painter(), mr.center(), 0.85, p.ink);
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(&self.done_node)
                            .font(font_mono(13.0))
                            .color(p.ink),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new("Ready")
                                .font(font_medium(12.0))
                                .color(p.ink),
                        );
                        ui.add_space(5.0);
                        let (dr, _) = ui.allocate_exact_size(Vec2::new(8.0, 14.0), Sense::hover());
                        ui.painter().circle_filled(dr.center(), 3.0, p.ink);
                    });
                });

                ui.add_space(12.0);
                let (hr, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
                ui.painter().rect_filled(hr, 0.0, p.border);
                ui.add_space(12.0);

                ui.label(
                    egui::RichText::new("Secret code")
                        .font(font_regular(12.0))
                        .color(p.subtle),
                );
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    if self.reveal_secret {
                        let text_w = (ui.available_width() - 68.0).max(160.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(text_w, 34.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(&self.done_token)
                                            .font(font_mono(11.5))
                                            .color(p.ink),
                                    )
                                    .wrap(),
                                );
                            },
                        );
                    } else {
                        ui.label(
                            egui::RichText::new(mask_secret(&self.done_token))
                                .font(font_mono(19.0))
                                .color(p.ink),
                        );
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let lbl = if self.reveal_secret { "Hide" } else { "Show" };
                        if draw_chip_button(ui, "btn_show_secret", lbl, p).clicked() {
                            self.reveal_secret = !self.reveal_secret;
                        }
                    });
                });

                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("Shown once. Save it or send it straight over.")
                        .font(font_regular(12.0))
                        .color(p.subtle),
                );
            });

        ui.add_space(16.0);

        // Two-button copy row
        let half_w = (w - 10.0) * 0.5;
        let now = Instant::now();
        let secret_copied = self.copied_secret_until.map_or(false, |t| now < t);
        let link_copied = self.copied_link_until.map_or(false, |t| now < t);

        ui.horizontal(|ui| {
            let s_label = if secret_copied {
                "Copied secret code"
            } else {
                "Copy secret code"
            };
            if draw_secondary_button(ui, "btn_copy_secret", s_label, half_w, 40.0, p).clicked() {
                ctx.copy_text(self.done_token.clone());
                self.copied_secret_until = Some(now + Duration::from_secs(2));
                ctx.request_repaint_after(Duration::from_secs(2));
            }
            ui.add_space(10.0);
            let l_label = if link_copied { "Copied link" } else { "Copy link" };
            if draw_secondary_button(ui, "btn_copy_link", l_label, half_w, 40.0, p).clicked() {
                ctx.copy_text(format!("{}/ui", self.done_url.trim_end_matches('/')));
                self.copied_link_until = Some(now + Duration::from_secs(2));
                ctx.request_repaint_after(Duration::from_secs(2));
            }
        });

        ui.add_space((ui.available_height() - 52.0).max(20.0));
        let (fsep, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
        ui.painter().rect_filled(fsep, 0.0, p.border);
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let link_resp = ui.add(
                egui::Button::new(
                    egui::RichText::new("Open live view  ↗")
                        .font(font_medium(13.0))
                        .color(p.muted),
                )
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::NONE)
                .min_size(Vec2::new(110.0, 36.0)),
            );
            if link_resp.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if link_resp.clicked() {
                open_url(&format!("{}/ui", self.done_url.trim_end_matches('/')));
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if draw_primary_button(ui, "btn_done", "Done", false, 112.0, 40.0, p).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        });
    }
}

fn is_auth_key_failure(title: &str, message: &str, detail: &str) -> bool {
    let t = title.to_lowercase();
    let m = message.to_lowercase();
    let d = detail.to_lowercase();
    t.contains("join code")
        || (d.contains("invalid") && d.contains("key"))
        || m.contains("expired")
        || d.contains("expired")
        || d.contains("unauthorized")
        || d.contains("auth key")
        || d.contains("authkey")
}

fn draw_toggle_row(ui: &mut egui::Ui, id: &str, label: &str, val: &mut bool, p: &Palette) {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::click().union(Sense::hover()));
    let id_val = ui.id().with(id);
    let _ = id_val;
    if resp.clicked() {
        *val = !*val;
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.painter().text(
        Pos2::new(rect.min.x, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font_regular(14.0),
        p.ink,
    );
    let sw_rect = Rect::from_min_size(
        Pos2::new(rect.max.x - 38.0, rect.center().y - 11.0),
        Vec2::new(38.0, 22.0),
    );
    let bg = if *val { p.toggle_on_bg } else { p.toggle_off_bg };
    ui.painter()
        .rect_filled(sw_rect, CornerRadius::same(11), bg);
    if !*val {
        ui.painter().rect_stroke(
            sw_rect,
            CornerRadius::same(11),
            Stroke::new(1.0, p.strong_border),
            StrokeKind::Inside,
        );
    }
    let tx = if *val {
        sw_rect.max.x - 11.0
    } else {
        sw_rect.min.x + 11.0
    };
    let thumb_col = if *val {
        p.toggle_thumb_on
    } else {
        p.toggle_thumb_off
    };
    ui.painter()
        .circle_filled(Pos2::new(tx, sw_rect.center().y), 8.0, thumb_col);
}

fn draw_primary_button(
    ui: &mut egui::Ui,
    id: &str,
    label: &str,
    with_arrow: bool,
    width: f32,
    height: f32,
    p: &Palette,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let _ = ui.id().with(id);
    let fill = if resp.is_pointer_button_down_on() {
        p.muted
    } else {
        p.ink
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(10), fill);
    let text = if with_arrow {
        format!("{label}  →")
    } else {
        label.to_string()
    };
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        font_medium(14.5),
        p.ink_on_cta,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn draw_secondary_button(
    ui: &mut egui::Ui,
    id: &str,
    label: &str,
    width: f32,
    height: f32,
    p: &Palette,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let _ = ui.id().with(id);
    let bg = if resp.hovered() { p.hover_fill } else { p.card };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(10), bg);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, p.strong_border),
        StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font_medium(13.0),
        p.ink,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn draw_chip_button(ui: &mut egui::Ui, id: &str, label: &str, p: &Palette) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(56.0, 28.0), Sense::click());
    let _ = ui.id().with(id);
    let bg = if resp.hovered() { p.hover_fill } else { p.chip };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(6), bg);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0, p.border),
        StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font_medium(12.0),
        p.ink,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

// --- Pure monochrome vector icons & mark (zero fonts/emoji dependency) ---

fn draw_mini_mark(painter: &egui::Painter, center: Pos2, scale: f32, color: Color32) {
    let r = 6.2 * scale;
    let dx = 4.6 * scale;
    painter.circle_stroke(Pos2::new(center.x - dx, center.y), r, Stroke::new(1.4 * scale, color));
    painter.circle_stroke(Pos2::new(center.x + dx, center.y), r, Stroke::new(1.4 * scale, color));
    painter.line_segment(
        [Pos2::new(center.x - dx, center.y), Pos2::new(center.x + dx, center.y)],
        Stroke::new(1.2 * scale, color),
    );
    painter.circle_filled(center, 1.8 * scale, color);
}

fn draw_hero_mark(painter: &egui::Painter, center: Pos2, drift: f32, p: &Palette) {
    let r = 28.0;
    let dx = 18.0 + drift;
    // Faint orbital dashed-feel registration line
    painter.line_segment(
        [Pos2::new(center.x - 108.0, center.y), Pos2::new(center.x + 108.0, center.y)],
        Stroke::new(1.0, p.border),
    );
    // Faint outer halo circle (pure monochrome, low opacity hairline)
    painter.circle_stroke(center, 41.0, Stroke::new(1.0, p.border));
    // Interlocking twin rings
    painter.circle_stroke(Pos2::new(center.x - dx, center.y), r, Stroke::new(1.8, p.ink));
    painter.circle_stroke(Pos2::new(center.x + dx, center.y), r, Stroke::new(1.8, p.ink));
    // Bridge bar + nodes
    painter.line_segment(
        [Pos2::new(center.x - dx, center.y), Pos2::new(center.x + dx, center.y)],
        Stroke::new(1.5, p.ink),
    );
    painter.circle_filled(Pos2::new(center.x - dx, center.y), 2.8, p.ink);
    painter.circle_filled(Pos2::new(center.x + dx, center.y), 2.8, p.ink);
    painter.circle_filled(center, 3.6, p.bg);
    painter.circle_stroke(center, 3.6, Stroke::new(1.5, p.ink));
}

fn draw_check_glyph(painter: &egui::Painter, c: Pos2, color: Color32) {
    painter.add(Shape::line(
        vec![
            Pos2::new(c.x - 3.6, c.y + 0.1),
            Pos2::new(c.x - 1.1, c.y + 2.8),
            Pos2::new(c.x + 3.8, c.y - 2.6),
        ],
        Stroke::new(1.6, color),
    ));
}

fn draw_check_glyph_lg(painter: &egui::Painter, c: Pos2, color: Color32) {
    painter.add(Shape::line(
        vec![
            Pos2::new(c.x - 6.0, c.y + 0.4),
            Pos2::new(c.x - 1.6, c.y + 5.0),
            Pos2::new(c.x + 6.5, c.y - 4.4),
        ],
        Stroke::new(2.2, color),
    ));
}

fn draw_laptop_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let screen = Rect::from_center_size(Pos2::new(c.x, c.y - 1.0), Vec2::new(12.0, 8.0));
    painter.rect_stroke(screen, CornerRadius::same(1), Stroke::new(1.2, color), StrokeKind::Inside);
    painter.line_segment(
        [Pos2::new(c.x - 8.0, c.y + 4.5), Pos2::new(c.x + 8.0, c.y + 4.5)],
        Stroke::new(1.3, color),
    );
}

fn draw_key_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let bow = Pos2::new(c.x - 4.0, c.y);
    painter.circle_stroke(bow, 3.2, Stroke::new(1.25_f32, color));
    painter.line_segment(
        [Pos2::new(c.x - 0.8, c.y), Pos2::new(c.x + 7.2, c.y)],
        Stroke::new(1.25_f32, color),
    );
    painter.line_segment(
        [Pos2::new(c.x + 4.0, c.y), Pos2::new(c.x + 4.0, c.y + 3.0)],
        Stroke::new(1.25_f32, color),
    );
    painter.line_segment(
        [Pos2::new(c.x + 6.6, c.y), Pos2::new(c.x + 6.6, c.y + 2.4)],
        Stroke::new(1.25_f32, color),
    );
}

fn draw_sun_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    painter.circle_stroke(c, 3.2, Stroke::new(1.3, color));
    for i in 0..8 {
        let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
        let dir = Vec2::new(ang.cos(), ang.sin());
        painter.line_segment([c + dir * 5.2, c + dir * 6.8], Stroke::new(1.2, color));
    }
}

fn draw_moon_icon(painter: &egui::Painter, c: Pos2, color: Color32, cutout: Color32) {
    painter.circle_filled(c, 5.2, color);
    painter.circle_filled(Pos2::new(c.x + 2.4, c.y - 2.0), 4.2, cutout);
}
