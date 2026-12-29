use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId,
    Key, Layout, Margin, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2,
};

use crate::probe::{ActionKind, ActionNotice, HealthSnapshot, ProbeClient, WorkerEvent};
use crate::stack_game::{
    best_score_path, load_best_score, save_best_score, DropOutcome, StackGame, FIELD_W, SLAB_GAP,
    SLAB_H,
};
use crate::theme::{gray, Palette, ThemeMode};

pub const WIN_W: f32 = 520.0;
pub const WIN_H: f32 = 650.0;

// Reuse Geist fonts directly from ../setup/assets/fonts/ (zero duplication).
const FONT_GEIST_REGULAR: &[u8] = include_bytes!("../../setup/assets/fonts/Geist-Regular.ttf");
const FONT_GEIST_MEDIUM: &[u8] = include_bytes!("../../setup/assets/fonts/Geist-Medium.ttf");
const FONT_GEIST_SEMIBOLD: &[u8] = include_bytes!("../../setup/assets/fonts/Geist-SemiBold.ttf");
const FONT_GEIST_MONO: &[u8] = include_bytes!("../../setup/assets/fonts/GeistMono-Regular.ttf");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    Stack,
}

pub struct EmployeeApp {
    pub theme: ThemeMode,
    pub screen: Screen,
    demo_offline: bool,

    status: HealthSnapshot,
    probe: ProbeClient,

    busy_action: Option<ActionKind>,
    busy_text: Option<String>,
    notice: Option<(ActionNotice, Instant)>,

    game: StackGame,
    last_frame: Instant,
}

impl EmployeeApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        theme: ThemeMode,
        initial_screen: Screen,
        demo_offline: bool,
    ) -> Self {
        install_fonts(&cc.egui_ctx);
        let best = best_score_path()
            .map(|p| load_best_score(&p))
            .unwrap_or(0);
        let probe = ProbeClient::spawn(demo_offline);

        Self {
            theme,
            screen: initial_screen,
            demo_offline,
            status: HealthSnapshot::default(),
            probe,
            busy_action: None,
            busy_text: None,
            notice: None,
            game: StackGame::new(best),
            last_frame: Instant::now(),
        }
    }

    fn poll_worker(&mut self, ctx: &egui::Context) {
        while let Ok(evt) = self.probe.rx.try_recv() {
            match evt {
                WorkerEvent::Status(snap) => {
                    self.status = snap;
                    ctx.request_repaint();
                }
                WorkerEvent::ActionProgress { kind, text } => {
                    self.busy_action = Some(kind);
                    self.busy_text = Some(text);
                    ctx.request_repaint();
                }
                WorkerEvent::ActionDone { notice } => {
                    self.busy_action = None;
                    self.busy_text = None;
                    self.notice = Some((notice, Instant::now() + Duration::from_secs(5)));
                    ctx.request_repaint();
                }
            }
        }
        if let Some((_, expires)) = self.notice {
            if Instant::now() >= expires {
                self.notice = None;
            }
        }
    }

    fn trigger_action(&mut self, kind: ActionKind) {
        if self.busy_action.is_some() {
            return;
        }
        self.busy_action = Some(kind);
        self.notice = None;
        self.probe.run_action(kind, self.demo_offline);
    }

    fn persist_best(&self) {
        if let Some(path) = best_score_path() {
            let _ = save_best_score(&path, self.game.best);
        }
    }
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "Geist".to_owned(),
        FontData::from_static(FONT_GEIST_REGULAR).into(),
    );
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

