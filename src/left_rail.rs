use crate::design::{Icon, Palette, components, geo, icon, shadow, tokens};
use crate::workspace::{
    DeisgnrWorkspace, DragImagePreview, DraggedLocalImage, InputFocus, ToolTab,
};
use deisgnr_core::{Element, ElementKind, FrameMask, ShapeKind, list_local_images};
use gpui::{
    AppContext, Context, InteractiveElement, IntoElement, MouseButton, ObjectFit, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, StyledImage, div, img, px,
    prelude::FluentBuilder,
};

const COLOR_SWATCHES: &[(&str, &str)] = &[
    ("Ink", "#0A0A0A"),
    ("Charcoal", "#262626"),
    ("Graphite", "#404040"),
    ("Muted", "#737373"),
    ("Silver", "#A1A1A1"),
    ("Border", "#E5E5E5"),
    ("Paper", "#F5F5F5"),
    ("White", "#FFFFFF"),
    ("Craft Blue", "#3A85F7"),
    ("Deep Blue", "#003FA1"),
    ("Sky Tint", "#ECF1FA"),
    ("Emerald", "#008658"),
    ("Mint Tint", "#ECF8F4"),
    ("Amber", "#D97C00"),
    ("Crimson", "#CB0424"),
    ("Violet", "#4A00D9"),
];

pub fn render_left_panel(
    ws: &DeisgnrWorkspace,
    drawer_w: f32,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let tabs = [
        (ToolTab::Element, Icon::Shapes, "Element"),
        (ToolTab::Text, Icon::Type, "Text"),
        (ToolTab::Image, Icon::Image, "Image"),
    ];

    let rail = div()
        .w(px(64.0))
        .h_full()
        .bg(Palette::background())
        .border_r_1()
        .border_color(Palette::border())
        .py(px(12.0))
        .px(px(6.0))
        .flex()
        .flex_col()
        .items_center()
        .justify_between()
        // Top tabs: Element, Text, Image
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.0))
                .children(tabs.into_iter().map(|(tab, ic, label)| {
                    let active = ws.left_slide.open && ws.tool_tab == tab;
                    div()
                        .id(SharedString::from(format!("rail-{label}")))
                        .w(px(52.0))
                        .py(px(8.0))
                        .rounded(geo::radius_control())
                        .bg(if active {
                            Palette::secondary()
                        } else {
                            gpui::transparent_black()
                        })
                        .hover(|s| {
                            s.bg(if active {
                                Palette::secondary()
                            } else {
                                Palette::accent_hover()
                            })
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(move |ws, _, _, cx| {
                            if ws.left_slide.open && ws.tool_tab == tab {
                                ws.left_slide.toggle();
                            } else {
                                ws.tool_tab = tab;
                                ws.left_slide.set_open(true);
                                if tab == ToolTab::Image {
                                    ws.local_images = list_local_images(&ws.assets_folder);
                                    if ws.local_images.is_empty() {
                                        ws.pick_assets_folder_dialog(cx);
                                    }
                                }
                            }
                            cx.notify();
                        }))
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(3.0))
                        .child(icon(
                            ic,
                            18.0,
                            if active {
                                Palette::selection_blue()
                            } else {
                                Palette::foreground()
                            },
                        ))
                        .child(
                            div()
                                .text_size(px(10.5))
                                .font_weight(if active {
                                    gpui::FontWeight::SEMIBOLD
                                } else {
                                    gpui::FontWeight::NORMAL
                                })
                                .text_color(if active {
                                    Palette::foreground()
                                } else {
                                    Palette::muted_foreground()
                                })
                                .child(label),
                        )
                })),
        )
        // Bottom pinned Settings icon (opens centered Antigravity-style Settings Modal)
        .child({
            let active = ws.settings_open;
            div()
                .id("rail-settings")
                .w(px(52.0))
                .py(px(8.0))
                .rounded(geo::radius_control())
                .bg(if active {
                    Palette::secondary()
                } else {
                    gpui::transparent_black()
                })
                .hover(|s| {
                    s.bg(if active {
                        Palette::secondary()
                    } else {
                        Palette::accent_hover()
                    })
                })
                .cursor_pointer()
                .on_click(cx.listener(|ws, _, _, cx| {
                    ws.open_settings_modal(cx);
                    cx.notify();
                }))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(3.0))
                .child(icon(
                    Icon::Settings,
                    18.0,
                    if active {
                        Palette::selection_blue()
                    } else {
                        Palette::muted_foreground()
                    },
                ))
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(if active {
                            Palette::foreground()
                        } else {
                            Palette::muted_foreground()
                        })
                        .child("Settings"),
                )
        });

    div()
        .h_full()
        .flex()
        .flex_row()
        .child(rail)
        .when(drawer_w > 1.0, |d| {
            d.child(render_tool_drawer(ws, drawer_w, cx))
        })
}

