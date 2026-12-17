# ws39 House Buckling: the geometric stiffness assembly

## Profile (native release, 100 000 fuel per turn, `ws34_house_eigen_stage_profile`, `FEM_PROFILE_KIND=buckling`)

Before (ws34/ws37 notes, not re-run: it was killed after more than 30 CPU minutes): House buckling never finished; the Demo spent 1 309 to 1 312 turns, 1 139 of them in `SecondaryAssembly`; closing an interrupted assembly took 11 021 turns (House), 471 (Demo).

Intermediate (ws37 copy accounting and ws38 direct static in place, element integration still per cell and the stage still a turn-spinning loop; the first run that finished):

| stage | turns | ms |
|---|---|---|
| PrepareAssembly | 780 | 39 192 |
| BuildCsr | 5 135 | 28 724 |
| Direct (ws38) | 1 111 | 2 469 |
| Buckling (geometric assembly) | 128 634 | 770 573 |
| PrepareModal / Ldlt / Subspace | 94 / 1 023 / 2 186 | 760 / 1 858 / 1 808 |
| total | 141 024 | about 13 min in the assembly alone, 170 688 804 B copy |

After:

| stage | turns | ms | copy KiB |
|---|---|---|---|
| PrepareAssembly | 780 | 39 858 | 11 655 |
| BuildCsr | 5 135 | 30 145 | 23 902 |
| Direct | 1 111 | 2 716 | 0 |
| Buckling (geometric assembly) | 56 352 | 4 126 | 92 240 |
| PrepareModal / Ldlt / Subspace | 94 / 1 023 / 2 186 | 801 / 2 006 / 2 028 | 0 |
| total | 68 742 | | 133 678 300 B (127 MiB, 6 % of the 2 GiB tenure) |

The geometric assembly went from 770 s to 4.1 s wall and from 128 634 to 56 352 turns. Demo (turns): buckling 1 309 to 570 to 573 (assembly 1 139 to 489), modal 164 to 170 to 75 to 81, unloaded 1 237 to 215, close of a superseded solve 471 to 22.

## Root causes
1. Per cell integration. `SecondaryAssembly` asked the element for one cell at a time (`mounted_geometric_stiffness_cell`). For a Tet10 each of its 900 cells re-ran the 14 point degree-5 rule (shape functions, Jacobian inverse, stress at the point) and allocated `positions.to_vec()`: 900 element integrations per element instead of one. This is the 30 CPU minutes.
2. One unit per zero cell. 600 of the 900 Tet10 cells (the cross-axis cells and the constrained rows) are zero or fixed, but each still took one step (one retained item, 8 B) and so a share of the 64 item grant of a turn.
3. Turn spin. When the per-turn item grant was spent, `step` returned `Ok(false)` without progress and the staged loop of `Fem3dNumericalChild::step` repeated it up to 65 536 times a turn: 770 s of wall for about 8 M real units.
4. Close. The close ladder treated `buckling_secondary` (and the two rejected PCG owners) as context-borrowing rungs, so a half-built second matrix retired one entry per close turn (11 021 turns on the House). Its `close_step` needs no context.
5. Demand. The unit demanded `size_of::<Self>() + 24` copy bytes of headroom, which is the whole assembly state, not what the unit writes.

## Fix
- Engine `analyses-assembly`, `🎼️secondary-matrix`: the element matrix is evaluated once per element (new phase `Matrix`, the closure now returns `Option<MatD>`; `SecondaryAssembly::mass_matrix` and `SecondaryAssembly::geometric_matrix` are the two providers), the `Cell` phase skips zero and constrained cells inside one step (fuel for the skipped cells, no item, no copy) and pushes one triplet per step. The unit demand is the 24 bytes it writes. Entry values are read at `(min, max)` as before, so the matrix stays exactly symmetric.
- 3D plugin `🎞️visual-job`: `Buckling` is a delegated stage that loops its units under the retained item grant and yields when the grant is spent (no spin); the close ladder runs the second matrix and the rejected PCG owners back to back (`borrows_context` is false while they exist).
- Cancellation is checked per unit in the new loop.

