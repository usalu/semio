# XLSX retained-store source paths

The `102ed73be0cb` Stdio snapshot could not resolve the retained-store crate's source modules. Its package root used `../../../selection.rs` and `../../../numeric-insert.rs`, which leave retained-store and point to nonexistent files under mutations. Both actual source owners live inside retained-store, beside the newly added `dispatch.rs`. The two mounts now use `../../selection.rs` and `../../numeric-insert.rs`; exports and implementations are unchanged.

A scoped static scan of XLSX mutation package lib roots found no other missing explicit path targets. `repo limits` for the retained-store package returned zero violations. This does not substitute for the full WASI admission or compilation. No Cargo was run.
