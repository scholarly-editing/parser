//! Everything that talks to the GPU, exposed to the upper layers as [`State`].

mod device;
mod paint;
mod surface;

use std::sync::Arc;

use winit::{event_loop::OwnedDisplayHandle, window::Window};

use crate::{
    domain::{Scene, SurfaceSize},
    error::Error,
};
use device::Gpu;
use surface::WindowSurface;

/// The GPU resources needed to draw into one window.
pub struct State {
    surface: WindowSurface,
    gpu: Gpu,
}

impl State {
    pub async fn new(window: Arc<Window>, display: OwnedDisplayHandle) -> Result<Self, Error> {
        let instance = device::create_instance(display).await;
        let surface = instance.create_surface(window.clone())?;
        let adapter = device::request_adapter(&instance, &surface).await?;
        let gpu = Gpu::request(&adapter).await?;
        let surface = WindowSurface::new(window, instance, surface, &adapter, &gpu.device)?;

        Ok(Self { surface, gpu })
    }

    pub fn resize(&mut self, size: SurfaceSize) {
        self.surface.resize(&self.gpu.device, size);
    }

    /// Catches up with size changes that happened while no one was listening for them.
    pub fn resize_to_window(&mut self) {
        if let Some(size) = self.surface.window_size() {
            self.resize(size);
        }
    }

    pub fn request_redraw(&self) {
        self.surface.request_redraw();
    }

    /// Draws the scene, or skips the frame if the surface is currently unavailable.
    pub fn render(&mut self, scene: &Scene) {
        let Some(frame) = self.surface.acquire(&self.gpu.device) else {
            return;
        };
        let commands = paint::encode(&self.gpu.device, frame.texture(), scene);
        self.gpu.queue.submit([commands]);
        self.surface.present(&self.gpu, frame);
    }
}