impl eframe::App for EmployeeApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_worker(ctx);

        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32();
        self.last_frame = now;

        if self.screen == Screen::Stack {
            self.game.tick(dt);
            ctx.request_repaint(); // Smooth 60fps tower animation
        } else if self.busy_action.is_some() {
            ctx.request_repaint_after(Duration::from_millis(32));
        } else {
            ctx.request_repaint_after(Duration::from_millis(450));
        }

        // Keyboard shortcuts on Stack screen
        if self.screen == Screen::Stack {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.screen = Screen::Home;
            }
            if ctx.input(|i| i.key_pressed(Key::Space)) {
                if self.game.game_over {
                    let best = self.game.best;
                    self.game.reset(best);
                } else {
                    let prev = self.game.best;
                    let _ = self.game.drop_slab();
                    if self.game.best > prev {
                        self.persist_best();
                    }
                }
            }
        }

        let p = self.theme.palette();
        apply_visuals(ctx, &p);

        let outer_frame = egui::Frame::NONE
            .fill(p.bg)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::ZERO);

        egui::CentralPanel::default()
            .frame(outer_frame)
            .show(ctx, |ui| {
                ui.set_min_size(Vec2::new(WIN_W, WIN_H));
                ui.set_max_size(Vec2::new(WIN_W, WIN_H));

                match self.screen {
                    Screen::Home => self.draw_home_titlebar(ui, ctx, &p),
                    Screen::Stack => self.draw_stack_titlebar(ui, ctx, &p),
                }

                let (sep_rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
                ui.painter().rect_filled(sep_rect, 0.0, p.border);

                let body_rect = Rect::from_min_max(
                    Pos2::new(sep_rect.min.x, sep_rect.max.y),
                    Pos2::new(sep_rect.max.x, sep_rect.max.y + (WIN_H - 49.0)),
                );
                let mut body_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(body_rect.shrink2(Vec2::new(28.0, 22.0)))
                        .layout(Layout::top_down(Align::LEFT)),
                );
                body_ui.spacing_mut().item_spacing.y = 0.0;

                match self.screen {
                    Screen::Home if self.status.connected => {
                        self.draw_connected_home(&mut body_ui, ctx, &p);
                    }
                    Screen::Home => {
                        self.draw_disconnected_home(&mut body_ui, ctx, &p);
                    }
                    Screen::Stack => {
                        self.draw_stack_game(&mut body_ui, ctx, &p);
                    }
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
    visuals.selection.stroke = Stroke::new(1.0_f32, p.ink);
    visuals.widgets.noninteractive.bg_fill = p.card;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.ink);
    visuals.widgets.inactive.bg_fill = p.card;
    visuals.widgets.hovered.bg_fill = p.hover_fill;
    visuals.widgets.active.bg_fill = p.chip;
    ctx.set_visuals(visuals);
}

impl EmployeeApp {
    fn draw_home_titlebar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
        let (bar_rect, bar_resp) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 48.0), Sense::drag());
        if bar_resp.dragged() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }

        let painter = ui.painter();
        let left_x = bar_rect.min.x + 20.0;
        let cy = bar_rect.center().y;

        draw_mini_mark(painter, Pos2::new(left_x + 11.0, cy), 1.0, p.ink);
        painter.text(
            Pos2::new(left_x + 29.0, cy),
            Align2::LEFT_CENTER,
            "antico",
            font_semibold(14.0),
            p.ink,
        );

        self.draw_window_controls(ui, ctx, bar_rect, p, true);
    }

    fn draw_stack_titlebar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
        let (bar_rect, bar_resp) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 48.0), Sense::drag());
        if bar_resp.dragged() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }

        let cy = bar_rect.center().y;

        // Back arrow button
        let back_rect = Rect::from_center_size(
            Pos2::new(bar_rect.min.x + 26.0, cy),
            Vec2::new(28.0, 28.0),
        );
        let back_resp = ui.interact(back_rect, ui.id().with("stack_back"), Sense::click());
        if back_resp.hovered() {
            ui.painter()
                .rect_filled(back_rect, CornerRadius::same(7), p.hover_fill);
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        draw_back_arrow(ui.painter(), back_rect.center(), p.ink);
        if back_resp.clicked() {
            self.screen = Screen::Home;
        }

        ui.painter().text(
            Pos2::new(bar_rect.min.x + 48.0, cy),
            Align2::LEFT_CENTER,
            "Stack",
            font_semibold(14.0),
            p.ink,
        );

        // Live connection pill in Stack header
        let pill_x = bar_rect.min.x + 98.0;
        let pill_label = if self.status.connected {
            "Connected"
        } else {
            "Not connected"
        };
        let pill_w = if self.status.connected { 88.0 } else { 108.0 };
        let pill_rect =
            Rect::from_min_size(Pos2::new(pill_x, cy - 11.0), Vec2::new(pill_w, 22.0));
        draw_status_pill(ui.painter(), pill_rect, self.status.connected, pill_label, p, 11.5);

        // BEST badge + subtle window close/minimize on the right
        let best_text = format!("BEST  {}", self.game.best);
        let best_rect = Rect::from_min_size(
            Pos2::new(bar_rect.max.x - 150.0, cy - 12.0),
            Vec2::new(78.0, 24.0),
        );
        ui.painter()
            .rect_filled(best_rect, CornerRadius::same(6), p.chip);
        ui.painter().rect_stroke(
            best_rect,
            CornerRadius::same(6),
            Stroke::new(1.0_f32, p.border),
            StrokeKind::Inside,
        );
        ui.painter().text(
            best_rect.center(),
            Align2::CENTER_CENTER,
            best_text,
            font_mono(11.5),
            p.ink,
        );

        self.draw_window_controls(ui, ctx, bar_rect, p, false);
    }

    fn draw_window_controls(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        bar_rect: Rect,
        p: &Palette,
        show_theme_toggle: bool,
    ) {
        let cy = bar_rect.center().y;
        let close_rect = Rect::from_center_size(
            Pos2::new(bar_rect.max.x - 22.0, cy),
            Vec2::new(26.0, 26.0),
        );
        let min_rect = Rect::from_center_size(
            Pos2::new(bar_rect.max.x - 50.0, cy),
            Vec2::new(26.0, 26.0),
        );

        if show_theme_toggle {
            let theme_rect = Rect::from_center_size(
                Pos2::new(bar_rect.max.x - 84.0, cy),
                Vec2::new(28.0, 28.0),
            );
            let t_resp = ui.interact(theme_rect, ui.id().with("theme_toggle"), Sense::click());
            let t_bg = if t_resp.hovered() {
                p.hover_fill
            } else {
                p.chip
            };
            ui.painter()
                .rect_filled(theme_rect, CornerRadius::same(7), t_bg);
            ui.painter().rect_stroke(
                theme_rect,
                CornerRadius::same(7),
                Stroke::new(1.0_f32, p.border),
                StrokeKind::Inside,
            );
            match self.theme {
                ThemeMode::Dark => draw_sun_icon(ui.painter(), theme_rect.center(), p.ink),
                ThemeMode::Light => draw_moon_icon(ui.painter(), theme_rect.center(), p.ink, t_bg),
            }
            if t_resp.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if t_resp.clicked() {
                self.theme = self.theme.toggle();
            }
        }

        // Minimize
        let m_resp = ui.interact(min_rect, ui.id().with("win_min"), Sense::click());
        if m_resp.hovered() {
            ui.painter()
                .rect_filled(min_rect, CornerRadius::same(6), p.hover_fill);
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        ui.painter().line_segment(
            [
                Pos2::new(min_rect.center().x - 5.0, cy),
                Pos2::new(min_rect.center().x + 5.0, cy),
            ],
            Stroke::new(1.3_f32, p.muted),
        );
        if m_resp.clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }

        // Close
        let c_resp = ui.interact(close_rect, ui.id().with("win_close"), Sense::click());
        if c_resp.hovered() {
            ui.painter()
                .rect_filled(close_rect, CornerRadius::same(6), p.hover_fill);
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let d = 4.5;
        let cc = close_rect.center();
        ui.painter().line_segment(
            [Pos2::new(cc.x - d, cc.y - d), Pos2::new(cc.x + d, cc.y + d)],
            Stroke::new(1.3_f32, p.muted),
        );
        ui.painter().line_segment(
            [Pos2::new(cc.x + d, cc.y - d), Pos2::new(cc.x - d, cc.y + d)],
            Stroke::new(1.3_f32, p.muted),
        );
        if c_resp.clicked() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn draw_connected_home(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
        let w = ui.available_width();

        ui.add_space(10.0);
        let (pill_r, _) = ui.allocate_exact_size(Vec2::new(98.0, 26.0), Sense::hover());
        draw_status_pill(ui.painter(), pill_r, true, "Connected", p, 12.0);

        ui.add_space(18.0);
        ui.label(
            egui::RichText::new("Hey, you're all connected")
                .font(font_semibold(26.0))
                .color(p.ink),
        );
        ui.add_space(7.0);
        ui.label(
            egui::RichText::new("Everything's chilling on our side. Just keep doing your thing, bro.")
                .font(font_regular(13.5))
                .color(p.muted),
        );

        ui.add_space(24.0);

        // 3-field summary strip
        self.draw_summary_strip(ui, w, p);

        ui.add_space(18.0);

        // 3 action rows
        let restart_busy = self.busy_action == Some(ActionKind::Restart);
        if draw_action_row(
            ui,
            "act_restart",
            ActionIcon::Restart,
            "Restart antico",
            if restart_busy {
                self.busy_text.as_deref().unwrap_or("Refreshing…")
            } else {
                "Give it a quick refresh"
            },
            w,
            p,
            restart_busy,
        )
        .clicked()
        {
            self.trigger_action(ActionKind::Restart);
        }

        ui.add_space(10.0);
        let repair_busy = self.busy_action == Some(ActionKind::Repair);
        if draw_action_row(
            ui,
            "act_repair",
            ActionIcon::Repair,
            "Repair antico",
            if repair_busy {
                self.busy_text.as_deref().unwrap_or("Fixing…")
            } else {
                "Fix it if anything feels stuck"
            },
            w,
            p,
            repair_busy,
        )
        .clicked()
        {
            self.trigger_action(ActionKind::Repair);
        }

        ui.add_space(10.0);
        let update_busy = self.busy_action == Some(ActionKind::Update);
        if draw_action_row(
            ui,
            "act_update",
            ActionIcon::Update,
            "Update antico",
            if update_busy {
                self.busy_text.as_deref().unwrap_or("Checking…")
            } else {
                "Check for the newest version"
            },
            w,
            p,
            update_busy,
        )
        .clicked()
        {
            self.trigger_action(ActionKind::Update);
        }

        // Inline subtle feedback notice (if any)
        if let Some((ref notice, _)) = self.notice {
            ui.add_space(12.0);
            draw_notice_banner(ui, w, notice, p);
        }

        // Push Stack teaser card neatly to the bottom
        let gap = (ui.available_height() - 80.0).max(16.0);
        ui.add_space(gap);
        if self.draw_stack_teaser_card(ui, ctx, w, p) {
            self.screen = Screen::Stack;
        }
    }

    fn draw_disconnected_home(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
        let w = ui.available_width();

        ui.add_space(10.0);
        let (pill_r, _) = ui.allocate_exact_size(Vec2::new(118.0, 26.0), Sense::hover());
        draw_status_pill(ui.painter(), pill_r, false, "Not connected", p, 12.0);

        ui.add_space(18.0);
        ui.label(
            egui::RichText::new("Disconnected right now")
                .font(font_semibold(26.0))
                .color(p.ink),
        );
        ui.add_space(7.0);
        ui.label(
            egui::RichText::new("No stress — usually takes like 10 seconds to get back on.")
                .font(font_regular(13.5))
                .color(p.muted),
        );

        ui.add_space(22.0);

        // Plain 1-2-3 "What to do" card
        egui::Frame::NONE
            .fill(p.card)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::symmetric(18, 18))
            .show(ui, |ui| {
                ui.set_width(w - 36.0);
                ui.label(
                    egui::RichText::new("What to do")
                        .font(font_medium(12.5))
                        .color(p.muted),
                );
                ui.add_space(16.0);

                draw_step_item(
                    ui,
                    "1",
                    "Check your Wi-Fi",
                    "Make sure your internet is actually working.",
                    p,
                );
                ui.add_space(16.0);
                draw_step_item(
                    ui,
                    "2",
                    "Hit Restart antico below",
                    "Fixes it 9 out of 10 times.",
                    p,
                );
                ui.add_space(16.0);
                draw_step_item(
                    ui,
                    "3",
                    "Still stuck? Hit Repair",
                    "Rebuilds the link cleanly without losing stuff.",
                    p,
                );
            });

        // Subtle inline feedback / progress banner
        if let Some(ref txt) = self.busy_text {
            ui.add_space(12.0);
            let prog = ActionNotice {
                ok: true,
                text: txt.clone(),
            };
            draw_notice_banner(ui, w, &prog, p);
        } else if let Some((ref notice, _)) = self.notice {
            ui.add_space(12.0);
            draw_notice_banner(ui, w, notice, p);
        }

        let gap = (ui.available_height() - 160.0).max(20.0);
        ui.add_space(gap);

        // Big white/ink Restart antico CTA
        let restart_label = if self.busy_action == Some(ActionKind::Restart) {
            "Restarting antico…"
        } else {
            "Restart antico"
        };
        if draw_primary_cta(ui, "cta_restart", restart_label, w, 46.0, p).clicked() {
            self.trigger_action(ActionKind::Restart);
        }

        ui.add_space(12.0);

        // Secondary pair: Repair antico / Update antico
        let half_w = (w - 10.0) * 0.5;
        ui.horizontal(|ui| {
            let r_label = if self.busy_action == Some(ActionKind::Repair) {
                "Repairing…"
            } else {
                "Repair antico"
            };
            if draw_secondary_cta(ui, "btn_repair_sec", ActionIcon::Repair, r_label, half_w, 40.0, p)
                .clicked()
            {
                self.trigger_action(ActionKind::Repair);
            }
            ui.add_space(10.0);
            let u_label = if self.busy_action == Some(ActionKind::Update) {
                "Checking…"
            } else {
                "Update antico"
            };
            if draw_secondary_cta(ui, "btn_update_sec", ActionIcon::Update, u_label, half_w, 40.0, p)
                .clicked()
            {
                self.trigger_action(ActionKind::Update);
            }
        });

        ui.add_space(20.0);

        // Bottom reassurance + Play Stack link
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Still won't budge? Text your boss.")
                    .font(font_regular(12.0))
                    .color(p.subtle),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (lr, lresp) =
                    ui.allocate_exact_size(Vec2::new(84.0, 22.0), Sense::click());
                ui.painter().text(
                    lr.right_center(),
                    Align2::RIGHT_CENTER,
                    "Play Stack  →",
                    font_medium(12.5),
                    if lresp.hovered() { p.ink } else { p.muted },
                );
                if lresp.hovered() {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if lresp.clicked() {
                    self.screen = Screen::Stack;
                }
            });
        });
    }

    fn draw_summary_strip(&self, ui: &mut egui::Ui, w: f32, p: &Palette) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 68.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(12), p.card);
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(12),
            Stroke::new(1.0_f32, p.border),
            StrokeKind::Inside,
        );

        let col_w = w / 3.0;
        let fields = [
            ("This laptop", self.status.laptop_name.as_str(), true),
            ("Status", "Good to go", false),
            ("Version", self.status.version.as_str(), false),
        ];

        for (i, (label, value, is_mono)) in fields.iter().enumerate() {
            let x0 = rect.min.x + i as f32 * col_w;
            if i > 0 {
                ui.painter().line_segment(
                    [
                        Pos2::new(x0, rect.min.y + 18.0),
                        Pos2::new(x0, rect.max.y - 18.0),
                    ],
                    Stroke::new(1.0_f32, p.border),
                );
            }
            let tx = x0 + 18.0;
            ui.painter().text(
                Pos2::new(tx, rect.min.y + 24.0),
                Align2::LEFT_CENTER,
                *label,
                font_regular(11.5),
                p.subtle,
            );
            let display_val = truncate_label(value, 14);
            ui.painter().text(
                Pos2::new(tx, rect.min.y + 44.0),
                Align2::LEFT_CENTER,
                display_val,
                if *is_mono {
                    font_mono(13.0)
                } else {
                    font_medium(13.5)
                },
                p.ink,
            );
        }
    }

    fn draw_stack_teaser_card(
        &self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        w: f32,
        p: &Palette,
    ) -> bool {
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 66.0), Sense::click());
        let bg = if resp.hovered() {
            p.hover_fill
        } else {
            p.card
        };
        ui.painter().rect_filled(rect, CornerRadius::same(12), bg);
        ui.painter().rect_stroke(
            rect,
            CornerRadius::same(12),
            Stroke::new(1.0_f32, p.border),
            StrokeKind::Inside,
        );

        // Mini stacked-blocks icon square
        let icon_box = Rect::from_min_size(
            Pos2::new(rect.min.x + 14.0, rect.center().y - 19.0),
            Vec2::new(38.0, 38.0),
        );
        ui.painter()
            .rect_filled(icon_box, CornerRadius::same(9), p.chip);
        ui.painter().rect_stroke(
            icon_box,
            CornerRadius::same(9),
            Stroke::new(1.0_f32, p.border),
            StrokeKind::Inside,
        );
        draw_mini_stack_icon(ui.painter(), icon_box.center(), p.ink);

        // Copy
        ui.painter().text(
            Pos2::new(icon_box.max.x + 14.0, rect.center().y - 8.5),
            Align2::LEFT_CENTER,
            "Taking a quick break?",
            font_medium(13.5),
            p.ink,
        );
        ui.painter().text(
            Pos2::new(icon_box.max.x + 14.0, rect.center().y + 10.0),
            Align2::LEFT_CENTER,
            format!("Play Stack  ·  Best {}", self.game.best),
            font_regular(12.0),
            p.subtle,
        );

        // Play button pill
        let btn_rect = Rect::from_min_size(
            Pos2::new(rect.max.x - 86.0, rect.center().y - 16.0),
            Vec2::new(72.0, 32.0),
        );
        ui.painter()
            .rect_filled(btn_rect, CornerRadius::same(8), p.ink);
        draw_play_triangle(
            ui.painter(),
            Pos2::new(btn_rect.min.x + 20.0, btn_rect.center().y),
            p.ink_on_cta,
        );
        ui.painter().text(
            Pos2::new(btn_rect.min.x + 31.0, btn_rect.center().y),
            Align2::LEFT_CENTER,
            "Play",
            font_medium(13.0),
            p.ink_on_cta,
        );

        if resp.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp.clicked()
    }

    fn draw_stack_game(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
        let w = ui.available_width();
        let arena_h = 468.0;

        let (arena_rect, arena_resp) =
            ui.allocate_exact_size(Vec2::new(w, arena_h), Sense::click());
        if arena_resp.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        // Click anywhere in playfield to drop (or restart on Game Over)
        if arena_resp.clicked() {
            if self.game.game_over {
                let best = self.game.best;
                self.game.reset(best);
            } else {
                let prev = self.game.best;
                let _ = self.game.drop_slab();
                if self.game.best > prev {
                    self.persist_best();
                }
            }
        }

        let painter = ui.painter();
        painter.rect_filled(arena_rect, CornerRadius::same(14), p.arena);
        painter.rect_stroke(
            arena_rect,
            CornerRadius::same(14),
            Stroke::new(1.0_f32, p.border),
            StrokeKind::Inside,
        );

        // Subtle monochrome border flash on Perfect hit
        if self.game.pulse_timer > 0.01 {
            let alpha = (self.game.pulse_timer * 140.0) as u8;
            let pulse_col = Color32::from_rgba_unmultiplied(p.ink.r(), p.ink.g(), p.ink.b(), alpha);
            painter.rect_stroke(
                arena_rect,
                CornerRadius::same(14),
                Stroke::new(1.5_f32, pulse_col),
                StrokeKind::Inside,
            );
        }

        // Score display at top center of arena
        painter.text(
            Pos2::new(arena_rect.center().x, arena_rect.min.y + 62.0),
            Align2::CENTER_CENTER,
            format!("{}", self.game.score),
            font_medium(48.0),
            p.ink,
        );

        // Streak caption
        if self.game.perfect_streak > 0 && !self.game.game_over {
            let base_col = if self.game.flash_timer > 0.01 {
                p.ink
            } else {
                p.muted
            };
            painter.text(
                Pos2::new(arena_rect.center().x, arena_rect.min.y + 100.0),
                Align2::CENTER_CENTER,
                format!("Perfect ×{}", self.game.perfect_streak),
                font_regular(13.0),
                base_col,
            );
        }

        // Clip slabs inside the rounded arena
        let clipped = painter.with_clip_rect(arena_rect.shrink(4.0));
        let scale_x = (arena_rect.width() - 40.0) / FIELD_W;
        let field_left = arena_rect.center().x - (FIELD_W * scale_x) * 0.5;
        let step_y = SLAB_H + SLAB_GAP;
        let floor_y = arena_rect.max.y - 36.0;

        // Draw placed tower slabs with smooth monochrome depth gradient
        let top_idx = self.game.placed.len().saturating_sub(1) as f32;
        for slab in &self.game.placed {
            let rel_level = slab.index as f32 - self.game.camera_level;
            let sy = floor_y - rel_level * step_y;
            if sy > arena_rect.max.y + 30.0 || sy < arena_rect.min.y + 120.0 {
                continue;
            }
            let dist_from_top = (top_idx - slab.index as f32).clamp(0.0, 10.0) / 10.0;
            let shade = lerp_u8(p.slab_top, p.slab_bottom, dist_from_top);
            let rect = Rect::from_min_size(
                Pos2::new(field_left + slab.x * scale_x, sy - SLAB_H),
                Vec2::new(slab.w * scale_x, SLAB_H),
            );
            clipped.rect_filled(rect, CornerRadius::same(2), gray(shade));

            // Crisp pulse ring around newly snapped perfect slab
            if self.game.last_perfect_level == Some(slab.index) && self.game.pulse_timer > 0.02 {
                let expand = (1.0 - self.game.pulse_timer) * 6.0;
                let a = (self.game.pulse_timer * 200.0) as u8;
                let ring_col =
                    Color32::from_rgba_unmultiplied(p.ink.r(), p.ink.g(), p.ink.b(), a);
                clipped.rect_stroke(
                    rect.expand(expand),
                    CornerRadius::same(3),
                    Stroke::new(1.5_f32, ring_col),
                    StrokeKind::Outside,
                );
            }
        }

        // Draw falling trimmed pieces
        for piece in &self.game.trim_pieces {
            let rel_level = piece.y_level - self.game.camera_level;
            let sy = floor_y - rel_level * step_y;
            let rect = Rect::from_min_size(
                Pos2::new(field_left + piece.x * scale_x, sy - SLAB_H),
                Vec2::new(piece.w * scale_x, SLAB_H),
            );
            let alpha = (piece.alpha * 180.0) as u8;
            let g = lerp_u8(p.slab_top, p.slab_bottom, 0.35);
            let col = Color32::from_rgba_unmultiplied(g, g, g, alpha);
            clipped.rect_filled(rect, CornerRadius::same(2), col);
        }

        // Draw active moving slab
        if !self.game.game_over {
            let rel_level = self.game.active_level() - self.game.camera_level;
            let sy = floor_y - rel_level * step_y;
            let rect = Rect::from_min_size(
                Pos2::new(field_left + self.game.active_x * scale_x, sy - SLAB_H),
                Vec2::new(self.game.active_w * scale_x, SLAB_H),
            );
            clipped.rect_filled(rect, CornerRadius::same(2), p.ink);
        }

        // Game Over overlay card inside arena
        if self.game.game_over {
            let ov_bg = match self.theme {
                ThemeMode::Dark => Color32::from_rgba_unmultiplied(10, 10, 10, 210),
                ThemeMode::Light => Color32::from_rgba_unmultiplied(250, 250, 250, 220),
            };
            painter.rect_filled(arena_rect, CornerRadius::same(14), ov_bg);

            let card_rect =
                Rect::from_center_size(arena_rect.center(), Vec2::new(260.0, 210.0));
            painter.rect_filled(card_rect, CornerRadius::same(14), p.card);
            painter.rect_stroke(
                card_rect,
                CornerRadius::same(14),
                Stroke::new(1.0_f32, p.strong_border),
                StrokeKind::Inside,
            );

            painter.text(
                Pos2::new(card_rect.center().x, card_rect.min.y + 34.0),
                Align2::CENTER_CENTER,
                if self.game.beat_best {
                    "New best!"
                } else {
                    "Game over"
                },
                font_semibold(20.0),
                p.ink,
            );

            // Score / Best columns
            let left_c = card_rect.center().x - 54.0;
            let right_c = card_rect.center().x + 54.0;
            painter.text(
                Pos2::new(left_c, card_rect.min.y + 74.0),
                Align2::CENTER_CENTER,
                "SCORE",
                font_mono(11.0),
                p.subtle,
            );
            painter.text(
                Pos2::new(left_c, card_rect.min.y + 98.0),
                Align2::CENTER_CENTER,
                format!("{}", self.game.score),
                font_semibold(26.0),
                p.ink,
            );
            painter.text(
                Pos2::new(right_c, card_rect.min.y + 74.0),
                Align2::CENTER_CENTER,
                "BEST",
                font_mono(11.0),
                p.subtle,
            );
            painter.text(
                Pos2::new(right_c, card_rect.min.y + 98.0),
                Align2::CENTER_CENTER,
                format!("{}", self.game.best),
                font_semibold(26.0),
                p.ink,
            );

            // Play again button
            let play_rect = Rect::from_center_size(
                Pos2::new(card_rect.center().x, card_rect.max.y - 54.0),
                Vec2::new(196.0, 40.0),
            );
            let p_resp = ui.interact(play_rect, ui.id().with("stack_play_again"), Sense::click());
            painter.rect_filled(
                play_rect,
                CornerRadius::same(10),
                if p_resp.is_pointer_button_down_on() {
                    p.muted
                } else {
                    p.ink
                },
            );
            painter.text(
                play_rect.center(),
                Align2::CENTER_CENTER,
                "Play again",
                font_medium(13.5),
                p.ink_on_cta,
            );
            if p_resp.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if p_resp.clicked() {
                let best = self.game.best;
                self.game.reset(best);
            }

            painter.text(
                Pos2::new(card_rect.center().x, card_rect.max.y - 18.0),
                Align2::CENTER_CENTER,
                "or press Space",
                font_regular(11.5),
                p.subtle,
            );
        }

        ui.add_space(18.0);

        // Controls row below playfield
        ui.horizontal(|ui| {
            let (kbd_r, _) = ui.allocate_exact_size(Vec2::new(56.0, 26.0), Sense::hover());
            ui.painter()
                .rect_filled(kbd_r, CornerRadius::same(6), p.chip);
            ui.painter().rect_stroke(
                kbd_r,
                CornerRadius::same(6),
                Stroke::new(1.0_f32, p.border),
                StrokeKind::Inside,
            );
            ui.painter().text(
                kbd_r.center(),
                Align2::CENTER_CENTER,
                "Space",
                font_mono(11.5),
                p.ink,
            );
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("or click anywhere to drop")
                    .font(font_regular(12.5))
                    .color(p.muted),
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (rst_r, rst_resp) =
                    ui.allocate_exact_size(Vec2::new(86.0, 28.0), Sense::click());
                ui.painter().rect_filled(
                    rst_r,
                    CornerRadius::same(7),
                    if rst_resp.hovered() {
                        p.hover_fill
                    } else {
                        p.card
                    },
                );
                ui.painter().rect_stroke(
                    rst_r,
                    CornerRadius::same(7),
                    Stroke::new(1.0_f32, p.border),
                    StrokeKind::Inside,
                );
                draw_restart_icon(
                    ui.painter(),
                    Pos2::new(rst_r.min.x + 17.0, rst_r.center().y),
                    p.muted,
                    0.82,
                );
                ui.painter().text(
                    Pos2::new(rst_r.min.x + 29.0, rst_r.center().y),
                    Align2::LEFT_CENTER,
                    "Restart",
                    font_medium(12.0),
                    p.ink,
                );
                if rst_resp.hovered() {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if rst_resp.clicked() {
                    let best = self.game.best;
                    self.game.reset(best);
                }
            });
        });

        ui.add_space(18.0);
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            ui.label(
                egui::RichText::new("Best score stays saved on your laptop · works offline too")
                    .font(font_regular(12.0))
                    .color(p.subtle),
            );
        });
    }
}

