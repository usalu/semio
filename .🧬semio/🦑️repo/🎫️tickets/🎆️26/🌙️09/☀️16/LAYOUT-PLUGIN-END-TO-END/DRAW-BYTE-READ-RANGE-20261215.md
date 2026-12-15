# Draw Drawing Editor Tool: ByteReadRange Errors

- `ByteReadRange` (`🧰️framework/🔨️modules/🌱️value/📦️paged/📖️read/🎟️.rs`) never lost `byte_len`/`read_bytes`. They are `ByteReadSource` trait methods, implemented for the range; the type has no inherent methods. No lost version needed restoring (the only `.cache/f/lost` hit was an unrelated pdf file).
- Cause: the `transient_root!` macro in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📣️macros/🌱️wp1-window/🦀️.rs` (`decode_pack_from_source`) called `byte_len`/`read_bytes` as methods without the trait in scope at the expansion site (E0599 at the draw `transient` file).
- Fix: macro now calls `$crate::__value::ByteReadSource::byte_len(..)` / `::read_bytes(..)` fully qualified.
- Other callers: no other macro uses this pattern; framework callers import the trait.
- Result: `repo cargo ... check -p semio-s-artifact-draw-drawing-editor-tool` exits 0. Outputs: `🗑️generated/claude-1214/draw-check1.txt`, `draw-check2.txt`.
