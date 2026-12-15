# 🩹 First Errors of `semio-renderer-wgpu-media-transfer` (tests)

Workspace `Cargo.toml`, revision `tree-20261214T0000`, checked on g1-server at 2026-12-14T11:41:54Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-renderer-wgpu-engine-text -p semio-renderer-wgpu-scene-ink -p semio-renderer-wgpu-shell-tests-chrome-3 -p semio-renderer-wgpu-shell-tests-windows-2 -p semio-renderer-wgpu-shell-tests-chrome-1 -p semio-renderer-wgpu-shell-tests-chrome-2 -p semio-renderer-wgpu-browser-worker -p semio-renderer-wgpu-browser-output -p semio-renderer-wgpu-shell-tests-chrome-5 -p semio-renderer-wgpu-shell-tests-chrome-4 -p semio-renderer-wgpu-shell-tests-chrome-6 -p semio-renderer-wgpu-frame-tests-1 -p semio-renderer-wgpu-shell-tests-input-1 -p semio-renderer-wgpu-shell-tests-input-2 -p semio-renderer-wgpu-shell-tests-input-3 -p semio-renderer-wgpu-shell-view-chrome -p semio-renderer-wgpu-shell-chrome-state -p semio-renderer-wgpu-media-presenter -p semio-renderer-wgpu-shell-prefs -p semio-renderer-wgpu-media-transfer -p semio-renderer-wgpu-media-slots -p semio-renderer-wgpu-video-render-host -p semio-renderer-wgpu-scene-canvas2d -p semio-renderer-wgpu-host-winit`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️media-transfer/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:4)

```text
error[E0603]: function `stream` is private
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️media-transfer/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:4:57
   |
 4 | use semio_renderer_wgpu_media_transfer::natural_source::stream;
   |                                                         ^^^^^^ private function
   |
note: the function `stream` is defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎞️media-transfer/📦️packages/🦀️rust/../../../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🎞️original-media/📂️natural-source.rs:25:1
   |
25 | / pub(super) async fn stream<F: Future<Output = Result<CommandIngressStatus, String>>>(
26 | |     prepare: NaturalSourcePrepare,
27 | |     mut source: impl Read,
28 | |     mut cross: impl FnMut(Event, bool) -> F,
29 | |     current: impl Fn() -> bool,
30 | |     mut progress: impl FnMut(u64, u64),
31 | | ) -> Result<Option<NaturalSourceWireAck>, String> {
   | |_________________________________________________^
```
