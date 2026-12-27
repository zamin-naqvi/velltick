use super::*;
use std::{collections::HashMap, path::PathBuf};
const LAYOUTS: [&str; 8] = [
    "Standard",
    "Gaming",
    "Development",
    "Video editing",
    "Android",
    "Laptop",
    "Streaming",
    "Minimal",
];
type Icons = Arc<std::sync::Mutex<HashMap<Arc<str>, Option<TextureHandle>>>>;
#[derive(Default)]
pub struct Tools {
    cache: Icons,
    services: Option<Vec<(String, u32, bool)>>,
    entries: Option<Vec<(String, String)>>,
    pending: Option<(String, bool)>,
    undo: Option<(String, bool)>,
    clear: bool,
}
impl Tools {
    fn draw(&self, ui: &Ui, p: &Process, r: Rect, overlay: bool) {
        let paint = if overlay {
            ui.ctx()
                .layer_painter(LayerId::new(Order::Foreground, Id::new("moving icon")))
        } else {
            ui.painter().clone()
        };
        let mut cache = self.cache.lock().unwrap();
        if !p.path.is_empty() && !cache.contains_key(&p.path) && cache.len() < 384 {
            cache.insert(p.path.clone(), None);
            let path = p.path.clone();
            let handle = self.cache.clone();
            let ctx = ui.ctx().clone();
            std::thread::spawn(move || {
                if let Some(image) = shell::image(&path) {
                    let icon = ctx.load_texture("process", image, TextureOptions::LINEAR);
                    handle.lock().unwrap().insert(path, Some(icon));
                    ctx.request_repaint();
                }
            });
        }
        if let Some(Some(image)) = cache.get(&p.path) {
            paint.image(
                image.id(),
                r,
                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                Color32::WHITE,
            );
        } else {
            paint.rect_filled(r, 4, accent(ui));
            paint.text(
                r.center(),
                Align2::CENTER_CENTER,
                p.name.chars().next().unwrap_or('?').to_ascii_uppercase(),
                FontId::monospace(r.height() * 0.61),
                dim(ui),
            );
        }
    }
    pub fn badge(&self, ui: &Ui, p: &Process, r: Rect) {
        self.draw(ui, p, r, false)
    }
    pub fn badge_overlay(&self, ui: &Ui, p: &Process, r: Rect) {
        self.draw(ui, p, r, true)
    }
}
fn startup_dir(disabled: bool) -> PathBuf {
    if disabled {
        destination().join("Disabled")
    } else {
        PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default())
            .join(r"Microsoft\Windows\Start Menu\Programs\Startup")
    }
}
fn list_entries() -> Vec<(String, String)> {
    let mut entries = shell::registry();
    for off in [true, false] {
        if let Ok(files) = std::fs::read_dir(startup_dir(off)) {
            for f in files.flatten() {
                if f.path()
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("lnk"))
                    && f.file_type().is_ok_and(|t| t.is_file())
                    && let Some(name) = f.file_name().to_str()
                {
                    entries.push((
                        name.to_string(),
                        if off { "Disabled" } else { "Startup folder" }.into(),
                    ))
                }
            }
        }
    }
    entries.sort();
    entries
}
fn move_entry(name: &str, disable: bool) -> std::io::Result<()> {
    relocate(name, startup_dir(!disable), startup_dir(disable))
}
fn relocate(name: &str, from: PathBuf, to: PathBuf) -> std::io::Result<()> {
    let src = from.join(name);
    let dest = to.join(name);
    if src.file_name().and_then(|f| f.to_str()) != Some(name)
        || !name.to_lowercase().ends_with(".lnk")
        || [
            "security",
            "defender",
            "antivirus",
            "endpoint",
            "antimalware",
        ]
        .iter()
        .any(|n| name.to_lowercase().contains(n))
        || !src.symlink_metadata()?.file_type().is_file()
    {
        return Err(std::io::Error::other("Protected or invalid entry"));
    }
    std::fs::create_dir_all(&to)?;
    // SAFETY: MoveFileW never replaces an existing destination. Both paths are fixed folder children.
    let ok = unsafe {
        windows_sys::Win32::Storage::FileSystem::MoveFileW(
            native::wide(&src.to_string_lossy()).as_ptr(),
            native::wide(&dest.to_string_lossy()).as_ptr(),
        )
    };
    if ok == 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}
