# 🩹 First Errors of `semio-os-mcp-dispatch` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T0000`, checked on g1-m10 at 2026-12-19T04:48:06Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-mcp-process-arena -p semio-os-mcp-shell-channel -p semio-os-mcp-server -p semio-os-mcp-compiled-components -p semio-os-mcp-frame-projection -p semio-os-mcp-schema -p semio-os-mcp-catalog -p semio-os-mcp-warm-ingress -p semio-os-mcp-wire -p semio-os-mcp -p semio-os-mcp-http-transport -p semio-os-mcp-port -p semio-os-mcp-hub-pair -p semio-os-mcp-probe-document -p semio-os-mcp-tools-inference -p semio-os-mcp-consent -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪝️action-dispatch/../🔀️dispatch/🧪️tests/🔬️quick/🦀️.rs:1066)

```text
error[E0063]: missing field `activation_events` in initializer of `PluginRegistryEntry`
    --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🪝️action-dispatch/../🔀️dispatch/🧪️tests/🔬️quick/🦀️.rs:1066:17
     |
1066 |     let entry = PluginRegistryEntry { plugin_id: expected["pluginId"].as_str().unwrap().into(), owner_root: "/owner".into(), crate...
     |                 ^^^^^^^^^^^^^^^^^^^ missing `activation_events`
```
