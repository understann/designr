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

use gpui::{
    AppContext, Bounds, TitlebarOptions, WindowBackgroundAppearance, WindowBounds, WindowOptions,
    point, px, size,
};
use std::path::PathBuf;
use workspace::{AppRoute, DeisgnrWorkspace};

fn cli_project_arg() -> Option<PathBuf> {
    std::env::args().nth(1).map(PathBuf::from)
}

fn default_project_dir() -> PathBuf {
    dirs::document_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("deisgnr-starter")
}

const APP_LOGO_BYTES: &[u8] = include_bytes!("../assets/logo.png");

#[cfg(target_os = "macos")]
fn set_macos_dock_icon() {
    unsafe {
        use objc::runtime::{Class, Object};
        use objc::{msg_send, sel, sel_impl};
        use std::ffi::c_void;

        let Some(ns_data_cls) = Class::get("NSData") else { return };
        let Some(ns_image_cls) = Class::get("NSImage") else { return };
        let Some(ns_app_cls) = Class::get("NSApplication") else { return };

        let data: *mut Object = msg_send![
            ns_data_cls,
            dataWithBytes: APP_LOGO_BYTES.as_ptr() as *const c_void
            length: APP_LOGO_BYTES.len()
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

fn main() {
    let explicit_arg = cli_project_arg();
    let initial_route = if explicit_arg.is_some() {
        AppRoute::Editor
    } else {
        AppRoute::Home
    };
    let project_dir = explicit_arg.unwrap_or_else(default_project_dir);

    gpui_platform::application()
        .with_assets(design::DesignrAssets)
        .run(move |cx| {
        #[cfg(target_os = "macos")]
        set_macos_dock_icon();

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

        let dir = project_dir.clone();
        cx.open_window(window_options, move |window, cx| {
            cx.new(|cx| DeisgnrWorkspace::new(dir, initial_route, window, cx))
        })
        .detach();
        cx.activate(true);
    });
}
