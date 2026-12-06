# Derive-root migration: missing `semio-framework-value` dependency

## Root cause
`value_derive::FromValue/ToValue` emit `::semio_framework_value::...` unless `#[value(crate = "...")]` is given (`🧰️framework/🔨️modules/🌱️value/✨️derive/⚙️expansion/🦀️.rs`, `container_crate_path`). `semio-framework-value-derive-root` only re-exports derives and traits; it does not provide the `::semio_framework_value` path. No crate uses `#[value(crate = derive_root)]`, so the end state is: every crate using the derives with the default path depends on `semio-framework-value`.

## Fixes
- `semio-hub-stdio-catalog-projection`: added `semio-framework-value = { workspace = true }` (120x E0433 in the 85 min wasm build).
- `semio-hub-space-operations` (`🌎️hub/🧩️compositions/🪐️space/⚙️engine/🪐️space/⚙️engine`): same dependency added; `🦀️.rs:381` derives `value_derive::FromValue` with the default path. Not in the PDF closure, not compile-checked.

## Cross-check
Every Cargo.toml under `🌎️hub/` and `✏️s/🔌️plugins/🗄️stdio/` with a `semio-framework-value-derive` dependency but no `semio-framework-value` was listed (20). Resolving each crate's `[lib] path` source tree, only the two above derive directly in their own lib tree; the rest have no derives in their tree, or the derives belong to nested crates that were checked separately (csv, space, stdio, catalog hits come from sub-crate sources).

## Verification
`repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --target wasm32-wasip2 -p semio-hub-stdio-pdf-component` (manifest `🌎️hub/Cargo.toml`): Finished, 0 errors, 105 min cold (809 units compiled).
