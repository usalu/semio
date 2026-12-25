# 🩹 First Errors of `semio-renderer-wgpu-program-bridge` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-server at 2026-12-24T10:11:02Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-renderer-wgpu-frame-actions -p semio-renderer-wgpu-dock -p semio-renderer-wgpu-contracts -p semio-renderer-wgpu-shell-tests-docs-3 -p semio-renderer-wgpu-shell-tests-docs-1 -p semio-renderer-wgpu-shell-tests-docs-2 -p semio-renderer-wgpu-asset-decode -p semio-renderer-wgpu-kernel-runtime -p semio-renderer-wgpu-component -p semio-renderer-wgpu-scene-tables -p semio-renderer-wgpu-test-support -p semio-renderer-wgpu-fixtures -p semio-renderer-wgpu-shell-plugins -p semio-renderer-wgpu-scene-ink-tests -p semio-renderer-wgpu-engine-attach-tests -p semio-renderer-wgpu-frame-transaction -p semio-renderer-wgpu-ui-engine-tests -p semio-renderer-wgpu-shell-view-panels -p semio-renderer-wgpu-engine-attach-tests-2 -p semio-renderer-wgpu-shell-window-actions -p semio-renderer-wgpu-scene-render -p semio-renderer-wgpu-program-bridge -p semio-renderer-wgpu-pending-raster -p semio-renderer-wgpu-runtime-mailbox-tests`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/📖️reads.rs:4)

```text
error[E0432]: unresolved import `super::gateway_exchange`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/📖️reads.rs:4:12
  |
4 | use super::gateway_exchange::{GatewayRefusal, PlatformGatewayExchange, gateway_refusal, refused_read};
  |            ^^^^^^^^^^^^^^^^ could not find `gateway_exchange` in `super`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/📖️reads.rs:4)

```text
error[E0432]: unresolved import `super::gateway_exchange`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/📖️reads.rs:4:12
  |
4 | use super::gateway_exchange::{GatewayRefusal, PlatformGatewayExchange, gateway_refusal, refused_read};
  |            ^^^^^^^^^^^^^^^^ could not find `gateway_exchange` in `super`
```
