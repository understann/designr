use crate::canvas;
use crate::design::{Palette, components, shadow, tokens};
use crate::workspace::{DeisgnrWorkspace, InputFocus};
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px, prelude::FluentBuilder,
};

/// Bottom-middle horizontal slide filmstrip with real miniature slide previews + footer zoom/count bar.
pub fn render_bottom_slide_strip(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let active_slide = ws.active_slide;
    let total = ws.deck.slides.len();
    let thumb_h = 74.0;
    let thumb_w = (thumb_h * (ws.deck.width / ws.deck.height.max(1.0)))
        .clamp(48.0, 144.0)
        .round();

    let cards = ws.deck.slides.iter().enumerate().map(|(i, slide)| {
        let selected = i == active_slide;

        div()
            .id(("bottom-slide-card", i))
            .w(px(thumb_w))
            .h(px(thumb_h))
            .flex_shrink_0()
            .rounded(px(8.0))
            .border_2()
            .border_color(if selected {
                Palette::selection_blue()
            } else {
                Palette::border()
            })
            .when(selected, |d| d.shadow(shadow::xs()))
            .hover(|s| {
                s.border_color(if selected {
                    Palette::selection_blue()
                } else {
                    Palette::muted_foreground()
                })
            })
            .cursor_pointer()
            .overflow_hidden()
            .relative()
            .on_click(cx.listener(move |ws, _, window, cx| {
                ws.focus_handle.focus(window, cx);
                ws.input_focus = InputFocus::SlideStrip;
                ws.active_slide = i;
                ws.select_element(None);
                ws.prewarm_adjacent_slides(cx);
                cx.notify();
            }))
            .child(canvas::render_slide_thumbnail_async(
                ws,
                slide,
                ws.deck.width,
                ws.deck.height,
                thumb_w,
                thumb_h,
                Some(&ws.handle.root),
                Some(ws.slide_rev(&slide.id)),
                ws.drag.is_some(),
                cx,
            ))
            // Slide index badge in bottom-left corner
            .child(
                div()
                    .absolute()
                    .left(px(5.0))
                    .bottom(px(4.0))
                    .px(px(5.0))
                    .py(px(1.0))
                    .rounded(px(4.0))
                    .bg(if selected {
                        Palette::selection_blue()
                    } else {
                        tokens::alpha(Palette::primary(), 0.72)
                    })
                    .text_size(px(9.5))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(Palette::primary_foreground())
                    .child(format!("{}", i + 1)),
            )
    });

    div()
        .w_full()
        .bg(Palette::background())
        .border_t_1()
        .border_color(Palette::border())
        .flex()
        .flex_col()
        // Horizontal scrollable slide strip (justify_start avoids clipping Slide 1 when overflowing)
        .child(
            div()
                .id("bottom-slides-scroll")
                .w_full()
                .px(px(16.0))
                .py(px(10.0))
                .overflow_x_scroll()
                .flex()
                .items_center()
                .justify_start()
                .gap(px(10.0))
                .children(cards)
                // Add Slide "+" card
                .child(
                    div()
                        .id("bottom-add-slide")
                        .w(px(56.0))
                        .h(px(thumb_h))
                        .flex_shrink_0()
                        .rounded(px(8.0))
                        .bg(Palette::secondary())
                        .border_1()
                        .border_color(Palette::border())
                        .hover(|s| s.border_color(Palette::selection_blue()))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(20.0))
                        .text_color(Palette::muted_foreground())
                        .on_click(cx.listener(|ws, _, _, cx| {
                            ws.add_slide();
                            cx.notify();
                        }))
                        .child("+"),
                ),
        )
        // Compact footer utility bar
        .child(
            div()
                .h(px(32.0))
                .w_full()
                .px(px(14.0))
                .border_t_1()
                .border_color(Palette::border())
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(Palette::muted_foreground())
                                .child(format!(
                                    "Slide {} / {} · {}",
                                    active_slide + 1,
                                    total,
                                    ws.active_slide().name
                                )),
                        )
                        .when(total > 1, |d| {
                            d.child(
                                components::ghost_button("footer-del-slide", "Delete Slide", false)
                                    .h(px(22.0))
                                    .text_size(px(11.0))
                                    .text_color(Palette::destructive())
                                    .on_click(cx.listener(|ws, _, _, cx| {
                                        ws.delete_active_slide();
                                        cx.notify();
                                    })),
                            )
                        }),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            components::ghost_button("zoom-out", "−", false)
                                .h(px(22.0))
                                .on_click(cx.listener(|ws, _, _, cx| {
                                    ws.zoom = (ws.zoom - 0.1).clamp(0.5, 1.8);
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(Palette::muted_foreground())
                                .w(px(38.0))
                                .flex()
                                .justify_center()
                                .child(format!("{}%", (ws.zoom * 100.0).round() as i32)),
                        )
                        .child(
                            components::ghost_button("zoom-in", "+", false)
                                .h(px(22.0))
                                .on_click(cx.listener(|ws, _, _, cx| {
                                    ws.zoom = (ws.zoom + 0.1).clamp(0.5, 1.8);
                                    cx.notify();
                                })),
                        ),
                ),
        )
}