#[derive(Clone, Copy)]
enum ActionIcon {
    Restart,
    Repair,
    Update,
}

#[allow(clippy::too_many_arguments)]
fn draw_action_row(
    ui: &mut egui::Ui,
    id: &str,
    icon: ActionIcon,
    title: &str,
    subtitle: &str,
    width: f32,
    p: &Palette,
    busy: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 62.0), Sense::click());
    let _ = ui.id().with(id);
    let bg = if resp.hovered() && !busy {
        p.hover_fill
    } else {
        p.card
    };
    ui.painter().rect_filled(rect, CornerRadius::same(12), bg);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(1.0_f32, if busy { p.strong_border } else { p.border }),
        StrokeKind::Inside,
    );

    let ic = Pos2::new(rect.min.x + 26.0, rect.center().y);
    draw_action_icon(ui.painter(), icon, ic, p.ink);

    let tx = rect.min.x + 48.0;
    ui.painter().text(
        Pos2::new(tx, rect.center().y - 9.0),
        Align2::LEFT_CENTER,
        title,
        font_medium(13.5),
        p.ink,
    );
    ui.painter().text(
        Pos2::new(tx, rect.center().y + 10.0),
        Align2::LEFT_CENTER,
        subtitle,
        font_regular(12.0),
        if busy { p.muted } else { p.subtle },
    );

    // Chevron right or subtle busy dot
    let rx = rect.max.x - 22.0;
    let ry = rect.center().y;
    if busy {
        ui.painter().circle_stroke(Pos2::new(rx, ry), 5.0, Stroke::new(1.4_f32, p.muted));
    } else {
        draw_chevron_right(ui.painter(), Pos2::new(rx, ry), p.subtle);
    }

    if resp.hovered() && !busy {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn draw_primary_cta(
    ui: &mut egui::Ui,
    id: &str,
    label: &str,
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

    let icon_pos = Pos2::new(rect.center().x - 56.0, rect.center().y);
    draw_restart_icon(ui.painter(), icon_pos, p.ink_on_cta, 0.95);
    ui.painter().text(
        Pos2::new(rect.center().x + 8.0, rect.center().y),
        Align2::CENTER_CENTER,
        label,
        font_medium(14.0),
        p.ink_on_cta,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn draw_secondary_cta(
    ui: &mut egui::Ui,
    id: &str,
    icon: ActionIcon,
    label: &str,
    width: f32,
    height: f32,
    p: &Palette,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let _ = ui.id().with(id);
    let bg = if resp.hovered() {
        p.hover_fill
    } else {
        p.card
    };
    ui.painter().rect_filled(rect, CornerRadius::same(10), bg);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, p.strong_border),
        StrokeKind::Inside,
    );

    draw_action_icon(
        ui.painter(),
        icon,
        Pos2::new(rect.center().x - 52.0, rect.center().y),
        p.muted,
    );
    ui.painter().text(
        Pos2::new(rect.center().x + 10.0, rect.center().y),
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

fn draw_step_item(ui: &mut egui::Ui, num: &str, title: &str, body: &str, p: &Palette) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 36.0), Sense::hover());
    let badge_c = Pos2::new(rect.min.x + 11.0, rect.min.y + 11.0);
    ui.painter().circle_filled(badge_c, 10.0, p.chip);
    ui.painter()
        .circle_stroke(badge_c, 10.0, Stroke::new(1.0_f32, p.border));
    ui.painter().text(
        badge_c,
        Align2::CENTER_CENTER,
        num,
        font_mono(11.0),
        p.muted,
    );

    let tx = rect.min.x + 34.0;
    ui.painter().text(
        Pos2::new(tx, rect.min.y + 10.0),
        Align2::LEFT_CENTER,
        title,
        font_medium(13.5),
        p.ink,
    );
    ui.painter().text(
        Pos2::new(tx, rect.min.y + 29.0),
        Align2::LEFT_CENTER,
        body,
        font_regular(12.0),
        p.subtle,
    );
}

