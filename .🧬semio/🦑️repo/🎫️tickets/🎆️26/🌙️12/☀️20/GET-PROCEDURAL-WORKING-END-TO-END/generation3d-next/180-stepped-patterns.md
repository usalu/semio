# 🪜️ 180: stepped patterns

Listed in `apply-all.sh` after 171; `--check` passes. Nothing compiled; no Rust or bun test run (volumes computed with manifold-3d under Node).

## Found
Primitive sources already had a stepped certified route. Other sources fell back (170/171) to one whole call. The engine already folds patterns as a resumable `BooleanFoldJob`.

## Changed
- `StagedOperation::folded` (default 0; `BooleanFoldJob` answers its operand count), `BrepOperationJob::folded`.
- `🛟️direct-route/🔄️transforms`: `LinearPattern`, `CircularPattern`, `GridPattern` drive the engine's job (the one `*_pattern_sync` drives), one united instance per turn.
- `read_pattern_count` visible to the crate; route table rows `stepped: true`.
- Tests: `🪜️stepped-patterns.rs` (+ `[[test]]`), `🔣️stepped-patterns.json`, `stepped-patterns.test.ts`.

## Limits
- One instance is one turn however large its union has become; cancel waits for it.
- Receipts cover the staged job's plan, step and output values, not the boolean's internal allocations (as all staged jobs).
- A cancelled job is dropped whole, not released through the fold's close ladder (session untouched).
- `xform.translate`, `rotate`, `scale`, `mirror`, `copy` remain whole calls.

## Reviewer, please check
Compile (construction, boolean, engine, flow brep, the new test); `units_total` across the last step; that the certified planner really refuses the notched box, else the new test sees no `brep-compute` phase; cancel count in the test.
