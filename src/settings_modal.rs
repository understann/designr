use crate::design::{Icon, Palette, components, geo, icon, shadow, tokens};
use crate::updater::UpdateStatus;
use crate::workspace::{DeisgnrWorkspace, SettingsTab};
use deisgnr_agent::{AgentKind, PermissionMode};
use gpui::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px, prelude::FluentBuilder,
};

/// Antigravity-inspired centered Settings Modal (`820 × 560px`) with left category navigation
/// and live `agy usage` Model Credit / Quota progress bars.
pub fn render_settings_modal(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let tab = ws.settings_tab;

    let pref_tabs = [
        (SettingsTab::General, Icon::Sliders, "General"),
        (SettingsTab::Appearance, Icon::Palette, "Appearance"),
        (SettingsTab::Shortcuts, Icon::Command, "Keyboard Shortcuts"),
    ];
    let agent_tabs = [
        (SettingsTab::Models, Icon::Sparkles, "Models"),
        (SettingsTab::Usage, Icon::Gauge, "Usage"),
        (SettingsTab::Permissions, Icon::Shield, "Permissions"),
        (SettingsTab::Skills, Icon::Blocks, "Skills & Plugins"),
    ];
    let sys_tabs = [(SettingsTab::Project, Icon::Folder, "Project")];

    let body = match tab {
        SettingsTab::General => render_general_tab(ws, cx).into_any_element(),
        SettingsTab::Appearance => render_appearance_tab(cx).into_any_element(),
        SettingsTab::Shortcuts => render_shortcuts_tab().into_any_element(),
        SettingsTab::Models => render_models_tab(ws, cx).into_any_element(),
        SettingsTab::Usage => render_usage_tab(ws, cx).into_any_element(),
        SettingsTab::Permissions => render_permissions_tab(ws, cx).into_any_element(),
        SettingsTab::Skills => render_skills_tab(ws, cx).into_any_element(),
        SettingsTab::Project => render_project_tab(ws, cx).into_any_element(),
    };

    div()
        .id("settings-modal-scrim")
        .absolute()
        .inset_0()
        .occlude()
        .bg(gpui::rgba(0x00000058))
        .flex()
        .items_center()
        .justify_center()
        .on_scroll(cx.listener(|_, _, _, cx| cx.stop_propagation()))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|ws, _, _, cx| {
                ws.settings_open = false;
                cx.notify();
            }),
        )
        .child(
            div()
                .id("settings-modal-card")
                .w(px(820.0))
                .h(px(560.0))
                .rounded(px(16.0))
                .border_1()
                .border_color(Palette::border())
                .bg(Palette::background())
                .shadow(shadow::popover())
                .overflow_hidden()
                .on_scroll(cx.listener(|_, _, _, cx| cx.stop_propagation()))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|_, _, _, cx| cx.stop_propagation()),
                )
                .flex()
                .flex_row()
                // Left category rail (explicit left corner rounding so all 4 modal corners stay smooth)
                .child(
                    div()
                        .w(px(216.0))
                        .h_full()
                        .rounded_l(px(15.0))
                        .bg(Palette::secondary())
                        .border_r_1()
                        .border_color(Palette::border())
                        .p(px(14.0))
                        .flex()
                        .flex_col()
                        .gap(px(14.0))
                        .child(render_nav_group("PREFERENCES", &pref_tabs, tab, cx))
                        .child(render_nav_group("AGENT", &agent_tabs, tab, cx))
                        .child(render_nav_group("SYSTEM", &sys_tabs, tab, cx)),
                )
                // Right detail pane
                .child(
                    div()
                        .flex_1()
                        .h_full()
                        .rounded_r(px(15.0))
                        .bg(Palette::background())
                        .flex()
                        .flex_col()
                        .child(
                            // Modal top bar with close icon
                            div()
                                .px(px(24.0))
                                .pt(px(18.0))
                                .pb(px(10.0))
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(px(18.0))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(Palette::foreground())
                                        .child(tab.title()),
                                )
                                .child(
                                    div()
                                        .id("settings-close")
                                        .w(px(28.0))
                                        .h(px(28.0))
                                        .rounded(geo::radius_row())
                                        .hover(|s| s.bg(Palette::accent_hover()))
                                        .cursor_pointer()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .on_click(cx.listener(|ws, _, _, cx| {
                                            ws.settings_open = false;
                                            cx.notify();
                                        }))
                                        .child(icon(Icon::X, 15.0, Palette::muted_foreground())),
                                ),
                        )
                        .child(
                            div()
                                .id("settings-body-scroll")
                                .flex_1()
                                .overflow_y_scroll()
                                .px(px(24.0))
                                .pb(px(24.0))
                                .child(body),
                        ),
                ),
        )
}

