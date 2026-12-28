use crate::design::{Icon, Palette, components, geo, icon, shadow, tokens};
use crate::element_cache;
use crate::workspace::{
    DeisgnrWorkspace, DragImagePreview, DragLayerPreview, DraggedLayer, DraggedLocalImage,
    ElementsView, InputFocus, LayerField, LayersFilter, PageAlign, PositionTab, RecentElement,
    ToolTab, elements_overlap,
};
use deisgnr_core::{
    Element, ElementKind, Fill, FrameCategory, FrameMask, ShapeCategory, ShapeKind,
    list_local_images,
};
use gpui::{
    AppContext, Context, InteractiveElement, IntoElement, MouseButton, ObjectFit, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, StyledImage, div, img, px,
    prelude::FluentBuilder, svg,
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
        (ToolTab::Layers, Icon::Layers, "Layers"),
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
    let header_title: String = match ws.tool_tab {
        ToolTab::Element => match ws.elements_view {
            ElementsView::Home => "Elements".into(),
            ElementsView::Shapes => "Shapes".into(),
            ElementsView::Frames => "Frames".into(),
            ElementsView::ShapeCategory(cat) => cat.label().into(),
            ElementsView::FrameCategory(cat) => cat.label().into(),
            ElementsView::RecentAll => "Recently used".into(),
        },
        ToolTab::Text => "Text".into(),
        ToolTab::Image => "Local Images".into(),
        ToolTab::Layers => "Position".into(),
        ToolTab::ColorPicker => "Color".into(),
        ToolTab::Settings => "Settings".into(),
    };
    let show_back = ws.tool_tab == ToolTab::Element && ws.elements_view != ElementsView::Home;
    let back_target = match ws.elements_view {
        ElementsView::ShapeCategory(_) => ElementsView::Shapes,
        ElementsView::FrameCategory(_) => ElementsView::Frames,
        _ => ElementsView::Home,
    };

    let body = match ws.tool_tab {
        ToolTab::Element => render_elements_drawer(ws, cx).into_any_element(),
        ToolTab::Text => render_text_drawer(cx).into_any_element(),
        ToolTab::Image => render_images_drawer(ws, cx).into_any_element(),
        ToolTab::Layers => render_layers_drawer(ws, cx).into_any_element(),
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
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .when(show_back, |d| {
                            d.child(
                                div()
                                    .id("elements-back-btn")
                                    .w(px(26.0))
                                    .h(px(26.0))
                                    .rounded(geo::radius_row())
                                    .hover(|s| s.bg(Palette::accent_hover()))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .on_click(cx.listener(move |ws, _, _, cx| {
                                        ws.elements_view = back_target;
                                        cx.notify();
                                    }))
                                    .child(icon(Icon::ArrowLeft, 15.0, Palette::foreground())),
                            )
                        })
                        .child(
                            div()
                                .text_size(px(13.5))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(Palette::foreground())
                                .child(header_title),
                        ),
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
                .min_h_0()
                .w_full()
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

fn render_elements_search_bar(
    ws: &DeisgnrWorkspace,
    placeholder: &'static str,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let focused = ws.input_focus == InputFocus::ElementSearch;
    let query = ws.elements_search.clone();
    let has_query = !query.is_empty();

    div()
        .id("elements-search-box")
        .w_full()
        .h(px(36.0))
        .px(px(11.0))
        .rounded(px(10.0))
        .bg(Palette::popover())
        .border_1()
        .border_color(if focused {
            Palette::selection_blue()
        } else {
            Palette::input()
        })
        .shadow(shadow::xs())
        .cursor_text()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|ws, _, window, cx| {
                ws.focus_handle.focus(window, cx);
                ws.input_focus = InputFocus::ElementSearch;
                cx.notify();
            }),
        )
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(7.0))
                .flex_1()
                .overflow_hidden()
                .child(icon(Icon::Search, 14.0, Palette::muted_foreground()))
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(if has_query || focused {
                            Palette::foreground()
                        } else {
                            Palette::muted_foreground()
                        })
                        .child(if focused {
                            format!("{query}|")
                        } else if has_query {
                            query
                        } else {
                            placeholder.to_string()
                        }),
                ),
        )
        .when(has_query, |d| {
            d.child(
                div()
                    .id("elements-search-clear")
                    .w(px(18.0))
                    .h(px(18.0))
                    .rounded(px(9.0))
                    .bg(Palette::secondary())
                    .hover(|s| s.bg(Palette::accent_hover()))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_center()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|ws, _, _, cx| {
                            cx.stop_propagation();
                            ws.elements_search.clear();
                            cx.notify();
                        }),
                    )
                    .child(icon(Icon::X, 11.0, Palette::muted_foreground())),
            )
        })
}

