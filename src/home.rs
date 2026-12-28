use crate::canvas;
use crate::design::{Icon, Palette, components, geo, icon, shadow};
use crate::settings_modal;
use crate::updater::UpdateStatus;
use crate::workspace::{DeisgnrWorkspace, HomeSection, InputFocus};
use deisgnr_core::DesignFormat;
use gpui::{
    Context, InteractiveElement, IntoElement, MouseButton, ObjectFit, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, StyledImage, div, img, px, prelude::FluentBuilder,
};

/// Clean `quiet-md`-inspired Home Page:
/// - Left white sidebar (`224px`): Logo + `+ New Design` (opens Create Modal), `Open Folder…`, `Home` / `Recents`, bottom `⚙ Settings`
/// - Main plane: Live search, Create Design bar (`Slides`, `Instagram Post`, `Square`, `Custom Size`), and Recent Designs grid with real miniature cover previews.
pub fn render_home_page(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let search_focused = ws.input_focus == InputFocus::HomeSearch;
    let query = ws.home_search.trim().to_ascii_lowercase();

    let filtered_recents: Vec<_> = ws
        .recent_cards
        .iter()
        .filter(|card| {
            query.is_empty()
                || card.entry.title.to_ascii_lowercase().contains(&query)
                || card
                    .entry
                    .path
                    .to_string_lossy()
                    .to_ascii_lowercase()
                    .contains(&query)
        })
        .collect();

    let nav_items = [
        (HomeSection::All, Icon::Home, "Home"),
        (HomeSection::Recents, Icon::Clock, "Recents"),
    ];

    div()
        .id("deisgnr-home-root")
        .track_focus(&ws.focus_handle)
        .on_key_down(cx.listener(DeisgnrWorkspace::handle_key_down))
        .size_full()
        .bg(Palette::background())
        .font_family(".SystemUIFont")
        .text_color(Palette::foreground())
        .relative()
        .flex()
        .flex_row()
        // Left clean white sidebar
        .child(
            div()
                .w(px(224.0))
                .h_full()
                .bg(Palette::background())
                .border_r_1()
                .border_color(Palette::border())
                .pt(px(46.0))
                .px(px(14.0))
                .pb(px(14.0))
                .flex()
                .flex_col()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(14.0))
                        // Wordmark + App Logo
                        .child(
                            div()
                                .px(px(6.0))
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    img(crate::design::APP_LOGO_ASSET_PATH)
                                        .w(px(24.0))
                                        .h(px(24.0))
                                        .object_fit(ObjectFit::Contain),
                                )
                                .child(
                                    div()
                                        .text_size(px(15.0))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(Palette::foreground())
                                        .child("designr"),
                                ),
                        )
                        // Primary create & open actions
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .child(
                                    components::primary_button("home-new-btn", "+ New Design")
                                        .w_full()
                                        .h(px(34.0))
                                        .on_click(cx.listener(|ws, _, _, cx| {
                                            ws.open_create_modal(DesignFormat::Slides);
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    components::outline_button("home-open-btn", "Open Folder…")
                                        .w_full()
                                        .h(px(32.0))
                                        .on_click(cx.listener(|ws, _, _, cx| {
                                            ws.open_project_folder_dialog(cx);
                                        })),
                                ),
                        )
                        // Navigation links (Home, Recents)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .children(nav_items.into_iter().map(|(sec, ic, label)| {
                                    let active = ws.home_section == sec;
                                    div()
                                        .id(SharedString::from(format!("home-nav-{label}")))
                                        .h(px(32.0))
                                        .px(px(10.0))
                                        .rounded(geo::radius_row())
                                        .bg(if active {
                                            Palette::secondary()
                                        } else {
                                            gpui::transparent_black()
                                        })
                                        .hover(|s| s.bg(Palette::accent_hover()))
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |ws, _, _, cx| {
                                            ws.home_section = sec;
                                            cx.notify();
                                        }))
                                        .flex()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(icon(
                                            ic,
                                            15.0,
                                            if active {
                                                Palette::selection_blue()
                                            } else {
                                                Palette::muted_foreground()
                                            },
                                        ))
                                        .child(
                                            div()
                                                .text_size(px(13.0))
                                                .font_weight(if active {
                                                    gpui::FontWeight::MEDIUM
                                                } else {
                                                    gpui::FontWeight::NORMAL
                                                })
                                                .text_color(Palette::foreground())
                                                .child(label),
                                        )
                                })),
                        ),
                )
                // Bottom Settings trigger (with subtle update pill when a newer release exists)
                .child({
                    let update_tag = match &ws.update_status {
                        UpdateStatus::Available(rel) => Some(rel.tag_name.clone()),
                        UpdateStatus::ReadyToRestart { version, .. } => Some(format!("v{version}")),
                        _ => None,
                    };
                    div()
                        .id("home-settings-btn")
                        .h(px(34.0))
                        .px(px(10.0))
                        .rounded(geo::radius_row())
                        .hover(|s| s.bg(Palette::accent_hover()))
                        .cursor_pointer()
                        .on_click(cx.listener(|ws, _, _, cx| {
                            ws.open_settings_modal(cx);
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
                                .child(icon(Icon::Settings, 15.0, Palette::muted_foreground()))
                                .child(
                                    div()
                                        .text_size(px(13.0))
                                        .text_color(Palette::foreground())
                                        .child("Settings"),
                                ),
                        )
                        .when_some(update_tag, |d, tag| {
                            d.child(
                                div()
                                    .px(px(6.0))
                                    .py(px(1.5))
                                    .rounded(px(8.0))
                                    .bg(Palette::selection_blue())
                                    .text_size(px(10.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(Palette::primary_foreground())
                                    .child(tag),
                            )
                        })
                }),
        )
        // Main content plane
        .child(
            div()
                .id("home-main-scroll")
                .flex_1()
                .h_full()
                .overflow_y_scroll()
                .bg(Palette::desk())
                .shadow(shadow::plane())
                .px(px(36.0))
                .pt(px(36.0))
                .pb(px(40.0))
                .flex()
                .flex_col()
                .gap(px(28.0))
                // Top Header + Live Search
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_size(px(22.0))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(Palette::foreground())
                                        .child(match ws.home_section {
                                            HomeSection::All => "Home",
                                            HomeSection::Recents => "Recent Designs",
                                        }),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .text_color(Palette::muted_foreground())
                                        .child("Local-first designs crafted with AI & human precision"),
                                ),
                        )
                        .child(
                            div()
                                .id("home-search-box")
                                .w(px(240.0))
                                .h(px(34.0))
                                .px(px(12.0))
                                .rounded(geo::radius_control())
                                .bg(Palette::popover())
                                .border_1()
                                .border_color(if search_focused {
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
                                        ws.input_focus = InputFocus::HomeSearch;
                                        cx.notify();
                                    }),
                                )
                                .flex()
                                .items_center()
                                .text_size(px(12.5))
                                .text_color(if ws.home_search.is_empty() {
                                    Palette::muted_foreground()
                                } else {
                                    Palette::foreground()
                                })
                                .child(if ws.home_search.is_empty() {
                                    if search_focused {
                                        "Search designs…|".to_string()
                                    } else {
                                        "Search designs…".to_string()
                                    }
                                } else if search_focused {
                                    format!("{}|", ws.home_search)
                                } else {
                                    ws.home_search.clone()
                                }),
                        ),
                )
                // Create Design Bar: Slides | Instagram Post | Square | Custom Size
                .when(ws.home_section == HomeSection::All, |d| {
                    d.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(Palette::foreground())
                                    .child("Create Design"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap(px(14.0))
                                    .children(DesignFormat::all().iter().copied().map(|fmt| {
                                        render_format_card(fmt, cx)
                                    })),
                            ),
                    )
                })
                // Recent Designs Grid
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(Palette::foreground())
                                .child(format!("Recent Designs ({})", filtered_recents.len())),
                        )
                        .when(filtered_recents.is_empty(), |d| {
                            d.child(
                                div()
                                    .w_full()
                                    .p(px(32.0))
                                    .rounded(px(14.0))
                                    .bg(Palette::popover())
                                    .border_1()
                                    .border_color(Palette::border())
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap(px(10.0))
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .text_color(Palette::muted_foreground())
                                            .child("No recent designs found."),
                                    )
                                    .child(
                                        components::primary_button(
                                            "empty-create-btn",
                                            "+ New Design",
                                        )
                                        .on_click(cx.listener(|ws, _, _, cx| {
                                            ws.open_create_modal(DesignFormat::Slides);
                                            cx.notify();
                                        })),
                                    ),
                            )
                        })
                        .when(!filtered_recents.is_empty(), |d| {
                            d.child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap(px(16.0))
                                    .children(filtered_recents.into_iter().enumerate().map(
                                        |(idx, card)| {
                                            let path_open = card.entry.path.clone();
                                            let path_finder = card.entry.path.clone();
                                            let path_rm = card.entry.path.clone();
                                            let title = card.entry.title.clone();
                                            let slide_count = card.entry.slide_count;
                                            let folder_name = card
                                                .entry
                                                .path
                                                .file_name()
                                                .and_then(|n| n.to_str())
                                                .unwrap_or("deck")
                                                .to_string();

                                            let preview_w = 228.0;
                                            let preview_h = 128.0;

                                            div()
                                                .id(("recent-card", idx))
                                                .w(px(248.0))
                                                .p(px(10.0))
                                                .rounded(px(14.0))
                                                .bg(Palette::popover())
                                                .border_1()
                                                .border_color(Palette::border())
                                                .shadow(shadow::xs())
                                                .hover(|s| s.border_color(Palette::selection_blue()))
                                                .cursor_pointer()
                                                .on_click(cx.listener(
                                                    move |ws, _, window, cx| {
                                                        ws.open_project(
                                                            path_open.clone(),
                                                            false,
                                                            window,
                                                            cx,
                                                        );
                                                        cx.notify();
                                                    },
                                                ))
                                                .flex()
                                                .flex_col()
                                                .gap(px(8.0))
                                                .child(
                                                    div()
                                                        .w(px(preview_w))
                                                        .h(px(preview_h))
                                                        .rounded(px(8.0))
                                                        .bg(Palette::secondary())
                                                        .border_1()
                                                        .border_color(Palette::border())
                                                        .overflow_hidden()
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .when_some(
                                                            card.cover_slide.as_ref(),
                                                            |d, slide| {
                                                                let aspect =
                                                                    card.deck_w / card.deck_h.max(1.0);
                                                                let (tw, th) = if aspect >= preview_w / preview_h {
                                                                    (preview_w, preview_w / aspect)
                                                                } else {
                                                                    (preview_h * aspect, preview_h)
                                                                };
                                                                d.child(canvas::render_slide_thumbnail_async(
                                                                    ws,
                                                                    slide,
                                                                    card.deck_w,
                                                                    card.deck_h,
                                                                    tw,
                                                                    th,
                                                                    Some(&card.entry.path),
                                                                    None,
                                                                    false,
                                                                    cx,
                                                                ))
                                                            },
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .justify_between()
                                                        .child(
                                                            div()
                                                                .flex()
                                                                .flex_col()
                                                                .gap(px(1.0))
                                                                .overflow_hidden()
                                                                .child(
                                                                    div()
                                                                        .text_size(px(13.0))
                                                                        .font_weight(gpui::FontWeight::MEDIUM)
                                                                        .text_color(Palette::foreground())
                                                                        .child(title),
                                                                )
                                                                .child(
                                                                    div()
                                                                        .text_size(px(11.0))
                                                                        .text_color(Palette::muted_foreground())
                                                                        .child(format!(
                                                                            "{slide_count} page{} · {folder_name}",
                                                                            if slide_count == 1 { "" } else { "s" }
                                                                        )),
                                                                ),
                                                        )
                                                        .child(
                                                            div()
                                                                .flex()
                                                                .items_center()
                                                                .gap(px(2.0))
                                                                .child(
                                                                    div()
                                                                        .id(("rec-finder", idx))
                                                                        .px(px(6.0))
                                                                        .py(px(3.0))
                                                                        .rounded(px(6.0))
                                                                        .hover(|s| s.bg(Palette::accent_hover()))
                                                                        .text_size(px(10.5))
                                                                        .text_color(Palette::muted_foreground())
                                                                        .on_mouse_down(
                                                                            MouseButton::Left,
                                                                            cx.listener(|_, _, _, cx| {
                                                                                cx.stop_propagation();
                                                                            }),
                                                                        )
                                                                        .on_click(cx.listener(
                                                                            move |_, _, _, _| {
                                                                                let _ = std::process::Command::new("open")
                                                                                    .arg(&path_finder)
                                                                                    .spawn();
                                                                            },
                                                                        ))
                                                                        .child(icon(Icon::ArrowUpRight, 13.0, Palette::muted_foreground())),
                                                                )
                                                                .child(
                                                                    div()
                                                                        .id(("rec-rm", idx))
                                                                        .px(px(6.0))
                                                                        .py(px(3.0))
                                                                        .rounded(px(6.0))
                                                                        .hover(|s| s.bg(Palette::accent_hover()))
                                                                        .text_size(px(11.0))
                                                                        .text_color(Palette::muted_foreground())
                                                                        .on_mouse_down(
                                                                            MouseButton::Left,
                                                                            cx.listener(|_, _, _, cx| {
                                                                                cx.stop_propagation();
                                                                            }),
                                                                        )
                                                                        .on_click(cx.listener(
                                                                            move |ws, _, _, cx| {
                                                                                ws.remove_recent(&path_rm);
                                                                                cx.notify();
                                                                            },
                                                                        ))
                                                                        .child("×"),
                                                                ),
                                                        ),
                                                )
                                        },
                                    )),
                            )
                        }),
                ),
        )
        // Create New Design Modal
        .when(ws.create_modal_open, |d| {
            d.child(render_create_design_modal(ws, cx))
        })
        // Settings Modal
        .when(ws.settings_open, |d| {
            d.child(settings_modal::render_settings_modal(ws, cx))
        })
}

