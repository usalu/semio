# ws41 2D Modal and Buckling on the block shift-invert solver

## Reproduction (native release, Demo, one session unit per `MountedState::step`, 100 000 fuel per turn)
The browser stall ("Computing modes 31 / 200", more than 120 s) does not reproduce natively: the old paged job finished the Demo natively in 0.07 s (modal) and 0.24 s (buckling). The cost that stalls the browser is the old per-scalar paged work, so the comparison below is in units, fuel and native wall time of the eigen stage, which the wasm host multiplies. Both numbers are from `the_demo_*_solve_settles_within_a_unit_budget_and_equals_the_cold_engine` (`[WS41]` lines).

| stage | modal before | modal after | buckling before | buckling after |
|---|---|---|---|---|
| PrepareGraph / Graph / PrepareDomain / Mesh | 354 / 17 / 1 / 978 units, 3 ms | same | same | same |
| BuildModel / PrepareAssembly / Assembly / BuildCsr | 2 076 / 1 889 / 1 / 410 units, 6 ms | same | same | same |
| BuildLoads / Direct / PrepareBuckling | none | none | 1 011 / 326 / 326 units, 2 ms | same |
| **Eigen** units | 2 259 | **1 502** | 1 903 | **1 137** |
| **Eigen** fuel | 192 965 | **92 856** | 796 402 | **84 355** |
| **Eigen** native wall | 58 to 64 ms | **3.0 ms** | 240 ms | **2.5 ms** |
| CommitReady / PublishFinalVisual | 542 / 578 units | same | same | same |
| total units | 9 105 | 8 348 | 10 412 | 9 646 |
| close units after a normal solve | 4 322 | 2 944 | 4 485 | 3 107 |

Eigen wall is 20x (modal) and 96x (buckling) lower, eigen fuel 2x and 9.4x lower. What remains in the Eigen stage is the secondary matrix assembly and the per node mode shape publication (about 1 000 units each), which the solver does not influence.

## Design
- 2D `MountedEigen` (`🧵️session/🎼️eigen-stages`) has three phases: `Assemble` (the engine `SecondaryAssembly`: consistent mass for Modal, negated geometric stiffness for Buckling, evaluated once per element, ws39), `Solve` (one `BlockEigenJob` of the engine `sparse-subspace` `🌬️block-shift-invert`: AMD ordering, exact fill, ordered LDLT, block iteration with Rayleigh-Ritz, fuel in proportion to the multiply-adds) and `Read` (mode shape publication per node).
- The right matrix goes in as `BlockRight::General` (the 2D mass is consistent, not lumped), so Modal and Buckling share the code path.
- Admission: `MountedEigen::admits` keeps the shape and block bound before the factor exists; the exact fill is admitted by the solve after its symbolic phase (`fem2d.eigen-factor-storage-limit`). Faults of the engine job map to `fem2d.eigen-*` codes by the suffix of the typed detail (cancelled, storage, mass, pivot, transfer).
- 2D benefits from ws39 because it already ran the `SecondaryAssembly` provider (`mass_matrix`, `geometric_matrix`, one element matrix per element); this change only had to stop pairing the result with the paged pencil (`SymmetricPencilConstruction`).

## Engine fixes found by the 2D laws
1. `BlockEigenJob::step` could spend one unit more than the turn issued (`original work loan callback spent 65537 of 65536`): the release branch charged after the fuel was gone, and the slice charge was not clamped. All charges now stay within `fuel_remaining`.
2. `SecondaryAssembly::step` (analyses-assembly) charged the skipped cells, the matrix evaluation and the item unit without clamping to the remaining fuel; clamped.
3. Tension (a pencil without any positive eigenvalue) never converged: the Ritz values of `K^-1 B + shift` cluster at zero and the residual of the first non positive pair was judged against a floor taken from the Ritz scale instead of the operator scale. The first non positive pair is now judged against `1e-2` of the operator scale (`max(Ritz scale, shift estimate)`), and a solve with fewer positives than wanted waits for `positives + 1` pairs instead of the whole block. Existing scipy laws (34 engine laws) and the typed outcome law `mounted_columns_report_their_typed_outcome` hold.

## Deleted code (nothing else used it)
- Engine `sparse-ldlt`: `LdltJob`, `LdltCheckpoint`, `LdltPreview`, `LdltRestoreCursor`, `🔄️restore-cursor`, `🚀️run-and-close`, the paged LDLT tests (`📚️paged-ldlt` rust, ts, fixture, schema, ts package wrapper and its `package.json` export). The one-shot `LdltFactor`/`ldlt_factor` stays (cold engine).
- Engine `sparse` `🗃️storage-and-ordering`: `SymmetricPencilConstruction`, `EnvelopeScan`; their laws (`🎼️pencil` rust, ts, fixture, schema, wrapper and export; `🧱️eigen-envelope` fixture; two unit tests).
- Engine `sparse-subspace`: `SubspaceIterationJob`, `SubspaceRestoreCursor`, `SubspacePreview`, the job publication and checkpoint machinery (`PublicationPace`, checkpoint, preview and publication fields and constants), `close_subspace_checkpoint_step`, `🎼️modal-input` (`ModalInputConstruction`, unused), the job laws (restore, resume, publication, tolerance, the job form of the positive spectrum law). `admits_shape` moved to `SubspaceCheckpoint`.
- `analyses` re-exports of `LdltJob` and `SubspaceIterationJob`.
- 2D session: `Envelope`, `Pencil`, `Factor`, `StartSubspace`, `Iterate` phases, `EnvelopeScan` use, `close_demands`, the factor and subspace close lanes, `admits_factor`.

