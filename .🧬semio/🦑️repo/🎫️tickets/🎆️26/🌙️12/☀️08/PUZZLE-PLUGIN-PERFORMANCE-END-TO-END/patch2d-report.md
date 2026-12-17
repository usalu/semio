# patch2d report

## Done
- `S2/🧬️schema/🔺️diff/🧳️retained/🦀️.rs`
  - Funded `retained_row_patch!` for `Puzzle2dTargetRegionPatch` (7 fields), `Puzzle2dKindCompatibilityPatch` (3 fields), `Puzzle2dNodePatch` (14 scalar fields) and `Puzzle2dEdgePatch` (14 fields).
  - The meta wrapper became the macro `refusing_patch_apply!`. It validates once that an unfunded field is absent, and refuses with `Ready(progress,false)` otherwise.
  - Used for meta (`kind_compatibility`), `Puzzle2dNodeApply` (`handles` delta needs the list editor) and `Puzzle2dEdgeApply` (`source`).
  - Target region and kind compatibility use `RetainedPatchDiffApply` directly.
  - Re-exports added in `S2/🧬️schema/🔺️diff/🦀️.rs`.
- Tests: `S2/🧬️schema/🔺️diff/🧪️tests/🧬️retained/🦀️.rs`. Helpers are now generic over row and patch. New `funded_law` checks, per fixture case: exact grants (denied grants change nothing), funded post equal to the JSON oracle and to cold `apply_diff_cold`, refused fragments leave the post untouched, and cancellation before every preflight turn leaks nothing (`terminal_is_empty`).
- Fixtures: `🧫️fixtures/🔣️.json` gained `nodes`, `edges`, `targetRegions` and `kindCompatibility` cases, including large-text cases and refused cases (node handles, edge source).
- `◻️2d/Cargo.lock` was refreshed by cargo (the lock was stale because of another lane's manifest edits).

## Framework gap (not fixed, outside lane)
`retained_row_patch!` generates a `Fields` struct with internal fields `source`, `result`, `retirement`, `flight`, `phase`, `payload`, `row`, `closing`. A row field with one of those names fails to compile (E0124). `Puzzle2dEdge.source` hits this, so edge `source` rewrites are refused (unfunded). Fix: rename the macro-internal `source` field (e.g. to `origin`). Then the edge wrapper can be dropped and `source: Text` added to the field list.

## Not done
- Handle patch (`Puzzle2dHandlePatch`) and the `handles` / `nodes` / `edges` / `target_regions` / `kind_compatibility` list deltas: they need the list editor (lane retained2d-9).
- The `kind_compatibility` and node `handles` refusals remain.

## Gates
| Gate | Result |
|---|---|
| 2D `retained-diff` crate | 10 passed, 0 failed (`g4.log`) |
| 2D unit lib and `apply_sharing` | see the final message / `g5.log` |

Logs are in `T/🗑️generated/patch2d/`; delete them at ticket close.

## Final gate results
- 2D unit lib (`-p semio-s-artifact-puzzle-2d-unit-tests --lib`, `g6.log`): the only failure is the known `original_node_emission_publishes_and_undoes_with_exact_receipts` (see the result line in `g6.log`).
- 2D `semio-s-artifact-puzzle-2d-v1 --lib` (includes `apply_sharing`, `g5.log`): 9 passed, 0 failed.