fn render_nav_group(
    heading: &'static str,
    items: &[(SettingsTab, Icon, &'static str)],
    active_tab: SettingsTab,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            div()
                .px(px(8.0))
                .pb(px(4.0))
                .text_size(px(10.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(Palette::muted_foreground())
                .child(heading),
        )
        .children(items.iter().copied().map(|(tab, ic, label)| {
            let active = tab == active_tab;
            div()
                .id(SharedString::from(format!("set-nav-{label}")))
                .h(px(32.0))
                .px(px(8.0))
                .rounded(geo::radius_row())
                .bg(if active {
                    Palette::popover()
                } else {
                    gpui::transparent_black()
                })
                .when(active, |d| d.shadow(shadow::xs()))
                .hover(|s| s.bg(Palette::accent_hover()))
                .cursor_pointer()
                .on_click(cx.listener(move |ws, _, _, cx| {
                    ws.settings_tab = tab;
                    if tab == SettingsTab::Usage
                        && ws.cli_usage_reports.is_empty()
                        && !ws.usage_loading
                    {
                        ws.refresh_usage(cx);
                    }
                    cx.notify();
                }))
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(icon(
                    ic,
                    14.0,
                    if active {
                        Palette::selection_blue()
                    } else {
                        Palette::muted_foreground()
                    },
                ))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(if active {
                            gpui::FontWeight::MEDIUM
                        } else {
                            gpui::FontWeight::NORMAL
                        })
                        .text_color(Palette::foreground())
                        .child(label),
                )
        }))
}

fn setting_card(title: &'static str, desc: &'static str) -> gpui::Div {
    div()
        .w_full()
        .p(px(14.0))
        .rounded(px(12.0))
        .bg(Palette::popover())
        .border_1()
        .border_color(Palette::border())
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(Palette::foreground())
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(Palette::muted_foreground())
                        .child(desc),
                ),
        )
}

