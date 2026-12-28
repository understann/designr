use crate::design::{Palette, shadow, tokens};
use crate::element_cache;
use crate::workspace::{
    DeisgnrWorkspace, DragMode, DraggedLocalImage, InputFocus, ResizeHandle, is_supported_image,
};
use deisgnr_core::{Element, ElementKind, Fill, FrameMask, ImageFit, ShapeKind, TextAlign};
use gpui::{
    Context, ExternalPaths, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ObjectFit, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, StyledImage, div, img, px, prelude::FluentBuilder,
};

pub fn render_stage(ws: &DeisgnrWorkspace, cx: &mut Context<DeisgnrWorkspace>) -> impl IntoElement {
    let scale = ws.stage_scale;
    let stage_w = ws.deck.width * scale;
    let stage_h = ws.deck.height * scale;
    let slide = ws.active_slide();

    let bg_color = match &slide.background {
        Fill::Solid { color } => tokens::parse_hex(color),
        Fill::LinearGradient { from, .. } => tokens::parse_hex(from),
    };
    let bg_grad_img = matches!(slide.background, Fill::LinearGradient { .. })
        .then(|| {
            element_cache::slide_background_image(&slide.background, ws.deck.width, ws.deck.height)
        })
        .flatten();

    let selected_id = ws.selected_id.clone();
    let hovered_id = ws.hovered_id.clone();
    let resizing_id = match &ws.drag {
        Some(DragMode::Resize { element_id, .. }) => Some(element_id.clone()),
        _ => None,
    };
    let inline_editing = ws.input_focus == InputFocus::InlineText;

    let elements: Vec<_> = slide
        .elements
        .iter()
        .filter(|e| e.visible)
        .map(|el| {
            let is_selected = selected_id.as_deref() == Some(el.id.as_str());
            let is_hovered = hovered_id.as_deref() == Some(el.id.as_str());
            let is_resizing = resizing_id.as_deref() == Some(el.id.as_str());
            render_element(
                el,
                scale,
                is_selected,
                is_hovered,
                is_resizing,
                is_selected && inline_editing,
                &ws.handle,
                cx,
            )
        })
        .collect();

    let snap_x_line = ws.snap_x.map(|sx| {
        div()
            .absolute()
            .left(px(sx * scale))
            .top(px(0.0))
            .w(px(1.0))
            .h(px(stage_h))
            .bg(Palette::canvas_outline())
    });

    let snap_y_line = ws.snap_y.map(|sy| {
        div()
            .absolute()
            .left(px(0.0))
            .top(px(sy * scale))
            .w(px(stage_w))
            .h(px(1.0))
            .bg(Palette::canvas_outline())
    });

    div()
        .id("canvas-desk")
        .flex_1()
        .w_full()
        .overflow_hidden()
        .flex()
        .items_center()
        .justify_center()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|ws, _, window, cx| {
                ws.focus_handle.focus(window, cx);
                ws.input_focus = InputFocus::Canvas;
                ws.select_element(None);
                cx.notify();
            }),
        )
        .on_mouse_move(cx.listener(|ws, ev: &MouseMoveEvent, _, cx| {
            let Some(drag) = ws.drag.clone() else {
                return;
            };
            let inv = 1.0 / ws.stage_scale.max(0.05);
            let deck_w = ws.deck.width;
            let deck_h = ws.deck.height;

            match drag {
                DragMode::Move {
                    element_id,
                    start_mouse,
                    orig_x,
                    orig_y,
                    moved,
                } => {
                    let raw_dx = f32::from(ev.position.x - start_mouse.x);
                    let raw_dy = f32::from(ev.position.y - start_mouse.y);
                    // Require a 4px drag threshold so normal clicks never jitter or shift elements
                    if !moved {
                        if raw_dx.hypot(raw_dy) < 4.0 {
                            return;
                        }
                        ws.history.push(ws.deck.clone());
                        if let Some(DragMode::Move { moved: m, .. }) = &mut ws.drag {
                            *m = true;
                        }
                    }

                    let dx = raw_dx * inv;
                    let dy = raw_dy * inv;
                    let mut nx = orig_x + dx;
                    let mut ny = orig_y + dy;
                    let mut snap_x = None;
                    let mut snap_y = None;

                    if let Some(el) = ws.active_slide_mut().element_by_id_mut(&element_id) {
                        // Magnetic center-snap guides (within 14px in logical slide space)
                        let cx_el = nx + el.w / 2.0;
                        let cy_el = ny + el.h / 2.0;
                        if (cx_el - deck_w / 2.0).abs() < 14.0 {
                            nx = deck_w / 2.0 - el.w / 2.0;
                            snap_x = Some(deck_w / 2.0);
                        }
                        if (cy_el - deck_h / 2.0).abs() < 14.0 {
                            ny = deck_h / 2.0 - el.h / 2.0;
                            snap_y = Some(deck_h / 2.0);
                        }
                        el.x = nx.round();
                        el.y = ny.round();
                    }
                    ws.snap_x = snap_x;
                    ws.snap_y = snap_y;
                    cx.notify();
                }
                DragMode::Resize {
                    element_id,
                    handle,
                    start_mouse,
                    orig_x,
                    orig_y,
                    orig_w,
                    orig_h,
                } => {
                    let dx = f32::from(ev.position.x - start_mouse.x) * inv;
                    let dy = f32::from(ev.position.y - start_mouse.y) * inv;
                    if let Some(el) = ws.active_slide_mut().element_by_id_mut(&element_id) {
                        match handle {
                            ResizeHandle::BottomRight => {
                                el.w = (orig_w + dx).max(36.0).round();
                                el.h = (orig_h + dy).max(24.0).round();
                            }
                            ResizeHandle::BottomLeft => {
                                let nw = (orig_w - dx).max(36.0).round();
                                el.x = (orig_x + (orig_w - nw)).round();
                                el.w = nw;
                                el.h = (orig_h + dy).max(24.0).round();
                            }
                            ResizeHandle::TopRight => {
                                el.w = (orig_w + dx).max(36.0).round();
                                let nh = (orig_h - dy).max(24.0).round();
                                el.y = (orig_y + (orig_h - nh)).round();
                                el.h = nh;
                            }
                            ResizeHandle::TopLeft => {
                                let nw = (orig_w - dx).max(36.0).round();
                                let nh = (orig_h - dy).max(24.0).round();
                                el.x = (orig_x + (orig_w - nw)).round();
                                el.y = (orig_y + (orig_h - nh)).round();
                                el.w = nw;
                                el.h = nh;
                            }
                            ResizeHandle::Right => {
                                el.w = (orig_w + dx).max(36.0).round();
                            }
                            ResizeHandle::Left => {
                                let nw = (orig_w - dx).max(36.0).round();
                                el.x = (orig_x + (orig_w - nw)).round();
                                el.w = nw;
                            }
                        }
                    }
                    cx.notify();
                }
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|ws, _: &MouseUpEvent, _, cx| {
                if let Some(drag) = ws.drag.take() {
                    ws.snap_x = None;
                    ws.snap_y = None;
                    let did_mutate = match drag {
                        DragMode::Move { moved, .. } => moved,
                        DragMode::Resize { .. } => true,
                    };
                    if did_mutate {
                        ws.record_and_save();
                    }
                    cx.notify();
                }
            }),
        )
        .child(
            // 16:9 Slide Stage Paper (also accepts Finder & in-app image drops)
            div()
                .id("slide-stage")
                .w(px(stage_w))
                .h(px(stage_h))
                .bg(bg_color)
                .rounded(px(6.0))
                .shadow(shadow::slide_paper())
                .relative()
                .overflow_hidden()
                .drag_over::<DraggedLocalImage>(|s, _, _, _| {
                    s.border_2().border_color(Palette::selection_blue())
                })
                .drag_over::<ExternalPaths>(|s, _, _, _| {
                    s.border_2().border_color(Palette::selection_blue())
                })
                .on_drop(cx.listener(|ws, dragged: &DraggedLocalImage, _, cx| {
                    ws.place_local_image_into_frame(&dragged.0, None);
                    cx.notify();
                }))
                .on_drop(cx.listener(|ws, paths: &ExternalPaths, _, cx| {
                    if let Some(p) = paths.paths().iter().find(|p| is_supported_image(p)) {
                        ws.place_local_image_into_frame(p, None);
                        cx.notify();
                    }
                }))
                .when_some(bg_grad_img, |d, grad| {
                    d.child(
                        div()
                            .absolute()
                            .inset_0()
                            .child(img(grad).size_full().object_fit(ObjectFit::Fill)),
                    )
                })
                .children(elements)
                .when_some(snap_x_line, |d, line| d.child(line))
                .when_some(snap_y_line, |d, line| d.child(line)),
        )
}

/// Renders a pixel-accurate miniature thumbnail of a slide asynchronously without blocking the UI thread.
/// On a cache miss, displays the stale thumbnail (if any) or slide background color while rasterizing on
/// GPUI's background executor, then smoothly swaps in on completion.
#[allow(clippy::too_many_arguments)]
pub fn render_slide_thumbnail_async(
    ws: &DeisgnrWorkspace,
    slide: &deisgnr_core::Slide,
    deck_w: f32,
    deck_h: f32,
    thumb_w: f32,
    thumb_h: f32,
    project_root: Option<&std::path::Path>,
    slide_rev: Option<u64>,
    freeze_cache: bool,
    cx: &mut Context<DeisgnrWorkspace>,
) -> gpui::Div {
    let bg_color = match &slide.background {
        Fill::Solid { color } => tokens::parse_hex(color),
        Fill::LinearGradient { from, .. } => tokens::parse_hex(from),
    };

    let image = match element_cache::lookup_slide_thumbnail(
        slide,
        deck_w,
        deck_h,
        thumb_w,
        thumb_h,
        project_root,
        slide_rev,
        freeze_cache,
    ) {
        element_cache::SlideThumbLookup::Hit(img) => Some(img),
        element_cache::SlideThumbLookup::Pending {
            fallback,
            key,
            pw,
            ph,
            should_spawn,
        } => {
            if should_spawn {
                ws.spawn_slide_thumb_render(
                    key,
                    slide.clone(),
                    deck_w,
                    deck_h,
                    pw,
                    ph,
                    project_root.map(|p| p.to_path_buf()),
                    cx,
                );
            }
            fallback
        }
    };

    if let Some(rendered) = image {
        return div()
            .w(px(thumb_w))
            .h(px(thumb_h))
            .bg(bg_color)
            .overflow_hidden()
            .child(img(rendered).size_full().object_fit(ObjectFit::Fill));
    }

    div()
        .w(px(thumb_w))
        .h(px(thumb_h))
        .bg(bg_color)
        .overflow_hidden()
}

/// Clean, non-interactive 16:9 slide renderer for full-window Present Mode.
pub fn render_present_stage(
    ws: &DeisgnrWorkspace,
    stage_w: f32,
    stage_h: f32,
    scale: f32,
) -> impl IntoElement {
    let slide = ws.active_slide();
    let bg_color = match &slide.background {
        Fill::Solid { color } => tokens::parse_hex(color),
        Fill::LinearGradient { from, .. } => tokens::parse_hex(from),
    };
    let bg_grad_img = matches!(slide.background, Fill::LinearGradient { .. })
        .then(|| {
            element_cache::slide_background_image(&slide.background, ws.deck.width, ws.deck.height)
        })
        .flatten();

    let elements: Vec<_> = slide
        .elements
        .iter()
        .filter(|e| e.visible)
        .map(|el| {
            let x = el.x * scale;
            let y = el.y * scale;
            let w = el.w * scale;
            let h = el.h * scale;
            let content = render_element_visual(el, scale, w, h, false, false, &ws.handle);
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(w))
                .h(px(h))
                .opacity(el.opacity.clamp(0.0, 1.0))
                .child(content)
        })
        .collect();

    div()
        .id("present-slide-stage")
        .w(px(stage_w))
        .h(px(stage_h))
        .bg(bg_color)
        .rounded(px(4.0))
        .shadow(shadow::slide_paper())
        .relative()
        .overflow_hidden()
        .when_some(bg_grad_img, |d, grad| {
            d.child(
                div()
                    .absolute()
                    .inset_0()
                    .child(img(grad).size_full().object_fit(ObjectFit::Fill)),
            )
        })
        .children(elements)
}

