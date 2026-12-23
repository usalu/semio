# 🩹 First Errors of `semio-os-flow-artifact-nodes` (tests)

Workspace `Cargo.toml`, revision `tree-20261222T1200`, checked on g1-m16 at 2026-12-22T22:09:45Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge -p semio-os-flow-geometry -p semio-os-flow-vcs-laws -p semio-os-flow-vcs -p semio-os-flow-mesh -p semio-os-flow-contract -p semio-os-flow -p semio-os-flow-artifact-nodes -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm -p semio-os-flow-wasm-domain -p semio-os-flow-drawing -p semio-os-flow-host-laws -p semio-os-flow-host-session -p semio-os-flow-host-invocation -p semio-os-flow-host-source`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🧪️tests/🔬️unit/🦀️.rs:2)

```text
error[E0432]: unresolved imports `semio_os_flow_artifact_nodes::ephemeral`, `semio_os_flow_artifact_nodes::host`, `semio_os_flow_artifact_nodes::Outgoing`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🧪️tests/🔬️unit/🦀️.rs:2:63
  |
2 | ...s, digest, ephemeral, host, outputs, ports, reconcile, settle, Answer, Applied, Context, Event, Intent, Outgoing};
  |               ^^^^^^^^^  ^^^^ no `host` in the root                                                        ^^^^^^^^ no `Outgoing` in the root
  |               |
  |               no `ephemeral` in the root
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🧪️tests/🔬️unit/🦀️.rs:139)

```text
error[E0433]: cannot find module or crate `neural_engine` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🧪️tests/🔬️unit/🦀️.rs:139:24
    |
139 |     let mut registry = neural_engine::ColdOwner::new(neural_engine::Registry::new());
    |                        ^^^^^^^^^^^^^ use of unresolved module or unlinked crate `neural_engine`
    |
    = help: if you wanted to use a crate named `neural_engine`, use `cargo add neural_engine` to add it to your `Cargo.toml`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🧪️tests/🔬️unit/🦀️.rs:139)

```text
error[E0433]: cannot find module or crate `neural_engine` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🧪️tests/🔬️unit/🦀️.rs:139:54
    |
139 |     let mut registry = neural_engine::ColdOwner::new(neural_engine::Registry::new());
    |                                                      ^^^^^^^^^^^^^ use of unresolved module or unlinked crate `neural_engine`
    |
    = help: if you wanted to use a crate named `neural_engine`, use `cargo add neural_engine` to add it to your `Cargo.toml`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🧪️tests/🔬️unit/🦀️.rs:140)

```text
error[E0433]: cannot find `operators` in `semio_os_flow_artifact_nodes`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🧪️tests/🔬️unit/🦀️.rs:140:35
    |
140 |     semio_os_flow_artifact_nodes::operators::register(&mut registry);
    |                                   ^^^^^^^^^ could not find `operators` in `semio_os_flow_artifact_nodes`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🧪️tests/🔬️unit/🦀️.rs:144)

```text
error[E0433]: cannot find module or crate `neural_engine` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🧪️tests/🔬️unit/🦀️.rs:144:21
    |
144 |         let input = neural_engine::ColdOwner::new(typed::<neural_engine::Dictionary>(&case["input"]));
    |                     ^^^^^^^^^^^^^ use of unresolved module or unlinked crate `neural_engine`
    |
    = help: if you wanted to use a crate named `neural_engine`, use `cargo add neural_engine` to add it to your `Cargo.toml`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🧪️tests/🔬️unit/🦀️.rs:147)

```text
error[E0433]: cannot find module or crate `neural_engine` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🧪️tests/🔬️unit/🦀️.rs:147:30
    |
147 |                 let output = neural_engine::ColdOwner::new(output);
    |                              ^^^^^^^^^^^^^ use of unresolved module or unlinked crate `neural_engine`
    |
    = help: if you wanted to use a crate named `neural_engine`, use `cargo add neural_engine` to add it to your `Cargo.toml`
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🧪️tests/🔬️unit/🦀️.rs:158)

```text
error[E0433]: cannot find `host` in `semio_os_flow_artifact_nodes`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🧪️tests/🔬️unit/🦀️.rs:158:51
    |
158 |         let found = semio_os_flow_artifact_nodes::host::intents(&word(&case["node"]), &case["outputs"]);
    |                                                   ^^^^ could not find `host` in `semio_os_flow_artifact_nodes`
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🧪️tests/🔬️unit/🦀️.rs:171)

```text
error[E0433]: cannot find `controls` in `semio_os_flow_artifact_nodes`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🔗️artifact-nodes/🧪️tests/🔬️unit/🦀️.rs:171:51
    |
171 | ...   let facts = semio_os_flow_artifact_nodes::controls::Facts { listing: &listing, descriptor: descriptor.as_ref(), owns: flag("o...
    |                                                 ^^^^^^^^ could not find `controls` in `semio_os_flow_artifact_nodes`
```
