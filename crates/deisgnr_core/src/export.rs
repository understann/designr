use crate::geometry;
use crate::model::*;
use anyhow::{Context, Result};
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use flate2::{Compression, write::ZlibEncoder};
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref};
use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExportQuality {
    /// Compact 720p export (longest edge 1280px; 1280×720 for 16:9).
    Low,
    /// Crisp Full HD 1080p export (longest edge 1920px; 1920×1080 for 16:9).
    #[default]
    High1080p,
    /// Ultra-sharp 4K export (longest edge 3840px; 3840×2160 for 16:9).
    High4K,
}

impl ExportQuality {
    pub const fn label(self) -> &'static str {
        match self {
            ExportQuality::Low => "Low (720p)",
            ExportQuality::High1080p => "High (1080p)",
            ExportQuality::High4K => "High (4K)",
        }
    }

    pub const fn target_long_edge(self) -> f32 {
        match self {
            ExportQuality::Low => 1280.0,
            ExportQuality::High1080p => 1920.0,
            ExportQuality::High4K => 3840.0,
        }
    }

    pub fn scale_for_deck(self, deck_w: f32, deck_h: f32) -> f32 {
        let long_edge = deck_w.max(deck_h).max(1.0);
        self.target_long_edge() / long_edge
    }

    pub fn pixel_dimensions(self, deck_w: f32, deck_h: f32) -> (u32, u32) {
        let scale = self.scale_for_deck(deck_w, deck_h);
        (
            ((deck_w * scale).round() as u32).max(1),
            ((deck_h * scale).round() as u32).max(1),
        )
    }
}

fn font_database() -> &'static std::sync::Arc<resvg::usvg::fontdb::Database> {
    static DB: OnceLock<std::sync::Arc<resvg::usvg::fontdb::Database>> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = resvg::usvg::fontdb::Database::new();
        db.load_system_fonts();
        std::sync::Arc::new(db)
    })
}

fn empty_font_database() -> &'static std::sync::Arc<resvg::usvg::fontdb::Database> {
    static DB: OnceLock<std::sync::Arc<resvg::usvg::fontdb::Database>> = OnceLock::new();
    DB.get_or_init(|| std::sync::Arc::new(resvg::usvg::fontdb::Database::new()))
}

/// Pre-initialize the system font database (call once on a background thread at app startup).
pub fn warm_font_database() {
    let _ = font_database();
}

fn usvg_options_for_svg(svg: &str) -> resvg::usvg::Options<'static> {
    let mut opt = resvg::usvg::Options::default();
    if svg.contains("<text") {
        opt.fontdb = std::sync::Arc::clone(font_database());
    } else {
        opt.fontdb = std::sync::Arc::clone(empty_font_database());
    }
    opt
}