fn render_general_tab(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let cmd_enter = ws.send_on_cmd_enter;
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .text_size(px(12.5))
                .text_color(Palette::muted_foreground())
                .child("Configure your chat composer behavior and workspace defaults."),
        )
        .child(
            setting_card(
                "Send message",
                "Choose which key sends a message in the AI chat composer.",
            )
            .child(
                div()
                    .p(px(3.0))
                    .rounded(geo::radius_control())
                    .bg(Palette::secondary())
                    .flex()
                    .gap(px(3.0))
                    .child(
                        div()
                            .id("send-enter")
                            .px(px(10.0))
                            .h(px(26.0))
                            .rounded(px(7.0))
                            .bg(if !cmd_enter {
                                Palette::popover()
                            } else {
                                gpui::transparent_black()
                            })
                            .when(!cmd_enter, |d| d.shadow(shadow::xs()))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .text_size(px(11.5))
                            .text_color(Palette::foreground())
                            .on_click(cx.listener(|ws, _, _, cx| {
                                ws.send_on_cmd_enter = false;
                                cx.notify();
                            }))
                            .child("Enter"),
                    )
                    .child(
                        div()
                            .id("send-cmd-enter")
                            .px(px(10.0))
                            .h(px(26.0))
                            .rounded(px(7.0))
                            .bg(if cmd_enter {
                                Palette::popover()
                            } else {
                                gpui::transparent_black()
                            })
                            .when(cmd_enter, |d| d.shadow(shadow::xs()))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .text_size(px(11.5))
                            .text_color(Palette::foreground())
                            .on_click(cx.listener(|ws, _, _, cx| {
                                ws.send_on_cmd_enter = true;
                                cx.notify();
                            }))
                            .child("⌘+Enter"),
                    ),
            ),
        )
        .child(
            setting_card(
                "Automatic check for updates",
                "Check GitHub Releases quietly on startup and notify when a newer version is ready.",
            )
            .child(
                div()
                    .id("toggle-auto-updates")
                    .w(px(38.0))
                    .h(px(22.0))
                    .rounded(px(11.0))
                    .p(px(2.0))
                    .bg(if ws.auto_check_updates {
                        Palette::selection_blue()
                    } else {
                        Palette::secondary()
                    })
                    .border_1()
                    .border_color(if ws.auto_check_updates {
                        Palette::selection_blue()
                    } else {
                        Palette::border()
                    })
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_end()
                    .when(!ws.auto_check_updates, |d| d.justify_start())
                    .on_click(cx.listener(|ws, _, _, cx| {
                        ws.auto_check_updates = !ws.auto_check_updates;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .w(px(16.0))
                            .h(px(16.0))
                            .rounded(px(8.0))
                            .bg(Palette::background()),
                    ),
            ),
        )
        .child(render_updates_card(ws, cx))
}

fn render_updates_card(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let current = ws.app_version();
    let (status_text, status_color) = match &ws.update_status {
        UpdateStatus::Idle => (format!("v{current}"), Palette::muted_foreground()),
        UpdateStatus::Checking => ("Checking GitHub Releases…".into(), Palette::selection_blue()),
        UpdateStatus::UpToDate { checked_version } => (
            format!("Up to date (v{checked_version})"),
            Palette::success(),
        ),
        UpdateStatus::NoReleasesYet => (
            format!("v{current} · No releases published yet"),
            Palette::muted_foreground(),
        ),
        UpdateStatus::Available(rel) => (
            format!("Update available: {}", rel.tag_name),
            Palette::selection_blue(),
        ),
        UpdateStatus::Downloading { version } => (
            format!("Downloading & installing v{version}…"),
            Palette::selection_blue(),
        ),
        UpdateStatus::ReadyToRestart { version, .. } => (
            format!("v{version} installed — restart to apply"),
            Palette::success(),
        ),
        UpdateStatus::Error(err) => (err.clone(), Palette::destructive()),
    };

    let checking = matches!(
        ws.update_status,
        UpdateStatus::Checking | UpdateStatus::Downloading { .. }
    );

    div()
        .p(px(14.0))
        .rounded(px(12.0))
        .bg(Palette::popover())
        .border_1()
        .border_color(Palette::border())
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(Palette::foreground())
                                .child(format!("Version & Updates (v{current})")),
                        )
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(status_color)
                                .child(status_text),
                        ),
                )
                .child(
                    div()
                        .id("btn-check-updates")
                        .h(px(28.0))
                        .px(px(10.0))
                        .rounded(geo::radius_control())
                        .border_1()
                        .border_color(Palette::input())
                        .bg(Palette::background())
                        .hover(|s| s.bg(Palette::accent_hover()))
                        .cursor_pointer()
                        .opacity(if checking { 0.6 } else { 1.0 })
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .on_click(cx.listener(|ws, _, _, cx| {
                            ws.check_for_updates(cx);
                            cx.notify();
                        }))
                        .child(icon(Icon::RefreshCw, 12.0, Palette::foreground()))
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(Palette::foreground())
                                .child("Check for Updates"),
                        ),
                ),
        )
        .when_some(
            match &ws.update_status {
                UpdateStatus::Available(rel) => Some(rel.clone()),
                _ => None,
            },
            |d, rel| {
                let has_asset = rel.asset_url.is_some();
                let open_url = rel.html_url.clone();
                let preview = if rel.body.len() > 220 {
                    format!("{}…", &rel.body[..220])
                } else {
                    rel.body.clone()
                };
                d.child(
                    div()
                        .p(px(12.0))
                        .rounded(px(10.0))
                        .bg(Palette::secondary())
                        .border_1()
                        .border_color(Palette::selection_blue())
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .when(!preview.is_empty(), |box_el| {
                            box_el.child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(Palette::foreground())
                                    .child(preview),
                            )
                        })
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .id("btn-install-update")
                                        .h(px(30.0))
                                        .px(px(12.0))
                                        .rounded(geo::radius_control())
                                        .bg(Palette::primary())
                                        .hover(|s| s.opacity(0.9))
                                        .cursor_pointer()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.0))
                                        .on_click(cx.listener(|ws, _, _, cx| {
                                            ws.install_available_update(cx);
                                            cx.notify();
                                        }))
                                        .child(icon(
                                            Icon::Download,
                                            13.0,
                                            Palette::primary_foreground(),
                                        ))
                                        .child(
                                            div()
                                                .text_size(px(12.0))
                                                .font_weight(gpui::FontWeight::MEDIUM)
                                                .text_color(Palette::primary_foreground())
                                                .child(if has_asset {
                                                    format!("Download & Update ({})", rel.tag_name)
                                                } else {
                                                    format!("Open Release ({})", rel.tag_name)
                                                }),
                                        ),
                                )
                                .when(has_asset, |row| {
                                    row.child(
                                        components::outline_button(
                                            "btn-release-notes",
                                            "Release Notes",
                                        )
                                        .on_click(cx.listener(move |_, _, _, _| {
                                            let _ = std::process::Command::new("open")
                                                .arg(&open_url)
                                                .spawn();
                                        })),
                                    )
                                }),
                        ),
                )
            },
        )
        .when(
            matches!(ws.update_status, UpdateStatus::ReadyToRestart { .. }),
            |d| {
                d.child(
                    components::primary_button("btn-restart-update", "Restart & Apply Update")
                        .on_click(cx.listener(|ws, _, _, _| {
                            ws.restart_to_apply_update();
                        })),
                )
            },
        )
}

