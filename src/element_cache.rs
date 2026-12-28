use deisgnr_core::{
    Deck, Element, ElementKind, Fill, FrameMask, ShapeKind, Slide, geometry, rasterize_svg_bgra,
    render_background_svg, render_single_element_svg, render_slide_svg,
};
use gpui::RenderImage;
use image::{Frame, RgbaImage};
use smallvec::SmallVec;
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::UNIX_EPOCH;

const MAX_ELEMENT_CACHE_ENTRIES: usize = 128;
const MAX_SLIDE_THUMB_CACHE_ENTRIES: usize = 64;
const MAX_LOCAL_SVG_CACHE_ENTRIES: usize = 64;

fn frame_thumb_cache() -> &'static Mutex<HashMap<FrameMask, Arc<RenderImage>>> {
    static CACHE: OnceLock<Mutex<HashMap<FrameMask, Arc<RenderImage>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn element_render_cache() -> &'static Mutex<HashMap<u64, Arc<RenderImage>>> {
    static CACHE: OnceLock<Mutex<HashMap<u64, Arc<RenderImage>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn slide_thumb_cache() -> &'static Mutex<HashMap<u64, Arc<RenderImage>>> {
    static CACHE: OnceLock<Mutex<HashMap<u64, Arc<RenderImage>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn last_slide_thumb_by_id() -> &'static Mutex<HashMap<String, Arc<RenderImage>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<RenderImage>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn in_flight_thumbs() -> &'static Mutex<HashSet<u64>> {
    static SET: OnceLock<Mutex<HashSet<u64>>> = OnceLock::new();
    SET.get_or_init(|| Mutex::new(HashSet::new()))
}

pub enum SlideThumbLookup {
    Hit(Arc<RenderImage>),
    Pending {
        fallback: Option<Arc<RenderImage>>,
        key: u64,
        pw: u32,
        ph: u32,
        should_spawn: bool,
    },
}

