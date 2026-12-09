# FEM Re-Solve Speed After an Edit, 2026-12-09

Native only (cargo, private lane `C:\t\rs`, `-j 2`). The browser was NOT run: the browser numbers below are the 12-06 measurements, the "after" browser time is a prediction from the native counts. Paths relative to `C:\semio\`; `S2D` = `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session`, `ENG` = `✏️s/🔨️modules/🏗️fem/⚙️engine`, `JOB` = `🧰️framework/🔨️modules/🧵️job`.

## Root cause in short

The 24-iteration PCG is not the cost (PCG stage: 5 session units, 546 fuel). The 16 s is **orchestration spin**: the guest drove units that could not make progress until the NEXT turn, and burned its whole step on them, with a host clock call on top of most units. Four independent causes, all measured:

1. **Mesh publication spin (dominant).** `MeshJob::step_plain` repeats `run` up to `units_per_turn = 65 536` times per step. While the mesh writes its preview, checkpoint and complete payload (`publish-*-entry`) most runs only wait for a page or writer handshake that the next turn completes, and every run spends 1 fuel. With a generous turn budget (the browser grants 50 M fuel per `stepJob`) each of about 135 publication steps spun its whole unit stock: 8 651 568 fuel and 5.7 s native debug at 1 M fuel per turn, against 18 342 fuel at 128. The step count was the same, only the idle runs grew.
2. **The job bridge spun on blocked turns.** `MountedBoundedJob::step` kept calling `state.step` for the full 8 ms ceiling even when a unit spent no fuel and no retained grant (the Graph stage: 1 useful unit per host crossing, then 8 ms of nothing, about 120 crossings). Measured with a real clock: Graph crossings 8.0 to 8.5 ms each for 1 fuel.
3. **A raw host clock call per unit.** The bridge read `default_now_us()` (a component-model host call in wasm) once per unit next to the context's strided clock, and nested work loans (`with_original_effect`, receiving and retirement loans) were born from `ClockStride::recalibrating()`, which owes a real reading at its first check, so every unit that opens its own effect (heap-sort, assembly and mesh units) cost one more host call. The 2026-09-24 ticket measured 6.7 M of these in one genesis solve (`ClockStride` doc).
4. **The mounted Graph stage published a payload per unit.** `FemJobGraph` (8 plans of 1 unit, no consumer of its checkpoints in the mounted job) lent a preview or checkpoint payload per unit and each needed about 15 host crossings of handshake: 120 of 259 crossings and 650 of 4 800 units.

Not the cause: lane scheduling and wakeups (the 12-06 `Background` lane fix stays), turn quotas and grants (a crossing consumes 1 to 5 of 4 096 granted items, the grant is never the binding limit), PCG `batch_units` (the mounted job already used 1 024; only the publishing path used 1).

## Profile before and after (Demo model, native debug, deterministic counts)

Harness: `S2D/🧪️tests/⏱️resolve-orchestration`, frozen or counting clocks, the real mounted state machine and the real bridge `drive`.

| | Before | After |
|---|---|---|
| Fuel for one solve, 1 000 000 fuel per turn | 8 657 313 | 9 326 |
| Fuel for one solve, 128 fuel per turn | 24 087 | 9 326 (the same at both budgets) |
| Mesh stage fuel, 1 M per turn | 8 651 568 | 3 877 |
| Session units (`state.step` calls) | 4 831 | 4 537 to 4 556 |
| Published payloads (Running with bytes) | 28 | 6 |
| Host crossings through the bridge `drive` | 254 | 145 (Mesh 140, 1 each elsewhere) |
| Host clock reads through the bridge | 32 970 (virtual 50 µs read clock) | 158 |
| Wall, whole session suite (36 tests) | 28.5 s | 4.5 s (38 tests) |
| Wall, one solve at 1 M fuel per turn | 5.75 s | 0.04 s |
| Real-clock bridge, crossings of 8 ms | about 170 | 0 |
| Progress reported to the host | never | one frame per 250 ms |

Browser, 12-06: about 16 s of orchestration for the re-solve, 4.4 s for the field, about 4 s for Commit. Prediction after: guest compute of the solve is about 40 ms native debug (tens of ms in wasm), 145 crossings of a few ms each, so well under 1 s of orchestration, but this is not measured. The remaining 140 mesh crossings are the three payload publications (about 45 turns each, one handshake per turn); a `publishes = false` mesh for the mounted job (it keeps its mesh in place) would remove them and the coarse, refined, final preview tiers with them, so it was left as a decision.

## Changes

Framework (`JOB`)
- `🕰️clock-identity-and-budget/🪜️stride`: `ClockStride::nested()`, a copy for a loan inside a live step that keeps the step's stride and remaining answers. `⏱️context/🦀️.rs` (effect, native-encoder and native-retirement loans) and `⏱️context/🛬️owned` (adaptive receiving loan) use it instead of `recalibrating()` (kept for detached loans).
- `⏱️context/🦀️.rs`: `StepContext::note_blocked` and `is_blocked`, the per-turn "only the next turn can unblock this" flag.

Engine (`ENG`)
- `📮️payload-turns`: `NumericalIdle` and `NUMERICAL_IDLE_RUNS_PER_TURN`, one shared idle counter (retained progress and fuel).
- `🔢️sparse/🤝️numerical-protocol`: `run_turn` uses it and calls `note_blocked` when its idle budget is spent.
- `🕸️mesh/🕹️mesh-job-run`: `step_plain` ends the turn and calls `note_blocked` after 16 idle runs, only in the funded-wait stages (backing reservations and payload publication), because refinement runs also spend 1 fuel each.
- `🔢️sparse/🔁️pcg/🌱️construction-and-restore`: `PCG_BATCH_UNITS = 1 024` for publishing jobs too (was 1 for every publishing job, so a 3D solve spent one run per scalar); previews and checkpoints keep their iteration cut because a run ends when one is due.
- `🔢️sparse/🧮️triplet-csr-build`: heap sort replaced by in-place row bucketing (count, prefix, cycle-leader placement, at most 2 units per triplet) plus a per-row heap sort by (column, sequence). Stages `ReserveStarts, CountRows, StartRows, PlaceRows, ResetRows, SortRows`; same funded quotes, atomic denial, 256 units per quoted step. The order is exactly `(row, column, sequence)`, so duplicate sums are bit-identical.
- `🧮️analyses/🦀️.rs`: `FemJobGraph::new_mounted` (no payloads); `new` and `from_checkpoint` unchanged.

Session 2D (`S2D`)
- `💼️job-bridge-and-live-mount`: `MountedBoundedJob::drive` (the old `step` body): ceiling and fuel checks through `cx.now_us()` (strided), stop on `cx.is_blocked()` or `SESSION_IDLE_UNITS_PER_STEP = 4` units in a row that spent no fuel and no retained grant, and report a progress frame as `JobStep::Running(Some(frame))` at most once per `SESSION_PROGRESS_INTERVAL_US = 250 ms` (the host throttles its refresh at 120 ms and a frame ends its crossing). `MountedBoundedJob` is `pub(super)` with a `#[cfg(test)] detached` constructor.
- `🗂️mounted-state-and-preparation`: `MountedState::progress_frame` (18 bytes: version, stage ordinal, completed and total as little-endian `u64`; iteration and cap while the solve runs). `🪪️session-constants-and-owner-catalog`: the three constants above and the frame size and version. `🔁️mounted-state-step`: mounted graph, and a graph that completes without bytes is progress, not a fault.
- 3D session `⚙️mounted-job`: same strided ceiling instead of two raw clock reads per unit (compiled in no run here, same API as the 2D file).