fn draw_notice_banner(ui: &mut egui::Ui, w: f32, notice: &ActionNotice, p: &Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(8), p.chip);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, if notice.ok { p.border } else { p.strong_border }),
        StrokeKind::Inside,
    );
    let dot_c = Pos2::new(rect.min.x + 14.0, rect.center().y);
    if notice.ok {
        ui.painter().circle_filled(dot_c, 2.8, p.ink);
    } else {
        ui.painter()
            .circle_stroke(dot_c, 2.8, Stroke::new(1.2_f32, p.ink));
    }
    ui.painter().text(
        Pos2::new(rect.min.x + 26.0, rect.center().y),
        Align2::LEFT_CENTER,
        &notice.text,
        font_regular(12.0),
        p.ink,
    );
}

fn draw_status_pill(
    painter: &egui::Painter,
    rect: Rect,
    connected: bool,
    label: &str,
    p: &Palette,
    font_size: f32,
) {
    painter.rect_filled(rect, CornerRadius::same(13), p.chip);
    painter.rect_stroke(
        rect,
        CornerRadius::same(13),
        Stroke::new(1.0_f32, p.border),
        StrokeKind::Inside,
    );
    let dot_c = Pos2::new(rect.min.x + 12.0, rect.center().y);
    if connected {
        painter.circle_filled(dot_c, 3.0, p.ink);
    } else {
        painter.circle_stroke(dot_c, 3.0, Stroke::new(1.4_f32, p.ink));
    }
    painter.text(
        Pos2::new(rect.min.x + 21.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font_medium(font_size),
        p.ink,
    );
}

fn draw_action_icon(painter: &egui::Painter, icon: ActionIcon, c: Pos2, color: Color32) {
    match icon {
        ActionIcon::Restart => draw_restart_icon(painter, c, color, 1.0),
        ActionIcon::Repair => draw_wrench_icon(painter, c, color),
        ActionIcon::Update => draw_download_icon(painter, c, color),
    }
}

fn draw_mini_mark(painter: &egui::Painter, center: Pos2, scale: f32, color: Color32) {
    let r = 6.2 * scale;
    let dx = 4.6 * scale;
    painter.circle_stroke(
        Pos2::new(center.x - dx, center.y),
        r,
        Stroke::new(1.4 * scale, color),
    );
    painter.circle_stroke(
        Pos2::new(center.x + dx, center.y),
        r,
        Stroke::new(1.4 * scale, color),
    );
    painter.line_segment(
        [
            Pos2::new(center.x - dx, center.y),
            Pos2::new(center.x + dx, center.y),
        ],
        Stroke::new(1.2 * scale, color),
    );
    painter.circle_filled(center, 1.8 * scale, color);
}

fn draw_restart_icon(painter: &egui::Painter, c: Pos2, color: Color32, scale: f32) {
    let r = 6.0 * scale;
    let mut pts = Vec::with_capacity(18);
    let start = -std::f32::consts::FRAC_PI_4;
    let sweep = std::f32::consts::PI * 1.65;
    for i in 0..=16 {
        let t = i as f32 / 16.0;
        let a = start + t * sweep;
        pts.push(Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r));
    }
    painter.add(Shape::line(pts, Stroke::new(1.35 * scale, color)));
    // Tiny arrow head near start
    let tip = Pos2::new(c.x + start.cos() * r, c.y + start.sin() * r);
    painter.add(Shape::line(
        vec![
            Pos2::new(tip.x - 3.6 * scale, tip.y - 0.5 * scale),
            tip,
            Pos2::new(tip.x + 0.5 * scale, tip.y - 3.8 * scale),
        ],
        Stroke::new(1.35 * scale, color),
    ));
}