fn render_appearance_tab(cx: &mut Context<DeisgnrWorkspace>) -> impl IntoElement {
    let dark = tokens::is_dark();
    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .text_size(px(12.5))
                .text_color(Palette::muted_foreground())
                .child("Choose Light or Dark theme with Nova Neutral tokens."),
        )
        .child(
            div()
                .flex()
                .gap(px(12.0))
                .child(
                    div()
                        .id("app-theme-light")
                        .flex_1()
                        .p(px(16.0))
                        .rounded(px(12.0))
                        .bg(Palette::popover())
                        .border_2()
                        .border_color(if !dark {
                            Palette::selection_blue()
                        } else {
                            Palette::border()
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(|_, _, _, cx| {
                            tokens::set_dark(false);
                            cx.notify();
                        }))
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_size(px(13.5))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(Palette::foreground())
                                .child("Light"),
                        )
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(Palette::muted_foreground())
                                .child("Crisp white rails and neutral desk"),
                        ),
                )
                .child(
                    div()
                        .id("app-theme-dark")
                        .flex_1()
                        .p(px(16.0))
                        .rounded(px(12.0))
                        .bg(Palette::popover())
                        .border_2()
                        .border_color(if dark {
                            Palette::selection_blue()
                        } else {
                            Palette::border()
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(|_, _, _, cx| {
                            tokens::set_dark(true);
                            cx.notify();
                        }))
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_size(px(13.5))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(Palette::foreground())
                                .child("Dark"),
                        )
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(Palette::muted_foreground())
                                .child("Low-glare studio neutral dark"),
                        ),
                ),
        )
}

fn render_shortcuts_tab() -> impl IntoElement {
    let rows = [
        ("Undo / Redo", "⌘Z / ⌘⇧Z"),
        ("Select All / Copy / Cut / Paste", "⌘A / ⌘C / ⌘X / ⌘V"),
        ("Duplicate Selected Element", "⌘D"),
        ("Start Present Mode", "⌘Enter"),
        ("Toggle Ask AI Panel", "⌘⇧A"),
        ("Toggle Left Tool Drawer", "⌘\\"),
        ("Nudge Element (10px / 40px)", "Arrows / ⇧+Arrows"),
        ("Edit Text Inline", "Double-click text"),
        ("Close Popups / Exit Present", "Esc"),
    ];
    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .children(rows.into_iter().map(|(label, keys)| {
            div()
                .px(px(12.0))
                .py(px(9.0))
                .rounded(geo::radius_row())
                .bg(Palette::popover())
                .border_1()
                .border_color(Palette::border())
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(Palette::foreground())
                        .child(label),
                )
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(2.0))
                        .rounded(px(6.0))
                        .bg(Palette::secondary())
                        .font_family("Menlo")
                        .text_size(px(11.0))
                        .text_color(Palette::muted_foreground())
                        .child(keys),
                )
        }))
}

