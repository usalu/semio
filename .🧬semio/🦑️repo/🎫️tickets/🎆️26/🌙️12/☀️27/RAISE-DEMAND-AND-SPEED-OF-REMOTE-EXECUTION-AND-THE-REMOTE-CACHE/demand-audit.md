# 🔎 Why whole builds, typechecks and test files do not reach the workers (read-only audit, 27 December 2026)

Agent: read-only audit. Nothing in the repository was changed. No cargo, typecheck, test, git command, restart, collect, reset or sync was run. Work folder for raw outputs: `/private/tmp/claude-501/s/123895418084/scratchpad` (samples, JSON and counts, not kept).

Labels: **measured** = read from a live output or a file on disk; **code** = read from source (file:line); **inferred** = my reasoning from the two, not checked.

Read first: `dispatch-2026-12-26.md`, `workers-2026-12-26.md`, `worker-room-2026-12-26.md`, `fleet-observation-2026-12-26.md` (all in the ticket SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE).

## 0. Three facts that change how to read the numbers

1. **The scheduler log is a 26 December copy, not a live log.** The file the notes name is `…/SATURATE…/🗑️generated/day-1226/dispatch/scheduler.log` (10 236 lines). Its last line is 26 Dec 14:46 UTC. The live scheduler started 27 Dec 03:41 UTC (measured, `repo remote-execution status`). No newer scheduler log was found in the places searched (`~/Library/Logs/semio-fleet-*.log`: the execution log stops at 14 Dec; `~/Library/Application Support/semio/fleet`: no log). So "last 24 h" from the log means **26 Dec 04:45 to 14:46 UTC (10 h of log)**. The counts in section 1 are for that window and for the whole file.
2. **The live scheduler counters are small.** Measured, `repo remote-execution status` (scheduler up since 03:41 UTC): queued 1, executing 4, completed 39, failed 14, cancelled 95, refused 42, retried 48, offloadRejected 13, queue wait p90 2 526 ms, max 35 103 ms.
3. **The stage files are real and were compared by path.** `~/.local/share/semio/5a8-1-stage/tree` has 53 files under the remote-execution and host-capacity folders; `common-batch-7-stage/tree` has 57. Section 1 says what each stage changes for each reason. Only the diff was read; nothing was run.

## 1. Every reason the scheduler or a worker refuses or does not place work

### 1a. Counts from the scheduler log (measured)

Whole file: 4 139 `scheduler refused:` lines, 288 `declined:` lines. The reason text is taken from the refusal line.

