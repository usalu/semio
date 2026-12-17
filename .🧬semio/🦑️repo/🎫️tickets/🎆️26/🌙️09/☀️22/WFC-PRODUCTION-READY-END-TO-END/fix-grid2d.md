# Grid2d production fixes

Status: implemented; the full-suite test run was blocked or pending on the shared build-capacity pool when this was written (see Tests).

## Changes
1. Example switching is one undoable transaction: `setActiveExample` now emits `Emit::tool_once("load-example", ...)` with a batch of existing mutations (`example_load_mutations`: unmask, delete tiles, scalar changes, create tiles/rules/pins/masks). Identical document emits no history row.
2. New mutations `change-tile-label` (tag 14) and `change-rule` (tag 15): schema JSON, Rust payload/diff/inverse, tests, fixtures, text DSL, binary wire, graphql/proto/ts/json aggregates, oracles, python oracle, feature, mount contract, schema document index, editor commands and UI action args.
3. Artifact tree rows: tile rows get Rename / Delete; rule rows get Forbid-Allow toggle / Delete (row-activation targets dispatching those actions).
4. `change-tile-media` takes `kind` select + RGBA colour control instead of raw `mediaJson`. `WfcTileMedia2d` and `WfcPathSegment` are strict (`additionalProperties: false`, kind-conditional `oneOf` with required fields) in snapshot, create-tile and change-tile-media schemas.
5. Grid extent bounded to 128x128 (`WFC_GRID2D_MAX_EXTENT`): schema max, `resize-grid` fatal `mutation.invariant` with message, shared fixture `wfc/tests/grid2d-limits`, python oracle; the opaque `grid2d-fill-payload-capacity` fault is now the localized (en/de) `wfc.grid2d.solve.too-large` notice.
6. Fill job: masked lookups use a HashSet, payloads preallocated; grid pane `layers_json` is O(w*h) with pin map / mask set. Per-tick delta transport NOT done (payload stays full, bounded by the 128 cap).
7. Dead scaffold `standards/1/ts` removed (unreferenced); the artifact-root barrel is kept.
Symmetry skipped.

## Tests
Rust: PARTIAL. Earlier full runs compiled the schema, create-tile, diff and root crates; the only Rust failure seen was the inferences-mirror round-trip test, caused by the stale text twin (missing ChangeTileLabel/ChangeRule), since patched (re-checked after the fleet merge) and the test array extended to 9 kinds. The final full `repo cargo --parallelism=1 ... test --locked --workspace --no-fail-fast` is queued behind host capacity / fleet-join build breakage (not grid2d code); a loop retries every 15 minutes (`/tmp/claude-501/direct.sh`, log `/tmp/claude-501/g2d-direct.txt`). No passing full-suite result yet.
Non-Rust, verified: python oracle `tests/mutate-grid2d-1/py` replays 17 vectors, 0 failures; every committed JSON still parses; all 140 snapshot/mutation media objects satisfy the new strict `WfcTileMedia2d` / `WfcPathSegment` shapes (sqlite storage fixtures use a different bit encoding and are out of scope).
Other: made `Grid2dInferenceJob.failure` `pub` (was `pub(crate)` from another session) because the mask-cell cuts test crate reads it.

Latest attempt (parallelism=1, after the Cargo.lock and reserved-routes fixes): refused by the capacity gate, exit 2. cargo needs 2112 MB free but the host can give only about 658 MB above its 3276 MB floor (12450 MB held by other applications: the fleet replica 3850 MB, Claude 1373 MB, a git fsmonitor 465 MB). This is a host-memory block, not a code verdict. Real pass/fail counts are still outstanding; rerun `repo cargo --parallelism=1 --store=shared --configuration=prototype -- test --locked --workspace --no-fail-fast` in the grid2d workspace once about 5.4 GB is free.

Final status of this pass: still NOT RUN. After the Cargo.lock/arity fixes the workspace build was refused for host memory (exit 2) and then queued for hours behind other WFC builds. Fallback in place: `/tmp/claude-501/percrate.sh` (per-crate `-p`, `--parallelism=1`, lane override, shared `wfc-build-lock.sh`, retry every 5 min) writes counts to `/tmp/claude-501/g2d-percrate.txt` and raw logs to `/tmp/claude-501/g2d-crate-*.txt`. Real counts must be copied here from that file when it finishes. Compile errors seen in framework crates during that run were repo "NOT RUN (capacity)" refusals, not code errors.
