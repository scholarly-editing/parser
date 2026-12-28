use std::future::Future;

use winit::window::WindowAttributes;

use crate::{error::Error, graphics::State};

/// The outcome of the asynchronous GPU setup, delivered to the event loop as a user event.
pub type Startup = Result<State, Error>;

/// What the application needs from the platform it runs on.
pub trait Host {
    /// Adds platform-specific settings to the attributes of the editor window.
    fn adapt_window(&self, attributes: WindowAttributes) -> WindowAttributes;

    /// Runs the GPU setup. Platforms that can block return its outcome; the others return `None`
    /// and deliver it later as a user event.
    fn run_startup(&self, startup: impl Future<Output = Startup> + 'static) -> Option<Startup>;

    /// Called when the application cannot start and is about to exit.
    fn report_failure(&mut self, error: Error);
}
