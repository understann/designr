mod ai_panel;
mod canvas;
mod design;
mod element_cache;
mod home;
mod inspector;
mod left_rail;
mod settings_modal;
mod slide_strip;
mod updater;
mod workspace;

use deisgnr_core::{ProjectHandle, build_sized_deck, create_new_project_dir};
use gpui::{
    App, AppContext, Bounds, KeyBinding, Menu, MenuItem, TitlebarOptions,
    WindowBackgroundAppearance, WindowBounds, WindowHandle, WindowOptions, actions, point, px,
    size,
};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use workspace::{AppRoute, DeisgnrWorkspace};

actions!(designr, [Quit]);

#[derive(Debug, Clone, PartialEq)]
enum UrlCommand {
    Open(PathBuf),
    New {
        title: String,
        width: f32,
        height: f32,
        dir: Option<PathBuf>,
    },
}

fn cli_startup_arg() -> Option<String> {
    std::env::args().nth(1)
}

fn default_project_dir() -> PathBuf {
    dirs::document_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("deisgnr-starter")
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(h), Some(l)) = (
                    (bytes[i + 1] as char).to_digit(16),
                    (bytes[i + 2] as char).to_digit(16),
                ) {
                    out.push(((h << 4) | l) as u8);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_query_params(query: &str) -> Vec<(String, String)> {
    query
        .split('&')
        .filter(|part| !part.is_empty())
        .map(|part| match part.split_once('=') {
            Some((k, v)) => (percent_decode(k), percent_decode(v)),
            None => (percent_decode(part), String::new()),
        })
        .collect()
}

fn parse_designr_url(raw: &str) -> Option<UrlCommand> {
    let trimmed = raw.trim();
    let rest = trimmed.strip_prefix("designr://")?;
    let (action_part, query_part) = match rest.split_once('?') {
        Some((a, q)) => (a.trim_end_matches('/'), q),
        None => (rest.trim_end_matches('/'), ""),
    };
    let params = parse_query_params(query_part);
    let get = |key: &str| -> Option<String> {
        params
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
            .filter(|v| !v.is_empty())
    };

    match action_part {
        "open" => {
            let path = get("path")?;
            Some(UrlCommand::Open(PathBuf::from(path)))
        }
        "new" => {
            let title = get("title").unwrap_or_else(|| "Untitled Design".into());
            let width = get("width")
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(1920.0)
                .clamp(200.0, 8192.0);
            let height = get("height")
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(1080.0)
                .clamp(200.0, 8192.0);
            let dir = get("path").map(PathBuf::from);
            Some(UrlCommand::New {
                title,
                width,
                height,
                dir,
            })
        }
        _ => None,
    }
}

fn materialize_new_deck(title: &str, width: f32, height: f32, dir: Option<PathBuf>) -> PathBuf {
    let target_dir = dir.unwrap_or_else(|| {
        let base = dirs::document_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("designr");
        create_new_project_dir(&base, title)
    });
    if let Ok((mut handle, _)) = ProjectHandle::open_or_create(&target_dir) {
        let deck = build_sized_deck(title, width, height);
        let _ = handle.save(&deck);
    }
    target_dir
}

#[cfg(target_os = "macos")]
fn set_macos_dock_icon() {
    unsafe {
        use objc::runtime::{Class, Object};
        use objc::{msg_send, sel, sel_impl};
        use std::ffi::c_void;

        let Some(ns_data_cls) = Class::get("NSData") else {
            return;
        };
        let Some(ns_image_cls) = Class::get("NSImage") else {
            return;
        };
        let Some(ns_app_cls) = Class::get("NSApplication") else {
            return;
        };

        let logo = design::APP_LOGO_BYTES;
        let data: *mut Object = msg_send![
            ns_data_cls,
            dataWithBytes: logo.as_ptr() as *const c_void
            length: logo.len()
        ];
        if data.is_null() {
            return;
        }
        let img_alloc: *mut Object = msg_send![ns_image_cls, alloc];
        let image: *mut Object = msg_send![img_alloc, initWithData: data];
        if image.is_null() {
            return;
        }
        let app: *mut Object = msg_send![ns_app_cls, sharedApplication];
        let _: () = msg_send![app, setApplicationIconImage: image];
    }
}

fn open_workspace_window(
    dir: PathBuf,
    route: AppRoute,
    active_window: &Arc<Mutex<Option<WindowHandle<DeisgnrWorkspace>>>>,
    cx: &mut App,
) {
    let bounds = Bounds::centered(None, size(px(1420.0), px(880.0)), cx);
    let window_options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_background: WindowBackgroundAppearance::Blurred,
        titlebar: Some(TitlebarOptions {
            title: Some("designr".into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(14.0), px(14.0))),
        }),
        ..Default::default()
    };

    let task = cx.open_window(window_options, move |window, cx| {
        cx.new(|cx| DeisgnrWorkspace::new(dir, route, window, cx))
    });
    let slot_ref = Arc::clone(active_window);
    cx.spawn(async move |_cx| {
        if let Ok(handle) = task.await {
            if let Ok(mut slot) = slot_ref.lock() {
                *slot = Some(handle);
            }
        }
    })
    .detach();
    cx.activate(true);
}