fn section_header_row(
    title: &'static str,
    see_all_id: &'static str,
    on_see_all: impl Fn(&mut DeisgnrWorkspace, &mut Context<DeisgnrWorkspace>) + 'static,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    div()
        .w_full()
        .pt(px(4.0))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(12.5))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(Palette::foreground())
                .child(title),
        )
        .child(
            div()
                .id(see_all_id)
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(6.0))
                .hover(|s| s.bg(Palette::accent_hover()))
                .cursor_pointer()
                .text_size(px(11.5))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(Palette::muted_foreground())
                .on_click(cx.listener(move |ws, _, _, cx| {
                    on_see_all(ws, cx);
                    cx.notify();
                }))
                .child("See all"),
        )
}

fn shape_tile(
    id_prefix: &'static str,
    kind: ShapeKind,
    tile_w: f32,
    tile_h: f32,
    icon_sz: f32,
    cx: &mut Context<DeisgnrWorkspace>,
) -> gpui::Stateful<gpui::Div> {
    let path = SharedString::from(format!("shapes/{}.svg", kind.slug()));
    div()
        .id(SharedString::from(format!("{id_prefix}-{}", kind.slug())))
        .w(px(tile_w))
        .h(px(tile_h))
        .flex_shrink_0()
        .rounded(px(8.0))
        .bg(Palette::secondary())
        .border_1()
        .border_color(gpui::transparent_black())
        .hover(|s| s.border_color(Palette::selection_blue()).bg(Palette::popover()))
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .on_click(cx.listener(move |ws, _, _, cx| {
            ws.insert_shape(kind);
            cx.notify();
        }))
        .child(
            svg()
                .path(path)
                .size(px(icon_sz))
                .text_color(Palette::foreground()),
        )
}

fn frame_tile(
    id_prefix: &'static str,
    mask: FrameMask,
    tile_w: f32,
    tile_h: f32,
    show_label: bool,
    cx: &mut Context<DeisgnrWorkspace>,
) -> gpui::Stateful<gpui::Div> {
    let thumb = element_cache::frame_thumbnail(mask);
    div()
        .id(SharedString::from(format!("{id_prefix}-{}", mask.slug())))
        .w(px(tile_w))
        .p(px(5.0))
        .flex_shrink_0()
        .rounded(px(9.0))
        .bg(Palette::secondary())
        .border_1()
        .border_color(gpui::transparent_black())
        .hover(|s| s.border_color(Palette::selection_blue()).bg(Palette::popover()))
        .cursor_pointer()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(4.0))
        .on_click(cx.listener(move |ws, _, _, cx| {
            ws.insert_frame(mask);
            cx.notify();
        }))
        .child(
            div()
                .w(px(tile_w - 10.0))
                .h(px(tile_h))
                .flex()
                .items_center()
                .justify_center()
                .when_some(thumb, |d, image| {
                    d.child(img(image).size_full().object_fit(ObjectFit::Contain))
                }),
        )
        .when(show_label, |d| {
            d.child(
                div()
                    .text_size(px(10.5))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(Palette::muted_foreground())
                    .child(mask.label()),
            )
        })
}

