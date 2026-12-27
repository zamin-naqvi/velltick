use eframe::egui::*;
use velltick_engine::{time, value};
pub const WHITE: Color32 = Color32::from_rgb(242, 242, 240);
pub const INK: Color32 = Color32::from_rgb(23, 23, 23);
pub const WARN: Color32 = Color32::from_rgb(192, 137, 69);
pub const BAD: Color32 = Color32::from_rgb(191, 95, 80);
pub const GOOD: Color32 = Color32::from_rgb(92, 155, 118);
pub fn gray(x: u8) -> Color32 {
    Color32::from_gray(x)
}
pub fn dim(ui: &Ui) -> Color32 {
    ui.visuals().weak_text_color()
}
pub fn fg(ui: &Ui) -> Color32 {
    ui.visuals().text_color()
}
pub fn line(ui: &Ui) -> Color32 {
    ui.visuals().widgets.noninteractive.bg_stroke.color
}
pub fn accent(ui: &Ui) -> Color32 {
    ui.visuals().selection.bg_fill
}
pub fn surface(ui: &Ui) -> Color32 {
    ui.visuals().panel_fill
}
pub fn icon(c: char) -> RichText {
    RichText::new(c).font(FontId::new(15., FontFamily::Name("symbols".into())))
}
pub fn num(t: impl ToString) -> RichText {
    RichText::new(t.to_string()).monospace().size(12.5)
}
pub fn title(t: impl ToString) -> RichText {
    RichText::new(t.to_string()).size(16.).strong()
}
pub fn hint(t: impl ToString) -> RichText {
    RichText::new(t.to_string()).size(12.).weak()
}
pub fn fonts(ctx: &Context) {
    let mut f = FontDefinitions::default();
    for (name, file, family) in [
        ("ui", "segoeui.ttf", FontFamily::Proportional),
        ("numbers", "consola.ttf", FontFamily::Monospace),
        ("symbols", "segmdl2.ttf", FontFamily::Name("symbols".into())),
    ] {
        let dir =
            std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or_default()).join("Fonts");
        let path = if name == "symbols" && dir.join("SegoeIcons.ttf").exists() {
            dir.join("SegoeIcons.ttf")
        } else {
            dir.join(file)
        };
        if let Ok(data) = std::fs::read(path) {
            f.font_data
                .insert(name.into(), FontData::from_owned(data).into());
            f.families.entry(family).or_default().insert(0, name.into())
        } else if name == "symbols" {
            f.families
                .insert(family, f.families[&FontFamily::Proportional].clone());
        }
    }
    ctx.set_fonts(f)
}
pub fn theme(ctx: &Context, dark: bool, reduce: bool) {
    let mut v = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    let (bg, panel, upper, hover, sel, ink, muted, rule) = if dark {
        (
            gray(16),
            gray(24),
            gray(32),
            gray(37),
            gray(48),
            WHITE,
            Color32::from_rgb(165, 165, 161),
            gray(44),
        )
    } else {
        (
            Color32::from_rgb(247, 247, 245),
            Color32::WHITE,
            gray(246),
            Color32::from_rgb(240, 240, 238),
            Color32::from_rgb(230, 230, 227),
            INK,
            Color32::from_rgb(102, 102, 99),
            Color32::from_rgb(227, 227, 223),
        )
    };
    v.panel_fill = panel;
    v.window_fill = panel;
    v.extreme_bg_color = bg;
    v.faint_bg_color = upper;
    v.override_text_color = None;
    v.selection = eframe::egui::style::Selection {
        bg_fill: sel,
        stroke: Stroke::new(1_f32, ink),
    };
    v.hyperlink_color = ink;
    v.warn_fg_color = WARN;
    v.error_fg_color = BAD;
    for (w, fill) in [
        (&mut v.widgets.noninteractive, panel),
        (&mut v.widgets.inactive, upper),
        (&mut v.widgets.hovered, hover),
        (&mut v.widgets.active, sel),
        (&mut v.widgets.open, sel),
    ] {
        w.fg_stroke = Stroke::new(1_f32, ink);
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.bg_stroke = Stroke::NONE;
        w.expansion = 0.;
        w.corner_radius = 4.into()
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, rule);
    v.window_stroke = Stroke::new(1_f32, rule);
    v.window_corner_radius = 6.into();
    v.weak_text_color = Some(muted);
    ctx.style_mut(|s| {
        s.visuals = v;
        s.spacing.item_spacing = vec2(8., 6.);
        s.spacing.button_padding = vec2(10., 5.);
        s.spacing.interact_size.y = 26.;
        s.animation_time = if reduce { 0. } else { 0.12 };
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(14.));
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(13.5));
    });
}
pub fn kv(ui: &mut Ui, k: &str, v: impl ToString) {
    ui.horizontal(|ui| {
        ui.label(hint(k));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(num(v));
        });
    });
}
pub fn primary(ui: &mut Ui, t: &str) -> Response {
    ui.add(Button::new(RichText::new(t).color(surface(ui))).fill(fg(ui)))
}
pub fn rule(ui: &mut Ui) {
    let r = ui.available_rect_before_wrap();
    ui.painter()
        .hline(r.x_range(), r.top() + 2., Stroke::new(1_f32, line(ui)));
    ui.add_space(5.)
}
const LIVE_GAP_MS: i64 = 6_500;
pub const ARCHIVE_GAP_MS: i64 = 95_000;

