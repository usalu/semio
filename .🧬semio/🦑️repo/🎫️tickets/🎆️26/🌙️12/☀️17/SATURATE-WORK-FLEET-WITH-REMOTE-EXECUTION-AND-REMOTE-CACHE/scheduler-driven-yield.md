# Scheduler-driven yield of the ready loop, bounded stage retries, honest room (2026-12-20, g1-server)

Roots: `BUILD` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `RE` = `BUILD/🌐️remote-execution`, `SC` = `RE/🛰️sidecar`, `READY` = `SC/🚦️ready`, `YIELD` = `SC/⏸️release-yield`, `SCH` = `RE/🗓️scheduler`.
Read first: `play-remote-cargo.md` section 12, `remote-operation-lost.md`, `worker-ready-round5.md`, `stage-and-sidecar-edit-restarts.md`.

## 1. What the numbers really were (measured at 08:30 CET, `repo fleet status --detail --json`)

The "1.7 to 1.9 GB of room against 7 GB free" is not one divergence but three terms, all in the worker's own capacity ledger (`evaluateRemoteExecutionAdmissionV1`, `🌡️load/🟦️.ts`):

| Term | Where | Size on a 7 GB worker | Who holds it |
|---|---|---|---|
| Floor above physical free memory | `hostFloorMegabytesV1` (3276 to 4096 MB) | 3.3 to 4.1 GB | the host law, correct |
| Unrealized reservations and the stage hold | `readyStageHoldV1`: the refresh stage reserves `max(256, observed x 1.25)` up to its learned peak, charged as a grant on top of what the machine already shows used | 0.3 to 3 GB | the ready loop's own `repo-mcp` / `native` retries |
| Queue order: every local waiter of class `top`, `interactive`, `batch` or `tooling` holds back the `lent` class (`Protocol.classes.*.holdsBack`) | host-capacity schema | the whole room (headroom flips to false) | the stage compiles of the ready loop run with `SEMIO_HOST_CAPACITY_PRIORITY=batch`; their waiters (`command` 6339 MB, `cargo-growth` 969 MB, `cargo` 1136 MB, `run` 6553 MB) are why 8 of the 13 workers report `worker refusing (no headroom)`: "N local request(s) wait; the first ... and a lent unit of 256 MB would delay it" |

So the scheduler's 1.7 to 1.9 GB is `free - floor - stage hold`, and the last term is not a number but a veto: a retried `repo-mcp` stage that queues for memory makes the machine report no headroom at all. A remote `cargo build` (1024 MB, class `lent`) is then declined with "no ready worker has room" although the machine has 7 GB.

## 2. Changes (schema first, vectors plus independent oracle)

### 2.1 Scheduler-driven yield

