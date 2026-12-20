# 🩹 First Errors of `semio-os-mcp-shell-channel` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T0000`, checked on g1-m10 at 2026-12-19T04:48:06Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-mcp-process-arena -p semio-os-mcp-shell-channel -p semio-os-mcp-server -p semio-os-mcp-compiled-components -p semio-os-mcp-frame-projection -p semio-os-mcp-schema -p semio-os-mcp-catalog -p semio-os-mcp-warm-ingress -p semio-os-mcp-wire -p semio-os-mcp -p semio-os-mcp-http-transport -p semio-os-mcp-port -p semio-os-mcp-hub-pair -p semio-os-mcp-probe-document -p semio-os-mcp-tools-inference -p semio-os-mcp-consent -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:6)

```text
error[E0432]: unresolved import `crate::shell_channel::encode_addressed_app_command`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🎛️shell-channel/../🐚️channel/🧪️tests/🔬️quick/🦀️.rs:6:170
  |
6 | ...64, encode_app_command, encode_addressed_app_command};
  |                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no `encode_addressed_app_command` in `shell_channel`
```
