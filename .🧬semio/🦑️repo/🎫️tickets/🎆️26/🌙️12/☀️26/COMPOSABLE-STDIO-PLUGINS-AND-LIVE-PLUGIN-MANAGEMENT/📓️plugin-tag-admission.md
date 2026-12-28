# Plugin tag admission and ordering

The portable tag fixture contains one manifest without a tags field, case outputs under `ids`, admission vectors and identifiers spanning UTF-8 and UTF-16 ordering. The Rust fixture now follows those wire shapes.

The Rust manifest derives previously accepted arbitrary tag arrays through serde and packed-value decoding. One bounded checker now admits an optional list of at most 256 distinct lowercase ASCII alphanumeric and hyphen-separated identifiers, each at most 256 bytes. Serde uses a field decoder. Packed values use the semantic validation hook and controlled decoding accounts for validation work. Rust tests compare both decoding paths and controlled decoding with the shared admission vectors and limits read from the schema.

The TypeScript selector now sorts encoded UTF-8 bytes, matching Rust strings and the independent byte-order oracle. Direct execution of the production TypeScript checker and selector agreed with Ajv on all fixture admissions, schema boundaries and four group selections.

The exact Rust checker and selector were extracted verbatim and compiled through `repo capacity run` with run `20261226T205323038Z-21107-gpieg8`. The isolated binary passed both portable selection and bounded-admission tests under run `20261226T205704120Z-34195-m2fauh`. The extracted fixture preceded the three added hyphen and Unicode cases. The full manifest crate test and controlled decoder regression still require a Cargo run. A focused `repo limits` query reported eight missing source mounts elsewhere in the live workspace, including value arc-custody tests and the WGPU widget kit cursor modules.


The repeated `repo limits` check reports these missing mounted module files under `🧰️framework/🔨️modules`

- `🌱️value/♻️retirement/🔗️arc-custody/📦️original/🧪️tests/🦀️.rs`
- `🖱️ui/🎯️targets/🧊️wgpu/🪀️widgets/🧰️kit/📏️glyph-cursor/🦀️.rs`
- `🖱️ui/🎯️targets/🧊️wgpu/🪀️widgets/🧰️kit/📷️fit-cursor/🦀️.rs`
- `🖱️ui/🔤️typography/🧩️component/📏️glyph-packing-measure-and-kerning/🧪️tests/🦀️.rs`
- `🖱️ui/🔤️typography/🧩️component/🖼️glyph-rasterization/🧪️tests/🦀️.rs`
- `🗣️dsl/🧬️schema/🫴️receiving/🎟️work/🧪️tests/📥️bank/🦀️.rs`
- `🗣️dsl/🎟️work/🧪️tests/📥️bank/🦀️.rs`, mounted twice by owned-receiving intrinsic and work test files