fn render_models_tab(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    div()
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
                        .text_size(px(12.5))
                        .text_color(Palette::muted_foreground())
                        .child("Choose your default Agent CLI powering Ask AI."),
                )
                .child(
                    components::outline_button("mod-redetect", "Re-detect CLIs").on_click(
                        cx.listener(|ws, _, _, cx| {
                            ws.redetect_providers();
                            cx.notify();
                        }),
                    ),
                ),
        )
        .children(ws.providers.iter().map(|prov| {
            let kind = prov.kind;
            let selected = ws.active_provider_kind == kind;
            let installed = prov.is_installed();
            let status = prov.status_label();
            div()
                .id(SharedString::from(format!("mod-cli-{}", kind.short_name())))
                .w_full()
                .p(px(12.0))
                .rounded(px(12.0))
                .bg(Palette::popover())
                .border_2()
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
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div()
                                .w(px(8.0))
                                .h(px(8.0))
                                .rounded(px(4.0))
                                .bg(if installed {
                                    Palette::success()
                                } else {
                                    Palette::muted_foreground()
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(1.0))
                                .child(
                                    div()
                                        .text_size(px(13.0))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(Palette::foreground())
                                        .child(kind.display_name()),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .text_color(Palette::muted_foreground())
                                        .child(status),
                                ),
                        ),
                )
                .when(selected, |d| {
                    d.child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(Palette::selection_blue())
                            .child("Active ✓"),
                    )
                })
        }))
}

