# 🩹 First Errors of `semio-os-mcp-plugin-runtime` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T08:44:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-infinite-board-dag-model -p semio-os-infinite-board-dag-host -p semio-os-infinite-directed-presentation -p semio-os-infinite-board-schema -p semio-os-infinite -p semio-framework-artifact-infinite-dag-vcs -p semio-framework-artifact-infinite-dag -p semio-os-mcp-plugin-runtime -p semio-os-mcp-hub-remote -p semio-os-mcp-inference-hub -p semio-os-mcp-process-arena -p semio-os-mcp-shell-channel -p semio-os-mcp-server -p semio-os-mcp-schema -p semio-os-mcp-catalog -p semio-os-mcp-warm-ingress -p semio-os-mcp-wire -p semio-os-mcp -p semio-os-mcp-http-transport -p semio-os-mcp-port -p semio-os-mcp-hub-pair -p semio-os-mcp-probe-document -p semio-os-mcp-tools-inference -p semio-os-mcp-consent`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust/../../../🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs:125)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust/../../../🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs:125:20
    |
125 |     pub arguments: serde_json::Value,
    |                    ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing this crate
    |
  3 + use semio_framework_value::serde_json;
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust/../../../🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs:131)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust/../../../🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs:131:16
    |
131 |     let table: serde_json::Value = serde_json::from_str(source).ok()?;
    |                ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing this crate
    |
  3 + use semio_framework_value::serde_json;
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust/../../../🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs:131)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust/../../../🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs:131:36
    |
131 |     let table: serde_json::Value = serde_json::from_str(source).ok()?;
    |                                    ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing this crate
    |
  3 + use semio_framework_value::serde_json;
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust/../../../🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs:134)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust/../../../🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs:134:38
    |
134 |         row.get("pluginId").and_then(serde_json::Value::as_str) == Some(plugin_id)
    |                                      ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these enums
    |
  3 + use semio_framework_pack_json::Value;
    |
  3 + use semio_plugin::plugin_app_close_prelude::Value;
    |
help: if you import `Value`, refer to it directly
    |
134 -         row.get("pluginId").and_then(serde_json::Value::as_str) == Some(plugin_id)
134 +         row.get("pluginId").and_then(Value::as_str) == Some(plugin_id)
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust/../../../🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs:135)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust/../../../🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs:135:49
    |
135 | ...   && row.get("portPrefixes").and_then(serde_json::Value::as_array).is_some_and(|prefixes| prefixes.iter().filter_map(serde_json...
    |                                           ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these enums
    |
  3 + use semio_framework_pack_json::Value;
    |
  3 + use semio_plugin::plugin_app_close_prelude::Value;
    |
help: if you import `Value`, refer to it directly
    |
135 -             && row.get("portPrefixes").and_then(serde_json::Value::as_array).is_some_and(|prefixes| prefixes.iter().filter_map(serde_json::Value::as_str).any(|prefix| port.starts_with(prefix)))
135 +             && row.get("portPrefixes").and_then(Value::as_array).is_some_and(|prefixes| prefixes.iter().filter_map(serde_json::Value::as_str).any(|prefix| port.starts_with(prefix)))
    |
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust/../../../🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs:135)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust/../../../🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs:135:128
    |
135 | ...es| prefixes.iter().filter_map(serde_json::Value::as_str).any(|prefix| port.starts_with(prefix)))
    |                                   ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these enums
    |
  3 + use semio_framework_pack_json::Value;
    |
  3 + use semio_plugin::plugin_app_close_prelude::Value;
    |
help: if you import `Value`, refer to it directly
    |
135 -             && row.get("portPrefixes").and_then(serde_json::Value::as_array).is_some_and(|prefixes| prefixes.iter().filter_map(serde_json::Value::as_str).any(|prefix| port.starts_with(prefix)))
135 +             && row.get("portPrefixes").and_then(serde_json::Value::as_array).is_some_and(|prefixes| prefixes.iter().filter_map(Value::as_str).any(|prefix| port.starts_with(prefix)))
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust/../../../🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs:137)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust/../../../🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs:137:51
    |
137 |         command_id: row.get("commandId").and_then(serde_json::Value::as_str).unwrap_or_default().to_string(),
    |                                                   ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these enums
    |
  3 + use semio_framework_pack_json::Value;
    |
  3 + use semio_plugin::plugin_app_close_prelude::Value;
    |
help: if you import `Value`, refer to it directly
    |
137 -         command_id: row.get("commandId").and_then(serde_json::Value::as_str).unwrap_or_default().to_string(),
137 +         command_id: row.get("commandId").and_then(Value::as_str).unwrap_or_default().to_string(),
    |
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust/../../../🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs:138)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/⚙️plugin-runtime/📦️packages/🦀️rust/../../../🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🦀️.rs:138:60
    |
138 |         arguments: row.get("arguments").cloned().unwrap_or(serde_json::Value::Null),
    |                                                            ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these enums
    |
  3 + use semio_framework_pack_json::Value;
    |
  3 + use semio_plugin::plugin_app_close_prelude::Value;
    |
help: if you import `Value`, refer to it directly
    |
138 -         arguments: row.get("arguments").cloned().unwrap_or(serde_json::Value::Null),
138 +         arguments: row.get("arguments").cloned().unwrap_or(Value::Null),
    |
```
