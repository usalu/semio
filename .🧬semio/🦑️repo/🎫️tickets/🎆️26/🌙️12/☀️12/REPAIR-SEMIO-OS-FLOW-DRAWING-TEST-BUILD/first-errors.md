# 🩹 First Errors of `semio-os-flow-drawing` (tests)

Workspace `Cargo.toml`, revision `tree-20261212T1200`, checked on g1-server at 2026-12-12T19:11:15Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-mcp-consent -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge -p semio-os-flow-geometry -p semio-os-flow-vcs-laws -p semio-os-flow-vcs -p semio-os-flow-mesh -p semio-os-flow-contract -p semio-os-flow -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm -p semio-os-flow-wasm-domain -p semio-os-flow-drawing -p semio-os-flow-host-laws -p semio-os-flow-host-session -p semio-os-flow-host-source -p semio-os-flow-host-read-authoring`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/📦️packages/🦀️rust/../../🧪️tests/🔬️drawing-kernel/🦀️.rs:411)

```text
error[E0433]: cannot find module or crate `usvg` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/📦️packages/🦀️rust/../../🧪️tests/🔬️drawing-kernel/🦀️.rs:411:52
    |
411 |         let tree = usvg::Tree::from_str(&visible, &usvg::Options::default()).unwrap();
    |                                                    ^^^^ use of unresolved module or unlinked crate `usvg`
    |
    = help: if you wanted to use a crate named `usvg`, use `cargo add usvg` to add it to your `Cargo.toml`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/📦️packages/🦀️rust/../../🧪️tests/🔬️drawing-kernel/🦀️.rs:411)

```text
error[E0433]: cannot find module or crate `usvg` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/📦️packages/🦀️rust/../../🧪️tests/🔬️drawing-kernel/🦀️.rs:411:20
    |
411 |         let tree = usvg::Tree::from_str(&visible, &usvg::Options::default()).unwrap();
    |                    ^^^^ use of unresolved module or unlinked crate `usvg`
    |
    = help: if you wanted to use a crate named `usvg`, use `cargo add usvg` to add it to your `Cargo.toml`
help: consider importing one of these structs
    |
  2 + use crate::neural::Tree;
    |
  2 + use neural_engine::Tree;
    |
help: if you import `Tree`, refer to it directly
    |
411 -         let tree = usvg::Tree::from_str(&visible, &usvg::Options::default()).unwrap();
411 +         let tree = Tree::from_str(&visible, &usvg::Options::default()).unwrap();
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/📦️packages/🦀️rust/../../🧪️tests/🔬️drawing-kernel/🦀️.rs:412)

```text
error[E0433]: cannot find module or crate `usvg` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/📦️packages/🦀️rust/../../🧪️tests/🔬️drawing-kernel/🦀️.rs:412:63
    |
412 | ...   tree.root().children().iter().map(|node| match node { usvg::Node::Path(path) => path.data().segments().count(), _ => 0 }).sum()
    |                                                             ^^^^ use of unresolved module or unlinked crate `usvg`
    |
    = help: if you wanted to use a crate named `usvg`, use `cargo add usvg` to add it to your `Cargo.toml`
```
