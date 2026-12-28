use deisgnr_core::{
    Element, ElementKind, FrameMask, geometry, rasterize_svg_png, render_single_element_svg,
};
use gpui::{Image, ImageFormat};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

const MAX_ELEMENT_CACHE_ENTRIES: usize = 96;

fn frame_thumb_cache() -> &'static Mutex<HashMap<FrameMask, Arc<Image>>> {
    static CACHE: OnceLock<Mutex<HashMap<FrameMask, Arc<Image>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn element_render_cache() -> &'static Mutex<HashMap<u64, Arc<Image>>> {
    static CACHE: OnceLock<Mutex<HashMap<u64, Arc<Image>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Returns a cached Canva-style sky/cloud/hills thumbnail `Image` for `mask`.
pub fn frame_thumbnail(mask: FrameMask) -> Option<Arc<Image>> {
    if let Ok(guard) = frame_thumb_cache().lock() {
        if let Some(img) = guard.get(&mask) {
            return Some(Arc::clone(img));
        }
    }

    let (dw, dh) = mask.default_size();
    let max_dim = 128.0_f32;
    let scale = (max_dim / dw.max(dh)).min(1.0);
    let tw = (dw * scale).round().clamp(44.0, max_dim) as u32;
    let th = (dh * scale).round().clamp(44.0, max_dim) as u32;

    let svg = geometry::frame_placeholder_svg(mask, tw as f32, th as f32);
    let png = rasterize_svg_png(&svg, tw, th).ok()?;
    let image = Arc::new(Image::from_bytes(ImageFormat::Png, png));

    if let Ok(mut guard) = frame_thumb_cache().lock() {
        guard.insert(mask, Arc::clone(&image));
    }
    Some(image)
}

/// Returns a cached rasterized `Image` for any complex `Shape` or `ImageFrame` on the live canvas.
pub fn rasterized_element_image(
    el: &Element,
    display_w: f32,
    display_h: f32,
    project_root: Option<&Path>,
) -> Option<Arc<Image>> {
    // Quantize pixel size to 16px steps so smooth resizing doesn't thrash rasterization
    let qw = (((display_w * 2.0).round() as u32).clamp(32, 1024) + 15) / 16 * 16;
    let qh = (((display_h * 2.0).round() as u32).clamp(32, 1024) + 15) / 16 * 16;

    let mut hasher = DefaultHasher::new();
    el.id.hash(&mut hasher);
    qw.hash(&mut hasher);
    qh.hash(&mut hasher);
    if let Some(root) = project_root {
        root.hash(&mut hasher);
    }
    match &el.kind {
        ElementKind::Shape {
            shape,
            fill,
            stroke,
            corner_radius,
        } => {
            0u8.hash(&mut hasher);
            shape.hash(&mut hasher);
            format!("{fill:?}").hash(&mut hasher);
            format!("{stroke:?}").hash(&mut hasher);
            corner_radius.to_bits().hash(&mut hasher);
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
            1u8.hash(&mut hasher);
            mask.hash(&mut hasher);
            src.hash(&mut hasher);
            format!("{fit:?}").hash(&mut hasher);
            focal_x.to_bits().hash(&mut hasher);
            focal_y.to_bits().hash(&mut hasher);
            zoom.to_bits().hash(&mut hasher);
            corner_radius.to_bits().hash(&mut hasher);
            format!("{border:?}").hash(&mut hasher);
        }
        _ => return None,
    }
    let key = hasher.finish();

    if let Ok(guard) = element_render_cache().lock() {
        if let Some(img) = guard.get(&key) {
            return Some(Arc::clone(img));
        }
    }

    let svg = render_single_element_svg(el, project_root);
    let png = rasterize_svg_png(&svg, qw, qh).ok()?;
    let image = Arc::new(Image::from_bytes(ImageFormat::Png, png));

    if let Ok(mut guard) = element_render_cache().lock() {
        if guard.len() >= MAX_ELEMENT_CACHE_ENTRIES {
            guard.clear();
        }
        guard.insert(key, Arc::clone(&image));
    }
    Some(image)
}
