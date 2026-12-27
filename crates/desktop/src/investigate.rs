use super::*;
impl App {
    pub fn export(&mut self, ctx: &Context) {
        let inc = Incident {
            trigger: self
                .mark
                .unwrap_or_else(|| self.frames.last().map_or(0, |f| f.at)),
            samples: self.frames.clone(),
        };
        let out = serde_json::to_vec(&inc.redacted())
            .map_err(std::io::Error::other)
            .and_then(|data| save("velltick.replay.json", &data));
        self.result(ctx, out)
    }
    pub fn history(&mut self, ui: &mut Ui, s: &Sample) {
        let last = self.worker.state.lock().unwrap().rec.last.clone();
        ui.horizontal_wrapped(|ui| {
            ui.label(title(if self.incident {
                "Black Box"
            } else {
                "Rolling timeline"
            }));
            if let Some(inc) = last
                && ui
                    .button(format!("Incident   {}", time(inc.trigger)))
                    .clicked()
            {
                self.incident = true;
                self.mark = Some(inc.trigger);
                self.frames = inc.samples;
                self.rewind(inc.trigger)
            }
            if ui.button("Export redacted replay").clicked() {
                self.export(ui.ctx())
            }
            if ui.button("Open files").clicked() {
                self.open_files(ui.ctx())
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (i, m) in METRICS.iter().enumerate() {
                ui.selectable_value(&mut self.prefs.metric, i, *m);
            }
        });
        let m = self.prefs.metric;
        let data = self.series(m);
        if let Some(t) = chart(
            ui,
            &data,
            m,
            (ui.available_height() * 0.35).clamp(118., 255.),
            self.paused.as_ref().map(|p| p.at),
        ) {
            self.rewind(t)
        }
        let mut index = self
            .frames
            .iter()
            .position(|f| f.at == s.at)
            .unwrap_or(self.frames.len().saturating_sub(1));
        if self.frames.len() > 1 {
            ui.horizontal(|ui| {
                ui.label(num(time(s.at)));
                ui.spacing_mut().slider_width = (ui.available_width() - 105.).max(50.);
                if ui
                    .add(Slider::new(&mut index, 0..=self.frames.len() - 1).show_value(false))
                    .changed()
                {
                    self.paused = self.frames.get(index).cloned()
                }
                ui.label(hint(format!("{} samples", self.frames.len())));
            });
        }
        rule(ui);
        ScrollArea::vertical().id_salt("events").show(ui, |ui| {
            if let Some(t) = self.mark {
                ui.columns(3, |cols| {
                    for (ui, (label, a, b)) in cols.iter_mut().zip([
                        ("Before", -60000, -3000),
                        ("At trigger", -3000, 3000),
                        ("After", 3000, 21000),
                    ]) {
                        let values: Vec<_> = self
                            .frames
                            .iter()
                            .filter(|s| (a..b).contains(&(s.at - t)))
                            .filter_map(|s| s.metric(m))
                            .collect();
                        let avg = (!values.is_empty())
                            .then(|| values.iter().sum::<f32>() / values.len() as f32);
                        kv(ui, label, value(m, avg));
                    }
                });
                rule(ui)
            }
            if self.prefs.archive {
                ui.collapsing("Long-term history   /   one reading per minute", |ui| {
                    ui.horizontal(|ui| {
                        for (t, label) in [
                            (3600, "1 hour"),
                            (21600, "6 hours"),
                            (86400, "24 hours"),
                            (604800, "7 days"),
                        ] {
                            ui.selectable_value(&mut self.archive_range, t, label);
                        }
                    });
                    let data = self
                        .worker
                        .state
                        .lock()
                        .unwrap()
                        .minutes
                        .iter()
                        .filter(|p| p.at <= s.at && p.at >= s.at - self.archive_range * 1000)
                        .map(|p| (p.at, p.values[m]))
                        .collect::<Vec<_>>();
                    if data.len() < 2 {
                        ui.label(hint("Waiting for the next minute sample…"));
                    } else {
                        chart_with_gap(ui, &data, m, 155., None, ARCHIVE_GAP_MS);
                        ui.label(hint(format!(
                            "{} local samples · system metrics only",
                            data.len()
                        )));
                    }
                });
                rule(ui);
            }
            let mut jumps = vec![];
            let frames = self.frames.clone();
            let mut marks = spikes(&frames, 0, 80.);
            if marks.is_empty()
                && let Some(peak) = frames.iter().filter(|f| f.cpu.is_some()).max_by(|a, b| {
                    a.cpu
                        .partial_cmp(&b.cpu)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
            {
                marks.push(Spike {
                    peak: peak.clone(),
                    start: peak.at,
                    end: peak.at,
                    metric: 0,
                })
            }
            for x in marks.iter().rev().take(8) {
                let top = x.peak.top();
                let label = top.map_or("No per-process reading".into(), |p| {
                    format!("{} at {}", p.name, value(0, p.cpu))
                });
                let span = if x.end == x.start {
                    "one sample".to_string()
                } else {
                    format!("{:.1} s observed", (x.end - x.start) as f64 / 1000.)
                };
                let text = format!(
                    "{}    CPU peak {}    /    {span}    /    Busiest · {}",
                    time(x.peak.at),
                    value(0, x.peak.cpu),
                    label
                );
                if ui.selectable_label(false, text).clicked() {
                    self.paused = Some(x.peak.clone());
                    self.selected = top.map(|p| p.id)
                }
            }
            rule(ui);
            ui.columns(2, |cols| {
                let left = &mut cols[0];
                left.label(title("At selected time"));
                let mut processes = s.rows.iter().collect::<Vec<_>>();
                processes.sort_by(|a, b| {
                    b.cpu
                        .partial_cmp(&a.cpu)
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
                for p in processes.iter().take(14) {
                    if left
                        .selectable_label(
                            self.selected == Some(p.id),
                            format!("{}     {}     {}", p.name, value(0, p.cpu), bytes(p.ram)),
                        )
                        .clicked()
                    {
                        self.inspect(p, None)
                    }
                }
                let right = &mut cols[1];
                right.label(title("Activity"));
                for pair in frames.windows(2).rev() {
                    let a = &pair[0];
                    let b = &pair[1];
                    let at = time(b.at);
                    if a.foreground != b.foreground
                        && let Some(p) = b.rows.iter().find(|p| p.id.0 == b.foreground)
                    {
                        jumps.push((format!("{at}    Focus    {}", p.name), b.clone(), p.id));
                    }
                    for (x, y, label) in [(a, b, "Exited"), (b, a, "Started")] {
                        for p in &x.rows {
                            if y.rows.binary_search_by_key(&p.id, |p| p.id).is_err() {
                                jumps.push((
                                    format!("{at}    {label}    {}", p.name),
                                    x.clone(),
                                    p.id,
                                ));
                            }
                        }
                    }
                    if jumps.len() > 80 {
                        break;
                    }
                }
                if jumps.is_empty() {
                    right.label(hint("No process changes observed yet."));
                }
                for (text, sample, key) in jumps {
                    if right.selectable_label(false, text).clicked() {
                        self.paused = Some(sample);
                        self.selected = Some(key)
                    }
                }
            });
            if self.prefs.receipts {
                rule(ui);
                ui.label(title("Closed sessions   /   observed interval"));
                let shared = self.worker.state.lock().unwrap();
                for r in &shared.rec.receipts {
                    kv(
                        ui,
                        &r.name,
                        format!(
                            "{} s    peak {}    CPU {}",
                            (r.end - r.first) / 1000,
                            bytes(r.peak),
                            value(0, (r.n > 0).then(|| r.sum / r.n as f32))
                        ),
                    )
                }
            }
        });
    }
    pub fn changes(&mut self, ui: &mut Ui, s: &Tick) {
        ui.horizontal_wrapped(|ui| {
            if primary(
                ui,
                if self.baseline.is_some() {
                    "Replace baseline"
                } else {
                    "Save baseline"
                },
            )
            .clicked()
            {
                self.baseline = Some(s.clone());
                self.result(
                    ui.ctx(),
                    serde_json::to_vec(s)
                        .map_err(std::io::Error::other)
                        .and_then(|d| save("baseline.json", &d)),
                )
            }
            if ui.button("Compare with oldest").clicked() {
                self.baseline = self.frames.first().cloned()
            }
            ui.label(hint(
                "Saved snapshots include process names and IDs, stored locally.",
            ));
        });
        let Some(base) = &self.baseline else {
            ui.add_space(25.);
            ui.label(title("What changed since your last workload?"));
            ui.label("Save a baseline, repeat the workload, then return here. Rewind History to compare a specific moment.");
            return;
        };
        ui.label(title(format!("{}     →     {}", time(base.at), time(s.at))));
        ui.columns(3, |cols| {
            for (i, col) in cols.iter_mut().enumerate() {
                kv(
                    col,
                    METRICS[i],
                    format!("{} → {}", value(i, base.metric(i)), value(i, s.metric(i))),
                )
            }
        });
        rule(ui);
        ui.label(hint("Grouped by executable name     /     instance count, memory change and CPU percentage points"));
        let diff = compare(base, s);
        ScrollArea::vertical().show_rows(ui, 25., diff.len(), |ui, range| {
            for d in &diff[range] {
                ui.horizontal(|ui| {
                    ui.label(&d.name);
                    if d.before == 0 {
                        ui.label(hint("Added").color(GOOD));
                    } else if d.after == 0 {
                        ui.label(hint("Removed"));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_sized(
                            [100., 23.],
                            Label::new(num(d.cpu.map_or("—".into(), |v| format!("{v:+.1} pp")))),
                        );
                        ui.add_sized(
                            [130., 23.],
                            Label::new(
                                num(format!(
                                    "{}{}",
                                    if d.ram < 0 { "−" } else { "+" },
                                    bytes(d.ram.unsigned_abs())
                                ))
                                .color(if d.ram > 134217728 {
                                    WARN
                                } else {
                                    fg(ui)
                                }),
                            ),
                        );
                        ui.label(num(format!("{} → {}", d.before, d.after)));
                    });
                });
            }
        });
    }
    pub fn diagnosis(&mut self, ui: &mut Ui, s: &Sample) {
        ui.label(title("Why is my PC slow?"));
        ui.label(hint(
            "Offline analysis   /   observations through the selected sample",
        ));
        let frames = self
            .frames
            .iter()
            .take_while(|f| f.at <= s.at)
            .cloned()
            .collect::<Vec<_>>();
        let notes = diagnose(&frames);
        ScrollArea::vertical().show(ui,|ui|{
if notes.is_empty(){rule(ui);ui.label(format!("No sustained pressure detected in {} samples. Short events between samples can be missed.",frames.len()));}
for note in notes{rule(ui);ui.label(note);}
rule(ui);ui.label(title("Contributors at this moment"));ui.label(hint("Coincidence does not establish causation. Select a process to investigate."));
let mut rows=s.rows.iter().collect::<Vec<_>>();rows.sort_by_key(|p|std::cmp::Reverse(p.ram));
if let Some(p)=s.top()&&ui.selectable_label(false,format!("Highest CPU    {}    {}",p.name,value(0,p.cpu))).clicked(){self.inspect(p,None)}
for p in rows.iter().take(6){if ui.selectable_label(false,format!("{}    {}",p.name,bytes(p.ram))).clicked(){self.inspect(p,None)}}});
    }
    pub fn groups(&mut self, ui: &mut Ui, s: &Sample) {
        ui.label(title("Workload families"));
        ui.label(hint(
            "Inferred from executable names. Use pulse run to measure an exact process tree.",
        ));
        rule(ui);
        let mut map = std::collections::BTreeMap::new();
        for p in &s.rows {
            map.entry(p.group()).or_insert_with(Vec::new).push(p)
        }
        let mut groups = map.into_iter().collect::<Vec<_>>();
        groups.sort_by_key(|(_, ps)| std::cmp::Reverse(ps.iter().map(|p| p.ram).sum::<u64>()));
        ScrollArea::vertical().show(ui, |ui| {
            for (name, ps) in groups {
                let cpu = ps.iter().filter_map(|p| p.cpu).reduce(|a, b| a + b);
                ui.collapsing(
                    format!(
                        "{}    /    {} processes    /    {}    /    {}",
                        name,
                        ps.len(),
                        value(0, cpu),
                        bytes(ps.iter().map(|p| p.ram).sum())
                    ),
                    |ui| {
                        for p in ps {
                            if ui
                                .selectable_label(
                                    false,
                                    format!("{}    {}    {}", p.id.0, p.name, bytes(p.ram)),
                                )
                                .clicked()
                            {
                                self.inspect(p, None)
                            }
                        }
                    },
                );
            }
        });
    }
    pub fn open_files(&mut self, ctx: &Context) {
        if let Err(e) = std::fs::create_dir_all(destination()).and_then(|_| {
            std::process::Command::new("explorer.exe")
                .arg(destination())
                .spawn()
        }) {
            self.notify(ctx, e)
        }
    }
}
