# Why the fleet scheduler answers `no-idle-machine` (27 December 2026)

## Answer

1. **It mostly does not mean "the fleet is full".** The hub's feeder asked for one fixed worker (295 of 301 jobs). The answer then says only that this one worker was not taking this job.
2. **The memory answers come from the booking ledger, not from real free memory.** `repo fleet run` actions carry no need class, so they are judged by the worker's capacity ledger (bookings, floor, light lane). All 42 "excluded by memory" refusals happened although the worker had at least need + 1024 MB physically available.
3. **Reservations explain a large part of the capacity refusals.** For at most 113 of 157 pinned capacity refusals, the need would have fitted without the booked-but-unheld memory (upper bound, see Q4).
4. **86 of the 101 "no reason" refusals have a reason that the client cuts off.** The scheduler's message is truncated to 200 characters, then fails the pattern that reads it. 76 of them are `replica-behind`. This also stops `--on any` from waiting in the queue.
5. **A much larger bucket never reaches the scheduler.** In the same hours 1154 `repo fleet run test-file` calls ended on the requester side ("no ready checkout candidate for …", "scheduler has no registration for …"). They are not in the 271/320 figures.

## 1. What is compared (read in the code)

A pinned run (`semio-offload=if-idle`) is declined at submission when no worker is a candidate. An unpinned `repo fleet run` asks with `semio-offload=queue` and waits instead.

| Order | Check | Where |
|---|---|---|
| 1 | not already tried, not the requester's own worker, platform properties including the pin `semio-pin`, what the worker serves (`serves` property of its registration) | `⚖️placement/🟦️.ts:131`, `:125` |
| 2 | not draining, a free slot, no worker-wide cool-down | `⚖️placement/🟦️.ts:101` |
| 3 | only gate actions (`semio-need-class`): physical memory decision | `⚖️placement/🟦️.ts:101`, `🌡️load/🧮️need/🟦️.ts` |
| 4 | all others: no memory-class cool-down; a load record exists (expires after 15 s, `🔣️policy.json:638`); pressure not critical; the worker's own `headroom` flag; `room >= peak` | `⚖️placement/🟦️.ts:101` |
| | `room` = min(ledger spare, physically available − 1024) − what the scheduler itself already placed there; `peak` = `--memory`, else the catalogue budget | `⚖️placement/🟦️.ts:93` |
| 5 | the hub (coordinator) is left out when strained | `⚖️placement/🟦️.ts` `placementSparedV1` |

Decline text and counts: `🗓️scheduler/🟦️.ts:230-240`. The named predicate is chosen in `⚖️placement/🗣️standing/🟦️.ts:21-39`, in the order above. A worker can also accept and then refuse with its own ledger (`🗓️scheduler/🟦️.ts:587`, `:604`).

Both gRPC codes `RESOURCE_EXHAUSTED` and `FAILED_PRECONDITION` become `no-idle-machine` (`🚀️offload/🩺️failure/🟦️.ts:63-64`). So "pinned worker not registered" is also `no-idle-machine`.

### When no reason is named (measured, 101 refusals)

| Real reason, taken from the fault text of the same run | Count |
|---|---|
| refused after accepting: `replica-behind` | 76 |
| no registered worker matches platform + pin | 12 |
| refused after accepting: `not-ready` | 5 |
| refused after accepting: `implementation-behind` | 4 |
| `tried` (unpinned jobs) | 2 |
| no registered worker matches platform (unpinned) | 1 |
| refused after accepting: `swap-activity` | 1 |

Cause of the 86 cut-off ones: `🚀️offload/🔌️client/🟦️.ts:132` keeps `message.slice(0,200)`. The pattern `SafeSchedulerRefusal` (`🛰️remote-operation/🧬️schema/🔣️.json:8`, read by `🔌️client/🟦️.ts:80-88`) needs the closing `")`. With a long worker message it never matches. At `🛰️remote-operation/🔌️client/🟦️.ts:274` an unmatched decline sets `otherwise=true`, which counts as a non-momentary reason although `replica-behind` and `implementation-behind` are listed as momentary.

## 2. "headroom" and "memory" (read in the code)

**"excluded by headroom"** = the worker's load report says `headroom: false`: its own ledger would not admit one more lent job of only **256 MB** now (`🌡️load/🟦️.ts:146`, `:186-188`). It is false when any of these holds:

- load per core ≥ 1.5 (`:111`)
- memory pressure critical; or pressure warn while swap is growing (≥ 0.1 % of memory per second)
- the ledger says wait (memory, local requests queued ahead, ramp limits)

The scheduler also sets it false itself after a worker-wide refusal, until the next report. A refusal shows after 20 s and clears after 5 s (hysteresis).

**"excluded by memory: X of Y MB"** = headroom is fine, but `room` X is below the peak Y of this job.