- `RE/🏃️execution/🧬️schema/🌐️remote-execution.json` (BUILD): `Demand` (queued, pinned, declined, windowSeconds), `DemandReport` (requester, operation, megabytes, pin), `HeartbeatAnswer.demand` (optional); `ServerPolicy.demandWindowSeconds` (300) and `demandMaximumEntries` (512), values in `BUILD/🔣️policy.json`.
- `SCH/📣️demand/🟦️.ts`: `remoteDemandOfV1(origin, ...)` (pure; queued operations the worker may take, operations pinned to it, declined operations inside the window; never the worker's own requester) and `DemandLedgerV1` (one entry per requester and operation, a retry renews it, window and maximum bound it, an operation of the requester that is queued after all settles its entries).
- Scheduler (`SCH/🟦️.ts`): a decline for lack of room records the operation (`demand.record`), a queued one settles it, `demandOf(workerId)` is added to the answer of every heartbeat, `reportDemand` takes a requester's report.
- Requester (`remote-operation/🔌️client`): the client-side "no ready worker has {need} MB of room" fault posts a `DemandReport` (`RE/🚢️status` `reportRemoteExecutionDemandV1`, best effort, 1.5 s) to the new route `POST /v1/fleet/demand` of the scheduler server (`RE/🖥️server`, guard `status`, a non-static caller may only name its own origin). That is the decline the driver `play-remote-cargo-forever.sh` meets, which never reaches the scheduler's own placement.
- Worker (`RE/👷️worker`, `RE/🛰️agent`, `SC/👷️agent`): the heartbeat answer's `demand` goes to `onDemand`; the agent keeps it in `.cache/f/remote-execution-demand.json` (`YIELD`: `writeRemoteDemandV1`, atomic, removed when the answer carries none or the agent stops).
- Ready loop (`READY/🟦️.ts`): the `releaseBuild` port now takes the stage; `releaseBuildRunning() || workerExecuting() || remoteDemandYieldsV1(root, stage)`. `YIELD/🧬️schema/🔣️.json` `demand`: `heavyStages` = native, repo-mcp, dependencies; file stale after 60 s; liveness of the agent pid. The existing decision `idle` of an already Ready worker (`yield` in `readyDecideV1`) keeps the last good generation serving and starts no heavy stage while a remote operation wants the machine. A machine that is not Ready yet never yields (it would never become ready).
- Lending of a refresh that does run: a stage started while the worker is Ready (`lend`) runs in the capacity class `demand.lendPriority` = `background` (`readyStageCommandV1(..., lend)`; the env is not part of the stage recipe, so no stage re-runs), which does not hold back `lent`, and its claim carries `lends: true` (`🌡️load/🪑️stage-claim`: schema `Claim.lends`, `readyStageReserveV1` = what it holds now, so `readyStageHoldV1` is 0). The ledger no longer subtracts growth room for a background refresh, and its waiters no longer veto lent actions.

### 2.2 No tight loop on a failing stage of a Ready machine

Cause of attempts 9 to 27: `readyFailureAppliesV1` compared the failure's digest with the digest of the whole plan, so any foreign edit of the tree made the failure "not apply" and the stage ran at once; for the failure code `stage-failed` the whole-tree stamp also started a retry after 120 s (`readySourceRetryV1`).
- `ReadyFailureV1.stageDigest` (digest of the failed stage's own inputs, recorded at the failure). `readyFailureAppliesV1(failure, digest, stage, stageDigest)` holds while the stage digest equals the recorded one.
- `readyStageRetryV1` (new): a held failure waits for its exponential back-off (30 s doubling to 20 min, jittered, unchanged); a plain stage failure no longer retries early for a change of the replicated tree; source-evidence codes (`source-transient`, `source-in-flux`) keep their tree-driven debounce; a failure whose stage inputs changed retries at once but not before `stageChangeRetryFloorMilliseconds` (300 s) after the failure and not after the back-off. Records written by an older loop have no `stageDigest` and behave as before.
- Native generation: unchanged; a failed `repo-mcp` refresh leaves `done.native` and the installed generation alone, so the machine keeps serving.

## 3. Tests (`bun test`; the coordinator is at memory spare below zero, so `repo test-file` was cancelled by its own 300 s capacity wait)

| Suite | Result |
|---|---|
| `SCH/📣️demand/🧪️tests/🟦️.ts` (14 hand-written cases + 4 ledger cases against `🐍️.py`) | pass |
| `SCH/📣️demand/🧪️tests/🌐️heartbeat.test.ts` (scheduler: report, pin, window, own machine, schema of the answer) | pass |
| `YIELD/🧪️tests/📣️demand/🟦️.ts` (12 cases against `🐍️.py`, write/remove) | pass |
| `READY/🧪️tests/🧯️stage-scope/🟦️.ts` (9 vectors against `🐍️.py`, loop decision `backoff` for 9 tree changes, floor, bound) | pass |
| `RE/🧪️tests/🪑️stage-claim` (holds now with `lends` rows, oracle regenerated) | pass |
| existing READY, YIELD and SCH suites (36 files) | pass except two failures that are peers' in-flight edits: `🩺️workers` (`readReadyWorkersAsyncV1` not exported) and `📦️dependency-capacity` (`NativeDirectoryCapacityExceeded`) |

## 4. Not done, honest limits

- A refresh stage already running when demand appears is not cancelled (a started stage is never preempted); it continues in the `background` class. Cancelling it through the existing `cancel` file is the next lever if it still shows.
- The 4 GB host floor and the light lane stay: they are the host law, not a defect.
- The `ready` yield text still uses the code `release-build-running` (text widened to name remote operations).
- Rollout and the 6-worker verification are in section 5.

## 5. Delivery and what was verified

- Promotion: `SEMIO_REPO_SEAL=promote ... repo doctor --only=tools --language=en` exit 0 at the first attempt (08:05:56Z).
- Roll: `repo fleet collect --all --what=implementation --no-wait` (14 requests, 08:07Z) and `--what=implementation-refresh` (08:11Z). The coordinator's own scheduler (restarted onto the new code at 07:44:59Z by its own-code rule) and agent (08:07:23Z) run the change: the end-to-end chain scheduler heartbeat answer -> agent -> `.cache/f/remote-execution-demand.json` was seen live on g1-server (`{"queued":1,...}`, rewritten on every beat).
- Other workers: the first answers say `kept 1 (the replica of the worker applies no events from the group: its live tree is behind)` (m08) and `repo fleet status` still prints `code unknown (older agent)` for the workers at 09:21 CET, so they have not taken the agent code yet (replica backlog; the agents restart by their own rule after the replicated tree reaches them). Until they do, their ready loops neither read the demand nor lend.
- Verification target (remote `cargo build` of `play-remote-cargo-forever.sh` accepted on at least 6 workers at once): NOT reached at the time of writing. State at 09:21 CET: accepted so far by m03 (11), m10 (4), m14 (4), m13 (3), no new acceptance since 09:11 CET; `fleet status --detail`: 6 machines with headroom (m03, m06, m08, m10, m16, m18) but the offloaded rustc units of all requesters keep every one of them at 5 to 12 running grants, and the refusing ones name their local waiters (`command`, `cargo-growth` of class `batch` or higher) as the reason, which is exactly what the lend class removes once their agents and ready roles run the new code. The driver was not touched. `🗑️generated/accepted-census.sh` prints the per-worker acceptance counts of the driver logs; run it after the workers show `code <hash>` instead of `older agent`.
- Failing suites outside this change (peers' in-flight edits, not touched): `🩺️workers` (missing export), `📦️dependency-capacity`, `remote-operation/⌨️command` and most of the `remote-operation` client tests (`fleet run` argument parsing), `👷️worker` blob-bound vectors, `🏋️unit-admission`, `🎟️lease`, `🧿️refusal-facts`, `🪑️stage-claim/🏃️run` (the fake `repo` is no longer found by `readyRepoBinaryV1`).

## 6. Next steps for the owner
1. Re-run `🗑️generated/accepted-census.sh` after `repo fleet status` shows the new agent code on the ready workers; the expectation is that the retried `repo-mcp` stage of a Ready worker yields (`idle`, the yield line now names remote operations) and that its refresh, if it runs at all, runs as `background` with no hold.
2. If a running refresh still blocks lending, cancel it through its `cancel` file when the demand file becomes non-empty (one line in the watcher of `runReadyStageV1`).
