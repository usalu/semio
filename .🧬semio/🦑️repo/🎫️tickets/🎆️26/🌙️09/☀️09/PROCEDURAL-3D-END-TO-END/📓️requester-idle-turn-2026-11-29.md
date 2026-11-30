# Requester idle turns (2026-11-29)

Status: source fixes and laws written, NOT yet compiled or run (see Blockers). The 2 M-fuel loop is not yet proven.

## Findings (source analysis)

- The run job already parks with `port.wait()` and is not work while waiting (`has_pending_work`). Waiting itself is not the spin.
- Defect 1 (certain): `preview_eval_run_effects` called `link.wake()` on EVERY `pending_effects` poll. A parked job was made runnable once per host refresh, and each step re-parses status+eval JSON (`observe_preview_eval`) although nothing changed.
- Defect 2 (certain): `with_session_waking` wrapped EVERY phase of `MountedPreviewTick::step` (editor and viewer), so each phase of one hop woke the run job, not only the landed fold.
- Not proven: which loop spends 2 M fuel per silent crossing. Evidence for a native-invisible cost: natively a hop costs ms, in wasm 14 s. Candidates left: per-hop `host_with_session(host_snapshot.clone())` + cold retire, per-hop republish of the unchanged eval JSON by `SessionLivePublication`, the cold `baseline_publication_step` loop inside `evaluate_tick_with_seeds`.

## Changes

- `🧵️preview-eval/⏯️tool-run/🦀️.rs`: `attach_windows` returns whether the roster moved; the poll wakes the job only on a moved roster or an owed window (a moved document still wakes it).
- editor `🧿️commands-and-instance-operation-owner` and viewer `🪪️view-constants-and-instance-operation-owner`: new `with_session_waking_when`; the two tick call sites wake only when a phase returned an outcome.
- Laws: `a_poll_that_changed_nothing_never_wakes_a_parked_run_job` (in-crate preview-eval unit file, fixture `parkedRun` in `⏯️preview-eval-run.json`); `a_resumable_phase_answer_costs_the_requester_a_bounded_number_of_clock_reads` now also bounds work units and turns per delivery (fixture `requesterDelivery` in `🔁️extension-round-trip/🔣️.json`, bounds provisional: 100000 units, 400 turns, to be set from the first measurement). Harness: `ExtensionDeliveryCost` (work units, turns, unit census) in `settle_extension_invocations`, collected in `PreviewRunReceipt.deliveries`.

## Blockers

- `repo run` planner stuck 45+ min in the graph slice (killed my run).
- Direct cargo (`run-preview-eval-laws.py`, `preview-eval-laws-retry.sh`): `--locked` refuses, `✏️s/🧑‍💻dev/🧩️composition/Cargo.lock` is stale against concurrently edited manifests; updating the shared lock myself would clobber others.
- Disk free dropped to 11 GiB (< 15 GiB rule), so no new target dir was started.

## Next

Re-run `preview-eval-laws-retry.sh LOG a_poll_that_changed_nothing` once the lock is fresh and disk >15 GiB; then the delivery-cost law to read `[STATS] requester deliveries` and locate the 2 M loop (census idle/worker units per delivery).

## Update after blockers cleared

