ready to land: /Users/ueli/semio-wave-sp/1201/H406/stage (gate check pending: wrapped `repo land check` waits for a land slot since 01:25, log T/🗑️generated/H406/check1.txt; `repo land proof` does not exist in the live binary yet, `repo land proof <dir>` answers "No staged changeset in proof"). Land after H384 (same remote/gates files; 3-way, use --rebase) and H347.

# H406: why land gates (suite-law, tests) fall back to the coordinator

Evidence: land logs T/🗑️generated/H401/land-h397.txt, H402/land-h400.txt, H380/land-h394b.txt, land-h384b.txt; code under 🚉️land/🛰️remote/🟦️.ts, 🚉️land/🔬️gates/🟦️.ts, 🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts, 🗓️scheduler/🟦️.ts; `repo fleet status --json` at 01:18.

## The reasons in the logs and where they come from
| log text | origin in code | what it really is |
|---|---|---|
| `infrastructure: 14 Worker X left; gave up after 2 attempts` | scheduler `drop()`: `worker-lost` (heartbeat lease expired, the sidecar was restarting or starved) counts as a failure; `requeue` gives up at `maximumAttempts`=2 and answers gRPC 14; `classifyOffloadStatusV1` maps every non-precondition status to the single reason `infrastructure` | the worker was lost twice in a row; named only by a text prefix |
| `infrastructure: 14 The worker of the action no longer holds it` | scheduler lease check (line ~454) | same, a role restart dropped the action |
| `infrastructure: Content store answered 507/503` | content client | store over its cap (pin remote-cache-live holds ~50 GB of 62 GB) or busy |
| `no-idle-machine: No other machine has headroom ... 1 compatible (pinned to g1-m0N)` | pinned retry (H355 finding 1), not a platform mismatch | fleet had 4 of 11 mac workers Ready with headroom |
| `queue-timeout: queue` | worker queue wait | all busy |

## Root causes in the land path (code, independent of fleet health)
1. **One unplaceable file sends the whole gate to the coordinator.** `landRemoteFleetV1` runs files with `Promise.all`; the first file that comes back `local` sets `refused` and the port returns `unavailable` for the entire gate, discarding the verdicts of every file that already ran on workers. `viaFleet` then runs ALL files (24 for tests, the whole suite-law list) here. h397: 24 files here, 3065 s, failed on capacity grants. This is why "tests" and "suite-law" fall back although typecheck (one file) ran on workers.
2. **The busy wait window is per gate, not per file.** `begin` is taken once when the port is called, `until=begin+waitSeconds`. With `parallel`=4 and 24 files, every file that starts after the first 60 s has `at+predicted>until` and falls back at once on its first `no-idle-machine`/`queue-timeout`, even when a worker would free room in seconds.
3. **No retry of a lost worker.** An `infrastructure` outcome (worker lost twice, store busy, 503) is final; the scheduler already re-placed twice, the port never asks again, although the next placement picks other workers (the lost one is in `tried`/cooled).
4. **The reason is blurred.** Everything that is not a precondition is `infrastructure`; the operator cannot tell worker-lost from store-full from store-busy.

## Fleet state (not fixed here, for the coordinator)
- 14 machines, `counts` ready 7 / working 6 / offline 2 / absent 1; g1-m02, m12 (and m16) loop in stage `dependencies` (`bun:dependency-storage` exit 1, 163/59/21 attempts), g1-m06/m07 tree `diverged`, m08 `lagging`. A worker that is not Ready is not in `peers`, so `no-idle-machine` is partly real: only g1-m01, m10, m11, m13 (plus m03/m14 at times) are healthy mac workers.
- CAS: pin `remote-cache-live-*` holds 50.8 GB of 53.7 GB used (cap in force 62 GB); that is the 507 on the typecheck gate. Drop or shrink that pin to stop 507.
- Role restarts (addendum 08:32) caused the "worker left" waves; retired the budget-table windows, check that sidecar code stays untouched.

## Fix (stage, 8 files)
Files: 🚉️land/🛰️remote/🟦️.ts, 🚉️land/🔬️gates/🟦️.ts, 🚉️land/🔣️.json (+ 🧬️schema: `retries` 2, `retrySeconds` 5, `unplacedLimit` 3), 🚉️land/📖️texts/🔣️.json (`remote.partial`, `remote.retrying`, en/de), new test dir 🚉️land/🧪️tests/🛰️remote-partial/ (🟦️.ts, 🔣️.json table, 🐍️.py independent oracle).
1. Per-file fallback: the port no longer aborts the gate on the first unplaceable file. Verdicts of fleet files stand; the verdict carries `leftover` (path, reason, detail) and `viaFleet` runs only those files here (`remote.partial` names count and reasons), merged with the fleet part (passed, lines, failures, notVerified, expired). A failed fleet part skips the local rerun of leftovers. Nothing ran on the fleet: unavailable as before. After `unplacedLimit` unplaced files the rest of the queue is not offered to the fleet (no per-file stall).
2. The busy wait window (`waitSeconds`) starts with each file (it started once per gate).
3. `worker-lost` and `store-busy` are asked again `retries` times after `retrySeconds` (new placement picks other workers), with the notice `remote.retrying`.
4. Precise reason ids: `landRemoteReasonV1` splits `infrastructure` into `worker-lost` (status 14 detail), `store-full` (507), `store-busy` (503); the fallback line shows e.g. `worker-lost: 14 Worker ... left; gave up after 2 attempts`.
Expected effect: the h397 pattern (one lost worker, 24 files, 3065 s here) becomes: 23 files on workers, 1 file here.

## Proof status
- Read only: all code above; no test or typecheck has run yet (the check waits for a slot, the land typecheck + the new declared test file run in it, on workers when it can).
- Wall-time before: tests gate 3065 s (h397, all files here), h400 and h394b similar; after: not measured (needs the check to run).

## Added 02:1x: `repo typecheck` silent for 25 min (W/result-H412.md)
Cause (code): `repo typecheck` default routing goes through `typecheckViaFleetV1` -> `landRemoteFleetV1`. Its `attempt` passed no `onStage`/`onOutput` to the offload and no bound on the QUEUED stage: an action that no worker takes sits in the scheduler queue for the whole gate budget (`typecheckSeconds` 1800 s + margin) and the command prints nothing (only `progress.asking` once). 25.5 min = that budget. Fix in the same stage: `attempt` forwards the stages (`stage.queued` / `stage.executing` lines, bilingual, from the checkout-test client) as progress, and a request not EXECUTING within `remote.queueSeconds` (120) is cancelled (scheduler action cancelled through the abort signal) and answers `queue-timeout`, so the caller falls back/routes promptly; a running file is never cut. Test in 🧪️tests/🛰️remote-partial (queue bound with a stuck fake offload, running file untouched, stages reported). Not run yet (check waits for a land slot, 3 slots held by H407/H409/H410 lanes).
