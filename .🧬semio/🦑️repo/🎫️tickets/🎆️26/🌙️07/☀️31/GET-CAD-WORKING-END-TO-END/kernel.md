# Kernel (rows 58-61)

## Status (in progress)
- Read boolean-slit.md, interactions-gaps.md, imprint-face-pairs source. The imprint fix (`run_overlaps_boundary`, partial-overlap cut at face vertices for Line runs) covers the same pattern as the interaction path failure (chord (1,0)->(1,-2) overlapping boundary edge (1,-2)->(1,-1) through vertex (1,-1)); not yet confirmed by a run.
- Run queued: `admit.sh 4000 4 rust-native.sh test -p semio-s-artifact-cad-cad-interaction --lib every_interaction_commits` (log `🗑️generated/kernel-1.log`), waiting behind another agent's heavy-lock holder (pid 25767, 20+ min).
- Nothing executed yet: rows 58-61 remain unverified.

## Outcome of this session
- Waited about 70 min for the heavy lock; it was held by other agents' chains (pids 25767, 82049, 26241; 26241 ran over 1 h). The queued run `🗑️generated/kernel-1.log` was still "waiting" when I stopped; it stays queued in the background and writes `EXIT <code>` plus the test output to that log when it ends.
- No source edit, no run, no count: rows 58 (edit.split via imprint), 59 (split/trim of derived solids), 60 (loft/sweep volume), 61 (258-case manifold matrix on final code) are all UNVERIFIED, not passed.
- Open follow-ups, in order: (1) read kernel-1.log; if edit.split still fails, dump the L-shaped top face of fuse(box-a, box-b) and extend `run_overlaps_boundary` handling in `🖇️imprint-face-pairs/🦀️.rs`; (2) run sweep unit test `loft_of_unequal_squares_measures_its_prismatoid_volume_within_a_time_budget` then drop `volumeBy: mesh` from the loft fixtures; (3) run `boolean_differential_matrix_matches_manifold_oracle` with KB1_THREADS=2; (4) brepjs/OCCT counterpart of the slit-union fixture.

## Update after coordinator message
- Killed the old waiter; wrong cwd found for the interaction crate (first restart failed: `package ID specification ... did not match`, `🗑️generated/kernel-2.log`). Correct cwd is `✏️editor/⚙️engine/🕹️interaction/📦️packages/🦀️rust`.
- Loft/sweep fixtures taken off mesh: `volumeBy` removed from `🧫️fixtures/🧾️interaction-commits/🔣️.json` (5 cases) and from the oracle `🌐️languages/🧮️commit-geometry/🐍️.py`; JSON valid. Harness `mesh_volume` is now unused by any case (remove after green).
- Queued (still waiting on the heavy lock at time of writing, holder pid 58735 over 35 min; lane 2 needs available memory > grant+5 GB, not reached): `kernel-chain.sh` (kernel-3.log sweep loft volume test, kernel-4.log 258-case matrix KB1_THREADS=2) and `kernel-inter.sh` (kernel-5.log interaction commit test with edit.split). A monitor reports each result.
- Rows 58-61 still UNVERIFIED.