Ledger spare on a 16 GB worker = available − floor **2457** (15 %, limits 1536–4096) − light lane up to **1024** − pressure charge up to **1228** (only with much swap) − bookings not yet held; a second limit is the managed budget (`📏️decision/🟦️.ts:205`, `:629`, `:781`, `:853`). The physical check needs only need + **1024**. So a 1024 MB job needs about 4.5 GB available on an unbooked worker by the ledger, against 2 GB by the physical check. A lent job may get the light lane when no small local request is around.

## 3. Today 00:00 to 16:29 (measured, hub run logs)

301 jobs with a named worker answer (the earlier count of 320 also takes runs that only mention "declined").

| | Pinned `--on=g1-mNN` | Free `--on any` |
|---|---|---|
| Jobs asked | 295 | 6 |
| Ran | 33 | 0 |
| Refusal lines | 262 | 16 |

| Reason | Pinned | Free |
|---|---|---|
| excluded by headroom | 88 | 1 |
| excluded by memory | 42 | 0 |
| refused after accepting, memory | 22 | 4 |
| refused after accepting, queue-order | 5 | 0 |
| `replica-behind` (reason cut off) | 74 | 2 |
| `implementation-behind` (cut off) | 0 | 4 |
| `not-ready` (cut off) | 5 | 0 |
| `swap-activity` (cut off) | 1 | 0 |
| no registered worker for platform/pin | 12 | 1 |
| cooling | 5 | 0 |
| not-serving | 4 | 0 |
| tried | 0 | 3 |
| queue-timeout (not `no-idle-machine`) | 2 | 1 |
| infrastructure (not `no-idle-machine`) | 2 | 0 |

Total 278 refusal lines, 273 of them `no-idle-machine`. Most per worker: m18 60, m07 36, m02 37, m21 33, m16 32, m06 26.

Cross-check, scheduler log of the hub, all requesters, same hours: 343 declines at submission: 152 without a clause (not pinned), 101 headroom, 58 memory, 17 absent, 6 not-serving, 6 cooling, **2 physical**, 1 tried. Workers refused after accepting 4360 times: memory 2248, queue-order 1157, not-ready 686, replica-behind 158.

## 4. Reserved but unused memory

### Method

- History (measured): the workers' metrics rings (`origins/<worker>/metrics`, one point per minute) give available memory, swap, load and pressure in the minute of each refusal. The refusal text gives X and Y.
- Derived: `U` = available − pressure charge − floor − full light lane = the ledger spare if nothing were booked. `U − X` = memory withheld by bookings not yet held (and by jobs the scheduler had just placed).
- Not recorded anywhere I could read: bookings in the past. So per-refusal gaps are derived, not measured.

### "excluded by memory" (42; need: 31 × 1024, 6 × 768, 4 × 1536, 1 × 3192 MB)

Medians in MB.

| Worker | Refusals | Available | Ledger spare X | U | Gap U − X | Fit without gap |
|---|---|---|---|---|---|---|
| m02 | 11 | 5013 | 681 | 1532 | 675 | 10 |
| m06 | 2 | 5794 | 1041 | 1371 | 329 | 1 |
| m07 | 8 | 5165 | 618 | 1684 | 1289 | 7 |
| m11 | 3 | 4337 | 0 | 856 | 856 | 1 |
| m15 | 2 | 5740 | 394 | 2094 | 1700 | 1 |
| m16 | 3 | 5836 | 696 | 2355 | 1767 | 3 |
| m18 | 7 | 5324 | 733 | 1843 | 1110 | 6 |
| m21 | 6 | 4486 | 605 | 1005 | 409 | 3 |
| **All** | **42** | **5031** | **668** | **1518** | **845** | **32** |

With the light lane lent as well, all 42 fit.

### All pinned capacity refusals

| Refusal | Count | Would fit without the gap (at most) |
|---|---|---|
| excluded by memory | 42 | 32 |
| excluded by headroom | 88 | 59 |
| after accepting, memory | 22 | 17 |
| after accepting, queue-order | 5 | 5 |
| **Total** | **157** | **113** |

"At most", because: part of the bookings is work that will still grow; a headroom refusal can also come from local requests queued ahead; minute means are not the instant of the decision. The table is pinned jobs only; unpinned jobs add 5 capacity refusals (1 headroom, 4 memory). The other 116 refusal lines (of 278) have nothing to do with memory.

Of the 88 headroom refusals, only 1 had load per core ≥ 1.5, 3 had pressure warn, 4 were short of memory even with no bookings. 80 had calm load and pressure and at least 256 MB beyond floor and lane: bookings or the ledger's queue (which of the two cannot be told).

It is not a passing state: of 131 headroom/memory refusals, the same worker ran a hub job within the next 15 minutes only 3 times (88 were followed by another request to that worker in that time).

### Samples now (measured, 16:58 to 17:18, 11 samples, two minutes apart, `grants.json`)

