# retained2d report

## Result: Phase 1 done (design); Phase 2 not started. No source file changed; the tree is exactly as found.

Design: `retained2d-design.md` (mutation kinds, fragment mapping, resident parent, funded inverse, sealer digest, gap table, test plan, order).

## Why Phase 2 was not started
- `Puzzle2dDiff` has no `RetainedDiff` impl and `Puzzle2dMutation` no `RetainedMutation`/leaf preparations (none exist anywhere under the puzzle plugin). The funded route needs, at minimum: a `RetainedDiffApply` field router over five keyed list deltas plus five row patches, 36 leaf decision/inverse/close preparations (each ~15 quoted methods with demand/work/reply/close), a stepwise snapshot clone authority, a `Puzzle2dOneItemApply` cursor and the raster-shaped resident parent. Comparable ports (drawing: about 1400 lines for a smaller kind set; raster cursor 752 lines) put this at several thousand lines of quote-exact contract code.
- Mounting is all-or-nothing by the rule "no dual route" (every kind must be funded before the old `advance` is removed), and unmounted pieces would be dead code until step 5, which the lane rules forbid. A partial mount would leave the law red and risk the 119-test kit.
- Every verification run waits on the serialized cargo queue (s-diff reported 90+ minutes without admission), so test-first iteration over 36 kinds is not feasible in one session.
- The tree is therefore left compiling and unchanged rather than half-ported.

## Next step for a dedicated lane
Follow design section 10: start with `RetainedDiff for Puzzle2dDiff` (meta + target-region fragments) with frozen per-kind JSON cases, then node/edge families, leaves, apply cursor, and finally the single-step mount that deletes the cold `advance`. First item to verify: that `semio_framework_value::RetainedClone` on `Puzzle2dSnapshot` yields a stepwise clone authority (otherwise one must be written like `RasterSnapshotCloneAuthority`).

## Not run
The law, 2D lib 120/120, `full2`, `apply-sharing`, 3D `editor-gestures` (nothing changed, so none are affected by this lane).

## Files
Created: `T/retained2d-design.md`, `T/retained2d-report.md`. No source changes.
