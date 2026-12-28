use std::sync::Arc;

use wgpu::{
    Adapter, CurrentSurfaceTexture, Device, Instance, PresentMode, Surface, SurfaceConfiguration,
    SurfaceTexture, Texture,
};
use winit::window::Window;

use super::device::Gpu;
use crate::{domain::SurfaceSize, error::Error};

/// The part of a window that can be drawn to, kept configured across resizes and losses.
pub struct WindowSurface {
    instance: Instance,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    window: Arc<Window>,
}

/// A texture that is waiting to be drawn to and presented.
pub struct Frame {
    texture: SurfaceTexture,
    is_suboptimal: bool,
}

impl Frame {
    pub fn texture(&self) -> &Texture {
        &self.texture.texture
    }
}

impl WindowSurface {
    pub fn new(
        window: Arc<Window>,
        instance: Instance,
        surface: Surface<'static>,
        adapter: &Adapter,
        device: &Device,
    ) -> Result<Self, Error> {
        let size = size_of(&window).unwrap_or(SurfaceSize::MIN);
        let config = initial_config(&surface, adapter, fit_to_device(size, device))?;
        surface.configure(device, &config);

        Ok(Self {
            instance,
            surface,
            config,
            window,
        })
    }

    pub fn window_size(&self) -> Option<SurfaceSize> {
        size_of(&self.window)
    }

    pub fn request_redraw(&self) {
        self.window.request_redraw();
    }

    pub fn resize(&mut self, device: &Device, size: SurfaceSize) {
        let config = with_size(self.config.clone(), fit_to_device(size, device));
        if config != self.config {
            self.config = config;
            self.configure(device);
        }
    }

    /// Returns the next frame, or `None` if it has to be skipped. Another redraw is requested
    /// whenever trying again can succeed.
    pub fn acquire(&mut self, device: &Device) -> Option<Frame> {
        match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(texture) => {
                return Some(Frame {
                    texture,
                    is_suboptimal: false,
                })
            }
            CurrentSurfaceTexture::Suboptimal(texture) => {
                return Some(Frame {
                    texture,
                    is_suboptimal: true,
                })
            }
            CurrentSurfaceTexture::Timeout => self.request_redraw(),
            CurrentSurfaceTexture::Outdated => {
                self.configure(device);
                self.request_redraw();
            }
            CurrentSurfaceTexture::Lost => self.recreate(device),
            // The window asks for a new frame once it becomes visible again.
            CurrentSurfaceTexture::Occluded => {}
            CurrentSurfaceTexture::Validation => {
                log::error!("validation error while acquiring the next frame");
            }
        }
        None
    }

    pub fn present(&self, gpu: &Gpu, frame: Frame) {
        self.window.pre_present_notify();
        gpu.queue.present(frame.texture);
        if frame.is_suboptimal {
            self.configure(&gpu.device);
        }
    }

    fn configure(&self, device: &Device) {
        self.surface.configure(device, &self.config);
    }

    fn recreate(&mut self, device: &Device) {
        match self.instance.create_surface(self.window.clone()) {
            Ok(surface) => {
                self.surface = surface;
                self.configure(device);
                self.request_redraw();
            }
            Err(error) => log::error!("failed to recreate the lost surface: {error}"),
        }
    }
}

fn size_of(window: &Window) -> Option<SurfaceSize> {
    let size = window.inner_size();
    SurfaceSize::new(size.width, size.height)
}

fn fit_to_device(size: SurfaceSize, device: &Device) -> SurfaceSize {
    size.clamped(device.limits().max_texture_dimension_2d)
}

fn initial_config(
    surface: &Surface<'_>,
    adapter: &Adapter,
    size: SurfaceSize,
) -> Result<SurfaceConfiguration, Error> {
    let config = surface
        .get_default_config(adapter, size.width(), size.height())
        .ok_or("the surface is not supported by the selected adapter")?;

    Ok(SurfaceConfiguration {
        present_mode: PresentMode::AutoVsync,
        ..config
    })
}

fn with_size(config: SurfaceConfiguration, size: SurfaceSize) -> SurfaceConfiguration {
    SurfaceConfiguration {
        width: size.width(),
        height: size.height(),
        ..config
    }
}
