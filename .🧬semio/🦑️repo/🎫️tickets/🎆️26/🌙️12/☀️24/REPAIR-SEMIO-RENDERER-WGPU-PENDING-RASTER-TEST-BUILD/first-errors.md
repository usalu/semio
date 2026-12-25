# 🩹 First Errors of `semio-renderer-wgpu-pending-raster` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-server at 2026-12-24T10:11:02Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-renderer-wgpu-frame-actions -p semio-renderer-wgpu-dock -p semio-renderer-wgpu-contracts -p semio-renderer-wgpu-shell-tests-docs-3 -p semio-renderer-wgpu-shell-tests-docs-1 -p semio-renderer-wgpu-shell-tests-docs-2 -p semio-renderer-wgpu-asset-decode -p semio-renderer-wgpu-kernel-runtime -p semio-renderer-wgpu-component -p semio-renderer-wgpu-scene-tables -p semio-renderer-wgpu-test-support -p semio-renderer-wgpu-fixtures -p semio-renderer-wgpu-shell-plugins -p semio-renderer-wgpu-scene-ink-tests -p semio-renderer-wgpu-engine-attach-tests -p semio-renderer-wgpu-frame-transaction -p semio-renderer-wgpu-ui-engine-tests -p semio-renderer-wgpu-shell-view-panels -p semio-renderer-wgpu-engine-attach-tests-2 -p semio-renderer-wgpu-shell-window-actions -p semio-renderer-wgpu-scene-render -p semio-renderer-wgpu-program-bridge -p semio-renderer-wgpu-pending-raster -p semio-renderer-wgpu-runtime-mailbox-tests`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪣️pending-raster/../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🧪️tests/🦀️.rs:6)

```text
error[E0432]: unresolved import `serde_json`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪣️pending-raster/../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🧪️tests/🦀️.rs:6:5
  |
6 | use serde_json::Value;
  |     ^^^^^^^^^^
  |
help: a similar path exists
  |
6 | use semio_framework_value::serde_json::Value;
  |     +++++++++++++++++++++++
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪣️pending-raster/../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🧪️tests/🦀️.rs:12)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪣️pending-raster/../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🧪️tests/🦀️.rs:12:5
   |
12 |     serde_json::from_str(text).expect("law fixture")
   |     ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
   |
   = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing this crate
   |
 3 + use semio_framework_value::serde_json;
   |
```
