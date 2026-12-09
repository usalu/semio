# 🩹 First Errors of `semio-os-mcp-tools-gateway` (tests)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m04 at 2026-12-08T18:01:39Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-mcp-tools-inference -p semio-os-mcp-consent -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge -p semio-os-flow-geometry -p semio-os-flow-vcs-laws -p semio-os-flow-vcs -p semio-os-flow-mesh -p semio-os-flow-contract -p semio-os-flow -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm -p semio-os-flow-wasm-domain -p semio-os-flow-drawing -p semio-os-flow-host-laws -p semio-os-flow-host-session -p semio-os-flow-host-source`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧳️gateway-tools/📦️packages/🦀️rust/../../../💬️prompts/🧪️tests/🔬️quick/🦀️.rs:62)

```text
error: type `PromptDefinition` is private
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧳️gateway-tools/📦️packages/🦀️rust/../../../💬️prompts/🧪️tests/🔬️quick/🦀️.rs:62:23
   |
62 |     for definition in DEFINITIONS {
   |                       ^^^^^^^^^^^ private type
```