## Static reuse (task 4)
`Fem3dNumericalChild::continue_with_eigen(request)` continues a finished plain static child with a modal or buckling request over the same source: the assembled stiffness (still inside the solution owner, `take_completed_matrix`), the lumped mass and the static displacements are exactly what the eigen stages read, so it sets the stage to `BeginModal` or `BeginBuckling` and none of mesh, assembly, CSR, solve, reactions or stress recovery runs again. It refuses an unfinished child, an eigen child, another source, mode and buckling at once and a static request. The key is the child itself, which exists per model and analysis revision, so there is no cache that can go stale; the session keys on `physics_fingerprint`.
Law `a_modal_or_buckling_request_after_a_static_on_the_same_revision_skips_the_static_stages` (modal on the cantilever, buckling on the pinned column): no static stage appears in the continuation, its turns are fewer than the cold solve, eigenvalue (bit for bit) and mode shape equal the cold solve.
Not done, and why: the session still starts every request as its own job (`reconcile` allocates a new `MountedState` per request slot). The stiffness and solution are paged owners bound to the operation that built them, and the solver view to that shell's backing credit, so moving them into the next job would break the retained-work receipts; the continuation therefore needs the session to keep the same job alive across a request change, which is a change to the job lifecycle (`MountedState`, `reconcile`, `Fem3dAdaptivePasses`) and is left as the follow-up. The child law is the engine of that change.

## Laws
Engine `analyses-assembly` (19 passed): `the_secondary_matrix_turns_scale_linearly_with_the_element_count` (collection, close of an interrupted assembly and retained entries, 1 058 / 4 050 / 16 200 triangles: collected 52 205 / 206 455 / 815 510, interrupted close 9 326 / 36 290 / 146 392, ratios 3.95 and 3.95 per 4x), existing `secondary_assembly_retains_consistent_mass_in_stiffness_order` on the new provider.
Plugin `editor-visual-job` (release):
- `the_buckling_assembly_scales_linearly_with_the_tetrahedron_count` (slabs of about 1k, 4k, 16k tetrahedra, every stage with at least 200 turns below 5x per 4x, the solve and the eigen stages exempt); the static law was refactored onto the same helpers.
- `a_buckling_assembly_superseded_midway_closes_in_a_bounded_number_of_turns`.
- `the_house_buckling_solve_settles_within_a_turn_budget_and_half_the_copy_tenure`: `HOUSE_BUCKLING_TURNS_MAXIMUM` 103 200 (measured 68 742, 1.5x), copy at most half of the tenure (measured 6 %), first factor positive and finite.
- Demo budgets re-derived: `DEMO_EIGEN_TURNS_MAXIMUM` 2 000 to 870 (573 x 1.52), `UNLOADED_TURNS_MAXIMUM` 1 900 to 330 (215 x 1.53), `SUPERSEDE_CLOSE_TURNS_MAXIMUM` 710 to 33 (22 x 1.5); the laws print `[WS39]` lines.
- `a_modal_or_buckling_request_after_a_static_on_the_same_revision_skips_the_static_stages` (modal-buckling).

## Test counts
- Engine `semio-s-fem-analyses-assembly` (release): 19 passed.
- `editor-visual-job` (release): 74 passed, 2 failed, 3 ignored. Both failures belong to the in-flight ws38 direct static default, not to this change: `the_house_free_system_displacements_match_scipy_spsolve` (free system 43 338 against 65 073 equations) and `adaptive::the_mounted_loop_watches_every_load_case_and_refines_on_the_envelope` (pass 1 tetrahedra 2 817 against 2 826). Every House law passes, ws37's `the_house_modal_and_buckling_publications_copy_a_bounded_amount_per_turn` included.
- `editor-session` and `editor` suites: not run to completion. The cold release build of the session crate (about 270 crates of the editor closure) advanced by about six crates per half hour on the contended machine and was stopped after more than four hours; neither crate links the changed engine code except through `editor-visual-job`, whose release suite is the one above. Run `ws39-ct.sh 3d <log> semio-s-artifact-fem-3d-editor-session --release` (and `semio-s-artifact-fem-3d-editor`) on a quiet machine.

## Files
- engine: `✏️s/🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧩️assembly/🎼️secondary-matrix/🦀️.rs`, `.../🧪️tests/🔬️unit/🦀️.rs`.
- plugin `🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🎞️visual-job/`: `🪜️solve-step/🍓️staged-step/🦀️.rs` (delegated `Buckling`), `.../🎼️modal-and-publication-stages/🦀️.rs` (loop, `continue_with_eigen`), `.../🧮️solve-and-recovery-stages/🦀️.rs` (`BeginPcg` to `BeginSolve`, ws38 leftover that blocked the build), `🪜️solve-step/🥦️close-ladder/🦀️.rs`, tests `⏱️settle`, `⏱️eigen-budget`, `🎵️modal-buckling`, `🎯️direct-static` (`TURN_FUEL` leftover of ws38 replaced by its value).
- scripts in this ticket: `ws39-ct.sh`, `ws39-eng.sh`.

## Follow-ups
- The geometric assembly collects both triangles (about 300 items per Tet10); collecting only the upper triangle would halve its turns but needs the conversion to mirror, as the primary free expansion does.
- Session level static reuse (above).
