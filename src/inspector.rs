use crate::design::{Icon, Palette, components, geo, icon, shadow, tokens};
use crate::workspace::{AiMode, DeisgnrWorkspace, InputFocus, TopDropdown};
use deisgnr_core::{ElementKind, FrameMask, ImageFit, TextAlign};
use gpui::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px, prelude::FluentBuilder,
};
use web_time::Instant;

const FONT_FAMILIES: &[&str] = &[
    "SF Pro Display",
    "SF Pro Text",
    "Helvetica Neue",
    "Avenir Next",
    "Georgia",
    "Futura",
    "SF Mono",
    "Menlo",
];

const FONT_SIZE_PRESETS: &[f32] = &[
    18.0, 24.0, 28.0, 32.0, 40.0, 48.0, 56.0, 64.0, 72.0, 84.0, 96.0, 120.0,
];

/// Compact, space-efficient floating contextual action bar directly above the 16:9 slide stage.
/// Uses a single current-color swatch (opens left Color Picker panel), Font Family dropdown,
/// typeable + dropdown Font Size combo, and compact Frame Mask dropdown.
pub fn render_top_contextual_bar(
    ws: &DeisgnrWorkspace,
    now: Instant,
    cx: &mut Context<DeisgnrWorkspace>,
) -> Option<impl IntoElement> {
    let el = ws.selected_element()?;
    let id = el.id.clone();
    let progress = ws.inspector_anim.progress(now);
    let (_, dy) = ws.inspector_anim.offset_px(now);
    let current_color = ws.selected_color_hex();
    let dropdown = ws.top_dropdown;

    Some(
        div()
            .id("top-contextual-wrapper")
            .absolute()
            .top(px(12.0 + dy))
            .left(px(12.0))
            .right(px(12.0))
            .opacity(progress)
            .flex()
            .flex_col()
            .items_center()
            .gap(px(6.0))
            // Primary compact pill
            .child(
                div()
                    .id("top-contextual-pill")
                    .px(px(10.0))
                    .py(px(5.0))
                    .rounded(geo::radius_control())
                    .bg(Palette::popover())
                    .shadow(shadow::popover())
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|_, _, _, cx| {
                            cx.stop_propagation();
                        }),
                    )
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    // Ask AI shortcut
                    .child(
                        div()
                            .id("ctx-ask-ai")
                            .h(px(28.0))
                            .px(px(9.0))
                            .rounded(geo::radius_row())
                            .hover(|s| s.bg(Palette::accent_hover()))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .on_click(cx.listener(|ws, _, window, cx| {
                                ws.top_dropdown = TopDropdown::None;
                                ws.ai_slide.set_open(true);
                                ws.ai_mode = AiMode::Chat;
                                ws.focus_handle.focus(window, cx);
                                ws.input_focus = InputFocus::Prompt;
                                cx.notify();
                            }))
                            .child(icon(Icon::Sparkles, 13.0, Palette::selection_blue()))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(Palette::selection_blue())
                                    .child("Ask AI"),
                            ),
                    )
                    .child(div().w(px(1.0)).h(px(18.0)).bg(Palette::border()))
                    // Element-specific compact controls
                    .child(render_kind_controls(ws, el, id.clone(), &current_color, cx))
                    .child(div().w(px(1.0)).h(px(18.0)).bg(Palette::border()))
                    // Duplicate + Delete (layer reordering lives in the Layers panel)
                    .child(
                        components::ghost_button("insp-dup", "Dup", false).on_click(cx.listener(
                            |ws, _, _, cx| {
                                ws.duplicate_selected();
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        components::ghost_button("insp-del", "Del", false)
                            .text_color(Palette::destructive())
                            .on_click(cx.listener(|ws, _, _, cx| {
                                ws.delete_selected();
                                cx.notify();
                            })),
                    ),
            )
            // Active dropdown popover (Font Family, Font Size presets, or Frame Mask)
            .when(dropdown != TopDropdown::None, |d| {
                d.child(render_active_dropdown(el, id, dropdown, cx))
            }),
    )
}

