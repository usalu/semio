# 🔭️ ws27 (3D fork): mechanical stress, stepped estimate and all load cases in the mounted 3D adaptive loop (2026-12-14)

Engine API used (`semio-s-fem-analyses`, parent's part): `EstimateJob`, `zz_error_of_displacements(.., thermal)`, `zz_envelope`, envelope-based `adaptive_decision`.

## What changed
- 3D engine `🧊️3d/⚙️engine/🧊️3d/🪜️adaptive/🦀️.rs`: `estimate_pass` replaced by `estimate_job(nodes, elements, displacements, &[ThermalStrain]) -> EstimateJob` and `decide_pass(settings, pass, truncated, &model, &[&ZzError])`; re-exports `EstimateJob`, `EstimateProgress`, `EstimatePhase`, `EstimateCancelled`, `ZzError`, `AnalysisModel`, `ThermalStrain`.
- Numerical child (`🎞️visual-job`):
  - Thermal: `begin_estimate` takes the factor-weighted free thermal strain per continuum element from the solid strains the load stages already record (`element_thermal_strain`, now `pub(super)`) and hands it to the job, so the estimate measures the mechanical stress.
  - Stepped estimate: `step_adaptive_estimate` holds an `EstimateJob` in `adaptive_job`, works `ESTIMATE_ELEMENTS_PER_UNIT = 256` element units per staged unit (fuel 1 per chunk), checks cancellation every unit, `estimate_progress()` exposes done/total. The job is released by close lane 0 and counted in `terminal_is_empty`.
  - All sources: rounds per mesh pass, one numerical child per load case and combination (the other sources in document order, the displayed one last, so the published fields are the displayed ones). `adaptive_rounds`, `solving_source` (replaces `request.source` in `ResolveSourceCase`), fields `adaptive_round`, `adaptive_errors`, `adaptive_round_done`. A non-last round pushes its `ZzError` and ends (`AdaptiveRetire`); the last round decides with `decide_pass(.., all errors)` (size demands follow the envelope; history gets one entry per pass, the worst error). One source or a modal/buckling run behaves as before.
  - `new_pass(refinement, pass, round, request, errors)` now carries the request (before, a later pass silently solved the default source).
- `Fem3dAdaptivePasses` (`🔁️adaptive-pass`): `errors`, `round`, `request`; `finish` hands a finished round on (retire, same size points), `retire` creates the next child of the same pass with the shared points and the collected errors; a decided pass clears them.

## Tests (`🧪️tests/🪜️adaptive`)
`the_mounted_estimate_of_a_heated_slab_equals_the_cold_estimate`, `the_mounted_estimate_of_a_freely_expanding_solid_vanishes`, `the_mounted_estimate_reports_monotone_progress_chunk_by_chunk`, `a_cancelled_estimate_closes_to_the_exact_terminal`, `the_mounted_loop_watches_every_load_case_and_refines_on_the_envelope` (mounted history equals the cold loop's over two cases, pass 0 reports the worst single-case error, displayed fields are the displayed case's). Chunked equals one-shot bit for bit is proven in the engine (`🔭️estimate` tests); the mounted tests check the chunked result against the cold loop.

## Limits
- Rounds re-mesh the same pass once per source (cost n_sources x per pass); the history lists passes, not rounds.

## Status
Verified in lane m3 (log `ws27-3d-b.txt`): 8 of 10 adaptive tests pass, among them the heated-slab, free-expansion, two-load-case and the five pre-existing ones (cold-loop equality, budget, target, cancelled retirement, cross-axis).

The two failures were test defects: one numerical turn runs up to 65 536 staged units, so the whole estimate (a few chunks) completed inside one turn and the between-turn sample saw no job in flight. The tests now drive the child unit by unit (`advance`, using `advance_one`, now `pub(crate)`): up to 256 units per turn until the stage is `AdaptiveEstimate`, then exactly one unit (one chunk) per turn. First attempt looped forever (one unbounded turn starves stages that need a yield), hence the 256-unit bound.

Not yet verified: the rerun of those two tests (`ws27-3d-f.txt`, `-- reports_monotone cancelled_estimate`) is queued behind other agents' cargo runs on lane m3 ("Blocking waiting for file lock"). Rerun: `ws22-retry.sh 3d ws27-3d-g -p semio-s-artifact-fem-3d-editor-visual-job --lib -- adaptive`, then `ws22-run-3d.sh`.

## Update: fixture caller
The rerun (`ws27-3d-f.txt`) ran the two tests (0.63 s) and both failed only on the fixture caller's drop assertion ("requires paid terminal closure"): the tests never retired the caller. Fixed: `start` returns the bank, and a `close_all` helper closes child and solver view and calls `caller.retire(bank)`, used by both tests. The final run `ws27-3d-g.txt` (`-- adaptive`, all 10) is queued on "file lock on artifact directory" behind another agent's `cargo test -p semio-s-artifact-fem-3d-editor --no-fail-fast` (pid 34196) on lane m3; not yet run.

Final: `ws27-3d-g.txt` passed all 10 adaptive tests (exit 0).

## Final result
`ws27-3d-g.txt` (`-- adaptive`, lane m3): 10 passed, 0 failed (287 s), exit 0. The `ws22-run-3d.sh` set was not run.