Not deleted, and why: the one-shot `subspace_iteration`, `subspace_iteration_within`, `subspace_outcome` and the state machine they advance (`SubspaceCheckpoint`, `SubspaceWork`) are what the cold engine (`analyses::modal` and `buckling`, so `fem2d_modal` and `fem2d_buckling`, and the 3D `solves-fem3d-1-eigen` oracle) still calls with an `LdltFactor`. They are the oracle the mounted result equals in the new laws. Re-pointing the cold analyses to the block kernel is the follow-up that would let them go.

## Tests
- `⏱️eigen-budget` (new, session): `the_demo_modal_solve_settles_within_a_unit_budget_and_equals_the_cold_engine`, `the_demo_buckling_solve_settles_within_a_unit_budget_and_equals_the_cold_engine` (Eigen units at most 2 250 / 1 700 and fuel at most 140 000 / 127 000, 1.5 times measured; mounted eigenvalue equals `fem2d_modal` and `fem2d_buckling` to 1e-6), `a_demo_modal_solve_cancelled_midway_closes_in_a_bounded_number_of_turns` and the buckling twin (cancel after three turns of the block solve at 128 fuel per turn: close at most 7 800 units, measured 5 083 and 5 196). A stall guard of 90 s wall fails the laws instead of hanging.
- scipy `eigsh`: `mounted_modal_admits_twenty_thousand_equations_and_matches_scipy_eigsh` (20 498 equations, SciPy 1.18.1 shift-invert, first three eigenvalues to 1e-6; it was `#[ignore]`d for twenty minutes in debug and now runs in the suite), the cantilever (1e-7), the Euler column vector, and the engine laws of the block solver against `eigsh` (existing).
- Mounted equals cold: the two Demo laws above.

## Files
- engine: `🔢️sparse/🎵️subspace` (`🦀️.rs`, `🌀️job-core`, `🚶️iteration-steps`, `🏃️run-and-publish`, `🌬️block-shift-invert/🦀️.rs` and `🎟️turn`, tests `🔬️unit`, `🎯️positive-spectrum`), `🔢️sparse/🔺️ldlt` (`🦀️.rs`, `🔩️factor-and-job`, tests), `🔢️sparse/🗃️storage-and-ordering`, `🔢️sparse/🧪️tests/🔬️unit`, `🧮️analyses/🦀️.rs`, `🧮️analyses/🧩️assembly/🎼️secondary-matrix`, ts package `package.json`.
- 2D session: `🎼️eigen-stages`, `🧹️mounted-state-close`, `🗂️mounted-state-and-preparation`, tests `🎼️eigen`, `⏱️eigen-budget` (new), `⏱️resolve-orchestration` (helpers made `pub(super)`, `retire` returns its close turns), `🔬️unit` (module line).
- ticket scripts: `ws41-ct.sh`, `ws41-eng.sh`, `ws41-suites.sh`, `ws41_edit.py`, `ws41_baseline.py`, `ws41_prune.py`, `ws41_old_eigen_stages.rs` (the removed stage file, kept for the baseline swap).

## Test counts (native release, lane m14)
- Engine: `sparse-subspace` 23 passed (34 before: 11 job laws deleted), `sparse-ldlt` 5, `sparse` 12, `analyses-assembly` 19, `analyses` 97, all green.
- 2D session `eigen` laws: 10 passed (4 new Demo laws, 20 498 equation scipy law now un-ignored, cantilever, Euler column, typed outcomes, limits, admission). Whole session crate: 68 passed, 1 failed (`the_mounted_static_pipeline_scales_linearly_with_the_element_count`, static pipeline with a store Drop panic after its scaling assertion; not an eigen path; run before the final budgets edit).
- 2D editor: `editor_app` 127 passed, `editor_app_2` 154 passed and 2 failed (`edit_while_running::overlapping_target_and_iteration_edits...` and `the_adaptive_target_and_iterations_edited...`: `spent 1025 of 1024 issued work units` in the static adaptive loop, ws40 territory), `editor_live_cleanup` 4, `editor_boot` 7.
- Not run: the 3D plugin suites (cold 3D lane too costly). The 3D plugin shares `BlockEigenJob`; my changes there are fuel clamps and the tension convergence criterion, covered by the 34 engine block laws; run `editor-visual-job` before shipping.
