# 🩹 First Errors of `semio-os-flow-host-session` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-server at 2026-12-24T09:41:38Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-flow-vcs -p semio-os-flow-mesh -p semio-os-flow-contract -p semio-os-flow -p semio-os-flow-artifact-nodes -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm -p semio-os-flow-wasm-domain -p semio-os-flow-drawing -p semio-os-flow-host-laws -p semio-os-flow-host-edits -p semio-os-flow-host-session -p semio-os-flow-host-invocation -p semio-os-flow-host-source -p semio-os-flow-host-read-authoring -p semio-os-flow-host-read -p semio-os-flow-host-receiving -p semio-os-flow-host -p semio-os-flow-host-preview-status -p semio-os-flow-host-core -p semio-os-flow-host-node-facts -p semio-os-flow-preview -p semio-os-flow-operators`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../🚦️eval-status/🦀️.rs:221)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../🚦️eval-status/🦀️.rs:221:20
    |
221 |         let cases: serde_json::Value = serde_json::from_str(include_str!("status-cases.json")).unwrap();
    |                    ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these crates
    |
217 +     use protocol::serde_json;
    |
217 +     use semio_framework_value::serde_json;
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../🚦️eval-status/🦀️.rs:221)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../🚦️eval-status/🦀️.rs:221:40
    |
221 |         let cases: serde_json::Value = serde_json::from_str(include_str!("status-cases.json")).unwrap();
    |                                        ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these crates
    |
217 +     use protocol::serde_json;
    |
217 +     use semio_framework_value::serde_json;
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../🚦️eval-status/🦀️.rs:229)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../🚦️eval-status/🦀️.rs:229:25
    |
229 | ...   let actual: serde_json::Value = serde_json::from_str(&project_flow_status_json(&snapshot, &remaining, &case["evaluation"].to_...
    |                   ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these crates
    |
217 +     use protocol::serde_json;
    |
217 +     use semio_framework_value::serde_json;
    |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../🚦️eval-status/🦀️.rs:229)

```text
error[E0433]: cannot find module or crate `serde_json` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🎞️session/../🚦️eval-status/🦀️.rs:229:45
    |
229 | ...   let actual: serde_json::Value = serde_json::from_str(&project_flow_status_json(&snapshot, &remaining, &case["evaluation"].to_...
    |                                       ^^^^^^^^^^ use of unresolved module or unlinked crate `serde_json`
    |
    = help: if you wanted to use a crate named `serde_json`, use `cargo add serde_json` to add it to your `Cargo.toml`
help: consider importing one of these crates
    |
217 +     use protocol::serde_json;
    |
217 +     use semio_framework_value::serde_json;
    |
```
