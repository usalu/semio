# Surface release compiler diagnostics

Session 1497 failed at 08:08:43 UTC. Its durable CommandExecution record `exec-1bb888ea-62a1-490a-a6ec-65d47cc8ee8a` preserves all eight diagnostics. Paths are relative to `🧰️framework/🔨️modules/🗺️surface/🎨️paint`.

| Code | Location | Diagnostic |
| --- | --- | --- |
| E0432 | ✍️gesture/🖌️live-stroke/🦀️.rs:4:5 | Unresolved `super::RasterImage`; rustc suggests `crate::RasterImage`. |
| E0432 | ✍️gesture/👣️retouch-preview/🦀️.rs:3:20 | Unresolved `super::super::layer_pixel_buffer_key`. |
| E0432 | ✍️gesture/⏳️settling/🦀️.rs:6:20 | Unresolved `super::super::layer_pixel_buffer_key`. |
| E0425 | 🎯️selection/🦀️.rs:67:22 | Cannot find `layer_pixel_buffer_key`. |
| E0425 | 📥️image-upload/🦀️.rs:14:142 | Cannot find `layer_pixel_buffer_key`. |
| E0425 | 🕹️transform-tool/🦀️.rs:152:59 | Cannot find `layer_pixel_buffer_key`. |
| E0425 | 🕹️transform-tool/🦀️.rs:310:24 | Cannot find `layer_pixel_buffer_key`. |
| E0425 | 🕹️transform-tool/🦀️.rs:584:24 | Cannot find `layer_pixel_buffer_key`. |

Rustc suggests `semio_framework_surface_paint_model::layer_pixel_buffer_key` for the missing function. These are diagnostics from the failed build; source fixes and validation are owned separately. No compiler was restarted.
