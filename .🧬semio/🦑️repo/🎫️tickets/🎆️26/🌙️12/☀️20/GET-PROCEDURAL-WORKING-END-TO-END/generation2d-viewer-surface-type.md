# Generation2D Viewer Surface Type

The Wasm compiler E0308 in `cargo-prototype-00-lean.jsonl` distinguished the declaration `semio_plugin::SurfaceKind` from the presentation `semio_plugin::app::SurfaceKind` expected by `scene_surface`. The viewer now passes `semio_plugin::plugin_app_close_prelude::SurfaceKind::Canvas2d`, matching the 2D editor and 3D viewer, while its window declaration retains the declaration type.

The Rust parser check passed in run `20261221T015555381Z-68688-gipdpe`. The existing independent mounted SVG fixture suite passed four cases in `20261221T015601176Z-68948-2aubgt`. These checks do not replace the queued Wasm compilation.