Host (`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime`)
- `🛰️runtime-singletons`: `ISOLATED_JOB_ADMISSION_WALL_MS = 16` and `isolatedJobYieldsLane`. `🚚️handle-turn-drive` hands the lane back after each step when a command is queued behind the job or the wall slice is spent. A 16-turn Commit used to wait a whole 32-step batch (about 260 ms) per turn, about 4 s: this is the Commit wait of the 12-06 report (same class as the `settleYieldsToQueuedCommandV1` fix). Exports in `🟦️.tsx`.

## Tests and laws (deterministic counts, no wall-clock bound)

- `S2D/🧪️tests/⏱️resolve-orchestration` (4 laws, all pass, mounted from `🧪️tests/🔬️unit/🦀️.rs`): `resolve_fuel_does_not_scale_with_the_turn_budget` (fuel at 1 M per turn at most 10 500, mesh at most 4 500, units at most 5 000, at most 8 payloads), `resolve_fuel_is_the_same_at_a_small_turn_budget`, `resolve_bridge_hands_back_blocked_turns_and_reads_the_clock_per_stride` (crossings at most 170, clock reads at most 200, Mesh crossings at most 160, Graph and PrepareGraph at most 4), `resolve_reports_progress_frames_at_most_once_per_interval` (decoding, throttle, iteration never above its cap). Clocks are thread-local counting clocks, so the suite is safe in parallel. Baselines are in the docstrings.
- `ENG/🧮️analyses/🧪️tests/🧮️triplet-csr`: `row_bucketed_csr_equals_the_global_sort_in_far_fewer_turns`: 4 608 random triplets, CSR equal bit for bit to a `std` stable sort oracle with duplicate sums, whole build in 441 turns against 607 turns for a global heap sort alone.
- `JOB/🧪️tests/🔬️clock-stride` + fixture `🪜️clock-stride-law.json` (`nestedLoan`): `a_loan_nested_in_a_live_step_owes_no_clock_read_of_its_own` (5 000 one-unit loans: at most 40 reads against 1 read per loan for `recalibrating`); all 8 `clock_stride` tests of `semio-framework-job` pass (run in the `🧰️framework` workspace).
- PluginRuntime vitest `it("fails-before a job holds its lane for a whole batch; passes-after ...")` in `🧑‍🎨engine/🧪️tests/🏁️ui-close-and-job-admission` passes (`vitest-plugin-runtime.config.mts`, filtered run; the other suites were not rerun).
- Existing suites run green after the changes: session 2D 38 of 38, `semio-s-fem-analyses` 31, `semio-s-fem-analyses-assembly` 16, `semio-s-fem-sparse` 12, `semio-s-fem-sparse-pcg` 29 (the batch change ran against all PCG laws, including the SciPy and restore-every-cut laws).
- Known unrelated failure: `semio-s-fem-mesh` `bounded_mesh_plus_one_fault_retains_the_exact_domain_for_cursor_close` (one close grant now releases all 64 point owners, from the earlier batched mesh close of ticket `fem3d-example-switch-perf.md`; the close path is untouched here).

