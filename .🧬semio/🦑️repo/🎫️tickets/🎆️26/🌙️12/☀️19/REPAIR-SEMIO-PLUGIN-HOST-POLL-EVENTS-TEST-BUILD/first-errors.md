# 🩹 First Errors of `semio-plugin-host-poll-events` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-server at 2026-12-24T10:26:09Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-host-source-json -p semio-plugin-host-codec -p semio-plugin-host-poll-session -p semio-plugin-host-poll-events -p semio-plugin-host-poll -p semio-plugin-host-wake-root -p semio-plugin-host-wake-driver -p semio-plugin-host-wake -p semio-plugin-host-wit -p semio-plugin-host-engine -p semio-plugin-host-operation -p semio-plugin-host-test-component -p semio-plugin-host-test-component-refusal -p semio-plugin-host-guest-laws -p semio-plugin-host-component-codec -p semio-plugin-host-routers -p semio-plugin-job-ledger -p semio-plugin-host-shard -p semio-plugin-host-process-transport -p semio-plugin-host-shard-laws -p semio-plugin-host-shard-executor -p semio-plugin-component-receipt -p semio-plugin-describe -p semio-plugin-describe-emitter`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/📥️events/🧪️tests/🦀️.rs:80)

```text
error[E0603]: struct `PluginInstanceId` is private
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/📥️events/🧪️tests/🦀️.rs:80:75
   |
80 |  use semio_framework_kernel::{MountedUiActionOrigin,PickerCustodyIdentity,PluginInstanceId};
   |                                                                           ^^^^^^^^^^^^^^^^ private struct
   |
note: the struct `PluginInstanceId` is defined here
  --> 🧰️framework/🔨️modules/🎠️kernel/🦀️.rs:16:255
```
