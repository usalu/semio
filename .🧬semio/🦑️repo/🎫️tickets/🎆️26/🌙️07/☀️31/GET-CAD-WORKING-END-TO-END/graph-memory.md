# Graph memory: what the resident graph-plan retains and what was changed

Date 2026-11-29. Source map: `26/11/24/FLEET-MEMORY-WATCHDOG-ADMISSION-AND-UNIT-CARVING/map-B-graph-memory.md`. Every run went through `admit.sh` (light `repo test-file`, 1536 MB, 2 cores). No cargo, no cold graph load started by me.

## 1. What is retained (measured, not started by me)
The only measurement is the live slice worker (pid 88548, started 18:10 by another session) via its own `.cache/f/slice-memory.json` (written every 30 s by the worker, heap statistics included). A cold load of the whole tree under the memory law would itself need about 5 GB, so I did not start one.

| uptime | RSS | heapUsed | external | footprint | objects | grant row |
|---|---|---|---|---|---|---|
| 274 s | 3,252 MB | 1,622 MB | 1,085 MB | 2,609 MB | 11.05 M | 5,905 reserved |
| 334 s | 3,300 MB | 1,750 MB | 1,150 MB | 2,397 MB | 12.01 M | |
| 886 s (attempt 2) | 4,431 MB | 2,636 MB | 1,709 MB | 4,038 MB | 17.28 M | 3,809 observed |

Object census at 274 s: 5.05 M strings, 2.79 M plain objects, 1.22 M arrays, 475 k WeakRef (= 314,808 closure row pool + 160,091 row-table views, one WeakRef and one finalization registration per row), 139 k butterflies, 14 k Uint32Array. So the retention is an object graph of strings, row objects and fact objects, not buffers (arrayBuffers 6 to 66 MB). Candidates by the slice report: `graph:ownerFactsMemo` 611 entries holding 432,729 row references (175,506 distinct), `sourceAnalysisImages` 14 k, `settledReads` 3.6 k, row pool and row table 0.3 M rows (JSON estimates overstate; see map-B 5.3).
Findings:
1. 5,905 MB is not an invention of the gate: it is the learned peak 5,135 MB x 1.15 (`measuredBookingBasisPoints`). The worker really reaches that. The grant was held at the full size while the tree sat at 2.4 to 2.7 GB for the first 5+ minutes of the load (observed 2,480 of 5,905 MB): 3.4 GB were reserved and unused for minutes.
2. The worker is already ended and its grant released after each load (`finish`: terminate, reap, `reservation.release()`), so a truly idle service holds no grant; the idle service itself was 238 MB. What was idle was the reservation of a running load, and the recycle threshold (live heap 2,048 MB, fixed) ignored the host: the worker above ran at 2.6 GB live heap on a 16 GB host.
3. The replica watcher (`shared-worktree/replica/supervisor --boot-child`, 1.25 GB RSS after 2h50) is a different process and not touched: I did not trace it (see open).
4. Not done: replacing the object graphs (row objects, owner facts) by SQLite or typed arrays. Rows are consumed as objects across observation, inference and capture; that is a separate refactor and I could not verify it blind. The row table is already packed (typed arrays with weak views) and the owner facts are already paged to a file beyond a heap share; what is left is the 175 k distinct row objects and the closure row pool (WeakRef + Map key per row).

## 2. Changes
- Declared retention budget, schema first: `🧠️memory/🪫️retention/🧬️schema/🔣️.json` (idle share 10 % of physical memory within 512 to 2,560 MB; a reservation under 50 % of its grant for 60 s is cut to peak x 1.5, floor 1,536 MB, at least 512 MB given back, at most 2 cuts per load). Pure functions in `🪫️retention/🟨️.mjs`.
- Recycle threshold scaled to the host: `♻️recycle` schema gets `heapShareBasisPoints` 1000 and `minimumHeapMegabytes` 768; `sliceRecycleEnvironmentV1(state, policy, hostMegabytes)`; the pool passes the host size. 16 GB host: recycle above 1,638 MB live heap (was 2,048); the owner-facts page budget follows (it is a share of that threshold). The existing guard (a recycle only when the next pass re-observes at least 25 % of the owners, or the heap is 1.5x over) still prevents recycling into a cold inventory for nothing.
- Reservation give-back: new `shrink` on the capacity handle (`🎫️gate`: rewrites the held grant row with the smaller reservation under the same serialization as grow; refuses when quiet, lent, released or not smaller) and on `GraphPlanReservationV1` (gated and nested-in-parent-grant variants). The slice pool watches the worker tree each sample, shrinks the reservation per the policy, keeps `granted()` and the warden claim in sync and regrows through the existing `grow` path (peak x 1.15 standing booking still applies).
- No respawn while the warden holds: the pool waits before starting a worker while `readHostWardenStateV1().hold` is true (only when a gate `reserve` is wired), with an audible `warden-held` progress line in English and German; cancellation ends it.
- The resident service sweep uses `min(maximumResidentBytes 2,560 MB, idle budget)` = 1,638 MB on 16 GB when idle (was 2,560 MB).

