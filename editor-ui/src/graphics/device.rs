use wgpu::{Adapter, Backend, Device, Instance, InstanceDescriptor, Limits, Queue, Surface};
use winit::event_loop::OwnedDisplayHandle;

use crate::error::Error;

/// A logical GPU and the queue that executes its commands.
pub struct Gpu {
    pub device: Device,
    pub queue: Queue,
}

impl Gpu {
    pub async fn request(adapter: &Adapter) -> Result<Self, Error> {
        let info = adapter.get_info();
        log::info!("using {} ({:?})", info.name, info.backend);

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("editor-ui device"),
                required_limits: required_limits(info.backend, adapter.limits()),
                ..Default::default()
            })
            .await?;

        Ok(Self { device, queue })
    }
}

/// Creates an instance that uses WebGL2 in browsers without a working WebGPU implementation.
///
/// `navigator.gpu` can exist without a usable adapter, so WebGPU has to be probed first. On
/// native this is equivalent to `Instance::new`.
pub async fn create_instance(display: OwnedDisplayHandle) -> Instance {
    let descriptor = InstanceDescriptor::new_with_display_handle(Box::new(display));
    wgpu::util::new_instance_with_webgpu_detection(descriptor).await
}

pub async fn request_adapter(instance: &Instance, surface: &Surface<'_>) -> Result<Adapter, Error> {
    let options = wgpu::RequestAdapterOptions {
        compatible_surface: Some(surface),
        ..Default::default()
    };
    Ok(instance.request_adapter(&options).await?)
}

/// Asks for portable limits, except for texture sizes: surfaces on large HiDPI displays exceed
/// the portable maximum, so those use whatever the adapter offers.
fn required_limits(backend: Backend, available: Limits) -> Limits {
    let portable = match backend {
        Backend::Gl => Limits::downlevel_webgl2_defaults(),
        _ => Limits::default(),
    };
    portable.using_resolution(available)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webgl_gets_downlevel_limits_with_the_adapter_resolution() {
        let available = Limits {
            max_texture_dimension_2d: 16384,
            ..Limits::default()
        };
        let limits = required_limits(Backend::Gl, available);

        assert_eq!(limits.max_texture_dimension_2d, 16384);
        assert_eq!(
            limits.max_compute_workgroups_per_dimension,
            Limits::downlevel_webgl2_defaults().max_compute_workgroups_per_dimension
        );
    }
}
