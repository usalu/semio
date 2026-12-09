# Final Status 2026-12-06 (closed 2026-12-07)

## FEM plugin end to end
- Press settlement unfunded freeze: fixed. The publication pump hands an indivisible 21-item settled quote back to the next turn (`press-settlement-unfunded-root-cause-2026-12-06.md`).
- Press writer and follow deadlock (r13): fixed. A press or typing writer waits on the tool follow only behind a retained read of its own slot (`awaits_writer`, settlement crate). Source-anchor test `a_press_writer_waits_on_the_follow_only_behind_its_slot_read`.
- Inspection edit latency: fixed. Re-solve step batches queue on the `Background` lane (`ISOLATED_JOB_STEP_LANE`), so the committed edit renders before the next batch: 18.6 s → 4.4 s (`fem-resolve-latency-2026-12-06.md`).
- Commit ingress spin (~4 s between Tick and Commit): fixed. The Tick's tool follow alone kept the shared command source pending, and only maintenance retired it. A parked command now drives that follow on its own turn (`capture_command_host_event_route`), so the field shows the edit after 2.2 s (`commit-ingress-spin-2026-12-06.md`, `shared-source-retirement-2026-12-07.md`).
- Re-solve orchestration (~16 s for 24 PCG iterations): open. The clean fix path is in `fem-resolve-latency-2026-12-06.md` §4 (progress pages, work-sized chunks, job off the actor thread).

## Matrix (r13, `full-matrix-2026-12-05.sh`)
- r13/r15 (`full-1206i`): 2D 179 PASS / 1 FAIL, 3D 201 PASS / 1 FAIL / 3 SKIP. Both failures were rerun in isolation and pass: `2d.res.source-live` was a harness precondition, now fixed; `3d.io.import-archive` was a 30 s locator timeout under a concurrent wasm build.
- r19 (`full-1207a`, final build): 2D 180/180 PASS, 3D 201 PASS / 0 FAIL / 3 SKIP (no Lasso or Pan utility in the 3D app; set-camera is a host gesture covered by the orbit, pan and wheel rows), viewer2d 9/9, viewer3d 10/10. No browser crash.

## Windows worker robustness
- Root cause is a load-triggered third-party kernel driver (bugcheck 0x50, same instruction twice). See `windows-worker-crash-2026-12-06.md`.
- Applied: matrix `--resume`, a pipeline in-flight guard that wipes a crash-truncated lane, `FEM_JOBS` cap (default 4) for wasm builds, native cargo always at `-j 4`, and disk headroom cleanup. The pipeline drops native lanes idle for a day when free disk is below 30 GB: a full disk (stale lanes, 425 MB free) stopped a native test run on 12-07.
- Needs elevation (the user's): run `windows-bugcheck-triage.ps1` elevated on every Windows worker to name the driver, then update or remove it, or turn on Memory Integrity.

## Native Windows test route
- `CARGO_TARGET_DIR=CARGO_BUILD_BUILD_DIR=C:\t\<lane>` plus `--config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false'` (the new layout overflows the Windows command line, os error 206).
- PluginRuntime vitest suites: `vitest-plugin-runtime.config.mts`.

## Harness robustness (matrix-v3)
- `run.mjs`: a crashed Chromium (`Target crashed`) is relaunched, the app re-booted and the check retried once. Before, one crash turned all 161 later 3D rows into 20 ms harness-error FAILs. `--resume` reruns harness-error rows.
- `checks-results.mjs` `display(...)`: when the target option is already selected (an earlier row such as `act.setResultDisplay` left Source on Live Load), it first moves away and settles, so the check measures a real change (`2d.res.source-live`).
