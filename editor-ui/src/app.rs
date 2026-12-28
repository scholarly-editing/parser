//! The window lifecycle. Decisions are made by [`Action::from_event`]; this module carries
//! them out.

mod action;
mod host;

use std::sync::Arc;

use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::ActiveEventLoop,
    window::{Window, WindowId},
};

use crate::{domain::editor_scene, error::Error, graphics::State};
use action::Action;
pub use host::{Host, Startup};

pub struct App<H> {
    host: H,
    stage: Stage,
}

enum Stage {
    Idle,
    /// Waiting for the GPU; on the web this spans several turns of the event loop.
    Starting,
    Running(Box<State>),
}

impl<H: Host> App<H> {
    pub fn new(host: H) -> Self {
        Self {
            host,
            stage: Stage::Idle,
        }
    }

    fn start(&mut self, event_loop: &ActiveEventLoop) {
        let attributes = self
            .host
            .adapt_window(Window::default_attributes().with_title("Editor"));
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(error) => return self.fail(event_loop, error.into()),
        };

        self.stage = Stage::Starting;
        let startup = State::new(window, event_loop.owned_display_handle());
        if let Some(result) = self.host.run_startup(startup) {
            self.finish_startup(event_loop, result);
        }
    }

    fn finish_startup(&mut self, event_loop: &ActiveEventLoop, result: Startup) {
        match result {
            Ok(mut state) => {
                state.resize_to_window();
                state.request_redraw();
                self.stage = Stage::Running(Box::new(state));
            }
            Err(error) => self.fail(event_loop, error),
        }
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, error: Error) {
        self.host.report_failure(error);
        event_loop.exit();
    }
}

impl<H: Host> ApplicationHandler<Startup> for App<H> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        match &self.stage {
            Stage::Idle => self.start(event_loop),
            Stage::Starting => {}
            Stage::Running(state) => state.request_redraw(),
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, result: Startup) {
        self.finish_startup(event_loop, result);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match (Action::from_event(&event), &mut self.stage) {
            (Some(Action::Exit), _) => event_loop.exit(),
            (Some(Action::Resize(size)), Stage::Running(state)) => {
                state.resize(size);
                state.request_redraw();
            }
            (Some(Action::RequestRedraw), Stage::Running(state)) => state.request_redraw(),
            (Some(Action::Draw), Stage::Running(state)) => state.render(&editor_scene()),
            _ => {}
        }
    }

    fn exiting(&mut self, _: &ActiveEventLoop) {
        // Release the surface while the display connection is still open.
        self.stage = Stage::Idle;
    }
}