## 3. Tests (all language-agnostic contracts, all passed)
- `🧠️memory/🪫️retention/🧪️tests/🟦️.ts` (5): idle budget, recycle heap, cut sequence, bounds; plus an independent Python oracle (`🐍️oracle/🐍️.py`) over the same declared numbers and six sequences.
- `🌡️host-capacity/🧪️tests/🪫️shrink-grant/🟦️.ts` (2): grant row on disk shows the smaller reservation, answers megabytes given back, no-ops after release.
- `🏡️resident/🧪️tests/🪫️reservation-shrink/🟦️.ts` (4): cut once to the floor on the same process, no cut near the grant / without `shrink` / disabled policy, no worker while warden holds (audible), cancel while held.
- Updated: `♻️recycle` pool test (expects 1,638 on 16 GB). Re-run green: `📈️grant-growth` (10), `🌐️host` (39).

## 4. Before / after
- Before (measured): reservation 5,905 MB for the whole load while the tree held 2.4 to 3.8 GB; recycle at 2,048 MB live heap; idle sweep at 2,560 MB.
- After: NOT measured end to end. A cold load needs the full 5 GB and several minutes, which the memory law forbids me to start. Expected from the code and the tests: during the low phase the grant falls from 5,905 to about 3,600 MB (observed 2,400 x 1.5), freeing about 2.3 GB for the fleet, and the peak itself should fall because recycling starts at 1,638 MB instead of 2,048 MB. These are expectations, not results. The recycle change can cost time (a handover re-observes owners); that was not measured either.

## 5. Open / not verified
- Packed facts (SQLite or typed arrays) for owner facts and rows: not implemented.
- Replica watcher about 1.25 GB (`shared-worktree/replica/supervisor`): not analysed, not changed.
- The `bun --eval` loader (238 MB) and heavy-question children outside the grant (map-B gap 5) untouched.
- Shrink is exercised against fakes and a real gate directory, not against a live load; the warden cap applies to the shrunken grant, so a fast regrowth is held by the pool (SIGSTOP) while the gate answers: watch the first live load.
- The memory and booking test files I started last (`📐️booking`, `🧠️memory/♻️recycle`) are reported in the final message if they had finished.

## 6. Coordinator follow-up (packing, measurement, watcher)
- Recycle test: finished, passed (3 pass).
- Replica watcher (pid 1360, `replica/supervisor --boot-child`): `footprint` shows 922 MB footprint, of which 908 MB is one JS-heap region (App-Specific Tag 1); malloc 1 MB, JIT 8 MB, WebAssembly 1.3 MB. So it is the JS object heap, not buffers or native memory (RSS read 1.25 GB, later 0.69 GB: it swings with GC). The packed `book` (typed arrays) is already used for paths; by reading, the per-repair `listings` (Map of directory name Sets, built in `repairV1`) and the replica tables are the candidates, but without a heap summary of that process I cannot name the owner. Not fixed.
- Packing of owner facts and rows (typed arrays plus string table, ids instead of row objects in the owner memo) with plan-digest law tests: NOT done. Reason: the row table is already packed, but the owner memo holds live row objects (175 k distinct, 432 k references) that every hit verifies, and the table clears itself on overflow, so memo ids would need a non-clearing or persisted table and a change of the capture, inference and verification layers; that cannot be done and digest-checked safely in this session. The declared target (`coldLoadPeakTargetMegabytes` 1,536, schema + law test) is in place; no code meets it yet.
- Cold-load measurement: NOT run. A cold load of the tree is already in flight on this host (worker 88548, 16 min old, 4.38 GB observed at 985 s, still in the inventory), so that is the honest current baseline: more than 4.4 GB and more than 16 minutes. A second cold load now would double it on a host with 5.7 GB available and would measure code without the packing the target is about.
