#![windows_subsystem = "windows"]
mod capture;
mod design;
mod investigate;
mod metadata;
mod processes;
mod runtime;
mod shell;
mod tools;
mod workspace;
use design::*;
use eframe::egui::{self, *};
use runtime::*;
use std::{collections::HashSet, sync::Arc};
use velltick_engine::{Frame as Tick, *};
const PAGES: [(&str, char); 15] = [
    ("Overview", '\u{E80F}'),
    ("Processes", '\u{E8FD}'),
    ("Performance", '\u{E9D9}'),
    ("Applications", '\u{E71D}'),
    ("History", '\u{E81C}'),
    ("What changed", '\u{E8AB}'),
    ("Diagnostics", '\u{E9D5}'),
    ("Developer", '\u{E943}'),
    ("Network", '\u{E701}'),
    ("Storage", '\u{EDA2}'),
    ("Battery", '\u{E850}'),
    ("Startup", '\u{E7E8}'),
    ("System", '\u{E770}'),
    ("Services", '\u{e950}'),
    ("Settings", '\u{E713}'),
];
struct App {
    prefs: Prefs,
    worker: Worker,
    frames: Vec<Tick>,
    paused: Option<Tick>,
    incident: bool,
    baseline: Option<Tick>,
    selected: Option<velltick_engine::Key>,
    multi: HashSet<velltick_engine::Key>,
    sort: Vec<(usize, bool)>,
    order: Vec<velltick_engine::Key>,
    freeze: bool,
    search: String,
    focus_search: bool,
    tree: bool,
    folded: HashSet<velltick_engine::Key>,
    palette: bool,
    query: String,
    choice: usize,
    mini: bool,
    confirm: Option<(Process, native::Action)>,
    message: String,
    until: f64,
    dark: bool,
    reduce: bool,
    capturing: Option<i64>,
    mark: Option<i64>,
    filter: String,
    archive_range: i64,
    pan: i64,
    logo: TextureHandle,
    inspector_from: Option<Rect>,
    audit: capture::Session,
    settings_search: String,
    tools: tools::Tools,
    metadata: metadata::Metadata,
}
fn icon_data() -> IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../../../assets/velltick.png"))
        .expect("embedded icon")
}
impl App {
    fn new(ctx: &Context) -> Self {
        fonts(ctx);
        let audit = capture::Session::new();
        let prefs = if audit.active() {
            Prefs {
                interval: if audit.mode == "--bench" { 1000 } else { 500 },
                ..Default::default()
            }
        } else {
            Prefs::load()
        };
        let logo = ctx.load_texture(
            "mark",
            ColorImage::from_rgba_unmultiplied([256, 256], &icon_data().rgba),
            TextureOptions::LINEAR,
        );
        let worker = Worker::launch(ctx.clone(), prefs.clone());
        Self {
            prefs,
            worker,
            frames: vec![],
            paused: None,
            incident: false,
            baseline: read_file("baseline.json"),
            selected: None,
            multi: HashSet::new(),
            sort: vec![(2, true)],
            order: vec![],
            freeze: false,
            search: String::new(),
            focus_search: false,
            tree: false,
            folded: HashSet::new(),
            palette: false,
            query: String::new(),
            choice: 0,
            mini: false,
            confirm: None,
            message: String::new(),
            until: 0.,
            dark: true,
            reduce: native::reduced(),
            capturing: None,
            mark: None,
            filter: String::new(),
            archive_range: 3600,
            pan: 0,
            logo,
            inspector_from: None,
            audit,
            settings_search: String::new(),
            tools: Default::default(),
            metadata: Default::default(),
        }
    }
    fn notify(&mut self, ctx: &Context, text: impl ToString) {
        self.message = text.to_string();
        self.until = ctx.input(|i| i.time) + 6.;
    }
    fn result(&mut self, ctx: &Context, r: std::io::Result<String>) {
        self.notify(ctx, r.unwrap_or_else(|e| e.to_string()))
    }
    fn go(&mut self, n: usize) {
        self.prefs.page = n;
        self.pan = 0;
        self.selected = None;
        self.filter.clear();
        self.order.clear()
    }
    fn inspect(&mut self, p: &Process, rect: Option<Rect>) {
        self.selected = Some(p.id);
        self.inspector_from = rect;
    }
    fn live(&mut self) {
        self.paused = None;
        self.incident = false;
        self.mark = None;
        self.selected = None
    }
    fn rewind(&mut self, t: i64) {
        self.paused = self.frames.iter().min_by_key(|s| s.at.abs_diff(t)).cloned()
    }
    fn toggle(&mut self) {
        if self.paused.is_some() {
            self.live()
        } else {
            self.paused = self.frames.last().cloned()
        }
    }
    fn trigger(&mut self, ctx: &Context) {
        self.worker.state.lock().unwrap().rec.trigger(now());
        self.notify(ctx, "Recording the next 15 seconds…")
    }
    fn sync(&mut self, ctx: &Context) {
        let mut state = self.worker.state.lock().unwrap();
        state.prefs = self.prefs.clone();
        state.mini = self.mini;
        state.minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        if state.minimized && state.ready && self.prefs.tray {
            ctx.send_viewport_cmd(ViewportCommand::Visible(false))
        }
        if self.paused.is_none()
            && (self.frames.is_empty()
                || self.frames.last().map(|s| s.at) != state.rec.ring.back().map(|s| s.at))
        {
            self.frames = state.rec.ring.iter().cloned().collect();
        }
        self.capturing = state.rec.capture.as_ref().map(|c| c.trigger);
        let message = std::mem::take(&mut state.message);
        let cmd = state.command.take();
        drop(state);
        if !message.is_empty() {
            self.notify(ctx, message)
        }
        if let Some(n) = cmd {
            match n {
                20 => self.mini = !self.mini,
                21 => {
                    self.go(1);
                    self.focus_search = true
                }
                22 => self.trigger(ctx),
                23 => ctx.send_viewport_cmd(ViewportCommand::Close),
                n if n < PAGES.len() => self.go(n),
                _ => {}
            }
        }
    }
    fn keys(&mut self, ctx: &Context) {
        let key = |k| ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, k));
        if key(egui::Key::K) {
            self.palette = !self.palette;
            self.query.clear();
            self.choice = 0
        }
        if key(egui::Key::F) {
            self.go(1);
            self.focus_search = true
        }
        if key(egui::Key::M) {
            self.mini = !self.mini
        }
        if key(egui::Key::P) {
            self.toggle()
        }
        if key(egui::Key::B) {
            self.prefs.collapsed = !self.prefs.collapsed
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.confirm.is_some() {
                self.confirm = None
            } else if self.palette {
                self.palette = false
            } else if let Some(k) = self.selected.take() {
                ctx.memory_mut(|m| m.request_focus(Id::new(("row", k))))
            } else if !self.search.is_empty() {
                self.search.clear()
            } else {
                self.live()
            }
        }
    }
}
impl eframe::App for App {
    fn save(&mut self, _: &mut dyn eframe::Storage) {
        if !self.audit.active() {
            let _ = self.prefs.store();
        }
    }
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.sync(ctx);
        self.keys(ctx);
        self.audit_frame(ctx);
        self.dark = match self.prefs.theme {
            0 => ctx.system_theme() != Some(Theme::Light),
            1 => true,
            _ => false,
        };
        theme(ctx, self.dark, self.reduce || self.prefs.reduced);
        let Some(s) = self.paused.clone().or_else(|| self.frames.last().cloned()) else {
            CentralPanel::default().show(ctx, |ui| {
                ui.centered_and_justified(|ui| {
                    ui.label("Reading Windows counters…");
                });
            });
            return;
        };
        if self.audit.mini_root {
            self.mini_panel(ctx, &s);
            self.audit_end(ctx);
            return;
        }
        self.sidebar(ctx);
        self.header(ctx, &s);
        if self.selected.is_some() {
            self.inspector(ctx, &s)
        }
        CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(ctx.style().visuals.panel_fill)
                    .inner_margin(Margin::symmetric(23, 13)),
            )
            .show(ctx, |ui| match self.prefs.page {
                0 | 2 => self.overview(ui, &s),
                1 | 3 => self.processes(ui, &s, false),
                4 => self.history(ui, &s),
                5 => self.changes(ui, &s),
                6 => self.diagnosis(ui, &s),
                7 => self.groups(ui, &s),
                _ => self.utilities(ui, &s),
            });
        if self.mini {
            self.monitor(ctx, &s)
        }
        if self.palette {
            self.commands(ctx)
        }
        self.confirmation(ctx);
        if ctx.input(|i| i.time) < self.until {
            Area::new("notice".into())
                .anchor(Align2::CENTER_BOTTOM, [0., -25.])
                .order(Order::Tooltip)
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.label(&self.message);
                    });
                });
        }
        self.audit_end(ctx);
    }
}
fn main() -> eframe::Result {
    let audit = std::env::args()
        .any(|a| matches!(a.as_str(), "--audit" | "--demo" | "--bench" | "--sizes"));
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1180., 750.])
            .with_min_inner_size([760., 510.])
            .with_icon(icon_data()),
        persist_window: !audit,
        persistence_path: Some(destination().join(if audit {
            "harness.ron"
        } else {
            "window.ron"
        })),
        ..Default::default()
    };
    eframe::run_native(
        "Velltick",
        options,
        Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx)))),
    )
}
