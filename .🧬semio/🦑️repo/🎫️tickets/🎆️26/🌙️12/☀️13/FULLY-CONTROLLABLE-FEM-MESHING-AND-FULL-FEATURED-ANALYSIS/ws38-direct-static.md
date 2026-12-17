# ws38 Direct static solve (SolverKind honoured end to end)

## Measurements (native release, 100 000 fuel per turn, constant clock, `ws38_direct_versus_iterative_profile`)
The setting was already `FemSolver::Direct | Iterative` (default Direct) in schema, command, panel and SQLite; the mounted children ignored it and always built PCG. Numbers, same drive, Static request:

| model | solver | total turns | solve turns (BeginSolve+PreparePcg+Pcg or Direct) | solve wall | close turns | peak heap |
|---|---|---|---|---|---|---|
| 3D Demo | Direct | 64 | 2 | 3-7 ms | 21 | 1 MiB |
| 3D Demo | Iterative | 153 | 91 (64 PreparePcg + 27 Pcg) | 306-696 ms | 30 | 1 MiB |
| 3D House (run 1, 65 073 eq. mesh) | Direct | 9 086 | 1 111 | 2.1 s | 126 | 172 MiB |
| 3D House (run 1) | Iterative | 27 689 | 19 714 (4 757 + 14 957) | 39.1 s | 880 | 140 MiB |
| 3D House (run 2, mesh changed by others) | Direct | 8 555 | 924 | 2.0 s | 120 | 163 MiB |
| 3D House (run 2) | Iterative | 25 540 | 17 909 | 42.7 s | 848 | 135 MiB |
| 2D Demo (resolve fuel law) | Direct | 8 938 units | 14 027 fuel | | | |

Solve phase on the House: 17.7x fewer turns, 18-21x less wall; the whole House drive is 3x fewer turns. The Demo solve is 45x fewer turns. 2D mounted static pipeline (1 005 and 4 151 elements): Direct 678 and 2 792 turns, ratio 4.1 for 4.13x elements (linear). Decision: the default stays Direct (schema default, `SolverSettings::default`); Iterative is the selectable fallback and the answer to the typed `*-direct-storage` fault (exact fill beyond `MOUNTED_EIGEN_OWNER_BYTES`).

## Design
- Trait `StaticSolution` + `StaticVisualScalar` in engine `semio-s-fem-sparse` (`🤝️numerical-protocol`): `visual_scalar`, `visual_progress`, `take_completed_matrix`. `PcgJob` implements it (its `PcgVisualScalar` is gone, replaced by the shared type).
- `DirectSolve` kernel and `DirectSolveJob` (host turn) in engine `semio-s-fem-sparse-subspace`, folder `🎯️direct-static` beside `🌬️block-shift-invert`: phases CopyMatrix, CopyRhs, Adjacency, Order (`MinimumDegree`), Permute, Symbolic (exact fill vs storage limit, typed `Storage` fault before allocation), Numeric (`OrderedLdl`), Solve (width-1 block solve), Residual (`b - Kx`, relative to `|b|`), Done. Work-budgeted slices, fuel = work / `BLOCK_WORK_PER_FUEL`, cancellation per slice. It keeps the paged stiffness and right-hand side (for the modal/buckling handoff and the close) and publishes displacement and residual per free equation in the original numbering. Faults: `DirectFault::{Input, Storage, Pivot, Numerical, Cancelled}`. A system without free equations is solved at once. `visual_progress` reports `(phase, phase count, relative residual, tolerance, converged)`.
- `Sparse` of `block-shift-invert` became `pub(crate)` so the two kernels share it; the gather/permute steps are repeated next to each other (BlockEigen also permutes the right matrix).
- 3D plugin visual-job: stage `BeginPcg` -> `BeginSolve` (branches on `solver_settings(doc).solver`), new delegated stage `Direct` (progress stage `fem3d.statics`), field `direct`, `Fem3dNumericalChild::{solution, solution_of, solution_mut, solved_scalar}`; every read of the static solution (reactions, node scalars, member/stress recovery, adaptive, buckling reference, modal handoff, progress) goes through `StaticSolution`. Close lane 6 closes `direct` before `subspace` (no lane renumbering). Failure codes `fem3d.numerical-direct-{input,storage,pivot,numerical,unconverged,residual-exceeded}`.
- 2D plugin session: `MountedStage::Direct` after `Pcg`, `direct` field, `stage_direct` (same convergence readout and residual gate as `stage_pcg`), `reaction_step`/`member_force`/estimate/buckling/visual sync read `StaticSolution`, close phase 7 closes `direct`, `fem2d.direct-*` codes. New dependency `semio-s-fem-sparse-subspace` (workspace and session Cargo.toml). `SolverKind` re-exported from both plugins' `solver-settings`.
- Controllability: schema/snapshot/mutation labels (3D and 2D, six JSON files) and the mesh-panel labels now read "Direct (sparse LDLᵀ)" / "Direkt (dünnbesetztes LDLᵀ)" and "Iterative (PCG)" / "Iterativ (PCG)". The panel field `solver` (`setAnalysisSettings`), the SQLite column and the DSL (`update-analysis-settings` record is generated from the mutation schema) already carried the setting; nothing else needed.

