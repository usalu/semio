# Resident Service: Plan Hangs After an Earlier Worker or Plan Died

Status: **no definite root cause found, no code edits made** (per the brief: document the strongest hypothesis, make no speculative edits).

## Where the hang is (evidence, high confidence)

Logs: `/var/folders/27/msdz25sd5xx04nb0td9hgn0w0000gn/T/semio-repo/501/host-ff89b54f221c.log` (also `host-3f10f8f2ce16.log`).

Healthy plan, in order (log lines 24-34 of `host-ff89b54f221c.log`, and 14634-14640 after a fresh service):

1. `[capacity] admitted graph-plan ...` (service)
2. `[graph-snapshot] {...}` (worker, `slice-pool/worker.ts`)
3. four `build:source-admission` lines (worker, `📥️source/🔏️closure/🏗️compiler/🟦️.ts:17,37`)
4. `[graph-sealed-selection] {"refused":"unsealed"...}` (worker, `🕸️graph/📥️load/🟦️.ts:646`), then `graph:slice-worker` lease activity.

Hung plans stop **after step 3 and before step 4**, with the worker alive and silent:

| log line | plan | what came right before it in the same service |
| --- | --- | --- |
| 14459-14603 (18:28-18:45) | `repo-2` digest 5c00 | `request-failed ... Observation descriptor changed during read` (line 14445) |
| 31262-31434 (19:10-19:27) | `repo-2` digest 71bc | a plan that completed normally (`build:graph complete`, `[graph-seal] quiet`) |
| `host-3f10f8f2ce16.log` (18:00-18:10) | `repo-2` digest 1254 | two plans that failed with `Complete closure record index required` (retire-optional-headroom path) |

Facts that follow:

- The pool admitted the load and spawned the worker. Capacity was booked in full (5414 MB), so no growth, `SIGSTOP`, `warden-held`, `alone-waiting`, `predecessor`, or `queued-pool` decision appears. Those all emit non-quiet progress rows; the client instead shows the generic `host-slice-owners-worker-quiet` text, which only means "worker running, no original progress".
- So the pool, governor and `sharing` bookkeeping in `🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs` and `🏛️service/🌐️host/🟨️.mjs` are in a normal "running" state. The blocked component is the worker, in the code between the end of `build:source-admission` and the `[graph-sealed-selection]` write: `readSealedSelectedGraphV1` -> `readBuildOwnerRegistrySourceV1`, then `readSealedSelectionV1` -> `loadGenerationGraphV1({sealedOnly})` (`preflight`, `identity`, `implementationRows`, `engine.read` of the sealed pointer under a shared store lease, all wrapped in `withResidentSliceNativeRecheckV1`).
- Idle on unix sockets with 3 s CPU matches an `await` on a cross-process RPC (lease registry/daemon, host-capacity gate, native image roster), not a CPU loop and not the pool.
- A fresh service does not hang, so the blocking state is held by something that the service lifetime owns or that `repo service host stop` releases ("leases released" is logged on SIGTERM), and that survives an earlier worker/plan/client being killed.

## What I ruled out in the resident code

Read in full: `slice-pool/🟨️.mjs` (`execute`, `runWorker`, `share`, `handover`), `service/host/🟨️.mjs` (`runPlan`, `attach`, `startJob`, `run`, `handleConnection`, `drainAndExit`), `delegate/🟨️.mjs`.

- Client death: the socket `close` handler aborts every request controller; `attach.gone` removes the client and aborts the job with its last client; `share.leave` removes the group from `sharing` and aborts it. A killed client does not leave a job or a group "taken".
- Worker death (`SIGKILL`, `slice-killed`): `worker.on("exit")` -> `finish(reject)` -> `bounded(gone)` -> `releaseSlot()` (clears `aloneBy`, decrements `active`, `pump()`), then the restart/cut loop. `watchLife()` additionally reclaims a worker that died without an exit event. No path leaves `active`, `occupants`, `aloneBy`, `handing` or `waiting` stale.
- `handing` (set by `handover(error)`) makes `execute` throw, which is an error to the client, not a silent wait.
- `grow()`/`parked`/`holding` `SIGSTOP` the worker, but all of them emit `reservation`/warden rows and need a worker above its grant; the hung workers were at roughly 250 MB of a 5414 MB grant.
- The warm delegate pool (`🏊️delegate`) is only used for task execution (`take`/`run`), not for graph slices.

## Strongest hypotheses (ordered), none confirmed

1. **A cross-process custody left by the killed worker/client that the next worker waits on without a queue notice.** Candidates on the worker path: the shared store lease on `repository-graph-facts:<root>` taken by `generationHostV1.storeOptions` (`🕸️graph/🕰️host/🟦️.ts:256`), the exclusive `repository:graph-optional-lru` / `graph-cache-inventory` leases (the `retireOptionalGraphHeadroomV1` path that threw `Complete closure record index required` runs under `image.withExclusiveMaintenance`, `📥️inputs/💾️storage/🟨️.mjs:122-130`), and the native image maintenance/roster (`withNativeRecheckWindowV1`). A dead or never-released holder in one of these makes a later shared reader wait while `onLeaseQueueNoticeV1` stays silent, which produces exactly the `worker-quiet` text.
2. **Snapshot lane custody.** All three hung plans bound lane `repo-2` (`/Users/ueli/.l/3f08/s/repo-2`); lanes are guarded by `📸️snapshot/🔒️lease/🟦️.ts` (`owner`, `generation`, `started-at`, plus an exclusive `.snapshot-leases` custody). A lane whose recorded owner is the long-lived service (alive, so `holderAlive` stays true) is never reclaimed until the service stops. This would block rather than refuse only if a caller waits on it; I found no such waiting caller in the resident code, so this is weaker.
3. Observation-restart loop on the replicated tree (`Input observation anchored at ... reported a change ... Waiting 250 ms, then restarting`): would print, so unlikely for these hangs.

## What to capture on the next occurrence (needed to confirm 1 or 2)

Do this before stopping the service; none of it stops anything:

- `ps -o pid,stat,etime,time,command -p <slice worker pid>` (state `T` would mean `SIGSTOP`, i.e. a pool or warden pause; `S` means an `await`).
- `sample <worker pid> 3` or `lsof -p <worker pid> -U` to see which socket it waits on.
- `ls -la ~/Library/Caches/semio/lease-registry/*/` and the `*.json` records whose `pid` is dead; `ls ~/Library/Caches/semio/host-capacity/{grants,asks,queue}`; `cat /Users/ueli/.l/3f08/s/repo-2.lock/owner` and check that pid.
- The stderr tail of the worker is already kept by the pool (`[slice-exit] tail`), so killing the worker once (`kill -TERM <worker pid>`) prints its last 600 bytes of stderr in the service log, which names the last lease/phase it entered.

## Fix

None applied. A fix without the blocked call named would be speculative (for example a watchdog that kills a worker silent for N seconds would hide the cause and, with `restart:true` semantics, could loop). Once the capture above names the blocked lease or custody, the fix belongs at that custody (dead-holder reclaim or a bounded wait with a lease-wait notice), with a language-agnostic JSON fixture test next to it following the existing `🧪️tests/🔒️lease-wait` pattern.

## Changed files

None (this document only).
