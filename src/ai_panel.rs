use crate::design::{Icon, Palette, components, geo, icon, shadow, tokens};
use crate::workspace::{AiMode, ComposerMenu, DeisgnrWorkspace, InputFocus};
use deisgnr_agent::{ChatRole, PermissionMode, StepStatus};
use gpui::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px, prelude::FluentBuilder,
};

/// Native Streaming Chat UI powered by `agy`/`claude` `--output-format stream-json`,
/// with `/` slash-command skill autocomplete, attachable skill chips, `+` Agent/Skills menu,
/// two-level Model → Reasoning Effort selector, and optional Raw Terminal fallback.
pub fn render_ai_panel(
    ws: &DeisgnrWorkspace,
    width: f32,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let prompt_focused = ws.input_focus == InputFocus::Prompt;
    let term_focused = ws.input_focus == InputFocus::Terminal;
    let is_chat = ws.ai_mode == AiMode::Chat;
    let is_streaming = ws.active_turn.is_some();
    let dark = tokens::is_dark();

    let (model_name, effort_name) = ws
        .active_provider_kind
        .selection_display(&ws.selected_model_id, &ws.selected_effort_id);

    // Show `/` slash-command skill autocomplete whenever draft starts with `/`
    let slash_query = ws
        .prompt_draft
        .strip_prefix('/')
        .map(|s| s.trim().to_ascii_lowercase());
    let show_slash_menu = is_chat && slash_query.is_some();

    div()
        .w(px(width))
        .h_full()
        .overflow_hidden()
        .bg(Palette::background())
        .border_l_1()
        .border_color(Palette::border())
        .flex()
        .flex_col()
        .relative()
        // Main area: Native Streaming Chat OR optional Raw Terminal
        .when(is_chat, |d| d.child(render_chat_thread(ws, cx)))
        .when(!is_chat, |d| {
            let rows = ws.pty_snapshot.rows.clone();
            d.child(
                div()
                    .id("pty-terminal-view")
                    .flex_1()
                    .mx(px(12.0))
                    .mt(px(12.0))
                    .p(px(12.0))
                    .rounded(geo::radius_control())
                    .bg(if dark {
                        tokens::hex(0x141414)
                    } else {
                        Palette::secondary()
                    })
                    .border_1()
                    .border_color(if term_focused {
                        Palette::selection_blue()
                    } else {
                        Palette::border()
                    })
                    .overflow_hidden()
                    .cursor_text()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|ws, _, window, cx| {
                            ws.composer_menu = ComposerMenu::None;
                            ws.model_picker_family = None;
                            ws.focus_handle.focus(window, cx);
                            ws.input_focus = InputFocus::Terminal;
                            cx.notify();
                        }),
                    )
                    .flex()
                    .flex_col()
                    .font_family("Menlo")
                    .text_size(px(11.0))
                    .line_height(px(16.0))
                    .text_color(Palette::foreground())
                    .children(rows.into_iter().map(|line| {
                        div()
                            .h(px(16.0))
                            .overflow_hidden()
                            .child(if line.trim().is_empty() {
                                " ".to_string()
                            } else {
                                line
                            })
                    })),
            )
        })
        // Slash-command `/` Skill Autocomplete popover
        .when(show_slash_menu, |d| {
            d.child(render_slash_skill_menu(
                ws,
                slash_query.as_deref().unwrap_or(""),
                cx,
            ))
        })
        // Popover menu above composer (`+` menu OR two-level `Model → Reasoning Effort` menu)
        .when(!show_slash_menu && ws.composer_menu != ComposerMenu::None, |d| {
            d.child(render_composer_popover(ws, cx))
        })
        // Antigravity-style rounded bottom composer
        .child(
            div()
                .p(px(12.0))
                .child(
                    div()
                        .rounded(px(16.0))
                        .bg(Palette::popover())
                        .border_1()
                        .border_color(if prompt_focused {
                            Palette::selection_blue()
                        } else {
                            Palette::border()
                        })
                        .shadow(shadow::xs())
                        .p(px(10.0))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        // Attached Skill Chips row (removable)
                        .when(!ws.attached_skill_ids.is_empty(), |d| {
                            d.child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap(px(5.0))
                                    .children(ws.attached_skill_ids.iter().cloned().map(|sid| {
                                        let sid_rm = sid.clone();
                                        div()
                                            .id(SharedString::from(format!("att-sk-{sid}")))
                                            .px(px(8.0))
                                            .py(px(3.0))
                                            .rounded(px(10.0))
                                            .bg(Palette::selection_fill())
                                            .border_1()
                                            .border_color(Palette::selection_blue())
                                            .cursor_pointer()
                                            .on_click(cx.listener(move |ws, _, _, cx| {
                                                ws.toggle_attach_skill(&sid_rm);
                                                cx.notify();
                                            }))
                                            .flex()
                                            .items_center()
                                            .gap(px(4.0))
                                            .text_size(px(11.0))
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .text_color(Palette::selection_blue())
                                            .child(format!("✦ /{sid} ×"))
                                    })),
                            )
                        })
                        // Prompt text area
                        .child(
                            div()
                                .id("prompt-box")
                                .min_h(px(44.0))
                                .px(px(4.0))
                                .py(px(2.0))
                                .cursor_text()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|ws, _, window, cx| {
                                        ws.composer_menu = ComposerMenu::None;
                                        ws.model_picker_family = None;
                                        ws.focus_handle.focus(window, cx);
                                        ws.input_focus = InputFocus::Prompt;
                                        cx.notify();
                                    }),
                                )
                                .text_size(px(13.0))
                                .text_color(if ws.prompt_draft.is_empty() {
                                    Palette::muted_foreground()
                                } else {
                                    Palette::foreground()
                                })
                                .child(if ws.prompt_draft.is_empty() {
                                    if prompt_focused {
                                        "Ask AI or type / for skills…|".to_string()
                                    } else {
                                        "Ask AI or type / for skills…".to_string()
                                    }
                                } else if prompt_focused {
                                    format!("{}|", ws.prompt_draft)
                                } else {
                                    ws.prompt_draft.clone()
                                }),
                        )
                        // Composer bottom row: `+` | `✦ Gemini Neon Medium ▾` ..... `→` / `■`
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(4.0))
                                        // `+` button (Skills, Agent CLI, New Chat, Raw Terminal)
                                        .child(
                                            div()
                                                .id("composer-plus-btn")
                                                .w(px(28.0))
                                                .h(px(28.0))
                                                .rounded(px(14.0))
                                                .bg(if ws.composer_menu == ComposerMenu::Plus {
                                                    Palette::accent()
                                                } else {
                                                    gpui::transparent_black()
                                                })
                                                .hover(|s| s.bg(Palette::accent_hover()))
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_size(px(16.0))
                                                .text_color(Palette::muted_foreground())
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(|_, _, _, cx| cx.stop_propagation()),
                                                )
                                                .on_click(cx.listener(|ws, _, _, cx| {
                                                    ws.model_picker_family = None;
                                                    ws.composer_menu =
                                                        if ws.composer_menu == ComposerMenu::Plus {
                                                            ComposerMenu::None
                                                        } else {
                                                            ComposerMenu::Plus
                                                        };
                                                    cx.notify();
                                                }))
                                                .child("+"),
                                        )
                                        // `✦ Gemini Neon Medium ▾` model + effort selector
                                        .child(
                                            div()
                                                .id("composer-model-btn")
                                                .h(px(28.0))
                                                .px(px(8.0))
                                                .rounded(geo::radius_row())
                                                .bg(if ws.composer_menu == ComposerMenu::Model {
                                                    Palette::accent()
                                                } else {
                                                    gpui::transparent_black()
                                                })
                                                .hover(|s| s.bg(Palette::accent_hover()))
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .gap(px(5.0))
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(|_, _, _, cx| cx.stop_propagation()),
                                                )
                                                .on_click(cx.listener(|ws, _, _, cx| {
                                                    ws.model_picker_family = None;
                                                    ws.composer_menu =
                                                        if ws.composer_menu == ComposerMenu::Model {
                                                            ComposerMenu::None
                                                        } else {
                                                            ComposerMenu::Model
                                                        };
                                                    cx.notify();
                                                }))
                                                .child(icon(
                                                    Icon::Sparkles,
                                                    13.0,
                                                    Palette::selection_blue(),
                                                ))
                                                .child(
                                                    div()
                                                        .text_size(px(12.0))
                                                        .font_weight(gpui::FontWeight::MEDIUM)
                                                        .text_color(Palette::foreground())
                                                        .child(model_name),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(11.5))
                                                        .text_color(Palette::muted_foreground())
                                                        .child(effort_name),
                                                )
                                                .child(icon(
                                                    Icon::ChevronDown,
                                                    12.0,
                                                    Palette::muted_foreground(),
                                                )),
                                        ),
                                )
                                // Right side: `🛡 Edit/Auto/Turbo ▾` pill + circular `→` Send / `■` Stop
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(
                                            div()
                                                .id("composer-perm-btn")
                                                .h(px(28.0))
                                                .px(px(8.0))
                                                .rounded(geo::radius_row())
                                                .bg(if ws.composer_menu == ComposerMenu::Permission {
                                                    Palette::accent()
                                                } else {
                                                    gpui::transparent_black()
                                                })
                                                .hover(|s| s.bg(Palette::accent_hover()))
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .gap(px(4.0))
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(|_, _, _, cx| cx.stop_propagation()),
                                                )
                                                .on_click(cx.listener(|ws, _, _, cx| {
                                                    ws.model_picker_family = None;
                                                    ws.composer_menu = if ws.composer_menu
                                                        == ComposerMenu::Permission
                                                    {
                                                        ComposerMenu::None
                                                    } else {
                                                        ComposerMenu::Permission
                                                    };
                                                    cx.notify();
                                                }))
                                                .child(icon(
                                                    Icon::Shield,
                                                    13.0,
                                                    match ws.permission_mode {
                                                        PermissionMode::Turbo => {
                                                            Palette::warning()
                                                        }
                                                        PermissionMode::Plan
                                                        | PermissionMode::Auto => {
                                                            Palette::selection_blue()
                                                        }
                                                        PermissionMode::Edit => {
                                                            Palette::muted_foreground()
                                                        }
                                                    },
                                                ))
                                                .child(
                                                    div()
                                                        .text_size(px(11.5))
                                                        .font_weight(gpui::FontWeight::MEDIUM)
                                                        .text_color(Palette::foreground())
                                                        .child(ws.permission_mode.label()),
                                                )
                                                .child(icon(
                                                    Icon::ChevronDown,
                                                    12.0,
                                                    Palette::muted_foreground(),
                                                )),
                                        )
                                        .child(
                                            div()
                                                .id("composer-send-btn")
                                                .w(px(30.0))
                                                .h(px(30.0))
                                                .rounded(px(15.0))
                                                .bg(if is_streaming {
                                                    Palette::destructive()
                                                } else {
                                                    Palette::primary()
                                                })
                                                .hover(|s| s.opacity(0.85))
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_size(px(if is_streaming {
                                                    11.0
                                                } else {
                                                    14.0
                                                }))
                                                .font_weight(gpui::FontWeight::BOLD)
                                                .text_color(Palette::primary_foreground())
                                                .on_click(cx.listener(move |ws, _, _, cx| {
                                                    if is_streaming {
                                                        ws.cancel_active_turn();
                                                    } else {
                                                        let draft = ws.prompt_draft.clone();
                                                        ws.send_ai_prompt(&draft);
                                                    }
                                                    cx.notify();
                                                }))
                                                .child(icon(
                                                    if is_streaming {
                                                        Icon::Square
                                                    } else {
                                                        Icon::ArrowRight
                                                    },
                                                    if is_streaming { 12.0 } else { 14.0 },
                                                    Palette::primary_foreground(),
                                                )),
                                        ),
                                ),
                        ),
                ),
        )
}

