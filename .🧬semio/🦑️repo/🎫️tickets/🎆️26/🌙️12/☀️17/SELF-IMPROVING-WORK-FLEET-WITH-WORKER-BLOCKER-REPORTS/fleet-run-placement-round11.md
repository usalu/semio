# Round 11: `repo fleet run --on any` placement (blockers g1-server-1166, g1-server-1167)

## Cause (from /private/tmp/.../o512-1.log and the code)
1. After one pass of pinned, if-idle asks, an `any` run ended with exit 2: the client has no wait. Every ask was `semio-offload=if-idle` plus `semio-pin`, which the scheduler declines at once when the pinned worker has no room (`excluded by memory: 358 of 512 MB`).
2. m03 was asked every time: `rankRemoteWorkersByLoadV1` never dropped a worker the fresh load table marks `absent` (no registered worker).
3. "g1-m10: declined (refused; execution: no-idle-machine)" without reason: after acceptance the scheduler declined with `DECLINED.message (<name>: <free text>)`, which does not match the schema's closed `SafeSchedulerRefusal`, so the command printed nothing. The worker's refusal also carried the measured and needed megabytes only inside free text.
4. m13 and m21 (not asked) are not placement faults: `repo fleet why-not-ready` says m13 "refused by the launcher check (loop-failed)" and m21 "held by the memory guard (Frozen release Cargo preflight failed ...)". They are filtered by checkout readiness (`replica.peers`) before placement, correctly. Their status as "free" in `fleet status` is a load sample, not readiness.

