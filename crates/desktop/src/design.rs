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
pub fn spark(ui: &Ui, r: Rect, data: &[(i64, Option<f32>)], max: f32, color: Color32) {
    let (Some(a), Some(b)) = (data.first(), data.last()) else {
        return;
    };
    let span = (b.0 - a.0).max(1) as f32;
    let gap = if data.len() > 1 && data[1].0 - a.0 > 30000 {
        95000
    } else {
        6500
    };
    let mut prev = None;
    for &(t, v) in data {
        let Some(v) = v else {
            prev = None;
            continue;
        };
        let pt = pos2(
            r.left() + r.width() * (t - a.0) as f32 / span,
            r.bottom() - r.height() * (v / max.max(0.001)).clamp(0., 1.),
        );
        if let Some((old, stamp)) = prev
            && t - stamp <= gap
        {
            let fill = color.gamma_multiply(if ui.visuals().dark_mode { 0.10 } else { 0.07 });
            ui.painter().add(Shape::convex_polygon(
                vec![old, pt, pos2(pt.x, r.bottom()), pos2(old.x, r.bottom())],
                fill,
                Stroke::NONE,
            ));
            ui.painter()
                .line_segment([old, pt], Stroke::new(1.55_f32, color));
        }
        prev = Some((pt, t))
    }
    if let Some((p, _)) = prev {
        ui.painter().circle_filled(p, 2.6, color);
    }
}
pub fn chart(
    ui: &mut Ui,
    data: &[(i64, Option<f32>)],
    metric: usize,
    height: f32,
    cursor: Option<i64>,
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
    spark(ui, r, data, max, fg(ui));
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