fn render_elements_drawer(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let query = ws.elements_search.trim();
    let placeholder = match ws.elements_view {
        ElementsView::Shapes | ElementsView::ShapeCategory(_) => "Search shapes",
        ElementsView::Frames | ElementsView::FrameCategory(_) => "Search frames",
        _ => "Search elements",
    };

    let mut root = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(render_elements_search_bar(ws, placeholder, cx));

    // Live search results directly inline (search & select before See all)
    if !query.is_empty() {
        let matched_shapes: Vec<ShapeKind> = ShapeKind::all()
            .iter()
            .copied()
            .filter(|s| s.matches_query(query))
            .collect();
        let matched_frames: Vec<FrameMask> = FrameMask::all()
            .iter()
            .copied()
            .filter(|m| m.matches_query(query))
            .collect();

        if matched_shapes.is_empty() && matched_frames.is_empty() {
            return root.child(
                div()
                    .py(px(24.0))
                    .text_size(px(12.0))
                    .text_color(Palette::muted_foreground())
                    .text_center()
                    .child(format!("No shapes or frames match “{query}”")),
            );
        }

        if !matched_shapes.is_empty() {
            root = root
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(Palette::foreground())
                        .child(format!("Shapes ({})", matched_shapes.len())),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.0))
                        .children(
                            matched_shapes
                                .into_iter()
                                .map(|s| shape_tile("srch-shp", s, 76.0, 62.0, 34.0, cx)),
                        ),
                );
        }

        if !matched_frames.is_empty() {
            root = root
                .child(
                    div()
                        .pt(px(4.0))
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(Palette::foreground())
                        .child(format!("Frames ({})", matched_frames.len())),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.0))
                        .children(
                            matched_frames
                                .into_iter()
                                .map(|m| frame_tile("srch-frm", m, 118.0, 72.0, true, cx)),
                        ),
                );
        }
        return root;
    }

    match ws.elements_view {
        ElementsView::Home => {
            // Recently used strip (when non-empty)
            if !ws.recent_elements.is_empty() {
                root = root
                    .child(section_header_row(
                        "Recently used",
                        "el-recent-see-all",
                        |ws, _| ws.elements_view = ElementsView::RecentAll,
                        cx,
                    ))
                    .child(
                        div()
                            .id("el-recent-strip")
                            .w_full()
                            .flex()
                            .flex_row()
                            .gap(px(6.0))
                            .overflow_x_scroll()
                            .children(ws.recent_elements.iter().take(6).copied().map(|item| {
                                match item {
                                    RecentElement::Shape(s) => {
                                        shape_tile("rec-h-shp", s, 54.0, 54.0, 30.0, cx)
                                            .into_any_element()
                                    }
                                    RecentElement::Frame(m) => {
                                        frame_tile("rec-h-frm", m, 64.0, 46.0, false, cx)
                                            .into_any_element()
                                    }
                                }
                            })),
                    );
            }

            // Quick Shapes preview row + See all
            root = root
                .child(section_header_row(
                    "Shapes",
                    "el-shapes-see-all",
                    |ws, _| ws.elements_view = ElementsView::Shapes,
                    cx,
                ))
                .child(
                    div()
                        .id("el-home-shapes-strip")
                        .w_full()
                        .flex()
                        .flex_row()
                        .gap(px(6.0))
                        .overflow_x_scroll()
                        .children(
                            ShapeKind::FEATURED
                                .iter()
                                .copied()
                                .map(|s| shape_tile("home-shp", s, 56.0, 54.0, 30.0, cx)),
                        ),
                );

            // Quick Frames preview row + See all
            root = root
                .child(section_header_row(
                    "Frames",
                    "el-frames-see-all",
                    |ws, _| ws.elements_view = ElementsView::Frames,
                    cx,
                ))
                .child(
                    div()
                        .id("el-home-frames-strip")
                        .w_full()
                        .flex()
                        .flex_row()
                        .gap(px(6.0))
                        .overflow_x_scroll()
                        .children(
                            FrameMask::FEATURED
                                .iter()
                                .copied()
                                .map(|m| frame_tile("home-frm", m, 76.0, 56.0, false, cx)),
                        ),
                );

            // Browse categories (Canva-style visual category tiles)
            root = root
                .child(
                    div()
                        .pt(px(6.0))
                        .text_size(px(12.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(Palette::foreground())
                        .child("Browse categories"),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(10.0))
                        .child(
                            div()
                                .id("cat-card-shapes")
                                .flex_1()
                                .p(px(10.0))
                                .rounded(px(12.0))
                                .bg(Palette::popover())
                                .border_1()
                                .border_color(Palette::border())
                                .shadow(shadow::xs())
                                .hover(|s| s.border_color(Palette::selection_blue()))
                                .cursor_pointer()
                                .on_click(cx.listener(|ws, _, _, cx| {
                                    ws.elements_view = ElementsView::Shapes;
                                    cx.notify();
                                }))
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(7.0))
                                .child(
                                    div()
                                        .w(px(54.0))
                                        .h(px(54.0))
                                        .rounded(px(14.0))
                                        .bg(tokens::parse_hex("#E0F2FE"))
                                        .border_1()
                                        .border_color(tokens::parse_hex("#BAE6FD"))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(icon(
                                            Icon::Shapes,
                                            26.0,
                                            tokens::parse_hex("#0284C7"),
                                        )),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(Palette::foreground())
                                        .child("Shapes"),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(Palette::muted_foreground())
                                        .child(format!("{} items", ShapeKind::all().len())),
                                ),
                        )
                        .child(
                            div()
                                .id("cat-card-frames")
                                .flex_1()
                                .p(px(10.0))
                                .rounded(px(12.0))
                                .bg(Palette::popover())
                                .border_1()
                                .border_color(Palette::border())
                                .shadow(shadow::xs())
                                .hover(|s| s.border_color(Palette::selection_blue()))
                                .cursor_pointer()
                                .on_click(cx.listener(|ws, _, _, cx| {
                                    ws.elements_view = ElementsView::Frames;
                                    cx.notify();
                                }))
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(7.0))
                                .child(
                                    div()
                                        .w(px(54.0))
                                        .h(px(54.0))
                                        .rounded(px(14.0))
                                        .bg(tokens::parse_hex("#DCFCE7"))
                                        .border_1()
                                        .border_color(tokens::parse_hex("#BBF7D0"))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .when_some(
                                            element_cache::frame_thumbnail(FrameMask::Flower),
                                            |d, image| {
                                                d.child(
                                                    img(image)
                                                        .w(px(36.0))
                                                        .h(px(36.0))
                                                        .object_fit(ObjectFit::Contain),
                                                )
                                            },
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(Palette::foreground())
                                        .child("Frames"),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(Palette::muted_foreground())
                                        .child(format!("{} items", FrameMask::all().len())),
                                ),
                        ),
                );
        }

        ElementsView::Shapes => {
            // Recently used shapes (if any)
            let recent_shapes: Vec<ShapeKind> = ws
                .recent_elements
                .iter()
                .filter_map(|r| match r {
                    RecentElement::Shape(s) => Some(*s),
                    _ => None,
                })
                .take(5)
                .collect();
            if !recent_shapes.is_empty() {
                root = root
                    .child(section_header_row(
                        "Recently used",
                        "shp-rec-all",
                        |ws, _| ws.elements_view = ElementsView::RecentAll,
                        cx,
                    ))
                    .child(
                        div()
                            .id("shp-rec-row")
                            .w_full()
                            .flex()
                            .flex_row()
                            .gap(px(6.0))
                            .overflow_x_scroll()
                            .children(
                                recent_shapes
                                    .into_iter()
                                    .map(|s| shape_tile("shp-rec", s, 52.0, 52.0, 28.0, cx)),
                            ),
                    );
            }

            // All 6 Shape categories with horizontal preview strip + See all
            for &cat in ShapeCategory::ALL {
                let items = ShapeKind::by_category(cat);
                let see_all_id: &'static str = match cat {
                    ShapeCategory::Lines => "see-all-lines",
                    ShapeCategory::Basic => "see-all-basic-shp",
                    ShapeCategory::Polygons => "see-all-polygons",
                    ShapeCategory::Stars => "see-all-stars",
                    ShapeCategory::Arrows => "see-all-arrows",
                    ShapeCategory::Flowchart => "see-all-flowchart",
                };
                let strip_id = SharedString::from(format!("strip-{see_all_id}"));
                let is_lines = cat == ShapeCategory::Lines;
                root = root
                    .child(section_header_row(
                        cat.label(),
                        see_all_id,
                        move |ws, _| ws.elements_view = ElementsView::ShapeCategory(cat),
                        cx,
                    ))
                    .child(
                        div()
                            .id(strip_id)
                            .w_full()
                            .flex()
                            .flex_row()
                            .gap(px(6.0))
                            .overflow_x_scroll()
                            .children(items.into_iter().map(|s| {
                                if is_lines {
                                    shape_tile("cat-ln", s, 64.0, 42.0, 34.0, cx)
                                } else {
                                    shape_tile("cat-sh", s, 54.0, 54.0, 30.0, cx)
                                }
                            })),
                    );
            }
        }

        ElementsView::Frames => {
            for &cat in FrameCategory::ALL {
                let items = FrameMask::by_category(cat);
                let see_all_id: &'static str = match cat {
                    FrameCategory::Basic => "see-all-basic-frm",
                    FrameCategory::FilmAndPhoto => "see-all-film",
                    FrameCategory::Devices => "see-all-devices",
                    FrameCategory::PaperAndOrganic => "see-all-organic",
                };
                let strip_id = SharedString::from(format!("strip-{see_all_id}"));
                root = root
                    .child(section_header_row(
                        cat.label(),
                        see_all_id,
                        move |ws, _| ws.elements_view = ElementsView::FrameCategory(cat),
                        cx,
                    ))
                    .child(
                        div()
                            .id(strip_id)
                            .w_full()
                            .flex()
                            .flex_row()
                            .gap(px(6.0))
                            .overflow_x_scroll()
                            .children(
                                items
                                    .into_iter()
                                    .map(|m| frame_tile("cat-fr", m, 76.0, 60.0, false, cx)),
                            ),
                    );
            }
        }

        ElementsView::ShapeCategory(cat) => {
            let items = ShapeKind::by_category(cat);
            root = root.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .children(items.into_iter().map(|s| {
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(3.0))
                            .child(shape_tile("grid-sh", s, 76.0, 64.0, 34.0, cx))
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .text_color(Palette::muted_foreground())
                                    .child(s.label()),
                            )
                    })),
            );
        }

        ElementsView::FrameCategory(cat) => {
            let items = FrameMask::by_category(cat);
            root = root.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .children(
                        items
                            .into_iter()
                            .map(|m| frame_tile("grid-fr", m, 118.0, 82.0, true, cx)),
                    ),
            );
        }

        ElementsView::RecentAll => {
            root = root.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .children(ws.recent_elements.iter().copied().map(|item| match item {
                        RecentElement::Shape(s) => {
                            shape_tile("rec-all-sh", s, 76.0, 64.0, 34.0, cx).into_any_element()
                        }
                        RecentElement::Frame(m) => {
                            frame_tile("rec-all-fr", m, 118.0, 76.0, true, cx).into_any_element()
                        }
                    })),
            );
        }
    }

    root
}