fn last_element_by_id() -> &'static Mutex<HashMap<String, Arc<RenderImage>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<RenderImage>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn background_cache() -> &'static Mutex<HashMap<u64, Arc<RenderImage>>> {
    static CACHE: OnceLock<Mutex<HashMap<u64, Arc<RenderImage>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn local_svg_cache() -> &'static Mutex<HashMap<u64, Arc<RenderImage>>> {
    static CACHE: OnceLock<Mutex<HashMap<u64, Arc<RenderImage>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn svg_to_render_image(svg: &str, width: u32, height: u32) -> Option<Arc<RenderImage>> {
    let (w, h, bgra) = rasterize_svg_bgra(svg, width, height).ok()?;
    let buffer = RgbaImage::from_raw(w, h, bgra)?;
    Some(Arc::new(RenderImage::new(SmallVec::from_const([
        Frame::new(buffer),
    ]))))
}

/// Returns a cached synchronous `RenderImage` for a `Fill::LinearGradient` slide background.
pub fn slide_background_image(bg: &Fill, width: f32, height: f32) -> Option<Arc<RenderImage>> {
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
    let image = svg_to_render_image(&svg, rw, rh)?;

    if let Ok(mut guard) = background_cache().lock() {
        if guard.len() >= 32 {
            guard.clear();
        }
        guard.insert(key, Arc::clone(&image));
    }
    Some(image)
}

/// O(1) non-blocking thumbnail lookup for the UI thread.
/// Never runs `render_slide_svg` or `resvg` on the UI thread; on a cache miss, returns the
/// last stale thumbnail (if any) and indicates whether the caller should spawn `render_slide_thumbnail_bg`.
#[allow(clippy::too_many_arguments)]
pub fn lookup_slide_thumbnail(
    slide: &Slide,
    deck_w: f32,
    deck_h: f32,
    thumb_w: f32,
    thumb_h: f32,
    project_root: Option<&Path>,
    slide_rev: Option<u64>,
    freeze_cache: bool,
) -> SlideThumbLookup {
    let stale_fallback = last_slide_thumb_by_id()
        .lock()
        .ok()
        .and_then(|g| g.get(&slide.id).cloned());

    if freeze_cache {
        if let Some(img) = stale_fallback {
            return SlideThumbLookup::Hit(img);
        }
    }

    let pw = ((thumb_w * 2.0).round() as u32).clamp(48, 640);
    let ph = ((thumb_h * 2.0).round() as u32).clamp(48, 640);

    let mut hasher = DefaultHasher::new();
    slide.id.hash(&mut hasher);
    deck_w.to_bits().hash(&mut hasher);
    deck_h.to_bits().hash(&mut hasher);
    pw.hash(&mut hasher);
    ph.hash(&mut hasher);
    if let Some(root) = project_root {
        root.hash(&mut hasher);
    }
    if let Some(rev) = slide_rev {
        rev.hash(&mut hasher);
    } else {
        // Stable lightweight fingerprint for Home cover cards without JSON serialization
        slide.elements.len().hash(&mut hasher);
        format!("{:?}", slide.background).hash(&mut hasher);
    }
    let key = hasher.finish();

    if let Ok(guard) = slide_thumb_cache().lock() {
        if let Some(img) = guard.get(&key) {
            return SlideThumbLookup::Hit(Arc::clone(img));
        }
    }

    let should_spawn = in_flight_thumbs()
        .lock()
        .map(|mut set| set.insert(key))
        .unwrap_or(false);

    SlideThumbLookup::Pending {
        fallback: stale_fallback,
        key,
        pw,
        ph,
        should_spawn,
    }
}

/// Runs on a background thread to rasterize a single slide thumbnail into the shared cache.
#[allow(clippy::too_many_arguments)]
pub fn render_slide_thumbnail_bg(
    key: u64,
    slide: Slide,
    deck_w: f32,
    deck_h: f32,
    pw: u32,
    ph: u32,
    project_root: Option<PathBuf>,
) -> bool {
    let slide_id = slide.id.clone();
    let mut temp_deck = Deck::new("thumb");
    temp_deck.width = deck_w;
    temp_deck.height = deck_h;
    temp_deck.slides = vec![slide];
    let svg = render_slide_svg(&temp_deck, &temp_deck.slides[0], project_root.as_deref());
    let rendered = svg_to_render_image(&svg, pw, ph);

    if let Some(image) = rendered {
        if let Ok(mut guard) = slide_thumb_cache().lock() {
            if guard.len() >= MAX_SLIDE_THUMB_CACHE_ENTRIES {
                guard.clear();
            }
            guard.insert(key, Arc::clone(&image));
        }
        if let Ok(mut guard) = last_slide_thumb_by_id().lock() {
            if guard.len() >= MAX_SLIDE_THUMB_CACHE_ENTRIES {
                guard.clear();
            }
            guard.insert(slide_id, image);
        }
        if let Ok(mut set) = in_flight_thumbs().lock() {
            set.remove(&key);
        }
        true
    } else {
        if let Ok(mut set) = in_flight_thumbs().lock() {
            set.remove(&key);
        }
        false
    }
}

/// Returns a cached Canva-style sky/cloud/hills thumbnail `RenderImage` for `mask`.
pub fn frame_thumbnail(mask: FrameMask) -> Option<Arc<RenderImage>> {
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
    let image = svg_to_render_image(&svg, tw, th)?;

    if let Ok(mut guard) = frame_thumb_cache().lock() {
        guard.insert(mask, Arc::clone(&image));
    }
    Some(image)
}

/// Synchronously rasterize and cache a local `.svg` file into a `RenderImage` so it paints
/// immediately on Frame 0 with zero async GPUI loading flash.
pub fn local_svg_image(path: &Path, display_w: f32, display_h: f32) -> Option<Arc<RenderImage>> {
    let dw = display_w.max(1.0);
    let dh = display_h.max(1.0);
    let max_px = 1024.0_f32;
    let pixel_scale = (2.0_f32).min(max_px / dw.max(dh));
    let qw = ((dw * pixel_scale).round() as u32).clamp(16, 1024);
    let qh = ((dh * pixel_scale).round() as u32).clamp(16, 1024);

    let mtime_ns = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);

    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    mtime_ns.hash(&mut hasher);
    qw.hash(&mut hasher);
    qh.hash(&mut hasher);
    let key = hasher.finish();

    if let Ok(guard) = local_svg_cache().lock() {
        if let Some(img) = guard.get(&key) {
            return Some(Arc::clone(img));
        }
    }

    let svg_str = std::fs::read_to_string(path).ok()?;
    let image = svg_to_render_image(&svg_str, qw, qh)?;

    if let Ok(mut guard) = local_svg_cache().lock() {
        if guard.len() >= MAX_LOCAL_SVG_CACHE_ENTRIES {
            guard.clear();
        }
        guard.insert(key, Arc::clone(&image));
    }
    Some(image)
}

