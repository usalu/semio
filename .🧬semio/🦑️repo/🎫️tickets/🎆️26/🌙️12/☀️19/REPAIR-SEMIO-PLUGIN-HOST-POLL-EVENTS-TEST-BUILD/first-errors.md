# 🩹 First Errors of `semio-plugin-host-poll-events` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T1200`, checked on g1-m03 at 2026-12-19T18:42:47Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-decl-viewer-actions -p semio-plugin-decl-media-export-retirement -p semio-plugin-decl-app-tests -p semio-plugin-decl-views-child-tests -p semio-plugin-decl-surface -p semio-plugin-decl-child-row -p semio-plugin -p semio-plugin-interaction -p semio-plugin-host-effects -p semio-plugin-host-guest-runtime -p semio-plugin-host-imports -p semio-plugin-host -p semio-plugin-host-post-turn-relay -p semio-plugin-host-source-json -p semio-plugin-host-codec -p semio-plugin-host-poll-session -p semio-plugin-host-poll-events -p semio-plugin-host-poll -p semio-plugin-host-wake-root -p semio-plugin-host-wake-driver -p semio-plugin-host-wake -p semio-plugin-host-wit -p semio-plugin-host-engine -p semio-plugin-host-operation`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/📥️events/🧪️tests/🦀️.rs:73)

```text
error[E0603]: struct `PluginInstanceId` is private
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/📥️events/🧪️tests/🦀️.rs:73:75
   |
73 |  use semio_framework_kernel::{MountedUiActionOrigin,PickerCustodyIdentity,PluginInstanceId};
   |                                                                           ^^^^^^^^^^^^^^^^ private struct
   |
note: the struct `PluginInstanceId` is defined here
  --> 🧰️framework/🔨️modules/🎠️kernel/🦀️.rs:16:256
   |
16 | ...uest, CommandInvocation, FailureAction, KernelMutation, PluginInstanceId, QuotaBreach, QuotaSchema, RequestId, RequestOutcome, Tu...
   |                                                            ^^^^^^^^^^^^^^^^
```
