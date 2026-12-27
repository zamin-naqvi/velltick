//! Opt-in capture harness: only the application's rendered frame buffer is read.
use super::*;
use eframe::icon_data::IconDataExt;
#[derive(Default)]
pub struct Session {
    pub mode: String,
    pub mini_root: bool,
    pub request: String,
    step: usize,
    start: Option<f64>,
    last: f64,
}
impl Session {
    pub fn new() -> Self {
        Self {
            mode: std::env::args()
                .find(|s| s == "--audit" || matches!(s.as_str(), "--demo" | "--sizes" | "--bench"))
                .unwrap_or_default(),
            ..Default::default()
        }
    }
    pub fn active(&self) -> bool {
        !self.mode.is_empty()
    }
}
impl App {
    pub fn audit_frame(&mut self, ctx: &Context) {
        let events = ctx.input(|i| i.events.clone());
        for e in events {
            if let Event::Screenshot { image, .. } = e {
                let name = std::mem::take(&mut self.audit.request);
                if name.is_empty() {
                    continue;
                }
                let icon = IconData {
                    width: image.width() as u32,
                    height: image.height() as u32,
                    rgba: image.pixels.iter().flat_map(|p| p.to_array()).collect(),
                };
                if let Ok(bytes) = icon.to_png_bytes() {
                    let r = save(&name, &bytes);
                    if !self.audit.active() {
                        self.result(ctx, r)
                    }
                }
            }
        }
        if !self.audit.active() || self.frames.len() < 4 {
            return;
        }
        let t = ctx.input(|i| i.time);
        let elapsed = t - *self.audit.start.get_or_insert(t);
        if self.audit.mode == "--bench" {
            if elapsed >= 48. {
                ctx.send_viewport_cmd(ViewportCommand::Close)
            }
            return;
        }
        if self.audit.mode == "--sizes" {
            let sizes = [
                (1280., 720., 1.),
                (1366., 768., 1.),
                (1920., 1080., 1.),
                (2560., 1440., 1.5),
                (3840., 2160., 2.),
            ];
            let i = (elapsed / 2.) as usize;
            if i >= sizes.len() {
                ctx.send_viewport_cmd(ViewportCommand::Close);
                return;
            }
            if self.audit.step != i + 1 {
                self.audit.step = i + 1;
                let (_, _, f) = sizes[i];
                ctx.set_pixels_per_point(f);

                self.go(if i.is_multiple_of(2) { 0 } else { 1 });
            }
            if (0.25..0.55).contains(&(elapsed % 2.)) {
                let (w, h, f) = sizes[i];
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(w / f, h / f)));
            }
            if elapsed % 2. > 1.2 && self.audit.last <= i as f64 {
                self.audit.last = i as f64 + 1.;
                self.audit.request = format!("layout-{i}.png");
            }
            return;
        }
        if self.audit.mode == "--audit" {
            let pages = [0, 2, 1, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 3, 0, 13];
            let i = (elapsed / 1.3) as usize;
            if i >= pages.len() {
                ctx.send_viewport_cmd(ViewportCommand::Close);
                return;
            }
            if i != self.audit.step {
                self.audit.step = i;
                self.live();
                self.go(pages[i]);
                if i == 15 {
                    let shared = self.worker.state.lock().unwrap();
                    let status = format!(
                        "tray={} incident_samples={} capture_done={}",
                        shared.ready,
                        shared.rec.last.as_ref().map_or(0, |c| c.samples.len()),
                        shared.rec.capture.is_none()
                    );
                    drop(shared);
                    let _ = save("audit.txt", status.as_bytes());
                    self.export(ctx)
                }
                if i == 2 || i == 4 {
                    self.selected = self.frames.last().and_then(|s| {
                        s.rows
                            .iter()
                            .find(|p| p.id.0 == std::process::id())
                            .map(|p| p.id)
                    })
                }
                if i == 3 {
                    self.rewind(now() - 2200)
                }
                if i == 4 {
                    self.baseline = self.frames.first().cloned()
                }
                if i == 1 {
                    self.trigger(ctx)
                }
                if i >= 13 {
                    self.prefs.theme = 2
                }
            }
            if elapsed % 1.3 > 0.8 && self.audit.last <= i as f64 {
                self.audit.last = i as f64 + 1.;
                self.audit.request = format!("page-{i}.png");
            }
        } else {
            if elapsed < 12. {
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
                return;
            }
            let t = elapsed - 12.;
            if t >= 15.1 {
                ctx.send_viewport_cmd(ViewportCommand::Close);
                return;
            }
            let scene = (t / 3.) as usize;
            if self.audit.step != scene {
                self.audit.step = scene;
                match scene {
                    1 => self.go(2),
                    2 => {
                        self.go(1);
                        self.search = "velltick".into()
                    }
                    3 => {
                        self.go(4);
                        if let Some(p) = self
                            .frames
                            .iter()
                            .max_by(|a, b| {
                                a.cpu
                                    .partial_cmp(&b.cpu)
                                    .unwrap_or(std::cmp::Ordering::Equal)
                            })
                            .cloned()
                        {
                            self.selected = p.top().map(|v| v.id);
                            self.paused = Some(p)
                        }
                    }
                    4 => {
                        self.live();
                        self.go(0);
                        self.audit.mini_root = true;
                        ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(vec2(230., 100.)));
                        ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(305., 176.)));
                        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(
                            WindowLevel::AlwaysOnTop,
                        ));
                    }
                    _ => {}
                }
            }
            if scene == 2 && t > 6.55 && self.selected.is_none() {
                self.selected = self.frames.last().and_then(|s| {
                    s.rows
                        .iter()
                        .find(|p| p.id.0 == std::process::id())
                        .map(|p| p.id)
                })
            }
            if self.audit.mini_root {
                if t > 12.55 && self.audit.request.is_empty() {
                    self.audit.request = format!("mini-{:05}.png", (t * 1000.) as u32);
                }
                return;
            }
            if t >= self.audit.last && self.audit.request.is_empty() {
                self.audit.last = t + 0.04;
                self.audit.request = format!("demo-{:05}.png", (t * 1000.) as u32);
            }
        }
    }
    pub fn audit_end(&mut self, ctx: &Context) {
        if self.audit.active() && self.audit.mode != "--bench" {
            ctx.request_repaint_after(std::time::Duration::from_millis(30));
            if !self.audit.request.is_empty() {
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(Default::default()))
            }
        }
    }
}
