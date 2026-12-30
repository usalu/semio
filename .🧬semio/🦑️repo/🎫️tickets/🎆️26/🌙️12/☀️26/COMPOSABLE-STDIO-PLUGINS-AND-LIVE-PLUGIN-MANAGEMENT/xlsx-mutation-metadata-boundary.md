# XLSX mutation metadata boundary

The active WASI scan measured the mutation package at 418,791 bytes, 40 files and 6,081 lines. The canonical edit planner owns mutation payloads and inverses, so moving the planner itself requires a vocabulary boundary. Dynamic-array metadata planning is independent of the mutation enum; it now belongs to the path dependency `semio-s-artifact-stdio-xlsx-base-dynamic-metadata`, with the existing planner consuming its receipt and planning functions. The move removes approximately 25 KB and 333 lines from the mutation compilation unit, so further decomposition is required to meet the source policy.

The targeted Cargo check was queued for machine capacity and cancelled before it could independently rewrite the shared lock. The coordinator must include the new package in the batched lock before a locked check can run. Capacity friction was reported as blocker g1-m11-1033. Existing mutation and array tests exercise this unchanged metadata behavior; the split itself introduces no new feature.

## Completed source decomposition

The mutation crate now delegates dynamic metadata, style translation, array-format custody, calculation-property planning, and shared-string editing to five domain-owned packages. Array custody receives cell edits through an explicit planner interface. The WASI closure is 322,739 bytes, 36 files, and 4,584 active lines, against the authored 327,680 / 36 / 4,608 identity limit. Each extracted owner is below the default budget.

The language-independent owner fixture and Bun/SQLite boundary comparison passed: one test, 15 assertions, run 20261229T180901905Z-68251-mrdu2l. Pure manifest inspection verified path dependencies and inherited workspace declarations. Rust compilation and mutation-law tests await the coordinator's batched shared lock and managed Cargo run.
