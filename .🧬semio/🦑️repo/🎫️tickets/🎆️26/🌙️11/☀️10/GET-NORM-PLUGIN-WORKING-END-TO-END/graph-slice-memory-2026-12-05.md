# Graph slice memory: why a single Norm project slice asked for 6 GB (2026-12-05)

Scope: `repo run <norm test project>:test` on the 16 GiB Mac never reached a verdict. Log `en1995-1.log` (scratchpad `en1991-oracle/sweep/`): "Reading the project graph slice (1079 s) ... waiting for host capacity ... 6035 MB requested, minimum 2414 MB, queued". Companion reports: `capacity-graph-plan-starvation-2026-11-29.md`, `orchestrator-memory-2026-12-05.md`, `capacity-foreign-and-backfill-2026-12-05.md`.

## Where the 6035 MB comes from (derived and reproduced, not guessed)

The request is the booking of the slice pool (`🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs`, `sliceBookingV1`), not a measurement of the slice:

1. The pool asks the host estimate store for the learned peak of the slice's *scope* (the exact selection; `memoryScopeOf`). A task slice of a Norm project that never finished has no samples of its own.
2. With fewer than `minimumSamples` (3) own samples the old code read the **host-wide class `slice:graph`**: every slice load of every kind (whole workspace, ready read, `show project`, task slices) in one class. It returned `min(decayed quantile + 25 % margin, 1.25 x the newest 3 peaks of the class)`.
3. The pool then multiplies by `measuredBookingBasisPoints` 1.15 and derives the minimum as `lean = max(2048, 40 % of the booking)`.

Reproduced on the live estimate store (`graphslice/replay.ts`, pinned bun): a never-seen scope returned **5247 MB**; 5247 x 1.15 = **6035 MB**, 40 % of it = **2414 MB**: exactly the numbers of the log. 5247 = 1.25 x 4197 MB, and 4197 MB is a recent peak of the ready/workspace read (scope `5a434d5dd13a`, the newest three of 3286, 4197, 3837 MB), a different, much larger read. So a narrow read inherited the peak of the broadest read, with two margins stacked (1.25 x 1.15 = 1.44).

The live store at 2026-12-05 shows how different the scopes are (peaks in MB, newest first):

| scope | runs | peaks |
| --- | --- | --- |
| ready / workspace read (`5a434d5dd13a`) | 16 | 3286 4197 3837 6264 4252 3919 3454 6240 6438 3914 3611 3650 6411 4625 5214 4681 |
| whole workspace (`3f08bbea4d32`, 12-02/03, before the row-pool fix) | 16 | 4380 .. 6553 (five at the ceiling) |
| `show project` style selections (4 scopes) | 2..4 each | 202 .. 1247 |

There is no sample of any Norm task scope: those loads wait for capacity for ever and never record a peak (never-learn loop: no sample -> inherited 6 GB booking -> never admitted -> no sample).

## What a slice really holds (measured)

- Parent worker baseline (idle, modules loaded): 1251 - 1333 MB (plan-stage schema, `parentFootprintMegabytes`), one inference child about 900 MB (typical): a cold slice cannot start below about 2.2 GB; `minimumMegabytes` 2048 is already realistic and is kept.
- The live slice report of the last completed read (`.cache/f/ready/slice/*/slice-memory.json`, 632 owners done): footprint 3418 MB (heapUsed 1946 MB + external 1340 MB, 11.8 M objects of which 5.7 M strings), tree 3422 MB. Seven releases freed 4068 MB. The named retained collections (source analysis images, settled reads, row table...) add up to about 400 MB: the rest is the owner phase working set (see `repo-graph-service-oom.md`, follow-ups 2 and 3).
- The stored admission of a Norm-sized selection (`.cache/b/g/m/selected/5487d50a....admission.json`): 174 MB JSON, 305 571 observations, 635 owners, 932 965 row references. Reading it with the production reader (`readAdmissionMemoV1` + `ownersOfAdmissionMemoV1`, pinned bun 1.4.2, fresh process, `graphslice/memo.ts`): peak RSS 1153 MB of which about 500 MB is the loaded modules; after the owners are consumed and GC ran: heapUsed 71 MB + external 62 MB. That is 2.1 KB of peak and 0.4 KB retained per observation; the memo is already streamed and packed (`packed-rows`), it is **not** where the 3.4 GB sit and needed no change. Its bound is now a test (below).
- Closure inventory, admission and the owner farm were not re-profiled here (the host has -569 MB spare while this is written, a real slice would have joined the queue it is meant to relieve). The measured peak of a complete Norm task slice is therefore still unknown; the first completed one will teach its own scope.

So the honest answer to "planning a slice should not need 6 GB": the slice needs about 2.0 GB to start and 3.3 to 4.2 GB at its peak when cold (the newest ready-read peaks); the 6 GB was the booking, inflated by the sibling-history fallback and a double margin.

## Root causes

