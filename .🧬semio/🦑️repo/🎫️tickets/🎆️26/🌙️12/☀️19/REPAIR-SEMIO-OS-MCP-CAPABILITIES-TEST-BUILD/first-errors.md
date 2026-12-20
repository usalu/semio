# 🩹 First Errors of `semio-os-mcp-capabilities` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T1200`, checked on g1-m07 at 2026-12-19T14:34:40Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-mcp-process-arena -p semio-os-mcp-shell-channel -p semio-os-mcp-server -p semio-os-mcp-compiled-components -p semio-os-mcp-frame-projection -p semio-os-mcp-schema -p semio-os-mcp-catalog -p semio-os-mcp-warm-ingress -p semio-os-mcp-wire -p semio-os-mcp -p semio-os-mcp-http-transport -p semio-os-mcp-port -p semio-os-mcp-hub-pair -p semio-os-mcp-probe-document -p semio-os-mcp-tools-inference -p semio-os-mcp-consent -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧰️capabilities/../🔎️search/🧪️tests/🔬️quick/🦀️.rs:227)

```text
error[E0277]: `&mut NonEmptyVec<WindowKindDefinition>` is not an iterator
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧰️capabilities/../🔎️search/🧪️tests/🔬️quick/🦀️.rs:227:27
    |
227 |             for window in &mut app.window_kinds {
    |                           ^^^^^^^^^^^^^^^^^^^^^ `&mut NonEmptyVec<WindowKindDefinition>` is not an iterator
    |
    = help: the trait `Iterator` is not implemented for `NonEmptyVec<WindowKindDefinition>`
help: the trait `IntoIterator` is implemented for `&NonEmptyVec<T>`
   --> 🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface/🎛️modes-and-non-empty-vec/🦀️.rs:91:1
    |
 91 | impl<'a, T> IntoIterator for &'a NonEmptyVec<T> {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = note: required for `&mut NonEmptyVec<WindowKindDefinition>` to implement `Iterator`
    = note: required for `&mut NonEmptyVec<WindowKindDefinition>` to implement `IntoIterator`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧰️capabilities/../🔎️search/🧪️tests/🔬️quick/🦀️.rs:249)

```text
error[E0277]: `&mut NonEmptyVec<WindowKindDefinition>` is not an iterator
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧰️capabilities/../🔎️search/🧪️tests/🔬️quick/🦀️.rs:249:27
    |
249 |             for window in &mut app.window_kinds {
    |                           ^^^^^^^^^^^^^^^^^^^^^ `&mut NonEmptyVec<WindowKindDefinition>` is not an iterator
    |
    = help: the trait `Iterator` is not implemented for `NonEmptyVec<WindowKindDefinition>`
help: the trait `IntoIterator` is implemented for `&NonEmptyVec<T>`
   --> 🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface/🎛️modes-and-non-empty-vec/🦀️.rs:91:1
    |
 91 | impl<'a, T> IntoIterator for &'a NonEmptyVec<T> {
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = note: required for `&mut NonEmptyVec<WindowKindDefinition>` to implement `Iterator`
    = note: required for `&mut NonEmptyVec<WindowKindDefinition>` to implement `IntoIterator`
```