fn render_tool_drawer(
    ws: &DeisgnrWorkspace,
    width: f32,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let title = match ws.tool_tab {
        ToolTab::Element => "Element",
        ToolTab::Text => "Text",
        ToolTab::Image => "Local Images",
        ToolTab::ColorPicker => "Color",
        ToolTab::Settings => "Settings",
    };

    let body = match ws.tool_tab {
        ToolTab::Element => render_elements_drawer(cx).into_any_element(),
        ToolTab::Text => render_text_drawer(cx).into_any_element(),
        ToolTab::Image => render_images_drawer(ws, cx).into_any_element(),
        ToolTab::ColorPicker => render_color_picker_drawer(ws, cx).into_any_element(),
        ToolTab::Settings => render_settings_drawer(ws, cx).into_any_element(),
    };

    div()
        .w(px(width))
        .h_full()
        .overflow_hidden()
        .bg(Palette::background())
        .border_r_1()
        .border_color(Palette::border())
        .p(px(12.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(Palette::foreground())
                        .child(title),
                )
                .child(
                    components::ghost_button("close-drawer", "×", false).on_click(cx.listener(
                        |ws, _, _, cx| {
                            ws.left_slide.set_open(false);
                            cx.notify();
                        },
                    )),
                ),
        )
        .child(
            div()
                .id("tool-drawer-scroll")
                .flex_1()
                .overflow_y_scroll()
                .child(body),
        )
}

fn section_label(text: &'static str) -> gpui::Div {
    div()
        .pt(px(4.0))
        .text_size(px(10.5))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(Palette::muted_foreground())
        .child(text)
}

fn drawer_card(
    id: impl Into<gpui::ElementId>,
    title: &'static str,
    subtitle: &'static str,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .w_full()
        .p(px(10.0))
        .rounded(geo::radius_control())
        .bg(Palette::popover())
        .border_1()
        .border_color(Palette::border())
        .shadow(shadow::xs())
        .hover(|s| s.border_color(Palette::selection_blue()))
        .cursor_pointer()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .text_size(px(12.5))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(Palette::foreground())
                .child(title),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(Palette::muted_foreground())
                .child(subtitle),
        )
}

