# wHHyN73 Cargo Audit

The existing `wHHyN73/l/cargo-prototype-00.jsonl` has terminal `{reason: build-finished, success: false}`. Its complete compiler-message stream has exactly three error diagnostics, all E0004 for `process3d_edit_store` on store-preparation `🦀️.rs` lines 28, 54 and 63: both `SetIsolated` and `AddContributions` are absent. No other package reports a compiler error in that stream; downstream packages prevented from compiling remain unproved.

The `semio-plugin-decl-clipboard-staging` package emitted a non-fresh compiler-artifact event containing wasm prototype rlib and rmeta paths. This proves that package compiled in this pass, not that the full Process editor or browser passed. Other named variants in Process Rust were surveyed; no independently stale exhaustive consumer was established. No build or source edit was performed.