/// Deterministic SVG rendering of a single slide (supports gradients, shapes, masked ImageFrames, badges, and text).
pub fn render_slide_svg(deck: &Deck, slide: &Slide, project_root: Option<&Path>) -> String {
    let w = deck.width;
    let h = deck.height;
    let mut defs = String::new();
    let mut body = String::new();

    // Background
    match &slide.background {
        Fill::Solid { color } => {
            let _ = writeln!(
                body,
                r#"<rect x="0" y="0" width="{w}" height="{h}" fill="{color}" />"#
            );
        }
        Fill::LinearGradient {
            from,
            to,
            angle_deg,
        } => {
            let rad = angle_deg.to_radians();
            let x2 = 50.0 + 50.0 * rad.cos();
            let y2 = 50.0 + 50.0 * rad.sin();
            let x1 = 100.0 - x2;
            let y1 = 100.0 - y2;
            let _ = writeln!(
                defs,
                r#"<linearGradient id="bg_grad" x1="{x1:.1}%" y1="{y1:.1}%" x2="{x2:.1}%" y2="{y2:.1}%">
  <stop offset="0%" stop-color="{from}" />
  <stop offset="100%" stop-color="{to}" />
</linearGradient>"#
            );
            let _ = writeln!(
                body,
                r#"<rect x="0" y="0" width="{w}" height="{h}" fill="url(#bg_grad)" />"#
            );
        }
    }

    for (idx, el) in slide.elements.iter().enumerate() {
        if !el.visible {
            continue;
        }
        let cx = el.x + el.w / 2.0;
        let cy = el.y + el.h / 2.0;
        let transform = if el.rotation.abs() > 0.01 {
            format!(r#" transform="rotate({:.2} {cx:.2} {cy:.2})""#, el.rotation)
        } else {
            String::new()
        };
        let _ = writeln!(
            body,
            r#"<g opacity="{:.3}"{transform}>"#,
            el.opacity.clamp(0.0, 1.0)
        );

        match &el.kind {
            ElementKind::Shape {
                shape,
                fill,
                stroke,
                corner_radius,
            } => {
                let fill_attr = match fill {
                    Fill::Solid { color } => color.clone(),
                    Fill::LinearGradient {
                        from,
                        to,
                        angle_deg,
                    } => {
                        let gid = format!("grad_{idx}");
                        let rad = angle_deg.to_radians();
                        let x2 = 50.0 + 50.0 * rad.cos();
                        let y2 = 50.0 + 50.0 * rad.sin();
                        let _ = writeln!(
                            defs,
                            r#"<linearGradient id="{gid}" x1="{:.1}%" y1="{:.1}%" x2="{x2:.1}%" y2="{y2:.1}%">
  <stop offset="0%" stop-color="{from}" />
  <stop offset="100%" stop-color="{to}" />
</linearGradient>"#,
                            100.0 - x2,
                            100.0 - y2
                        );
                        format!("url(#{gid})")
                    }
                };
                let markup = geometry::shape_svg_markup(
                    *shape,
                    el.x,
                    el.y,
                    el.w,
                    el.h,
                    *corner_radius,
                    &fill_attr,
                    stroke.as_ref(),
                );
                let _ = writeln!(body, "{markup}");
            }
            ElementKind::Badge {
                label,
                bg,
                fg,
                border,
                radius,
            } => {
                let _ = writeln!(
                    body,
                    r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="{bg}" stroke="{border}" stroke-width="1.5" />"#,
                    el.x, el.y, el.w, el.h, radius
                );
                let escaped = escape_xml(label);
                let _ = writeln!(
                    body,
                    r#"<text x="{cx:.2}" y="{:.2}" fill="{fg}" font-family="Helvetica Neue, Arial, sans-serif" font-size="18" font-weight="600" text-anchor="middle" letter-spacing="0.8">{escaped}</text>"#,
                    cy + 6.0
                );
            }
            ElementKind::Text {
                content,
                font_family,
                font_size,
                font_weight,
                color,
                align,
                line_height,
                letter_spacing,
            } => {
                let (anchor, tx) = match align {
                    TextAlign::Left => ("start", el.x),
                    TextAlign::Center => ("middle", el.x + el.w / 2.0),
                    TextAlign::Right => ("end", el.x + el.w),
                };
                let lh = font_size * line_height;
                let lines = wrap_text_lines(content, el.w, *font_size);
                for (li, line) in lines.iter().enumerate() {
                    let ty = el.y + font_size * 0.9 + (li as f32) * lh;
                    let escaped = escape_xml(line);
                    let _ = writeln!(
                        body,
                        r#"<text x="{tx:.2}" y="{ty:.2}" fill="{color}" font-family="{font_family}, Helvetica Neue, Arial, sans-serif" font-size="{font_size:.1}" font-weight="{font_weight}" text-anchor="{anchor}" letter-spacing="{letter_spacing:.2}">{escaped}</text>"#
                    );
                }
            }
            ElementKind::ImageFrame {
                mask,
                src,
                fit,
                focal_x,
                focal_y,
                zoom,
                corner_radius,
                border,
                placeholder_label: _,
            } => {
                let clip_id = format!("clip_frame_{idx}");
                let (ix, iy, iw, ih) = geometry::frame_photo_rect(*mask, el.x, el.y, el.w, el.h);
                let shape_svg =
                    geometry::frame_clip_svg(*mask, el.x, el.y, el.w, el.h, *corner_radius);
                let _ = writeln!(defs, r#"<clipPath id="{clip_id}">{shape_svg}</clipPath>"#);

                // Device / Polaroid / FilmStrip backdrop chrome behind photo
                let backdrop = geometry::frame_backdrop_svg(*mask, el.x, el.y, el.w, el.h);
                if !backdrop.is_empty() {
                    let _ = writeln!(body, "{backdrop}");
                }

                // Soft surface fill inside frame
                let _ = writeln!(
                    body,
                    r##"<g clip-path="url(#{clip_id})"><rect x="{ix:.2}" y="{iy:.2}" width="{iw:.2}" height="{ih:.2}" fill="#E6F2FF" />"##
                );

                let mut placed_image = false;
                if let Some(src_str) = src.as_deref() {
                    let img_path = if Path::new(src_str).is_absolute() {
                        PathBuf::from(src_str)
                    } else if let Some(root) = project_root {
                        root.join(src_str)
                    } else {
                        PathBuf::from(src_str)
                    };
                    if let Ok(data_uri) = encode_image_data_uri(&img_path) {
                        let par = match fit {
                            ImageFit::Cover => "xMidYMid slice",
                            ImageFit::Contain => "xMidYMid meet",
                        };
                        let z = zoom.clamp(0.5, 4.0);
                        let img_w = iw * z;
                        let img_h = ih * z;
                        let img_x = ix - (img_w - iw) * focal_x.clamp(0.0, 1.0);
                        let img_y = iy - (img_h - ih) * focal_y.clamp(0.0, 1.0);
                        let _ = writeln!(
                            body,
                            r#"<image x="{img_x:.2}" y="{img_y:.2}" width="{img_w:.2}" height="{img_h:.2}" preserveAspectRatio="{par}" href="{data_uri}" />"#
                        );
                        placed_image = true;
                    }
                }

                if !placed_image {
                    // Canva-style sky + cloud + green hills placeholder inside clip
                    let cloud_cx = ix + iw * 0.50;
                    let cloud_cy = iy + ih * 0.30;
                    let cloud_r = iw.min(ih) * 0.13;
                    let hill1_y = iy + ih * 0.66;
                    let hill2_y = iy + ih * 0.72;
                    let bottom = iy + ih + 2.0;
                    let _ = writeln!(
                        body,
                        r##"<g fill="#FFFFFF" opacity="0.95"><circle cx="{cloud_cx:.2}" cy="{:.2}" r="{:.2}" /><circle cx="{:.2}" cy="{:.2}" r="{:.2}" /><circle cx="{:.2}" cy="{:.2}" r="{:.2}" /><rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" /></g>"##,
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
                    );
                    let _ = writeln!(
                        body,
                        r##"<path d="M {:.2} {bottom:.2} L {:.2} {hill1_y:.2} Q {:.2} {:.2} {:.2} {:.2} Q {:.2} {:.2} {:.2} {hill2_y:.2} L {:.2} {bottom:.2} Z" fill="#A3C653" />"##,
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
                    );
                    let _ = writeln!(
                        body,
                        r##"<path d="M {:.2} {bottom:.2} L {:.2} {:.2} Q {:.2} {:.2} {:.2} {:.2} Q {:.2} {:.2} {:.2} {:.2} L {:.2} {bottom:.2} Z" fill="#7FA638" />"##,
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
                    );
                }
                body.push_str("</g>\n");

                let overlay = geometry::frame_overlay_svg(
                    *mask,
                    el.x,
                    el.y,
                    el.w,
                    el.h,
                    *corner_radius,
                    border.as_ref(),
                );
                if !overlay.is_empty() {
                    body.push_str(&overlay);
                    body.push('\n');
                }
            }
        }

        body.push_str("</g>\n");
    }

    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">
<defs>
{defs}</defs>
{body}</svg>"#
    )
}

/// Render a slide background `Fill` (solid or linear gradient) as a standalone SVG.
pub fn render_background_svg(bg: &Fill, w: f32, h: f32) -> String {
    let w = w.max(1.0);
    let h = h.max(1.0);
    match bg {
        Fill::Solid { color } => format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w:.0}" height="{h:.0}" viewBox="0 0 {w:.0} {h:.0}"><rect x="0" y="0" width="{w}" height="{h}" fill="{color}" /></svg>"#
        ),
        Fill::LinearGradient {
            from,
            to,
            angle_deg,
        } => {
            let rad = angle_deg.to_radians();
            let x2 = 50.0 + 50.0 * rad.cos();
            let y2 = 50.0 + 50.0 * rad.sin();
            let x1 = 100.0 - x2;
            let y1 = 100.0 - y2;
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w:.0}" height="{h:.0}" viewBox="0 0 {w:.0} {h:.0}">
<defs>
  <linearGradient id="bg_g" x1="{x1:.1}%" y1="{y1:.1}%" x2="{x2:.1}%" y2="{y2:.1}%">
    <stop offset="0%" stop-color="{from}" />
    <stop offset="100%" stop-color="{to}" />
  </linearGradient>
</defs>
<rect x="0" y="0" width="{w}" height="{h}" fill="url(#bg_g)" />
</svg>"#
            )
        }
    }
}

