# javascript-dependency-build latency (ui-styling-tokens:generate, run 45368, generation 9d901a41)

Read-only investigation. No code was edited.

## What the evidence shows

- No run log for run 45368 exists on this machine: `.cache/f/runs/` (4170 runs) holds no `javascript-installed-paths` or `store-input-replay` line, and no run id carries 45368. The run happened on another machine or its log was pruned. The phase timings could therefore not be measured, so the attribution below is from code and from raw I/O measurements, not from the slow run itself.
- Raw I/O cost of one installed generation is small. Generation `064c77b236240df9c63e` under `.cache/b/d/m/j/`: 53306 files, 59798 entries, 1.3 GB.
  - Walking it: 0.3 s.
  - Reading every byte with 4 readers: 3.4 s.
  - There are 12 such generations (about 18 GB), so reading all of them would take about 40 s of raw I/O.
  - 35 minutes (about 2100 s) is therefore more than 50 times the raw I/O. The time is spent on protocol overhead and waiting, not on the work.

## Where the overhead sits (from the code)

Both phases live in `⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts`.

1. `javascript-installed-paths` (`scanJavascriptDependencyInstalledPathsV1`, line 41):
   - It is a sequential `async` walk with two `lstat` calls per entry, one full `readdir` per directory, and a re-`lstat` of every ancestor on each `check()`.
   - Every 4096 work units (`scanProgressWorkUnits`) it runs `check()` (full custody fence plus ancestor re-stat), awaits `control.publish`, and awaits `control.yieldContinuation()`.
   - `verifyJavascriptDependencyCompletedExportsV1` scans the whole tree again.
   - On a receipt miss, `requireJavascriptDependencyInstalledPathsIncrementalV1` scans the whole tree and then seals the receipt (ledger rows). Its retry bound is `maximumScanAttempts: 3`.
2. `dependencies:store-input-replay` (line 607):
   - It replays the retained input roster through `withJavascriptDependencyInputParentsV1`.
   - It reads every file in 64 KiB chunks (`chunkBytes: 65536`).
   - It calls `charge()` and `await advance()` per directory and per file. `advance` publishes and yields every `progressWorkUnits: 64`, with `elapsedMs: 0`.
   - 1.3 GB in 64 KiB chunks is about 20 000 chunks. Together with 53 000 files that is about 1100 publish and yield turns per generation, and about 13 000 across the 12 generations.
3. Each `publish` plus `yieldContinuation` is a lease turn (`waitForLeaseContinuation`, `🔒️leases/🟦️.ts:99`). It hands control back to the queue. If it re-queues behind other waiters, an exclusive holder pays the latency of the lease protocol thousands of times. The cost then scales with host load (memory pressure and a long run queue were visible during this work), not with the amount of work. I have not confirmed this in the yield implementation. It is the first thing to measure.

## Why an exclusive lock makes it worse

- The `javascript-dependency-build:` resource is exclusive, so every other generate, install and test that needs dependencies waits for the whole holder duration.
- The holder never releases while it verifies. Verification (installed-paths scan, input replay) is read-only work that does not need exclusivity once the build has finished. Today it runs inside the same exclusive turn.
- The `verifyInstalled` and `verifyDonor` calls (lines 1074 and 1078) run the same scan for the current generation and for every donor generation.

## Hypotheses to confirm first (cheap, before any design)

1. Time per `publish` plus `yieldContinuation` turn under load (add a histogram, no behaviour change).
2. How many generations a single run verifies (current plus donors) and whether the receipt cache actually hit (`known` branch at line 81).
3. Whether the replay re-reads bytes that the installed-receipt already attests (double verification of the same tree).

## Proposed clean long-term fix

Schema-first, in this order:

1. Time-based progress, not unit-based. Replace `progressWorkUnits: 64` and `scanProgressWorkUnits: 4096` with one `progressIntervalMilliseconds`. Publish and yield only when that much time has passed since the last turn. Turn count then becomes bounded by wall time, not by tree size, so the lease protocol cost is `O(duration / interval)`.
2. Shrink the exclusive section. Split the build into an exclusive `build` phase (install and link, writes) and a shared `verify` phase (installed-paths scan, input replay, donor verification), all read-only. Downgrade the lease to shared as soon as the writes finish, so waiters proceed while verification runs. Verification that fails fails the generation as it does today.
3. Verify once, attest once. Make the installed-paths receipt the single attestation of an immutable generation. The replay checks the input roster hash and sampled bytes against the receipt. It does not re-read every byte of every retained generation on every run. Full byte replay happens only at seal time.
4. Bound donors. Verify only the donor generations that the current plan actually adopts, never all 12.
5. Parallel read inside one turn. Read files with bounded concurrency (the 4-reader measurement above is 3.4 s for 1.3 GB), keeping the sequential ordered hash by hashing per-file digests and combining them in roster order.
6. Observability. Publish phase name, entries done and elapsed in one stable progress record so a stalled holder is visible in `repo capacity status` with the phase and the turn latency. Add the turn-latency histogram from the hypotheses above.

Tests: one language-agnostic fixture with a synthetic tree (many small files, fixed turn latency stub) asserting that the number of lease turns is bounded by `duration / interval`, and that waiters of a `shared` verification phase are admitted before verification ends.

## Not done

Nothing was edited. Items 1 to 3 of the hypotheses need a live reproduction under load, which this machine could not provide because the slow run's log is not here.
