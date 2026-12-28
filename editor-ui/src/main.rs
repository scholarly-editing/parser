#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), editor_ui::Error> {
    editor_ui::run()
}

// The browser entry point is `editor_ui::run_on_canvas`; this only keeps the binary target
// compiling when the whole package is checked for wasm32.
#[cfg(target_arch = "wasm32")]
fn main() {}
