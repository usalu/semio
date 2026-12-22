# 🩹 First Errors of `semio-os-mcp-wire` (tests)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-server at 2026-12-22T08:23:28Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-mcp-inference-hub -p semio-os-mcp-process-arena -p semio-os-mcp-shell-channel -p semio-os-mcp-server -p semio-os-mcp-compiled-components -p semio-os-mcp-frame-projection -p semio-os-mcp-schema -p semio-os-mcp-catalog -p semio-os-mcp-warm-ingress -p semio-os-mcp-wire -p semio-os-mcp -p semio-os-mcp-http-transport -p semio-os-mcp-port -p semio-os-mcp-hub-pair -p semio-os-mcp-probe-document -p semio-os-mcp-tools-inference -p semio-os-mcp-consent -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️wire/🦀️.rs:9)

```text
error: couldn't find file `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️wire/../🖥️ui/📄️paged-result/🦀️.rs`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️wire/🦀️.rs:9:1
  |
9 | pub mod paged_result;
  | ^^^^^^^^^^^^^^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️wire/🦀️.rs:9)

```text
error: couldn't find file `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️wire/../🖥️ui/📄️paged-result/🦀️.rs`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️wire/🦀️.rs:9:1
  |
9 | pub mod paged_result;
  | ^^^^^^^^^^^^^^^^^^^^^
```
