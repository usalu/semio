# 🩹 First Errors of `semio-renderer-wgpu-host-plumbing` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T20:25:26Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-hub-contracts -p semio-renderer-wgpu-thread-isolation -p semio-renderer-wgpu-engine-attach -p semio-renderer-wgpu-host-plumbing -p semio-renderer-wgpu-native-probe -p semio-renderer-wgpu-shell-windows -p semio-renderer-wgpu-engine-graph -p semio-renderer-wgpu-shell-input -p semio-renderer-wgpu-canvas2d-paint -p semio-renderer-wgpu-shell-view-paint -p semio-renderer-wgpu-shell-pointer -p semio-renderer-wgpu-native-platform -p semio-renderer-wgpu-ui-engine -p semio-renderer-wgpu-asset-authority -p semio-renderer-wgpu-kernel-retained -p semio-renderer-wgpu-shell-view-overlays -p semio-renderer-wgpu-engine-registry -p semio-renderer-wgpu-agent-elements -p semio-renderer-wgpu-shell-frame-pumps -p semio-renderer-wgpu-shell-session -p semio-renderer-wgpu-doors -p semio-renderer-wgpu-frame-actions -p semio-renderer-wgpu-dock -p semio-renderer-wgpu-contracts`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔧️host-plumbing/📦️packages/🦀️rust/../../../🎟️native-caller/🧪️tests/🦀️.rs:45)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔧️host-plumbing/📦️packages/🦀️rust/../../../🎟️native-caller/🧪️tests/🦀️.rs:45:287
   |
45 | ...));Ok(RetainedCloneStep::Complete(semio_framework_value::RetainedCloneProgress{copied_items:1,released_bytes:capacity,..Default::default()}))})?...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `RetainedWorkOutcome`, found `Result<RetainedCloneStep, _>`
   |
   = note: expected struct `RetainedWorkOutcome`
                found enum `Result<RetainedCloneStep, _>`
```