Unused = booked − held over the listed grants; a grant not yet measured counts as unused. The list is cut (67 of 152 records), so these are lower bounds.

| Worker | Booked MB | Unused MB (median) | Unused max | Available MB |
|---|---|---|---|---|
| m02 | 3691 | 616 | 2027 | 6210 |
| m03 | 1653 | 1392 | 4549 | 7295 |
| m06 | 5510 | 460 | 1170 | 4501 |
| m07 | 6354 | 1104 | 4297 | 5045 |
| m08 | 4098 | 1015 | 2852 | 5664 |
| m10 | 6376 | 1978 | 3012 | 5115 |
| m11 | 3931 | 844 | 1074 | 3630 |
| m14 | 1634 | 810 | 3346 | 6234 |
| m15 | 10282 | 1859 | 2485 | 3753 |
| m16 | 7072 | 2771 | 3512 | 6072 |
| m17 | 9199 | 1234 | 1767 | 3452 |
| m18 | 2346 | 1024 | 1881 | 6039 |
| m20 | 4987 | 2896 | 4608 | 5341 |
| m21 | 6815 | 1730 | 6218 | 5040 |

Fleet total per sample: 18.6 to 25.6 GB on 13–14 workers (this matches the "about 21 GB on 15 workers" of the morning). By operation: `command` 27 %, `interactive-service` 22 %, `cargo` 19 %, `remote-execution` 13 %, `graph-plan` 5 %, `unadmitted-run` 4 %.

## 5. The 43 waiting actions at 11:27

**Cannot be told exactly.** No record of the queue at 11:27 exists: `exec.queue.*` metrics are empty, the scheduler log does not log submissions or assignments, and its operation table holds only the present. The sizes of the 43 are unknown.

Measured in that minute: 14 workers had records (not m01, m04, m05, m09, m12, m13, m19). Only m10 had load per core ≥ 1.5; only m11 had pressure warn.

| Size of each action | Fit by physical memory (available − 1024, ≤ 10 per worker) | Fit by the ledger with no bookings (upper bound) |
|---|---|---|
| 1024 MB | 56 | 23 |
| 1536 MB | 37 | 12 |
| 4096 MB | 10 | 1 |
| 5295 MB | 2 | 0 |

(Without the hub and without workers at load ≥ 1.5. Platform, serving and cool-down of that minute are not included.)

**Assumption:** the waiting actions were mostly Cargo units like those queued at about 17:05 (mostly 64–768 MB). Then all 43 fitted physically (at 1 GB each: 56 places). By the ledger fewer fitted: at 1 GB at most 23; more for smaller units, but the number cannot be told. Slots were not the limit. From 11:22 to 11:33 the scheduler log shows 45 distinct actions refused or retried, with worker refusals memory 43, queue-order 11, replica-behind 2: workers that looked free to the scheduler said no on arrival, then cooled down for 10 s or more.

## What cannot be told

- Which booking or queue made a given past headroom refusal.
- Past `serves` verdicts and record ages per refusal (the refusal text names `not-serving` when it was the reason).
- The queue at 11:27.

## Proposals

None lowers the floor, the physical check or the warden.

1. **Do not cut the scheduler's decline before it is read** (`🚀️offload/🔌️client/🟦️.ts:132`: keep the full message up to the schema's limit of 800 characters of worker text plus prefix).
   Gain: 86 of today's 101 unnamed refusals get a name, and `--on any` can again wait in the queue for `replica-behind`/`implementation-behind`. Risk: small, longer log lines; a test with a long worker message is needed first.
2. **Book what long-held grants really use**: size `command`, `interactive-service` and `cargo` bookings from their measured peak plus the existing margin (68 % of the unused memory is in these three).
   Gain: up to about 1 GB per worker (median of the samples), at most 113 of 157 capacity refusals today. Risk: a job that grows late finds less room and may have to wait or be stopped by the warden; do it only where a peak was measured.
3. **Record the ledger terms with each refusal** (spare, unheld bookings, waiting local requests, load), and name the cause behind `headroom`.
   Gain: no capacity; turns the 89 headroom refusals from unexplained into measured, and shows whether proposal 2 is worth it before doing it. Risk: low, a few more fields in the load report schema.

Separately worth a ticket: the 1154 requester-side refusals (largest: no registration 190, stage held 182, working 179, not serving until promoted 222, replica catching up 145, memory low 53).

## Scripts (read only, in this folder)

`no-idle-parse.py` (00:00 16:30 out.json) → `no-idle-classify.py jobs.json` → `no-idle-states.py rows.json`; `no-idle-sample.py`, `no-idle-unused.py`; `no-idle-at.py 11:27`; `no-idle-rings.py`. Their outputs were deleted.

Paths are under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/` (`🌐️remote-execution/…`), except `📏️decision`: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts`.
