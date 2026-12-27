use super::*;
impl App {
    pub fn sidebar(&mut self, ctx: &Context) {
        let narrow = self.prefs.collapsed || ctx.screen_rect().width() < 1010.;
        let duration = if self.reduce || self.prefs.reduced {
            0.
        } else {
            0.21
        };
        let width =
            ctx.animate_value_with_time("side".into(), if narrow { 56. } else { 188. }, duration);
        let bg = if self.dark {
            gray(20)
        } else {
            Color32::from_rgb(241, 241, 239)
        };
        SidePanel::left("nav")
            .exact_width(width)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(bg)
                    .inner_margin(Margin::symmetric(9, 12)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(3.);
                    ui.add(Image::new(&self.logo).fit_to_exact_size(vec2(30., 30.)));
                    if width > 155. {
                        ui.label(RichText::new("Velltick").size(19.).strong());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(Button::new(icon('\u{e700}')).frame(false))
                                .on_hover_text("Collapse   Ctrl+B")
                                .clicked()
                            {
                                self.prefs.collapsed = true
                            }
                        });
                    }
                });
                ui.add_space(9.);
                let h = ((ui.available_height() - 115.) / 15.).clamp(29., 36.);
                ui.spacing_mut().item_spacing.y = 2.;
                ScrollArea::vertical().id_salt("nav").show(ui, |ui| {
                    let mut target = None;
                    for (i, (name, glyph)) in PAGES.iter().enumerate() {
                        if [4, 8, 14].contains(&i) {
                            ui.add_space(7.);
                            rule(ui);
                            ui.add_space(6.)
                        }
                        let (r, resp) =
                            ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
                        resp.widget_info(|| {
                            WidgetInfo::selected(
                                WidgetType::SelectableLabel,
                                true,
                                i == self.prefs.page,
                                *name,
                            )
                        });
                        let active = self.prefs.page == i;
                        if active {
                            target = Some(r.center().y)
                        }
                        if active || resp.hovered() || resp.has_focus() {
                            ui.painter().rect_filled(
                                r,
                                5,
                                if active {
                                    accent(ui)
                                } else {
                                    ui.visuals().widgets.hovered.bg_fill
                                },
                            );
                        }
                        let ink = if active || resp.hovered() {
                            fg(ui)
                        } else {
                            dim(ui)
                        };
                        ui.painter().text(
                            pos2(r.left() + 19., r.center().y),
                            Align2::CENTER_CENTER,
                            *glyph,
                            FontId::new(15., FontFamily::Name("symbols".into())),
                            ink,
                        );
                        if width > 152. {
                            ui.painter().text(
                                pos2(r.left() + 38., r.center().y - 1.),
                                Align2::LEFT_CENTER,
                                *name,
                                FontId::proportional(14.),
                                ink,
                            );
                        }
                        if resp.clicked() {
                            self.go(i)
                        }
                        if narrow {
                            resp.on_hover_text(*name);
                        }
                    }
                    if let Some(y) = target {
                        let center = ctx.animate_value_with_time("indicator".into(), y, duration);
                        ui.painter().rect_filled(
                            Rect::from_center_size(
                                pos2(ui.min_rect().left() + 1., center),
                                vec2(2., 16.),
                            ),
                            1,
                            fg(ui),
                        );
                    }
                    if narrow
                        && ui
                            .button(icon('\u{e700}'))
                            .on_hover_text("Expand sidebar   Ctrl+B")
                            .clicked()
                    {
                        self.prefs.collapsed = false
                    }
                });
            });
    }
    pub fn header(&mut self, ctx: &Context, s: &Sample) {
        TopBottomPanel::top("header")
            .exact_height(62.)
            .frame(
                egui::Frame::new()
                    .fill(ctx.style().visuals.panel_fill)
                    .inner_margin(Margin::symmetric(23, 13)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new(PAGES[self.prefs.page].0).size(23.).strong());
                    if self.paused.is_some() {
                        ui.label(num(time(s.at)).color(WARN));
                        if primary(ui, "Return to live").clicked() {
                            self.live()
                        }
                    } else {
                        ui.add_space(3.);
                        ui.label(RichText::new("●").color(GOOD).size(10.));
                        ui.label(hint("Live"));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(t) = self.capturing {
                            ui.label(
                                num(format!(
                                    "Recording  {} s",
                                    ((t + 15000 - now()) / 1000).max(0)
                                ))
                                .color(WARN),
                            );
                        } else if primary(ui, "Capture incident")
                            .on_hover_text(format!(
                                "Save the last 60 seconds and the next 15   ·   Ctrl+Shift+{}",
                                self.prefs.hotkey as u8 as char
                            ))
                            .clicked()
                        {
                            self.trigger(ctx)
                        }
                        if ui
                            .button(icon('\u{e8a7}'))
                            .on_hover_text("Mini monitor   Ctrl+M")
                            .clicked()
                        {
                            self.mini = !self.mini
                        }
                        if self.paused.is_none()
                            && ui
                                .button(icon('\u{e769}'))
                                .on_hover_text("Pause view   Ctrl+P")
                                .clicked()
                        {
                            self.toggle()
                        }
                        if ui.available_width() > 140. && ui.button("Commands    Ctrl K").clicked()
                        {
                            self.palette = true;
                            self.query.clear();
                            self.choice = 0
                        }
                    });
                });
            });
        TopBottomPanel::bottom("status")
            .exact_height(30.)
            .frame(
                egui::Frame::new()
                    .fill(ctx.style().visuals.extreme_bg_color)
                    .inner_margin(Margin::symmetric(19, 3)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(hint(format!(
                        "{} processes     /     {} threads     /     {} handles",
                        s.rows.len(),
                        s.threads,
                        s.handles
                    )));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(num(time(s.at)).weak());
                        if self.paused.is_some() {
                            ui.label(hint("Historical sample").color(WARN));
                        } else if ui.available_width() > 240. {
                            ui.label(hint(format!(
                                "Uptime   {}     /     {} ms",
                                duration(s.uptime),
                                self.prefs.interval
                            )));
                        }
                    });
                });
            });
    }
    pub fn series(&self, metric: usize) -> Vec<(i64, Option<f32>)> {
        let end = self.frames.last().map_or(0, |s| s.at) - self.pan * 1000;
        self.frames
            .iter()
            .filter(|s| {
                self.prefs.page == 4 || (s.at <= end && s.at >= end - self.prefs.range * 1000)
            })
            .map(|s| (s.at, s.metric(metric)))
            .collect()
    }
    pub fn overview(&mut self, ui: &mut Ui, s: &Sample) {
        let detailed = self.prefs.page == 2;
        let m = self.prefs.metric;
        let factor = ui.ctx().animate_bool_with_time(
            "graph".into(),
            detailed,
            if self.reduce || self.prefs.reduced {
                0.
            } else {
                0.28
            },
        );
        let height = (ui.available_height() * (0.32 + factor * 0.17)).clamp(115., 420.);
        let mut metrics = match self.prefs.preset {
            1 => vec![2, 0, 1, 3, 4],
            2 => vec![0, 1, 3, 4, 5],
            3 => vec![2, 1, 3, 0, 5],
            4 => vec![1, 0, 3, 2, 4],
            5 => vec![6, 0, 1, 4, 5],
            6 => vec![5, 2, 0, 4, 1],
            7 => vec![0, 1, 3],
            _ => vec![0, 1, 2, 3, 4, 5],
        };
        if ui.available_width() < 750. {
            metrics.truncate(4)
        }
        let n = metrics.len();
        ui.columns(n, |cols| {
            for (i, &j) in metrics.iter().enumerate() {
                let ui = &mut cols[i];
                let (r, response) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 66.), Sense::click());
                if response.hovered() {
                    ui.painter()
                        .rect_filled(r, 4, ui.visuals().widgets.hovered.bg_fill);
                }
                if m == j {
                    ui.painter()
                        .hline(r.x_range(), r.bottom(), Stroke::new(2_f32, fg(ui)));
                }
                ui.painter().text(
                    r.left_top() + vec2(5., 4.),
                    Align2::LEFT_TOP,
                    METRICS[j],
                    FontId::proportional(13.),
                    dim(ui),
                );
                let v = value(j, s.metric(j));
                let small = v.len() > 8 || j == 4 || j == 5;
                ui.painter().text(
                    r.left_bottom() + vec2(4., -12.),
                    Align2::LEFT_BOTTOM,
                    v,
                    FontId::monospace(if small { 16. } else { 23. }),
                    fg(ui),
                );
                let data = self.series(j);
                let max = if j == 4 || j == 5 {
                    data.iter().filter_map(|x| x.1).fold(1., f32::max)
                } else {
                    100.
                };
                if r.width() > 112. {
                    spark(
                        ui,
                        Rect::from_min_size(r.right_top() + vec2(-50., 6.), vec2(44., 12.)),
                        &data,
                        max,
                        dim(ui),
                    )
                }
                response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, METRICS[j]));
                if response.clicked() {
                    if m == j {
                        self.go(2)
                    }
                    self.prefs.metric = j
                }
            }
        });
        ui.add_space(6.);
        ui.horizontal(|ui| {
            ui.label(title(match m {
                0 => "CPU utilization",
                1 => "Memory in use",
                2 => "Busiest GPU engine",
                3 => "Disk active time",
                4 => "Network download",
                5 => "Network upload",
                _ => "Battery charge",
            }));
            if m == 0 && s.mhz > 0 && ui.available_width() > 405. {
                ui.label(hint(format!(
                    "  {:.2} GHz   /   {} logical",
                    s.mhz as f32 / 1000.,
                    s.cores.len()
                )));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .button(icon(if detailed { '\u{e73f}' } else { '\u{e740}' }))
                    .on_hover_text(if detailed {
                        "Back to overview"
                    } else {
                        "Expand graph"
                    })
                    .clicked()
                {
                    self.go(if detailed { 0 } else { 2 })
                }
                for (t, label) in [(900, "15m"), (300, "5m"), (60, "1m"), (30, "30s")] {
                    if t <= self.prefs.retention {
                        ui.selectable_value(&mut self.prefs.range, t, label);
                    }
                }
            });
        });
        if detailed {
            let stored = self
                .frames
                .first()
                .zip(self.frames.last())
                .map_or(0, |(a, b)| (b.at - a.at) / 1000);
            let max = (stored - self.prefs.range).max(0);
            self.pan = self.pan.clamp(0, max);
            if max > 0 {
                ui.horizontal(|ui| {
                    if ui.button("Earlier").clicked() {
                        self.pan = (self.pan + self.prefs.range / 2).min(max)
                    }
                    if ui.button("Later").clicked() {
                        self.pan = (self.pan - self.prefs.range / 2).max(0)
                    }
                    if ui.button("Latest").clicked() {
                        self.pan = 0
                    }
                    ui.label(hint(format!(
                        "Window ends {} s before latest sample",
                        self.pan
                    )));
                });
            }
        }
        let data = self.series(m);
        if let Some(t) = chart(ui, &data, m, height, self.paused.as_ref().map(|f| f.at)) {
            if detailed { self.rewind(t) } else { self.go(2) }
        }
        rule(ui);
        if !detailed {
            ui.horizontal(|ui| {
                ui.label(title("Top processes"));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("All processes   →").clicked() {
                        self.go(1)
                    }
                });
            });
            self.processes(ui, s, true)
        } else {
            ScrollArea::vertical().id_salt("details").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(hint("Select a point to rewind the workspace."));
                    if ui.button("Export series").clicked() {
                        let data = format!("timestamp_ms,{}\\n", METRICS[m])
                            + &data
                                .iter()
                                .map(|(at, v)| {
                                    format!(
                                        "{at},{}\\n",
                                        v.map_or(String::new(), |x| x.to_string())
                                    )
                                })
                                .collect::<String>();
                        self.result(ui.ctx(), save("series.csv", data.as_bytes()))
                    }
                    if ui.button("Save view").clicked() {
                        self.audit.request = "performance.png".into();
                        ui.ctx()
                            .send_viewport_cmd(ViewportCommand::Screenshot(Default::default()));
                    }
                });
                if m == 0 {
                    ui.label(title("Logical processors"));
                    let count = (ui.available_width() / 162.).floor().max(1.) as usize;
                    for base in (0..s.cores.len()).step_by(count) {
                        ui.columns(count, |cols| {
                            for (j, ui) in cols.iter_mut().enumerate() {
                                let i = base + j;
                                if let Some(v) = s.cores.get(i) {
                                    kv(ui, &format!("CPU {i}"), format!("{v:.1}%"));
                                    let (r, _) = ui.allocate_exact_size(
                                        vec2(ui.available_width(), 40.),
                                        Sense::hover(),
                                    );
                                    let points = self
                                        .frames
                                        .iter()
                                        .filter(|f| {
                                            f.at >= s.at - self.prefs.range * 1000 && f.at <= s.at
                                        })
                                        .map(|f| (f.at, f.cores.get(i).copied()))
                                        .collect::<Vec<_>>();
                                    spark(ui, r, &points, 100., dim(ui));
                                }
                            }
                        })
                    }
                    ui.label(hint(s.machine.as_ref()));
                } else {
                    self.summary(ui, s, m)
                }
            });
        }
    }
    pub fn summary(&self, ui: &mut Ui, s: &Sample, m: usize) {
        let size = |v: Option<u64>| v.map_or("Unavailable".into(), bytes);
        match m {
            1 => {
                for (k, v) in [
                    ("Usable", s.total),
                    ("Available", s.available),
                    ("Committed", s.commit),
                    ("System cache", s.cache),
                    ("Paged pool", s.paged),
                    ("Non-paged pool", s.nonpaged),
                ] {
                    kv(ui, k, bytes(v))
                }
            }
            2 => {
                kv(ui, "Dedicated GPU memory in use", size(s.vram));
                kv(ui, "GPU temperature", "Unavailable")
            }
            3 => {
                kv(ui, "Read / second", size(s.read));
                kv(ui, "Write / second", size(s.write));
                for (d, f, t) in &s.drives {
                    kv(ui, d, format!("{} free of {}", bytes(*f), bytes(*t)))
                }
            }
            4 | 5 => {
                for (name, d, u) in &s.adapters {
                    kv(ui, name, format!("↓ {}/s    ↑ {}/s", bytes(*d), bytes(*u)))
                }
            }
            _ => {
                kv(
                    ui,
                    "AC power",
                    match s.plugged {
                        Some(true) => "Connected",
                        Some(false) => "Disconnected",
                        None => "Unavailable",
                    },
                );
                kv(
                    ui,
                    "Time remaining",
                    s.remaining
                        .map_or("Unavailable".into(), |s| duration(s as u64)),
                )
            }
        }
    }
    pub fn commands(&mut self, ctx: &Context) {
        let mut commands = PAGES.iter().map(|p| p.0).collect::<Vec<_>>();
        commands.extend([
            "Find process",
            "Show CPU performance",
            "Show GPU history",
            "High memory processes",
            "Pause / resume",
            "Switch theme",
            "Compact rows",
            "Mini monitor",
            "Export redacted replay",
            "Capture incident",
        ]);
        let matches = commands
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                let lower = s.to_lowercase();
                let mut chars = lower.chars();
                self.query
                    .to_lowercase()
                    .chars()
                    .all(|q| chars.any(|c| c == q))
            })
            .collect::<Vec<_>>();
        let mut action = None;
        let response = Modal::new("palette".into()).show(ctx, |ui| {
            ui.set_width(420.);
            let edit = ui.add(
                TextEdit::singleline(&mut self.query)
                    .hint_text("Search commands…")
                    .desired_width(f32::INFINITY),
            );
            edit.request_focus();
            if edit.changed() {
                self.choice = 0
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                self.choice += 1
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                self.choice = self.choice.saturating_sub(1)
            }
            self.choice = self.choice.min(matches.len().saturating_sub(1));
            if matches.is_empty() {
                ui.label("No matching commands");
            }
            ScrollArea::vertical().max_height(340.).show(ui, |ui| {
                for (i, (n, name)) in matches.iter().enumerate() {
                    let r = ui.selectable_label(self.choice == i, **name);
                    if self.choice == i {
                        r.scroll_to_me(None)
                    }
                    if r.clicked()
                        || (self.choice == i && ctx.input(|i| i.key_pressed(egui::Key::Enter)))
                    {
                        action = Some(*n)
                    }
                }
            });
        });
        if response.should_close() {
            self.palette = false
        }
        if let Some(n) = action {
            self.palette = false;
            if n < PAGES.len() {
                self.go(n);
                return;
            }
            match n - PAGES.len() {
                0 => {
                    self.go(1);
                    self.focus_search = true
                }
                1 => {
                    self.prefs.metric = 0;
                    self.go(2)
                }
                2 => {
                    self.prefs.metric = 2;
                    self.go(4)
                }
                3 => {
                    self.go(1);
                    self.sort = vec![(3, true)]
                }
                4 => self.toggle(),
                5 => self.prefs.theme = if self.dark { 2 } else { 1 },
                6 => self.prefs.compact = !self.prefs.compact,
                7 => self.mini = !self.mini,
                8 => self.export(ctx),
                _ => self.trigger(ctx),
            }
        }
    }
    pub fn monitor(&mut self, ctx: &Context, _: &Sample) {
        let s = self.worker.state.lock().unwrap().rec.ring.back().cloned();
        let Some(s) = s else { return };
        ctx.show_viewport_immediate(
            ViewportId::from_hash_of("mini"),
            ViewportBuilder::default()
                .with_title("Velltick   /   Mini")
                .with_always_on_top()
                .with_inner_size([305., 210.])
                .with_min_inner_size([230., 100.]),
            |ctx, _| {
                if ctx.input(|i| i.viewport().close_requested()) {
                    self.mini = false
                }
                self.mini_panel(ctx, &s);
            },
        );
    }
    pub fn mini_panel(&self, ctx: &Context, s: &Sample) {
        CentralPanel::default().show(ctx, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                for (i, name) in METRICS.iter().enumerate() {
                    if self.prefs.mini[i] {
                        ui.horizontal(|ui| {
                            ui.add_sized([67., 22.], Label::new(*name));
                            let (r, _) = ui.allocate_exact_size(
                                vec2((ui.available_width() - 115.).max(36.), 23.),
                                Sense::hover(),
                            );
                            let data = self
                                .worker
                                .state
                                .lock()
                                .unwrap()
                                .rec
                                .ring
                                .iter()
                                .rev()
                                .take(60)
                                .map(|f| (f.at, f.metric(i)))
                                .collect::<Vec<_>>();
                            let max = if i == 4 || i == 5 {
                                data.iter().filter_map(|d| d.1).fold(1., f32::max)
                            } else {
                                100.
                            };
                            let data = data.into_iter().rev().collect::<Vec<_>>();
                            spark(ui, r, &data, max, fg(ui));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(num(value(i, s.metric(i))));
                            });
                        });
                    }
                }
            });
        });
    }
}