## Not done and next steps

- Browser run of the Demo edit (`matrix-v3/edit-poll.mjs`) and a rebuild of the wasm: nothing here is published. Expect `Pending · Previous Results` to show `Solving` stage frames now; the ShellHost refresh reacts to the frame bytes (no host change needed for that).
- 140 mesh crossings from three payload publications (decision above), and the 4 837 units themselves are still one stage step each; the next orchestration lever is a `publishes = false` mounted mesh or chunked page writes.
- The 3D session bridge change and PCG `batch_units` for publishing jobs were not run in the 3D workspace (House laws take minutes each).

## Follow-up (coordinator decision: keep the mesh preview tiers)

**Cheap publications.** The framework grants ONE payload write per turn (`payload_page_granted`, set by every `write_staged_source_funded` and `commit_staged_page_funded`), and the mesh wrote its payload one 4 or 8 byte scalar per write, so each publication cost one turn (one host crossing) per scalar, about 45. `MeshJob::advance_mesh_payload` (`ENG/🕸️mesh/🧵️mesh-job`) now splits into `payload_scalar` and `step_payload_cursor` and writes every scalar that fits the page, at most `MESH_PAYLOAD_WRITE_BYTES = 1 024`, in one write (cursor rolled back when the write is refused). Preview, checkpoint and complete payloads and the coarse, refined and final tiers are unchanged. Demo, frozen clock: host crossings 145 → 25 (Mesh 140 → 20, about 7 per publication including open, begin, write, commit and finish), clock reads 158 → 38, fuel 9 326 → 7 166, previews still 6. The 2D laws were tightened to crossings at most 32, reads at most 64, fuel at most 8 500, Mesh crossings at most 24. Whole 2D session suite: 38 of 38 in 4.5 s.

