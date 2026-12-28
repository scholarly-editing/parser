//! Pure values and calculations: no I/O, no windowing, no GPU.

mod color;
mod scene;
mod size;

pub use color::Srgb;
pub use scene::{editor_scene, Scene};
pub use size::SurfaceSize;
