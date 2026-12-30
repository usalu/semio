# Scoped cache maintenance diagnostics admission

The cache ledger command kernel opened the diagnostics partition unconditionally through the root command custody wrapper before dispatching maintenance. Consequently a Cargo-only GC or dependency-generation dedupe waited for the unrelated diagnostics fixed image.

Explicit selections consisting only of unit-cache, compile-cache-rust, rust-tmp and cargo-closure for GC, or dependency-generations for dedupe, now retain command lease custody without opening root diagnostics. Other selections retain the prior path. The collector continues to acquire its own image reader, Cargo collector claim, and per-target guards. Dry runs use the same path without mutating targets. The selection policy is schema-backed; the fixture test compares it with a SQLite oracle.

The reported parked lane was left untouched. The focused live-source Bun suite passed (2 tests, 34 assertions), and the TypeScript parser reported no syntax errors. A real dry run selected promoted snapshot 10ae2a09b62b because another promotion was in flight; it reached the old diagnostics wait and was cancelled cleanly. End-to-end validation awaits promotion of this change.