fn render_chat_thread(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let empty = ws.chat_messages.is_empty();

    div()
        .id("native-chat-scroll")
        .flex_1()
        .overflow_y_scroll()
        .px(px(14.0))
        .pt(px(16.0))
        .pb(px(8.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|ws, _, _, cx| {
                if ws.composer_menu != ComposerMenu::None {
                    ws.composer_menu = ComposerMenu::None;
                    ws.model_picker_family = None;
                    cx.notify();
                }
            }),
        )
        .flex()
        .flex_col()
        .gap(px(14.0))
        .when(empty, |d| {
            d.justify_center().items_center().child(
                div()
                    .px(px(16.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(18.0))
                            .text_color(Palette::selection_blue())
                            .child("✦"),
                    )
                    .child(
                        div()
                            .text_size(px(13.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(Palette::foreground())
                            .text_center()
                            .child("Design slides together"),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(Palette::muted_foreground())
                            .text_center()
                            .child("Ask AI to redesign a slide, build a Bento grid, or type / to attach a skill."),
                    ),
            )
        })
        .children(ws.chat_messages.iter().enumerate().map(|(idx, msg)| {
            match msg.role {
                ChatRole::User => div()
                    .id(("chat-msg", idx))
                    .w_full()
                    .flex()
                    .justify_end()
                    .child(
                        div()
                            .max_w(px(284.0))
                            .px(px(12.0))
                            .py(px(9.0))
                            .rounded(px(14.0))
                            .bg(Palette::secondary())
                            .flex()
                            .flex_col()
                            .gap(px(5.0))
                            .when(!msg.skills_used.is_empty(), |d| {
                                d.child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .gap(px(4.0))
                                        .children(msg.skills_used.iter().map(|s| {
                                            div()
                                                .px(px(6.0))
                                                .py(px(1.0))
                                                .rounded(px(8.0))
                                                .bg(Palette::selection_fill())
                                                .text_size(px(10.0))
                                                .font_weight(gpui::FontWeight::MEDIUM)
                                                .text_color(Palette::selection_blue())
                                                .child(format!("/{s}"))
                                        })),
                                )
                            })
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .text_color(Palette::foreground())
                                    .child(msg.text.clone()),
                            ),
                    ),
                ChatRole::Assistant => {
                    let body = if msg.text.is_empty() && msg.streaming {
                        "Thinking…".to_string()
                    } else if msg.streaming {
                        format!("{} ▍", msg.text)
                    } else {
                        msg.text.clone()
                    };
                    let failed_details: Vec<String> = msg
                        .steps
                        .iter()
                        .filter(|s| s.status == StepStatus::Failed)
                        .filter_map(|s| s.detail.clone())
                        .collect();
                    div()
                        .id(("chat-msg", idx))
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        // Inline compact tool-call / canvas-sync step pills
                        .when(!msg.steps.is_empty(), |d| {
                            d.child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap(px(5.0))
                                    .children(msg.steps.iter().map(|st| {
                                        let (ic, col) = match st.status {
                                            StepStatus::Running => {
                                                (Icon::Loader, Palette::selection_blue())
                                            }
                                            StepStatus::Done => (Icon::Check, Palette::success()),
                                            StepStatus::Failed => (Icon::X, Palette::destructive()),
                                        };
                                        div()
                                            .px(px(8.0))
                                            .py(px(3.0))
                                            .rounded(px(10.0))
                                            .bg(Palette::secondary())
                                            .border_1()
                                            .border_color(if st.status == StepStatus::Failed {
                                                Palette::destructive()
                                            } else {
                                                Palette::border()
                                            })
                                            .flex()
                                            .items_center()
                                            .gap(px(5.0))
                                            .child(icon(ic, 11.0, col))
                                            .child(
                                                div()
                                                    .text_size(px(10.5))
                                                    .text_color(Palette::muted_foreground())
                                                    .child(st.label.clone()),
                                            )
                                    })),
                            )
                        })
                        .when(!failed_details.is_empty(), |d| {
                            d.child(
                                div()
                                    .p(px(8.0))
                                    .rounded(geo::radius_row())
                                    .bg(Palette::secondary())
                                    .border_1()
                                    .border_color(Palette::destructive())
                                    .text_size(px(11.0))
                                    .text_color(Palette::destructive())
                                    .child(failed_details.join("\n")),
                            )
                        })
                        .child(
                            div()
                                .text_size(px(13.0))
                                .line_height(px(19.0))
                                .text_color(if msg.text.is_empty() && msg.streaming {
                                    Palette::muted_foreground()
                                } else {
                                    Palette::foreground()
                                })
                                .child(body),
                        )
                }
                ChatRole::Error => {
                    let is_perm_err = msg.text.contains("permission")
                        || msg.text.contains("auto-denied")
                        || msg.text.contains("dangerously-skip-permissions");
                    div()
                        .id(("chat-msg", idx))
                        .w_full()
                        .p(px(10.0))
                        .rounded(geo::radius_control())
                        .bg(Palette::secondary())
                        .border_1()
                        .border_color(Palette::destructive())
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(Palette::destructive())
                                .child(msg.text.clone()),
                        )
                        .when(is_perm_err, |d| {
                            d.child(
                                div()
                                    .id(("retry-turbo", idx))
                                    .h(px(30.0))
                                    .px(px(12.0))
                                    .rounded(geo::radius_control())
                                    .bg(Palette::primary())
                                    .hover(|s| s.opacity(0.9))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .gap(px(6.0))
                                    .on_click(cx.listener(|ws, _, _, cx| {
                                        ws.retry_in_turbo();
                                        cx.notify();
                                    }))
                                    .child(icon(Icon::Shield, 13.0, Palette::primary_foreground()))
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .text_color(Palette::primary_foreground())
                                            .child("Switch to Turbo & Retry"),
                                    ),
                            )
                        })
                }
            }
        }))
}

