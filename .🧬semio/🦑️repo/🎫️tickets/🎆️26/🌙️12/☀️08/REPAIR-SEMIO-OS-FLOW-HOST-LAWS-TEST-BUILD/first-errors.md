# 🩹 First Errors of `semio-os-flow-host-laws` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:00:35Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge -p semio-os-flow-geometry -p semio-os-flow-vcs-laws -p semio-os-flow-vcs -p semio-os-flow-mesh -p semio-os-flow-contract -p semio-os-flow -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm -p semio-os-flow-wasm-domain -p semio-os-flow-drawing -p semio-os-flow-host-laws -p semio-os-flow-host-session -p semio-os-flow-host-source -p semio-os-flow-host-read-authoring -p semio-os-flow-host-read`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/📦️packages/🦀️rust/../../../📥️evaluation/🧪️tests/🦀️.rs:36)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/📦️packages/🦀️rust/../../../📥️evaluation/🧪️tests/🦀️.rs:36:733
   |
36 | ...ssuers{let stock=issuer.stock();issuer.retire(stock)}
   |                                    ^^^^^^^^^^^^^^^^^^^^- help: consider using a semicolon here: `;`
   |                                    |
   |                                    expected `()`, found `usize`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/📦️packages/🦀️rust/../../../📥️preview/🧪️tests/🦀️.rs:92)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⚖️laws/📦️packages/🦀️rust/../../../📥️preview/🧪️tests/🦀️.rs:92:381
   |
92 | ...allers{let stock=caller.stock();caller.retire(stock)}
   |                                    ^^^^^^^^^^^^^^^^^^^^- help: consider using a semicolon here: `;`
   |                                    |
   |                                    expected `()`, found `usize`
```
