use bevy_egui::egui;

pub struct ChartSeries<'a> {
    pub samples: &'a [(f32, f32)],
    pub color: egui::Color32,
}

pub fn draw_chart(
    ui: &mut egui::Ui,
    title: &str,
    x_min: f32,
    x_max: f32,
    y_min: f32,
    y_max: f32,
    primary: ChartSeries<'_>,
    comparison: Option<ChartSeries<'_>>,
    drs_windows: Option<&[(f32, f32)]>,
) {
    ui.label(title);
    let desired = egui::vec2(ui.available_width(), 140.0);
    let (rect, _) = ui.allocate_exact_size(desired, egui::Sense::hover());
    let painter = ui.painter_at(rect);

    painter.rect_filled(rect, 2.0, egui::Color32::from_gray(28));

    if let Some(zones) = drs_windows {
        for (start, end) in zones {
            let x0 = remap(*start, x_min, x_max, rect.left(), rect.right());
            let x1 = remap(*end, x_min, x_max, rect.left(), rect.right());
            let drs_rect =
                egui::Rect::from_x_y_ranges(x0.min(x1)..=x0.max(x1), rect.top()..=rect.bottom());
            painter.rect_filled(
                drs_rect,
                0.0,
                egui::Color32::from_rgba_unmultiplied(30, 120, 30, 40),
            );
        }
    }

    draw_series(
        &painter,
        rect,
        primary.samples,
        primary.color,
        x_min,
        x_max,
        y_min,
        y_max,
    );
    if let Some(cmp) = comparison {
        draw_series(
            &painter,
            rect,
            cmp.samples,
            cmp.color,
            x_min,
            x_max,
            y_min,
            y_max,
        );
    }

    painter.rect_stroke(
        rect,
        2.0,
        egui::Stroke::new(1.0, egui::Color32::DARK_GRAY),
        egui::StrokeKind::Outside,
    );
}

fn draw_series(
    painter: &egui::Painter,
    rect: egui::Rect,
    samples: &[(f32, f32)],
    color: egui::Color32,
    x_min: f32,
    x_max: f32,
    y_min: f32,
    y_max: f32,
) {
    if samples.len() < 2 {
        return;
    }

    let mut pts = Vec::with_capacity(samples.len());
    for (x, y) in samples {
        let px = remap(*x, x_min, x_max, rect.left(), rect.right());
        let py = remap(*y, y_min, y_max, rect.bottom(), rect.top());
        pts.push(egui::pos2(px, py));
    }
    painter.add(egui::Shape::line(pts, egui::Stroke::new(1.5, color)));
}

fn remap(v: f32, in_min: f32, in_max: f32, out_min: f32, out_max: f32) -> f32 {
    if (in_max - in_min).abs() <= f32::EPSILON {
        return out_min;
    }
    let t = ((v - in_min) / (in_max - in_min)).clamp(0.0, 1.0);
    out_min + (out_max - out_min) * t
}