fn color_trigger(current_color: &str, cx: &mut Context<DeisgnrWorkspace>) -> impl IntoElement {
    div()
        .id("ctx-color-trigger")
        .h(px(30.0))
        .px(px(8.0))
        .rounded(geo::radius_row())
        .hover(|s| s.bg(Palette::accent_hover()))
        .cursor_pointer()
        .on_click(cx.listener(|ws, _, _, cx| {
            ws.open_color_picker();
            cx.notify();
        }))
        .flex()
        .items_center()
        .gap(px(5.0))
        .child(
            div()
                .w(px(18.0))
                .h(px(18.0))
                .rounded(px(9.0))
                .bg(tokens::parse_hex(current_color))
                .border_1()
                .border_color(Palette::border()),
        )
        .child(
            div()
                .text_size(px(11.5))
                .text_color(Palette::muted_foreground())
                .child("Color"),
        )
}

fn render_kind_controls(
    ws: &DeisgnrWorkspace,
    el: &deisgnr_core::Element,
    id: String,
    current_color: &str,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let mut row = div().flex().items_center().gap(px(5.0));

    match &el.kind {
        ElementKind::Text {
            font_family,
            font_size,
            font_weight,
            align,
            ..
        } => {
            let id_dec = id.clone();
            let id_inc = id.clone();
            let id_wt = id.clone();
            let next_wt = if *font_weight >= 700 { 400 } else { 700 };
            let cur_align = *align;
            let size_focused = ws.input_focus == InputFocus::FontSize;
            let size_display = if size_focused {
                format!("{}|", ws.font_size_draft)
            } else {
                format!("{}", font_size.round() as i32)
            };
            let cur_size = font_size.round() as i32;

            row = row
                // Font Family dropdown trigger
                .child(
                    components::outline_button("ctx-font-family", format!("{font_family} ▾"))
                        .on_click(cx.listener(|ws, _, _, cx| {
                            ws.top_dropdown = if ws.top_dropdown == TopDropdown::FontFamily {
                                TopDropdown::None
                            } else {
                                TopDropdown::FontFamily
                            };
                            cx.notify();
                        })),
                )
                // Compact Font Size combo: [ − | 92 ▾ | + ] (typeable + dropdown)
                .child(
                    div()
                        .h(px(30.0))
                        .rounded(geo::radius_row())
                        .bg(Palette::popover())
                        .border_1()
                        .border_color(if size_focused {
                            Palette::selection_blue()
                        } else {
                            Palette::input()
                        })
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .id("txt-dec")
                                .w(px(24.0))
                                .h_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(|s| s.bg(Palette::accent_hover()))
                                .text_size(px(12.0))
                                .text_color(Palette::foreground())
                                .on_click(cx.listener(move |ws, _, _, cx| {
                                    ws.mutate_deck(|ws| {
                                        if let Some(el) =
                                            ws.active_slide_mut().element_by_id_mut(&id_dec)
                                        {
                                            if let ElementKind::Text { font_size, .. } =
                                                &mut el.kind
                                            {
                                                *font_size = (*font_size - 4.0).max(10.0);
                                            }
                                        }
                                    });
                                    cx.notify();
                                }))
                                .child("−"),
                        )
                        .child(
                            div()
                                .id("txt-size-input")
                                .w(px(46.0))
                                .h_full()
                                .border_l_1()
                                .border_r_1()
                                .border_color(Palette::border())
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_text()
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(Palette::foreground())
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |ws, _, window, cx| {
                                        cx.stop_propagation();
                                        ws.focus_handle.focus(window, cx);
                                        ws.input_focus = InputFocus::FontSize;
                                        ws.font_size_draft = format!("{cur_size}");
                                        ws.top_dropdown = TopDropdown::FontSize;
                                        cx.notify();
                                    }),
                                )
                                .child(size_display),
                        )
                        .child(
                            div()
                                .id("txt-inc")
                                .w(px(24.0))
                                .h_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(|s| s.bg(Palette::accent_hover()))
                                .text_size(px(12.0))
                                .text_color(Palette::foreground())
                                .on_click(cx.listener(move |ws, _, _, cx| {
                                    ws.mutate_deck(|ws| {
                                        if let Some(el) =
                                            ws.active_slide_mut().element_by_id_mut(&id_inc)
                                        {
                                            if let ElementKind::Text { font_size, .. } =
                                                &mut el.kind
                                            {
                                                *font_size = (*font_size + 4.0).min(240.0);
                                            }
                                        }
                                    });
                                    cx.notify();
                                }))
                                .child("+"),
                        ),
                )
                // Current Color circle (opens left Color Picker)
                .child(color_trigger(current_color, cx))
                // Bold, Align, Inline Edit
                .child(
                    components::ghost_button("txt-bold", "B", *font_weight >= 700)
                        .font_weight(gpui::FontWeight::BOLD)
                        .on_click(cx.listener(move |ws, _, _, cx| {
                            ws.mutate_deck(|ws| {
                                if let Some(el) = ws.active_slide_mut().element_by_id_mut(&id_wt) {
                                    if let ElementKind::Text { font_weight, .. } = &mut el.kind {
                                        *font_weight = next_wt;
                                    }
                                }
                            });
                            cx.notify();
                        })),
                )
                // Segmented icon alignment control (Left / Center / Right)
                .child(
                    div()
                        .h(px(30.0))
                        .p(px(2.0))
                        .rounded(geo::radius_row())
                        .bg(Palette::secondary())
                        .flex()
                        .items_center()
                        .gap(px(2.0))
                        .children(
                            [
                                (TextAlign::Left, Icon::AlignLeft, "txt-al-left"),
                                (TextAlign::Center, Icon::AlignCenter, "txt-al-center"),
                                (TextAlign::Right, Icon::AlignRight, "txt-al-right"),
                            ]
                            .into_iter()
                            .map(|(target_align, ic, btn_id)| {
                                let active = cur_align == target_align;
                                let id_c = id.clone();
                                div()
                                    .id(btn_id)
                                    .w(px(26.0))
                                    .h(px(26.0))
                                    .rounded(px(6.0))
                                    .bg(if active {
                                        Palette::popover()
                                    } else {
                                        gpui::transparent_black()
                                    })
                                    .when(active, |d| d.shadow(shadow::xs()))
                                    .hover(|s| {
                                        s.bg(if active {
                                            Palette::popover()
                                        } else {
                                            Palette::accent_hover()
                                        })
                                    })
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .on_click(cx.listener(move |ws, _, _, cx| {
                                        ws.mutate_deck(|ws| {
                                            if let Some(el) =
                                                ws.active_slide_mut().element_by_id_mut(&id_c)
                                            {
                                                if let ElementKind::Text { align, .. } =
                                                    &mut el.kind
                                                {
                                                    *align = target_align;
                                                }
                                            }
                                        });
                                        cx.notify();
                                    }))
                                    .child(icon(
                                        ic,
                                        14.0,
                                        if active {
                                            Palette::selection_blue()
                                        } else {
                                            Palette::foreground()
                                        },
                                    ))
                            }),
                        ),
                )
                .child(
                    components::ghost_button("txt-edit", "Edit", false).on_click(cx.listener(
                        |ws, _, window, cx| {
                            ws.top_dropdown = TopDropdown::None;
                            ws.focus_handle.focus(window, cx);
                            ws.input_focus = InputFocus::InlineText;
                            cx.notify();
                        },
                    )),
                );
        }
        ElementKind::ImageFrame { mask, fit, src, .. } => {
            let next_fit = match fit {
                ImageFit::Cover => ImageFit::Contain,
                ImageFit::Contain => ImageFit::Cover,
            };
            let fit_label = match fit {
                ImageFit::Cover => "Cover",
                ImageFit::Contain => "Contain",
            };
            let id_fit = id.clone();

            row = row
                .child(
                    components::outline_button("frame-pick-img", "Pick Image…").on_click(
                        cx.listener(|ws, _, _, cx| {
                            ws.top_dropdown = TopDropdown::None;
                            ws.pick_local_image_dialog(cx);
                        }),
                    ),
                )
                .child(
                    components::outline_button("ctx-mask-trigger", format!("Mask: {} ▾", mask.label()))
                        .on_click(cx.listener(|ws, _, _, cx| {
                            ws.top_dropdown = if ws.top_dropdown == TopDropdown::FrameMask {
                                TopDropdown::None
                            } else {
                                TopDropdown::FrameMask
                            };
                            cx.notify();
                        })),
                )
                .child(
                    components::ghost_button("frame-fit", fit_label, false).on_click(cx.listener(
                        move |ws, _, _, cx| {
                            ws.mutate_deck(|ws| {
                                if let Some(el) = ws.active_slide_mut().element_by_id_mut(&id_fit) {
                                    if let ElementKind::ImageFrame { fit, .. } = &mut el.kind {
                                        *fit = next_fit;
                                    }
                                }
                            });
                            cx.notify();
                        },
                    )),
                )
                .child(color_trigger(current_color, cx));

            if src.is_some() {
                let id_clr = id.clone();
                row = row.child(
                    components::ghost_button("frame-clear", "Clear", false).on_click(cx.listener(
                        move |ws, _, _, cx| {
                            ws.mutate_deck(|ws| {
                                if let Some(el) = ws.active_slide_mut().element_by_id_mut(&id_clr) {
                                    if let ElementKind::ImageFrame { src, .. } = &mut el.kind {
                                        *src = None;
                                    }
                                }
                            });
                            cx.notify();
                        },
                    )),
                );
            }
        }
        ElementKind::Shape { corner_radius, .. } => {
            let id_r = id.clone();
            let next_r = if *corner_radius >= 24.0 { 0.0 } else { 24.0 };
            row = row
                .child(color_trigger(current_color, cx))
                .child(
                    components::ghost_button("shp-rad", "Radius", *corner_radius > 0.0).on_click(
                        cx.listener(move |ws, _, _, cx| {
                            ws.mutate_deck(|ws| {
                                if let Some(el) = ws.active_slide_mut().element_by_id_mut(&id_r) {
                                    if let ElementKind::Shape { corner_radius, .. } = &mut el.kind {
                                        *corner_radius = next_r;
                                    }
                                }
                            });
                            cx.notify();
                        }),
                    ),
                );
        }
        ElementKind::Badge { .. } => {
            row = row.child(color_trigger(current_color, cx));
        }
    }

    row
}