## Fix, and where each part runs
| Part | File | Runs on |
| --- | --- | --- |
| Absent workers dropped from candidates | remote-operation/client `rankRemoteWorkersByLoadV1` | this client |
| Wait in the scheduler's own queue: after the pinned asks, if at least one worker was turned away for a momentary reason and none for a permanent refusal/other failure, one unpinned `semio-offload=queue` submission with queue wait = the declared budget (`--seconds`), under the run's existing deadline (budget + grace, cancellable, ends with the `deadline` fault naming the phase) | client `runRemoteOperationV1`, `remoteDeclineOfV1`; policy `waiting` in schema | this client (the queue itself is the scheduler's, already existing, no scheduler change needed) |
| Progress line that names what it waits for (`line.waiting`, EN/DE), localized decline clauses (`clause.*`, EN/DE) | command, schema texts | this client |
| Closed refusal form after acceptance: `...; <origin> refused by <predicate>: <measured> of <needed> MB`; schema pattern extended | scheduler `refusedMessage` (scheduler process), schema | scheduler process on g1-server (needs restart); the client accepts both forms |
| Worker reports `refusalMegabytes{measured,needed}` with a need refusal | agent `needRefusal`, worker send, `RemoteExecutionTaskResultV1`, `RemoteExecutionAdmissionV1` | worker agent (needs the new worker generation installed); an older worker sends none and the clause then has the predicate without amounts |
Momentary lists are in the schema (`policy.waiting`): excluded slots, cooling, need, silent, pressure, headroom, memory, physical, generation; refused memory, swap, swap-activity, pressure-critical, pressure-warn, files, load, queue-order, ramp, quiet-limit, occupied, slots, disk. Permanent (absent, platform, draining, requester, tried; refusals not-ready, draining, replica-behind, input-differs, ...) fail at once. A permanent exclusion beside a momentary one is simply no candidate. No memory protection or budget was changed; the queued action carries the same peak and the worker still decides authoritatively.

Residual risk: the unpinned queued action may land on a worker whose checkout is behind; it then refuses with a typed fault and the run ends (the scheduler requeues refusals itself). The wait is the full declared budget bounded by the run deadline.

## Restores (stale-worker overwrites, coordinator's message)
- scheduler/placement/standing/🟦️.ts: restored g1-server 2d6aceba (m04's 15a0791e was an equivalent but weaker rewrite: `physical<free` instead of `usable<peak`, no `have/need`). pin-clause test passes (4).
- remote-operation/command/🟦️.ts: restored g1-server be65130a (output argument, artifacts line), then re-edited for this round. local-output, controls tests pass.
- Schema 🔣️.json: keys deadline, dedicatedCommandTokens, unboundNativeOperations present before and after every edit (sha now differs from c473cc5b by my additions only).
- m03's unpublished 📣️demand/🟦️.ts (ddf77778): older shape of the same module; the tree's version is wired to the scheduler and was left alone. The `📦️artifacts` streaming/sealed upload feature of m03 is not ported and not touched: OPEN.

## Verification
- `bun test ./.../🚀️offload/🛰️remote-operation/🧪️tests/waiting.test.ts` (new, python oracle waiting.py, EN/DE) 3 pass.
- `bun test ./.../🗓️scheduler/🧪️tests/🟦️.ts` 42 pass (new: refused-after-acceptance form validated by Ajv against the schema pattern).
- refusal-details, fleet-ranking, dedicated-policy, build, pin-clause, pinned-operations, no-room pass.
- Pre-existing failures not caused here: fleet-parser (expects no `unboundNativeOperations`, contradicting the brief), placement-budget (expects an old no-room text), 🧿️refusal-facts (floor 3276 vs 2048).

## Real offload (16:47, this client)
`SEMIO_LANGUAGE=en repo fleet run --on any --memory=512 test-file .../🔬️unit/🟦️.test.ts`: exit 2. The run could not promote the live tree to a sealed snapshot (another session's `📜️script.ts` imports a missing `retireRepos`), so it ran the newest sound (old) snapshot: output is the old behavior (`g1-m17: declined (refused; execution: no-idle-machine)`, `g1-m02: declined ...`, "Fleet execution infrastructure failed", then 14 No other machine can take the action). The new client code is therefore NOT verified on the real fleet; it is verified only by the tests above. Needs a promoted snapshot and a scheduler restart for the full effect.

## Files
Changed: remote-operation/🔌️client/🟦️.ts, ⌨️command/🟦️.ts, 🧬️schema/🔣️.json; 🌡️load/🟦️.ts; 🟦️.ts (TaskResult); 🛰️agent/🟦️.ts; 👷️worker/🟦️.ts; 🗓️scheduler/🟦️.ts; 🗓️scheduler/⚖️placement/🗣️standing/🟦️.ts (restored); scheduler tests 🟦️.ts (+1 test).
Created: remote-operation/🧪️tests/waiting.test.ts, waiting.json, waiting.py.

## Coordinator follow-up
- `unboundNativeOperations` was obsolete: `dedicatedCommandTokens` replaced it, no code reads it, and fleet-parser forbids it. A stale merge (g1-m21, 14:52) had brought it back and the schema restore kept it. Removed from policy, definition and required list.
- `--memory` above the declared maximum asked the fleet for that unbounded room, although the worker budget is capped. The implicit headroom is now capped by the same maximum.
- placement-budget expects the current no-room text; refusal-facts uses the current memory floor (3276 MB on a 16 GB host).
- Files: 🛰️remote-operation/🧬️schema/🔣️.json, ⌨️command/🟦️.ts, ⌨️command/🧪️tests/placement-budget.test.ts, 🧪️tests/no-room.json, 🌐️remote-execution/🧪️tests/🧿️refusal-facts/🟦️.ts, 📚️library/🏗️build/🏃️execution/🧬️schema/🌐️remote-execution.json (duplicate demand keys removed).

## Correction (coordinator, 12-20 20:50)
The two failing tests about `dev process-matrix` are not outdated. The operation is registered by `📐️policy/🟦️.ts` from `🧾️process-matrix/🔣️.json`, not by the catalogue. That registration and the matching part of `⌨️command/🟦️.ts` (whole-run deadline, phase reporting, retained matrix run) were wiped out by g1-m04's put without a base on 12-20 at 06:46. The lost command version is `ddf2cefe`, identical to the last commit. The merge is prepared outside the tree and lands after the install.