fn render_layers_drawer(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let active_tab = ws.position_tab;

    let tab_bar = div()
        .w_full()
        .border_b_1()
        .border_color(Palette::border())
        .flex()
        .items_center()
        .child(
            div()
                .id("pos-tab-arrange")
                .flex_1()
                .pb(px(8.0))
                .border_b_2()
                .border_color(if active_tab == PositionTab::Arrange {
                    Palette::selection_blue()
                } else {
                    gpui::transparent_black()
                })
                .cursor_pointer()
                .flex()
                .justify_center()
                .text_size(px(12.5))
                .font_weight(if active_tab == PositionTab::Arrange {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::MEDIUM
                })
                .text_color(if active_tab == PositionTab::Arrange {
                    Palette::foreground()
                } else {
                    Palette::muted_foreground()
                })
                .on_click(cx.listener(|ws, _, _, cx| {
                    ws.position_tab = PositionTab::Arrange;
                    cx.notify();
                }))
                .child("Arrange"),
        )
        .child(
            div()
                .id("pos-tab-layers")
                .flex_1()
                .pb(px(8.0))
                .border_b_2()
                .border_color(if active_tab == PositionTab::Layers {
                    Palette::selection_blue()
                } else {
                    gpui::transparent_black()
                })
                .cursor_pointer()
                .flex()
                .justify_center()
                .text_size(px(12.5))
                .font_weight(if active_tab == PositionTab::Layers {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::MEDIUM
                })
                .text_color(if active_tab == PositionTab::Layers {
                    Palette::foreground()
                } else {
                    Palette::muted_foreground()
                })
                .on_click(cx.listener(|ws, _, _, cx| {
                    ws.position_tab = PositionTab::Layers;
                    cx.notify();
                }))
                .child("Layers"),
        );

    let content = match active_tab {
        PositionTab::Layers => render_layers_tab_body(ws, cx).into_any_element(),
        PositionTab::Arrange => render_arrange_tab_body(ws, cx).into_any_element(),
    };

    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(tab_bar)
        .child(content)
}

