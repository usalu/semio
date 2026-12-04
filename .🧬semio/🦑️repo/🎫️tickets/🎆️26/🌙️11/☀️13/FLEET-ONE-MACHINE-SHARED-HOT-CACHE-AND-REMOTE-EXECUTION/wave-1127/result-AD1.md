ready to land: N2, G1, A1 re-derived (12/04 03:05); stages /Users/ueli/semio-wave-sp/1203/N2/stage, /Users/ueli/semio-wave-sp/1203/G1/stage, /Users/ueli/semio-wave-sp/1203/A1/stage; ids and queue lines unchanged (N2 after U1c,U3f; G1 after N2; A1 after N2,G1,H445A0c,L5)

# AD1: admission chain N2 -> G1 -> A1 on the current live tree

## State found
- N2 had already been hand-merged by RV2 (bases equal live, 17 entries, 0 base problems against live now). Kept as is; one type fix (`messages.reasons` index in `host-capacity/liveness`, copied into G1 and A1).
- G1 and A1 still carried old bases. Chain rule as in RV1: for a file an earlier stage holds the base is that stage's resolved tree file (N2, then G1; H445A0c/L5 for gate chain, decision, upgrade, schema, blockers, run), else live. Every file has its `base/<sha>` blob.
- N2-new files (liveness, fifo-wait, tests) now carry base = N2's file in G1 and A1 (before: null, which would be refused as "exists" once N2 landed); identical files drop out of the changeset.

## G1 (re-derived on N2)
- Scheduler core, store: N2's resolved file plus G1's delta (typed lost cause + `liveSilenceMs` bound + `endedBy` warden port + `lost` ticket field, reason code `lost:<cause>:<s>`, en/de texts). Live's `pauseEvidence`, `lockWaitingNoHolder`, `resetWaiter`, `WardenPauseTimingV1` and the pause-inspection port kept; `schedulerOwnerStateV1`/`lockQueuedPidsV1` are N2's current replacements and stay. Lost reason: G1 cause code wins over `warden-pause:<evidence>` when a cause is typed.
- queue, command: G1 changes nothing there, tree = N2's file. Scheduler schema: live plus `liveSilenceMs`, `Lost`, event `cause/silentMs/detail`, 4 texts (live's lockWaiting texts kept). `build/host-capacity`: live plus high-water import, record, floor (also in the growth request). Owner-liveness test: G1's version (live-silence bound).
## A1 (re-derived on N2, G1, H445A0c, L5)
- Gate: G1's gate plus A1's yield take-over (`let waiterPath/record`), `HostQueueNotesV1` notes into `evaluateHostCapacityV1`, `describeWaitDetailV1` appended to the wait extra (live's typed waits and gate sites kept).
- Decision: L5's file plus A1's backfill (`decideBackfillV1`, `LineHead`, `runsAhead` in the two queue-order tests, notes block, forecast fields); live's plan-growth and idle-grant code kept (only pure insertions, verified token-wise).
- Status, build/host-capacity, scheduler files: A1 delta onto G1's files (scheduler files are plain G1 copies). Capacity operations catalog rebased onto live (a peer moved it). `deletes: []` added (stage.json lacked it). Fixes: `describeBackfillForecastV1` takes `Pick<BackfillVerdictV1,"reason"|"finishAtMs">` (the capacity command passed the note type); blockers test uses `includes` (A1's suffix, the edit had been lost in RV1's merge).

## Proof (overlay of the whole chain H445A0c,H447,H461,H478,L5,N2,G1,A1 on live, nice 10, one process; overlay deleted)
- No conflict markers; JSON parses; `landChangesetV1`: N2 17 entries / 0 problems vs live, G1 17 / 1 stale (gate, resolved by H478 first or rebased by the train), A1 19 / 6 stale (all files held by earlier chain stages).
- tsc over the files of each stage: no error in any N2, G1 or A1 file after the two fixes; remaining errors are other files (live noise: headroom, ready `drainGate`, invocation, preflight; chain: H461 `grow-or-wait` imports `language/wait/bounded`, which only exists in H445A1b).
- Tests (SEMIO_TEST_PYTHON_BINARY=/usr/bin/python3): liveness 12, asks 6, liveness-wiring 5, fifo-wait 6, owner-liveness 3, high-water-wiring 3, high-water 7, footprint declare 5, scheduler 34, lost-cause 5, blockers 6 (with H445A1b's bounded module), backfill 12 + 5, gate 35, upgrade 11, starvation 7, lent-backfill 2, decision 1. All green; queued-since and the scheduler watcher test flake only above a 5 s timeout at load 50-70.
- Failures that are not N2/G1/A1: `wait-notice` (2) and the `arguments` wait-control text ("The admission to host capacity was cancelled by ..." from H445A0c's texts) fail with the chain without A1 too; `arguments` systematic `graph` vector fails on live. The `arguments` suite also spins on its last test in the overlay (killed by pid).

## Order
N2, then G1, then A1 after H445A0c and L5. H461/H478 (gate chain) should land before G1, or the train rebases G1's gate delta onto live; the `bounded` module (H445A1b) is needed by H461's gates.
