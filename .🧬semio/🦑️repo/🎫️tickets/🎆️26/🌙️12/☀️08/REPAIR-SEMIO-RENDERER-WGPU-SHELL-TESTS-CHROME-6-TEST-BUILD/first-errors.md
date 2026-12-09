# 🩹 First Errors of `semio-renderer-wgpu-shell-tests-chrome-6` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T10:17:10Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-browser-output -p semio-renderer-wgpu-shell-tests-chrome-5 -p semio-renderer-wgpu-shell-tests-chrome-4 -p semio-renderer-wgpu-shell-tests-chrome-6 -p semio-renderer-wgpu-frame-tests-1 -p semio-renderer-wgpu-shell-tests-input-1 -p semio-renderer-wgpu-shell-tests-input-2 -p semio-renderer-wgpu-shell-tests-input-3 -p semio-renderer-wgpu-shell-view-chrome -p semio-renderer-wgpu-shell-chrome-state -p semio-renderer-wgpu-media-presenter -p semio-renderer-wgpu-shell-prefs -p semio-renderer-wgpu-media-slots -p semio-renderer-wgpu-video-render-host -p semio-renderer-wgpu-scene-canvas2d -p semio-renderer-wgpu-host-winit -p semio-renderer-media-native -p semio-renderer-wgpu-scene-state -p semio-renderer-wgpu-engine-board -p semio-renderer-wgpu-shell-commands -p semio-renderer-wgpu-app-runtime -p semio-renderer-wgpu-kernel-pool -p semio-renderer-wgpu-hub-workspace -p semio-renderer-wgpu-shell-tests-windows-1`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍃️shell-tests-chrome-6/📦️packages/🦀️rust/../../../../../🧪️tests/🫀️settle-pump/🦀️.rs:214)

```text
error[E0004]: non-exhaustive patterns: `semio_renderer_wgpu_frame_actions::FrameDeferredWork::WorkspacePaste` not covered
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍃️shell-tests-chrome-6/📦️packages/🦀️rust/../../../../../🧪️tests/🫀️settle-pump/🦀️.rs:214:30
    |
214 |             order.push(match work {
    |                              ^^^^ pattern `semio_renderer_wgpu_frame_actions::FrameDeferredWork::WorkspacePaste` not covered
    |
note: `semio_renderer_wgpu_frame_actions::FrameDeferredWork` defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🛎️frame-actions/📦️packages/🦀️rust/../../../🧊️renderer/🛎️frame-actions/🦀️.rs:500:1
    |
500 | pub enum FrameDeferredWork {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^
...
505 |     WorkspacePaste,
    |     -------------- not covered
    = note: the matched value is of type `semio_renderer_wgpu_frame_actions::FrameDeferredWork`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
    |
219 ~                 FrameDeferredWork::Settle => "settle",
220 ~                 semio_renderer_wgpu_frame_actions::FrameDeferredWork::WorkspacePaste => todo!(),
    |
```