fn draw_wrench_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    painter.line_segment(
        [Pos2::new(c.x - 5.2, c.y + 5.2), Pos2::new(c.x + 2.2, c.y - 2.2)],
        Stroke::new(1.5_f32, color),
    );
    painter.circle_stroke(Pos2::new(c.x + 3.4, c.y - 3.4), 3.1, Stroke::new(1.35_f32, color));
}

fn draw_download_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    painter.line_segment(
        [Pos2::new(c.x, c.y - 5.8), Pos2::new(c.x, c.y + 2.5)],
        Stroke::new(1.4_f32, color),
    );
    painter.add(Shape::line(
        vec![
            Pos2::new(c.x - 3.5, c.y - 0.8),
            Pos2::new(c.x, c.y + 2.8),
            Pos2::new(c.x + 3.5, c.y - 0.8),
        ],
        Stroke::new(1.4_f32, color),
    ));
    painter.line_segment(
        [Pos2::new(c.x - 5.5, c.y + 5.6), Pos2::new(c.x + 5.5, c.y + 5.6)],
        Stroke::new(1.4_f32, color),
    );
}

fn draw_chevron_right(painter: &egui::Painter, c: Pos2, color: Color32) {
    painter.add(Shape::line(
        vec![
            Pos2::new(c.x - 2.4, c.y - 4.2),
            Pos2::new(c.x + 2.0, c.y),
            Pos2::new(c.x - 2.4, c.y + 4.2),
        ],
        Stroke::new(1.35_f32, color),
    ));
}