fn render_layers_tab_body(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let slide = ws.active_slide();
    let total = slide.elements.len();
    let selected_id = ws.selected_id.clone();
    let selected_el = ws.selected_element().cloned();
    let filter = ws.layers_filter;

    let filter_bar = div()
        .p(px(3.0))
        .rounded(px(9.0))
        .bg(Palette::secondary())
        .flex()
        .gap(px(3.0))
        .child(
            div()
                .id("layers-filter-all")
                .flex_1()
                .h(px(28.0))
                .rounded(px(7.0))
                .bg(if filter == LayersFilter::All {
                    Palette::popover()
                } else {
                    gpui::transparent_black()
                })
                .when(filter == LayersFilter::All, |d| d.shadow(shadow::xs()))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.0))
                .font_weight(if filter == LayersFilter::All {
                    gpui::FontWeight::MEDIUM
                } else {
                    gpui::FontWeight::NORMAL
                })
                .text_color(if filter == LayersFilter::All {
                    Palette::foreground()
                } else {
                    Palette::muted_foreground()
                })
                .on_click(cx.listener(|ws, _, _, cx| {
                    ws.layers_filter = LayersFilter::All;
                    cx.notify();
                }))
                .child("All"),
        )
        .child(
            div()
                .id("layers-filter-overlap")
                .flex_1()
                .h(px(28.0))
                .rounded(px(7.0))
                .bg(if filter == LayersFilter::Overlapping {
                    Palette::popover()
                } else {
                    gpui::transparent_black()
                })
                .when(filter == LayersFilter::Overlapping, |d| {
                    d.shadow(shadow::xs())
                })
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.0))
                .font_weight(if filter == LayersFilter::Overlapping {
                    gpui::FontWeight::MEDIUM
                } else {
                    gpui::FontWeight::NORMAL
                })
                .text_color(if filter == LayersFilter::Overlapping {
                    Palette::foreground()
                } else {
                    Palette::muted_foreground()
                })
                .on_click(cx.listener(|ws, _, _, cx| {
                    ws.layers_filter = LayersFilter::Overlapping;
                    cx.notify();
                }))
                .child("Overlapping"),
        );

    // Elements listed from front (highest index) to back (index 0)
    let mut rows: Vec<gpui::AnyElement> = Vec::new();
    for (idx, el) in slide.elements.iter().enumerate().rev() {
        if filter == LayersFilter::Overlapping {
            if let Some(sel) = &selected_el {
                if el.id != sel.id && !elements_overlap(sel, el) {
                    continue;
                }
            }
        }

        let is_selected = selected_id.as_deref() == Some(el.id.as_str());
        let id_select = el.id.clone();
        let id_drag = el.id.clone();
        let id_drop = el.id.clone();
        let id_up = el.id.clone();
        let id_down = el.id.clone();
        let id_vis = el.id.clone();
        let drag_label = el.name.clone();
        let can_up = idx + 1 < total;
        let can_down = idx > 0;
        let visible = el.visible;

        let preview: gpui::AnyElement = match &el.kind {
            ElementKind::Shape { shape, fill, .. } => {
                let swatch_color = match fill {
                    Fill::Solid { color } => tokens::parse_hex(color),
                    Fill::LinearGradient { from, .. } => tokens::parse_hex(from),
                };
                let path = SharedString::from(format!("shapes/{}.svg", shape.slug()));
                div()
                    .w(px(30.0))
                    .h(px(30.0))
                    .rounded(px(6.0))
                    .bg(Palette::popover())
                    .border_1()
                    .border_color(Palette::border())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(svg().path(path).size(px(20.0)).text_color(swatch_color))
                    .into_any_element()
            }
            ElementKind::ImageFrame { mask, src, .. } => {
                let resolved = src
                    .as_deref()
                    .map(|s| ws.handle.resolve_asset_path(s))
                    .filter(|p| p.exists());
                let has_resolved = resolved.is_some();
                let thumb = element_cache::frame_thumbnail(*mask);
                div()
                    .w(px(30.0))
                    .h(px(30.0))
                    .rounded(px(6.0))
                    .overflow_hidden()
                    .bg(Palette::popover())
                    .border_1()
                    .border_color(Palette::border())
                    .flex()
                    .items_center()
                    .justify_center()
                    .when_some(resolved, |d, p| {
                        d.child(img(p).size_full().object_fit(ObjectFit::Cover))
                    })
                    .when(!has_resolved, |d| {
                        d.when_some(thumb, |d2, t| {
                            d2.child(img(t).size_full().object_fit(ObjectFit::Contain))
                        })
                    })
                    .into_any_element()
            }
            ElementKind::Text { content, color, .. } => {
                let snippet: String = content.replace('\n', " ").chars().take(14).collect();
                div()
                    .px(px(6.0))
                    .h(px(26.0))
                    .rounded(px(5.0))
                    .bg(Palette::popover())
                    .border_1()
                    .border_color(Palette::border())
                    .flex()
                    .items_center()
                    .text_size(px(10.5))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(tokens::parse_hex(color))
                    .child(if snippet.is_empty() {
                        "Text".into()
                    } else {
                        snippet
                    })
                    .into_any_element()
            }
            ElementKind::Badge { label, bg, fg, .. } => div()
                .px(px(7.0))
                .h(px(22.0))
                .rounded(px(11.0))
                .bg(tokens::parse_hex(bg))
                .flex()
                .items_center()
                .text_size(px(9.5))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(tokens::parse_hex(fg))
                .child(label.clone())
                .into_any_element(),
        };

        rows.push(
            div()
                .id(SharedString::from(format!("layer-row-{}", el.id)))
                .w_full()
                .h(px(46.0))
                .px(px(8.0))
                .rounded(px(9.0))
                .bg(if is_selected {
                    Palette::selection_fill()
                } else {
                    Palette::secondary()
                })
                .border_2()
                .border_color(if is_selected {
                    Palette::selection_blue()
                } else {
                    gpui::transparent_black()
                })
                .when(!visible, |d| d.opacity(0.48))
                .hover(|s| {
                    s.border_color(if is_selected {
                        Palette::selection_blue()
                    } else {
                        Palette::border()
                    })
                })
                .cursor_grab()
                .on_drag(DraggedLayer(id_drag), move |_, _, _, cx| {
                    let lbl = drag_label.clone();
                    cx.new(|_| DragLayerPreview(lbl))
                })
                .drag_over::<DraggedLayer>(|s, _, _, _| {
                    s.border_2().border_color(Palette::selection_blue())
                })
                .on_drop(cx.listener(move |ws, dragged: &DraggedLayer, _, cx| {
                    ws.move_layer_to_target(&dragged.0, &id_drop);
                    cx.notify();
                }))
                .on_click(cx.listener(move |ws, _, _, cx| {
                    ws.select_element(Some(id_select.clone()));
                    cx.notify();
                }))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                // Left: Grip handle + preview + name
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .flex_1()
                        .overflow_hidden()
                        .child(icon(Icon::GripVertical, 14.0, Palette::muted_foreground()))
                        .child(preview)
                        .child(
                            div()
                                .text_size(px(11.5))
                                .font_weight(if is_selected {
                                    gpui::FontWeight::SEMIBOLD
                                } else {
                                    gpui::FontWeight::MEDIUM
                                })
                                .text_color(Palette::foreground())
                                .overflow_hidden()
                                .child(el.name.clone()),
                        ),
                )
                // Right: Move up/down + Visibility toggle
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(2.0))
                        .child(
                            div()
                                .id(SharedString::from(format!("layer-up-{}", el.id)))
                                .w(px(20.0))
                                .h(px(22.0))
                                .rounded(px(4.0))
                                .when(can_up, |d| d.hover(|s| s.bg(Palette::accent_hover())).cursor_pointer())
                                .when(!can_up, |d| d.opacity(0.3))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(11.0))
                                .text_color(Palette::muted_foreground())
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |ws, _, _, cx| {
                                        cx.stop_propagation();
                                        if can_up {
                                            ws.reorder_element_by_id(&id_up, true);
                                            cx.notify();
                                        }
                                    }),
                                )
                                .child("↑"),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("layer-dn-{}", el.id)))
                                .w(px(20.0))
                                .h(px(22.0))
                                .rounded(px(4.0))
                                .when(can_down, |d| d.hover(|s| s.bg(Palette::accent_hover())).cursor_pointer())
                                .when(!can_down, |d| d.opacity(0.3))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(11.0))
                                .text_color(Palette::muted_foreground())
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |ws, _, _, cx| {
                                        cx.stop_propagation();
                                        if can_down {
                                            ws.reorder_element_by_id(&id_down, false);
                                            cx.notify();
                                        }
                                    }),
                                )
                                .child("↓"),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("layer-vis-{}", el.id)))
                                .w(px(22.0))
                                .h(px(22.0))
                                .rounded(px(4.0))
                                .hover(|s| s.bg(Palette::accent_hover()))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |ws, _, _, cx| {
                                        cx.stop_propagation();
                                        ws.toggle_element_visibility(&id_vis);
                                        cx.notify();
                                    }),
                                )
                                .child(icon(
                                    if visible { Icon::Eye } else { Icon::EyeOff },
                                    13.0,
                                    Palette::muted_foreground(),
                                )),
                        ),
                )
                .into_any_element(),
        );
    }

    let bg_color = match &slide.background {
        Fill::Solid { color } => tokens::parse_hex(color),
        Fill::LinearGradient { from, .. } => tokens::parse_hex(from),
    };
    let bg_selected = selected_id.is_none();

    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(filter_bar)
        .when(rows.is_empty(), |d| {
            d.child(
                div()
                    .py(px(14.0))
                    .text_size(px(11.5))
                    .text_color(Palette::muted_foreground())
                    .text_center()
                    .child(if filter == LayersFilter::Overlapping {
                        "Select an element to see overlapping layers."
                    } else {
                        "No elements on this slide yet."
                    }),
            )
        })
        .children(rows)
        // Bottom Page Background layer card
        .child(
            div()
                .id("layer-row-background")
                .w_full()
                .h(px(44.0))
                .px(px(10.0))
                .rounded(px(9.0))
                .bg(if bg_selected {
                    Palette::selection_fill()
                } else {
                    Palette::secondary()
                })
                .border_2()
                .border_color(if bg_selected {
                    Palette::selection_blue()
                } else {
                    gpui::transparent_black()
                })
                .hover(|s| s.border_color(Palette::border()))
                .cursor_pointer()
                .on_click(cx.listener(|ws, _, _, cx| {
                    ws.select_element(None);
                    cx.notify();
                }))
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
                                .w(px(42.0))
                                .h(px(24.0))
                                .rounded(px(4.0))
                                .bg(bg_color)
                                .border_1()
                                .border_color(Palette::border()),
                        )
                        .child(
                            div()
                                .text_size(px(11.5))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(Palette::muted_foreground())
                                .child("Background"),
                        ),
                )
                .child(
                    div()
                        .id("layer-bg-color-btn")
                        .px(px(7.0))
                        .py(px(3.0))
                        .rounded(px(5.0))
                        .hover(|s| s.bg(Palette::accent_hover()))
                        .text_size(px(10.5))
                        .text_color(Palette::selection_blue())
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|ws, _, _, cx| {
                                cx.stop_propagation();
                                ws.select_element(None);
                                ws.open_color_picker();
                                cx.notify();
                            }),
                        )
                        .child("Color"),
                ),
        )
}

