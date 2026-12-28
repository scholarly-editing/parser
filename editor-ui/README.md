# editor-ui

Minimal `winit` + `wgpu` rendering scaffold for the editor. It clears its window or canvas to `#1e1e2e`, and runs natively and in the browser. Browsers use WebGPU when available and fall back to WebGL2.

## Desktop

~~~sh
cargo run -p editor-ui
~~~

## Browser

Requires the `wasm32-unknown-unknown` target and [`wasm-pack`](https://github.com/rustwasm/wasm-pack). From the repository root:

~~~sh
wasm-pack build crates/editor-ui --target web
python3 -m http.server 8080 -d crates/editor-ui
~~~

Then open <http://localhost:8080>, which serves [`index.html`](index.html).

## Embedding

~~~html
<canvas id="editor" style="display: block; width: 100%; height: 400px"></canvas>
<script type="module">
  import init, { run_on_canvas } from "./pkg/editor_ui.js";

  await init();
  run_on_canvas("editor");
</script>
~~~

- Size the canvas with CSS. Its `width` and `height` attributes are overwritten to match the displayed size in physical pixels, so without a CSS size the canvas can grow on every resize.
- Only one editor can run per page at a time; `run_on_canvas` throws if one is already running or the canvas does not exist.
- WebGPU is only exposed in secure contexts (HTTPS or `localhost`); elsewhere WebGL2 is used.

## Architecture

The crate is layered. Each layer only uses the ones below it, and side effects stay out of the lowest one.

| Layer | Responsibility |
| --- | --- |
| [`platform`](src/platform.rs) | Entry points and everything that differs between desktop and web |
| [`app`](src/app.rs) | Window lifecycle: turns window events into an `Action` and carries it out |
| [`graphics`](src/graphics.rs) | GPU device, window surface, and painting a `Scene` |
| [`domain`](src/domain.rs) | Pure values such as `Scene`, `SurfaceSize`, and `Srgb`, without `winit` or `wgpu` |

Where to make common changes:

- **Show something new:** describe it in `Scene`, then draw it in `graphics/paint.rs`.
- **React to input:** add an `Action`, map the event to it in `app/action.rs`, and carry it out in `app.rs`.
- **Support another platform:** implement the `Host` trait from `app/host.rs` in a new `platform` module.