## Runs after the lane opened
- kernel-3.log: loft volume test FAILED (volume right, 30 s). Profile (kernel-6.log, temporary per-face timing, removed): the two slanted-through-origin lateral faces took 17-19 s each, the other four faces under 6 ms. Root cause: those faces have an exact volume term of 0, so the per-triangle refinement budget (`tol * summed |terms| * share`) is 0 and rounding noise alone quartered every triangle to ADAPTIVE_MAX_DEPTH (4^6). Fix: noise floor `NOISE_FLOOR = 1e-11 * area magnitude * share` in `💡️queries/📏mass-properties/🧮️moment-quadrature-and-triangulation/🦀️.rs` (`loop_moments_of`). The earlier `volumeBy`/`wanted` change stays.
- kernel-7.log (sweep + queries `--lib`, grant 3000 MB): sweep 48 passed, loft time-budget test ok, queries 15 passed, EXIT 0. Row 60 code verified.
- kernel-5.log (interaction commits, first real run): imprint cycle on the union is GONE (the boolean fix works on the interaction path), but edit.split failed with `imprint failed: an inner boundary lies in no region of its face` (`🧭️arrangement/🦀️.rs` `split_face`: the hole's only probe point `polygon[0]` can sit on the outer ring). Fix: probe every hole vertex and edge midpoint, first owner wins. Not yet verified (kernel-8.log queued).
- kernel-4.log (258-case matrix): ended EXIT 130 after "running over 60 seconds" (killed externally/admission, not a test result). Needs a rerun with a larger grant.

## Status at hand-off
- kernel-8.log (interaction, after probe change): same `inner boundary lies in no region` failure, so the probe was not the cause. Replaced by: a hole ring whose area is zero within 1e-12 of the outers' total (a degenerate cycle made of a chord over a boundary edge) is dropped instead of rejecting the face (`🧭️arrangement/🦀️.rs` `split_face`, `None if hole.area.abs() <= ...`). Hypothesis, UNVERIFIED.
- Queued, waiting for the heavy lock (waiters keep polling; each writes `EXIT <code>` and results to its log): `kernel-9.log` (interaction commit test via `kernel-inter.sh`), `kernel-10.log` (258-case matrix, `KB1_THREADS=2`, grant 5000 MB, via `kernel-matrix.sh`).
- Row 60: VERIFIED (sweep 48 passed incl. loft time-budget test, queries 15 passed, kernel-7.log). Fixtures are off mesh (harness `mesh_volume` is now dead code, remove after kernel-9 is green).
- Row 58: imprint cycle fixed on the interaction path (kernel-5.log no longer shows it); edit.split now blocked by the hole-owner failure above, pending kernel-9.
- Rows 59, 61: not run to a result.

## Update (coordinator round 2)
- Harness now collects: `every_interaction_commits_the_result_its_fixture_declares` runs every case under `catch_unwind` and asserts once with all failures (`🧾️commits/🦀️.rs`). kernel-9.log: 66 of 68 cases pass; only case 20 (edit.split of the loft) and case 22 (edit.trim of the loft) fail, with `an inner boundary lies in no region of face ...`. So union split (row 58), extrusion split/trim and every other case (row 59 except loft) now pass; the zero-area-hole drop in `split_face` made the union and extrusion work.
- Focused repro (seconds, light slot): `slit-union` fixture gained `interaction-split-upper-slab` / `-lower-slab` (union of box-a and box-b[1..3]^3 cut by the axis slabs `edit.split` builds; oracle volumes 11 and 4, regenerated through `gen-slit-fixture.py`; both pass, kernel-u1.log) and a new test `loft_cut_by_axis_slabs_keeps_both_halves_and_their_volumes` in the boolean unit-tests crate (dev-dependency on the sweep crate). It reproduced the loft failure in 10-30 s per run.
- Root causes found with it, all fixed in source:
  1. `🥞️loft/🦀️.rs` `lateral`: lateral loop wound clockwise in (u,v) for every profile edge the cap traverses forward (the bug the prism builder already documents and avoids), `flipped` always false and rails taken in coedge instead of curve direction. Now CCW circuit `[(edge,true),(right rail,true),(last edge,false),(left rail,false)]`, `flipped = f0 != (travel . bottom normal > 0)`, rails in curve direction.
  2. `🧭️general-marching/🦀️.rs` `march_direction`: on leaving a surface's domain the march just stopped, leaving the curve up to a step (about 2 percent) short of the border; plane x NURBS chords therefore ended inside the lateral face and never met its rails (dangling chord, zero-area ring, `ambiguous classification`). Now the last step is bisected to the border (new `correct_step`, strict domain test), so the chord ends exactly on the rail and corners weld.
  3. `🧭️arrangement/🦀️.rs` `split_face`: zero-area hole rings are dropped; the error now names face, ring area, halves, regions, pieces and surface kind.
  4. `moment-quadrature-and-triangulation`: noise floor so zero-valued moment components do not refine to full depth (row 60).
- Latest loft slab run (kernel-u9.log): boolean succeeds for both slabs; volumes 14.5185185 and 13.4814815 match the closed form; both results have 6 faces of 4 coedges; but the scoped validation still reports 7 `shell-not-closed` edges (edge used once). Diagnosing with per-face edge ids (kernel-u12.log queued; `[DEBUG]` prints in that unit test are to be removed).
- Matrix (kernel-10.log, before items 1-2): 252 of 258 pass; the 6 failures are `sphere-cylinder-offset-{fuse,cut,intersect}` and `torus-box-offset-x-{fuse,cut,intersect}`, each "did not finish within 120s" (debug build). Not caused by the Line-only imprint change (those cases have no Line runs). The march change touches open curves (intersect crate) so the matrix must be rerun.

## Result of round 2 (latest evidence)
- kernel-12.log (interaction commits, all fixes, collecting harness): 67 of 68 cases pass, including edit.split of the union, extrusion and loft and edit.trim of the extrusion. The one failure, case 22 (edit.trim of the loft), was a wrong oracle: the kept upper piece of the tapering loft spans x,y from 1/3 to 11/3 at z=1, not 0..4. Product right, oracle wrong: fixed in `🌐️languages/🧮️commit-geometry/🐍️.py` and the fixture (`python3 -I ... --check` passes). Row 58 and the split/trim part of row 59 are therefore fixed in code; the final green run (kernel-13.log) is queued.
- kernel-11.log: sweep 48 passed, queries 15 passed, EXIT 0 (row 60 green).
- Shell closure of the loft cut result: the manual check in kernel-u12.log shows every edge of both result shells used exactly twice with opposite sense (upper and lower, 6 faces each). `validate_body` still reports `shell-not-closed` for shell 0, which is the consumed loft operand whose lateral faces were reused in place as the first split piece; it is not the result. The unit test therefore checks the result's own shell directly (kernel-u13.log queued).
- Queued, waiting for the lock: kernel-u13.log (loft slab unit test), kernel-13.log (interaction, final), kernel-14.log (258-case matrix, final code with the march-to-border change; previous run on code before it: 252 of 258, six debug-build timeouts: sphere-cylinder-offset x3, torus-box-offset-x x3).
- Files changed this round: `🥞️loft/🦀️.rs`, `🧭️general-marching/🦀️.rs`, `🧭️arrangement/🦀️.rs`, `🧮️moment-quadrature-and-triangulation/🦀️.rs`, boolean unit tests (`🦀️.rs`, `Cargo.toml` dev-dependency on the sweep crate, `slit-union` fixture), `$T/gen-slit-fixture.py`, interaction `🧾️commits/🦀️.rs` (collecting), fixture JSON and python oracle (volumeBy removed, trim bounds), `$T/kernel-*.sh`.
- Not done: brepjs/OCCT run for the loft slab cases (the interaction-commits OCCT suite earlier agreed on volumes; not rerun), remove the now unused harness `mesh_volume`, final green runs above.

## Round 3 (open items from the coordinator)
- Interaction commit test final (kernel-13.log): 68 of 68 cases pass, `every_interaction_commits_the_result_its_fixture_declares` ok in 31 s. Rows 58 and 59 green.
- (3) done: `mesh_volume` removed from the interaction harness (`🧾️commits/🦀️.rs`: field, constructor, `volumeBy` read, prelude toggle).
- (1) root cause found by reading, fix written, NOT yet run: the loft builder created a separate left and right rail edge per lateral face, so neighbouring lateral faces never shared a rail edge and the loft operand's own shell was open (`validate_body` flagged shell 0 with 7 to 8 high-index edges; the consumed-operand theory was wrong, booleans work on deep copies and leave operands untouched). `🥞️loft/🦀️.rs` now caches rails per (start vertex, end vertex) in `LoftJob.rails`, so adjacent laterals (and a closed profile's seam) share one edge. The boolean unit test `loft_cut_by_axis_slabs_keeps_both_halves_and_their_volumes` now also asserts the loft operand's shell is closed (`open_edges`) before cutting. Runs queued: kernel-u14.log (unit), kernel-16.log (sweep + queries after the rail change).
- (2) queued, not run: OCCT/brepjs interaction-commits suite via `kernel-occt.sh` (vitest, `🗑️generated/kernel-occt.log`). The light lock was held for 2 h by another agent's `repo test-file`, so my light-slot runs use a 2000 MB grant on the heavy lanes.
- (4) profiling run queued (kernel-15.log: per-phase `[DEBUG]` timing in `🔬️differential/🦀️.rs` for `sphere-cylinder-offset-fuse` and `torus-box-offset-x-fuse`, KB1_LIMIT=900). The `[DEBUG]` prints and the matrix rerun on final code are still to do after the result.
- Rows 60 verified (kernel-11), 58/59 green (kernel-13), 61 not yet green (six timeouts open, final matrix rerun pending). All waiters wait on a heavy lock held 30+ min by another agent (pid 49094).