fn render_format_card(
    fmt: DesignFormat,
    cx: &mut Context<DeisgnrWorkspace>,
) -> gpui::AnyElement {
    let label = fmt.label();
    let (box_w, box_h) = match fmt {
        DesignFormat::Slides => (72.0, 42.0),
        DesignFormat::InstagramPost => (44.0, 56.0),
        DesignFormat::Square => (50.0, 50.0),
        DesignFormat::Custom => (58.0, 44.0),
    };

    div()
        .id(SharedString::from(format!("fmt-{label}")))
        .w(px(196.0))
        .p(px(10.0))
        .rounded(px(14.0))
        .bg(Palette::popover())
        .border_1()
        .border_color(Palette::border())
        .shadow(shadow::xs())
        .hover(|s| s.border_color(Palette::selection_blue()))
        .cursor_pointer()
        .on_click(cx.listener(move |ws, _, window, cx| {
            if fmt == DesignFormat::Custom {
                ws.open_create_modal(DesignFormat::Custom);
            } else {
                let (w, h) = fmt.default_dimensions();
                ws.create_sized_project(fmt.label(), w, h, window, cx);
            }
            cx.notify();
        }))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .w_full()
                .h(px(92.0))
                .rounded(px(8.0))
                .bg(Palette::secondary())
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .w(px(box_w))
                        .h(px(box_h))
                        .rounded(px(6.0))
                        .bg(Palette::popover())
                        .border_1()
                        .border_color(if fmt == DesignFormat::Custom {
                            Palette::selection_blue()
                        } else {
                            Palette::border()
                        })
                        .shadow(shadow::xs())
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(fmt == DesignFormat::Custom, |d| {
                            d.text_size(px(14.0))
                                .text_color(Palette::selection_blue())
                                .child("px")
                        }),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(1.0))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(Palette::foreground())
                        .child(label),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(Palette::muted_foreground())
                        .child(fmt.subtitle()),
                ),
        )
        .into_any_element()
}

