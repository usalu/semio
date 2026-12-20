# Why an accepted remote operation is lost, and what changed (2026-12-20)

Roots: `BUILD` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `RE` = `BUILD/🌐️remote-execution`, `SCH` = `RE/🗓️scheduler`, `SC` = `RE/🛰️sidecar`, `OFF` = `RE/🚀️offload`, `OP` = `OFF/🛰️remote-operation`.

## 1. Evidence (p-11 on g1-m03, run `20261220T000852115Z-65885-y2x6gm`, the one that compiled at 5000 units per minute)

| Time (UTC) | Source | Event |
|---|---|---|
| 00:08:52 | requester log | `repo fleet run --on=g1-m03 cargo build ...` started; `cargo build accepted by g1-m03.`; progress `2133 of 8192` and then the same line for 8 minutes |
| 00:17:26.6 | `.cache/f/sidecars/build-scheduler.log` | `code changed, restarting (deferred 1830 s ...; changed: .../🌡️host-capacity/🧹️relaunchable-services/🟦️.ts ...)`: the scheduler hands over for an edit of a foreign library of its closure |
| 00:17:27 | scheduler log | successor `restored 9 operations ... 9 waiting for their workers`, 18 workers register again within 3 s, `3 x retried: Its worker returned without the task` |
| 00:17:39 | requester log | `Fleet execution infrastructure failed. silent after attach; last scheduler row EXECUTING 11489 ms ago; attach first-row deadline 10000 ms; original client subscription held: no`; the driver retries (`retry 1 no worker`) |
| 00:17:10 | mesh `log` g1-m03 | `ready: event loop stalled for 23167 ms` (one stall of 23 s, 25 of 245 ticks later than 100 ms in 5 min) |
| 00:18:35 | mesh `log` g1-m03 | `worker cancelled: 7a48bf73-...1 cancelled 1`: the build, still running, is cancelled 56 s after its requester left (`lingerSeconds` 5 plus the resume grace) |
| 00:13 to 00:19 | requester logs of p-12, hub1, hub2 | the "no worker could take the operation" of the retries is `No compatible worker can accept this action (... pinned to g1-m17 ... excluded by memory)` (placement decline of the retry while the orphaned first attempt still held the pinned machine) |

Host: load average 72 on the coordinator, which hosts the scheduler, the cache and 12 requester `repo` processes.

## 2. Root causes (in the order they hurt)

1. **The requester gave the operation up for a silent re-attach.** After a scheduler hand-over (or any broken stream) `executeOffloadV1` re-attaches by operation name (`WaitExecution`). A re-attach that does not deliver its first row within `deadline.reattachMilliseconds` (10 s, counted from the connect) returned `infrastructure` at once. At load 70 a new scheduler (restoring a journal, 18 workers registering) and a starved requester process need more than 10 s. The ride-through the client has for a missing server (`rideThroughMilliseconds`, 60 s) was not applied to this case. The giving-up leaves the operation without a subscriber, so the scheduler cancels the running build after its linger.
2. **The linger of an unsubscribed operation is 5 s (`lingerSeconds`)**, a number made for one-unit offloads. A pinned remote build that lost its requester for a hand-over or a stall was cancelled on the worker within a minute, and the machine stayed excluded meanwhile, so the retry was declined (`no worker could take the operation`).
3. **A pinned operation was failed back instead of queued.** `requeue` finished every requester operation with `... and no other machine can take the action` when no other registered worker was compatible. A pinned operation has no other machine: when its worker left the roster (agent restart, `worker-lost`) the operation failed although the worker returns within seconds; and the machine that failed it was put on the operation's `tried` list, so it could not take the operation back.
4. **Heartbeat lease 30 s under load.** A worker that runs an action but stalls its event loop for 23 s (observed) and misses two heartbeats was dropped as `worker-lost` (`leaseSeconds` 30), its actions were requeued and (see 3) failed back.
5. **The drain of an agent restart is 6 minutes** (`agent.drainMilliseconds` 360 000). A code edit in the agent closure (`/🌐️remote-execution/` is own code of the agent, edited all day) drains the worker, waits for its actions at most 6 minutes and then aborts them (`controller.abort()` in `runRemoteExecutionWorkerV1` kills every running action). Cold builds run for an hour. The log lines `worker-left` of eight workers within 40 s at 00:08:30 to 00:09:12 are such restarts.
6. **The requeue limit of the client is 20 s** (`deadline.requeueMilliseconds`): when the worker drops the operation and it is queued again, the requester declines after 20 s (`queue-timeout`), a number for units that compile locally instead.
7. **Not ready workers (9 of 21).** `repo fleet why-not-ready`: `working in stage native/repo-mcp/dependencies` for m04, m06, m16, m20, m21, m22 (the stages restart whenever the replicated tree changes: `the replicated tree changed 0 s ago; the next stage waits for 20 s without a write`), `lease-held`/memory guard for m12, no record or a stale one for m01, m05, m08, m09, m18, m19 retired. A worker that is ready and executes must not be pushed down by a stage of the ready loop: the loop already yields to a release build seen in the process list (`⏸️release-yield`), but not to what the worker itself runs.