/// Render a single `Element` (Shape or ImageFrame) into a standalone transparent SVG
/// sized to `(el.w, el.h)` for crisp live-canvas rasterization.
pub fn render_single_element_svg(el: &Element, project_root: Option<&Path>) -> String {
    let mut local_el = el.clone();
    let rot = local_el.rotation;
    local_el.x = 0.0;
    local_el.y = 0.0;
    local_el.rotation = 0.0;
    local_el.opacity = 1.0;

    let mut defs = String::new();
    let mut body = String::new();

    match &local_el.kind {
        ElementKind::Shape {
            shape,
            fill,
            stroke,
            corner_radius,
        } => {
            let fill_attr = match fill {
                Fill::Solid { color } => color.clone(),
                Fill::LinearGradient {
                    from,
                    to,
                    angle_deg,
                } => {
                    let rad = angle_deg.to_radians();
                    let x2 = 50.0 + 50.0 * rad.cos();
                    let y2 = 50.0 + 50.0 * rad.sin();
                    let _ = writeln!(
                        defs,
                        r#"<linearGradient id="el_grad" x1="{:.1}%" y1="{:.1}%" x2="{x2:.1}%" y2="{y2:.1}%">
  <stop offset="0%" stop-color="{from}" />
  <stop offset="100%" stop-color="{to}" />
</linearGradient>"#,
                        100.0 - x2,
                        100.0 - y2
                    );
                    "url(#el_grad)".to_string()
                }
            };
            let pad = stroke.as_ref().map(|s| s.width).unwrap_or(0.0).max(2.0);
            let iw = (local_el.w - pad * 2.0).max(2.0);
            let ih = (local_el.h - pad * 2.0).max(2.0);
            let markup = geometry::shape_svg_markup(
                *shape,
                pad,
                pad,
                iw,
                ih,
                *corner_radius,
                &fill_attr,
                stroke.as_ref(),
            );
            body.push_str(&markup);
        }
        ElementKind::ImageFrame {
            mask,
            src,
            fit,
            focal_x,
            focal_y,
            zoom,
            corner_radius,
            border,
            ..
        } => {
            if src.is_none() {
                return geometry::frame_placeholder_svg(*mask, local_el.w, local_el.h);
            }
            let (ix, iy, iw, ih) = geometry::frame_photo_rect(*mask, 0.0, 0.0, local_el.w, local_el.h);
            let clip_svg = geometry::frame_clip_svg(*mask, 0.0, 0.0, local_el.w, local_el.h, *corner_radius);
            let _ = writeln!(defs, r#"<clipPath id="single_clip">{clip_svg}</clipPath>"#);

            let backdrop = geometry::frame_backdrop_svg(*mask, 0.0, 0.0, local_el.w, local_el.h);
            if !backdrop.is_empty() {
                body.push_str(&backdrop);
            }

            let mut placed = false;
            if let Some(src_str) = src.as_deref() {
                let img_path = if Path::new(src_str).is_absolute() {
                    PathBuf::from(src_str)
                } else if let Some(root) = project_root {
                    root.join(src_str)
                } else {
                    PathBuf::from(src_str)
                };
                if let Ok(data_uri) = encode_image_data_uri(&img_path) {
                    let par = match fit {
                        ImageFit::Cover => "xMidYMid slice",
                        ImageFit::Contain => "xMidYMid meet",
                    };
                    let z = zoom.clamp(0.5, 4.0);
                    let img_w = iw * z;
                    let img_h = ih * z;
                    let img_x = ix - (img_w - iw) * focal_x.clamp(0.0, 1.0);
                    let img_y = iy - (img_h - ih) * focal_y.clamp(0.0, 1.0);
                    let _ = writeln!(
                        body,
                        r#"<g clip-path="url(#single_clip)"><image x="{img_x:.2}" y="{img_y:.2}" width="{img_w:.2}" height="{img_h:.2}" preserveAspectRatio="{par}" href="{data_uri}" /></g>"#
                    );
                    placed = true;
                }
            }
            if !placed {
                return geometry::frame_placeholder_svg(*mask, local_el.w, local_el.h);
            }
            let overlay = geometry::frame_overlay_svg(
                *mask,
                0.0,
                0.0,
                local_el.w,
                local_el.h,
                *corner_radius,
                border.as_ref(),
            );
            body.push_str(&overlay);
        }
        _ => {}
    }

    let lw = local_el.w.max(1.0);
    let lh = local_el.h.max(1.0);
    let wrapped_body = if rot.abs() > 0.01 {
        format!(
            r#"<g transform="rotate({rot:.2} {:.2} {:.2})">{body}</g>"#,
            lw / 2.0,
            lh / 2.0
        )
    } else {
        body
    };

    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{lw:.0}" height="{lh:.0}" viewBox="0 0 {lw:.0} {lh:.0}">
<defs>{defs}</defs>
{wrapped_body}
</svg>"#
    )
}

