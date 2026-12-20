# 🩹 First Errors of `semio-plugin-host-operation` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T1200`, checked on g1-m03 at 2026-12-19T18:42:54Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-decl-viewer-actions -p semio-plugin-decl-media-export-retirement -p semio-plugin-decl-app-tests -p semio-plugin-decl-views-child-tests -p semio-plugin-decl-surface -p semio-plugin-decl-child-row -p semio-plugin -p semio-plugin-interaction -p semio-plugin-host-effects -p semio-plugin-host-guest-runtime -p semio-plugin-host-imports -p semio-plugin-host -p semio-plugin-host-post-turn-relay -p semio-plugin-host-source-json -p semio-plugin-host-codec -p semio-plugin-host-poll-session -p semio-plugin-host-poll-events -p semio-plugin-host-poll -p semio-plugin-host-wake-root -p semio-plugin-host-wake-driver -p semio-plugin-host-wake -p semio-plugin-host-wit -p semio-plugin-host-engine -p semio-plugin-host-operation`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🚪️io/🎛️operation/🧪️tests/🐎️wasmtime/🦀️.rs:45)

```text
error[E0063]: missing field `window_selection_ack` in initializer of `CommandIngressStatus`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🚪️io/🎛️operation/🧪️tests/🐎️wasmtime/🦀️.rs:45:286
   |
45 | ...s"])),fuel_used:0,command_ingress:reactor::CommandIngressStatus{kind:0,cursor:reactor::CommandPageCursor{owner:0,generation:0,com...
   |                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `window_selection_ack`
```