Not a cause (checked): a readiness flip does not cancel actions in flight (`admit` refuses new work with `not-ready`, `deregister` and `drop` run only on shutdown, replacement and lease loss), and the scheduler hand-over loses nothing (journal plus final table, see `lossless-sidecar-handover.md`).

## 3. Changes (schema first, vectors plus independent oracle)

| Area | Change | Schema value | Test |
|---|---|---|---|
| Requester, silent re-attach | `executeOffloadV1` takes `retrySilentAttach`; the remote operation client sets it, together with `rideThroughMilliseconds` = `timeouts.operationRideThroughMilliseconds` (300 000) and `requeueMilliseconds` = `timeouts.operationRequeueMilliseconds` (240 000). A silent re-attach is an outage like a refused connection: the attach is tried again with back-off until the ride-through is spent. The one-unit offload keeps ending at once (it compiles locally) | `OFF/🧬️schema/🔣️.json` `timeouts.operationRideThroughMilliseconds`, `timeouts.operationRequeueMilliseconds` | `OFF/🧪️tests/🛟️operation-ride/` (5 cases, `🐍️.py` model) |
| Scheduler, linger | an operation that carries the `semio-operation` property outlives its requester for `operationLingerSeconds` (180), a unit for `lingerSeconds` (5) | `BUILD/🔣️policy.json` `server.operationLingerSeconds`, schema `🏃️execution/🧬️schema/🌐️remote-execution.json` | `SCH/🧪️tests/📌️pinned-operations/` |
| Scheduler, pinned requeue | a pinned operation whose worker left is queued for that machine again (the `unmatchedSeconds` sweep bounds the wait), never failed back, and its `tried` list does not exclude the pin | | same |
| Scheduler, lease | a worker that runs an action may stay silent `busyLeaseFactor` (4) leases (120 s) before it is lost; an idle one one lease | `server.busyLeaseFactor` | same |
| Agent restart | `agent.drainMilliseconds` 3 900 000 (the longest action, `maximumActionSeconds` 3600, plus a margin): a code edit never cuts a build in flight; the reload of an idle agent still happens within the 15 minute law (`maximumDeferral + grace`) | `SC/🧬️schema/🔣️.json` | `SC/🧪️tests/🔁️restart` (bound and law split by role) |
| Ready loop | the agent writes `.cache/f/remote-execution-running.json` (pid, running, time; rewritten every 15 s, removed when idle); `releaseBuild` of the ready ports is now `releaseBuildRunningV1() \|\| workerExecutingV1(root)`, so a ready worker that executes an action defers the refresh of its stages (`yield`, the decision `idle`) | `SC/⏸️release-yield/🧬️schema/🔣️.json` `workerExecuting` | `SC/⏸️release-yield/🧪️tests/🏗️worker-executing/` |

## 4. Remaining (not done here)

- The scheduler still restarts for an edit of a foreign library in its closure (here `🌡️host-capacity/🧹️relaunchable-services`): with the changes above the hand-over costs a re-attach, not the build, but the `scope.own.scheduler` rule (`/🌐️remote-execution/` only) with `foreign` quiet times for the rest is the owner's decision.
- Workers that are `working` for a stage because the replicated tree never stays quiet (m04, m06, m16, m20, m21, m22): the stages restart on every foreign edit; a quiet-time bound per stage is the follow-up. The yield above only protects workers that are already ready.
- A worker whose agent is aborted for another reason (the scheduler moved, the compiler changed) still aborts its actions; both are rare and named in the log.

## 5. Verification and delivery

- Tests (`repo test-file`): `OFF/🧪️tests/🛟️operation-ride/` 1 pass (5 cases against the Python model); `OFF/🧪️tests/⏱️timeouts/🟦️.ts` 26 pass, 2 fail that do not touch this work (an aborted upload under the load of the host, the cache with observed response delay), the existing silent-attach test still passes (units end at once); `SCH/🧪️tests/📌️pinned-operations/` pass (9 scenarios against the Python model); `SC/⏸️release-yield/🧪️tests/🏗️worker-executing/` 2 pass; `SC/🧪️tests/🔁️restart/` pass (the 15 minute law now holds for the idle agent: deferral plus grace; the drain bound covers `maximumActionSeconds`). `SCH/🧪️tests/🟦️.ts` had 4 lease tests that expected the old single lease for a worker with a task; its harness now passes `busyLeaseFactor:1` (another agent made that edit while this ran) and the new factor is covered by the new suite.
- Promotion: `SEMIO_REPO_SEAL=promote repo doctor --only=tools` exit 0 at the third attempt (the first two found the promotion lock held by another promotion). Roll: `repo fleet collect --all --what=implementation --wait=420`: answered by 10 workers, 9 requests stay with workers that run builds; the first roll restarted agents that still ran the old 6 minute drain, so builds in flight at 01:33 to 01:41 UTC ended once more (the new bound applies from this roll on).
- Not yet seen: a pass that runs to completion after the roll and returns its `.wasm` (needs a pass of 8192 units that starts after the roll on a ready worker; at the time of writing 8 of the 21 workers were Ready and every candidate the driver tried was `working`, `lease-held` or `replica-catching-up`). The watcher `first-wasm.out` and `watch.out` stay armed; `st.sh` shows the passes.