/// Rasterize an arbitrary SVG string to PNG-encoded bytes at `(width, height)` pixels.
pub fn rasterize_svg_png(svg: &str, width: u32, height: u32) -> Result<Vec<u8>> {
    let opt = usvg_options_for_svg(svg);
    let tree = resvg::usvg::Tree::from_str(svg, &opt).context("parse SVG for rasterization")?;
    let w = width.max(1);
    let h = height.max(1);
    let mut pixmap = tiny_skia::Pixmap::new(w, h).context("allocate pixmap")?;
    let tree_size = tree.size();
    let sx = w as f32 / tree_size.width().max(1.0);
    let sy = h as f32 / tree_size.height().max(1.0);
    let transform = tiny_skia::Transform::from_scale(sx, sy);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    pixmap.encode_png().context("encode PNG")
}

/// Rasterize an arbitrary SVG string directly to straight BGRA bytes `(width, height, bgra)`
/// suitable for synchronous `gpui::RenderImage` upload (zero PNG encode/decode overhead).
pub fn rasterize_svg_bgra(svg: &str, width: u32, height: u32) -> Result<(u32, u32, Vec<u8>)> {
    let opt = usvg_options_for_svg(svg);
    let tree = resvg::usvg::Tree::from_str(svg, &opt).context("parse SVG for BGRA rasterization")?;
    let w = width.max(1);
    let h = height.max(1);
    let mut pixmap = tiny_skia::Pixmap::new(w, h).context("allocate pixmap")?;
    let tree_size = tree.size();
    let sx = w as f32 / tree_size.width().max(1.0);
    let sy = h as f32 / tree_size.height().max(1.0);
    let transform = tiny_skia::Transform::from_scale(sx, sy);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    // tiny_skia outputs premultiplied RGBA; convert in-place to straight BGRA for GPUI RenderImage
    let mut bytes = pixmap.take();
    for px in bytes.chunks_exact_mut(4) {
        let a = px[3];
        if a > 0 && a < 255 {
            let af = a as f32 / 255.0;
            px[0] = ((px[0] as f32 / af).round().min(255.0)) as u8;
            px[1] = ((px[1] as f32 / af).round().min(255.0)) as u8;
            px[2] = ((px[2] as f32 / af).round().min(255.0)) as u8;
        }
        px.swap(0, 2);
    }
    Ok((w, h, bytes))
}