## Tests
- Engine `sparse-subspace`: 23 passed after ws41 trimmed older tests (6 of them new in `🧪️tests/🎯️direct-static`): SciPy `spsolve` vector `🔢️sparse/🧪️tests/🧫️fixtures/🎯️direct-static/{🐍️scipy.py,🔣️.json}` (SciPy 1.18.1, 1089 equations, randomly renumbered; entrywise 1e-10, fill < 1.6x SuperLU), residual rows and stiffness handoff, trait object, singular -> Pivot, tiny storage -> Storage, NaN -> Input, zero rhs, shape refusal, empty system. `sparse-pcg` 31, `sparse` 14, `sparse-ldlt` 11, `analyses` 97, all passed (release).
- 3D visual-job (release): 76 passed, 1 failed, 3 ignored. New `🎯️direct-static`: Direct vs Iterative(1e-12) displacements agree to 1e-8 on the Demo and the House, House Direct turn budget, House Iterative budget, mechanism -> `direct-pivot`. Failing: `the_house_free_system_displacements_match_scipy_spsolve` (stale fixture, see below).
- 3D session 34 passed 1 failed (`fem3d_production_numerical_child_solves_house`: House node count 14 000 vs expected 21 754: the House mesh was changed by another agent). 3D editor: 11 + 128 + 145 + 6 + 3 = 293 passed.
- 2D session (release), last full run: 68 passed, 1 failed. The 2D eigen laws pass after ws41. Failing: `the_mounted_static_pipeline_scales_linearly_with_the_element_count`: the first two sizes (1 005 and 4 151 elements) print Direct 678 and 2 792 turns, the third (16 852 elements) panics inside the drive with the store-drop witness before any fault is printed; not diagnosed (no fault reached `drive_adaptive`'s print, so it is not a typed direct fault). 2D editor (release) 127 + 22 + 7 + 4 passed, 2 failed (`edit_while_running` adaptive laws: `original work loan callback spent 1025 of 1024`, ws40 reported them green). I then added a one-unit fuel margin to `DirectSolveJob::step` (return below 2 fuel, slice from `fuel - 1`) and clamped the charge; that last change is NOT verified: lane m11 was deleted for disk space while its rerun was building.

## Budgets re-derived by hand (15 percent over the measurement, release, constant clock)
- House Direct: solve 69 000 -> 10 500 turns (8 555 to 9 086), close 2 020 -> 145 (120-126), heap 336 -> 198 MiB (163-172). Used by `the_house_example_solves...`, the modal law and the switch law (`HOUSE_*` in `⏱️settle`).
- House Iterative (kept as its own law, `🎯️direct-static`): 31 900 turns (25 540-27 689), 1 010 close (848-880), 161 MiB (135-140).
- Demo 3D: Direct 64 turns total (Iterative 153); existing demo laws (budgets 550/200/16 000 turns) hold; the switch law now supersedes the House in `Direct` instead of `Pcg`.
- 2D Demo resolve fuel `MAXIMUM_SOLVE_FUEL` 14 000 -> 16 200 (14 027 measured).
- Scaling laws exempt `Direct` next to `Pcg` (the factor grows superlinearly by design).

## Files
Engine: `🔢️sparse/🤝️numerical-protocol/🦀️.rs`, `🔢️sparse/🔁️pcg/🦀️.rs`, `🔢️sparse/🔁️pcg/🪜️job-and-steps/🦀️.rs`, `🔢️sparse/🎵️subspace/🦀️.rs`, `🎵️subspace/🌬️block-shift-invert/🦀️.rs`, new `🎵️subspace/🎯️direct-static/{🦀️.rs,🎟️job/🦀️.rs}`, tests `🎵️subspace/🧪️tests/🎯️direct-static`, fixture `🔢️sparse/🧪️tests/🧫️fixtures/🎯️direct-static`.
3D plugin: visual-job `🦀️.rs`, `🧱️model-step`, `🧮️solver-view`, `🧾️contract`, `🪜️solve-step/{🍓️staged-step (🦀️.rs, 🧮️solve-and-recovery-stages, 🎼️modal-and-publication-stages, 🪜️adaptive-stages), 🥦️close-ladder}`, session-api, tests `⏱️settle`, `🎯️direct-static` (new), `🔬️unit`, `🪜️adaptive`; `⚙️engine/🧊️3d/⚙️solver-settings`.
2D plugin: session `🦀️.rs`, `🏗️model-build-job`, `🗂️mounted-state-and-preparation`, `🔁️mounted-state-step`, `🧹️mounted-state-close`, `🎼️eigen-stages`, Cargo.toml (workspace and session), tests `🔬️unit`, `⏱️resolve-orchestration`; `⚙️engine/◻️2d/⚙️solver-settings`.
Labels: six schema JSON files (3D/2D any, snapshot, update-analysis-settings) and `⚙️engine/🖥️app-surface/🕸️mesh-panel/🗣️labels`.

## Open items
- Stale House vector `🏠️house-scipy` (65 073 equations): the House mesh now has 41-43k equations (other agents' meshing changes), independent of the solver (Direct and Iterative free the same equations, asserted by the agreement law). Regenerate with `FEM_DUMP_HOUSE_SYSTEM` and the script once the House mesh is final.
- Adaptive law `the_mounted_loop_watches_every_load_case...`: tetrahedron counts per pass now compare to 1 % (the cut over tied element errors moves a few elements; counts also drift with the live mesher).
- A modal/buckling request now factorizes twice (static Direct, then `BlockEigenJob`); reusing the static factor in the eigen job is the next step.