- Lock and disk are fine (22 GiB). `repo run ...test-generation3d-app-laws` again sat in the graph slice (workers 2 of 2 busy) and was killed.
- Queued instead (still waiting at last look, 1200 s, gated on memory reserved by other agents' graph-plan jobs): `repo cargo --store=shared --configuration=prototype -- test --offline --locked -j1 --manifest-path ✏️s/🧑‍💻dev/🧩️composition/📦️packages/🦀️rust/Cargo.toml -p semio-s-artifact-procedural-3d-preview-eval --lib -- a_poll_that_changed_nothing --nocapture --test-threads=1`. Log: `🗑️generated/preview-eval-2.log`. If it finishes, read the `[STATS] parkedRun` lines.
- Still to do after it: run the delivery-cost law (`--law-filter a_resumable_phase_answer`) and read `[STATS] requester deliveries` (work units, turns, census idle/worker/retirement per answer) to locate the 2 M loop, then set `requesterDelivery` bounds from the measurement.

## Update: routing

- The preview-eval package is its own workspace (`generation3d/Cargo.toml`), not a composition member. Route: `repo cargo --store=shared --configuration=prototype -- test --offline --locked -j1 --manifest-path ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.toml -p semio-s-artifact-procedural-3d-preview-eval --lib -- a_poll_that_changed_nothing --nocapture --test-threads=1` (logs `preview-eval-3..5.log`).
- The crate has a 262144-byte source boundary (counted over sources and fixtures): my first additions exceeded it (263901). I shortened the law, the docstring and the `parkedRun` fixture (6 steps). While trimming I corrupted the fixture JSON once and rebuilt it from `git show HEAD:` plus the `parkedRun` block (verified by diff: +16 lines only).
- `preview-eval-5.log` passed the boundary and is queued on memory (1245 s at last look).

## Update 19:05: laws moved, tooling now broken

- Standalone preview-eval test unit exceeds its 262144-byte source boundary (270902 over 16 files, other agents grew it); the in-crate unit file is back at HEAD. The wake law now lives in the composition target (`preview_eval_tests_laws::laws::a_poll_that_changed_nothing_never_wakes_a_parked_run_job`, public API only) via a new `PreviewEvalRunLink::attach_port`. Fixture shas updated.
- laws-7 compiled ~1400 units of the composition laws at -j1 and failed only on my own misplaced doc comment (fixed by rebuilding both unit files from HEAD).
- Since 18:35 every `repo cargo` call fails at start: `lstat .cache/b/d/m/j/98bcd02f92e33a230c9a/bindings.json: no such file or directory` (also `repo tools setup all`). The directory is a repo tool bundle; a fresh reinstall of it does not create the file either; the reader is the storage-enforcement publication module (`💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication`). Not touched by me. Needs the owner of that module / a cache reset.
- Pending as soon as `repo cargo` works: `repo cargo --store=shared --configuration=prototype -- test --offline --locked -j1 --manifest-path ✏️s/🧑‍💻dev/🧩️composition/📦️packages/🦀️rust/Cargo.toml -p semio-s-composition-laws --test generation3d-app-laws-editor-unit --test generation3d-app-laws-viewer-preview-eval -- a_resumable_phase_answer a_poll_that_changed_nothing --nocapture --test-threads=1` (units are warm now, only the two laws recompile).

## Update 20:10: composition law targets do not compile at HEAD (not my edits)

- `repo cargo` works again. Compiled the editor-unit and viewer-preview-eval targets at -j1 (logs `laws-13.log`, `laws-15.log`). Both fail in type checking of unrelated, pre-existing test code:
  - viewer-preview-eval: `release_effect` not found, `FlowEvalRelease` missing `brep_evaluation_parked`/`brep_tessellation_parked`/`math_parked`, two calls with 2 of 3 arguments (`🧵️preview-eval/🧪️tests/🔬️unit/🦀️.rs` at HEAD).
  - editor-unit: 82 errors, 40 in `🪄️mesh-component-laws`, 24 in `🧮️engine-compute` (`preview_payload`, `preview_tolerance`, `preview_payload_from_eval` not in scope), 7+2 in `📈️hot-path-and-fault-laws`, 1 in `🔁️extension-round-trip` (`command_from_action` now takes 3 arguments).
  These are API moves in the preview-eval crate that the test tree did not follow. The wake law and the delivery-cost law sit in those targets, so they cannot run until those tests are fixed.
- The standalone route (`-p semio-s-artifact-procedural-3d-preview-eval --lib` in `generation3d/Cargo.toml`) is stopped by the 262144-byte source boundary (270902 bytes, 16 files); the bulk is the 55 KB in-crate unit file.
- The wake law is now in `🔁️extension-round-trip/🦀️.rs` with its `parkedRun` fixture in the `🔣️.json` beside it; the shared `⏯️preview-eval-run.json` is back at HEAD.
