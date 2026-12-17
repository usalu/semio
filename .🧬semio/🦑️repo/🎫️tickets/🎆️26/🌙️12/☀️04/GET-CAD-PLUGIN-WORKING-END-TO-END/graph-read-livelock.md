# Graph slice read livelock (16 GB host)

## Root cause
`sliceRecycleHeapMegabytesV1` (`build/🧠️memory/♻️recycle/🟨️.mjs`) returned the host share (10 % of 16384 = 1638 MB) as a floor, whatever the admitted grant was: the grant clamp only applied after a measurement and was itself wrapped in `Math.max(base, ...)`. The grants the host gave under memory pressure were 2048, 1581, 1403, 593 MB, etc. (the pool cuts them level by level). A threshold of 1638 MB above a grant of 1403 MB (or 593 MB) is never reached by the worker's own recycle check, so the worker is killed/cut at the grant (memory-budget) before it hands over and flushes its owner checkpoints. What it finished is lost (checkpoints only for owners flushed at a handover: "6 durable" vs "51 completed"), the cut restart starts with "0 restored owner checkpoints" and a cold inventory (86900 to 214124 observations), and the cycle repeats. The "handover N of 3" lines are the sticky status text of the first handovers (the 1701 MB heap against the 1638 MB threshold at a 2048 MB grant), not 156 real handovers.

## Fix
The threshold is capped at `grantHeapShareBasisPoints` (70 %) of the admitted grant always: first worker, measured need, and host share alike. A worker now hands over (flushing the checkpoint, restored by the fresh worker) before the grant kills it. The `maximumRecycles`/futile rules still bound it.

## Tests (JSON-driven, failing first)
- `build/🧠️memory/♻️recycle/🧪️tests/🔣️.json` (new cases) + new test in `🟦️.ts`: threshold <= 70 % of grant for 2048/1403/593/2000 MB grants; a heap just above the share of each grant yields a handover decision. Failed before (1638 vs 1433), passes now.
- Adjusted old expectation: grant 2000 with need 1954 gives 1400 (was 1638).
- Passing: recycle (10), owner-recycle (16), resident replacement-booking/recycle/grant-growth (30).
- Pre-existing, unrelated failure: `🧪️tests/🕸️graph/🩹️repair-rounds/🟦️.ts` (`createPartialSegmentWriterV1 is not defined`, 30 fails), from concurrent edits of others.

## Not verified
End-to-end convergence on the live host (no repo run allowed). Persisting checkpoints on kill (not only at handover) is not changed; a worker killed below its own threshold, or with a grant under what one owner needs, can still lose unflushed owners.
