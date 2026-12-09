# Journeys wedge at `build:implementation-source` and starving cargo reservations

## Evidence (run r15)

- The log shows ten `build:implementation-source` progress rows within the first ten seconds, then nothing for 97 minutes. The capture publishes one row per 16 files (`policy.progressFiles`), so it read about 160 files and stopped. The closure has thousands of files.
- The event loop was alive (the capacity growth lines at 1905 s and 4906 s came from the same process), the CPU was 0 % and the only child was the termination reaper. So one promise never settled: a capture step awaiting a file system or tool read that never answers. The log of the same run says the shared fleet store is skipped because the system holds every open until a network-volume consent prompt is answered, which is exactly this kind of hold.
- `lost pause evidence ... "unavailable"` is only the scheduler noting that a lost ticket (pid 51237) had no warden pause record. It is a report line, not a wait. It happened when the run was already being killed.

## Root causes

1. **Unbounded capture wait.** `withMovedClosureReadmittedV1` and `readmitMovedClosureV1` (`📥️source/🔏️closure/🛂️readmission/🟦️.ts`) awaited `request.run` and `request.capture` with no bound. The invocation deadline of a script process is `null` (no deadline), so nothing ever ended a read that did not answer.
2. **The stall watchdog could not fire.** `startScriptProcessWatchdogV1` (`🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts`) treats a process whose only child lives as `healthy` unless the descendant tree's summed CPU time is exactly unchanged for 30 minutes. The reaper is a live child, and any tick of its CPU time (10 ms resolution of `ps cputime`) restarted the 30-minute window, so a wedged process with an idle sentinel child was never judged stalled.
3. **Moved-closure refusal was not retried.** The re-admission wraps a moved closure as `source.implementation-source-changed-during-capture`, whose message is now `failed build.source...` (the key form). `tornSignals` only knew the old English sentence, so this refusal was never retried and the existing test `a fresh admission that moves again ... refused as unserved` failed.

## Fixes

- `🛂️readmission/🟦️.ts`: new `boundClosureAttemptV1`-style helper `boundedClosureAttemptV1`. Every attempt (baked admission, fresh admission, each retry) is bounded by `policy.attemptMilliseconds` (600000, schema first in `🛂️readmission/🧬️schema/🔣️.json`) and by the invocation signal. A hang ends as the typed refusal `closure.stalled` (class `unserved`, exit status 75, retryable), with new en/de text in `🏗️build/📖️texts/🔣️.json`. The abandoned work is ignored.
- `🛂️readmission/🧬️schema/🔣️.json`: `tornSignals` gains `build.source.implementation-source-changed-during-capture`.
- Watchdog: new policy `treeWorkMinimumMilliseconds` (2000). A tree counts as working only when its CPU time grew by at least that since the last change that counted. Sentinel ticks never reset the idle-tree window, so the wedged process now exits with the stall notice after 30 minutes. Option `treeWorkMinimumMilliseconds` lets tests choose the minimum.

## Cargo reservation of 9651 MB on a 13108 MB budget

Yes, it can starve for ever. The gate admits only when `need <= available - floor - unrealized` and `need <= share * budget - committed`, where `share = cap - unmanaged` and unmanaged is memory the ledger does not own (browser, editors, the agent itself, at least the interactive reserve). With a floor of 3276 MB and a 16 GB host, 9651 MB needs about 12.9 GB available. Unmanaged memory above about 3.4 GB makes the need larger than anything the host can ever grant, even with every grant of ours drained. Such a request is not `infeasible` (that test only compares with `cap`), so it neither got `never` nor `starved`; it reported `memory` for hours. The learned class (peak of earlier runs) is exactly what produces 9651 MB, and a cargo request had no reduced start.

Fix: `boundCargoRequestV1` (`🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts`) now sets `minimumMegabytes` (the learned need of one job) and `floorMegabytes` (`cargoReducedStartMegabytesV1`: the orchestrator floor 1024 MB plus one rustc unit 1088 MB). The existing relaxation of `decideHostCapacityV1` then applies: once the most the host could ever give is below the minimum, or after the head-of-line time, the build is admitted as `shrunk` with what is free (at least the floor, one job) and grows afterwards. A build that fits is admitted in full. No new decision path, no schema change in the capacity protocol. The Rust twin has no cargo request bounding (only the job helpers), so nothing to port.

## Tests

- `🛂️readmission/🧪️tests/🟦️.ts`: new test for `closure.stalled` (both languages, exit status 75, passthrough of quick, failing and cancelled work, the bound on `withMovedClosureReadmittedV1`). 14 pass.
- `🐕️watchdog/🧪️tests/🟦️.ts`: new test for the idle sentinel; existing tests use `treeWorkMinimumMilliseconds:1`. 17 pass.
- `🌡️host-capacity/🧪️tests/🦀️cargo-grant/🟦️.ts`: bound expectations updated; new test that the 9651 MB request waits without a reduced start, is admitted `shrunk` with it, and is admitted in full on a roomy host. 18 pass.

Not run: `repo run ...journeys` and any cargo build.
