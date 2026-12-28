use crate::model::{FrameMask, ShapeKind, Stroke};
use std::f32::consts::PI;

/// Emit SVG markup for any `ShapeKind` positioned within `(x, y, w, h)`.
#[allow(clippy::too_many_arguments)]
pub fn shape_svg_markup(
    shape: ShapeKind,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    corner_radius: f32,
    fill_attr: &str,
    stroke: Option<&Stroke>,
) -> String {
    let cx = x + w / 2.0;
    let cy = y + h / 2.0;
    let stroke_attr = stroke
        .map(|s| format!(r#" stroke="{}" stroke-width="{:.2}""#, s.color, s.width))
        .unwrap_or_default();

    let line_color = stroke.map(|s| s.color.as_str()).unwrap_or("#171717");
    let line_w = stroke.map(|s| s.width).unwrap_or(3.0).max(1.5);

    match shape {
        ShapeKind::Line => format!(
            r#"<line x1="{x:.2}" y1="{cy:.2}" x2="{:.2}" y2="{cy:.2}" stroke="{line_color}" stroke-width="{line_w:.2}" stroke-linecap="round" />"#,
            x + w
        ),
        ShapeKind::DashedLine => {
            let dash = (line_w * 3.2).max(10.0);
            let gap = (line_w * 2.2).max(7.0);
            format!(
                r#"<line x1="{x:.2}" y1="{cy:.2}" x2="{:.2}" y2="{cy:.2}" stroke="{line_color}" stroke-width="{line_w:.2}" stroke-dasharray="{dash:.1} {gap:.1}" stroke-linecap="round" />"#,
                x + w
            )
        }
        ShapeKind::DottedLine => {
            let gap = (line_w * 2.4).max(8.0);
            format!(
                r#"<line x1="{x:.2}" y1="{cy:.2}" x2="{:.2}" y2="{cy:.2}" stroke="{line_color}" stroke-width="{line_w:.2}" stroke-dasharray="1 {gap:.1}" stroke-linecap="round" />"#,
                x + w
            )
        }
        ShapeKind::ArrowLine => {
            let head = (h * 0.45).clamp(line_w * 2.5, 22.0);
            let x2 = (x + w - head).max(x);
            let tip_x = x + w;
            format!(
                r#"<g><line x1="{x:.2}" y1="{cy:.2}" x2="{x2:.2}" y2="{cy:.2}" stroke="{line_color}" stroke-width="{line_w:.2}" stroke-linecap="round" /><polygon points="{tip_x:.2},{cy:.2} {:.2},{:.2} {:.2},{:.2}" fill="{line_color}" /></g>"#,
                tip_x - head,
                cy - head * 0.55,
                tip_x - head,
                cy + head * 0.55
            )
        }
        ShapeKind::DoubleArrowLine => {
            let head = (h * 0.45).clamp(line_w * 2.5, 22.0);
            let x1 = (x + head).min(cx);
            let x2 = (x + w - head).max(cx);
            let tip_r = x + w;
            format!(
                r#"<g><line x1="{x1:.2}" y1="{cy:.2}" x2="{x2:.2}" y2="{cy:.2}" stroke="{line_color}" stroke-width="{line_w:.2}" /><polygon points="{x:.2},{cy:.2} {:.2},{:.2} {:.2},{:.2}" fill="{line_color}" /><polygon points="{tip_r:.2},{cy:.2} {:.2},{:.2} {:.2},{:.2}" fill="{line_color}" /></g>"#,
                x + head,
                cy - head * 0.55,
                x + head,
                cy + head * 0.55,
                tip_r - head,
                cy - head * 0.55,
                tip_r - head,
                cy + head * 0.55
            )
        }
        ShapeKind::DotEndLine => {
            let r = (h * 0.25).clamp(line_w * 1.4, 10.0);
            let x1 = x + r;
            let x2 = (x + w - r).max(x1);
            format!(
                r#"<g><line x1="{x1:.2}" y1="{cy:.2}" x2="{x2:.2}" y2="{cy:.2}" stroke="{line_color}" stroke-width="{line_w:.2}" /><circle cx="{x1:.2}" cy="{cy:.2}" r="{r:.2}" fill="{line_color}" /><circle cx="{x2:.2}" cy="{cy:.2}" r="{r:.2}" fill="{line_color}" /></g>"#
            )
        }
        ShapeKind::Rect => format!(
            r#"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" rx="{corner_radius:.2}" fill="{fill_attr}"{stroke_attr} />"#
        ),
        ShapeKind::RoundedRect => {
            let r = (w.min(h) * 0.18).max(corner_radius);
            format!(
                r#"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" rx="{r:.2}" fill="{fill_attr}"{stroke_attr} />"#
            )
        }
        ShapeKind::Pill => {
            let r = h.min(w) / 2.0;
            format!(
                r#"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" rx="{r:.2}" fill="{fill_attr}"{stroke_attr} />"#
            )
        }
        ShapeKind::Ellipse => format!(
            r#"<ellipse cx="{cx:.2}" cy="{cy:.2}" rx="{:.2}" ry="{:.2}" fill="{fill_attr}"{stroke_attr} />"#,
            w / 2.0,
            h / 2.0
        ),
        ShapeKind::Triangle => format!(
            r#"<polygon points="{cx:.2},{y:.2} {:.2},{:.2} {x:.2},{:.2}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#,
            x + w,
            y + h,
            y + h
        ),
        ShapeKind::RightTriangle => format!(
            r#"<polygon points="{x:.2},{y:.2} {:.2},{:.2} {x:.2},{:.2}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#,
            x + w,
            y + h,
            y + h
        ),
        ShapeKind::Diamond | ShapeKind::FlowDecision => format!(
            r#"<polygon points="{cx:.2},{y:.2} {:.2},{cy:.2} {cx:.2},{:.2} {x:.2},{cy:.2}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#,
            x + w,
            y + h
        ),
        ShapeKind::Semicircle => {
            let rx = w / 2.0;
            let ry = h;
            let bottom = y + h;
            let right = x + w;
            format!(
                r#"<path d="M {x:.2} {bottom:.2} A {rx:.2} {ry:.2} 0 0 1 {right:.2} {bottom:.2} Z" fill="{fill_attr}"{stroke_attr} />"#
            )
        }
        ShapeKind::Pentagon => {
            let pts = regular_polygon_points(5, cx, cy, w / 2.0, h / 2.0, -PI / 2.0);
            format!(
                r#"<polygon points="{pts}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#
            )
        }
        ShapeKind::Hexagon => {
            let pts = regular_polygon_points(6, cx, cy, w / 2.0, h / 2.0, -PI / 2.0);
            format!(
                r#"<polygon points="{pts}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#
            )
        }
        ShapeKind::Octagon => {
            let pts = regular_polygon_points(8, cx, cy, w / 2.0, h / 2.0, -PI / 8.0);
            format!(
                r#"<polygon points="{pts}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#
            )
        }
        ShapeKind::Parallelogram => {
            let skew = w * 0.2;
            format!(
                r#"<polygon points="{:.2},{y:.2} {:.2},{y:.2} {:.2},{:.2} {x:.2},{:.2}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#,
                x + skew,
                x + w,
                x + w - skew,
                y + h,
                y + h
            )
        }
        ShapeKind::Trapezoid => {
            let inset = w * 0.18;
            format!(
                r#"<polygon points="{:.2},{y:.2} {:.2},{y:.2} {:.2},{:.2} {x:.2},{:.2}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#,
                x + inset,
                x + w - inset,
                x + w,
                y + h,
                y + h
            )
        }
        ShapeKind::Star4 => {
            let pts = star_points(4, cx, cy, w / 2.0, h / 2.0, 0.36);
            format!(
                r#"<polygon points="{pts}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#
            )
        }
        ShapeKind::Star5 => {
            let pts = star_points(5, cx, cy, w / 2.0, h / 2.0, 0.42);
            format!(
                r#"<polygon points="{pts}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#
            )
        }
        ShapeKind::Star6 => {
            let pts = star_points(6, cx, cy, w / 2.0, h / 2.0, 0.56);
            format!(
                r#"<polygon points="{pts}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#
            )
        }
        ShapeKind::Star8 => {
            let pts = star_points(8, cx, cy, w / 2.0, h / 2.0, 0.65);
            format!(
                r#"<polygon points="{pts}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#
            )
        }
        ShapeKind::Star12 => {
            let pts = star_points(12, cx, cy, w / 2.0, h / 2.0, 0.76);
            format!(
                r#"<polygon points="{pts}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#
            )
        }
        ShapeKind::ArrowRight => {
            let sx = x + w * 0.58;
            let ty = y + h * 0.28;
            let by = y + h * 0.72;
            format!(
                r#"<polygon points="{x:.2},{ty:.2} {sx:.2},{ty:.2} {sx:.2},{y:.2} {:.2},{cy:.2} {sx:.2},{:.2} {sx:.2},{by:.2} {x:.2},{by:.2}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#,
                x + w,
                y + h
            )
        }
        ShapeKind::ArrowLeft => {
            let sx = x + w * 0.42;
            let ty = y + h * 0.28;
            let by = y + h * 0.72;
            format!(
                r#"<polygon points="{:.2},{ty:.2} {sx:.2},{ty:.2} {sx:.2},{y:.2} {x:.2},{cy:.2} {sx:.2},{:.2} {sx:.2},{by:.2} {:.2},{by:.2}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#,
                x + w,
                y + h,
                x + w
            )
        }
        ShapeKind::ArrowUp => {
            let sy = y + h * 0.42;
            let lx = x + w * 0.28;
            let rx = x + w * 0.72;
            format!(
                r#"<polygon points="{cx:.2},{y:.2} {:.2},{sy:.2} {rx:.2},{sy:.2} {rx:.2},{:.2} {lx:.2},{:.2} {lx:.2},{sy:.2} {x:.2},{sy:.2}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#,
                x + w,
                y + h,
                y + h
            )
        }
        ShapeKind::ArrowDown => {
            let sy = y + h * 0.58;
            let lx = x + w * 0.28;
            let rx = x + w * 0.72;
            format!(
                r#"<polygon points="{lx:.2},{y:.2} {rx:.2},{y:.2} {rx:.2},{sy:.2} {:.2},{sy:.2} {cx:.2},{:.2} {x:.2},{sy:.2} {lx:.2},{sy:.2}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#,
                x + w,
                y + h
            )
        }
        ShapeKind::ArrowDouble => {
            let lx = x + w * 0.28;
            let rx = x + w * 0.72;
            let ty = y + h * 0.28;
            let by = y + h * 0.72;
            format!(
                r#"<polygon points="{x:.2},{cy:.2} {lx:.2},{y:.2} {lx:.2},{ty:.2} {rx:.2},{ty:.2} {rx:.2},{y:.2} {:.2},{cy:.2} {rx:.2},{:.2} {rx:.2},{by:.2} {lx:.2},{by:.2} {lx:.2},{:.2}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#,
                x + w,
                y + h,
                y + h
            )
        }
        ShapeKind::ChevronRight => {
            let tip = w * 0.26;
            format!(
                r#"<polygon points="{x:.2},{y:.2} {:.2},{y:.2} {:.2},{cy:.2} {:.2},{:.2} {x:.2},{:.2} {:.2},{cy:.2}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#,
                x + w - tip,
                x + w,
                x + w - tip,
                y + h,
                y + h,
                x + tip
            )
        }
        ShapeKind::SpeechBubble => {
            let r = (w.min(h) * 0.14).clamp(6.0, 28.0);
            let bh = h * 0.78;
            let b = y + bh;
            let right = x + w;
            let tx1 = x + w * 0.22;
            let tx2 = x + w * 0.38;
            let tail_tip_x = x + w * 0.18;
            let tail_tip_y = y + h;
            format!(
                r#"<path d="M {:.2} {y:.2} L {:.2} {y:.2} Q {right:.2} {y:.2} {right:.2} {:.2} L {right:.2} {:.2} Q {right:.2} {b:.2} {:.2} {b:.2} L {tx2:.2} {b:.2} L {tail_tip_x:.2} {tail_tip_y:.2} L {tx1:.2} {b:.2} L {:.2} {b:.2} Q {x:.2} {b:.2} {x:.2} {:.2} L {x:.2} {:.2} Q {x:.2} {y:.2} {:.2} {y:.2} Z" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#,
                x + r,
                right - r,
                y + r,
                b - r,
                right - r,
                x + r,
                b - r,
                y + r,
                x + r
            )
        }
        ShapeKind::FlowCylinder => {
            let ry = (h * 0.16).clamp(8.0, 42.0);
            let rx = w / 2.0;
            let top_y = y + ry;
            let bot_y = y + h - ry;
            let right = x + w;
            format!(
                r#"<g><path d="M {x:.2} {top_y:.2} A {rx:.2} {ry:.2} 0 0 1 {right:.2} {top_y:.2} L {right:.2} {bot_y:.2} A {rx:.2} {ry:.2} 0 0 1 {x:.2} {bot_y:.2} Z" fill="{fill_attr}"{stroke_attr} /><ellipse cx="{cx:.2}" cy="{top_y:.2}" rx="{rx:.2}" ry="{ry:.2}" fill="{fill_attr}"{stroke_attr} /></g>"#
            )
        }
        ShapeKind::FlowDocument => {
            let right = x + w;
            let wave_base = y + h * 0.86;
            let wave_low = y + h * 1.0;
            let wave_high = y + h * 0.72;
            let mid_x = x + w * 0.5;
            format!(
                r#"<path d="M {x:.2} {y:.2} L {right:.2} {y:.2} L {right:.2} {wave_base:.2} Q {:.2} {wave_high:.2} {mid_x:.2} {wave_base:.2} Q {:.2} {wave_low:.2} {x:.2} {wave_base:.2} Z" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#,
                x + w * 0.75,
                x + w * 0.25
            )
        }
        ShapeKind::Cross => {
            let x1 = x + w * 0.34;
            let x2 = x + w * 0.66;
            let y1 = y + h * 0.34;
            let y2 = y + h * 0.66;
            format!(
                r#"<polygon points="{x1:.2},{y:.2} {x2:.2},{y:.2} {x2:.2},{y1:.2} {:.2},{y1:.2} {:.2},{y2:.2} {x2:.2},{y2:.2} {x2:.2},{:.2} {x1:.2},{:.2} {x1:.2},{y2:.2} {x:.2},{y2:.2} {x:.2},{y1:.2} {x1:.2},{y1:.2}" fill="{fill_attr}"{stroke_attr} stroke-linejoin="round" />"#,
                x + w,
                x + w,
                y + h,
                y + h
            )
        }
    }
}

/// Monochrome 48x48 icon SVG for the Canva-style Shape Picker (uses `currentColor`).
pub fn shape_icon_svg(shape: ShapeKind) -> String {
    let line_stroke = Stroke {
        color: "currentColor".into(),
        width: 3.0,
    };
    let (x, y, w, h, cr) = if shape.is_line_like() {
        (4.0, 14.0, 40.0, 20.0, 0.0)
    } else if matches!(shape, ShapeKind::Pill) {
        (4.0, 14.0, 40.0, 20.0, 10.0)
    } else if matches!(shape, ShapeKind::Semicircle) {
        (4.0, 14.0, 40.0, 22.0, 0.0)
    } else if matches!(
        shape,
        ShapeKind::ArrowRight | ShapeKind::ArrowLeft | ShapeKind::ArrowDouble | ShapeKind::ChevronRight
    ) {
        (5.0, 11.0, 38.0, 26.0, 0.0)
    } else if matches!(shape, ShapeKind::ArrowUp | ShapeKind::ArrowDown) {
        (11.0, 5.0, 26.0, 38.0, 0.0)
    } else {
        (6.0, 6.0, 36.0, 36.0, 3.0)
    };

    let markup = if shape.is_line_like() {
        shape_svg_markup(shape, x, y, w, h, cr, "currentColor", Some(&line_stroke))
    } else if matches!(shape, ShapeKind::FlowCylinder) {
        let st = Stroke {
            color: "currentColor".into(),
            width: 2.2,
        };
        shape_svg_markup(shape, x, y, w, h, cr, "none", Some(&st))
    } else {
        shape_svg_markup(shape, x, y, w, h, cr, "currentColor", None)
    };

    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48">{markup}</svg>"#
    )
}

/// Inner photo viewport `(ix, iy, iw, ih)` inside a frame's bounding box `(x, y, w, h)`.
/// Decorative frames (Polaroid, FilmStrip, Devices) inset the photo area inside their bezel.
pub fn frame_photo_rect(mask: FrameMask, x: f32, y: f32, w: f32, h: f32) -> (f32, f32, f32, f32) {
    match mask {
        FrameMask::Polaroid => {
            let pad = w * 0.07;
            let bottom = h * 0.22;
            (x + pad, y + pad, (w - pad * 2.0).max(4.0), (h - pad - bottom).max(4.0))
        }
        FrameMask::FilmStrip => {
            let pad_x = w * 0.04;
            let pad_y = h * 0.16;
            (x + pad_x, y + pad_y, (w - pad_x * 2.0).max(4.0), (h - pad_y * 2.0).max(4.0))
        }
        FrameMask::Postcard => {
            let pad = w.min(h) * 0.06;
            (x + pad, y + pad, (w - pad * 2.0).max(4.0), (h - pad * 2.0).max(4.0))
        }
        FrameMask::Phone => {
            let pad_x = w * 0.065;
            let pad_y = h * 0.035;
            (x + pad_x, y + pad_y, (w - pad_x * 2.0).max(4.0), (h - pad_y * 2.0).max(4.0))
        }
        FrameMask::Monitor => {
            let pad = w * 0.04;
            let screen_h = h * 0.72;
            (x + pad, y + pad, (w - pad * 2.0).max(4.0), (screen_h - pad * 2.0).max(4.0))
        }
        FrameMask::Tablet => {
            let pad = w * 0.06;
            (x + pad, y + pad, (w - pad * 2.0).max(4.0), (h - pad * 2.0).max(4.0))
        }
        FrameMask::Laptop => {
            let lid_x = x + w * 0.10;
            let lid_w = w * 0.80;
            let pad = lid_w * 0.045;
            let screen_h = h * 0.80;
            (lid_x + pad, y + pad, (lid_w - pad * 2.0).max(4.0), (screen_h - pad * 2.0).max(4.0))
        }
        _ => (x, y, w, h),
    }
}

/// Emit the `<clipPath>` interior shape for `FrameMask` within `(x, y, w, h)`.
pub fn frame_clip_svg(mask: FrameMask, x: f32, y: f32, w: f32, h: f32, radius: f32) -> String {
    let cx = x + w / 2.0;
    let cy = y + h / 2.0;
    match mask {
        FrameMask::Rect => format!(r#"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" />"#),
        FrameMask::RoundedRect => format!(
            r#"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" rx="{radius:.2}" />"#
        ),
        FrameMask::Circle => {
            let r = w.min(h) / 2.0;
            format!(r#"<circle cx="{cx:.2}" cy="{cy:.2}" r="{r:.2}" />"#)
        }
        FrameMask::Pill => {
            let r = w.min(h) / 2.0;
            format!(r#"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" rx="{r:.2}" />"#)
        }
        FrameMask::Squircle => {
            let r = (w.min(h) * 0.28).max(radius);
            format!(r#"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" rx="{r:.2}" />"#)
        }
        FrameMask::Arch => {
            let r = (w / 2.0).min(h);
            let bottom = y + h;
            let right = x + w;
            let arch_y = y + r;
            format!(
                r#"<path d="M {x:.2} {bottom:.2} L {x:.2} {arch_y:.2} A {r:.2} {r:.2} 0 0 1 {right:.2} {arch_y:.2} L {right:.2} {bottom:.2} Z" />"#
            )
        }
        FrameMask::Triangle => format!(
            r#"<polygon points="{cx:.2},{y:.2} {:.2},{:.2} {x:.2},{:.2}" />"#,
            x + w,
            y + h,
            y + h
        ),
        FrameMask::Hexagon => {
            let pts = regular_polygon_points(6, cx, cy, w / 2.0, h / 2.0, -PI / 2.0);
            format!(r#"<polygon points="{pts}" />"#)
        }
        FrameMask::Diamond => format!(
            r#"<polygon points="{cx:.2},{y:.2} {:.2},{cy:.2} {cx:.2},{:.2} {x:.2},{cy:.2}" />"#,
            x + w,
            y + h
        ),
        FrameMask::Star => {
            let pts = star_points(5, cx, cy, w / 2.0, h / 2.0, 0.44);
            format!(r#"<polygon points="{pts}" />"#)
        }
        FrameMask::Polaroid | FrameMask::Postcard | FrameMask::FilmStrip => {
            let (ix, iy, iw, ih) = frame_photo_rect(mask, x, y, w, h);
            let r = if mask == FrameMask::FilmStrip { 2.0 } else { 3.0 };
            format!(r#"<rect x="{ix:.2}" y="{iy:.2}" width="{iw:.2}" height="{ih:.2}" rx="{r:.2}" />"#)
        }
        FrameMask::Phone => {
            let (ix, iy, iw, ih) = frame_photo_rect(mask, x, y, w, h);
            let r = iw * 0.12;
            format!(r#"<rect x="{ix:.2}" y="{iy:.2}" width="{iw:.2}" height="{ih:.2}" rx="{r:.2}" />"#)
        }
        FrameMask::Monitor | FrameMask::Tablet | FrameMask::Laptop => {
            let (ix, iy, iw, ih) = frame_photo_rect(mask, x, y, w, h);
            let r = iw.min(ih) * 0.03;
            format!(r#"<rect x="{ix:.2}" y="{iy:.2}" width="{iw:.2}" height="{ih:.2}" rx="{r:.2}" />"#)
        }
        FrameMask::TornPaper => {
            let path = torn_paper_path(x, y, w, h);
            format!(r#"<path d="{path}" />"#)
        }
        FrameMask::Flower => {
            let path = flower_path(cx, cy, w / 2.0, h / 2.0, 8);
            format!(r#"<path d="{path}" />"#)
        }
        FrameMask::BlobSoft => {
            let path = blob_soft_path(x, y, w, h);
            format!(r#"<path d="{path}" />"#)
        }
        FrameMask::BlobWave => {
            let path = blob_wave_path(x, y, w, h);
            format!(r#"<path d="{path}" />"#)
        }
    }
}

/// Emit decorative background chrome (drawn *behind* the clipped photo) for device/photo frames.
pub fn frame_backdrop_svg(mask: FrameMask, x: f32, y: f32, w: f32, h: f32) -> String {
    match mask {
        FrameMask::Polaroid | FrameMask::Postcard => {
            format!(
                r##"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" rx="4" fill="#FFFFFF" stroke="#D4D4D8" stroke-width="2" />"##
            )
        }
        FrameMask::FilmStrip => {
            let mut s = format!(
                r##"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" rx="4" fill="#18181B" />"##
            );
            let holes = 8;
            let hole_w = (w / (holes as f32 * 1.9)).clamp(6.0, 28.0);
            let hole_h = (h * 0.08).clamp(4.0, 14.0);
            let top_y = y + h * 0.04;
            let bot_y = y + h * 0.88;
            for i in 0..holes {
                let hx = x + (i as f32 + 0.5) * (w / holes as f32) - hole_w / 2.0;
                s.push_str(&format!(
                    r##"<rect x="{hx:.2}" y="{top_y:.2}" width="{hole_w:.2}" height="{hole_h:.2}" rx="2" fill="#F4F4F5" /><rect x="{hx:.2}" y="{bot_y:.2}" width="{hole_w:.2}" height="{hole_h:.2}" rx="2" fill="#F4F4F5" />"##
                ));
            }
            s
        }
        FrameMask::Phone => {
            let r = w * 0.16;
            format!(
                r##"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" rx="{r:.2}" fill="#18181B" stroke="#3F3F46" stroke-width="2" />"##
            )
        }
        FrameMask::Monitor => {
            let body_h = h * 0.80;
            let chin_y = y + h * 0.72;
            let chin_h = h * 0.08;
            let stand_w = w * 0.18;
            let stand_x = x + (w - stand_w) / 2.0;
            let stand_y = y + body_h;
            let stand_h = h * 0.14;
            let base_w = w * 0.36;
            let base_x = x + (w - base_w) / 2.0;
            let base_y = y + h * 0.93;
            let base_h = h * 0.06;
            format!(
                r##"<g><rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{body_h:.2}" rx="12" fill="#18181B" /><rect x="{x:.2}" y="{chin_y:.2}" width="{w:.2}" height="{chin_h:.2}" rx="4" fill="#E4E4E7" /><rect x="{stand_x:.2}" y="{stand_y:.2}" width="{stand_w:.2}" height="{stand_h:.2}" fill="#D4D4D8" /><rect x="{base_x:.2}" y="{base_y:.2}" width="{base_w:.2}" height="{base_h:.2}" rx="4" fill="#D4D4D8" /></g>"##
            )
        }
        FrameMask::Tablet => {
            let r = w * 0.08;
            format!(
                r##"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" rx="{r:.2}" fill="#18181B" stroke="#3F3F46" stroke-width="2" />"##
            )
        }
        FrameMask::Laptop => {
            let lid_x = x + w * 0.10;
            let lid_w = w * 0.80;
            let lid_h = h * 0.84;
            let base_y = y + lid_h - 2.0;
            let base_h = h * 0.12;
            let notch_w = w * 0.18;
            let notch_x = x + (w - notch_w) / 2.0;
            format!(
                r##"<g><rect x="{lid_x:.2}" y="{y:.2}" width="{lid_w:.2}" height="{lid_h:.2}" rx="12" fill="#18181B" /><rect x="{x:.2}" y="{base_y:.2}" width="{w:.2}" height="{base_h:.2}" rx="6" fill="#D4D4D8" /><rect x="{notch_x:.2}" y="{base_y:.2}" width="{notch_w:.2}" height="{:.2}" rx="3" fill="#A1A1AA" /></g>"##,
                base_h * 0.45
            )
        }
        _ => String::new(),
    }
}

/// Emit decorative foreground details (e.g., iPhone Dynamic Island notch or frame border stroke).
#[allow(clippy::too_many_arguments)]
pub fn frame_overlay_svg(
    mask: FrameMask,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    border: Option<&Stroke>,
) -> String {
    let mut out = String::new();
    if mask == FrameMask::Phone {
        let pill_w = w * 0.28;
        let pill_h = (h * 0.026).clamp(4.0, 18.0);
        let px = x + (w - pill_w) / 2.0;
        let py = y + h * 0.055;
        out.push_str(&format!(
            r##"<rect x="{px:.2}" y="{py:.2}" width="{pill_w:.2}" height="{pill_h:.2}" rx="{:.2}" fill="#18181B" />"##,
            pill_h / 2.0
        ));
    }
    if let Some(stroke) = border {
        if !matches!(
            mask,
            FrameMask::Polaroid
                | FrameMask::FilmStrip
                | FrameMask::Postcard
                | FrameMask::Phone
                | FrameMask::Monitor
                | FrameMask::Tablet
                | FrameMask::Laptop
        ) {
            let base = frame_clip_svg(mask, x, y, w, h, radius);
            out.push_str(&base.replace(
                " />",
                &format!(
                    r#" fill="none" stroke="{}" stroke-width="{:.2}" />"#,
                    stroke.color, stroke.width
                ),
            ));
        }
    }
    out
}

/// Canva-style sky + cloud + rolling green hills placeholder clipped to any `FrameMask`.
pub fn frame_placeholder_svg(mask: FrameMask, w: f32, h: f32) -> String {
    let pad = 2.0;
    let fx = pad;
    let fy = pad;
    let fw = (w - pad * 2.0).max(4.0);
    let fh = (h - pad * 2.0).max(4.0);
    let radius = (fw.min(fh) * 0.14).clamp(4.0, 28.0);

    let (ix, iy, iw, ih) = frame_photo_rect(mask, fx, fy, fw, fh);
    let clip = frame_clip_svg(mask, fx, fy, fw, fh, radius);
    let backdrop = frame_backdrop_svg(mask, fx, fy, fw, fh);
    let overlay = frame_overlay_svg(mask, fx, fy, fw, fh, radius, None);

    // Cloud coordinates inside photo rect
    let cloud_cx = ix + iw * 0.50;
    let cloud_cy = iy + ih * 0.30;
    let cloud_r = iw.min(ih) * 0.13;

    // Rolling green hills inside photo rect
    let hill1_y = iy + ih * 0.66;
    let hill2_y = iy + ih * 0.72;
    let bottom = iy + ih + 2.0;

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w:.0}" height="{h:.0}" viewBox="0 0 {w:.0} {h:.0}">
<defs>
  <linearGradient id="sky_g" x1="0%" y1="0%" x2="0%" y2="100%">
    <stop offset="0%" stop-color="#CFE8FF" />
    <stop offset="68%" stop-color="#EDF6FF" />
    <stop offset="100%" stop-color="#F7FBFF" />
  </linearGradient>
  <clipPath id="ph_clip">{clip}</clipPath>
</defs>
{backdrop}
<g clip-path="url(#ph_clip)">
  <rect x="{ix:.2}" y="{iy:.2}" width="{iw:.2}" height="{ih:.2}" fill="url(#sky_g)" />
  <g fill="#FFFFFF" opacity="0.96">
    <circle cx="{cloud_cx:.2}" cy="{:.2}" r="{:.2}" />
    <circle cx="{:.2}" cy="{:.2}" r="{:.2}" />
    <circle cx="{:.2}" cy="{:.2}" r="{:.2}" />
    <rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" />
  </g>
  <path d="M {:.2} {bottom:.2} L {:.2} {hill1_y:.2} Q {:.2} {:.2} {:.2} {:.2} Q {:.2} {:.2} {:.2} {hill2_y:.2} L {:.2} {bottom:.2} Z" fill="#A3C653" />
  <path d="M {:.2} {bottom:.2} L {:.2} {:.2} Q {:.2} {:.2} {:.2} {:.2} Q {:.2} {:.2} {:.2} {:.2} L {:.2} {bottom:.2} Z" fill="#7FA638" />
</g>
{overlay}
</svg>"##,
        cloud_cy - cloud_r * 0.15,
        cloud_r * 0.95,
        cloud_cx - cloud_r * 0.85,
        cloud_cy + cloud_r * 0.15,
        cloud_r * 0.72,
        cloud_cx + cloud_r * 0.85,
        cloud_cy + cloud_r * 0.15,
        cloud_r * 0.72,
        cloud_cx - cloud_r * 1.45,
        cloud_cy + cloud_r * 0.1,
        cloud_r * 2.9,
        cloud_r * 0.78,
        cloud_r * 0.39,
        ix - 2.0,
        ix - 2.0,
        ix + iw * 0.28,
        iy + ih * 0.52,
        ix + iw * 0.56,
        iy + ih * 0.68,
        ix + iw * 0.82,
        iy + ih * 0.80,
        ix + iw + 2.0,
        ix + iw + 2.0,
        ix - 2.0,
        ix - 2.0,
        iy + ih * 0.80,
        ix + iw * 0.34,
        iy + ih * 0.68,
        ix + iw * 0.64,
        iy + ih * 0.78,
        ix + iw * 0.86,
        iy + ih * 0.66,
        ix + iw + 2.0,
        iy + ih * 0.76,
        ix + iw + 2.0,
    )
}

fn regular_polygon_points(sides: usize, cx: f32, cy: f32, rx: f32, ry: f32, start_angle: f32) -> String {
    let mut pts = Vec::with_capacity(sides);
    for i in 0..sides {
        let angle = start_angle + (i as f32) * 2.0 * PI / (sides as f32);
        let px = cx + rx * angle.cos();
        let py = cy + ry * angle.sin();
        pts.push(format!("{px:.2},{py:.2}"));
    }
    pts.join(" ")
}

fn star_points(points: usize, cx: f32, cy: f32, rx: f32, ry: f32, inner_ratio: f32) -> String {
    let total = points * 2;
    let mut pts = Vec::with_capacity(total);
    for i in 0..total {
        let angle = -PI / 2.0 + (i as f32) * PI / (points as f32);
        let scale = if i % 2 == 0 { 1.0 } else { inner_ratio };
        let px = cx + rx * scale * angle.cos();
        let py = cy + ry * scale * angle.sin();
        pts.push(format!("{px:.2},{py:.2}"));
    }
    pts.join(" ")
}

fn torn_paper_path(x: f32, y: f32, w: f32, h: f32) -> String {
    // Organic jagged top and bottom edges resembling ripped paper
    let top_offsets = [0.04, 0.01, 0.06, 0.02, 0.05, 0.01, 0.04, 0.02, 0.05];
    let bot_offsets = [0.03, 0.06, 0.02, 0.05, 0.01, 0.06, 0.03, 0.05, 0.02];
    let mut d = format!("M {:.2} {:.2}", x, y + h * top_offsets[0]);
    let steps = top_offsets.len() - 1;
    for (i, off) in top_offsets.iter().enumerate().skip(1) {
        let px = x + w * (i as f32 / steps as f32);
        let py = y + h * off;
        d.push_str(&format!(" L {px:.2} {py:.2}"));
    }
    for (i, off) in bot_offsets.iter().rev().enumerate() {
        let px = x + w * ((steps - i) as f32 / steps as f32);
        let py = y + h * (1.0 - off);
        d.push_str(&format!(" L {px:.2} {py:.2}"));
    }
    d.push_str(" Z");
    d
}

fn flower_path(cx: f32, cy: f32, rx: f32, ry: f32, petals: usize) -> String {
    let mut d = String::new();
    let inner_r = 0.74;
    let outer_r = 1.02;
    for i in 0..petals {
        let a0 = (i as f32) * 2.0 * PI / (petals as f32);
        let a_mid = (i as f32 + 0.5) * 2.0 * PI / (petals as f32);
        let a1 = ((i + 1) as f32) * 2.0 * PI / (petals as f32);
        let x0 = cx + rx * inner_r * a0.cos();
        let y0 = cy + ry * inner_r * a0.sin();
        let cpx = cx + rx * outer_r * 1.15 * a_mid.cos();
        let cpy = cy + ry * outer_r * 1.15 * a_mid.sin();
        let x1 = cx + rx * inner_r * a1.cos();
        let y1 = cy + ry * inner_r * a1.sin();
        if i == 0 {
            d.push_str(&format!("M {x0:.2} {y0:.2}"));
        }
        d.push_str(&format!(" Q {cpx:.2} {cpy:.2} {x1:.2} {y1:.2}"));
    }
    d.push_str(" Z");
    d
}

fn blob_soft_path(x: f32, y: f32, w: f32, h: f32) -> String {
    // Smooth organic pebble/blob scaled to (x, y, w, h)
    let p = |ux: f32, uy: f32| (x + w * ux, y + h * uy);
    let (x0, y0) = p(0.50, 0.04);
    let (c1x, c1y) = p(0.84, 0.02);
    let (c2x, c2y) = p(0.99, 0.24);
    let (x1, y1) = p(0.96, 0.52);
    let (c3x, c3y) = p(0.93, 0.80);
    let (c4x, c4y) = p(0.76, 0.98);
    let (x2, y2) = p(0.46, 0.96);
    let (c5x, c5y) = p(0.16, 0.94);
    let (c6x, c6y) = p(0.02, 0.72);
    let (x3, y3) = p(0.05, 0.44);
    let (c7x, c7y) = p(0.08, 0.16);
    let (c8x, c8y) = p(0.24, 0.06);
    format!(
        "M {x0:.2} {y0:.2} C {c1x:.2} {c1y:.2} {c2x:.2} {c2y:.2} {x1:.2} {y1:.2} C {c3x:.2} {c3y:.2} {c4x:.2} {c4y:.2} {x2:.2} {y2:.2} C {c5x:.2} {c5y:.2} {c6x:.2} {c6y:.2} {x3:.2} {y3:.2} C {c7x:.2} {c7y:.2} {c8x:.2} {c8y:.2} {x0:.2} {y0:.2} Z"
    )
}

fn blob_wave_path(x: f32, y: f32, w: f32, h: f32) -> String {
    let p = |ux: f32, uy: f32| (x + w * ux, y + h * uy);
    let (x0, y0) = p(0.32, 0.06);
    let (c1x, c1y) = p(0.62, -0.02);
    let (c2x, c2y) = p(0.94, 0.10);
    let (x1, y1) = p(0.96, 0.38);
    let (c3x, c3y) = p(0.98, 0.66);
    let (c4x, c4y) = p(0.86, 0.96);
    let (x2, y2) = p(0.56, 0.96);
    let (c5x, c5y) = p(0.28, 0.96);
    let (c6x, c6y) = p(0.04, 0.84);
    let (x3, y3) = p(0.04, 0.56);
    let (c7x, c7y) = p(0.04, 0.28);
    let (c8x, c8y) = p(0.10, 0.12);
    format!(
        "M {x0:.2} {y0:.2} C {c1x:.2} {c1y:.2} {c2x:.2} {c2y:.2} {x1:.2} {y1:.2} C {c3x:.2} {c3y:.2} {c4x:.2} {c4y:.2} {x2:.2} {y2:.2} C {c5x:.2} {c5y:.2} {c6x:.2} {c6y:.2} {x3:.2} {y3:.2} C {c7x:.2} {c7y:.2} {c8x:.2} {c8y:.2} {x0:.2} {y0:.2} Z"
    )
}