fn render_create_design_modal(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let title_focused = ws.input_focus == InputFocus::CreateTitle;
    let w_focused = ws.input_focus == InputFocus::CreateWidth;
    let h_focused = ws.input_focus == InputFocus::CreateHeight;

    div()
        .id("create-modal-scrim")
        .absolute()
        .inset_0()
        .occlude()
        .bg(gpui::rgba(0x00000055))
        .flex()
        .items_center()
        .justify_center()
        .on_scroll(cx.listener(|_, _, _, cx| cx.stop_propagation()))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|ws, _, _, cx| {
                ws.create_modal_open = false;
                ws.input_focus = InputFocus::Canvas;
                cx.notify();
            }),
        )
        .child(
            div()
                .id("create-modal-card")
                .w(px(460.0))
                .p(px(22.0))
                .rounded(px(16.0))
                .bg(Palette::background())
                .shadow(shadow::popover())
                .on_scroll(cx.listener(|_, _, _, cx| cx.stop_propagation()))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|_, _, _, cx| cx.stop_propagation()),
                )
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(16.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(Palette::foreground())
                                .child("Create New Design"),
                        )
                        .child(
                            components::ghost_button("create-modal-x", "×", false).on_click(
                                cx.listener(|ws, _, _, cx| {
                                    ws.create_modal_open = false;
                                    ws.input_focus = InputFocus::Canvas;
                                    cx.notify();
                                }),
                            ),
                        ),
                )
                // Design type pills
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(6.0))
                        .children(DesignFormat::all().iter().copied().map(|fmt| {
                            let active = ws.create_format == fmt;
                            div()
                                .id(SharedString::from(format!("cr-fmt-{}", fmt.label())))
                                .px(px(10.0))
                                .py(px(6.0))
                                .rounded(geo::radius_row())
                                .bg(if active {
                                    Palette::selection_fill()
                                } else {
                                    Palette::secondary()
                                })
                                .border_1()
                                .border_color(if active {
                                    Palette::selection_blue()
                                } else {
                                    Palette::border()
                                })
                                .cursor_pointer()
                                .on_click(cx.listener(move |ws, _, _, cx| {
                                    ws.create_format = fmt;
                                    if fmt != DesignFormat::Custom {
                                        let (w, h) = fmt.default_dimensions();
                                        ws.create_width_draft = format!("{}", w as i32);
                                        ws.create_height_draft = format!("{}", h as i32);
                                    }
                                    cx.notify();
                                }))
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(if active {
                                    Palette::selection_blue()
                                } else {
                                    Palette::foreground()
                                })
                                .child(fmt.label())
                        })),
                )
                // Design Name input
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(5.0))
                        .child(
                            div()
                                .text_size(px(11.5))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(Palette::muted_foreground())
                                .child("Design Name"),
                        )
                        .child(
                            div()
                                .id("cr-title-input")
                                .h(px(36.0))
                                .px(px(10.0))
                                .rounded(geo::radius_row())
                                .bg(Palette::popover())
                                .border_1()
                                .border_color(if title_focused {
                                    Palette::selection_blue()
                                } else {
                                    Palette::input()
                                })
                                .cursor_text()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|ws, _, window, cx| {
                                        cx.stop_propagation();
                                        ws.focus_handle.focus(window, cx);
                                        ws.input_focus = InputFocus::CreateTitle;
                                        cx.notify();
                                    }),
                                )
                                .flex()
                                .items_center()
                                .text_size(px(13.0))
                                .text_color(Palette::foreground())
                                .child(if title_focused {
                                    format!("{}|", ws.create_title_draft)
                                } else {
                                    ws.create_title_draft.clone()
                                }),
                        ),
                )
                // Width & Height px inputs
                .child(
                    div()
                        .flex()
                        .gap(px(12.0))
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap(px(5.0))
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(Palette::muted_foreground())
                                        .child("Width (px)"),
                                )
                                .child(
                                    div()
                                        .id("cr-w-input")
                                        .h(px(36.0))
                                        .px(px(10.0))
                                        .rounded(geo::radius_row())
                                        .bg(Palette::popover())
                                        .border_1()
                                        .border_color(if w_focused {
                                            Palette::selection_blue()
                                        } else {
                                            Palette::input()
                                        })
                                        .cursor_text()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|ws, _, window, cx| {
                                                cx.stop_propagation();
                                                ws.focus_handle.focus(window, cx);
                                                ws.input_focus = InputFocus::CreateWidth;
                                                ws.create_format = DesignFormat::Custom;
                                                cx.notify();
                                            }),
                                        )
                                        .flex()
                                        .items_center()
                                        .font_family("Menlo")
                                        .text_size(px(13.0))
                                        .text_color(Palette::foreground())
                                        .child(if w_focused {
                                            format!("{}|", ws.create_width_draft)
                                        } else {
                                            ws.create_width_draft.clone()
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap(px(5.0))
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(Palette::muted_foreground())
                                        .child("Height (px)"),
                                )
                                .child(
                                    div()
                                        .id("cr-h-input")
                                        .h(px(36.0))
                                        .px(px(10.0))
                                        .rounded(geo::radius_row())
                                        .bg(Palette::popover())
                                        .border_1()
                                        .border_color(if h_focused {
                                            Palette::selection_blue()
                                        } else {
                                            Palette::input()
                                        })
                                        .cursor_text()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|ws, _, window, cx| {
                                                cx.stop_propagation();
                                                ws.focus_handle.focus(window, cx);
                                                ws.input_focus = InputFocus::CreateHeight;
                                                ws.create_format = DesignFormat::Custom;
                                                cx.notify();
                                            }),
                                        )
                                        .flex()
                                        .items_center()
                                        .font_family("Menlo")
                                        .text_size(px(13.0))
                                        .text_color(Palette::foreground())
                                        .child(if h_focused {
                                            format!("{}|", ws.create_height_draft)
                                        } else {
                                            ws.create_height_draft.clone()
                                        }),
                                ),
                        ),
                )
                // Footer actions
                .child(
                    div()
                        .pt(px(4.0))
                        .flex()
                        .justify_end()
                        .gap(px(8.0))
                        .child(
                            components::outline_button("cr-cancel", "Cancel").on_click(
                                cx.listener(|ws, _, _, cx| {
                                    ws.create_modal_open = false;
                                    ws.input_focus = InputFocus::Canvas;
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            components::primary_button("cr-submit", "Create Design").on_click(
                                cx.listener(|ws, _, window, cx| {
                                    ws.submit_create_modal(window, cx);
                                    cx.notify();
                                }),
                            ),
                        ),
                ),
        )
}