fn render_slash_skill_menu(
    ws: &DeisgnrWorkspace,
    query: &str,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let matches: Vec<_> = ws
        .skills
        .iter()
        .filter(|s| {
            query.is_empty()
                || s.name.to_ascii_lowercase().contains(query)
                || s.description.to_ascii_lowercase().contains(query)
        })
        .take(7)
        .collect();

    div()
        .id("slash-skill-menu")
        .mx(px(12.0))
        .p(px(8.0))
        .rounded(px(14.0))
        .bg(Palette::popover())
        .shadow(shadow::popover())
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|_, _, _, cx| cx.stop_propagation()),
        )
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .px(px(8.0))
                .py(px(4.0))
                .text_size(px(10.5))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(Palette::muted_foreground())
                .child("SKILLS & PLUGINS"),
        )
        .when(matches.is_empty(), |d| {
            d.child(
                div()
                    .px(px(8.0))
                    .py(px(6.0))
                    .text_size(px(12.0))
                    .text_color(Palette::muted_foreground())
                    .child("No matching skills"),
            )
        })
        .children(matches.into_iter().map(|sk| {
            let sid = sk.id.clone();
            let attached = ws.attached_skill_ids.contains(&sid);
            div()
                .id(SharedString::from(format!("slash-sk-{sid}")))
                .px(px(8.0))
                .py(px(6.0))
                .rounded(geo::radius_row())
                .bg(if attached {
                    Palette::accent()
                } else {
                    gpui::transparent_black()
                })
                .hover(|s| s.bg(Palette::accent_hover()))
                .cursor_pointer()
                .on_click(cx.listener(move |ws, _, _, cx| {
                    if !ws.attached_skill_ids.contains(&sid) {
                        ws.attached_skill_ids.push(sid.clone());
                    }
                    ws.prompt_draft.clear();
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
                                .text_size(px(12.5))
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
                        .text_size(px(11.0))
                        .text_color(Palette::muted_foreground())
                        .child(sk.description.clone()),
                )
        }))
}

fn render_composer_popover(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let mut box_el = div()
        .id("composer-popover")
        .mx(px(12.0))
        .p(px(8.0))
        .rounded(px(14.0))
        .bg(Palette::popover())
        .shadow(shadow::popover())
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|_, _, _, cx| cx.stop_propagation()),
        )
        .flex()
        .flex_col()
        .gap(px(2.0));

    match ws.composer_menu {
        ComposerMenu::Plus => {
            box_el = box_el
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(4.0))
                        .text_size(px(10.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(Palette::muted_foreground())
                        .child("ATTACH SKILL"),
                )
                .children(ws.skills.iter().take(5).map(|sk| {
                    let sid = sk.id.clone();
                    let attached = ws.attached_skill_ids.contains(&sid);
                    div()
                        .id(SharedString::from(format!("plus-sk-{sid}")))
                        .h(px(30.0))
                        .px(px(8.0))
                        .rounded(geo::radius_row())
                        .bg(if attached {
                            Palette::selection_fill()
                        } else {
                            gpui::transparent_black()
                        })
                        .hover(|s| s.bg(Palette::accent_hover()))
                        .cursor_pointer()
                        .on_click(cx.listener(move |ws, _, _, cx| {
                            ws.toggle_attach_skill(&sid);
                            ws.composer_menu = ComposerMenu::None;
                            cx.notify();
                        }))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(Palette::foreground())
                                .child(format!("✦ /{}", sk.name)),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(if attached {
                                    Palette::selection_blue()
                                } else {
                                    Palette::muted_foreground()
                                })
                                .child(if attached { "✓" } else { sk.source.label() }),
                        )
                }))
                .child(div().my(px(4.0)).h(px(1.0)).w_full().bg(Palette::border()))
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(4.0))
                        .text_size(px(10.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(Palette::muted_foreground())
                        .child("AGENT CLI"),
                )
                .children(ws.providers.iter().map(|prov| {
                    let kind = prov.kind;
                    let selected = ws.active_provider_kind == kind;
                    let installed = prov.is_installed();
                    let status = prov.status_label();
                    div()
                        .id(SharedString::from(format!("plus-prov-{}", kind.short_name())))
                        .h(px(30.0))
                        .px(px(8.0))
                        .rounded(geo::radius_row())
                        .bg(if selected {
                            Palette::accent()
                        } else {
                            gpui::transparent_black()
                        })
                        .hover(|s| s.bg(Palette::accent_hover()))
                        .cursor_pointer()
                        .on_click(cx.listener(move |ws, _, _, cx| {
                            ws.switch_provider(kind);
                            ws.composer_menu = ComposerMenu::None;
                            cx.notify();
                        }))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(7.0))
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
                                        .text_color(Palette::foreground())
                                        .child(kind.display_name()),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(if selected {
                                    Palette::selection_blue()
                                } else {
                                    Palette::muted_foreground()
                                })
                                .child(if selected { "✓".into() } else { status }),
                        )
                }))
                .child(div().my(px(4.0)).h(px(1.0)).w_full().bg(Palette::border()))
                .child(
                    div()
                        .id("plus-new-chat")
                        .h(px(28.0))
                        .px(px(8.0))
                        .rounded(geo::radius_row())
                        .hover(|s| s.bg(Palette::accent_hover()))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .text_size(px(12.0))
                        .text_color(Palette::foreground())
                        .on_click(cx.listener(|ws, _, _, cx| {
                            ws.new_chat();
                            ws.composer_menu = ComposerMenu::None;
                            cx.notify();
                        }))
                        .child("New Chat"),
                )
                .child(
                    div()
                        .id("plus-toggle-term")
                        .h(px(28.0))
                        .px(px(8.0))
                        .rounded(geo::radius_row())
                        .hover(|s| s.bg(Palette::accent_hover()))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .text_size(px(12.0))
                        .text_color(Palette::muted_foreground())
                        .on_click(cx.listener(|ws, _, window, cx| {
                            if ws.ai_mode == AiMode::Chat {
                                ws.ai_mode = AiMode::Terminal;
                                if ws.pty.is_none() {
                                    ws.spawn_active_provider();
                                }
                                ws.focus_handle.focus(window, cx);
                                ws.input_focus = InputFocus::Terminal;
                            } else {
                                ws.ai_mode = AiMode::Chat;
                                ws.input_focus = InputFocus::Canvas;
                            }
                            ws.composer_menu = ComposerMenu::None;
                            cx.notify();
                        }))
                        .child(if ws.ai_mode == AiMode::Chat {
                            "Open Raw Terminal (Auth / Debug)"
                        } else {
                            "Back to Chat UI"
                        }),
                );
        }
        ComposerMenu::Model => {
            let families = ws.active_provider_kind.model_families();
            if let Some(drill_id) = ws.model_picker_family {
                let fam = families
                    .iter()
                    .find(|f| f.id == drill_id)
                    .unwrap_or(&families[0]);
                let fam_id = fam.id;
                box_el = box_el
                    .child(
                        div()
                            .id("model-back-btn")
                            .h(px(30.0))
                            .px(px(8.0))
                            .rounded(geo::radius_row())
                            .hover(|s| s.bg(Palette::accent_hover()))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .on_click(cx.listener(|ws, _, _, cx| {
                                ws.model_picker_family = None;
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(Palette::muted_foreground())
                                    .child("←"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(Palette::foreground())
                                    .child(format!("{} · Reasoning Effort", fam.label)),
                            ),
                    )
                    .child(div().my(px(4.0)).h(px(1.0)).w_full().bg(Palette::border()))
                    .children(fam.efforts.iter().map(|eff| {
                        let active = ws.selected_model_id == fam_id
                            && ws.selected_effort_id == eff.id;
                        let eff_id = eff.id;
                        div()
                            .id(SharedString::from(format!("eff-{fam_id}-{eff_id}")))
                            .h(px(32.0))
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
                            .on_click(cx.listener(move |ws, _, _, cx| {
                                ws.switch_model_and_effort(fam_id, eff_id);
                                ws.model_picker_family = None;
                                ws.composer_menu = ComposerMenu::None;
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(if active {
                                        gpui::FontWeight::SEMIBOLD
                                    } else {
                                        gpui::FontWeight::NORMAL
                                    })
                                    .text_color(Palette::foreground())
                                    .child(eff.label),
                            )
                            .when(active, |d| {
                                d.child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(Palette::selection_blue())
                                        .child("✓"),
                                )
                            })
                    }));
            } else {
                box_el = box_el
                    .child(
                        div()
                            .px(px(8.0))
                            .py(px(4.0))
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(Palette::muted_foreground())
                                    .child("Model"),
                            )
                            .child(
                                div()
                                    .id("model-refresh-btn")
                                    .px(px(6.0))
                                    .py(px(2.0))
                                    .rounded(px(6.0))
                                    .hover(|s| s.bg(Palette::accent_hover()))
                                    .cursor_pointer()
                                    .text_size(px(12.0))
                                    .text_color(Palette::muted_foreground())
                                    .on_click(cx.listener(|ws, _, _, cx| {
                                        ws.redetect_providers();
                                        cx.notify();
                                    }))
                                    .child(icon(Icon::RefreshCw, 13.0, Palette::muted_foreground())),
                            ),
                    )
                    .children(families.iter().map(|fam| {
                        let is_selected = ws.selected_model_id == fam.id;
                        let fam_id = fam.id;
                        let shown_effort = if is_selected {
                            fam.efforts
                                .iter()
                                .find(|e| e.id == ws.selected_effort_id)
                                .unwrap_or(&fam.efforts[0])
                                .label
                        } else {
                            fam.efforts
                                .iter()
                                .find(|e| e.id == fam.default_effort_id)
                                .unwrap_or(&fam.efforts[0])
                                .label
                        };
                        let has_multi_effort = fam.efforts.len() > 1;
                        let def_eff = fam.default_effort_id;

                        div()
                            .id(SharedString::from(format!("model-fam-{fam_id}")))
                            .h(px(34.0))
                            .px(px(8.0))
                            .rounded(geo::radius_row())
                            .bg(if is_selected {
                                Palette::accent()
                            } else {
                                gpui::transparent_black()
                            })
                            .hover(|s| s.bg(Palette::accent_hover()))
                            .cursor_pointer()
                            .on_click(cx.listener(move |ws, _, _, cx| {
                                if has_multi_effort {
                                    ws.model_picker_family = Some(fam_id);
                                } else {
                                    ws.switch_model_and_effort(fam_id, def_eff);
                                    ws.composer_menu = ComposerMenu::None;
                                }
                                cx.notify();
                            }))
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(7.0))
                                    .child(icon(
                                        Icon::Sparkles,
                                        13.0,
                                        if fam.label.starts_with("Claude") {
                                            Palette::warning()
                                        } else {
                                            Palette::selection_blue()
                                        },
                                    ))
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .font_weight(if is_selected {
                                                gpui::FontWeight::SEMIBOLD
                                            } else {
                                                gpui::FontWeight::NORMAL
                                            })
                                            .text_color(Palette::foreground())
                                            .child(fam.label),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(Palette::muted_foreground())
                                            .child(shown_effort),
                                    )
                                    .when_some(fam.badge, |d, badge| {
                                        d.child(
                                            div()
                                                .px(px(6.0))
                                                .py(px(1.0))
                                                .rounded(px(8.0))
                                                .bg(Palette::secondary())
                                                .border_1()
                                                .border_color(Palette::border())
                                                .text_size(px(10.0))
                                                .text_color(Palette::muted_foreground())
                                                .child(badge),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .when(is_selected, |d| {
                                        d.child(icon(Icon::Check, 13.0, Palette::selection_blue()))
                                    })
                                    .when(has_multi_effort, |d| {
                                        d.child(icon(
                                            Icon::ChevronRight,
                                            13.0,
                                            Palette::muted_foreground(),
                                        ))
                                    }),
                            )
                    }));
            }
        }
        ComposerMenu::Permission => {
            box_el = box_el
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(4.0))
                        .text_size(px(10.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(Palette::muted_foreground())
                        .child("PERMISSION MODE"),
                )
                .children(PermissionMode::all().iter().copied().map(|mode| {
                    let active = ws.permission_mode == mode;
                    div()
                        .id(SharedString::from(format!("perm-opt-{}", mode.label())))
                        .px(px(8.0))
                        .py(px(7.0))
                        .rounded(geo::radius_row())
                        .bg(if active {
                            Palette::accent()
                        } else {
                            gpui::transparent_black()
                        })
                        .hover(|s| s.bg(Palette::accent_hover()))
                        .cursor_pointer()
                        .on_click(cx.listener(move |ws, _, _, cx| {
                            ws.permission_mode = mode;
                            ws.composer_menu = ComposerMenu::None;
                            ws.push_toast(format!("Permission mode: {}", mode.label()));
                            cx.notify();
                        }))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(1.0))
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(if active {
                                            gpui::FontWeight::SEMIBOLD
                                        } else {
                                            gpui::FontWeight::MEDIUM
                                        })
                                        .text_color(Palette::foreground())
                                        .child(mode.label()),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(Palette::muted_foreground())
                                        .child(mode.description()),
                                ),
                        )
                        .when(active, |d| {
                            d.child(icon(Icon::Check, 13.0, Palette::selection_blue()))
                        })
                }));
        }
        ComposerMenu::None => {}
    }

    box_el
}