fn draw_back_arrow(painter: &egui::Painter, c: Pos2, color: Color32) {
    painter.line_segment(
        [Pos2::new(c.x - 5.0, c.y), Pos2::new(c.x + 5.0, c.y)],
        Stroke::new(1.4_f32, color),
    );
    painter.add(Shape::line(
        vec![
            Pos2::new(c.x - 1.2, c.y - 4.0),
            Pos2::new(c.x - 5.2, c.y),
            Pos2::new(c.x - 1.2, c.y + 4.0),
        ],
        Stroke::new(1.4_f32, color),
    ));
}

fn draw_mini_stack_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let bars = [(14.0, 4.5), (10.5, 0.0), (7.5, -4.5)];
    for (bw, dy) in bars {
        let r = Rect::from_center_size(Pos2::new(c.x, c.y + dy), Vec2::new(bw, 3.0));
        painter.rect_filled(r, CornerRadius::same(1), color);
    }
}

fn draw_play_triangle(painter: &egui::Painter, c: Pos2, color: Color32) {
    let pts = vec![
        Pos2::new(c.x - 3.0, c.y - 4.5),
        Pos2::new(c.x + 4.5, c.y),
        Pos2::new(c.x - 3.0, c.y + 4.5),
    ];
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

fn draw_sun_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    painter.circle_stroke(c, 3.2, Stroke::new(1.3_f32, color));
    for i in 0..8 {
        let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
        let dir = Vec2::new(ang.cos(), ang.sin());
        painter.line_segment([c + dir * 5.2, c + dir * 6.8], Stroke::new(1.2_f32, color));
    }
}

fn draw_moon_icon(painter: &egui::Painter, c: Pos2, color: Color32, cutout: Color32) {
    painter.circle_filled(c, 5.2, color);
    painter.circle_filled(Pos2::new(c.x + 2.4, c.y - 2.0), 4.2, cutout);
}

fn truncate_label(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let prefix: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{prefix}…")
    }
}

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    let af = a as f32;
    let bf = b as f32;
    (af + (bf - af) * t.clamp(0.0, 1.0)).round() as u8
}

#[allow(dead_code)]
fn _keep_drop_outcome_used(_: DropOutcome) {}