fn render_usage_tab(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let clis = [
        (AgentKind::Antigravity, "Antigravity (agy)"),
        (AgentKind::ClaudeCode, "Claude Code"),
        (AgentKind::Codex, "Codex"),
    ];
    let selected = ws.usage_selected_cli;
    let active_report = ws
        .cli_usage_reports
        .iter()
        .find(|r| r.kind == selected);

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        // Header row + Refresh
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(Palette::muted_foreground())
                        .child("View quotas and connection status separately for each AI agent CLI."),
                )
                .child(
                    div()
                        .id("usage-refresh")
                        .h(px(28.0))
                        .px(px(10.0))
                        .rounded(geo::radius_control())
                        .border_1()
                        .border_color(Palette::input())
                        .bg(Palette::background())
                        .hover(|s| s.bg(Palette::accent_hover()))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .on_click(cx.listener(|ws, _, _, cx| {
                            ws.refresh_usage(cx);
                            cx.notify();
                        }))
                        .child(icon(Icon::RefreshCw, 12.0, Palette::foreground()))
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(Palette::foreground())
                                .child(if ws.usage_loading {
                                    "Refreshing…"
                                } else {
                                    "Refresh"
                                }),
                        ),
                ),
        )
        // Per-CLI Segmented Selector
        .child(
            div()
                .p(px(4.0))
                .rounded(px(10.0))
                .bg(Palette::secondary())
                .border_1()
                .border_color(Palette::border())
                .flex()
                .items_center()
                .gap(px(4.0))
                .children(clis.into_iter().map(|(kind, label)| {
                    let is_sel = selected == kind;
                    let report = ws.cli_usage_reports.iter().find(|r| r.kind == kind);
                    let dot_color = match report {
                        Some(r) if r.connected => Palette::success(),
                        Some(r) if r.installed => Palette::warning(),
                        _ => Palette::muted_foreground(),
                    };
                    div()
                        .id(SharedString::from(format!("usage-cli-{label}")))
                        .flex_1()
                        .h(px(30.0))
                        .px(px(10.0))
                        .rounded(px(7.0))
                        .bg(if is_sel {
                            Palette::background()
                        } else {
                            gpui::transparent_black()
                        })
                        .border_1()
                        .border_color(if is_sel {
                            Palette::border()
                        } else {
                            gpui::transparent_black()
                        })
                        .hover(|s| {
                            s.bg(if is_sel {
                                Palette::background()
                            } else {
                                Palette::accent_hover()
                            })
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(move |ws, _, _, cx| {
                            ws.usage_selected_cli = kind;
                            cx.notify();
                        }))
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(6.0))
                        .child(div().w(px(6.0)).h(px(6.0)).rounded(px(3.0)).bg(dot_color))
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(if is_sel {
                                    gpui::FontWeight::SEMIBOLD
                                } else {
                                    gpui::FontWeight::MEDIUM
                                })
                                .text_color(if is_sel {
                                    Palette::foreground()
                                } else {
                                    Palette::muted_foreground()
                                })
                                .child(label),
                        )
                })),
        )
        // Selected CLI Detail Panel
        .when(active_report.is_none(), |d| {
            d.child(
                div()
                    .p(px(16.0))
                    .rounded(px(12.0))
                    .bg(Palette::popover())
                    .border_1()
                    .border_color(Palette::border())
                    .text_size(px(12.5))
                    .text_color(Palette::muted_foreground())
                    .child(if ws.usage_loading {
                        "Checking CLI status and quotas…"
                    } else {
                        "Click Refresh to fetch usage for this CLI."
                    }),
            )
        })
        .when_some(active_report, |d, report| {
            let status_color = if report.connected {
                Palette::success()
            } else if report.installed {
                Palette::warning()
            } else {
                Palette::muted_foreground()
            };

            d.child(
                div()
                    .p(px(14.0))
                    .rounded(px(12.0))
                    .bg(Palette::popover())
                    .border_1()
                    .border_color(Palette::border())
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
                                    .text_size(px(13.5))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(Palette::foreground())
                                    .child(report.kind.display_name()),
                            )
                            .when_some(report.subtitle.as_ref(), |s, sub| {
                                s.child(
                                    div()
                                        .text_size(px(11.5))
                                        .text_color(Palette::muted_foreground())
                                        .child(sub.clone()),
                                )
                            }),
                    )
                    .child(
                        div()
                            .px(px(9.0))
                            .py(px(3.0))
                            .rounded(px(10.0))
                            .bg(Palette::secondary())
                            .border_1()
                            .border_color(Palette::border())
                            .text_size(px(11.0))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(status_color)
                            .child(report.status_label.clone()),
                    ),
            )
            .when_some(report.error.as_ref(), |el, err| {
                el.child(
                    div()
                        .p(px(12.0))
                        .rounded(px(10.0))
                        .bg(Palette::secondary())
                        .border_1()
                        .border_color(Palette::destructive())
                        .text_size(px(12.0))
                        .text_color(Palette::destructive())
                        .child(err.clone()),
                )
            })
            .children(report.quotas.iter().enumerate().map(|(i, q)| {
                let pct = q.percent_remaining;
                let bar_color = if pct >= 50 {
                    Palette::success()
                } else if pct >= 20 {
                    Palette::warning()
                } else {
                    Palette::destructive()
                };
                let reset_short = q.resets_at.replace('T', " ").replace('Z', " UTC");
                let fill_w = (500.0 * (pct as f32 / 100.0)).max(6.0);

                div()
                    .id(("quota-card", i))
                    .w_full()
                    .p(px(14.0))
                    .rounded(px(12.0))
                    .bg(Palette::popover())
                    .border_1()
                    .border_color(Palette::border())
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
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
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(Palette::foreground())
                                            .child(q.group.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(Palette::muted_foreground())
                                            .child(q.window.clone()),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(16.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(bar_color)
                                    .child(format!("{pct}%")),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .h(px(8.0))
                            .rounded(px(4.0))
                            .bg(Palette::secondary())
                            .overflow_hidden()
                            .child(div().w(px(fill_w)).h_full().rounded(px(4.0)).bg(bar_color)),
                    )
                    .when(!reset_short.trim().is_empty(), |el| {
                        el.child(
                            div()
                                .text_size(px(10.5))
                                .text_color(Palette::muted_foreground())
                                .child(format!("Resets: {reset_short}")),
                        )
                    })
            }))
            .when(!report.metrics.is_empty(), |el| {
                el.child(
                    div()
                        .rounded(px(12.0))
                        .bg(Palette::popover())
                        .border_1()
                        .border_color(Palette::border())
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        .children(report.metrics.iter().enumerate().map(|(i, (k, v))| {
                            div()
                                .px(px(14.0))
                                .py(px(10.0))
                                .when(i > 0, |r| r.border_t_1().border_color(Palette::border()))
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(Palette::muted_foreground())
                                        .child(k.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(Palette::foreground())
                                        .child(v.clone()),
                                )
                        })),
                )
            })
        })
}