impl App {
    pub fn utilities(&mut self, ui: &mut Ui, s: &Sample) {
        let page = self.prefs.page;
        if matches!(page, 11 | 13) && self.paused.is_some() {
            ui.label(
                hint("This inventory shows the current system, even when the timeline is paused.")
                    .color(WARN),
            );
        }
        ScrollArea::vertical().id_salt(("tools",page)).show(ui,|ui| match page{
8..=10=>{let m=match page{8=>4,9=>3,_=>6};ui.horizontal(|ui|{ui.label(title(METRICS[m]));ui.label(num(value(m,s.metric(m))).size(24.));});
if m==6&&s.charge.is_none(){ui.label("No battery reading available.");return}
if let Some(t)=chart(ui,&self.series(m),m,210.,None){self.rewind(t)}
rule(ui);self.summary(ui,s,m);if m==4{ui.label(hint("Interface totals can include virtual adapters and VPN traffic."));}},
11=>self.startup(ui),13=>self.services(ui),
12=>{ui.label(title(&s.machine));rule(ui);kv(ui,"Logical processors",s.cores.len());kv(ui,"Windowed processes",s.rows.iter().filter(|p|p.window).count());kv(ui,"Uptime",duration(s.uptime));kv(ui,"CPU temperature","Unavailable");self.summary(ui,s,1);rule(ui);self.summary(ui,s,3);
if ui.button("Export local system report").clicked(){let report=format!("{}\\n{} processes · {} threads\\nCPU {}   /   memory {} of {}   /   GPU {}",s.machine,s.rows.len(),s.threads,value(0,s.cpu),bytes(s.used),bytes(s.total),value(2,s.gpu));self.result(ui.ctx(),save("system.txt",report.as_bytes()))}},
_=>self.settings(ui)});
    }
    fn startup(&mut self, ui: &mut Ui) {
        ui.label(hint("Run keys are listed read-only. Personal startup shortcuts can be moved out of the Startup folder and restored."));
        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.filter);
            if ui.button("Refresh").clicked() {
                self.tools.entries = None
            }
            if self.tools.undo.is_some() && ui.button("Undo").clicked() {
                self.tools.pending = self.tools.undo.clone()
            }
        });
        let entries = self.tools.entries.get_or_insert_with(list_entries);
        for (name, source) in entries
            .iter()
            .filter(|(n, _)| n.to_lowercase().contains(&self.filter.to_lowercase()))
        {
            ui.horizontal(|ui| {
                ui.label(name);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let disable = source == "Startup folder";
                    if (disable || source == "Disabled")
                        && ui
                            .button(if disable { "Disable" } else { "Restore" })
                            .clicked()
                    {
                        self.tools.pending = Some((name.clone(), disable))
                    }
                    ui.label(hint(source));
                });
            });
        }
        if let Some((name, off)) = self.tools.pending.clone() {
            let ask = if off {
                "Move this personal shortcut out of Startup? Its app may no longer start at sign-in. Leave security software enabled."
            } else {
                "Restore this shortcut? Its target can run automatically at sign-in. Only restore shortcuts you trust."
            };
            let r = Modal::new("startup".into()).show(ui.ctx(), |ui| {
                ui.set_width(380.);
                ui.label(title(&name));
                ui.label(ask);
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() {
                        self.tools.pending = None
                    }
                    if primary(ui, "Confirm").clicked() {
                        self.tools.pending = None;
                        match move_entry(&name, off) {
                            Ok(()) => {
                                self.tools.undo = Some((name, !off));
                                self.tools.entries = None
                            }
                            Err(e) => self.notify(ui.ctx(), e),
                        }
                    }
                });
            });
            if r.should_close() {
                self.tools.pending = None
            }
        }
    }
    fn settings(&mut self, ui: &mut Ui) {
        ui.add(
            TextEdit::singleline(&mut self.settings_search)
                .hint_text("Search settings")
                .desired_width(320.),
        );
        let q = self.settings_search.to_lowercase();
        let show = |x: &str| x.contains(&q);
        if show("appearance theme dark light compact reduced motion sidebar dashboard templates") {
            rule(ui);
            ui.label(title("Appearance"));
            ui.horizontal_wrapped(|ui| {
                for (i, t) in ["System", "Dark", "Light"].iter().enumerate() {
                    ui.selectable_value(&mut self.prefs.theme, i, *t);
                }
                ui.checkbox(&mut self.prefs.compact, "Compact rows");
                ui.checkbox(&mut self.prefs.reduced, "Reduce motion");
                ui.checkbox(&mut self.prefs.collapsed, "Collapse sidebar");
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(hint("Overview layout"));
                for (i, t) in LAYOUTS.iter().enumerate() {
                    ui.selectable_value(&mut self.prefs.preset, i, *t);
                }
            });
        }
        if show("sampling retention recording storage history incident privacy shortcut") {
            rule(ui);
            ui.label(title("Recording"));
            ui.horizontal_wrapped(|ui| {
                ui.label("Sample every");
                for ms in [500, 1000, 2000, 5000] {
                    ui.selectable_value(&mut self.prefs.interval, ms, format!("{ms} ms"));
                }
            });
            ui.add(Slider::new(&mut self.prefs.retention, 60..=1800).text("History in seconds"));
            ui.label(hint(
                "Memory limits can shorten the window. Recording continues while viewing history.",
            ));
            ui.checkbox(
                &mut self.prefs.persist,
                "Keep the latest incident locally, including process names and IDs",
            );
            ui.checkbox(
                &mut self.prefs.receipts,
                "Keep closed process receipts in memory",
            );
            ui.horizontal(|ui| {
                ui.label("Capture shortcut    Ctrl + Shift +");
                ComboBox::from_id_salt("shortcut")
                    .selected_text((self.prefs.hotkey as u8 as char).to_string())
                    .show_ui(ui, |ui| {
                        for n in 65..=90 {
                            ui.selectable_value(
                                &mut self.prefs.hotkey,
                                n,
                                (n as u8 as char).to_string(),
                            );
                        }
                    });
            });
            if ui.button("Clear history and saved baseline…").clicked() {
                self.tools.clear = true
            }
            ui.checkbox(
                &mut self.prefs.archive,
                "Keep one system reading per minute for seven days · no names · 355 KiB",
            );
            if self.tools.clear {
                let prompt =
                    "Delete history, the local incident and the baseline? Exports are kept.";
                Modal::new("clear".into()).show(ui.ctx(), |ui| {
                    ui.label(prompt);
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            self.tools.clear = false
                        }
                        if primary(ui, "Delete").clicked() {
                            self.tools.clear = false;
                            {
                                let mut st = self.worker.state.lock().unwrap();
                                st.rec = Recorder::default();
                                st.minutes.clear();
                            }
                            self.frames.clear();
                            self.baseline = None;
                            self.live();
                            for name in ["baseline.json", "incident.json", "minutes.bin"] {
                                if let Err(e) = std::fs::remove_file(destination().join(name))
                                    && e.kind() != std::io::ErrorKind::NotFound
                                {
                                    self.notify(ui.ctx(), e)
                                }
                            }
                        }
                    });
                });
            }
        }
        if show("tray mini monitor alerts thresholds cpu") {
            rule(ui);
            ui.label(title("Mini monitor and alerts"));
            ui.horizontal_wrapped(|ui| {
                for (i, m) in METRICS.iter().enumerate() {
                    ui.checkbox(&mut self.prefs.mini[i], *m);
                }
                if !self.prefs.mini.iter().any(|x| *x) {
                    self.prefs.mini[0] = true
                }
            });
            ui.checkbox(&mut self.prefs.tray, "Minimize to notification area");
            ui.checkbox(
                &mut self.prefs.alert,
                "Alert on sustained CPU use   ·   60 s cooldown",
            );
            ui.horizontal_wrapped(|ui| {
                ui.label("Memory budget");
                ui.add(
                    TextEdit::singleline(&mut self.prefs.budget_name)
                        .hint_text("Executable name, blank to disable")
                        .desired_width(225.),
                );
                ui.add(
                    DragValue::new(&mut self.prefs.budget_mib)
                        .range(1..=1048576)
                        .suffix(" MiB"),
                );
            });
            if self.prefs.alert {
                ui.add(Slider::new(&mut self.prefs.threshold, 20.0..=100.).text("% CPU"));
                ui.add(Slider::new(&mut self.prefs.seconds, 1..=120).text("seconds"));
            }
        }
        if show("files export import restore defaults about keyboard shortcuts") {
            rule(ui);
            ui.label(title("Files and shortcuts"));
            ui.label(hint("Ctrl K   Commands     /     Ctrl F   Find     /     Ctrl P   Pause     /     Ctrl M   Mini     /     Ctrl B   Sidebar"));
            ui.horizontal_wrapped(|ui| {
                if ui.button("Open data folder").clicked() {
                    self.open_files(ui.ctx())
                }
                if ui.button("Export settings").clicked() {
                    self.result(
                        ui.ctx(),
                        serde_json::to_vec_pretty(&self.prefs)
                            .map_err(std::io::Error::other)
                            .and_then(|data| save("layout.json", &data)),
                    )
                }
                if ui.button("Import layout.json").clicked() {
                    if let Some(p) = read_file::<Prefs>("layout.json").filter(Prefs::valid) {
                        self.prefs = p
                    } else {
                        self.notify(ui.ctx(), "Missing or invalid layout.json")
                    }
                }
                if ui.button("Restore defaults").clicked() {
                    self.prefs = Prefs {
                        page: 14,
                        ..Default::default()
                    }
                }
            });
            ui.label(hint("Velltick   /   0.1.0   ·   MIT   ·   Local only"));
        }
    }
}

