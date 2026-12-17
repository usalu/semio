# SQLite Binary64 Column Ownership Stage

The staged change moves all 40 physical FloatColumn layouts unchanged from the SQLite snapshot module to the existing SQLite projection owner. The snapshot imports the same named constants. The DDL, table ordinals, row reader, scalar reconstruction, validation and public model types are untouched. This avoids introducing a callback boundary while providing source headroom.

The stage checks exact declaration text and paths, and pinned rustfmt parsed all three prospective Rust files. A separate standalone pinned-rustc program checked every column width and index across all 40 layouts. Native and WebAssembly source analyzers report model 249,132 → 229,812 bytes and projection 79,489 → 99,198 bytes; longest prospective path is 190 UTF-8 bytes. The stage is not mounted and no Cargo build has run.