fn arrange_btn(
    id: &'static str,
    label: &'static str,
    enabled: bool,
    on_press: impl Fn(&mut DeisgnrWorkspace, &mut Context<DeisgnrWorkspace>) + 'static,
    cx: &mut Context<DeisgnrWorkspace>,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_1()
        .h(px(34.0))
        .px(px(10.0))
        .rounded(px(8.0))
        .bg(Palette::popover())
        .border_1()
        .border_color(Palette::border())
        .when(enabled, |d| {
            d.hover(|s| s.border_color(Palette::selection_blue()).bg(Palette::secondary()))
                .cursor_pointer()
        })
        .when(!enabled, |d| d.opacity(0.42))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.0))
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(Palette::foreground())
        .on_click(cx.listener(move |ws, _, _, cx| {
            if enabled {
                on_press(ws, cx);
                cx.notify();
            }
        }))
        .child(label)
}

fn layer_numeric_input(
    ws: &DeisgnrWorkspace,
    id: &'static str,
    label: &'static str,
    field: LayerField,
    value_str: String,
    suffix: &'static str,
    enabled: bool,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let focused = ws.input_focus == InputFocus::LayerField(field);
    let display = if focused {
        format!("{}|", ws.layer_field_draft)
    } else if enabled {
        format!("{value_str}{suffix}")
    } else {
        "—".into()
    };
    let initial = value_str;

    div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .text_size(px(11.0))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(Palette::muted_foreground())
                .child(label),
        )
        .child(
            div()
                .id(id)
                .h(px(32.0))
                .px(px(8.0))
                .rounded(px(8.0))
                .bg(Palette::popover())
                .border_1()
                .border_color(if focused {
                    Palette::selection_blue()
                } else {
                    Palette::input()
                })
                .when(!enabled, |d| d.opacity(0.45))
                .when(enabled, |d| d.cursor_text())
                .flex()
                .items_center()
                .text_size(px(12.0))
                .font_family("Menlo")
                .text_color(Palette::foreground())
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |ws, _, window, cx| {
                        if !enabled {
                            return;
                        }
                        ws.focus_handle.focus(window, cx);
                        ws.layer_field_draft = initial.clone();
                        ws.input_focus = InputFocus::LayerField(field);
                        ws.text_all_selected = true;
                        cx.notify();
                    }),
                )
                .child(display),
        )
}