impl App {
    fn services(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.add(TextEdit::singleline(&mut self.filter).hint_text("Filter services"));
            if ui.button("Refresh").clicked() {
                self.tools.services = None
            }
            ui.label(hint("Live inventory   /   read only"));
        });
        let rows = self.tools.services.get_or_insert_with(shell::services);
        if rows.is_empty() {
            ui.label("Service inventory unavailable.");
        }
        let q = self.filter.to_lowercase();
        for (name, pid, running) in rows
            .iter()
            .filter(|(name, _, _)| name.to_lowercase().contains(&q))
        {
            kv(
                ui,
                name,
                if *running {
                    format!("Running    /    {pid}")
                } else {
                    "Inactive or pending".into()
                },
            )
        }
    }
}

#[test]
fn disposable_startup_undo() {
    let dir = std::env::temp_dir().join(format!("velltick-test-{}-{}", std::process::id(), now()));
    let a = dir.join("start");
    let b = dir.join("off");
    std::fs::create_dir_all(&a).unwrap();
    let name = "workload.lnk";
    std::fs::write(a.join(name), b"test fixture").unwrap();
    relocate(name, a.clone(), b.clone()).unwrap();
    assert!(!a.join(name).exists());
    assert!(relocate("../workload.lnk", b.clone(), a.clone()).is_err());
    relocate(name, b.clone(), a.clone()).unwrap();
    assert_eq!(std::fs::read(a.join(name)).unwrap(), b"test fixture");
    std::fs::remove_file(a.join(name)).unwrap();
    std::fs::remove_dir(a).unwrap();
    std::fs::remove_dir(b).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