fn encode_image_data_uri(path: &Path) -> Result<String> {
    let bytes = fs::read(path)?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("png")
        .to_ascii_lowercase();
    let mime = match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        _ => "image/png",
    };
    Ok(format!("data:{mime};base64,{}", BASE64.encode(bytes)))
}

fn rasterize_slide(
    deck: &Deck,
    slide: &Slide,
    project_root: Option<&Path>,
    scale: f32,
) -> Result<tiny_skia::Pixmap> {
    let svg = render_slide_svg(deck, slide, project_root);
    let opt = usvg_options_for_svg(&svg);
    let tree = resvg::usvg::Tree::from_str(&svg, &opt).context("parse generated slide SVG")?;
    let width = ((deck.width * scale).round() as u32).max(1);
    let height = ((deck.height * scale).round() as u32).max(1);
    let mut pixmap = tiny_skia::Pixmap::new(width, height).context("allocate pixmap")?;
    let transform = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Ok(pixmap)
}

/// Export a single slide to a crisp PNG file.
pub fn export_slide_png(
    deck: &Deck,
    slide_index: usize,
    project_root: Option<&Path>,
    out_path: &Path,
    scale: f32,
) -> Result<()> {
    let slide = deck
        .slides
        .get(slide_index)
        .with_context(|| format!("slide index {slide_index} out of bounds"))?;
    let pixmap = rasterize_slide(deck, slide, project_root, scale)?;
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)?;
    }
    pixmap.save_png(out_path)?;
    Ok(())
}