| Rank | Reason (lead token) | Whole file | 26 Dec 04:45 to 14:46 UTC | Where the code says it (file:line) | Stage that changes it |
|---|---|---|---|---|---|
| 1 | `not-ready` (worker not Ready: silent, working, no-capability, stage-held, behind) | 2 450 | 150 | worker: `🚀️offload/🛰️remote-operation/👷️worker/🟦️.ts:59,61,64,97,100,103,113`; agent: `🛰️agent/🟦️.ts:66`; checkout-test worker: `🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts:124,139,185,190` | 5a8: scheduler cool-down becomes per kind (`🗓️scheduler/🧊️cooldown/🟦️.ts`). Common-batch-7: worker holds test-file while test programs are held (`…/👷️worker/🟦️.ts`, new `🔬️test-file/🩺️program-end`) |
| 2 | `memory` ("no headroom: memory") | 811 | 109 | need rule: `🌡️load/🧮️need/🟦️.ts:93` (`refuse("memory")`); worker message: `👷️worker/🟦️.ts:826` | not changed by either stage (the rule file is not in either stage) |
| 3 | `swap-activity` | 182 | 98 | need rule: `🌡️load/🧮️need/🟦️.ts:86` (swap ≥ 16.4 MB/s on 16 GB) | not changed |
| 4 | `queue-order` (waits behind a lane or waiter) | 166 | 39 | host capacity: `🎫️gate/🟦️.ts:569,595` (`laneDeferred`) | 5a8: a lane grant only blocks a waiter for `wait.agingMilliseconds` (`🏃️…/📏️decision/🟦️.ts`, `🛤️light-lane/🦀️.rs`). Effect: waits end after the aging time. The value was not read |
| 5 | `pressure-warn` | 153 | 68 | `🌡️load/🟦️.ts:121-122,156`; need rule `🌡️load/🧮️need/🟦️.ts:97` | not changed |
| 6 | `swap` | 139 | 64 | `🟦️.ts:32` (refusal type); host capacity `📏️decision/🟦️.ts` | 5a8 light-lane aging (indirect) |
| 7 | `replica-behind` (worker's replica lacks the revision) | 126 | 58 | `🚀️offload/🛰️remote-operation/👷️worker/🟦️.ts:69` (`behind`) | not verified in either stage |
| 8 | `input-differs` (file differs from base) | 34 | 5 | `🛰️remote-operation/👷️worker/🟦️.ts:69,80` (`base`) | not verified |
| 9 | `pressure-critical` | 21 | 8 | `🌡️load/🧮️need/🟦️.ts:85` | not changed |
| 10 | `draining` | 7 | 2 | `🛰️agent/🟦️.ts:65` | not changed |
| 11 | `disk` | 7 | 7 | `🛰️agent/🟦️.ts:74` | not changed |
| – | `no-capability` (cargo) | 292 (in the `not-ready` count above) | 10 | `🛰️remote-operation/👷️worker/🟦️.ts:61` | common-batch-7 changes the checkout-test policy (`📐️policy/🟦️.ts`); effect not read in full |
| – | unparsed | – | 37 | – | – |

Declines (`scheduler declined:`), 288 in total, 118 in the window: most say "excluded by headroom" (83), "excluded by memory" (77+), "excluded by need" (43). Declines are decided by the scheduler's placement (`🗓️scheduler/⚖️placement/🗣️standing/🟦️.ts`). Common-batch-7 adds a `reserved` state and a rule that leaves the hub out when it is busy (`placementSparedV1`: busy cores ≥ 700 ‰ or less than 4 096 MB free).

### 1b. By kind of work (measured, partial)

The refusal line does not name the kind of work for most refusals. What the log does name:

| Kind | Lines naming it, whole file | Window | Note |
|---|---|---|---|
| typecheck (`typecheck needs 8448 MB`) | 67 declines or refusals | 9 | memory ask 8 448 MB |
| test-file (`test-file needs 1536 / 1621 / 3494 MB`) | 71 | 26 | memory ask per file |
| cargo (`cargo needs 562 MB`, cap) | 1 | 3 (plus 10 capability) | |
| cargo missing (`lacks the capability cargo`) | 292 | 10 | seven from semio-g1-m21 in the window, three from "Uelis-Mac-mini" |
| graph operations | 0 | 0 | none in the log |

So for typecheck and test-file, "memory" is the reason. For whole compile units, the log does not name the kind; the 634 unnamed window refusals are not split by kind (**not found**).

### 1c. Which machine refuses (measured, window, host name mapped to worker)

| Worker | Refusals (window) | Note |
|---|---|---|
| g1-m08 | 272 | not in the scheduler's worker list today (absent); still refusing in the log |
| g1-m01 | 72 | host `ueli-workstation-mac-mini-m6` |
| g1-m16 | 55 | |
| "Uelis-Mac-mini" (no suffix, unmapped) | 39 | |
| unparsed | 37 | |
| g1-m17 | 27 | |
| g1-m22 | 26 | |
| g1-m15 | 23 | host `Uelis-Mini-6` |
| g1-m21 | 23 | |
| g1-m07 | 23 | host `Uelis-Mac-mini-8` |
| g1-m18 | 17 | host `Uelis-Mini-4` |
| m03 / m06 / m11 (host prefix shared, not split) | 15 | |
| g1-m02 | 12 | host `Uelis-Mac-mini-3` |
| g1-server (hub) | 4 | |

Host names are shared by several workers (see `ueli-workstation-mac-mini-m4` for m03, m06, m11), so those counts are not split. Inferred from the notes: `Uelis-Mac-mini` is an old name, not mapped.

### 1d. Stage effects, by reason (read from the diff, not run)

- **5a8 (`5a8-1-stage`)**: cool-down becomes per work kind (not-ready no longer blocks every kind; kind maximum 60 s). Silence rule changed (`🛰️sidecar/🚦️ready/💔️silence`). Light-lane aging for the lent class (`queue-order`, `swap`). Pool gives back room when the scheduler has demand (`🛰️sidecar/🏊️pool`). Need-rule file itself is **not** in this stage (memory, swap-activity, pressure reasons unchanged).
- **common-batch-7 (`common-batch-7-stage`)**: worker holds test-file while its test programs are held. Serving rule can use a last-good version (`🍽️serving/🛟️last-good`). Placement adds a `reserved` standing state and coordinator-yield (`placementSparedV1`, busy ≥ 700 ‰ or < 4 096 MB free). Held stages in the ready loop. Load schema adds the coordinator numbers. Host-capacity schema: one `if` changed. **Neither stage changes the memory rule, the floor, or the admission formula.**

## 2. Live state per worker (measured)

Source: `repo remote-execution status` (14 workers registered with the scheduler), `repo fleet status --section=hosts --json --language=en` (23 origins), `repo fleet why-not-ready <worker> --language=en` (exit 1 = not ready; reason printed).

Workers that carry `semio-serving=recovery` or have headroom false (10):

| Worker | Ready? | Reason (why-not-ready) | Headroom (scheduler) | Why headroom false / note | Host state (age) | Local queue | Free MB (avail) |
|---|---|---|---|---|---|---|---|
| g1-m01 | no | roles switched off by `SEMIO_READY=off` in the service environment (operator) | true | – | free (10 s) | 0 | 6 749 |
| g1-m02 | no | working in stage 0/7 | **false** | memory/swap; busy | busy (9 s) | 1 | 4 225 |
| g1-m03 | no | working in stage 0/7 | true | – | stale (205 s) | 1 | 5 237 |
| g1-m06 | no | refused by launcher check (stage-held) | **false** | disk; busy | busy (46 s) | 2 | 5 286 |
| g1-m11 | no | refused by launcher check (stage-held) | **false** | headroom; busy | busy (16 s) | **12** | 4 513 |
| g1-m15 | no | working in stage 0/7 | **false** | stale (314 s) | stale | 6 | 4 247 |
| g1-m16 | no | working in stage 0/7 | **false** | headroom; busy | busy (48 s) | 3 | 6 130 |
| g1-m17 | no | working in stage 0/7 | true | – | free (12 s) | **10** | 4 381 |
| g1-m22 | no | refused by launcher check (stage-held) | **false** | headroom; busy | busy (14 s) | 4 | 4 638 |
| g1-server (hub) | not a worker: "No worker named g1-server is known to the fleet store" | – | true | cpu 100 %, load | busy (2 s) | 0 | 13 043 of 32 768 |

Other workers in the scheduler list (headroom true): g1-m07 (queue 8), g1-m10 (queue 0), g1-m18 (queue 3), g1-m21 (queue 1). The scheduler list has 14 workers. g1-m04, m05, m08, m09, m12, m13, m14, m19 and m20 are not in it (measured): m12 and m14 are "free" in the hosts sample but not registered with the scheduler.

Hosts that are not in any scheduler list: g1-m04 (offline 233 617 s), g1-m05 (free, 65 GB, receive-only warning), g1-m09 (unknown), g1-m13 (offline), g1-m19 (offline, retired), g1-m20 (free, age 88 s), g1-m14 (free, not registered).

## 3. What the 51 local waiters are (measured for the count; contents **not found**)

- **Count (measured).** `repo fleet status --section=hosts --json`, `execution.queued` per worker: m11 12, m17 10, m07 8, m15 6, m22 4, m16 3, m18 3, m06 2, m02 1, m03 1, m21 1, m01 0, m10 0. Sum 51. Matches the brief.
- **Where it comes from (code).** The load report sends `queued: view.waiters.length` (`🌐️remote-execution/🌡️load/🟦️.ts:190`). The waiters are the host capacity gate's queue: files `queue/<arrival>-<id>.json` in the machine-wide folder `~/Library/Caches/semio/host-capacity/` (`🌡️host-capacity/🎫️gate/📖️status/🟦️.ts`: `hostCapacityDirectoryV1` ~line 26–30, `readWaiters` line 236). Each waiter holds a pid, a requester pid, an operation and a memory figure (`HostWaiterV1`).
- **Read-only routes tried (measured):**
  - `repo fleet mesh call g1-m17|g1-m11|g1-m07 status --json`: works and is read-only, but the output has no queue or waiter field.
  - `repo fleet mesh call g1-m17 log --json`: no capacity or queue line in the logs. Only one unrelated line: "12 unit(s) wait … cache root(s)" on m17 (upload spool, not capacity).
  - `repo fleet mesh call g1-m17 listing --input={"dirs":["Library/Caches/semio/host-capacity/queue"]}`: **refused**: the listing is limited to the worktree; the folder reports `missing`.
  - Shared store `/Users/Shared/semio-store/v1/origins/<worker>/` (`grants.json`, `memory.json`, `pool.json`, `host.json`): no waiter list. `grants.json` holds granted work only (m17: 10 rows, 3 048 MB booked; m11: 14 rows, 5 744 MB; m07: 14 rows, 6 357 MB).
  - `repo capacity status --json` shows waiters, but only for the machine it runs on (the hub). Not run, since it is the hub's own queue.
- **Result.** No read-only route gives the kind, memory asked, age or requester of a worker's waiters. **Not found.** Route needed: a read-only verb in the mesh gate set (`status`) that prints the waiter files, or a store file written by each worker.
- **Inferred.** The waiters are local requests (own builds, interactive commands, graph readers) that wait for local memory. CPU is idle while they wait because the free memory above the floor is too small. Example: m17 has 4 381 MB available and a floor of 2 457 MB, so 1 924 MB of room; the log shows its ledger admitting only 1 408 MB for a lent job at one moment, which is below a 1 536 MB test file. The "unit spool" line on m17 is a different queue (unit uploads to cache).

## 4. Memory each operation asks for, and who can admit it

### 4a. Policy numbers (code)

| Kind | Asked MB | Source (file:line) | Measured note |
|---|---|---|---|
| typecheck (gate) | **8 448** | `🌡️load/🧮️need/🧬️schema/🔣️.json` Policy `classes.typecheck` | measured peak 7 167 MB, booked as highest peak + 15 % |
| test-file (gate, one file) | **1 536** default; declared per file 512 to 16 384 MB (file budget rows 900 to 4 600 MB) | same file, `classes.test-file`; `declared` bounds | measured peak 580 MB |
| cargo (undeclared gate group) | **6 144** cap (jobs × 1 536) | same file, `classes.cargo` | no measured peak |
| compile unit (cargo unit) | learned peak of its class, else the action default | `🌡️load/🧮️need/🟦️.ts` (`remoteExecutionNeedMegabytesV1`, the `learned` argument); unit size not in the policy file read | **not found** (no number read) |

### 4b. Admission arithmetic (code)

- Floor: `hostFloorMegabytesV1` (`🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts:206`): share of total memory, clamped. **Measured:** the scheduler's refusal text says "floor of 2457 MB" for 16 GB, that is 15 %.
- Need rule (`🌡️load/🧮️need/🟦️.ts:85-98`): `room = available − floor − ungrown`; refused if `room < need` (with yield only for background work), and refused by the ledger if `need > ledger room`, and by warn/warden rules.
- Placement width (`🗓️scheduler/⚖️placement/🟦️.ts:161`): `min(available − floor, ledger room) − committed`. **Note:** the brief writes `available − 1024`. The code says `available − floor`. The 1 024 figure appears in the light lane and the pool, not in this width.

### 4c. Which 16 GB workers can admit each kind (computed on the measured sample)

Floor 2 457 MB, 17 online 16 GB machines (m13 and m19 offline and excluded). Sample: `repo fleet status --section=hosts`, ages 2 to 314 s.

| Kind | Needs available ≥ | 16 GB machines that fit now | Highest available seen now |
|---|---|---|---|
| typecheck 8 448 | 10 905 MB | **0 of 17** | 7 809 MB (m12) |
| test-file 1 536 | 3 993 MB | 17 of 17 by memory alone; then the **ledger** limits it (log: 1 408 MB on m17 at one time, 5 312 MB at another) | |
| cargo cap 6 144 | 8 601 MB | **0 of 17** | |

- **Inferred:** typecheck needs at least 10.9 GB free out of 16 GB, meaning the rest of the machine uses at most 5.5 GB. The sample shows 4.2 to 7.8 GB free, so no 16 GB worker can ever take a typecheck in its present load pattern. It becomes possible only on a near-empty machine.
- **Inferred:** the hub (32 GB, floor about 4 915 MB) has 13 043 MB available, room 8 128 MB, which is 320 MB short of the typecheck need. The hub is not a typecheck target either.
- **Conflict to note:** `g1-m05` (65 GB, floor about 9 817 MB) reports free and fresh (8 s) in the hosts sample, so it would fit typecheck (room about 12 500 MB). The earlier worker report (26 Dec) said m05 was unreachable. Not resolved; **measured today** from the host sample only.

## 5. What is not done, and what would settle it

- **No live scheduler log.** A live refusal count for the last 24 h needs the running scheduler's log (not found in the notes' places). Route to check: the `scheduler.log` of the live service folder, or `repo remote-execution status` counters sampled over time.
- **Waiter contents.** Needs a read-only route that prints `~/Library/Caches/semio/host-capacity/queue` on a worker (none exists in the mesh verbs). Route to add: a `status`-level field with waiter kind, MB, age and requester.
- **Compile-unit memory.** Learned peaks per unit are in each worker's need report (`learned`), not read here.
- **Side effects of my reads.** Four `repo fleet mesh call` runs wrote run logs under `/Users/ueli/Documents/semio/.cache/f/runs/`. The `listing` call printed "A promotion (process 63910) is already in flight; this command runs the promoted snapshot ff0aaf6bcc33", so a mesh call can start or join an implementation promotion on the hub. No `ping` was sent.
- **Not changed:** no file in the repository, no ticket state, no worker.

## 6. Summary of the answer

- The scheduler refuses mostly for **not-ready** (150 of 645 refusals in the window; 2 450 in the whole file), then **memory** (109; 811), **swap-activity** (98; 182) and **pressure-warn** (68; 153).
- Typecheck (8 448 MB) and cargo (6 144 MB cap) can be admitted by **no 16 GB worker now** (0 of 17), by arithmetic. Test files (1 536 MB) pass the memory rule on all 17, but the **ledger** blocks them.
- Ten machines were asked about. Nine are workers: eight are not ready (five "working in stage 0/7": m02, m03, m15, m16, m17; three "stage-held": m06, m11, m22), and one is switched off by the operator (m01). The tenth is the hub, which is not a worker.
- 51 local waiters exist, but their kind, memory, age and requester **cannot be read** with any read-only route today.