**Failing mesh test `bounded_mesh_plus_one_fault_retains_the_exact_domain_for_cursor_close`: not caused by my changes.** `MeshJob::close_granted` (`MESH_CLOSE_RUNGS_PER_TURN` batching) came in with commit 5176def (762) and `git diff HEAD` of the mesh crate shows only my `step_plain` and payload changes (no close code); the test file is unchanged since 12-08 16:23 and still asserted one point owner per close grant. Root fix: the law now states the batched contract (one close turn releases every point owner its release bytes cover, within the grant; the grant still reports one item). The mesh suite is green: 20 of 20 (`--test-threads=1`). `p6h_mounted_mesh_..._timing_and_close` asserts `max step < 8 000 µs` on the wall clock; it passed alone and failed once under 2 parallel test threads on the loaded machine (the known wall-clock flake class), so run the mesh suite single-threaded. Its payload-stage observation law was updated to the batched writes (first scalar and commit observable between turns).

**3D validation (native, `-j 2`, 3D workspace).**
- `semio-s-artifact-fem-3d-editor-session` lib: 33 of 33 pass in 98 s, including `fem3d_production_numerical_child_solves_{demo,concrete_forest,house}` (reactions against fixture) and the request-time supersede law. This runs the 3D bridge change (strided ceiling, no raw clock per unit).
- `semio-s-artifact-fem-3d-editor-visual-job` lib: 21 of 21 pass in 287 s, including `the_house_example_solves_within_a_turn_and_memory_budget`, `the_house_free_system_displacements_match_scipy_spsolve`, `switching_house_to_default_mid_solve_applies_default_within_a_bounded_number_of_turns` and the eigen-budget supersede laws. This runs the PCG `batch_units = 1 024` change for publishing jobs (the 3D path), the mesh publication batching and the CSR bucketing on the House.
- No wasm build was started.

## Follow-up 2: wall-clock assertions replaced by deterministic bounds

Every wall-clock bound in the FEM test trees (grep for `Instant::now`, `elapsed()`, `8_000`, `from_millis(8)`, `interactive_step_contract_violated`, `Watchdog`; the 30 s, 60 s and 1 200 s values are hang guards and stay) now asserts a deterministic count. Intent kept: a step does bounded work, and a long run does not get dearer.

| Site | Before | Now |
|---|---|---|
| `semio-s-fem-mesh` `StepLatency`, `drive_mesh_job`, constraint-recovery loop, `p6h_mounted_mesh_..._timing_and_close` | `Instant` per step against the 8 ms contract | fuel the step spent (`last_step_fuel`, recorded inside the work loan) at most `STEP_FUEL_CEILING = 64`; the mesh tests run at `units_per_turn = 1`, so a spinning step (thousands of fuel) fails |
| `semio-s-fem-analyses-assembly` `StepLatency`, mounted cell loop, owned cursor law | same | fuel per step at most 128 through the new `OriginalNumericalFixture::step_seen` + `last_step_fuel()` (test support, `ENG/🧪️tests/🧰️support`) |
| `semio-s-fem-sparse-pcg` one-fuel step | `< 8 ms` | spends at most its one fuel |
| 2D model window `live_visual_replay_is_deterministic_and_bounded` | `< 8 000 µs` | replay equality plus the layers stay under 64 KiB |
| 2D `result_animation_frame_cost_stays_flat_across_a_long_run` | last fifth of 1 200 frames at most 4x the first fifth in wall time | last fifth at most the first fifth in host turns per frame (`tick_turns`) |
| 3D visual-job `fem3d_production_numerical_child_*` | `Watchdog` + `StepOverrunLedger` verdicts on a real clock, real-clock turn slicing | thread-local virtual clock (one microsecond per read) for the turn slice, fuel per turn against `TURN_FUEL_CEILING`, sustained overruns (`SUSTAINED_OVERRUN_QUARANTINE_STEPS`) fail the law; `TURNS` and `MAXSPENT` are printed so the ceiling can be tightened |

