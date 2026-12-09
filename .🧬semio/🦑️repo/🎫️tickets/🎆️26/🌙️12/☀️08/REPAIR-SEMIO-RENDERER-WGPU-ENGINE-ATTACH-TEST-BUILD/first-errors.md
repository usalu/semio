# 🩹 First Errors of `semio-renderer-wgpu-engine-attach` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T20:25:26Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-hub-contracts -p semio-renderer-wgpu-thread-isolation -p semio-renderer-wgpu-engine-attach -p semio-renderer-wgpu-host-plumbing -p semio-renderer-wgpu-native-probe -p semio-renderer-wgpu-shell-windows -p semio-renderer-wgpu-engine-graph -p semio-renderer-wgpu-shell-input -p semio-renderer-wgpu-canvas2d-paint -p semio-renderer-wgpu-shell-view-paint -p semio-renderer-wgpu-shell-pointer -p semio-renderer-wgpu-native-platform -p semio-renderer-wgpu-ui-engine -p semio-renderer-wgpu-asset-authority -p semio-renderer-wgpu-kernel-retained -p semio-renderer-wgpu-shell-view-overlays -p semio-renderer-wgpu-engine-registry -p semio-renderer-wgpu-agent-elements -p semio-renderer-wgpu-shell-frame-pumps -p semio-renderer-wgpu-shell-session -p semio-renderer-wgpu-doors -p semio-renderer-wgpu-frame-actions -p semio-renderer-wgpu-dock -p semio-renderer-wgpu-contracts`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔗️engine-attach/📦️packages/🦀️rust/../../🧰️fixtures/🦀️.rs:7)

```text
error[E0432]: unresolved import `semio_renderer_wgpu_engine_registry::fixtures`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔗️engine-attach/📦️packages/🦀️rust/../../🧰️fixtures/🦀️.rs:7:42
   |
 7 | use semio_renderer_wgpu_engine_registry::fixtures::with_engine_close_context;
   |                                          ^^^^^^^^ could not find `fixtures` in `semio_renderer_wgpu_engine_registry`
   |
note: found an item that was configured out
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🗺️engine-registry/📦️packages/🦀️rust/../../🦀️.rs:21:9
   |
19 | #[cfg(any(test, feature = "testkit"))]
   |          --------------------------- the item is gated here
20 | #[path = "🧰️fixtures/🦀️.rs"]
21 | pub mod fixtures;
   |         ^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔗️engine-attach/📦️packages/🦀️rust/../../🧰️fixtures/🦀️.rs:18)

```text
error[E0599]: no method named `token` found for struct `std::sync::MutexGuard<'_, EngineSurfaceRegistry>` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔗️engine-attach/📦️packages/🦀️rust/../../🧰️fixtures/🦀️.rs:18:69
   |
18 |     let Some(token) = ENGINE_SURFACES.with(|cell| cell.borrow_mut().token(surface_id)) else {
   |                                                                     ^^^^^ method not found in `std::sync::MutexGuard<'_, EngineSurfaceRegistry>`
```