// A shared tangent at each reading keeps both sides of the join smooth.
// The harmonic mean flattens reversals and limits steep approaches to a plateau.
fn tangent(left: f32, right: f32) -> f32 {
    if left * right <= 0.0 {
        return 0.0;
    }
    let mean = 2.0 * left * right / (left + right);
    let limit = left.abs().min(right.abs()) * 1.1;
    mean.clamp(-limit, limit)
}

fn smooth(points: &[Pos2], scale: f32) -> Vec<Pos2> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let slope = |i: usize| {
        let delta = points[i + 1] - points[i];
        delta.y / delta.x.max(0.0001)
    };
    let mut path = Vec::with_capacity(points.len() * 4);
    path.push(points[0]);
    let mut incoming = slope(0);
    for (i, pair) in points.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let outgoing = if i + 2 < points.len() {
            tangent(slope(i), slope(i + 1))
        } else {
            slope(i)
        };
        // Each control point moves at most 0.45 * 1.1 of the vertical
        // interval, so the cubic cannot overshoot or introduce extra peaks.
        let dx = b.x - a.x;
        let handle = 0.45 * dx;
        let c = a + vec2(handle, handle * incoming);
        let d = b - vec2(handle, handle * outgoing);
        if a.y != b.y && dx * scale > 0.75 {
            let steps = ((dx * scale).sqrt() * 2.5).ceil().clamp(4., 32.) as usize;
            for j in 1..steps {
                let t = j as f32 / steps as f32;
                let u = 1. - t;
                path.push(
                    a + (c - a) * (3. * u * u * t)
                        + (d - a) * (3. * u * t * t)
                        + (b - a) * (t * t * t),
                );
            }
        }
        path.push(b);
        incoming = outgoing;
    }
    path
}

fn paint_run(ui: &Ui, r: Rect, points: &[Pos2], color: Color32) {
    if points.is_empty() {
        return;
    }
    if points.len() == 1 {
        ui.painter().circle_filled(points[0], 1.5, color);
        return;
    }
    let path = smooth(points, ui.ctx().pixels_per_point());
    let fill = color.gamma_multiply(if ui.visuals().dark_mode { 0.10 } else { 0.07 });
    // One triangle strip follows the same contour as the antialiased stroke.
    let mut mesh = Mesh::default();
    mesh.vertices.reserve(path.len() * 2);
    mesh.indices.reserve((path.len() - 1) * 6);
    for &pt in &path {
        let i = mesh.vertices.len() as u32;
        mesh.colored_vertex(pt, fill);
        mesh.colored_vertex(pos2(pt.x, r.bottom()), fill);
        if i >= 2 {
            mesh.add_triangle(i - 2, i - 1, i);
            mesh.add_triangle(i, i - 1, i + 1);
        }
    }
    ui.painter().add(Shape::mesh(mesh));
    ui.painter().add(Shape::line(
        path,
        Stroke::new(if r.height() > 80. { 1.85_f32 } else { 1.45_f32 }, color),
    ));
}

pub fn spark(ui: &Ui, r: Rect, data: &[(i64, Option<f32>)], max: f32, color: Color32) {
    plot(ui, r, data, max, color, LIVE_GAP_MS)
}

fn plot(ui: &Ui, r: Rect, data: &[(i64, Option<f32>)], max: f32, color: Color32, gap: i64) {
    if !ui.is_rect_visible(r) {
        return;
    }
    let (Some(a), Some(b)) = (data.first(), data.last()) else {
        return;
    };
    let span = (b.0 - a.0).max(1) as f32;
    let mut run = Vec::with_capacity(data.len());
    let mut last = None;
    for &(t, v) in data {
        let reading = v.filter(|x| x.is_finite());
        if reading.is_none() || last.is_some_and(|stamp| t <= stamp || t - stamp > gap) {
            paint_run(ui, r, &run, color);
            run.clear();
        }
        if let Some(v) = reading {
            run.push(pos2(
                r.left() + r.width() * (t - a.0) as f32 / span,
                r.bottom() - r.height() * (v / max.max(0.001)).clamp(0., 1.),
            ));
        }
        last = Some(t);
    }
    paint_run(ui, r, &run, color);
    if let Some(&end) = run.last() {
        ui.painter().circle_filled(end, 2.6, color);
    }
}

pub fn chart(
    ui: &mut Ui,
    data: &[(i64, Option<f32>)],
    metric: usize,
    height: f32,
    cursor: Option<i64>,
) -> Option<i64> {
    chart_with_gap(ui, data, metric, height, cursor, LIVE_GAP_MS)
}