fn render_permissions_tab(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .text_size(px(12.5))
                .text_color(Palette::muted_foreground())
                .child("Control how Ask AI executes file edits and commands in headless mode."),
        )
        .children(PermissionMode::all().iter().copied().map(|mode| {
            let active = ws.permission_mode == mode;
            div()
                .id(SharedString::from(format!("modal-perm-{}", mode.label())))
                .w_full()
                .p(px(12.0))
                .rounded(px(12.0))
                .bg(Palette::popover())
                .border_2()
                .border_color(if active {
                    Palette::selection_blue()
                } else {
                    Palette::border()
                })
                .cursor_pointer()
                .on_click(cx.listener(move |ws, _, _, cx| {
                    ws.permission_mode = mode;
                    cx.notify();
                }))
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
                                .text_size(px(13.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(Palette::foreground())
                                .child(mode.label()),
                        )
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(Palette::muted_foreground())
                                .child(mode.description()),
                        ),
                )
                .when(active, |d| {
                    d.child(
                        div()
                            .text_size(px(12.5))
                            .text_color(Palette::selection_blue())
                            .child("✓"),
                    )
                })
        }))
}

fn render_skills_tab(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    div()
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
                        .text_size(px(12.5))
                        .text_color(Palette::muted_foreground())
                        .child("Click a skill to attach it to the chat composer, or drop SKILL.md folders in ~/.designr/skills."),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(6.0))
                        .child(
                            components::outline_button("mod-sk-reload", "Reload").on_click(
                                cx.listener(|ws, _, _, cx| {
                                    ws.reload_skills();
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            components::outline_button("mod-sk-open", "Skills Folder").on_click(
                                cx.listener(|ws, _, _, cx| {
                                    ws.open_skills_folder();
                                    cx.notify();
                                }),
                            ),
                        ),
                ),
        )
        .children(ws.skills.iter().map(|sk| {
            let sid = sk.id.clone();
            let attached = ws.attached_skill_ids.contains(&sid);
            div()
                .id(SharedString::from(format!("mod-sk-{sid}")))
                .w_full()
                .p(px(10.0))
                .rounded(px(10.0))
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
                .gap(px(2.0))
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
                                .text_size(px(10.5))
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

fn render_project_tab(
    ws: &DeisgnrWorkspace,
    cx: &mut Context<DeisgnrWorkspace>,
) -> impl IntoElement {
    let path_str = ws.handle.root.display().to_string();
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .p(px(14.0))
                .rounded(px(12.0))
                .bg(Palette::popover())
                .border_1()
                .border_color(Palette::border())
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(Palette::foreground())
                        .child("Active Local Project"),
                )
                .child(
                    div()
                        .font_family("Menlo")
                        .text_size(px(11.0))
                        .text_color(Palette::muted_foreground())
                        .child(path_str),
                )
                .child(
                    div()
                        .pt(px(6.0))
                        .flex()
                        .gap(px(8.0))
                        .child(
                            components::outline_button("proj-change", "Change Folder…").on_click(
                                cx.listener(|ws, _, _, cx| {
                                    ws.settings_open = false;
                                    ws.open_project_folder_dialog(cx);
                                }),
                            ),
                        )
                        .child(
                            components::outline_button("proj-finder", "Open in Finder").on_click(
                                cx.listener(|ws, _, _, cx| {
                                    ws.reveal_project_in_finder();
                                    cx.notify();
                                }),
                            ),
                        ),
                ),
        )
}
