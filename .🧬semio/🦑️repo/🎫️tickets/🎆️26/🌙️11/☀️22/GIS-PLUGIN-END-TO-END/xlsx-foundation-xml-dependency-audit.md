# Worksheet Foundation XML Dependency Audit

The current worksheet foundation manifest directly requires `semio-s-artifact-stdio-xml`. An audit of its library root, eight path-mounted modules and two nested authored modules found real direct imports in seven root modules. These use `XmlNode`, `XmlAttr`, XML diff types, and retained children capture and source types. Removing the edge without changing those imports would break the crate.

The lower-level `semio-s-artifact-stdio-xml-schema` crate exposes the same schema snapshot and diff paths that the artifact root reexports. It is a possible direct dependency boundary, but its own manifest already has normal plugin and OS dependencies. More decisively, the foundation also normally depends on XLSX vocabulary, whose manifest independently requires the full XML artifact. Changing only the foundation edge therefore cannot remove the full XML artifact from its current normal dependency closure.

A light independent Python `tomllib` read confirmed the foundation-to-vocabulary-to-XML normal manifest path, the XLSX workspace XML package mapping and both corresponding Hub lockfile edges. The actual Rust feature-resolved compiler closure was not rebuilt or quantified in this audit. An effective deeper narrowing must examine both foundation and vocabulary source and manifests, their transitive XML type owners, and the XLSX and Hub locks; those files can affect the active Hub live-origin verification. Defer such edits while that Hub holds source cut `be1c0cccde14`. No source or lockfile changes were made, and no build was started.

## Source Paths

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-edit/sparse-swap.rs` directly imports XML `XmlNode`.
- The neighboring `authored-insertion.rs` directly imports XML diff and retained-capture types; `indexed-insertion.rs`, `candidate-slot.rs`, `swap-transaction.rs`, `retained-attributes.rs` and `indexed-attributes.rs` also import XML types.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/📦️packages/🦀️rust/Cargo.toml` has a normal `semio-s-artifact-stdio-xml = { workspace = true }` dependency. The foundation manifest also normally depends on that vocabulary crate.
