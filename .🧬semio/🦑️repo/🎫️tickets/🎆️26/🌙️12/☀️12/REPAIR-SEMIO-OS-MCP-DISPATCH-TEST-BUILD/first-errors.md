# 🩹 First Errors of `semio-os-mcp-dispatch` (tests)

Workspace `Cargo.toml`, revision `tree-20261212T1200`, checked on g1-server at 2026-12-12T19:11:14Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-mcp-consent -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge -p semio-os-flow-geometry -p semio-os-flow-vcs-laws -p semio-os-flow-vcs -p semio-os-flow-mesh -p semio-os-flow-contract -p semio-os-flow -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm -p semio-os-flow-wasm-domain -p semio-os-flow-drawing -p semio-os-flow-host-laws -p semio-os-flow-host-session -p semio-os-flow-host-source -p semio-os-flow-host-read-authoring`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪝️action-dispatch/📦️packages/🦀️rust/../../../🔀️dispatch/🧪️tests/🔬️quick/🦀️.rs:158)

```text
error[E0599]: no method named `as_ref` found for enum `serde_json::Value` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪝️action-dispatch/📦️packages/🦀️rust/../../../🔀️dispatch/🧪️tests/🔬️quick/🦀️.rs:158:27
    |
158 |     assert!(error.details.as_ref().is_some_and(|details| details["remedy"]["en"].as_str().is_some_and(|remedy| remedy.contains("ui_...
    |                           ^^^^^^ method not found in `serde_json::Value`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪝️action-dispatch/📦️packages/🦀️rust/../../../🔀️dispatch/🧪️tests/🔬️quick/🦀️.rs:169)

```text
error[E0599]: no method named `as_ref` found for enum `serde_json::Value` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪝️action-dispatch/📦️packages/🦀️rust/../../../🔀️dispatch/🧪️tests/🔬️quick/🦀️.rs:169:30
    |
169 |     assert_eq!(error.details.as_ref().expect("details")["tool"], "ui_dialog_open");
    |                              ^^^^^^ method not found in `serde_json::Value`
```