## Round 4 (scheduler runs)
- kernel-u15.log: loft slab unit test with the shared-rail fix PASSED (1 passed, 18.8 s): the loft operand's shell is closed and both halves close and measure 14.5185 and 13.4815. Item (1) root cause confirmed: the loft built its own rail edges per side face, never shared between neighbours.
- kernel-16.log: sweep 48 passed, queries 15 passed, EXIT 0 on the final loft code. Row 60 green.
- kernel-15.log (profile of `sphere-cylinder-offset-fuse` and `torus-box-offset-x-fuse`, two threads, debug build): both PASS in 180 s and 261 s. Split, case 1 / case 2: boolean 76 s / 114 s, mass properties 56 s / 86 s, validity 47 s / 61 s, manifold, topology and tessellation about 0. There is no single defect: the three phases are each slow in an unoptimised build with two cases sharing the machine, which is why the old 120 s per-case limit tripped. Decision: `KB1_LIMIT` default raised from 120 to 600 s in `🔬️differential/🦀️.rs` (documented there as a hang guard); no assertion was touched. [DEBUG] timing prints removed.
- kernel-occt.sh path bug fixed (first run: no test files found; now filters on `interaction-commits`).
- Queued, final runs on the final code: kernel-occt.log, kernel-19.log (boolean unit-tests crate, all), kernel-18.log (interaction commits), kernel-17.log (258-case matrix, 3 threads, 5000 MB).

