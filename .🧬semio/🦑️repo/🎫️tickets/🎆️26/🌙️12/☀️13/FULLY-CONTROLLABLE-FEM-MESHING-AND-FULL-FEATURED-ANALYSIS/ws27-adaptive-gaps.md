# 🔭️ ws27: adaptive gaps, thermal strain, stepped estimate and all load cases (2026-12-14)

Engine `A` = `✏️s/🔨️modules/🏗️fem/⚙️engine/🧮️analyses`; 2D session `S2` and 3D visual-job `S3` under `✏️s/🔌️plugins/🏗️fem/🗿️artifacts`. The 3D part is described in detail in `ws27-3d-adaptive-gaps.md`.

## 1. Mechanical stress in the estimate
- The factorised solve's element states already come from `recover_thermal` (`σ = D(ε − ε₀)`, Tri3, Tri6, Tet4, Tet10), so the cold loop's recovered field and element stress were mechanical. The gap was `zz_error_of_displacements` (the mounted sessions' entry), which recovered without thermal strain. It now takes `&[ThermalStrain]` and removes them in the same `recover_elements` path.
- Mounted 2D: `MountedLoadBuild` records the factor-weighted strain per model element (`strains`, closed with the loads) and the estimate passes them on. 3D: the same from the solid strains the load stages record.
- Tests (`A/🧪️tests/🔭️estimate`): free expansion gives energy and error below 1e-14 for Tri3, Tri6, Tet4, Tet10 (and the total-strain control carries energy); a bar clamped at both ends and heated on its left half (Tri3 plane stress and Tet4) matches the numpy/scipy oracle `ws27-thermal-oracle.py` (fixture `🧪️tests/🧫️fixtures/🪜️adaptive/🌡️thermal.json`) to 1e-7 through the solve's result and through the displacement field alone, and the total-strain percent differs by more than 1 point. Mounted: a heated, clamped L plate follows the cold loop pass by pass (2D test; 3D `heated_slab`).

## 2. Resumable, cancellable estimate
- `EstimateJob` (`A/🎯️zz-error`): phases Recover, Average, Measure over element chunks; `step(budget)` returns `EstimateProgress {phase, done, total}` (3 units per model element) or `EstimateCancelled`; `cancel()` drops every buffer; `finish()` returns the model and the `ZzError`. It runs the same functions as `zz_error` (`recover_element`, `accumulate_*_stress`, `element_error`) in the same order, so chunked equals one-shot bit for bit.
- Mounted 2D: stage `AdaptiveEstimate` builds the job on its first turn, then steps `ADAPTIVE_ESTIMATE_UNITS_PER_TURN = 256` per turn; progress frames carry done/total; the job is dropped by close phase 9 and counted in `terminal_is_empty`. 3D: 256 units per staged unit, same close rules.
- Tests: chunked == one-shot for budgets 1, 2, 5, 1000, max over all four element kinds with thermal on half the elements, progress monotone to the total, step counts exact; cancel in every phase leaves nothing; mounted: progress monotone and ending at 3 x elements per pass, cancel with a live job closes every owner (`retired`).

## 3. All load cases
- `zz_envelope`: per element the largest `eta` (energy and measure of its case), totals and percent of the worst case. `adaptive_decision` builds its size points from the envelope (before: one point set per source above the target, duplicates at the same centroids).
- Mounted 2D: rounds per mesh pass. `round_sources` lists every load case and combination except the displayed one, then the displayed one; each round remeshes on the same size points, solves its source and estimates; non-last rounds keep their `ZzError` in `adaptive_errors` and retire (same points); after the last round `adaptive_decision` takes all errors; history has one entry per pass. A document with one source runs as before. 3D: the same with one numerical child per source.
- Tests: `zz_envelope` and decision on two real cases (engine); 2D `the_mounted_loop_watches_every_load_case_like_the_cold_loop` (2 x passes estimates, history equal to the cold loop's within 1 %, worst of two at least the displayed one); 3D `...every_load_case_and_refines_on_the_envelope`.

## Results
- Engine: 97 of 97 tests of `semio-s-fem-analyses` (lane m4), 7 new.
- 2D session (lane m2): adaptive set 5 of 5 (3 new).
- 3D (lane m3): adaptive set 10 of 10 (`🗑️generated/ws22/ws27-3d-g.txt`); the wider `ws22-run-3d.sh` set was not run. See `ws27-3d-adaptive-gaps.md`.

## Limits
- Rounds re-mesh and re-solve per source (cost n_sources x per pass); the mounted PCG solve and the cold direct solve differ by about 0.3 % in the error of late passes (hence the 1 % tolerance of the two-case test).
- 2D mounted tests need `--test-threads` 1 or 2 for the adaptive set: parallel mounted sessions share the visual slots (`fem2d.visual-snapshot-capacity`, pre-existing).

## Files
Engine: `A/🎯️zz-error/🦀️.rs`, `A/🪞️stress-recovery/🦀️.rs`, `A/🦀️.rs` (`recover_element`), `A/🪜️adaptive/🦀️.rs`, tests `A/🧪️tests/🔭️estimate/🦀️.rs`, `🎯️accuracy`, `🔟️tet10` (`block` visible), fixture `🌡️thermal.json`, oracle `ws27-thermal-oracle.py`. 2D: `S2/🦀️.rs` (`MountedLoadBuild`), `🔁️mounted-state-step`, `🗂️mounted-state-and-preparation`, `🧹️mounted-state-close`, `🪪️session-constants-and-owner-catalog`, tests `🧪️tests/🔬️unit`. 3D: see the 3D note.
