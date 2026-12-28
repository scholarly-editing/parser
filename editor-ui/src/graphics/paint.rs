use wgpu::{Color, CommandBuffer, Device, Texture, TextureFormat};

use crate::domain::{Scene, Srgb};

/// Records the commands that draw `scene` onto `target`.
pub fn encode(device: &Device, target: &Texture, scene: &Scene) -> CommandBuffer {
    let view = target.create_view(&Default::default());
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("scene"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(clear_value(scene.background, target.format())),
                store: wgpu::StoreOp::Store,
            },
        })],
        ..Default::default()
    });
    encoder.finish()
}

/// sRGB formats encode on write, so they expect linear values; others store values unchanged.
fn clear_value(color: Srgb, format: TextureFormat) -> Color {
    let [r, g, b] = if format.has_srgb_suffix() {
        color.linear()
    } else {
        color.encoded()
    };
    Color { r, g, b, a: 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_srgb_formats_are_cleared_with_linear_values() {
        let color = Srgb::from_hex(0x1e1e2e);

        assert_eq!(
            clear_value(color, TextureFormat::Bgra8UnormSrgb).b,
            color.linear()[2]
        );
        assert_eq!(
            clear_value(color, TextureFormat::Bgra8Unorm).b,
            color.encoded()[2]
        );
    }
}