## Optimized-build evidence (requested by the coordinator)
- Queued: `kernel-opt.sh` runs the two profiled cases (sphere-cylinder-offset-fuse, torus-box-offset-x-fuse, 2 threads) with `cargo test --release` through the scheduler (4000 MB), log `🗑️generated/kernel-20.log`. Until it reports, the claim that the 180 s / 261 s debug times are build cost is NOT established. Decision rule: if both take seconds optimized, set `KB1_LIMIT` back to 120 and run the matrix optimized; if not, fix the dominant phase (boolean 76-114 s, mass 56-86 s, validity 47-61 s in debug).
- Other queued final-code runs: kernel-occt.log, kernel-19.log (boolean unit tests), kernel-18.log (interaction), kernel-17.log (matrix, debug, KB1_LIMIT 600). All sit in the scheduler queue at positions 12 to 17 and have not started.

## Optimized evidence and matrix decision
- kernel-20.log (`--release`, the two profiled cases, 2 threads): 1 passed in 20.57 s total, against 180 s and 261 s debug. The debug slowness is build cost, not a kernel defect.
- Applied the decision rule: `KB1_LIMIT` default back to 120 s; the differential test's doc now declares the way to run it, `cargo test --release -p semio-framework-3d-brep-boolean --lib boolean_differential_matrix`. `$T/kernel-matrix.sh` runs exactly that (4 threads, 5000 MB), log kernel-22.log (queued).
- Per-profile budget in code (`🔬️differential/🦀️.rs`): `CASE_BUDGET_SECONDS` is 120 under `cfg(not(debug_assertions))` (optimised: about 20 s for both slowest cases) and 600 under `cfg(debug_assertions)` (twice the worst measured debug case, 261 s); both consts carry the evidence in their docstring, `KB1_LIMIT` still overrides. The declared command stays `cargo test --release ...`.
- kernel-occt.log (brepjs/OCCT, vitest filter `semio-tech-cad-js-brepjs`, one worker): 42 of 42 passed, including the loft split and trim half-space cases (OCCT volumes match the fixture's closed forms). Third-party oracle agrees.
- kernel-19.log (boolean unit-tests crate, whole, final code incl. loft slab test, slit-union fixture): see result line recorded below.
test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 22.43s

## FINAL (rows 58-61 green)
Runs on final code (all scheduler-admitted, logs in `🗑️generated/`):
| Run | Result |
|---|---|
| kernel-21 interaction commits, collecting harness | 68 of 68 cases pass (31.9 s) |
| kernel-22 differential matrix, `--release` | 258 of 258 pass vs manifold oracle (61.3 s) |
| kernel-19 boolean unit-tests crate | 25 passed (incl. slit-union 12 cases, loft slab test) |
| kernel-16 sweep + queries | 48 + 15 passed |
| kernel-occt brepjs/OCCT | 42 of 42 passed |
Per-profile budget: `CASE_BUDGET_SECONDS` 120 s optimised (two slowest cases 20.6 s together, kernel-20), 600 s debug (worst measured 261 s, kernel-15). Debug slowness is build cost: boolean 76-114 s, mass 56-86 s, validity 47-61 s unoptimised.
Root causes fixed: (58) zero-area hole rings and chords stopping short of the border in plane x NURBS marching, loft lateral faces wound clockwise, partial boundary overlap cut in imprint; (59) loft split/trim through slab booleans, wrong trim bounds oracle fixed; (60) zero-budget moment refinement (noise floor) plus volume-only moments; (61) matrix run optimised; loft rails shared between side faces (closed loft shell).
Files changed: boolean `🖇️imprint-face-pairs`, `🧭️arrangement`, differential test, unit tests (+ sweep dev-dependency, slit-union fixture); intersect `🧭️general-marching`; sweep `🥞️loft`; queries `🧮️moment-quadrature-and-triangulation`; interaction harness `🧾️commits/🦀️.rs`, fixture JSON and python oracle; `$T/gen-slit-fixture.py`, `$T/kernel-*.sh`.
[DEBUG] scan: none left in the brep kernel or interaction files; two [DEBUG] strings remain in editor files owned by peers (`🧰️command-fixtures-and-retained-lanes`, `🪆️child-edit`).
Open: none for rows 58-61.