fn dispatch_url_command(
    cmd: UrlCommand,
    active_window: &Arc<Mutex<Option<WindowHandle<DeisgnrWorkspace>>>>,
    cx: &mut App,
) {
    let dir = match cmd {
        UrlCommand::Open(path) => path,
        UrlCommand::New {
            title,
            width,
            height,
            dir,
        } => materialize_new_deck(&title, width, height, dir),
    };

    let existing = active_window.lock().ok().and_then(|slot| *slot);
    if let Some(handle) = existing {
        let updated = handle
            .update(cx, |ws, window, cx| {
                ws.open_project(dir.clone(), false, window, cx);
                window.activate_window();
                cx.notify();
            })
            .is_ok();
        if updated {
            cx.activate(true);
            return;
        }
    }

    open_workspace_window(dir, AppRoute::Editor, active_window, cx);
}

fn main() {
    let pending_urls: Arc<Mutex<VecDeque<String>>> = Arc::new(Mutex::new(VecDeque::new()));
    let active_window: Arc<Mutex<Option<WindowHandle<DeisgnrWorkspace>>>> =
        Arc::new(Mutex::new(None));

    let (project_dir, initial_route) = match cli_startup_arg() {
        Some(arg) if arg.starts_with("designr://") => match parse_designr_url(&arg) {
            Some(UrlCommand::Open(path)) => (path, AppRoute::Editor),
            Some(UrlCommand::New {
                title,
                width,
                height,
                dir,
            }) => (materialize_new_deck(&title, width, height, dir), AppRoute::Editor),
            None => (default_project_dir(), AppRoute::Home),
        },
        Some(arg) => (PathBuf::from(arg), AppRoute::Editor),
        None => (default_project_dir(), AppRoute::Home),
    };

    let app = gpui_platform::application().with_assets(design::DesignrAssets);

    let urls_for_cb = Arc::clone(&pending_urls);
    app.on_open_urls(move |urls| {
        if let Ok(mut queue) = urls_for_cb.lock() {
            queue.extend(urls);
        }
    });

    let win_for_reopen = Arc::clone(&active_window);
    app.on_reopen(move |cx| {
        if cx.windows().is_empty() {
            open_workspace_window(default_project_dir(), AppRoute::Home, &win_for_reopen, cx);
        } else {
            if let Some(handle) = win_for_reopen.lock().ok().and_then(|s| *s) {
                let _ = handle.update(cx, |_, window, _| {
                    window.activate_window();
                });
            }
            cx.activate(true);
        }
    });

    app.run(move |cx| {
        #[cfg(target_os = "macos")]
        set_macos_dock_icon();

        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
        cx.set_menus(vec![Menu {
            name: "designr".into(),
            items: vec![MenuItem::action("Quit designr", Quit)],
            disabled: false,
        }]);

        open_workspace_window(project_dir, initial_route, &active_window, cx);

        let urls_for_loop = Arc::clone(&pending_urls);
        let win_for_loop = Arc::clone(&active_window);
        cx.spawn(async move |cx| {
            loop {
                let queued: Vec<String> = urls_for_loop
                    .lock()
                    .map(|mut q| q.drain(..).collect())
                    .unwrap_or_default();
                if !queued.is_empty() {
                    let _ = cx.update(|cx| {
                        for raw in queued {
                            if let Some(cmd) = parse_designr_url(&raw) {
                                dispatch_url_command(cmd, &win_for_loop, cx);
                            }
                        }
                    });
                }
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
            }
        })
        .detach();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_open_url_decodes_spaces_and_slashes() {
        let cmd = parse_designr_url("designr://open?path=%2FUsers%2Falice%2FMy%20Deck")
            .expect("valid open url");
        assert_eq!(cmd, UrlCommand::Open(PathBuf::from("/Users/alice/My Deck")));
    }

    #[test]
    fn parse_new_url_with_dimensions_and_title() {
        let cmd = parse_designr_url("designr://new?title=Q4+Launch&width=1080&height=1350")
            .expect("valid new url");
        assert_eq!(
            cmd,
            UrlCommand::New {
                title: "Q4 Launch".into(),
                width: 1080.0,
                height: 1350.0,
                dir: None,
            }
        );
    }

    #[test]
    fn parse_invalid_scheme_returns_none() {
        assert_eq!(parse_designr_url("https://example.com"), None);
        assert_eq!(parse_designr_url("designr://open"), None);
    }
}