/// Export all slides in a deck to numbered PNG files inside `out_dir`.
pub fn export_deck_pngs(
    deck: &Deck,
    project_root: Option<&Path>,
    out_dir: &Path,
    scale: f32,
) -> Result<Vec<PathBuf>> {
    fs::create_dir_all(out_dir)?;
    let mut outputs = Vec::with_capacity(deck.slides.len());
    for i in 0..deck.slides.len() {
        let out = out_dir.join(format!("slide-{:02}.png", i + 1));
        export_slide_png(deck, i, project_root, &out, scale)?;
        outputs.push(out);
    }
    Ok(outputs)
}

/// Export all slides in a deck into a multi-page PDF document at standard 1.0x resolution.
pub fn export_deck_pdf(
    deck: &Deck,
    project_root: Option<&Path>,
    out_path: &Path,
) -> Result<()> {
    export_deck_pdf_with_scale(deck, project_root, out_path, 1.0)
}

/// Export all slides in a deck into a multi-page PDF document with a custom rasterization `scale`
/// (e.g., `ExportQuality::Low.scale_for_deck(...)` or `ExportQuality::High4K.scale_for_deck(...)`).
pub fn export_deck_pdf_with_scale(
    deck: &Deck,
    project_root: Option<&Path>,
    out_path: &Path,
    scale: f32,
) -> Result<()> {
    let mut pdf = Pdf::new();
    let catalog_id = Ref::new(1);
    let page_tree_id = Ref::new(2);
    let mut next_id = 3i32;

    let mut page_ids = Vec::with_capacity(deck.slides.len());

    // PDF page dimensions in points (72pt = 1in -> 960×540pt preserves exact aspect ratio)
    let page_w = deck.width * 0.5;
    let page_h = deck.height * 0.5;

    for slide in &deck.slides {
        let pixmap = rasterize_slide(deck, slide, project_root, scale.max(0.25))?;
        let pw = pixmap.width();
        let ph = pixmap.height();

        // Convert premultiplied RGBA to RGB for Flate-compressed PDF Image XObject
        let mut rgb = Vec::with_capacity((pw * ph * 3) as usize);
        for px in pixmap.pixels() {
            rgb.push(px.red());
            rgb.push(px.green());
            rgb.push(px.blue());
        }
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
        encoder.write_all(&rgb)?;
        let compressed = encoder.finish()?;

        let page_id = Ref::new(next_id);
        let content_id = Ref::new(next_id + 1);
        let image_id = Ref::new(next_id + 2);
        next_id += 3;
        page_ids.push(page_id);

        let mut img = pdf.image_xobject(image_id, &compressed);
        img.filter(Filter::FlateDecode);
        img.width(pw as i32);
        img.height(ph as i32);
        img.color_space().device_rgb();
        img.bits_per_component(8);
        img.finish();

        let mut content = Content::new();
        content.save_state();
        content.transform([page_w, 0.0, 0.0, page_h, 0.0, 0.0]);
        content.x_object(Name(b"Im0"));
        content.restore_state();
        pdf.stream(content_id, &content.finish());

        let mut page = pdf.page(page_id);
        page.parent(page_tree_id);
        page.media_box(Rect::new(0.0, 0.0, page_w, page_h));
        page.contents(content_id);
        page.resources().x_objects().pair(Name(b"Im0"), image_id);
        page.finish();
    }

    pdf.pages(page_tree_id)
        .kids(page_ids.iter().copied())
        .count(page_ids.len() as i32);
    pdf.catalog(catalog_id).pages(page_tree_id);

    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(out_path, pdf.finish())?;
    Ok(())
}

