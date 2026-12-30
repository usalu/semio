# SPR and Hub catalog native source preflight

Live SPR facade SHA-256 `416672d411aefd1f005d6af2ae7b9931d290b356453bbe62ec6221aa13b6231c` has exactly one explicit `payload_reference` binding, from `protocol::payload_reference`; the grouped causal export does not repeat it. A thin scan of explicitly named root `pub use` bindings found no duplicates. This does not resolve glob exports or type-check Rust.

The restored Hub `catalog-current` source is present with SHA-256 `12261dc2e56cdd131e00cc5b70315e95dbd9688d5cab05285e3b5e991d03c1e2`. Its four exported types match its state parent reexports; the source includes the publisher, ownership fencing and retained-generation implementation, rather than a placeholder.

`spr-source-check.ts` ran the actual Rust source closure evaluator with wasm32/WASI p2 and native aarch64/macOS cfg: SPR facade resolves four files, replication facade one, and Hub state two in each target. These are source closures only; cross-crate symbol resolution, glob reexports, type checking, native compile, and runtime behavior remain unverified. No source was changed and no Cargo build was started.
