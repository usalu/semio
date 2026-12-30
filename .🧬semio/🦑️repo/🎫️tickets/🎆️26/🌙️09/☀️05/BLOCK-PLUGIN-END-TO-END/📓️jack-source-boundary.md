# Trinity Jack editor source boundary

Grouped the three document transfer/example command components into `🎮️commands/🗂️transfer/🦀️.rs`, and the three artifact/catalogue/inspection panel components into `📌️panels/🦀️.rs`. The mirrored crate mount reexports each original public module name; their bodies are unchanged. The six old component files were removed. The manifest, features, DSL, and wire formats are unchanged.

The repository Rust source-closure scanner in WASI configuration reports 32 files, 218,752 bytes and 3,579 active lines, down from the previously measured 36 files (run `20261229T205355915Z-42799-3uvyti`; ticket script `🧪️jack-source-closure.ts`). Rustc syntax-only AST parsing succeeds for each grouped file and the actual crate root (`20261229T205411750Z-43888-l2v8t5`, `20261229T205417766Z-44257-f8v7bq`). This is not a typecheck or managed build; the managed formatter was capacity-queued and cancelled.