fn render_color_picker_drawer(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let current = ws.selected_color_hex();
    let hex_focused = ws.input_focus == InputFocus::HexColor;
    let hex_display = if hex_focused {
        format!("{}|", ws.hex_color_draft)
    } else {
        current.clone()
    };
    let target_label = match ws.selected_element() {
        Some(el) => format!("Editing: {}", el.name),
        None => "Editing: Slide background".into(),
    };

    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .text_size(px(11.0))
                .text_color(Palette::muted_foreground())
                .child(target_label),
        )
        // Current color preview + typeable #HEX box
        .child(
            div()
                .id("hex-input-box")
                .h(px(34.0))
                .px(px(10.0))
                .rounded(geo::radius_row())
                .bg(Palette::popover())
                .border_1()
                .border_color(if hex_focused {
                    Palette::selection_blue()
                } else {
                    Palette::input()
                })
                .cursor_text()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|ws, _, window, cx| {
                        ws.focus_handle.focus(window, cx);
                        ws.hex_color_draft = ws.selected_color_hex();
                        ws.input_focus = InputFocus::HexColor;
                        cx.notify();
                    }),
                )
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .w(px(18.0))
                        .h(px(18.0))
                        .rounded(px(9.0))
                        .bg(tokens::parse_hex(&current))
                        .border_1()
                        .border_color(Palette::border()),
                )
                .child(
                    div()
                        .font_family("Menlo")
                        .text_size(px(12.0))
                        .text_color(Palette::foreground())
                        .child(hex_display),
                ),
        )
        .child(section_label("PALETTE"))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.0))
                .children(COLOR_SWATCHES.iter().enumerate().map(|(i, (name, hex_c))| {
                    let hex_str = (*hex_c).to_string();
                    let selected = current.eq_ignore_ascii_case(hex_c);
                    div()
                        .id(("color-drawer-sw", i))
                        .w(px(98.0))
                        .p(px(7.0))
                        .rounded(geo::radius_row())
                        .bg(if selected {
                            Palette::secondary()
                        } else {
                            Palette::popover()
                        })
                        .border_1()
                        .border_color(if selected {
                            Palette::selection_blue()
                        } else {
                            Palette::border()
                        })
                        .hover(|s| s.border_color(Palette::selection_blue()))
                        .cursor_pointer()
                        .on_click(cx.listener(move |ws, _, _, cx| {
                            ws.apply_color(&hex_str);
                            ws.hex_color_draft = hex_str.clone();
                            cx.notify();
                        }))
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .child(
                            div()
                                .w(px(18.0))
                                .h(px(18.0))
                                .rounded(px(9.0))
                                .bg(tokens::parse_hex(hex_c))
                                .border_1()
                                .border_color(Palette::border()),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(Palette::foreground())
                                .child(*name),
                        )
                })),
        )
}

fn render_elements_drawer(cx: &mut Context<DeisgnrWorkspace>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(section_label("IMAGE FRAMES"))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(6.0))
                .children(FrameMask::all().iter().copied().map(|mask| {
                    let label = mask.label();
                    let preview_radius = match mask {
                        FrameMask::Rect => px(2.0),
                        FrameMask::RoundedRect => px(7.0),
                        FrameMask::Circle | FrameMask::Pill => px(18.0),
                        FrameMask::Squircle => px(12.0),
                        FrameMask::Arch => px(18.0),
                    };
                    div()
                        .id(SharedString::from(format!("ins-frame-{label}")))
                        .w(px(98.0))
                        .p(px(8.0))
                        .rounded(geo::radius_control())
                        .bg(Palette::popover())
                        .border_1()
                        .border_color(Palette::border())
                        .shadow(shadow::xs())
                        .hover(|s| s.border_color(Palette::selection_blue()))
                        .cursor_pointer()
                        .on_click(cx.listener(move |ws, _, _, cx| {
                            let (w, h) = match mask {
                                FrameMask::Circle => (440.0, 440.0),
                                FrameMask::Arch => (580.0, 740.0),
                                FrameMask::Pill => (680.0, 340.0),
                                _ => (680.0, 520.0),
                            };
                            ws.insert_element(Element::new_image_frame(
                                format!("{label} Frame"),
                                mask,
                                1040.0,
                                180.0,
                                w,
                                h,
                            ));
                            cx.notify();
                        }))
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(5.0))
                        .child(
                            div()
                                .w(px(34.0))
                                .h(px(34.0))
                                .bg(Palette::secondary())
                                .border_1()
                                .border_color(Palette::border())
                                .when(mask == FrameMask::Arch, |d| {
                                    d.rounded_tl(px(17.0)).rounded_tr(px(17.0))
                                })
                                .when(mask != FrameMask::Arch, |d| d.rounded(preview_radius)),
                        )
                        .child(
                            div()
                                .text_size(px(11.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(Palette::foreground())
                                .child(label),
                        )
                })),
        )
        .child(section_label("SHAPES & BADGES"))
        .child(
            drawer_card("add-card-rect", "Surface Card", "Rounded container box").on_click(
                cx.listener(|ws, _, _, cx| {
                    ws.insert_element(Element::new_shape(
                        "Card",
                        ShapeKind::Rect,
                        180.0,
                        420.0,
                        520.0,
                        340.0,
                    ));
                    cx.notify();
                }),
            ),
        )
        .child(
            drawer_card("add-pill", "Pill Shape", "Capsule highlight container").on_click(
                cx.listener(|ws, _, _, cx| {
                    ws.insert_element(Element::new_shape(
                        "Pill",
                        ShapeKind::Pill,
                        220.0,
                        260.0,
                        360.0,
                        110.0,
                    ));
                    cx.notify();
                }),
            ),
        )
        .child(
            drawer_card("add-circle", "Circle / Ellipse", "Soft geometric accent").on_click(
                cx.listener(|ws, _, _, cx| {
                    ws.insert_element(Element::new_shape(
                        "Circle",
                        ShapeKind::Ellipse,
                        780.0,
                        340.0,
                        280.0,
                        280.0,
                    ));
                    cx.notify();
                }),
            ),
        )
        .child(
            drawer_card("add-line", "Divider Line", "Minimal horizontal rule").on_click(
                cx.listener(|ws, _, _, cx| {
                    ws.insert_element(Element::new_shape(
                        "Divider",
                        ShapeKind::Line,
                        112.0,
                        540.0,
                        640.0,
                        24.0,
                    ));
                    cx.notify();
                }),
            ),
        )
        .child(
            drawer_card("add-badge", "Eyebrow Badge", "Craft-blue pill label").on_click(
                cx.listener(|ws, _, _, cx| {
                    ws.insert_element(Element::new_badge("Eyebrow", "KEY INSIGHT", 112.0, 120.0));
                    cx.notify();
                }),
            ),
        )
}