fn render_active_dropdown(
    el: &deisgnr_core::Element,
    id: String,
    dropdown: TopDropdown,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let mut menu = div()
        .id("top-dropdown-menu")
        .p(px(6.0))
        .rounded(geo::radius_control())
        .bg(Palette::popover())
        .shadow(shadow::popover())
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|_, _, _, cx| cx.stop_propagation()),
        )
        .flex()
        .flex_col()
        .gap(px(2.0));

    match dropdown {
        TopDropdown::FontFamily => {
            let current = match &el.kind {
                ElementKind::Text { font_family, .. } => font_family.as_str(),
                _ => "",
            };
            menu = menu.w(px(200.0)).children(FONT_FAMILIES.iter().map(|fam| {
                let fam_str = (*fam).to_string();
                let active = current == *fam;
                let id_c = id.clone();
                div()
                    .id(SharedString::from(format!("dd-fam-{fam}")))
                    .h(px(30.0))
                    .px(px(10.0))
                    .rounded(geo::radius_row())
                    .bg(if active {
                        Palette::accent()
                    } else {
                        gpui::transparent_black()
                    })
                    .hover(|s| s.bg(Palette::accent_hover()))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(12.5))
                    .text_color(Palette::foreground())
                    .on_click(cx.listener(move |ws, _, _, cx| {
                        let f = fam_str.clone();
                        ws.mutate_deck(|ws| {
                            if let Some(el) = ws.active_slide_mut().element_by_id_mut(&id_c) {
                                if let ElementKind::Text { font_family, .. } = &mut el.kind {
                                    *font_family = f;
                                }
                            }
                        });
                        ws.top_dropdown = TopDropdown::None;
                        cx.notify();
                    }))
                    .child(*fam)
                    .when(active, |d| {
                        d.child(
                            div()
                                .text_size(px(11.0))
                                .text_color(Palette::selection_blue())
                                .child("✓"),
                        )
                    })
            }));
        }
        TopDropdown::FontSize => {
            let current = match &el.kind {
                ElementKind::Text { font_size, .. } => font_size.round() as i32,
                _ => 0,
            };
            menu = menu.w(px(220.0)).child(
                div()
                    .px(px(6.0))
                    .py(px(4.0))
                    .text_size(px(10.5))
                    .text_color(Palette::muted_foreground())
                    .child("Type a number + Enter, or pick:"),
            );
            let mut grid = div().flex().flex_wrap().gap(px(4.0));
            for sz in FONT_SIZE_PRESETS {
                let sz_val = *sz;
                let sz_i = sz_val as i32;
                let active = current == sz_i;
                let id_c = id.clone();
                grid = grid.child(
                    div()
                        .id(("dd-sz", sz_i as usize))
                        .w(px(48.0))
                        .h(px(28.0))
                        .rounded(geo::radius_row())
                        .bg(if active {
                            Palette::selection_fill()
                        } else {
                            Palette::secondary()
                        })
                        .hover(|s| s.bg(Palette::accent_hover()))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(12.0))
                        .font_weight(if active {
                            gpui::FontWeight::SEMIBOLD
                        } else {
                            gpui::FontWeight::NORMAL
                        })
                        .text_color(if active {
                            Palette::selection_blue()
                        } else {
                            Palette::foreground()
                        })
                        .on_click(cx.listener(move |ws, _, _, cx| {
                            ws.mutate_deck(|ws| {
                                if let Some(el) = ws.active_slide_mut().element_by_id_mut(&id_c) {
                                    if let ElementKind::Text { font_size, .. } = &mut el.kind {
                                        *font_size = sz_val;
                                    }
                                }
                            });
                            ws.top_dropdown = TopDropdown::None;
                            ws.input_focus = InputFocus::Canvas;
                            cx.notify();
                        }))
                        .child(format!("{sz_i}")),
                );
            }
            menu = menu.child(grid);
        }
        TopDropdown::FrameMask => {
            let current = match &el.kind {
                ElementKind::ImageFrame { mask, .. } => Some(*mask),
                _ => None,
            };
            menu = menu
                .w(px(180.0))
                .max_h(px(300.0))
                .overflow_y_scroll()
                .children(FrameMask::all().iter().copied().map(|m| {
                    let active = current == Some(m);
                    let id_c = id.clone();
                    div()
                        .id(SharedString::from(format!("dd-mask-{}", m.label())))
                        .h(px(30.0))
                        .flex_shrink_0()
                        .px(px(10.0))
                        .rounded(geo::radius_row())
                        .bg(if active {
                            Palette::accent()
                        } else {
                            gpui::transparent_black()
                        })
                        .hover(|s| s.bg(Palette::accent_hover()))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_size(px(12.5))
                        .text_color(Palette::foreground())
                        .on_click(cx.listener(move |ws, _, _, cx| {
                            ws.mutate_deck(|ws| {
                                if let Some(el) = ws.active_slide_mut().element_by_id_mut(&id_c) {
                                    if let ElementKind::ImageFrame { mask, .. } = &mut el.kind {
                                        *mask = m;
                                    }
                                }
                            });
                            ws.top_dropdown = TopDropdown::None;
                            cx.notify();
                        }))
                        .child(m.label())
                        .when(active, |d| {
                            d.child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(Palette::selection_blue())
                                    .child("✓"),
                            )
                        })
                }));
        }
        TopDropdown::None => {}
    }

    menu
}