/// Returns a cached synchronous `RenderImage` for any complex `Shape` or `ImageFrame` on the live canvas.
/// When `freeze_resize` is true, stretches the last cached texture for `el.id` in O(1) until mouse-up.
pub fn rasterized_element_image(
    el: &Element,
    display_w: f32,
    display_h: f32,
    project_root: Option<&Path>,
    freeze_resize: bool,
) -> Option<Arc<RenderImage>> {
    if freeze_resize {
        if let Ok(guard) = last_element_by_id().lock() {
            if let Some(img) = guard.get(&el.id) {
                return Some(Arc::clone(img));
            }
        }
    }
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
    let image = svg_to_render_image(&svg, qw, qh)?;

    if let Ok(mut guard) = element_render_cache().lock() {
        if guard.len() >= MAX_ELEMENT_CACHE_ENTRIES {
            guard.clear();
        }
        guard.insert(key, Arc::clone(&image));
    }
    if let Ok(mut guard) = last_element_by_id().lock() {
        if guard.len() >= MAX_ELEMENT_CACHE_ENTRIES {
            guard.clear();
        }
        guard.insert(el.id.clone(), Arc::clone(&image));
    }
    Some(image)
}

/// Pre-warm gradient backgrounds, complex shapes, masked frames, and local `.svg` images
/// for a slide on a background thread so flipping to that slide renders instantaneously.
pub fn prewarm_slide(
    slide: &Slide,
    deck_w: f32,
    deck_h: f32,
    stage_scale: f32,
    project_root: &Path,
) {
    if matches!(slide.background, Fill::LinearGradient { .. }) {
        let _ = slide_background_image(&slide.background, deck_w, deck_h);
    }
    let scale = stage_scale.max(0.2);
    for el in &slide.elements {
        if !el.visible {
            continue;
        }
        let w = el.w * scale;
        let h = el.h * scale;
        match &el.kind {
            ElementKind::Shape { shape, fill, .. } => {
                let needs_svg = !matches!(
                    shape,
                    ShapeKind::Rect
                        | ShapeKind::RoundedRect
                        | ShapeKind::Pill
                        | ShapeKind::Ellipse
                        | ShapeKind::Line
                ) || matches!(fill, Fill::LinearGradient { .. })
                    || el.rotation.abs() > 0.01;
                if needs_svg {
                    let _ = rasterized_element_image(el, w, h, Some(project_root), false);
                }
            }
            ElementKind::ImageFrame { mask, src, .. } => {
                let is_simple_mask = matches!(
                    mask,
                    FrameMask::Rect
                        | FrameMask::RoundedRect
                        | FrameMask::Circle
                        | FrameMask::Squircle
                        | FrameMask::Arch
                        | FrameMask::Pill
                );
                let resolved = src.as_deref().map(|s| {
                    let p = Path::new(s);
                    if p.is_absolute() {
                        p.to_path_buf()
                    } else {
                        project_root.join(p)
                    }
                });
                let exists = resolved.as_ref().is_some_and(|p| p.exists());
                if !exists || !is_simple_mask {
                    let _ = rasterized_element_image(el, w, h, Some(project_root), false);
                } else if let Some(p) = resolved {
                    if p.extension()
                        .and_then(|e| e.to_str())
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("svg"))
                    {
                        let _ = local_svg_image(&p, w, h);
                    }
                }
            }
            _ => {}
        }
    }
}