fn render_text_drawer(cx: &mut Context<DeisgnrWorkspace>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            drawer_card(
                "txt-preset-display",
                "Display Heading",
                "84px · Bold · Tight tracking",
            )
            .on_click(cx.listener(|ws, _, _, cx| {
                let mut el = Element::new_text(
                    "Display Heading",
                    "Bold statement.",
                    112.0,
                    180.0,
                    980.0,
                    160.0,
                );
                if let ElementKind::Text {
                    font_size,
                    font_weight,
                    ..
                } = &mut el.kind
                {
                    *font_size = 84.0;
                    *font_weight = 700;
                }
                ws.insert_element(el);
                cx.notify();
            })),
        )
        .child(
            drawer_card("txt-preset-sub", "Section Title", "48px · Semibold").on_click(
                cx.listener(|ws, _, _, cx| {
                    ws.insert_element(Element::new_text(
                        "Section Title",
                        "Section headline",
                        112.0,
                        280.0,
                        820.0,
                        110.0,
                    ));
                    cx.notify();
                }),
            ),
        )
        .child(
            drawer_card("txt-preset-body", "Body Copy", "28px · Neutral gray").on_click(
                cx.listener(|ws, _, _, cx| {
                    let mut el = Element::new_text(
                        "Body Copy",
                        "Clear editorial copy explaining the idea with generous breathing room.",
                        112.0,
                        420.0,
                        760.0,
                        180.0,
                    );
                    if let ElementKind::Text {
                        font_size,
                        font_weight,
                        color,
                        ..
                    } = &mut el.kind
                    {
                        *font_size = 28.0;
                        *font_weight = 400;
                        *color = "#737373".into();
                    }
                    ws.insert_element(el);
                    cx.notify();
                }),
            ),
        )
        .child(
            drawer_card("txt-preset-caption", "Mono Caption", "18px · Subtle uppercase").on_click(
                cx.listener(|ws, _, _, cx| {
                    let mut el = Element::new_text(
                        "Caption",
                        "SECTION 01 · OVERVIEW",
                        112.0,
                        920.0,
                        600.0,
                        48.0,
                    );
                    if let ElementKind::Text {
                        font_family,
                        font_size,
                        color,
                        ..
                    } = &mut el.kind
                    {
                        *font_family = "SF Mono".into();
                        *font_size = 18.0;
                        *color = "#737373".into();
                    }
                    ws.insert_element(el);
                    cx.notify();
                }),
            ),
        )
}

