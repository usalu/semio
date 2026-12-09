# 🩹 First Errors of `semio-renderer-wgpu-media-presenter` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T10:17:10Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-browser-output -p semio-renderer-wgpu-shell-tests-chrome-5 -p semio-renderer-wgpu-shell-tests-chrome-4 -p semio-renderer-wgpu-shell-tests-chrome-6 -p semio-renderer-wgpu-frame-tests-1 -p semio-renderer-wgpu-shell-tests-input-1 -p semio-renderer-wgpu-shell-tests-input-2 -p semio-renderer-wgpu-shell-tests-input-3 -p semio-renderer-wgpu-shell-view-chrome -p semio-renderer-wgpu-shell-chrome-state -p semio-renderer-wgpu-media-presenter -p semio-renderer-wgpu-shell-prefs -p semio-renderer-wgpu-media-slots -p semio-renderer-wgpu-video-render-host -p semio-renderer-wgpu-scene-canvas2d -p semio-renderer-wgpu-host-winit -p semio-renderer-media-native -p semio-renderer-wgpu-scene-state -p semio-renderer-wgpu-engine-board -p semio-renderer-wgpu-shell-commands -p semio-renderer-wgpu-app-runtime -p semio-renderer-wgpu-kernel-pool -p semio-renderer-wgpu-hub-workspace -p semio-renderer-wgpu-shell-tests-windows-1`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎛️media-presenter/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:67)

```text
error[E0599]: no method named `queued_frames` found for struct `std::sync::MutexGuard<'_, RecordingAudioOutput>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎛️media-presenter/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:67:39
   |
67 |     assert!(recording.lock().unwrap().queued_frames() > 0);
   |                                       ^^^^^^^^^^^^^ method not found in `std::sync::MutexGuard<'_, RecordingAudioOutput>`
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `AudioOutputPort` which provides `queued_frames` is implemented but not in scope; perhaps you want to import it
   |
 1 + use semio_renderer_media_native::AudioOutputPort;
   |
```
