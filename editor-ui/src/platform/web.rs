use std::future::Future;

use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;
use winit::{
    event_loop::{EventLoop, EventLoopProxy},
    platform::web::{EventLoopExtWebSys, WindowAttributesExtWebSys},
    window::WindowAttributes,
};

use crate::{
    app::{App, Host, Startup},
    error::Error,
};

/// Starts rendering into the `<canvas>` with the given id and returns immediately.
///
/// Throws if there is no such canvas or if an editor is already running on the page. GPU
/// initialization is asynchronous, so its failures are reported in the browser console.
#[wasm_bindgen]
pub fn run_on_canvas(canvas_id: &str) -> Result<(), JsError> {
    install_console_diagnostics();

    let canvas = find_canvas(canvas_id)?;
    let event_loop = EventLoop::with_user_event().build()?;
    let proxy = event_loop.create_proxy();
    event_loop.spawn_app(App::new(Browser { canvas, proxy }));
    Ok(())
}

fn install_console_diagnostics() {
    console_error_panic_hook::set_once();
    // Fails only if a logger is already installed, in which case that one is kept.
    let _ = console_log::init_with_level(log::Level::Info);
}

fn find_canvas(id: &str) -> Result<HtmlCanvasElement, JsError> {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(id))
        .ok_or_else(|| JsError::new(&format!("no element with id `{id}`")))?
        .dyn_into()
        .map_err(|_| JsError::new(&format!("element `{id}` is not a <canvas>")))
}

struct Browser {
    canvas: HtmlCanvasElement,
    proxy: EventLoopProxy<Startup>,
}

impl Host for Browser {
    fn adapt_window(&self, attributes: WindowAttributes) -> WindowAttributes {
        attributes
            .with_canvas(Some(self.canvas.clone()))
            // Embedding the editor should not steal focus from the page.
            .with_active(false)
    }

    /// The browser's main thread cannot block, so the outcome is sent back as a user event.
    fn run_startup(&self, startup: impl Future<Output = Startup> + 'static) -> Option<Startup> {
        let proxy = self.proxy.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if proxy.send_event(startup.await).is_err() {
                log::warn!("event loop closed before rendering was initialized");
            }
        });
        None
    }

    fn report_failure(&mut self, error: Error) {
        log::error!("failed to initialize rendering: {error}");
    }
}
