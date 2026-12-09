# javascript-dependency-build latency (ui-styling-tokens:generate, run 45368, generation 9d901a41)

Read-only investigation. No code was edited.

## What the evidence shows

- No run log for run 45368 exists on this machine: `.cache/f/runs/` (4170 runs) holds no `javascript-installed-paths` or `store-input-replay` line, and no run id carries 45368. The run happened on another machine or its log was pruned. The phase timings could therefore not be measured, so the attribution below is from code and from raw I/O measurements, not from the slow run itself.
- Raw I/O cost of one installed generation is small. Generation `064c77b236240df9c63e` under `.cache/b/d/m/j/`: 53306 files, 59798 entries, 1.3 GB.
  - Walking it: 0.3 s.
  - Reading every byte with 4 readers: 3.4 s.
  - There are 12 such generations (about 18 GB), so reading all of them would take about 40 s of raw I/O.
  - 35 minutes (about 2100 s) is more than 50 times the raw I/O. The time is spent on protocol overhead and waiting, not on the work.

## Where the overhead sits (from the code)

Both phases live in `⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts`.

1. `javascript-installed-paths` (`scanJavascriptDependencyInstalledPathsV1`, line 41):
   - A sequential `async` walk with two `lstat` calls per entry, one full `readdir` per directory, and a re-`lstat` of every ancestor on each `check()`.
   - Every 4096 work units (`scanProgressWorkUnits`) it runs `check()`, awaits `control.publish`, and awaits `control.yieldContinuation()`.
   - `verifyJavascriptDependencyCompletedExportsV1` scans the whole tree again.
   - On a receipt miss, `requireJavascriptDependencyInstalledPathsIncrementalV1` scans the whole tree and then seals the receipt. Retry bound `maximumScanAttempts: 3`.
2. `dependencies:store-input-replay` (line 607):
   - Replays the retained input roster through `withJavascriptDependencyInputParentsV1`, reading every file in 64 KiB chunks (`chunkBytes: 65536`).
   - It calls `charge()` and `await advance()` per directory and per file. `advance` publishes and yields every `progressWorkUnits: 64`, with `elapsedMs: 0`.
   - 1.3 GB in 64 KiB chunks is about 20 000 chunks. With 53 000 files that is about 1100 publish and yield turns per generation, about 13 000 across the 12 generations.
3. Each `publish` plus `yieldContinuation` is a lease turn (`waitForLeaseContinuation`, `🔒️leases/🟦️.ts:99`). It hands control back to the queue. If it re-queues behind other waiters, an exclusive holder pays the lease-protocol latency thousands of times, so the cost scales with host load (memory pressure and a long run queue were visible), not with the work. Not confirmed in the yield implementation; first thing to measure.

## Why an exclusive lock makes it worse

- The `javascript-dependency-build:` resource is exclusive, so every other generate, install and test that needs dependencies waits for the whole holder duration.
- Verification (installed-paths scan, input replay) is read-only and does not need exclusivity once the build has finished, yet it runs inside the same exclusive turn.
- `verifyInstalled` and `verifyDonor` (lines 1074 and 1078) run the same scan for the current generation and for every donor generation.

## Hypotheses to confirm first

1. Time per `publish` plus `yieldContinuation` turn under load (add a histogram, no behaviour change).
2. How many generations one run verifies (current plus donors) and whether the receipt cache hit (`known` branch, line 81).
3. Whether the replay re-reads bytes that the installed-receipt already attests.

## Proposed clean long-term fix

Schema-first, in this order:

1. Time-based progress: replace `progressWorkUnits: 64` and `scanProgressWorkUnits: 4096` with one `progressIntervalMilliseconds`; publish and yield only when that much time has passed. Turn count is then bounded by wall time, not tree size.
2. Shrink the exclusive section: split into an exclusive `build` phase (install and link) and a shared `verify` phase (scan, replay, donor verification). Downgrade the lease to shared as soon as the writes finish.
3. Verify once, attest once: the installed-paths receipt is the single attestation of an immutable generation; replay checks the roster hash and sampled bytes against it. Full byte replay only at seal time.
4. Bound donors: verify only the donors the current plan adopts, not all 12.
5. Bounded parallel reads inside one turn (4 readers read 1.3 GB in 3.4 s), keeping ordered hashing by combining per-file digests in roster order.
6. Observability: one stable progress record (phase, entries done, elapsed) visible in `repo capacity status`, plus the turn-latency histogram.

Tests: one language-agnostic fixture with a synthetic tree and a fixed turn latency stub, asserting that lease turns are bounded by `duration / interval` and that waiters of a shared verification phase are admitted before verification ends.