fn render_images_drawer(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let folder_name = ws
        .assets_folder
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Local Folder")
        .to_string();

    let assets_list = ws.local_images.iter().enumerate().map(|(i, path)| {
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("image")
            .to_string();
        let path_clone = path.clone();
        let drag_path = path.clone();
        div()
            .id(("drawer-asset", i))
            .w_full()
            .p(px(6.0))
            .rounded(geo::radius_control())
            .bg(Palette::popover())
            .border_1()
            .border_color(Palette::border())
            .hover(|s| s.border_color(Palette::selection_blue()))
            .cursor_grab()
            .on_drag(DraggedLocalImage(drag_path), |drag, _, _, cx| {
                cx.new(|_| DragImagePreview(drag.0.clone()))
            })
            .on_click(cx.listener(move |ws, _, _, cx| {
                ws.place_local_image(&path_clone);
                cx.notify();
            }))
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(
                div()
                    .w_full()
                    .h(px(88.0))
                    .rounded(px(6.0))
                    .overflow_hidden()
                    .bg(Palette::secondary())
                    .child(img(path.clone()).size_full().object_fit(ObjectFit::Cover)),
            )
            .child(
                div()
                    .text_size(px(10.5))
                    .text_color(Palette::muted_foreground())
                    .overflow_hidden()
                    .child(file_name),
            )
    });

    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            components::primary_button("drawer-open-folder", "Open Local Folder…")
                .w_full()
                .on_click(cx.listener(|ws, _, _, cx| ws.pick_assets_folder_dialog(cx))),
        )
        .child(
            components::outline_button("drawer-pick-img", "+ Pick Single Image…")
                .w_full()
                .on_click(cx.listener(|ws, _, _, cx| ws.pick_local_image_dialog(cx))),
        )
        .child(
            div()
                .text_size(px(10.5))
                .text_color(Palette::muted_foreground())
                .child(format!("Folder: {folder_name} ({})", ws.local_images.len())),
        )
        .when(ws.local_images.is_empty(), |d| {
            d.child(
                div()
                    .p(px(12.0))
                    .rounded(geo::radius_control())
                    .border_1()
                    .border_color(Palette::border())
                    .text_size(px(11.5))
                    .text_color(Palette::muted_foreground())
                    .child("Choose a folder on your Mac to browse local photos. Click any photo to place it into the selected Image Frame."),
            )
        })
        .children(assets_list)
}

