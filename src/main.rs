#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod app_mixer;
mod assets;
mod config;
mod decode;
mod devices;
mod engine;
mod hotkeys;
mod manager;
mod stream;
#[cfg(has_updater)]
#[path = "../updater/mod.rs"]
mod updater;
mod util;
mod vbcable;

use std::sync::{Arc, OnceLock};

use tao::dpi::{LogicalSize, PhysicalPosition};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::{IconExtWindows, WindowBuilderExtWindows};
use tao::window::{Icon, WindowBuilder};
use wry::{NewWindowResponse, WebContext, WebViewBuilder};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy)]
pub enum UserEvent {
    Minimize,
    Close,
    Drag,
}

static PROXY: OnceLock<EventLoopProxy<UserEvent>> = OnceLock::new();

pub fn send_event(event: UserEvent) {
    if let Some(proxy) = PROXY.get() {
        let _ = proxy.send_event(event);
    }
}

fn main() {
    util::set_app_user_model_id("SoundXRouter.App");
    #[cfg(has_updater)]
    updater::cleanup();

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let _ = PROXY.set(event_loop.create_proxy());

    let icon = Icon::from_resource(1, None).ok();
    let window = WindowBuilder::new()
        .with_title("SoundX Router")
        .with_inner_size(LogicalSize::new(1180.0, 760.0))
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(false)
        .with_undecorated_shadow(false)
        .with_window_icon(icon.clone())
        .with_taskbar_icon(icon)
        .build(&event_loop)
        .unwrap_or_else(|e| util::fatal(&format!("Window could not be created: {e}")));

    if let Some(monitor) = window.current_monitor() {
        let (area, origin, size) = (monitor.size(), monitor.position(), window.outer_size());
        window.set_outer_position(PhysicalPosition::new(
            origin.x + (area.width as i32 - size.width as i32).max(0) / 2,
            origin.y + (area.height as i32 - size.height as i32).max(0) / 2,
        ));
    }

    let app = Arc::new(api::App::new());
    let dispatcher = api::Dispatcher::new(app.clone());

    let mut context = WebContext::new(Some(util::data_dir().join("WebView2")));
    let webview = WebViewBuilder::new_with_web_context(&mut context)
        .with_transparent(true)
        .with_devtools(cfg!(debug_assertions))
        .with_clipboard(true)
        .with_asynchronous_custom_protocol("soundx".into(), move |_, request, responder| {
            dispatcher.dispatch(request, responder);
        })
        .with_ipc_handler(|request| {
            if request.body() == "drag" {
                send_event(UserEvent::Drag);
            }
        })
        // The UI has access to the local API, so nothing else may be loaded in this window.
        .with_navigation_handler(|url| url.starts_with("http://soundx.localhost/"))
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_url("http://soundx.localhost/")
        .build(&window)
        .unwrap_or_else(|e| {
            util::fatal(&format!(
                "Microsoft Edge WebView2 Runtime could not be started.\n\
                 Install it from https://developer.microsoft.com/microsoft-edge/webview2/\n\n{e}"
            ))
        });

    event_loop.run(move |event, _, control_flow| {
        let _keep_alive = (&webview, &context);
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(UserEvent::Minimize) => window.set_minimized(true),
            Event::UserEvent(UserEvent::Drag) => {
                let _ = window.drag_window();
            }
            Event::UserEvent(UserEvent::Close)
            | Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                window.set_visible(false);
                app.shutdown();
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}