fn wrap_text_lines(text: &str, max_width: f32, font_size: f32) -> Vec<String> {
    let approx_chars = ((max_width / (font_size * 0.56)).floor() as usize).max(8);
    let mut out = Vec::new();
    for raw_line in text.split('\n') {
        if raw_line.is_empty() {
            out.push(String::new());
            continue;
        }
        let mut current = String::new();
        for word in raw_line.split_whitespace() {
            if current.is_empty() {
                current.push_str(word);
            } else if current.chars().count() + 1 + word.chars().count() <= approx_chars {
                current.push(' ');
                current.push_str(word);
            } else {
                out.push(current);
                current = word.to_string();
            }
        }
        if !current.is_empty() {
            out.push(current);
        }
    }
    out
}

fn escape_xml(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::History;
    use crate::storage::ProjectHandle;
    use crate::templates::starter_deck;

    #[test]
    fn deck_roundtrip_and_validation() {
        let deck = starter_deck();
        assert!(deck.validate().is_empty());
        let json = serde_json::to_string_pretty(&deck).unwrap();
        let parsed: Deck = serde_json::from_str(&json).unwrap();
        assert_eq!(deck, parsed);
    }

    #[test]
    fn storage_atomic_save_and_external_edit_detection() {
        let dir = tempfile::tempdir().unwrap();
        let (mut handle, mut deck) = ProjectHandle::open_or_create(dir.path()).unwrap();
        assert!(handle.meta_dir().join("AGENT.md").exists());
        // No external change right after save
        assert!(handle.reload_if_externally_changed().unwrap().is_none());

        // Simulate AI CLI modifying deck.deisgnr.json on disk
        deck.title = "Edited by Claude Code".into();
        fs::write(handle.deck_path(), serde_json::to_vec_pretty(&deck).unwrap()).unwrap();
        let reloaded = handle.reload_if_externally_changed().unwrap().unwrap();
        assert_eq!(reloaded.title, "Edited by Claude Code");
        // Second check sees no new change
        assert!(handle.reload_if_externally_changed().unwrap().is_none());
    }

    #[test]
    fn history_undo_redo() {
        let mut h = History::new();
        let d1 = starter_deck();
        let mut d2 = d1.clone();
        d2.title = "Updated".into();
        h.push(d1.clone());
        let undone = h.undo(d2.clone()).unwrap();
        assert_eq!(undone.title, d1.title);
        let redone = h.redo(undone).unwrap();
        assert_eq!(redone.title, "Updated");
    }

    #[test]
    fn png_and_pdf_export_produce_valid_files() {
        let dir = tempfile::tempdir().unwrap();
        let deck = starter_deck();
        let png_path = dir.path().join("slide-01.png");
        export_slide_png(&deck, 0, None, &png_path, 0.5).unwrap();
        let png_bytes = fs::read(&png_path).unwrap();
        assert_eq!(&png_bytes[0..8], b"\x89PNG\r\n\x1a\n");

        let pdf_path = dir.path().join("deck.pdf");
        export_deck_pdf(&deck, None, &pdf_path).unwrap();
        let pdf_bytes = fs::read(&pdf_path).unwrap();
        assert!(pdf_bytes.starts_with(b"%PDF-"));
        assert!(pdf_bytes.len() > 2000);
    }

    #[test]
    fn export_quality_low_and_4k_dimensions() {
        let dir = tempfile::tempdir().unwrap();
        let deck = Deck::new("Quality Test"); // 1920x1080

        assert_eq!(ExportQuality::Low.pixel_dimensions(deck.width, deck.height), (1280, 720));
        assert_eq!(ExportQuality::High1080p.pixel_dimensions(deck.width, deck.height), (1920, 1080));
        assert_eq!(ExportQuality::High4K.pixel_dimensions(deck.width, deck.height), (3840, 2160));

        let low_path = dir.path().join("low.png");
        let low_scale = ExportQuality::Low.scale_for_deck(deck.width, deck.height);
        export_slide_png(&deck, 0, None, &low_path, low_scale).unwrap();
        let (lw, lh) = image::image_dimensions(&low_path).unwrap();
        assert_eq!((lw, lh), (1280, 720));

        let uhd_path = dir.path().join("4k.png");
        let uhd_scale = ExportQuality::High4K.scale_for_deck(deck.width, deck.height);
        export_slide_png(&deck, 0, None, &uhd_path, uhd_scale).unwrap();
        let (uw, uh) = image::image_dimensions(&uhd_path).unwrap();
        assert_eq!((uw, uh), (3840, 2160));
    }

    #[test]
    fn all_shapes_and_frames_render_and_search() {
        let mut deck = Deck::new("Catalog");
        let slide = &mut deck.slides[0];
        for (i, &shape) in ShapeKind::all().iter().enumerate() {
            let (w, h) = shape.default_size();
            slide.elements.push(Element::new_shape(
                shape.label(),
                shape,
                (i % 6) as f32 * 240.0,
                (i / 6) as f32 * 160.0,
                w * 0.5,
                h * 0.5,
            ));
            let icon_svg = geometry::shape_icon_svg(shape);
            assert!(icon_svg.starts_with("<svg"));
        }
        for (i, &mask) in FrameMask::all().iter().enumerate() {
            let (w, h) = mask.default_size();
            slide.elements.push(Element::new_image_frame(
                mask.label(),
                mask,
                (i % 5) as f32 * 300.0,
                500.0,
                w * 0.4,
                h * 0.4,
            ));
            let ph_svg = geometry::frame_placeholder_svg(mask, 96.0, 96.0);
            let png = rasterize_svg_png(&ph_svg, 64, 64).unwrap();
            assert_eq!(&png[0..8], b"\x89PNG\r\n\x1a\n");
        }
        let svg = render_slide_svg(&deck, &deck.slides[0], None);
        assert!(svg.contains("<svg"));
        let png = rasterize_svg_png(&svg, 640, 360).unwrap();
        assert_eq!(&png[0..8], b"\x89PNG\r\n\x1a\n");

        // Search smoke tests
        assert!(ShapeKind::Star5.matches_query("star"));
        assert!(ShapeKind::ArrowRight.matches_query("arrow"));
        assert!(FrameMask::Phone.matches_query("iphone"));
        assert!(FrameMask::Polaroid.matches_query("photo"));
    }

    #[test]
    fn rasterize_svg_bgra_outputs_straight_bgra() {
        let red_svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8" viewBox="0 0 8 8"><rect x="0" y="0" width="8" height="8" fill="#FF0000" /></svg>"##;
        let (w, h, bgra) = rasterize_svg_bgra(red_svg, 8, 8).unwrap();
        assert_eq!((w, h), (8, 8));
        assert_eq!(bgra.len(), 8 * 8 * 4);
        // Pure red (#FF0000) in BGRA is [0, 0, 255, 255]
        assert_eq!(&bgra[0..4], &[0, 0, 255, 255]);
    }
}