fn render_settings_drawer(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let dark = tokens::is_dark();
    let project_name = ws
        .handle
        .root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("project")
        .to_string();

    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(section_label("APPEARANCE"))
        .child(
            div()
                .p(px(3.0))
                .rounded(geo::radius_control())
                .bg(Palette::secondary())
                .flex()
                .gap(px(3.0))
                .child(
                    div()
                        .id("set-light")
                        .flex_1()
                        .h(px(28.0))
                        .rounded(px(7.0))
                        .bg(if !dark {
                            Palette::popover()
                        } else {
                            gpui::transparent_black()
                        })
                        .when(!dark, |d| d.shadow(shadow::xs()))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(12.0))
                        .text_color(Palette::foreground())
                        .on_click(cx.listener(|_, _, _, cx| {
                            tokens::set_dark(false);
                            cx.notify();
                        }))
                        .child("Light"),
                )
                .child(
                    div()
                        .id("set-dark")
                        .flex_1()
                        .h(px(28.0))
                        .rounded(px(7.0))
                        .bg(if dark {
                            Palette::popover()
                        } else {
                            gpui::transparent_black()
                        })
                        .when(dark, |d| d.shadow(shadow::xs()))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(12.0))
                        .text_color(Palette::foreground())
                        .on_click(cx.listener(|_, _, _, cx| {
                            tokens::set_dark(true);
                            cx.notify();
                        }))
                        .child("Dark"),
                ),
        )
        .child(section_label("AGENT CLI"))
        .children(ws.providers.iter().map(|prov| {
            let kind = prov.kind;
            let selected = ws.active_provider_kind == kind;
            let installed = prov.is_installed();
            let status = prov.status_label();
            div()
                .id(SharedString::from(format!("set-cli-{}", kind.short_name())))
                .w_full()
                .p(px(8.0))
                .rounded(geo::radius_row())
                .bg(if selected {
                    Palette::secondary()
                } else {
                    Palette::popover()
                })
                .border_1()
                .border_color(if selected {
                    Palette::selection_blue()
                } else {
                    Palette::border()
                })
                .cursor_pointer()
                .on_click(cx.listener(move |ws, _, _, cx| {
                    ws.switch_provider(kind);
                    cx.notify();
                }))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .w(px(7.0))
                                .h(px(7.0))
                                .rounded(px(3.5))
                                .bg(if installed {
                                    Palette::success()
                                } else {
                                    Palette::muted_foreground()
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(Palette::foreground())
                                .child(kind.display_name()),
                        ),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(Palette::muted_foreground())
                        .child(status),
                )
        }))
        .child(section_label("PERMISSION MODE"))
        .child(
            div()
                .p(px(3.0))
                .rounded(geo::radius_control())
                .bg(Palette::secondary())
                .flex()
                .gap(px(3.0))
                .children(deisgnr_agent::PermissionMode::all().iter().copied().map(|mode| {
                    let active = ws.permission_mode == mode;
                    div()
                        .id(SharedString::from(format!("set-perm-{}", mode.label())))
                        .flex_1()
                        .h(px(26.0))
                        .rounded(px(7.0))
                        .bg(if active {
                            Palette::popover()
                        } else {
                            gpui::transparent_black()
                        })
                        .when(active, |d| d.shadow(shadow::xs()))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(11.5))
                        .font_weight(if active {
                            gpui::FontWeight::MEDIUM
                        } else {
                            gpui::FontWeight::NORMAL
                        })
                        .text_color(Palette::foreground())
                        .on_click(cx.listener(move |ws, _, _, cx| {
                            ws.permission_mode = mode;
                            cx.notify();
                        }))
                        .child(mode.label())
                })),
        )
        .child(
            components::outline_button("set-redetect", "Re-detect CLIs")
                .w_full()
                .on_click(cx.listener(|ws, _, _, cx| {
                    ws.redetect_providers();
                    cx.notify();
                })),
        )
        .child(section_label("SKILLS & PLUGINS"))
        .children(ws.skills.iter().map(|sk| {
            let sid = sk.id.clone();
            let attached = ws.attached_skill_ids.contains(&sid);
            div()
                .id(SharedString::from(format!("set-sk-{sid}")))
                .w_full()
                .p(px(7.0))
                .rounded(geo::radius_row())
                .bg(if attached {
                    Palette::selection_fill()
                } else {
                    Palette::popover()
                })
                .border_1()
                .border_color(if attached {
                    Palette::selection_blue()
                } else {
                    Palette::border()
                })
                .cursor_pointer()
                .on_click(cx.listener(move |ws, _, _, cx| {
                    ws.toggle_attach_skill(&sid);
                    cx.notify();
                }))
                .flex()
                .flex_col()
                .gap(px(1.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(11.5))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(Palette::foreground())
                                .child(format!("/{}", sk.name)),
                        )
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(Palette::muted_foreground())
                                .child(sk.source.label()),
                        ),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(Palette::muted_foreground())
                        .child(sk.description.clone()),
                )
        }))
        .child(
            div()
                .flex()
                .gap(px(6.0))
                .child(
                    components::outline_button("set-reload-sk", "Reload")
                        .flex_1()
                        .on_click(cx.listener(|ws, _, _, cx| {
                            ws.reload_skills();
                            cx.notify();
                        })),
                )
                .child(
                    components::outline_button("set-open-sk", "Skills Folder")
                        .flex_1()
                        .on_click(cx.listener(|ws, _, _, cx| {
                            ws.open_skills_folder();
                            cx.notify();
                        })),
                ),
        )
        .child(section_label("PROJECT FOLDER"))
        .child(
            div()
                .text_size(px(11.5))
                .text_color(Palette::muted_foreground())
                .child(project_name),
        )
        .child(
            components::outline_button("set-open-folder", "Change Folder…")
                .w_full()
                .on_click(cx.listener(|ws, _, _, cx| ws.open_project_folder_dialog(cx))),
        )
        .child(
            components::ghost_button("set-reveal", "Open in Finder", false)
                .w_full()
                .on_click(cx.listener(|ws, _, _, cx| {
                    ws.reveal_project_in_finder();
                    cx.notify();
                })),
        )
}