fn render_element_visual(
    el: &Element,
    scale: f32,
    w: f32,
    h: f32,
    inline_editing: bool,
    freeze_resize: bool,
    handle: &deisgnr_core::ProjectHandle,
) -> gpui::Div {
    match &el.kind {
        ElementKind::Text {
            content,
            font_family,
            font_size,
            font_weight,
            color,
            align,
            line_height,
            ..
        } => {
            let weight = match *font_weight {
                0..=450 => gpui::FontWeight::NORMAL,
                451..=600 => gpui::FontWeight::MEDIUM,
                601..=699 => gpui::FontWeight::SEMIBOLD,
                _ => gpui::FontWeight::BOLD,
            };
            let display_text = if inline_editing {
                format!("{content}|")
            } else {
                content.clone()
            };
            // Scale strictly linearly with stage_scale so opening/closing sidebars never reflows text
            let scaled_fs = (font_size * scale).max(1.0);
            let scaled_lh = (scaled_fs * line_height.max(0.8)).max(1.0);
            let mut inner = div()
                .size_full()
                .font_family(font_family.clone())
                .text_size(px(scaled_fs))
                .font_weight(weight)
                .text_color(tokens::parse_hex(color))
                .line_height(px(scaled_lh))
                .overflow_hidden();

            inner = match align {
                TextAlign::Left => inner.text_left(),
                TextAlign::Center => inner.text_center(),
                TextAlign::Right => inner.text_right(),
            };
            inner.child(display_text)
        }
        ElementKind::Shape {
            shape,
            fill,
            stroke,
            corner_radius,
        } => {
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
                if let Some(rendered) = element_cache::rasterized_element_image(
                    el,
                    w,
                    h,
                    Some(&handle.root),
                    freeze_resize,
                ) {
                    return div()
                        .w(px(w))
                        .h(px(h))
                        .overflow_hidden()
                        .child(img(rendered).w(px(w)).h(px(h)).object_fit(ObjectFit::Fill));
                }
            }
            let bg = match fill {
                Fill::Solid { color } => tokens::parse_hex(color),
                Fill::LinearGradient { from, .. } => tokens::parse_hex(from),
            };
            let mut box_el = div().size_full().bg(bg);
            match shape {
                ShapeKind::Rect => {
                    box_el = box_el.rounded(px(*corner_radius * scale));
                }
                ShapeKind::RoundedRect => {
                    box_el = box_el.rounded(px((w.min(h) * 0.18).max(*corner_radius * scale)));
                }
                ShapeKind::Pill => {
                    box_el = box_el.rounded(px(w.min(h) / 2.0));
                }
                ShapeKind::Ellipse => {
                    box_el = box_el.rounded(px(w.max(h) / 2.0));
                }
                ShapeKind::Line => {
                    let line_h = stroke
                        .as_ref()
                        .map(|s| (s.width * scale).max(1.0))
                        .unwrap_or((2.0 * scale).max(1.0));
                    box_el = div()
                        .w_full()
                        .h(px(line_h))
                        .mt(px((h - line_h).max(0.0) / 2.0))
                        .bg(stroke
                            .as_ref()
                            .map(|s| tokens::parse_hex(&s.color))
                            .unwrap_or_else(Palette::foreground));
                }
                _ => {}
            }
            if let Some(st) = stroke {
                if !matches!(shape, ShapeKind::Line) {
                    box_el = box_el
                        .border(px((st.width * scale).max(0.5)))
                        .border_color(tokens::parse_hex(&st.color));
                }
            }
            box_el
        }
        ElementKind::Badge {
            label,
            bg,
            fg,
            border,
            radius,
        } => div()
            .size_full()
            .rounded(px(*radius * scale))
            .bg(tokens::parse_hex(bg))
            .border_1()
            .border_color(tokens::parse_hex(border))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px((18.0 * scale).max(1.0)))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(tokens::parse_hex(fg))
            .child(label.clone()),
        ElementKind::ImageFrame {
            mask,
            src,
            fit,
            corner_radius,
            border,
            ..
        } => {
            let resolved_path = src
                .as_deref()
                .map(|s| handle.resolve_asset_path(s))
                .filter(|p| p.exists());

            let is_simple_mask = matches!(
                mask,
                FrameMask::Rect
                    | FrameMask::RoundedRect
                    | FrameMask::Circle
                    | FrameMask::Squircle
                    | FrameMask::Arch
                    | FrameMask::Pill
            );

            // Empty frames show Canva-style sky/cloud/hills art; complex masks use SVG rasterized clipping
            if resolved_path.is_none() || !is_simple_mask {
                if let Some(rendered) = element_cache::rasterized_element_image(
                    el,
                    w,
                    h,
                    Some(&handle.root),
                    freeze_resize,
                ) {
                    return div()
                        .w(px(w))
                        .h(px(h))
                        .overflow_hidden()
                        .child(img(rendered).w(px(w)).h(px(h)).object_fit(ObjectFit::Fill));
                }
            }

            let mut frame = div()
                .size_full()
                .overflow_hidden()
                .bg(tokens::parse_hex("#E6F2FF"))
                .flex()
                .items_center()
                .justify_center()
                .relative();

            frame = match mask {
                FrameMask::Rect => frame,
                FrameMask::RoundedRect => frame.rounded(px(*corner_radius * scale)),
                FrameMask::Circle | FrameMask::Pill => frame.rounded(px(w.min(h) / 2.0)),
                FrameMask::Squircle => {
                    frame.rounded(px((w.min(h) * 0.28).max(*corner_radius * scale)))
                }
                FrameMask::Arch => {
                    let r = px((w / 2.0).min(h));
                    frame.rounded_tl(r).rounded_tr(r)
                }
                _ => frame,
            };

            if let Some(st) = border {
                frame = frame.border_1().border_color(tokens::parse_hex(&st.color));
            }

            if let Some(img_path) = resolved_path {
                let obj_fit = match fit {
                    ImageFit::Cover => ObjectFit::Cover,
                    ImageFit::Contain => ObjectFit::Contain,
                };
                let is_svg = img_path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("svg"));
                if is_svg {
                    if let Some(rendered) = element_cache::local_svg_image(&img_path, w, h) {
                        return frame.child(img(rendered).size_full().object_fit(obj_fit));
                    }
                }
                frame.child(img(img_path).size_full().object_fit(obj_fit))
            } else {
                frame
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_element(
    el: &Element,
    scale: f32,
    selected: bool,
    hovered: bool,
    is_resizing: bool,
    inline_editing: bool,
    handle: &deisgnr_core::ProjectHandle,
    cx: &mut Context<DeisgnrWorkspace>,
) -> gpui::AnyElement {
    let x = el.x * scale;
    let y = el.y * scale;
    let w = el.w * scale;
    let h = el.h * scale;
    let id_str = el.id.clone();
    let orig_x = el.x;
    let orig_y = el.y;
    let orig_w = el.w;
    let orig_h = el.h;
    let is_text = matches!(el.kind, ElementKind::Text { .. });

    let content = render_element_visual(el, scale, w, h, inline_editing, is_resizing, handle);

    let id_for_down = id_str.clone();
    let id_for_hover = id_str.clone();
    let is_image_frame = matches!(el.kind, ElementKind::ImageFrame { .. });
    let id_for_drop_in = id_str.clone();
    let id_for_drop_ext = id_str.clone();

    let accent = Palette::canvas_outline();
    let outline_color = if inline_editing {
        Palette::success()
    } else {
        accent
    };

    let make_corner = |tag: &'static str,
                       rh: ResizeHandle,
                       cx: &mut Context<DeisgnrWorkspace>|
     -> gpui::Stateful<gpui::Div> {
        let id_c = id_str.clone();
        let mut h_div = div()
            .id(SharedString::from(format!("rsz-{tag}-{id_c}")))
            .absolute()
            .w(px(10.0))
            .h(px(10.0))
            .rounded(px(5.0))
            .bg(tokens::parse_hex("#FFFFFF"))
            .border(px(1.5))
            .border_color(accent)
            .shadow(shadow::xs());
        h_div = match rh {
            ResizeHandle::TopLeft => h_div.left(px(-5.0)).top(px(-5.0)).cursor_nwse_resize(),
            ResizeHandle::TopRight => h_div.right(px(-5.0)).top(px(-5.0)).cursor_nesw_resize(),
            ResizeHandle::BottomLeft => h_div.left(px(-5.0)).bottom(px(-5.0)).cursor_nesw_resize(),
            ResizeHandle::BottomRight => h_div.right(px(-5.0)).bottom(px(-5.0)).cursor_nwse_resize(),
            _ => h_div,
        };
        h_div.on_mouse_down(
            MouseButton::Left,
            cx.listener(move |ws, ev: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                ws.history.push(ws.deck.clone());
                ws.drag = Some(DragMode::Resize {
                    element_id: id_c.clone(),
                    handle: rh,
                    start_mouse: ev.position,
                    orig_x,
                    orig_y,
                    orig_w,
                    orig_h,
                });
                cx.notify();
            }),
        )
    };

    let make_side = |tag: &'static str,
                     rh: ResizeHandle,
                     cx: &mut Context<DeisgnrWorkspace>|
     -> gpui::Stateful<gpui::Div> {
        let id_c = id_str.clone();
        let pill_h = (h * 0.45).clamp(12.0, 20.0);
        let top_offset = (h - pill_h) * 0.5;
        let mut s_div = div()
            .id(SharedString::from(format!("rsz-{tag}-{id_c}")))
            .absolute()
            .top(px(top_offset))
            .w(px(6.0))
            .h(px(pill_h))
            .rounded(px(3.0))
            .bg(tokens::parse_hex("#FFFFFF"))
            .border(px(1.5))
            .border_color(accent)
            .shadow(shadow::xs())
            .cursor_ew_resize();
        s_div = match rh {
            ResizeHandle::Left => s_div.left(px(-3.0)),
            ResizeHandle::Right => s_div.right(px(-3.0)),
            _ => s_div,
        };
        s_div.on_mouse_down(
            MouseButton::Left,
            cx.listener(move |ws, ev: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                ws.history.push(ws.deck.clone());
                ws.drag = Some(DragMode::Resize {
                    element_id: id_c.clone(),
                    handle: rh,
                    start_mouse: ev.position,
                    orig_x,
                    orig_y,
                    orig_w,
                    orig_h,
                });
                cx.notify();
            }),
        )
    };

    let show_handles = selected && !inline_editing;
    let handles: Vec<gpui::AnyElement> = if show_handles {
        vec![
            make_corner("tl", ResizeHandle::TopLeft, cx).into_any_element(),
            make_corner("tr", ResizeHandle::TopRight, cx).into_any_element(),
            make_corner("bl", ResizeHandle::BottomLeft, cx).into_any_element(),
            make_corner("br", ResizeHandle::BottomRight, cx).into_any_element(),
            make_side("l", ResizeHandle::Left, cx).into_any_element(),
            make_side("r", ResizeHandle::Right, cx).into_any_element(),
        ]
    } else {
        Vec::new()
    };

    div()
        .id(SharedString::from(format!("el-{}", el.id)))
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(h))
        .opacity(el.opacity.clamp(0.0, 1.0))
        .cursor(if inline_editing {
            gpui::CursorStyle::IBeam
        } else {
            gpui::CursorStyle::OpenHand
        })
        .on_hover(cx.listener(move |ws, is_over: &bool, _, cx| {
            if *is_over {
                if ws.hovered_id.as_deref() != Some(id_for_hover.as_str()) {
                    ws.hovered_id = Some(id_for_hover.clone());
                    cx.notify();
                }
            } else if ws.hovered_id.as_deref() == Some(id_for_hover.as_str()) {
                ws.hovered_id = None;
                cx.notify();
            }
        }))
        .when(is_image_frame, |d| {
            d.drag_over::<DraggedLocalImage>(|s, _, _, _| {
                s.border_2().border_color(Palette::canvas_outline())
            })
            .drag_over::<ExternalPaths>(|s, _, _, _| {
                s.border_2().border_color(Palette::canvas_outline())
            })
            .on_drop(cx.listener(move |ws, dragged: &DraggedLocalImage, _, cx| {
                cx.stop_propagation();
                ws.place_local_image_into_frame(&dragged.0, Some(&id_for_drop_in));
                cx.notify();
            }))
            .on_drop(cx.listener(move |ws, paths: &ExternalPaths, _, cx| {
                cx.stop_propagation();
                if let Some(p) = paths.paths().iter().find(|p| is_supported_image(p)) {
                    ws.place_local_image_into_frame(p, Some(&id_for_drop_ext));
                    cx.notify();
                }
            }))
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |ws, ev: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                ws.focus_handle.focus(window, cx);
                ws.select_element(Some(id_for_down.clone()));
                if is_text && ev.click_count >= 2 {
                    ws.input_focus = InputFocus::InlineText;
                    ws.drag = None;
                } else {
                    ws.input_focus = InputFocus::Canvas;
                    ws.drag = Some(DragMode::Move {
                        element_id: id_for_down.clone(),
                        start_mouse: ev.position,
                        orig_x,
                        orig_y,
                        moved: false,
                    });
                }
                cx.notify();
            }),
        )
        .child(content)
        // Zero-shift absolute outline overlay (hover & selected states never affect content layout)
        .when(hovered || selected, |d| {
            d.child(
                div()
                    .absolute()
                    .inset(px(-1.5))
                    .border(px(1.5))
                    .border_color(outline_color),
            )
        })
        // Canva-style 4 corner circles + 2 side pill handles when selected
        .children(handles)
        .into_any_element()
}
