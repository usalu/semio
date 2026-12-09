# 🩹 First Errors of `semio-renderer-wgpu-program-bridge` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:10:49Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-renderer-wgpu-kernel-runtime -p semio-renderer-wgpu-component -p semio-renderer-wgpu-scene-tables -p semio-renderer-wgpu-test-support -p semio-renderer-wgpu-fixtures -p semio-renderer-wgpu-shell-plugins -p semio-renderer-wgpu-scene-ink-tests -p semio-renderer-wgpu-engine-attach-tests -p semio-renderer-wgpu-frame-transaction -p semio-renderer-wgpu-ui-engine-tests -p semio-renderer-wgpu-shell-view-panels -p semio-renderer-wgpu-engine-attach-tests-2 -p semio-renderer-wgpu-shell-window-actions -p semio-renderer-wgpu-scene-render -p semio-renderer-wgpu-program-bridge -p semio-renderer-wgpu-runtime-mailbox-tests -p semio-renderer-wgpu-shell-view-chrome-overlays -p semio-renderer-wgpu-shell-surfaces -p semio-renderer-wgpu-hub-first-run -p semio-renderer-camera -p semio-os-node-graph -p semio-os-node-graph-component -p semio-renderer-projected-linework -p semio-renderer-wgpu-dock-laws`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/../../🧪️tests/📦️frame/🦀️.rs:24)

```text
error[E0063]: missing field `loan` in initializer of `TurnGrant`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/../../🧪️tests/📦️frame/🦀️.rs:24:17
   |
24 |     let grant = semio_framework_actor::TurnGrant { actor: semio_framework_actor::ActorId(71), shard: semio_framework_actor::ShardId(...
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `loan`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/../../🧪️tests/📦️frame/🦀️.rs:44)

```text
error[E0609]: no field `retained` on type `semio_framework_actor::Budget`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/../../🧪️tests/📦️frame/🦀️.rs:44:23
   |
44 |     assert_eq!(budget.retained, input);
   |                       ^^^^^^^^ unknown field
   |
   = note: available fields are: `fuel`, `wall_ms`, `memory_bytes`, `ui_nodes`, `mailbox_len` ... and 3 others
```
