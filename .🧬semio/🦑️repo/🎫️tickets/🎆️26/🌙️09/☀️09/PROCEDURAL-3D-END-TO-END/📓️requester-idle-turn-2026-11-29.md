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
