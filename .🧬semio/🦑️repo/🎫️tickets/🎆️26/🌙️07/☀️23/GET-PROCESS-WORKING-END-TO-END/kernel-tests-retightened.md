# 🔒 Kernel tests re-tightened

Answers the five "Must be re-tightened" items of `kernel-test-audit.md`. Base for short paths: `🧰️framework/🔨️modules/🧊️3d/📐️brep/`. Fixture: `⚙️engine/🧪️tests/🧫️fixtures/⏱️operation-jobs/🔣️.json`.

## 1. Differential sag bound
- Wrong: volume tolerance was widened by `DEFLECTION * total area`, but planar faces have no chord error.
- Fix: `🛠️operations/🔀️boolean/🧪️tests/🔬️differential/🦀️.rs:120-121` sums only the area of faces whose `surface_kind != Plane`; `DEFLECTION` stays 0.01 and the base 3% tolerance is untouched.
- Evidence: `semio-framework-3d-brep-boolean` (differential matrix included) exit 0 in `🗑️generated/kernel-retighten-suites.txt`. Not done: a rerun of the matrix with the old flat 3% bound to count failures.

## 2. `grid-pattern-box-two-by-two-overlapping` faces 6
- Wrong: fixture line 34 asserted 14 faces, i.e. unmerged coplanar pieces of one cuboid.
- Fix (product): a boolean result now merges its coplanar planar faces, `🛠️operations/🔀️boolean/⏳️resumable-boolean-job/🦀️.rs:440` calls `merge_coplanar_planar_faces`. That function (`🛠️operations/🧱️primitives/🦀️.rs`, `boundary_loops` at :449) now keeps holes as inner loops. The fixture asserts `faces: 6`.
- Evidence: `engine-tests` exit 0 (volume 24.5, area 52.5, 6 faces, parry3d oracle one 3.5x3.5x2 cuboid).

## 3. `circular-pattern-box-four` faces: 18, not the audit's 14
- The audit's 14 missed the hole. Four pinwheel blocks leave the central 1x1 square uncovered: 12 outer walls + 4 hole walls + 2 caps (outline 12 sides, one hole each) = 18 faces. Volume 30 and area 78 agree (2 x 15 + 24 x 2 ... outer 20 + hole 4 perimeter, height 2).
- Fix: same merge as item 2, so 32 -> 18. New law `fused_pinwheel_merges_coplanar_pieces_into_holed_caps` (`🛠️operations/🔀️boolean/🧪️tests/🔬️differential/🦀️.rs:369`) asserts 18 faces, two caps with (12-side outer, 1 hole), volume 30, area 78 for every fold order.
- Evidence: boolean exit 0, engine-tests exit 0.

## 4. Unit brackets
Cause of the ~100x: the unit total of a boolean includes its result validation (one unit per same-parameter sample, 17 plus refinements per coedge), and that validation walked the whole session body (target, tools, earlier cut, dead arena slots) although `issues_scoped_to_new_solids` discarded every finding about pre-existing solids. Measured on the compound cut: whole body 12241 units over 240 live coedges (9121 of them same-parameter), 54 live faces versus the 14 of the result.

Fix:
- `💡️queries/✅validation/🦀️.rs:831-835` new `BodyValidationJob::step_scoped(body, budget, scope)`; `step` is `step_scoped(.., None)`. Loop, valence, tolerance, pcurve, same-parameter and topology collection walk only the reached ids (`probe_*` now take the scope).
- `🛠️operations/🔀️boolean/⏳️resumable-boolean-job/🦀️.rs` `BooleanJob` keeps `reach` (the result's `ReachSet`) and uses it in both `step_budgeted` and the funded `step`.
- Regression `scoped_validation_units_follow_the_result_and_not_the_arena` (`🛠️operations/🔀️boolean/🧪️tests/🔬️unit/🦀️.rs:536`): same issues, scoped units under a third of whole-body units.
- Fixture: windows replaced by exact, deterministic pins (`min == max`, as the other cases) with a `unitsBasis` note: split 80 (nested tessellation + classify chunks + one 32-unit convex-hull job per side, was 60-100), compound-cut 6170 (was 37679-62799, measured 16265 before scoping), circular 11013 (was 92404-154008), grid-separated 4981 (was 33615-56025), grid-overlapping 4666 (was 42492-70820). Remaining gap to HEAD's 366-611 is the per-sample validation accounting, now proportional to the result.
- Evidence: engine-tests exit 0; boolean-unit-tests new test passed in `🗑️generated/k4-unit.txt` (24 passed).

## 5. `topology-reachability` stall
Already tightened by the earlier pass: `🛠️operations/🧱️primitives/🧪️tests/🔬️topology-reachability/🦀️.rs:103` asserts `copy < need` (the quoted `next_demand(copy).copy_bytes`) before re-granting, and the post-re-grant progress assert remains. Evidence: `construction` and `construction-unit-tests` exit 0 (the crates that own the test).

## `analysis-queries` and `tessellation`
Not test targets: they are `[lib] name` entries of `semio-framework-3d-brep-analysis` and `-tessellation`, which `cargo -p` rejects ("did not match any packages"). Both real packages pass; the two bogus names were removed from `kernel-retighten-suites.sh`, which now also runs `boolean-arrangement`, at `-j 1`.

## Suite result (`🗑️generated/kernel-retighten-suites.txt`, `kernel-retighten-suites.sh`)
31 packages. 30 exit 0, including engine-tests, boolean, tessellation, analysis, queries, validation. One exit 101: `boolean-unit-tests`, only `loft_cut_by_axis_slabs_keeps_both_halves_and_their_volumes` ("imprint failed: an inner boundary lies in no region of its face"). That test was added by a concurrent edit (file mtime 08:57, after my 24-pass run at the start) together with edits to `🛠️operations/🔀️boolean/🧭️arrangement/🦀️.rs`; it fails in imprint, before validation, so it is not caused by this change. Left for its author.

## Housekeeping
A temporary `TEMPDIAG`/`VPHASE` eprintln I had put into `💡️queries/✅validation/🦀️.rs` leaked into a hub build; it is removed (no match for either in the brep tree). Scripts: `kernel-one.sh`, `kernel-two.sh`, `kernel-three.sh`, `kernel-retighten-suites.sh`.
