# Slow devices are not stuck jobs: the step overrun law

## Before
4 consecutive callbacks at or over 8 ms wall time ended the session (`⏱️trace/📒️overrun-ledger`, `drive_original_caller` set `fault_pending`). A device 5 times slower than the developer's, or a loaded one, overruns every step, so a healthy solve was ended with `job-session.terminal-fault`.

## After
- An overrun is recorded (`total`, `consecutive`, `longest`, `worst`, process counters). 4 in a row is a *sustained* overrun: recorded, never terminal.
- **Progress** is witnessed per callback and carried by the verdict (`CallbackVerdict::with_progress`): in `drive_step` a preview, checkpoint, completion or cancellation, or fuel, retained items, capacity or releases beyond what the outcome admission itself costs.
- **Smaller steps:** while sustained and progressing, the worker lends the callback half the fuel per further overrun (at most 6 halvings, floor 64 or the caller's own), one halving back per step under the ceiling, full fuel again once a shrunk step stops progressing. The wall deadline of a step is unchanged.
- **Hard limit:** `STALLED_OVERRUN_LIMIT_US` = `GUEST_LIFECYCLE_TURN_CEILING_US` = 5 s of over-ceiling wall time without progress (`Stalled`, terminal). 625 times the step ceiling and one shard heartbeat window. Progress or a step under the ceiling restarts the sum.
- **A step that never returns** cannot be judged in process: the host's shard watchdog ends it (`SHARD_LIVENESS_POLICY`: 5 s heartbeat timeout, 3 misses).
- A clock fault stays terminal.

## Users checked
- Worker authority: driver of the rule.
- Reserved `ConfigurationWorker`: its second ledger over the same callbacks is removed; the session it owns already has the authority's.
- wgpu `frame-job`: progress = applied, completed, fuel or retained progress.
- wgpu GPU present: same law at its 2 ms ceiling (progress = cursor advanced or complete).
- Mounted sessions and outcome: accessors only. Shell UI turn budget (TS): never was terminal; only the constant name.
- `SUSTAINED_OVERRUN_QUARANTINE_STEPS` renamed to `SUSTAINED_OVERRUN_STEPS` in all users (tests in fem, remodel, wfc, mathematical still assert their step costs stay under it). `step_overrun_counts()` now returns (recorded, sustained runs, stalled quarantines).

## Limits
- A job that computes without consuming fuel, retaining, releasing or publishing counts as without progress; it now has 5 s instead of 32 ms.
- Only the worker authority shrinks steps; the frame job and GPU present have no fuel to shrink.

## Tests
- Fixtures: `⏱️clock/.../🧪️contention/🔣️.json` (ledger rows), `🎟️authority/⏱️budget/🧫️fixtures/🔣️slow-device.json` (40 ms: 200 progressing steps never end, stuck ends at step 125; injected clock), GPU opportunity fixture.
- TS `⏱️wgpu-ui-turn-budget`: 7 pass including the constant pin, 1 fails (`keeps recorded-overrun traces behind the runtime diagnostics switch`); checked against the old version by the coordinator.

## Native compile and test run (27 December, `tree2`, pinned nightly-2026-07-20, dev profile, 2 jobs, nice 19)
Runner: `slow-device-cargo.sh`. The runner writes its logs under `🗑️generated/slow-device/` (deleted after the run).

| Step | Result |
| --- | --- |
| `semio-framework-trace` tests | 62 passed, 0 failed |
| `semio-framework-job`, `-job-worker`, `-job-worker-authority` `--lib` | 66 passed, 18 failed; with the patch reversed the same 18 fail. The only difference in the test list is the two old 4 x 8 ms tests replaced by the two new slow-device tests, both pass |
| `semio-ui-wgpu-render` GPU tests (filter `gpu_`) | 4 passed; `paint-space` test taken from the live tree for the run (tree2's copy does not compile), then restored |
| `cargo check semio-plugin-job` (reserved worker), `wasm32-wasip2` | finished, no errors |
| `cargo check semio-renderer-wgpu-frame-job` | **not verified**: unrelated errors stop before it (`wasm32-unknown-unknown`: `semio-framework-surface-tiled-map`, 3 errors; native: `store/sync` compaction) and tree2 was then being re-synced by another agent |

- `cargo test -p semio-framework-job` without `--lib` also fails to compile `original-page-return` (not touched).
- Live tree: `check` stops in `semio-framework-value-native-owned` (`field_nests` missing in a derive, 13 errors; not my files), so the live state of the downstream crates is unverified.
- Not compiled: the renamed constant in the fem, remodel, wfc, mathematical test files (name only).
- To resolve the framework workspace offline, registry index entries were copied from `~/.cargo` into tree2's `CARGO_HOME` (local copy, no downloads).

## Files
`slow-device-overrun.patch` (27 files, `patch -p1 --dry-run` clean on `serve2`; nothing edited there). The same edits are in the live tree and `tree2`. Base crates change, so this belongs to the build after the current one.