fn render_arrange_tab_body(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let slide = ws.active_slide();
    let total = slide.elements.len();
    let sel = ws.selected_element();
    let has_sel = sel.is_some();
    let sel_idx = sel.and_then(|s| slide.elements.iter().position(|e| e.id == s.id));
    let can_forward = sel_idx.is_some_and(|i| i + 1 < total);
    let can_backward = sel_idx.is_some_and(|i| i > 0);

    let (w_str, h_str, x_str, y_str, rot_str) = match sel {
        Some(el) => (
            format!("{:.0}", el.w),
            format!("{:.0}", el.h),
            format!("{:.0}", el.x),
            format!("{:.0}", el.y),
            format!("{:.0}", el.rotation),
        ),
        None => (
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        ),
    };
    let locked = ws.lock_aspect_ratio;

    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        // Layer order 2x2 grid
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .flex()
                        .gap(px(6.0))
                        .child(arrange_btn(
                            "arr-forward",
                            "↑ Forward",
                            can_forward,
                            |ws, _| ws.reorder_selected(true),
                            cx,
                        ))
                        .child(arrange_btn(
                            "arr-backward",
                            "↓ Backward",
                            can_backward,
                            |ws, _| ws.reorder_selected(false),
                            cx,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(6.0))
                        .child(arrange_btn(
                            "arr-to-front",
                            "⤒ To front",
                            can_forward,
                            |ws, _| ws.reorder_selected_extreme(true),
                            cx,
                        ))
                        .child(arrange_btn(
                            "arr-to-back",
                            "⤓ To back",
                            can_backward,
                            |ws, _| ws.reorder_selected_extreme(false),
                            cx,
                        )),
                ),
        )
        // Align to page
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(Palette::foreground())
                        .child("Align to page"),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(6.0))
                        .child(arrange_btn(
                            "aln-top",
                            "Top",
                            has_sel,
                            |ws, _| ws.align_selected(PageAlign::Top),
                            cx,
                        ))
                        .child(arrange_btn(
                            "aln-left",
                            "Left",
                            has_sel,
                            |ws, _| ws.align_selected(PageAlign::Left),
                            cx,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(6.0))
                        .child(arrange_btn(
                            "aln-middle",
                            "Middle",
                            has_sel,
                            |ws, _| ws.align_selected(PageAlign::Middle),
                            cx,
                        ))
                        .child(arrange_btn(
                            "aln-center",
                            "Center",
                            has_sel,
                            |ws, _| ws.align_selected(PageAlign::Center),
                            cx,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(6.0))
                        .child(arrange_btn(
                            "aln-bottom",
                            "Bottom",
                            has_sel,
                            |ws, _| ws.align_selected(PageAlign::Bottom),
                            cx,
                        ))
                        .child(arrange_btn(
                            "aln-right",
                            "Right",
                            has_sel,
                            |ws, _| ws.align_selected(PageAlign::Right),
                            cx,
                        )),
                )
                .child(arrange_btn(
                    "aln-center-both",
                    "Quick Center (X + Y)",
                    has_sel,
                    |ws, _| ws.align_selected(PageAlign::CenterBoth),
                    cx,
                )),
        )
        // Advanced numeric fields
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(Palette::foreground())
                        .child("Advanced"),
                )
                .child(
                    div()
                        .flex()
                        .items_end()
                        .gap(px(6.0))
                        .child(layer_numeric_input(
                            ws,
                            "adv-width",
                            "Width",
                            LayerField::Width,
                            w_str,
                            " px",
                            has_sel,
                            cx,
                        ))
                        .child(layer_numeric_input(
                            ws,
                            "adv-height",
                            "Height",
                            LayerField::Height,
                            h_str,
                            " px",
                            has_sel,
                            cx,
                        ))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(Palette::muted_foreground())
                                        .child("Ratio"),
                                )
                                .child(
                                    div()
                                        .id("adv-ratio-lock")
                                        .w(px(44.0))
                                        .h(px(32.0))
                                        .rounded(px(8.0))
                                        .bg(if locked {
                                            Palette::selection_fill()
                                        } else {
                                            Palette::popover()
                                        })
                                        .border_1()
                                        .border_color(if locked {
                                            Palette::selection_blue()
                                        } else {
                                            Palette::input()
                                        })
                                        .cursor_pointer()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .on_click(cx.listener(|ws, _, _, cx| {
                                            ws.lock_aspect_ratio = !ws.lock_aspect_ratio;
                                            cx.notify();
                                        }))
                                        .child(icon(
                                            if locked { Icon::Lock } else { Icon::Unlock },
                                            14.0,
                                            if locked {
                                                Palette::selection_blue()
                                            } else {
                                                Palette::foreground()
                                            },
                                        )),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(6.0))
                        .child(layer_numeric_input(
                            ws,
                            "adv-x",
                            "X",
                            LayerField::X,
                            x_str,
                            " px",
                            has_sel,
                            cx,
                        ))
                        .child(layer_numeric_input(
                            ws,
                            "adv-y",
                            "Y",
                            LayerField::Y,
                            y_str,
                            " px",
                            has_sel,
                            cx,
                        ))
                        .child(layer_numeric_input(
                            ws,
                            "adv-rot",
                            "Rotate",
                            LayerField::Rotate,
                            rot_str,
                            "°",
                            has_sel,
                            cx,
                        )),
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
