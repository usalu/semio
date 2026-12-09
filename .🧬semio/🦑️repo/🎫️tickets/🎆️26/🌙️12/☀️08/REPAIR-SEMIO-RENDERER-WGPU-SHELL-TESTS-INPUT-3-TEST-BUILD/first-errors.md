# 🩹 First Errors of `semio-renderer-wgpu-shell-tests-input-3` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T10:17:10Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-browser-output -p semio-renderer-wgpu-shell-tests-chrome-5 -p semio-renderer-wgpu-shell-tests-chrome-4 -p semio-renderer-wgpu-shell-tests-chrome-6 -p semio-renderer-wgpu-frame-tests-1 -p semio-renderer-wgpu-shell-tests-input-1 -p semio-renderer-wgpu-shell-tests-input-2 -p semio-renderer-wgpu-shell-tests-input-3 -p semio-renderer-wgpu-shell-view-chrome -p semio-renderer-wgpu-shell-chrome-state -p semio-renderer-wgpu-media-presenter -p semio-renderer-wgpu-shell-prefs -p semio-renderer-wgpu-media-slots -p semio-renderer-wgpu-video-render-host -p semio-renderer-wgpu-scene-canvas2d -p semio-renderer-wgpu-host-winit -p semio-renderer-media-native -p semio-renderer-wgpu-scene-state -p semio-renderer-wgpu-engine-board -p semio-renderer-wgpu-shell-commands -p semio-renderer-wgpu-app-runtime -p semio-renderer-wgpu-kernel-pool -p semio-renderer-wgpu-hub-workspace -p semio-renderer-wgpu-shell-tests-windows-1`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍰️shell-tests-input-3/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/⌨️wgpu-chord-example-role-parity/🦀️.rs:260)

```text
error[E0277]: the trait bound `semio_ui_locale::LocalizedLabel: From<&str>` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍰️shell-tests-input-3/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/⌨️wgpu-chord-example-role-parity/🦀️.rs:260:49
    |
260 |         plugin_id: "test".into(), label: "Test".into(), version: "1".into(), apps: vec![app.clone()],
    |                                                 ^^^^ the trait `From<&str>` is not implemented for `semio_ui_locale::LocalizedLabel`
    |
    = note: required for `&str` to implement `Into<semio_ui_locale::LocalizedLabel>`
```
