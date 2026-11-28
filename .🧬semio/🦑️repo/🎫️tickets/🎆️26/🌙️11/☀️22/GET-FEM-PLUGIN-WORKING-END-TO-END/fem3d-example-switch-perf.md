# FEM 3D example switching: House load profile, bounded close, request-time supersede

Native only (cargo, private `C:\t\hx`, `-j 3`, deleted afterwards). Rust ships with the coordinator's next publish; the browser rows below are the PRE-publish baseline.

## 1. Profile of the House load (native debug build, 4 ms turn slice)

House: 63 document nodes, 0 elements, 8 solids, 1939 analysis nodes, 5817 free DOF, static Dead case, PCG (Jacobi, tol 1e-8) converging in 693 iterations (138.9 M scalar units).

| Phase | Before | After |
|---|---|---|
| Example materialization | one `Effect::LoadDocument` (`reset_document_effect`), genesis history, nothing replayed per event: NOT the problem | unchanged |
| Solve turns / wall | 25 416 turns, 125.7 s | 12 563 turns, 56.1 s (PCG 17 409 -> 4 861 turns, 83.7 -> 22.1 s) |
| Stage share before | PCG 67 %, BuildCsr (heap sort of about 2.3 M triplets) 16 %, PrepareAssembly 3 %, stress recovery 3 %, PreparePcg 2 %, meshing of the 8 solids about 3 % | PCG 39 %, BuildCsr 32 % |
| Close of the finished or superseded solve | 2 715 284 turns (12.7 s native, in the browser one host crossing each) | 199 turns |
| Peak retained heap | 105.3 MB, reached at assembly (about 2.3 M 24-byte triplets, full and free copies) and held until close | unchanged (see 4) |

Root causes:
1. PCG: `step_spmv` did 4 checked paged lookups per scalar and re-read clock, fuel and cancel per scalar.
2. Close: every owner retired one scalar per host turn (`pop()` per `close_step`); a House solve owns about 2.7 M scalars. This is why Default did not apply for 10+ minutes: the displaced document's owners drained one scalar per crossing.
3. Cancellation only happened after the replacement committed (`commit_authority_matches`), so the solve kept running while the replacement waited.

## 2. Fixes

- `🔢️sparse/🔁️pcg/🪜️job-and-steps`: SpMV walks `contiguous_at` runs (same left-to-right summation order, so results are bit-identical), `advance(max_units)` runs a chunk (1024 units, bounded by remaining fuel) between clock/fuel/cancel checks; non-publishing batch 256 -> 1024.
- `🔢️sparse/🔁️pcg/🏁️run-and-entry`: `PcgJob::close_turn` runs up to 4096 single-owner rungs per turn under the same release grant (reports the largest item count and summed released bytes). Same for `MeshJob::close_granted` (`🕸️mesh/🕹️mesh-job-run`).
- Session `🥦️close-ladder`: `close_step` repeats the context-free rungs inside one turn while release bytes, fuel and the wall slice last, never crossing a lane (keeps the per-lane absent-lane law); context-borrowing lanes stay one per turn. The engine-level close functions keep their one-item/one-page contract (their laws stay green): coarsening is only at the driver.
- BuildCsr per-turn rung cap 64 -> 1024 (still stops at `should_yield`).
- Request-time supersede (framework, 2D and 3D): new `semio_framework_job::{begin_supersede(app_instance_id), supersede_epoch(app_instance_id)}` (re-exported by `semio_plugin`), a per-instance epoch table. `set-active-example` (3D and 2D) calls `begin_supersede` after the document parsed; every mounted job records the epoch at birth and cancels at its very next `step` when it changed, instead of waiting for the replacement commit (and its maintenance funding). Other instances and jobs born after the request are untouched. Files: `🧰️framework/🔨️modules/🧵️job/🔀️supersede/🦀️.rs` (+ mount in `🧵️job/🦀️.rs`), `🔌️plugin/🦀️.rs` export, 3D `🧵️session/💼️mounted-state/🦀️.rs`, 2D `🧵️session/🗂️mounted-state-and-preparation` and `🔁️mounted-state-step`, both `🎮️commands/📚️set-active-example`.
- Also touched: 2D session test import `terminal_visual_state` (a peer's test was uncompilable).

## 3. Laws (all PASS)

- `a_default_slab_and_the_demo...` etc.: visual-job lib, 9 tests pass.
- `the_house_example_solves_within_a_turn_and_memory_budget` (`🎞️visual-job/🧪️tests/⏱️settle`): House terminal within 6 000 turns of 100 k fuel (measured 4 711), close within 1 000 turns (199), peak heap <= 128 MB (105.3 MB).
- `switching_house_to_default_mid_solve_applies_default_within_a_bounded_number_of_turns`: superseded at SolidMesh / PrepareAssembly / BuildCsr / Pcg: close 25 / 26 / 101 / 199 turns (before 11 951 / 73 861 / 63 815 / 401 090); 1 + close + Default solve <= 1 000 turns.
- `fem3d_replacement_request_cancels_the_in_flight_job_of_its_instance_at_the_next_step` (3D session) and `replacement_request_cancels_the_in_flight_job_of_its_instance_at_the_next_step` (2D twin, real mounted demo solve): the job fails with `*-cancelled` at its next step after the request; bystander instance and a successor job keep running.
- Framework `an_announced_supersede_changes_only_its_own_instances_epoch`.
- Regression: 3D session `fem3d_production_numerical_child_solves_{demo,concrete_forest,house}` (reactions vs fixture, close to exact terminal), PCG crate 27 tests, assembly crate 15 tests, analyses-model 8, sparse 13, 2D `mounted_demo_static_publishes_live_load_reaction`.
Runner: `fem3d-example-switch-perf-run.sh` (needs the `hx-run4.sh` helper header; kept for reference).

## 4. Memory (not solved)

Peak 105 MB native heap is the triplet storage of assembly (`merged_full` + `merged_free`, 24 bytes each, about 2.3 M entries) plus the sorted CSR build, held until close. This commit does NOT lower that peak, so the 66 % guest figure is not fixed by it. What changed: the superseded solve now cancels at request time and drains in about 200 turns instead of 2.7 M, so the 105 MB is reusable by the replacement instead of stacking behind a minutes-long close. Next levers (not done): drop `sequence` from `SparseTriplet` (24 -> 16 bytes, needs a stable sort), release `merged_free`/CSR `entries` right after the CSR merge, symmetric (upper-triangle) assembly, replace the heap sort (16-32 % of solve time).

## 5. Browser baseline (wasm 19:52, before these Rust changes)

`node matrix-v3/run.mjs 3d --only act.setActiveExample,example. --out C:\t\hx\m`: PASS boot, example.demo, no-example-then-demo, listing; FAIL `act.setActiveExample` (House: no effect in 407 s, counts stay Nodes 20 / Elements 20), FAIL `example.concrete-forest`, FAIL `example.house` (combobox stays Demo). The coordinator reports the 03:51 wasm still fails both (also pre-fix Rust). Re-run after the next publish; expected: House applies right after the request (cancel at request time), switch back to Default within a few seconds.

## 6. Caveat

The funding-starvation hypothesis of `fem3d-results-live-cleanup.md` section 6 is not confirmed natively; the request-time cancel removes the dependence on it for the solve, but if the replacement commit itself is starved by other work the browser trace is still needed.
