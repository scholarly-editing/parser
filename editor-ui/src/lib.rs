//! Minimal cross-platform rendering scaffold built on `winit` and `wgpu`.
//!
//! Native programs call `run`; web pages call `run_on_canvas` with the id of a `<canvas>`.
//!
//! The crate is layered, and each module only uses the ones below it:
//!
//! 1. `platform`: entry points and everything that differs between desktop and web
//! 2. `app`: the window lifecycle, turning window events into actions
//! 3. `graphics`: the GPU device, the window surface, and painting a scene
//! 4. `domain`: pure values describing what to show, independent of `winit` and `wgpu`

mod app;
mod domain;
mod error;
mod graphics;
mod platform;

pub use error::Error;
pub use platform::*;
