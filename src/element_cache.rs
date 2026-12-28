use deisgnr_core::{
    Deck, Element, ElementKind, Fill, FrameMask, Slide, geometry, rasterize_svg_png,
    render_background_svg, render_single_element_svg, render_slide_svg,
};
use gpui::{Image, ImageFormat};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

const MAX_ELEMENT_CACHE_ENTRIES: usize = 96;
const MAX_SLIDE_THUMB_CACHE_ENTRIES: usize = 64;

fn frame_thumb_cache() -> &'static Mutex<HashMap<FrameMask, Arc<Image>>> {
    static CACHE: OnceLock<Mutex<HashMap<FrameMask, Arc<Image>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn element_render_cache() -> &'static Mutex<HashMap<u64, Arc<Image>>> {
    static CACHE: OnceLock<Mutex<HashMap<u64, Arc<Image>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn slide_thumb_cache() -> &'static Mutex<HashMap<u64, Arc<Image>>> {
    static CACHE: OnceLock<Mutex<HashMap<u64, Arc<Image>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn background_cache() -> &'static Mutex<HashMap<u64, Arc<Image>>> {
    static CACHE: OnceLock<Mutex<HashMap<u64, Arc<Image>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Returns a cached rasterized `Image` for a `Fill::LinearGradient` slide background.
pub fn slide_background_image(bg: &Fill, width: f32, height: f32) -> Option<Arc<Image>> {
    let mut hasher = DefaultHasher::new();
    format!("{bg:?}").hash(&mut hasher);
    let aspect = ((width / height.max(1.0)) * 100.0).round() as i32;
    aspect.hash(&mut hasher);
    let key = hasher.finish();

    if let Ok(guard) = background_cache().lock() {
        if let Some(img) = guard.get(&key) {
            return Some(Arc::clone(img));
        }
    }

    let rw = 320u32;
    let rh = ((320.0 * height / width.max(1.0)).round() as u32).clamp(64, 640);
    let svg = render_background_svg(bg, rw as f32, rh as f32);
    let png = rasterize_svg_png(&svg, rw, rh).ok()?;
    let image = Arc::new(Image::from_bytes(ImageFormat::Png, png));

    if let Ok(mut guard) = background_cache().lock() {
        if guard.len() >= 32 {
            guard.clear();
        }
        guard.insert(key, Arc::clone(&image));
    }
    Some(image)
}

/// Returns a cached pixel-accurate 2× Retina thumbnail `Image` of `slide` rendered via `render_slide_svg`.
pub fn slide_thumbnail_image(
    slide: &Slide,
    deck_w: f32,
    deck_h: f32,
    thumb_w: f32,
    thumb_h: f32,
    project_root: Option<&Path>,
) -> Option<Arc<Image>> {
    let pw = ((thumb_w * 2.0).round() as u32).clamp(48, 640);
    let ph = ((thumb_h * 2.0).round() as u32).clamp(48, 640);

    let mut hasher = DefaultHasher::new();
    deck_w.to_bits().hash(&mut hasher);
    deck_h.to_bits().hash(&mut hasher);
    pw.hash(&mut hasher);
    ph.hash(&mut hasher);
    if let Some(root) = project_root {
        root.hash(&mut hasher);
    }
    if let Ok(json) = serde_json::to_string(slide) {
        json.hash(&mut hasher);
    }
    let key = hasher.finish();

    if let Ok(guard) = slide_thumb_cache().lock() {
        if let Some(img) = guard.get(&key) {
            return Some(Arc::clone(img));
        }
    }

    let mut temp_deck = Deck::new("thumb");
    temp_deck.width = deck_w;
    temp_deck.height = deck_h;
    temp_deck.slides = vec![slide.clone()];
    let svg = render_slide_svg(&temp_deck, &temp_deck.slides[0], project_root);
    let png = rasterize_svg_png(&svg, pw, ph).ok()?;
    let image = Arc::new(Image::from_bytes(ImageFormat::Png, png));

    if let Ok(mut guard) = slide_thumb_cache().lock() {
        if guard.len() >= MAX_SLIDE_THUMB_CACHE_ENTRIES {
            guard.clear();
        }
        guard.insert(key, Arc::clone(&image));
    }
    Some(image)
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
    // Scale uniformly to <= 1024px on the longest edge so aspect ratio is preserved exactly
    let dw = display_w.max(1.0);
    let dh = display_h.max(1.0);
    let max_px = 1024.0_f32;
    let pixel_scale = (2.0_f32).min(max_px / dw.max(dh));
    let qw = ((dw * pixel_scale).round() as u32).clamp(16, 1024);
    let qh = ((dh * pixel_scale).round() as u32).clamp(16, 1024);

    let mut hasher = DefaultHasher::new();
    el.id.hash(&mut hasher);
    el.rotation.to_bits().hash(&mut hasher);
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
