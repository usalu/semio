# S-3D-fill report (audit items 6 and 7)

## Verified claims
- `fill-revalidation` finish: `from_value(to_value(object))` per scene object and per placement, plus `puzzle3d_next_object_label` scanning every peer per placement: confirmed (O(P x N) plus serde per object).
- `builder-preparation::label_peers`: rebuilt the whole peer list through serde on every accepted placement (O(N + P) serde per placement, O(P^2) per run), and `label_catalog_snapshot` re-encoded the kind catalogs per placement: confirmed.
- Same pattern in `fill-run`: `fill_run_ops` (object to document object) and `fill_run_placements` (document object to engine object): confirmed and fixed. `brush/` has no round trips.

## Changes
- `puzzle3d_next_object_label` oracle kept untouched; new `Puzzle3dLabelIndex` beside it (snapshot crate, exported): per-kind count, first-labeled root, max number, unlabeled count and memoised catalog label. `push` and `next_label` are O(1); `pop_unlabeled` withdraws a retracted placement.
- New `fill/🏷️fill-labels`: `FillLabels` (base indexed once, appended placements synced lazily so retractions are withdrawn), typed `fill_document_object` / `fill_engine_object` replacing the JSON detour (scale goes through `Puzzle3dScale::from_value` on the one scale value only).
- `fill_run_ops` now takes the precomputed label; `FillRunJob` keeps `labels`, catalog snapshot built once per run; revalidation uses `FillLabels` and pushes each placement as a labeled peer. `label_peers` removed.
- Behaviour note: the old code silently dropped peers whose scale was malformed; the index counts every kind-carrying peer. `fill_document_object` still refuses a malformed scale, so such a placement still faults the op encode.

## Tests (`🧪️tests/🔬️unit/🏷️fill-label-laws`)
- 20000-peer synthetic set (7 kinds, unlabeled, empty, custom-root, numbered, kindless) with index vs scan compared on 64 first and every 97th step.
- Placements with random retractions: `FillLabels` equals the scan over base + appended.
- Typed conversions equal the serde detour for none, scalar and vec3 scale; malformed scale refused.
- Existing fixtures and laws untouched.

## Verification status
- Coordinator compile failure fixed: `FillLabels::index_base` now takes `impl IntoIterator<Item = &EngineSceneObject>`; callers pass `.iter()` (the `FixedOwnerVec` has no contiguous slice).
- `native-tests.sh` on `⏳️precompute/📦️packages/🦀️rust/Cargo.toml --lib` (log `🗑️generated/s3d-fill/t4.log`): the lib compiled with no error in the fill or snapshot sources; the run stopped on test-target errors that are not mine: `BRUSH_CACHE_VANISHED_SLACK` inaccessible and private `vortex_targets` in `⏳️precompute/🧪️tests/🔬️unit/🦀️.rs` (s3d-brush CostLaws, `collision-engine` visibility).
- The fill laws live in the session package test `precompute-fill`. The run `--manifest-path ✏️editor/🎟️session/📦️packages/🦀️rust/Cargo.toml --features testkit --test precompute-fill` (log `🗑️generated/s3d-fill/t6.log`) sat at scheduler position 6 for over an hour and has NOT produced results. The new label laws and the unchanged fixture laws are therefore not yet confirmed green.

## Final result
`precompute-fill` (session package, `--features testkit`, log `🗑️generated/s3d-fill/t6.log`): 36 passed, 0 failed, including the new label laws and the unchanged fill-run, planner and run-end laws. (The wrapper reported exit 143 after the passing summary; the test result line is `ok`.)
