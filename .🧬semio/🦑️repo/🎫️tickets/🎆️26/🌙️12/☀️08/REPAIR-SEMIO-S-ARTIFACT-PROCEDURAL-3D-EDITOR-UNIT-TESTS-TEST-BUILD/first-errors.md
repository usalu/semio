# 🩹 First Errors of `semio-s-artifact-procedural-3d-editor-unit-tests` (tests)

Workspace `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T15:08:31Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml --jobs 1 -p semio-s-artifact-procedural-3d-editor-unit-tests -p semio-s-artifact-procedural-3d-editor-config -p semio-s-artifact-procedural-3d-mode-edit -p semio-s-artifact-procedural-3d-mode-generate -p semio-s-artifact-procedural-3d-flow-eval-tick -p semio-s-artifact-procedural-3d-node-graph-edit -p semio-s-artifact-procedural-3d-delete-selection -p semio-s-artifact-procedural-3d-set-widget-input -p semio-s-artifact-procedural-3d-scale-selection -p semio-s-artifact-procedural-3d-export-document -p semio-s-artifact-procedural-3d-import-document -p semio-s-artifact-procedural-3d-editor-commands -p semio-s-artifact-procedural-3d-rotate-selection -p semio-s-artifact-procedural-3d-add-widget -p semio-s-artifact-procedural-3d-set-contributions -p semio-s-artifact-procedural-3d-navigate-graph -p semio-s-artifact-procedural-3d-transforms -p semio-s-artifact-procedural-3d-editor-commands-2 -p semio-s-artifact-procedural-3d-editor-selection -p semio-s-artifact-procedural-3d-editor-presence -p semio-s-artifact-procedural-3d-editor-panels -p semio-s-artifact-procedural-3d-editor -p semio-s-artifact-procedural-3d-retained-source-laws -p semio-s-artifact-procedural-3d-terminology`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌉️wasm/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️mounted-registry/🦀️.rs:459)

```text
error[E0433]: cannot find module or crate `semio_plugin` in this scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌉️wasm/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️mounted-registry/🦀️.rs:459:21
    |
459 |         let token = semio_plugin::DocumentStorePublicationToken::mint(OperationId(u64::MAX - 71), Generation(41), 9);
    |                     ^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin`
    |
    = help: if you wanted to use a crate named `semio_plugin`, use `cargo add semio_plugin` to add it to your `Cargo.toml`
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌉️wasm/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️mounted-registry/🦀️.rs:460)

```text
error[E0433]: cannot find module or crate `semio_plugin` in this scope
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌉️wasm/🧪️tests/🔬️laws/📦️packages/🦀️rust/../../../🔬️mounted-registry/🦀️.rs:460:65
    |
460 | ... generation: u64, base: u64| semio_plugin::DocumentStoreLivePublication::new(OperationId(operation), Generation(generation), base);
    |                                 ^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_plugin`
    |
    = help: if you wanted to use a crate named `semio_plugin`, use `cargo add semio_plugin` to add it to your `Cargo.toml`
```
