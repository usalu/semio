# Fleet offload of `repo test-file` stalled for 540 s on a 5 s file

## Symptom

`repo test-file` offloaded `🧰️framework/🔨️modules/🏃️process/💾️state/🧪️tests/🟦️.ts` (5.8 s locally). Progress alternated "running on another machine" / "waits for a machine" for 540 s, then "runs here, the remote run was not used: infrastructure: deadline 540000 ms". Run dir `.cache/f/runs/20261208T095704508Z-57400-4vuvgj` holds an empty `output.log` (state still `running`: the stderr was never flushed), so the evidence is the code path plus the stage trace described below.

## Why the whole deadline was used (certain)

1. `createTestFileRemoteV1` (`🏗️build/🔬️test-file/🌐️remote/🟦️.ts`) gave the offload `budgetSeconds = budgetMs/1000`; `offloadCheckoutTestV1` adds `timeouts.marginSeconds` (120 s) and passes `deadlineMilliseconds = (budget + 120) * 1000` = 540 s to `executeOffloadV1`.
2. `executeOffloadV1` starts that deadline at the first `EXECUTING` stage and "never restarts it when the scheduler hands the unit to another machine" (documented behaviour). Every requeue shows up as `QUEUED` (the `requeue` phase, 20 s) and the next dispatch as `EXECUTING`, which is exactly the alternating progress seen. The only exit while the scheduler keeps cycling is the deadline.
3. `runTestFileRoutesV1` awaited that single remote promise before it ever started the local run. The local run therefore began only after the full deadline: the cost of an offload was unbounded by the file's own duration (540 s for a 5.8 s file).

## Why a worker kept accepting and losing the job (probable, not provable here)

The worker and scheduler logs of the machine in `.cache/f/offload-test/offload-reachable.json` (192.168.178.70) are not on this machine, and `repo fleet status` was down at investigation time (sealed implementation could not be promoted: `SEMIO_INSTALLED_DRIFT`, `typescript` unreadable in another agent's lane). From the scheduler code (`🌐️remote-execution/🗓️scheduler/🟦️.ts`):

* `requeue(operation, reason, failure)` only counts `failure=true` requeues against `maximumAttempts` (2).
* Requeues with `failure=false` are not counted at all: a worker that answers `cancelled` ("Worker abandoned the task"), a refusal that is held and asked again, and "Its worker did not return after the scheduler restarted". A worker (or a restarting scheduler/worker pair, both reload whenever the replicated sources change, see `host-log`) that accepts and drops the unit this way cycles `EXECUTING` -> `QUEUED` -> `EXECUTING` for as long as the client waits.
* The per-operation `tried`/`hold` exclusion only helps while another candidate machine exists and a restarted worker keeps its identity.

So the scheduler had no bound on how often one operation may be requeued for any reason, and the client had no bound that depended on the file.

## Changes

Client (the fix for the cost, independent of whatever the worker does):

* Schema-declared policy `remoteGrace` (`🔬️test-file/🔣️.json`, schema `🧬️schema/🔣️.json`): `grace = clamp(baseMs + expected * factor, floorMs, ceilingMs)` with `unknownExpectedMs 10000, baseMs 5000, factorBasisPoints 20000, floorMs 10000, ceilingMs 60000`; `expected` is the measured local duration of the file (`offload-test-measure.json`). For the file above: 16.6 s.
* `🔬️test-file/🌐️remote/⏳️grace/🟦️.ts`: pure `testFileRemoteGraceMsV1` and `testFileSettleWithinV1` (bounded wait, timer always cleared).
* `🔬️test-file/🌐️remote/🟦️.ts`: the port takes `input.signal` (cancels the attempt, ends as `cancelled`) and exposes `expectedMs`.
* `🔬️test-file/🏃️run/🟦️.ts`: when the remote run has not finished within the grace (not with `--remote-only`, which has no local run), the file runs here too. The first to finish wins: a remote win aborts the local run (its signal flows into capacity wait and the process envelope) and adopts the remote rows; a local win aborts the remote attempt through the per-file controller. A local run that cannot start (unmet needs) waits for the remote result instead of skipping. All pending remote attempts are aborted when the run ends. The remote-row adoption moved into one `adopt` function.
* Texts (en/de): `run.remote-raced`, `run.remote-lost`, `run.remote-won`.

Scheduler (worker-side cause):

* `maximumRequeues` (policy `server.maximumRequeues = 6`, declared and required in `🏃️execution/🧬️schema/🌐️remote-execution.json`, wired in `⌨️command` and `🛰️sidecar/🗓️scheduler`): every requeue of one operation counts, whatever its reason; beyond the bound the operation is answered with the existing "run the action locally" fallback (code 14), which the client turns into an immediate local run.

## Tests

* `🔬️test-file/🧪️tests/⏱️remote-race/cases.json` (+ `cases.schema.json`, language-agnostic): the grace table and six race cases (remote answers before grace, falls back before/after grace, hangs, finishes first after grace, loses after grace).
* `🔬️test-file/🧪️tests/⏱️remote-race/🟦️.ts`: validates the cases with Ajv, checks every grace value against the implementation, SQLite and `lodash.clamp`, and checks each race winner against a SQLite oracle and the observed run (who ran, who was aborted, elapsed time bounded by grace + local time).
* `🌐️remote-execution/🗓️scheduler/🧪️tests/🟦️.ts`: new test, an operation abandoned by workers goes back to its requester after `maximumRequeues`.
* Run with `repo test-file`: remote-race 9 pass, scheduler 39 pass, `🌐️remote` 24 pass, `🈵️store-full` 3 pass. `🔬️test-file/🧪️tests/🟦️.ts` has 4 failures unrelated to this change (undeclared-original-repo-build-selection message, `native-jobserver` suite list, Python oracle fixture) from concurrent work by others.

## Open

Confirm the worker-side cause on the worker machine (`host-log` of 192.168.178.70 around 2026-12-08T09:57 to 10:06 UTC+1): look for repeated `assigned`/`retried`/`refused` scheduler events for the test-file action.
