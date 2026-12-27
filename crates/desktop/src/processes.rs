use super::*;
use std::collections::HashMap;
type Identity = velltick_engine::Key;
const COL: [&str; 7] = [
    "Process",
    "PID",
    "CPU",
    "Memory",
    "GPU",
    "I/O per s",
    "Status",
];
fn field(p: &Process, i: usize) -> String {
    match i {
        0 => p.name.to_string(),
        1 => p.id.0.to_string(),
        2 => value(0, p.cpu),
        3 => bytes(p.ram),
        4 => value(2, p.gpu),
        5 => p.io().map_or("Unavailable".into(), bytes),
        _ => if p.hung {
            "Hung"
        } else if p.window {
            "Window"
        } else {
            "Background"
        }
        .into(),
    }
}
fn ordering(a: &Process, b: &Process, i: usize) -> std::cmp::Ordering {
    match i {
        0 => a.name.cmp(&b.name),
        1 => a.id.cmp(&b.id),
        2 => a
            .cpu
            .partial_cmp(&b.cpu)
            .unwrap_or(std::cmp::Ordering::Equal),
        3 => a.ram.cmp(&b.ram),
        4 => a
            .gpu
            .partial_cmp(&b.gpu)
            .unwrap_or(std::cmp::Ordering::Equal),
        5 => a.io().cmp(&b.io()),
        _ => a.window.cmp(&b.window),
    }
}
fn flatten<'a>(
    rows: Vec<&'a Process>,
    closed: &HashSet<Identity>,
) -> Vec<(&'a Process, usize, bool)> {
    let mut map: HashMap<u32, Vec<&Process>> = HashMap::new();
    let ids: HashSet<_> = rows.iter().map(|p| p.id.0).collect();
    for p in &rows {
        map.entry(p.parent).or_default().push(*p)
    }
    let mut out = vec![];
    let mut seen = HashSet::new();
    let mut stack: Vec<_> = rows
        .iter()
        .filter(|p| !ids.contains(&p.parent))
        .rev()
        .map(|p| (*p, 0, false))
        .collect();
    while let Some((p, level, hide)) = stack.pop() {
        if !seen.insert(p.id) {
            continue;
        }
        let kids = map.get(&p.id.0);
        if !hide {
            out.push((p, level, kids.is_some()))
        }
        if let Some(kids) = kids {
            for c in kids.iter().rev() {
                stack.push((*c, level + 1, hide || closed.contains(&p.id)))
            }
        }
    }
    for p in rows {
        if !seen.contains(&p.id) {
            out.push((p, 0, false))
        }
    }
    out
}
fn csv(rows: &[&Process]) -> String {
    let mut text = format!("{}\\r\\n", COL.join(","));
    for p in rows {
        let mut v = vec![];
        for i in 0..COL.len() {
            let mut x = field(p, i).replace('"', "\"\"");
            if x.trim_start().starts_with(['=', '+', '-', '@']) {
                x.insert(0, '\'')
            }
            v.push(format!("\"{x}\""))
        }
        text.push_str(&v.join(","));
        text.push_str("\r\n");
    }
    text
}
impl App {
    pub fn processes(&mut self, ui: &mut Ui, s: &Sample, small: bool) {
        let apps = self.prefs.page == 3;
        if !small {
            ui.horizontal_wrapped(|ui| {
                let r = ui.add(
                    TextEdit::singleline(&mut self.search)
                        .desired_width((ui.available_width() * 0.39).min(330.))
                        .hint_text("Search name or PID    Ctrl F"),
                );
                if self.focus_search {
                    r.request_focus();
                    self.focus_search = false
                }
                ui.toggle_value(&mut self.tree, "Tree");
                ui.toggle_value(&mut self.freeze, "Lock order");
                ui.menu_button("Columns", |ui| {
                    for (i, label) in COL.iter().enumerate().skip(1) {
                        ui.checkbox(&mut self.prefs.columns[i], *label);
                    }
                    ui.add(
                        Slider::new(&mut self.prefs.name_width, 120.0..=500.).text("Name width"),
                    );
                    ui.checkbox(&mut self.prefs.compact, "Compact");
                });
                ui.menu_button("Export", |ui| {
                    let rows = s
                        .rows
                        .iter()
                        .filter(|p| {
                            self.multi.contains(&p.id)
                                || self.multi.is_empty() && self.selected == Some(p.id)
                        })
                        .collect::<Vec<_>>();
                    ui.label(hint(format!("{} selected   ·   local only", rows.len())));
                    if !rows.is_empty() {
                        if ui.button("Copy CSV").clicked() {
                            ui.ctx().copy_text(csv(&rows));
                            ui.close()
                        }
                        if ui.button("Save CSV").clicked() {
                            self.result(ui.ctx(), save("selected.csv", csv(&rows).as_bytes()));
                            ui.close()
                        }
                        if ui.button("Save JSON").clicked() {
                            self.result(
                                ui.ctx(),
                                serde_json::to_vec_pretty(&rows)
                                    .map_err(std::io::Error::other)
                                    .and_then(|d| save("selected.json", &d)),
                            );
                            ui.close()
                        }
                    }
                });
            });
            if self.multi.len() >= 2 {
                ScrollArea::horizontal().max_height(100.).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for p in s.rows.iter().filter(|p| self.multi.contains(&p.id)) {
                            ui.vertical(|ui| {
                                ui.set_width(166.);
                                ui.add(Label::new(title(&p.name)).truncate());
                                ui.label(num(format!("{}  /  {}", value(0, p.cpu), bytes(p.ram))));
                                let (r, _) =
                                    ui.allocate_exact_size(vec2(155., 28.), Sense::hover());
                                self.process_spark(ui, r, p.id, false);
                            });
                        }
                        if ui.button("Clear comparison").clicked() {
                            self.multi.clear()
                        }
                    });
                });
            }
        }
        let q = self.search.to_lowercase();
        let mut rows: Vec<_> = s
            .rows
            .iter()
            .filter(|p| {
                small
                    || ((!apps || p.window)
                        && (q.is_empty()
                            || p.name.to_lowercase().contains(&q)
                            || p.id.0.to_string().contains(&q)))
            })
            .collect();
        let lock = !small
            && (self.freeze
                || ui.rect_contains_pointer(ui.available_rect_before_wrap())
                    && ui.input(|i| i.pointer.any_down() || i.smooth_scroll_delta.y != 0.));
        let ranks: HashMap<_, _> = if lock {
            self.order
                .iter()
                .enumerate()
                .map(|(i, k)| (*k, i))
                .collect()
        } else {
            HashMap::new()
        };
        let favorites = self.prefs.favorites.clone();
        let pinned = |p: &Process| favorites.iter().any(|n| n == p.name.as_ref());
        rows.sort_by(|a, b| {
            if !ranks.is_empty() {
                return ranks
                    .get(&a.id)
                    .unwrap_or(&usize::MAX)
                    .cmp(ranks.get(&b.id).unwrap_or(&usize::MAX));
            }
            if !small {
                let pins = pinned(b).cmp(&pinned(a));
                if !pins.is_eq() {
                    return pins;
                }
            }
            for &(i, desc) in &self.sort {
                let o = ordering(a, b, i);
                if !o.is_eq() {
                    return if desc { o.reverse() } else { o };
                }
            }
            a.id.cmp(&b.id)
        });
        if !small {
            self.order = rows.iter().map(|p| p.id).collect()
        }
        let rows = if self.tree && !small {
            flatten(rows, &self.folded)
        } else {
            rows.into_iter().map(|p| (p, 0, false)).collect()
        };
        let width = ui.available_width() - 12.;
        let mut active = vec![];
        let mut used = 0.;
        for (i, w) in [
            (2, 95.),
            (3, 106.),
            (1, 68.),
            (4, 95.),
            (5, 105.),
            (6, 105.),
        ] {
            if self.prefs.columns[i] && width - used - w >= self.prefs.name_width.min(width * 0.36)
            {
                active.push((i, w));
                used += w
            }
        }
        active.sort_by_key(|v| v.0);
        active.insert(0, (0, width - used));
        let header = ui.allocate_exact_size(vec2(width, 25.), Sense::hover()).0;
        let mut x = header.left();
        for &(i, w) in &active {
            let r = Rect::from_min_size(pos2(x, header.top()), vec2(w, 25.));
            let button = ui.interact(r, Id::new(("col", i)), Sense::click());
            let arrow = self
                .sort
                .iter()
                .find(|k| k.0 == i)
                .map_or("", |k| if k.1 { " ↓" } else { " ↑" });
            let (pos, align) = if i == 0 {
                (r.left_center() + vec2(5., 0.), Align2::LEFT_CENTER)
            } else {
                (r.right_center() - vec2(5., 0.), Align2::RIGHT_CENTER)
            };
            ui.painter().text(
                pos,
                align,
                format!("{}{arrow}", COL[i]),
                FontId::proportional(12.5),
                if button.hovered() { fg(ui) } else { dim(ui) },
            );
            if button
                .on_hover_text("Sort   /   Shift-click to add a column")
                .clicked()
            {
                let desc = self.sort.iter().find(|k| k.0 == i).map_or(i != 0, |k| !k.1);
                if !ui.input(|j| j.modifiers.shift) {
                    self.sort.clear()
                }
                self.sort.retain(|k| k.0 != i);
                self.sort.push((i, desc));
                self.order.clear();
            }
            x += w
        }
        ui.painter().hline(
            header.x_range(),
            header.bottom() + 2.,
            Stroke::new(1_f32, line(ui)),
        );
        if rows.is_empty() {
            ui.label("No matching processes");
            return;
        }
        let height = if self.prefs.compact { 25. } else { 34. };
        ui.spacing_mut().item_spacing.y = 0.;
        ScrollArea::vertical()
            .id_salt(("table", self.prefs.page))
            .auto_shrink([false, false])
            .show_rows(ui, height, rows.len(), |ui, range| {
                for i in range {
                    let (p, level, kids) = rows[i];
                    let (r, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
                    let response = ui.interact(r, Id::new(("row", p.id)), Sense::click());
                    let selected = self.selected == Some(p.id) || self.multi.contains(&p.id);
                    response.widget_info(|| {
                        WidgetInfo::selected(
                            WidgetType::SelectableLabel,
                            true,
                            selected,
                            p.name.as_ref(),
                        )
                    });
                    if selected || response.hovered() || response.has_focus() {
                        ui.painter().rect_filled(
                            r,
                            4,
                            if selected {
                                accent(ui)
                            } else {
                                ui.visuals().widgets.hovered.bg_fill
                            },
                        );
                    }
                    let mut x = r.left();
                    let mut origin = Rect::NOTHING;
                    for &(j, w) in &active {
                        let cell = Rect::from_min_size(pos2(x, r.top()), vec2(w, height));
                        let painter = ui.painter().with_clip_rect(cell.intersect(ui.clip_rect()));
                        let mut text = field(p, j);
                        if j == 0 {
                            let left = x + 6. + (level.min(4) as f32) * 12.;
                            if kids {
                                painter.text(
                                    pos2(left, r.center().y),
                                    Align2::LEFT_CENTER,
                                    if self.folded.contains(&p.id) {
                                        "›"
                                    } else {
                                        "⌄"
                                    },
                                    FontId::proportional(14.),
                                    dim(ui),
                                );
                            }
                            origin = Rect::from_center_size(
                                pos2(
                                    left + if self.tree && !small { 24. } else { 10. },
                                    r.center().y,
                                ),
                                vec2(19., 19.),
                            );
                            self.tools.badge(ui, p, origin);
                            if pinned(p) {
                                text = format!("•  {text}")
                            }
                            let room = cell.right() - origin.right() - 16.;
                            let sparkline = room > 255.;
                            let clip = Rect::from_min_max(
                                pos2(origin.right() + 7., cell.top()),
                                pos2(
                                    cell.right() - if sparkline { 86. } else { 5. },
                                    cell.bottom(),
                                ),
                            );
                            painter.with_clip_rect(clip).text(
                                clip.left_center(),
                                Align2::LEFT_CENTER,
                                text,
                                FontId::proportional(13.5),
                                fg(ui),
                            );
                            if sparkline {
                                self.process_spark(
                                    ui,
                                    Rect::from_center_size(
                                        cell.right_center() - vec2(43., 0.),
                                        vec2(70., 14.),
                                    ),
                                    p.id,
                                    false,
                                );
                            }
                        } else {
                            if let Some(v) = match j {
                                2 => p.cpu,
                                3 => Some(p.ram as f32 / s.total.max(1) as f32 * 100.),
                                4 => p.gpu,
                                _ => None,
                            } && v > 0.5
                            {
                                let mut meter = cell.shrink2(vec2(3., 5.));
                                meter.min.x = meter.max.x - meter.width() * v.min(100.) / 100.;
                                painter.rect_filled(meter, 1, fg(ui).gamma_multiply(0.10));
                            }
                            let muted = j == 1 || j == 6 || text == "Unavailable";
                            if text == "Unavailable" && w < 100. {
                                text = "—".into()
                            }
                            painter.text(
                                cell.right_center() - vec2(5., 0.),
                                Align2::RIGHT_CENTER,
                                text,
                                if j == 6 {
                                    FontId::proportional(12.)
                                } else {
                                    FontId::monospace(12.5)
                                },
                                if p.hung && j == 6 {
                                    BAD
                                } else if muted {
                                    dim(ui)
                                } else {
                                    fg(ui)
                                },
                            );
                        }
                        x += w
                    }
                    if response.clicked() {
                        if kids
                            && response
                                .interact_pointer_pos()
                                .is_some_and(|pt| pt.x < origin.left())
                        {
                            if !self.folded.remove(&p.id) {
                                self.folded.insert(p.id);
                            }
                        } else if ui.input(|j| j.modifiers.ctrl) {
                            if !self.multi.remove(&p.id) {
                                self.multi.insert(p.id);
                            }
                        } else {
                            self.multi.clear();
                            self.inspect(p, Some(origin));
                        }
                    }
                    response.context_menu(|ui| {
                        if ui.button("Inspect").clicked() {
                            self.inspect(p, Some(origin));
                            ui.close()
                        }
                        if ui.button("Pin / unpin by name").clicked() {
                            let name = p.name.to_string();
                            if self.prefs.favorites.contains(&name) {
                                self.prefs.favorites.retain(|n| n != &name)
                            } else {
                                self.prefs.favorites.push(name)
                            }
                            ui.close()
                        }
                        if ui.button("Copy row").clicked() {
                            ui.ctx().copy_text(csv(&[p]));
                            ui.close()
                        }
                    });
                }
            });
    }
    fn process_spark(&self, ui: &Ui, r: Rect, k: Identity, ram: bool) {
        let mut data = self
            .frames
            .iter()
            .rev()
            .take(60)
            .map(|s| {
                (
                    s.at,
                    s.rows
                        .binary_search_by_key(&k, |p| p.id)
                        .ok()
                        .and_then(|i| {
                            if ram {
                                Some(s.rows[i].ram as f32)
                            } else {
                                s.rows[i].cpu
                            }
                        }),
                )
            })
            .collect::<Vec<_>>();
        data.reverse();
        let max = data
            .iter()
            .filter_map(|p| p.1)
            .fold(if ram { 1. } else { 5. }, f32::max);
        spark(ui, r, &data, max, dim(ui))
    }
    pub fn inspector(&mut self, ctx: &Context, s: &Sample) {
        let Some(k) = self.selected else { return };
        let process = s
            .find(k)
            .or_else(|| self.frames.iter().rev().find_map(|f| f.find(k)))
            .cloned();
        let secs = if self.reduce || self.prefs.reduced {
            0.
        } else {
            0.24
        };
        SidePanel::right("inspector")
            .default_width(310.)
            .width_range(255.0..=460.)
            .resizable(true)
            .frame(
                egui::Frame::new()
                    .fill(ctx.style().visuals.faint_bg_color)
                    .inner_margin(16),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(hint("PROCESS INSPECTOR"));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("×").clicked() {
                            self.selected = None
                        }
                    });
                });
                let Some(p) = process else {
                    ui.label("Process no longer in history.");
                    return;
                };
                let live = self.paused.is_none() && s.find(k).is_some() && !self.incident;
                ScrollArea::vertical()
                    .id_salt(("inspect", k))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(38., 38.), Sense::hover());
                            let id = Id::new(("move-icon", k));
                            if let Some(origin) = self.inspector_from.take() {
                                ctx.animate_value_with_time(id, 0., 0.);
                                ctx.data_mut(|d| d.insert_temp(id, origin));
                            }
                            let start = ctx.data(|d| d.get_temp::<Rect>(id)).unwrap_or(r);
                            let f = ctx.animate_value_with_time(id, 1., secs);
                            let rect = Rect::from_min_max(
                                start.min.lerp(r.min, f),
                                start.max.lerp(r.max, f),
                            );
                            self.tools.badge_overlay(ui, &p, rect);
                            ui.vertical(|ui| {
                                ui.label(title(&p.name));
                                ui.label(hint(format!(
                                    "PID {}    /    {}",
                                    k.0,
                                    if live { "Running" } else { "Historical" }
                                )));
                            });
                        });
                        rule(ui);
                        let info = knowledge(&p.name);
                        ui.label(info);
                        ui.label(hint(
                            "Name-based explanation. File identity is checked separately.",
                        ));
                        if live && !self.audit.active() {
                            self.metadata.show(ui, &p)
                        }
                        if live && let Some(details) = native::details(k) {
                            ui.label(hint(details));
                        }
                        for (ram, label, v) in [
                            (false, "CPU", value(0, p.cpu)),
                            (true, "Memory", bytes(p.ram)),
                        ] {
                            kv(ui, label, v);
                            let (r, _) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 43.),
                                Sense::hover(),
                            );
                            self.process_spark(ui, r, k, ram);
                        }
                        rule(ui);
                        kv(ui, "GPU", value(2, p.gpu));
                        kv(ui, "I/O per second", field(&p, 5));
                        kv(ui, "CPU time", duration(p.cpu_ms / 1000));
                        kv(ui, "Runtime", duration(p.runtime));
                        kv(
                            ui,
                            "Parent",
                            s.rows
                                .iter()
                                .find(|v| v.id.0 == p.parent)
                                .map_or_else(|| p.parent.to_string(), |v| v.name.to_string()),
                        );
                        for child in s.rows.iter().filter(|v| v.parent == p.id.0) {
                            if ui
                                .selectable_label(
                                    false,
                                    format!("↳  {}   {}", child.name, child.id.0),
                                )
                                .clicked()
                            {
                                self.inspect(child, None)
                            }
                        }
                        if !p.path.is_empty() && !self.audit.active() {
                            rule(ui);
                            ui.label(hint(&p.path));
                            ui.horizontal_wrapped(|ui| {
                                if ui.button("Reveal file").clicked()
                                    && let Err(e) = std::process::Command::new("explorer.exe")
                                        .arg(format!("/select,{}", p.path))
                                        .spawn()
                                {
                                    self.notify(ctx, e)
                                }
                                if ui.button("Properties").clicked() {
                                    crate::shell::properties(&p.path)
                                }
                            });
                        }
                        if live && p.window && k.1 != 0 && k.0 != std::process::id() {
                            rule(ui);
                            ui.horizontal_wrapped(|ui| {
                                for (label, action) in [
                                    ("Lower priority", native::Action::Lower),
                                    ("Normal", native::Action::Normal),
                                    ("End task", native::Action::End),
                                ] {
                                    if ui.button(label).clicked() {
                                        self.confirm = Some((p.clone(), action))
                                    }
                                }
                            });
                        }
                    });
            });
    }
    pub fn confirmation(&mut self, ctx: &Context) {
        if let Some((p, a)) = self.confirm.clone() {
            let r = Modal::new("confirm".into()).show(ctx, |ui| {
                ui.set_width(360.);
                ui.label(title(format!("{a:?} · {} ({})", p.name, p.id.0)));
                ui.label(if matches!(a, native::Action::End) {
                    "Unsaved work will be lost. This cannot be undone."
                } else {
                    "This may change application responsiveness."
                });
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() {
                        self.confirm = None
                    }
                    if primary(ui, "Confirm").clicked() {
                        self.confirm = None;
                        match native::change(p.id, a) {
                            Ok(()) => self.notify(ctx, "Action completed"),
                            Err(e) => self.notify(ctx, e),
                        }
                    }
                });
            });
            if r.should_close() {
                self.confirm = None
            }
        }
    }
}
fn knowledge(name: &str) -> &'static str {
    static DB: std::sync::OnceLock<HashMap<String, String>> = std::sync::OnceLock::new();
    DB.get_or_init(|| {
        serde_json::from_str(include_str!("../../../assets/processes.json"))
            .expect("checked knowledge base")
    })
    .get(&name.to_lowercase())
    .map_or(
        "No reviewed explanation. A filename alone cannot establish safety.",
        String::as_str,
    )
}

#[test]
fn large_nested_tree() {
    let rows = (1..=10000)
        .map(|pid| Process {
            id: (pid, 1),
            parent: pid - 1,
            ..Default::default()
        })
        .collect::<Vec<_>>();
    let v = flatten(rows.iter().collect(), &HashSet::new());
    assert_eq!(v.len(), 10000);
    assert_eq!(v.last().unwrap().1, 9999);
    assert_eq!(
        flatten(rows.iter().collect(), &HashSet::from([(1, 1)])).len(),
        1
    )
}
#[test]
fn csv_escapes_formulas() {
    let row = Process {
        name: "=2+2.exe".into(),
        ..Default::default()
    };
    assert!(csv(&[&row]).contains("'=2+2"))
}
#[test]
fn curated_explanations() {
    assert!(knowledge("EXPLORER.EXE").contains("desktop"));
    assert!(knowledge("unrecognized").contains("cannot establish"))
}