1. **Cross-kind fallback** (`🗓️scheduler/📈️learn/🟦️.ts`, `learnedHostSlicePeakV1`): an unmeasured scope read the host-wide class that mixes whole-workspace, ready, owners and task reads.
2. **Never-learn loop** for narrow reads: with a 6 GB booking on a host with 0.5 GB spare nothing is admitted, so no peak is recorded.
3. **Unmeasured booking was the full ceiling** (`floor(host x 60 %)` capped to 6553 MB) with a 40 % lean start of 2621 MB; the nested `repo run` inside a `test-file` grant (`🔬️test-file/🛂️capacity`) read the same host-wide figure (5247 MB beside the test's own size) for its graph-plan reservation.
4. (Not changed here, other owner) The gate counted 7459 MB for eight "older format 3" grants of live pids (512 + 768 + 1024 + 768 + 1024 + 1024 + 1315 + 1024 MB, one 27 h old) at their declared size; with them the host showed -569 MB spare, which is what actually held the slice in the queue. Counting those rows by their observed tree footprint (capped by the declared size) is the remaining lever of the capacity owner.

## Changes

- `🗓️scheduler/📈️learn/🟦️.ts`: `hostSliceLineageV1(scope?, kind?)` adds a class per selection kind (`slice:graph/kind:<kind>`; whole-workspace reads have none). New pure `sliceClassPeakV1` (p95 of the newest 16, ceiling-cut loads left out, capped by the newest-3 maximum). `learnedHostSlicePeakV1(env, ceiling, now, scope?, kind?)`: own scope first, then the kind class, then 0 (unmeasured) for a narrow kind; only whole-workspace or kind-less reads fall back to the host-wide class. `recordHostSlicePeakV1` records under the kind.
- `🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs`: `memoryKindOf(request)`; `learned.read/write` get `(scope, kind)`; a narrow-kind scope with no evidence books `elasticity.unmeasuredMegabytes` instead of the ceiling (whole-workspace and kind-less reads keep the ceiling, so the old pool laws stand).
- `🏡️resident/🧬️schema/🔣️.json`: `sliceHostElasticity.unmeasuredMegabytes: 4096` (single source; equals the measured recent peak of the broadest read, 4197 MB, and the existing `rebuildPriorMegabytes` of the capacity policy; far below the 6553 MB ceiling; the grant grows in place when a generation needs more).
- `⌨️command/🌐️host/🟦️.ts`: the service's `learned` adapter passes the kind.
- `🔬️test-file/🛂️capacity/🟦️.ts`: a test file that nests `repo run` books `max(2048, learned task-kind peak or the 4096 MB prior)` for its graph plan, not the host-wide history.

Effect on the reproduced request (fresh Norm task scope, store of 2026-12-05): 6035 MB requested / 2414 MB minimum before; 4096 MB requested / 2048 MB minimum now (-32 % / -15 %), and after the first three completed task loads the booking is the task class p95 x 1.15 only. A narrow read can no longer borrow the 4.2 GB of the ready read x 1.44.

## Tests (plain pinned bun 1.4.2)

- `🗓️scheduler/📈️learn/🧪️tests/🧭️kind-fallback/` (`🔣️.json` = the live history of the table above, `🐍️.py` independent oracle, `🟦️.ts`): own scope, kind class, unmeasured kind (0), two-run scope falls to its kind, lineage shape, before/after booking, nested test-file booking. 4 pass.
- `🗓️scheduler/📈️learn/🧪️tests/🟦️.ts`: 8 pass (unchanged laws, incl. the host-wide fallback without kind).
- `🏡️resident/🧪️tests/📐️booking/🟦️.ts`: new case, a task selection reads under the kind `tasks`, books the prior unmeasured and `3000 x 1.15` measured; 8 pass. With `🧷️grant-floor`, `📈️grant-growth`, `🏃️slice-run-alone`, `🧮️slice-concurrency`, `👷️slice-worker-scope`: 44 pass.
- `🕸️graph/📥️load/🧠️admission-memo/🧪️tests/🪶️bounded-read/` (`🐍️.py` generator, `🧵️.ts` fresh-process reader, `🟦️.ts` law): the memory benchmark of slice planning data. A 60 000-observation / 150-owner / 225 000-row memo (14.7 MB, Python generated, same rows/owners/refs counted by the oracle) must read with a peak growth of at most 3 KB per observation (live 2.1 KB; synthetic 133 MB / 60 000 = 2.2 KB) and retain at most 1 KB per observation afterwards (live 0.4 KB). 1 pass.
- Not run: `🔬️test-file/🧪️tests` (queue for test-file grants on the saturated host; stopped to not add load).

## Verification of `repo run`

`repo --help` prints the command list. `repo run test-s-plugins-norm-artifacts-en1991-standards-1-subsets-any-295bf0:test --dry-run` (log `graphslice/run-en1991.log` in the scratchpad, bounded to 900 s) made the changed sources restart the graph service ("Starting the repo graph service for this host"); the new generation then reported "waiting for the previous service generation (pid 69979) to finish its 1 running slice read": that old generation holds the 4827 MB ready-read request (queued 2460 s) in a host at -101 MB spare, and only one generation reads the graph at a time. So the run **did not reach its tasks within the session**: the blocker at the moment of the attempt is the old generation's queued read and the 7459 MB of format-3 grants, not the booking of the new one. The new booking cannot be shown live until that queue drains (`repo service host stop` releases the old generation, or the ready read gets its 4.8 GB); no job was started and nothing was restarted by hand.

## Not done / next

- The real peak of a complete Norm task slice (owner phase working set, 3.3-4.2 GB at the peak of the ready read) is unchanged by this report; the owner-phase reduction (shared closure rows, released cutoff graph) stays with `repo-graph-service-oom.md`. Once one Norm task scope completes, `repo capacity status` and the store show its real p95 and the booking follows it.
- Count "older format" grants by observed footprint (capacity owner), see root cause 4.
- `.cache/f/ready/slice/*/slice-memory.json` estimates of collections (188 MB analysis images vs 8.8 MB charged) disagree by 20x; the report estimator should use the charged bytes.