Verified (native, `-j 2`, 8 test threads, each suite run twice, both passes identical): `semio-s-fem-mesh` 20, `semio-s-fem-analyses-assembly` 16, `semio-s-fem-sparse-pcg` 29, `semio-s-fem-analyses` 31. 2D model-window 4 passed in the first run.

NOT verified:
- 2D `editor_app_2` (holds the animation-tick law): one pass started; its 23-test target passed, the animation-tick laws were still running (debug, minutes each) when I stopped it; second pass not run. Three `history_undo_and_alternatives` tests failed in that pass (`create_alternative_*`, `commit_checkpoint_works_with_and_without_pending_edits_2d`), not triaged: no change of this ticket touches history or alternatives, so a peer edit is the first suspect; they need an owner.
- 3D visual-job after the Watchdog removal: edited, not run; `TURN_FUEL_CEILING = 2^20` is a placeholder until the printed `MAXSPENT` is read.
- Overlapping cargo invocations of mine with different feature sets rebuilt each other's crates for about an hour; later runs were serialized.

## Follow-up 3: 3D visual-job ceiling and verification

- `fem3d_production_numerical_child_solid_reaction_modal_and_close_are_cursorized` (3D visual-job) ran on the virtual clock (1 µs per clock read, 4 ms turn slice): **153 turns, at most 65 932 fuel in one turn**. Placeholder replaced: `TURN_FUEL_CEILING = 1 << 17` (131 072, twice the measured maximum) and `MAXIMUM_TURNS = 320` (twice the measured turns), both asserted. Reasoning: the numbers are exact counts on a virtual clock, so the margin only has to absorb solver or batching changes, not machine speed; a spinning step burns the whole fuel stock of a turn (millions, as in the mesh profile above) and lost batching multiplies the turns, both far outside 2x.
- Whole `semio-s-artifact-fem-3d-editor-visual-job` lib suite, 8 test threads, two passes: **21 of 21 and 21 of 21** (140 s and 151 s), House laws included.

## Follow-up 4: 2D `editor_app_2` second pass (open)

- First pass (earlier): the 23-test target and the model-window suite passed; the animation-tick laws were still running when that process was cut short, by my own over-broad kill sweep (the test binary exited with code 1 and no summary), not by a test failure.
- Re-run attempt (one cargo invocation at a time, `--skip history_undo_and_alternatives` per the coordinator, `editor_app_2` plus the model-window lib): attempt 1 stopped at a compile error that is not from this ticket: `reference_picker_item` in `🧰️framework/.../🪟️window-kits/🧱️rich/.../🌳️tree/🦀️.rs:1065` now takes a `TreeItemBuilder` where `🏅️standards/.../✏️editor/📌️panels` (`🔍️inspection/🦀️.rs:201`, `📊️results/🦀️.rs:109`) still pass `&str`, a peer's half-finished API change. `run.sh` retries every 2 minutes (up to 10 attempts, logs `C:\t\rstmp\g.1`, `g.2`) and will pass once the peer lands the panel side. At the time of writing the animation-tick laws (`result_animation_frame_cost_stays_flat_across_a_long_run`, `playback_runs_forever_on_flat_stock_and_bounded_turns`) have therefore not been confirmed in a second pass.
