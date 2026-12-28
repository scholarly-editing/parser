use std::future::Future;

use winit::{event_loop::EventLoop, window::WindowAttributes};

use crate::{
    app::{App, Host, Startup},
    error::Error,
};

/// Opens a native window and blocks until it is closed.
pub fn run() -> Result<(), Error> {
    let event_loop = EventLoop::with_user_event().build()?;
    let mut failure = None;
    event_loop.run_app(&mut App::new(Desktop {
        failure: &mut failure,
    }))?;
    failure.map_or(Ok(()), Err)
}

struct Desktop<'a> {
    /// Handed back to the caller of [`run`] once the event loop has stopped.
    failure: &'a mut Option<Error>,
}

impl Host for Desktop<'_> {
    fn adapt_window(&self, attributes: WindowAttributes) -> WindowAttributes {
        attributes
    }

    fn run_startup(&self, startup: impl Future<Output = Startup> + 'static) -> Option<Startup> {
        Some(pollster::block_on(startup))
    }

    fn report_failure(&mut self, error: Error) {
        *self.failure = Some(error);
    }
}
