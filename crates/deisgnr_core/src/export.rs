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

fn font_database() -> &'static resvg::usvg::fontdb::Database {
    static DB: OnceLock<resvg::usvg::fontdb::Database> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = resvg::usvg::fontdb::Database::new();
        db.load_system_fonts();
        db
    })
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
                let stroke_attr = stroke
                    .as_ref()
                    .map(|s| format!(r#" stroke="{}" stroke-width="{:.2}""#, s.color, s.width))
                    .unwrap_or_default();

                match shape {
                    ShapeKind::Rect => {
                        let _ = writeln!(
                            body,
                            r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{:.2}" fill="{fill_attr}"{stroke_attr} />"#,
                            el.x, el.y, el.w, el.h, corner_radius
                        );
                    }
                    ShapeKind::Pill => {
                        let r = el.h.min(el.w) / 2.0;
                        let _ = writeln!(
                            body,
                            r#"<rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" rx="{r:.2}" fill="{fill_attr}"{stroke_attr} />"#,
                            el.x, el.y, el.w, el.h
                        );
                    }
                    ShapeKind::Ellipse => {
                        let _ = writeln!(
                            body,
                            r#"<ellipse cx="{cx:.2}" cy="{cy:.2}" rx="{:.2}" ry="{:.2}" fill="{fill_attr}"{stroke_attr} />"#,
                            el.w / 2.0,
                            el.h / 2.0
                        );
                    }
                    ShapeKind::Line => {
                        let stroke_color = stroke
                            .as_ref()
                            .map(|s| s.color.as_str())
                            .unwrap_or("#171717");
                        let sw = stroke.as_ref().map(|s| s.width).unwrap_or(2.0);
                        let _ = writeln!(
                            body,
                            r#"<line x1="{:.2}" y1="{cy:.2}" x2="{:.2}" y2="{cy:.2}" stroke="{stroke_color}" stroke-width="{sw:.2}" stroke-linecap="round" />"#,
                            el.x,
                            el.x + el.w
                        );
                    }
                }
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
                placeholder_label,
            } => {
                let clip_id = format!("clip_frame_{idx}");
                let shape_svg = frame_mask_svg(*mask, el.x, el.y, el.w, el.h, *corner_radius);
                let _ = writeln!(defs, r#"<clipPath id="{clip_id}">{shape_svg}</clipPath>"#);

                // Soft surface fill inside frame
                let _ = writeln!(
                    body,
                    r##"<g clip-path="url(#{clip_id})"><rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" fill="#F0F1F2" />"##,
                    el.x, el.y, el.w, el.h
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
                        let iw = el.w * z;
                        let ih = el.h * z;
                        let ix = el.x - (iw - el.w) * focal_x.clamp(0.0, 1.0);
                        let iy = el.y - (ih - el.h) * focal_y.clamp(0.0, 1.0);
                        let _ = writeln!(
                            body,
                            r#"<image x="{ix:.2}" y="{iy:.2}" width="{iw:.2}" height="{ih:.2}" preserveAspectRatio="{par}" href="{data_uri}" />"#
                        );
                        placed_image = true;
                    }
                }

                if !placed_image {
                    // Subtle minimal placeholder pattern
                    let _ = writeln!(
                        body,
                        r##"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#E5E5E5" stroke-width="1.5" />"##,
                        el.x,
                        el.y,
                        el.x + el.w,
                        el.y + el.h
                    );
                    let _ = writeln!(
                        body,
                        r##"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="#E5E5E5" stroke-width="1.5" />"##,
                        el.x + el.w,
                        el.y,
                        el.x,
                        el.y + el.h
                    );
                    let escaped = escape_xml(placeholder_label);
                    let _ = writeln!(
                        body,
                        r##"<text x="{cx:.2}" y="{cy:.2}" fill="#737373" font-family="Helvetica Neue, Arial, sans-serif" font-size="22" font-weight="500" text-anchor="middle">{escaped}</text>"##
                    );
                }
                body.push_str("</g>\n");

                if let Some(stroke) = border {
                    let outline = frame_mask_outline_svg(
                        *mask,
                        el.x,
                        el.y,
                        el.w,
                        el.h,
                        *corner_radius,
                        &stroke.color,
                        stroke.width,
                    );
                    body.push_str(&outline);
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

fn frame_mask_svg(mask: FrameMask, x: f32, y: f32, w: f32, h: f32, radius: f32) -> String {
    match mask {
        FrameMask::Rect => format!(r#"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" />"#),
        FrameMask::RoundedRect => format!(
            r#"<rect x="{x:.2}" y="{y:.2}" width="{w:.2}" height="{h:.2}" rx="{radius:.2}" />"#
        ),
        FrameMask::Circle => {
            let r = w.min(h) / 2.0;
            format!(
                r#"<circle cx="{:.2}" cy="{:.2}" r="{r:.2}" />"#,
                x + w / 2.0,
                y + h / 2.0
            )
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
    }
}

#[allow(clippy::too_many_arguments)]
fn frame_mask_outline_svg(
    mask: FrameMask,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    color: &str,
    stroke_width: f32,
) -> String {
    let base = frame_mask_svg(mask, x, y, w, h, radius);
    base.replace(
        " />",
        &format!(r#" fill="none" stroke="{color}" stroke-width="{stroke_width:.2}" />"#),
    )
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
    let mut opt = resvg::usvg::Options::default();
    opt.fontdb = std::sync::Arc::new(font_database().clone());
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

/// Export all slides in a deck into a multi-page 16:9 PDF document.
pub fn export_deck_pdf(
    deck: &Deck,
    project_root: Option<&Path>,
    out_path: &Path,
) -> Result<()> {
    let mut pdf = Pdf::new();
    let catalog_id = Ref::new(1);
    let page_tree_id = Ref::new(2);
    let mut next_id = 3i32;

    let mut page_ids = Vec::with_capacity(deck.slides.len());

    // PDF page dimensions in points (72pt = 1in -> 960×540pt preserves exact 16:9)
    let page_w = deck.width * 0.5;
    let page_h = deck.height * 0.5;

    for slide in &deck.slides {
        let pixmap = rasterize_slide(deck, slide, project_root, 1.0)?;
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
}