pub fn chart_with_gap(
    ui: &mut Ui,
    data: &[(i64, Option<f32>)],
    metric: usize,
    height: f32,
    cursor: Option<i64>,
    gap: i64,
) -> Option<i64> {
    let (outer, resp) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click_and_drag());
    let r = Rect::from_min_max(outer.min + vec2(2., 8.), outer.max - vec2(63., 21.));
    let max = if metric == 4 || metric == 5 {
        data.iter().filter_map(|x| x.1).fold(1., f32::max) * 1.06
    } else {
        100.
    };
    let paint = ui.painter();
    let font = FontId::monospace(11.5);
    for i in 0..=4 {
        let f = i as f32 / 4.;
        let y = r.bottom() - r.height() * f;
        paint.hline(r.x_range(), y, Stroke::new(1_f32, line(ui)));
        let label = if metric == 4 || metric == 5 {
            velltick_engine::bytes((max * f) as u64)
        } else {
            format!("{}%", i * 25)
        };
        paint.text(
            pos2(outer.right(), y),
            Align2::RIGHT_CENTER,
            label,
            font.clone(),
            dim(ui),
        );
    }
    let (Some(a), Some(b)) = (data.first(), data.last()) else {
        return None;
    };
    let span = (b.0 - a.0).max(1);
    let ticks = (r.width() / 135.).clamp(2., 8.) as i64;
    let ticks = ticks.min((span / 1000).max(1));
    for i in 0..=ticks {
        let x = r.left() + r.width() * i as f32 / ticks as f32;
        paint.vline(x, r.y_range(), Stroke::new(0.65_f32, line(ui)));
        paint.text(
            pos2(x, r.bottom() + 6.),
            if i == 0 {
                Align2::LEFT_TOP
            } else if i == ticks {
                Align2::RIGHT_TOP
            } else {
                Align2::CENTER_TOP
            },
            axis(a.0 + span * i / ticks, span),
            font.clone(),
            dim(ui),
        );
    }
    plot(ui, r, data, max, fg(ui), gap);
    if data.iter().all(|x| x.1.is_none()) {
        paint.text(
            r.center(),
            Align2::CENTER_CENTER,
            "Unavailable",
            FontId::proportional(14.),
            dim(ui),
        );
    }
    let hover = resp
        .hover_pos()
        .or_else(|| resp.interact_pointer_pos())
        .map(|p| a.0 + (((p.x - r.left()) / r.width()).clamp(0., 1.) * span as f32) as i64);
    if let Some(x) = hover.or(cursor)
        && let Some(&(t, v)) = data.iter().min_by_key(|p| p.0.abs_diff(x))
    {
        let x = r.left() + r.width() * (t - a.0) as f32 / span as f32;
        paint.vline(x, r.y_range(), Stroke::new(1_f32, dim(ui)));
        let pos = pos2((x + 8.).min(r.right() - 158.), r.top() + 4.);
        paint.rect_filled(Rect::from_min_size(pos, vec2(156., 24.)), 4, accent(ui));
        paint.text(
            pos + vec2(7., 12.),
            Align2::LEFT_CENTER,
            format!("{}    {}", axis(t, span), value(metric, v)),
            font,
            fg(ui),
        );
        if resp.clicked() || resp.dragged() {
            return Some(t);
        }
    }
    None
}

fn axis(t: i64, span: i64) -> String {
    use chrono::TimeZone;
    if span < 86_400_000 {
        return time(t);
    }
    chrono::Local
        .timestamp_millis_opt(t)
        .single()
        .map(|x| x.format("%a %H:%M").to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod curve_tests {
    use super::*;
    #[test]
    fn preserves_samples_and_never_exceeds_local_range() {
        let points = [
            pos2(0., 0.),
            pos2(8., 85.),
            pos2(24., 100.),
            pos2(33., 100.),
            pos2(45., 2.),
            pos2(67., 30.),
        ];
        let path = smooth(&points, 1.5);
        assert!(path.len() > points.len());
        assert!(path.windows(2).all(|p| p[0].x < p[1].x));
        for pair in points.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            assert!(path.contains(&a) && path.contains(&b));
            for p in path.iter().filter(|p| p.x >= a.x && p.x <= b.x) {
                assert!((a.y.min(b.y)..=a.y.max(b.y)).contains(&p.y));
            }
        }
    }
    #[test]
    fn rounds_extrema_and_handles_short_runs() {
        assert_eq!(tangent(3., -12.), 0.);
        assert_eq!(tangent(-5., 2.), 0.);
        assert_eq!(tangent(0., 3.), 0.);
        let data = [pos2(0., 0.), pos2(10., 10.), pos2(20., 0.)];
        for n in 0..3 {
            assert_eq!(smooth(&data[..n], 1.), data[..n]);
        }
        let curve = smooth(&data, 2.);
        let peak = curve.iter().position(|&p| p == data[1]).unwrap();
        assert!(curve[peak - 1].y > curve[peak - 1].x);
        assert!(curve[peak + 1].y > 20. - curve[peak + 1].x);
    }
}
