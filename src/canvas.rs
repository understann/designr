use crate::design::{Palette, shadow, tokens};
use crate::element_cache;
use crate::workspace::{DeisgnrWorkspace, DragMode, DraggedLocalImage, InputFocus, is_supported_image};
use deisgnr_core::{Element, ElementKind, Fill, FrameMask, ImageFit, ShapeKind, TextAlign};
use gpui::{
    Context, ExternalPaths, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ObjectFit, ParentElement, SharedString, Styled, StyledImage, div,
    img, px, prelude::FluentBuilder,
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

    let selected_id = ws.selected_id.clone();
    let inline_editing = ws.input_focus == InputFocus::InlineText;

    let elements: Vec<_> = slide
        .elements
        .iter()
        .filter(|e| e.visible)
        .map(|el| {
            let is_selected = selected_id.as_deref() == Some(el.id.as_str());
            render_element(
                el,
                scale,
                is_selected,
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
            .bg(Palette::selection_blue())
    });

    let snap_y_line = ws.snap_y.map(|sy| {
        div()
            .absolute()
            .left(px(0.0))
            .top(px(sy * scale))
            .w(px(stage_w))
            .h(px(1.0))
            .bg(Palette::selection_blue())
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
                } => {
                    let dx = f32::from(ev.position.x - start_mouse.x) * inv;
                    let dy = f32::from(ev.position.y - start_mouse.y) * inv;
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
                    start_mouse,
                    orig_w,
                    orig_h,
                } => {
                    let dx = f32::from(ev.position.x - start_mouse.x) * inv;
                    let dy = f32::from(ev.position.y - start_mouse.y) * inv;
                    if let Some(el) = ws.active_slide_mut().element_by_id_mut(&element_id) {
                        el.w = (orig_w + dx).max(48.0).round();
                        el.h = (orig_h + dy).max(32.0).round();
                    }
                    cx.notify();
                }
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|ws, _: &MouseUpEvent, _, cx| {
                if ws.drag.take().is_some() {
                    ws.snap_x = None;
                    ws.snap_y = None;
                    ws.record_and_save();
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
                .children(elements)
                .when_some(snap_x_line, |d, line| d.child(line))
                .when_some(snap_y_line, |d, line| d.child(line)),
        )
}

/// Renders a crisp, real-detail miniature 16:9 thumbnail of a slide (real scaled text,
/// shapes, badges, and clipped local ImageFrame photos) for the bottom slide strip and Home cards.
pub fn render_slide_thumbnail(
    slide: &deisgnr_core::Slide,
    deck_w: f32,
    deck_h: f32,
    thumb_w: f32,
    thumb_h: f32,
    project_root: Option<&std::path::Path>,
) -> gpui::Div {
    let scale = (thumb_w / deck_w.max(1.0)).min(thumb_h / deck_h.max(1.0));
    let bg_color = match &slide.background {
        Fill::Solid { color } => tokens::parse_hex(color),
        Fill::LinearGradient { from, .. } => tokens::parse_hex(from),
    };

    let children = slide.elements.iter().filter(|e| e.visible).map(|el| {
        let x = el.x * scale;
        let y = el.y * scale;
        let w = (el.w * scale).max(2.0);
        let h = (el.h * scale).max(2.0);

        let inner = match &el.kind {
            ElementKind::Text {
                content,
                font_family,
                font_size,
                font_weight,
                color,
                align,
                ..
            } => {
                let weight = match *font_weight {
                    0..=450 => gpui::FontWeight::NORMAL,
                    451..=600 => gpui::FontWeight::MEDIUM,
                    601..=699 => gpui::FontWeight::SEMIBOLD,
                    _ => gpui::FontWeight::BOLD,
                };
                let px_size = (font_size * scale).max(3.5);
                let mut t = div()
                    .size_full()
                    .font_family(font_family.clone())
                    .text_size(px(px_size))
                    .line_height(px((px_size * 1.14).max(4.2)))
                    .font_weight(weight)
                    .text_color(tokens::parse_hex(color))
                    .overflow_hidden();
                t = match align {
                    TextAlign::Left => t.text_left(),
                    TextAlign::Center => t.text_center(),
                    TextAlign::Right => t.text_right(),
                };
                t.child(content.clone())
            }
            ElementKind::Shape {
                shape,
                fill,
                stroke,
                corner_radius,
            } => {
                if !matches!(
                    shape,
                    ShapeKind::Rect
                        | ShapeKind::RoundedRect
                        | ShapeKind::Pill
                        | ShapeKind::Ellipse
                        | ShapeKind::Line
                ) {
                    if let Some(rendered) =
                        element_cache::rasterized_element_image(el, w, h, project_root)
                    {
                        return div()
                            .absolute()
                            .left(px(x))
                            .top(px(y))
                            .w(px(w))
                            .h(px(h))
                            .opacity(el.opacity.clamp(0.0, 1.0))
                            .child(img(rendered).size_full().object_fit(ObjectFit::Fill));
                    }
                }
                let bg = match fill {
                    Fill::Solid { color } => tokens::parse_hex(color),
                    Fill::LinearGradient { from, .. } => tokens::parse_hex(from),
                };
                let mut box_el = div().size_full().bg(bg);
                match shape {
                    ShapeKind::Rect => box_el = box_el.rounded(px(*corner_radius * scale)),
                    ShapeKind::RoundedRect => {
                        box_el = box_el.rounded(px((w.min(h) * 0.18).max(*corner_radius * scale)))
                    }
                    ShapeKind::Pill => box_el = box_el.rounded(px(w.min(h) / 2.0)),
                    ShapeKind::Ellipse => box_el = box_el.rounded(px(w.max(h) / 2.0)),
                    ShapeKind::Line => {
                        box_el = div()
                            .w_full()
                            .h(px(1.0))
                            .mt(px(h / 2.0))
                            .bg(stroke
                                .as_ref()
                                .map(|s| tokens::parse_hex(&s.color))
                                .unwrap_or_else(Palette::foreground));
                    }
                    _ => {}
                }
                if let Some(st) = stroke {
                    if !matches!(shape, ShapeKind::Line) {
                        box_el = box_el.border_1().border_color(tokens::parse_hex(&st.color));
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
                .overflow_hidden()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px((18.0 * scale).max(3.2)))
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
                let is_simple_mask = matches!(
                    mask,
                    FrameMask::Rect
                        | FrameMask::RoundedRect
                        | FrameMask::Circle
                        | FrameMask::Squircle
                        | FrameMask::Arch
                        | FrameMask::Pill
                );
                let resolved = src.as_deref().and_then(|s| {
                    let p = std::path::PathBuf::from(s);
                    let full = if p.is_absolute() {
                        p
                    } else if let Some(root) = project_root {
                        root.join(p)
                    } else {
                        p
                    };
                    full.exists().then_some(full)
                });

                if !is_simple_mask || resolved.is_none() {
                    if let Some(rendered) =
                        element_cache::rasterized_element_image(el, w, h, project_root)
                    {
                        div()
                            .size_full()
                            .child(img(rendered).size_full().object_fit(ObjectFit::Fill))
                    } else {
                        div().size_full().bg(tokens::parse_hex("#EAECEF"))
                    }
                } else {
                    let mut frame = div()
                        .size_full()
                        .overflow_hidden()
                        .bg(tokens::parse_hex("#EAECEF"));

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

                    if let Some(img_path) = resolved {
                        let obj_fit = match fit {
                            ImageFit::Cover => ObjectFit::Cover,
                            ImageFit::Contain => ObjectFit::Contain,
                        };
                        frame.child(img(img_path).size_full().object_fit(obj_fit))
                    } else {
                        frame
                    }
                }
            }
        };

        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(w))
            .h(px(h))
            .opacity(el.opacity.clamp(0.0, 1.0))
            .child(inner)
    });

    div()
        .w(px(thumb_w))
        .h(px(thumb_h))
        .bg(bg_color)
        .relative()
        .overflow_hidden()
        .children(children)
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

    let elements: Vec<_> = slide
        .elements
        .iter()
        .filter(|e| e.visible)
        .map(|el| {
            let x = el.x * scale;
            let y = el.y * scale;
            let w = el.w * scale;
            let h = el.h * scale;
            let content = render_element_visual(el, scale, w, h, false, &ws.handle);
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
        .children(elements)
}

fn render_element_visual(
    el: &Element,
    scale: f32,
    w: f32,
    h: f32,
    inline_editing: bool,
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
            let mut inner = div()
                .size_full()
                .font_family(font_family.clone())
                .text_size(px((font_size * scale).max(9.0)))
                .font_weight(weight)
                .text_color(tokens::parse_hex(color))
                .line_height(px((font_size * scale * 1.18).max(11.0)))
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
            if !matches!(
                shape,
                ShapeKind::Rect
                    | ShapeKind::RoundedRect
                    | ShapeKind::Pill
                    | ShapeKind::Ellipse
                    | ShapeKind::Line
            ) {
                if let Some(rendered) =
                    element_cache::rasterized_element_image(el, w, h, Some(&handle.root))
                {
                    return div()
                        .size_full()
                        .child(img(rendered).size_full().object_fit(ObjectFit::Fill));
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
                    box_el = div()
                        .w_full()
                        .h(px(2.0))
                        .mt(px(h / 2.0))
                        .bg(stroke
                            .as_ref()
                            .map(|s| tokens::parse_hex(&s.color))
                            .unwrap_or_else(Palette::foreground));
                }
                _ => {}
            }
            if let Some(st) = stroke {
                if !matches!(shape, ShapeKind::Line) {
                    box_el = box_el.border_1().border_color(tokens::parse_hex(&st.color));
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
            .text_size(px((18.0 * scale).max(9.0)))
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
                if let Some(rendered) =
                    element_cache::rasterized_element_image(el, w, h, Some(&handle.root))
                {
                    return div()
                        .size_full()
                        .child(img(rendered).size_full().object_fit(ObjectFit::Fill));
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
                frame.child(img(img_path).size_full().object_fit(obj_fit))
            } else {
                frame
            }
        }
    }
}

fn render_element(
    el: &Element,
    scale: f32,
    selected: bool,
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

    let content = render_element_visual(el, scale, w, h, inline_editing, handle);

    let id_for_down = id_str.clone();
    let id_for_resize = id_str.clone();
    let is_image_frame = matches!(el.kind, ElementKind::ImageFrame { .. });
    let id_for_drop_in = id_str.clone();
    let id_for_drop_ext = id_str.clone();

    div()
        .id(SharedString::from(format!("el-{}", el.id)))
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(h))
        .opacity(el.opacity.clamp(0.0, 1.0))
        .cursor_grab()
        .when(is_image_frame, |d| {
            d.drag_over::<DraggedLocalImage>(|s, _, _, _| {
                s.border_2().border_color(Palette::selection_blue())
            })
            .drag_over::<ExternalPaths>(|s, _, _, _| {
                s.border_2().border_color(Palette::selection_blue())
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
                    ws.history.push(ws.deck.clone());
                    ws.drag = Some(DragMode::Move {
                        element_id: id_for_down.clone(),
                        start_mouse: ev.position,
                        orig_x,
                        orig_y,
                    });
                }
                cx.notify();
            }),
        )
        .child(content)
        // Selection bounding box & bottom-right resize handle
        .when(selected, |d| {
            d.border_2()
                .border_color(if inline_editing {
                    Palette::success()
                } else {
                    Palette::selection_blue()
                })
                .child(
                    div()
                        .id(SharedString::from(format!("resize-br-{id_for_resize}")))
                        .absolute()
                        .right(px(-6.0))
                        .bottom(px(-6.0))
                        .w(px(12.0))
                        .h(px(12.0))
                        .rounded(px(6.0))
                        .bg(Palette::popover())
                        .border_2()
                        .border_color(Palette::selection_blue())
                        .cursor_nwse_resize()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |ws, ev: &MouseDownEvent, _, cx| {
                                cx.stop_propagation();
                                ws.history.push(ws.deck.clone());
                                ws.drag = Some(DragMode::Resize {
                                    element_id: id_for_resize.clone(),
                                    start_mouse: ev.position,
                                    orig_w,
                                    orig_h,
                                });
                                cx.notify();
                            }),
                        ),
                )
        })
        .into_any_element()
}
