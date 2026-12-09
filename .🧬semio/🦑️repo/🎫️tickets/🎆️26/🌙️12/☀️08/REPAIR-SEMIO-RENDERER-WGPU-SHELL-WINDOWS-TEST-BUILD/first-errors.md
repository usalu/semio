# 🩹 First Errors of `semio-renderer-wgpu-shell-windows` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T20:25:26Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-hub-contracts -p semio-renderer-wgpu-thread-isolation -p semio-renderer-wgpu-engine-attach -p semio-renderer-wgpu-host-plumbing -p semio-renderer-wgpu-native-probe -p semio-renderer-wgpu-shell-windows -p semio-renderer-wgpu-engine-graph -p semio-renderer-wgpu-shell-input -p semio-renderer-wgpu-canvas2d-paint -p semio-renderer-wgpu-shell-view-paint -p semio-renderer-wgpu-shell-pointer -p semio-renderer-wgpu-native-platform -p semio-renderer-wgpu-ui-engine -p semio-renderer-wgpu-asset-authority -p semio-renderer-wgpu-kernel-retained -p semio-renderer-wgpu-shell-view-overlays -p semio-renderer-wgpu-engine-registry -p semio-renderer-wgpu-agent-elements -p semio-renderer-wgpu-shell-frame-pumps -p semio-renderer-wgpu-shell-session -p semio-renderer-wgpu-doors -p semio-renderer-wgpu-frame-actions -p semio-renderer-wgpu-dock -p semio-renderer-wgpu-contracts`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔲️shell-windows/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🧰️section-fixtures/🦀️.rs:6)

```text
error[E0432]: unresolved import `replication`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔲️shell-windows/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🧰️section-fixtures/🦀️.rs:6:5
  |
6 | use replication::{PresenceDomain, PresenceInteraction, PresenceViewKind};
  |     ^^^^^^^^^^^ use of unresolved module or unlinked crate `replication`
  |
  = help: if you wanted to use a crate named `replication`, use `cargo add replication` to add it to your `Cargo.toml`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔲️shell-windows/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🧰️section-fixtures/🦀️.rs:40)

```text
error[E0433]: cannot find module or crate `semio_plugin` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔲️shell-windows/📦️packages/🦀️rust/../../../../../🧱️elements/🐚️Shell/🧪️tests/🧰️section-fixtures/🦀️.rs:40:19
   |
40 |     let carrier = semio_plugin::app::paged_text_carrier(body_key, &serde_json::to_string(section).expect("section serializes")).expe...
   |                   ^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin`
   |
   = help: if you wanted to use a crate named `semio_plugin`, use `cargo add semio_plugin` to add it to your `Cargo.toml`
```
