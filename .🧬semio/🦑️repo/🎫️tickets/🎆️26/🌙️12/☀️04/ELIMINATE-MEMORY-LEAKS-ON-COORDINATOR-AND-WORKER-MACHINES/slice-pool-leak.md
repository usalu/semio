# 👷️ Slice-Pool Worker Memory and Resident Orphans

Slice of the ticket: the composition host's slice-pool worker
(`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/👷️worker.ts`)
holding 0.5–4 GB on fleet workers, and the "2820 min old composition generate job" on g1-m04.

Sources read: `measurement.md`, `🗑️generated/workers-1.txt`, and the live mirrors in
`/Users/Shared/semio-store/v1/origins/<origin>/{memory.json,slice-memory.json,ready-log-workspace*.txt,service-failure-*.txt,pool.json}` (2026-12-04 02:59).

## 1. What a pool worker is (recycling, slices per worker)

- A worker is **one process per slice load**, never reused. `runWorker` forks `👷️worker.ts` through
  `createProcessWorkerV1` (`detached:true`: it leads its own process group), and `finish` always ends it
  (`worker.terminate()`: SIGINT to the group, SIGKILL after 2 s), then reaps the load's token.
- **Slices per worker: exactly one load.** A load may be the union of up to 16 coalesced task selections
  (`sliceCoalesce.maximumTasks`), and may be handed over at a pass boundary to a *fresh* process up to
  `maximumRecycles = 3` times (`🧠️memory/♻️recycle`, live heap above `min(2048, max(768, 10 % host))` MB =
  1638 MB on a 16 GB host). Nothing survives from one load to the next: module caches, parsed sources,
  observation caches, per-slice maps, listeners and IPC buffers all die with the process.
- Retention between slices is therefore zero by construction. Retention *inside* one load is bounded by the
  declared plan guard: `planLimitMegabytes = 40 %` of the host (6553 MB on 16 GB), ceiling 60 % (9830 MB),
  hold ≤ 5 min, then cut smaller or refuse (`plan-grant-unfundable`).

### Evidence that the big workers are single long loads, not a leak across loads

| origin | pid | age | footprint | what it is |
|---|---|---|---|---|
| g1-m16 | 87885 | 30 min | 3.5–4.0 GB (3170 MB at 24 min) | fleet readiness `workspace` check (`repo run-many`): whole-workspace slice, 3170 inventory records, "taken (pass 3) 616 of 626", round 2 |
| g1-m10 | 36914 | 3→9 min | 1.5 GB flat | one load |
| g1-m14 | 78924 | 2 min | 0.9 GB | one load (previous worker 51867 had 2.3 GB RSS after 92 s, round 1) |
| g1-m03 | 23390 | 0→4 min | 0.5→2.0 GB | one load, ramping |

All four have a live parent (the host's evaluated loader child), none is reparented to pid 1.
`slice-memory.json` of g1-m16: heapUsed 2058 MB, external 714 MB, 10.1 M objects (5.9 M strings, 2.6 M
objects, 676 k WeakRef), guard measure 2771 MB, footprint 3763 MB; the slice's own observation/closure
collections account for ~250 MB, the rest is the inventory of the whole workspace held by the read. The
recycle did not fire at the round-2 boundary because only ~10 of 626 owners were evicted (below the 25 %
`minimumEvictedBasisPoints`) and the live heap was below the 1.5× ceiling: by design a read whose live set is
large stays in its worker. `service-failure-*.txt` across origins shows slice loads refused at 3.3–8.3 GB
(`plan-grant-unfundable`): the workspace read's live set is that large, and the plan guard bounds it.

Conclusion: the 0.5–4 GB rows are the working set of one load each (mostly whole-workspace readiness
reads), within the declared plan bound, released when the load ends. Shrinking that live set is graph-read
work (observation and inventory caches), not a pool leak; see "Left open".

## 2. Root causes found and fixed

### 2.1 A slice worker outlives a killed service (orphan, up to the whole load's memory)

- `createProcessWorkerV1` starts the worker `detached` (own process group), and `👷️worker.ts` unrefs its IPC
  channel and had **no `disconnect` handler** (the project-farm worker already has one:
  `🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/👷️worker/🟨️.mjs:35`).
- The pool ends workers only through `terminate()` or its `process.once("exit")` sweep. A service killed by
  SIGKILL (warden, OOM killer, jetsam, launchd bootout) runs neither, and no signal to the service's group
  reaches the worker's group. The orphan keeps loading (30+ min, 3–4 GB) for an answer nobody reads, and
  keeps its descendants (the `📜️script.ts` role child seen in `slice-memory.json`).
- Measured: a Bun child with an unref'd channel *does* receive `disconnect` when its parent is SIGKILLed
  (scratch probe, bun 1.3.14), so the fix is cheap and reliable.
- **Fix:** `endWithPoolV1()` in `🧵️process/🟨️.mjs`: on `disconnect`, the worker ends itself and everything it
  started (`signalProcessTreeV1(process.pid,"SIGKILL")`: the group on POSIX, `taskkill /T /F` on Windows).
  `👷️worker.ts` calls it before importing the build.

### 2.2 Orphans of a dead service were only swept when the *next* pool started

- The dead-service sweep (`deadServiceRowV1`: rows whose `SEMIO_SLICE_JOB` token names a service pid that
  no longer lives) ran once, at pool creation. A worker that the pool had **stopped** (SIGSTOP during a
  growth wait or a memory hold of up to 5 min) cannot run its `disconnect` handler, so a SIGKILLed service
  leaves a stopped worker with all its pages, and nothing reaps it while the machine's other services keep
  running.
- **Fix:** the reap scope of every load (`scopeOf`) also matches stale rows, so every finished load of any
  live pool on the machine reaps what dead services' loads left behind (same `ps`/`/proc` listing the load
  reap already takes, so no extra listing). A service started under such a load stays protected (existing
  foreign-service rule).

### 2.3 Worker memory was never reported (observability bug that hid this leak class)

- Production passes `maximum` as a function of the host (`⌨️command/🌐️host/🟦️.ts`), but the pool sliced its
  recent samples and its `memory()` rows with `.slice(0,maximum)`, i.e. `slice(0, function)` = `[]`. The
  service's status and exit rows (`workers:workerMemory()`) therefore never showed any worker heap.
- **Fix:** both slices use `maximumNow()`.

## 3. The resident host itself, idle exit and the "2820 min generate job"

- The "2820 min old `@semio-tech/s-dev-composition:generate`" rows on g1-m04 (pids 1730020, 1735520,
  3908336, 3944058, 122 MB each) are `script.ts dev mcp stdio os --catalog … --catalog-target
  @semio-tech/s-dev-composition:generate`: stdio MCP servers of the os product, children of a **live**
  parent (pid 1728141, an agent client). The same on g1-m03 (parent 1420). They are neither composition
  generate jobs nor children of the resident composition host; their lifetime belongs to the client that
  holds their stdin. Not changed here (outside the slice-pool scope; the gateway does end its child on
  stdin end, `🌉️mcp/📡️stdio/🚪️gateway/🟦️.ts:643`).
- The composition host (`runHostForegroundV1`) closes its slice pool on every exit path it controls
  (`.finally(… await slicePool.close())` in `⌨️command/🌐️host/🟦️.ts`; `close()` reaps and kills every load);
  with 2.1 and 2.2 the uncontrolled paths (SIGKILL) no longer leave a load behind.
- **Idle exit does not happen on busy machines (finding, not fixed here):** the host's idle timer in
  `🏛️service/🌐️host/🟨️.mjs` (`runInFlightV1`) treats *any* capacity grant on the machine touched within 120 s
  as "a run in flight". A fleet worker always has some grant, so every idle service host of every lane
  checkout stays forever: g1-m13 `w-69629b3411a7` / `w-f34c248d9495` hosts 4392/4403 min old, g1-m15
  `w-0bcd104f9af8` 4348 min, g1-m14 four hosts (`s/repo-2,3,4,6`), g1-m16 three (`s/repo-3,6,8`, up to
  887 min), each with an evaluated loader child of 250–400 MB (`bun-eval` rows, e.g. g1-m16 64757, 38265,
  559). Grant rows (`~/Library/Caches/semio/host-capacity/grants/*.json`) carry a `pid` but no checkout, so
  the check cannot tell a run of this checkout from one of another lane. This file belongs to the
  service-host slice of the ticket (edited concurrently by another agent, so left untouched here).
  Recommended fix there: count a grant only when its run belongs to this service's root (grant row records
  the checkout root, or the service remembers the pids it served), so an idle lane host exits after its
  `idleShutdownMilliseconds` (30 min).

## 4. Changes

| file | change |
|---|---|
| `…/👷️slice-pool/🧵️process/🟨️.mjs` | new `endWithPoolV1` (worker ends with its group when the pool's channel closes) |
| `…/👷️slice-pool/🧵️process/🟨️.d.mts` | type of `endWithPoolV1` |
| `…/👷️slice-pool/👷️worker.ts` | calls `endWithPoolV1()` before importing the build |
| `…/👷️slice-pool/🟨️.mjs` | load reap scope includes dead services' leftovers; recent samples and `memory()` bounded by `maximumNow()` |
| `…/🏡️resident/🧪️tests/🪦️slice-orphan/{🟦️.ts,🔣️.json,🐍️.py,👷️child.ts}` | new: real-process tether test (pool SIGKILLed → worker and its child gone; control without tether stays orphaned), liveness cross-checked with `ps`; sweep test against the Python oracle |
| `…/🏡️resident/🧪️tests/💓️worker-memory/{🟦️.ts,🔣️.json,🐍️.py}` | new: `memory()` rows under a function bound, checked against the Python oracle |

`…` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host` for the
pool rows, `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build` for the test rows.

## 5. Tests

Language-agnostic: each new test has a JSON corpus (`🔣️.json`) and an independent Python oracle (`🐍️.py`,
`python3 -I`) whose output the TypeScript test must equal; the tether test validates process liveness with
the system `ps` as a third-party oracle next to `processPidExistsV1`.

Commands (from `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident`):

```
bun test ./🧪️tests/🪦️slice-orphan/🟦️.ts ./🧪️tests/💓️worker-memory/🟦️.ts
SEMIO_HOST_CAPACITY_DIRECTORY=<empty dir> bun test <related suites>
```

Results:

- Before the fix: `🪦️slice-orphan` 0 pass / 3 fail (tether export missing; sweep reaped `[]` instead of
  `[910001, 910002, 910003]`), `💓️worker-memory` 0 pass / 1 fail (`memory()` returned `[]`).
- After the fix: 4 pass / 0 fail, three runs in a row.
- Related suites (19 files, 120 tests, `SEMIO_HOST_CAPACITY_DIRECTORY` isolated, load average 43–57):
  110 pass / 10 fail on the default timeouts. Classified:
  - `🛡️plan-guard`, `🔁️restart`: all pass once the warden state is isolated (with the machine's real warden
    in `hold` every pool test with a `reserve` port waits for ever; see open item 4).
  - `✂️cut-stops`, `📐️booking`, `🏷️worker-error`, `🗣️restart-cause`: all pass with `bun test --timeout 60000`
    / `90000` (20/20 and 14/14); default-timeout failures are slowness under the machine's load.
  - `🪑️slot` "a selected read cannot reach its worker…" and `🪦️slice-slot-leak` "a run-alone load…": fail
    with their own explicit timeouts; both inject a no-op reaper and never read `memory()`, so none of the
    three changes is on their path (timing bounds of 1 s under load).
  - `🧱️preload` (2) and `🛡️overlay` (2): pre-existing and unrelated (preload list misses two lazily imported
    modules and the worker never calls `preloadSliceWorkerModulesV1`; overlay capacity acknowledgement
    timeout / native caller refusal).
  - `🤝️slice-share` (4): pre-existing, see open item 3.

Raw outputs: `🗑️generated/slice-pool/*.txt` (tool output, to be swept with the ticket's generated folder).

## 6. Left open

1. Idle exit of lane service hosts on busy machines (section 3): service-host slice.
2. The live set of a whole-workspace readiness read (2–4 GB on 16 GB workers, refused at 3.3–8.3 GB on
   others) is graph-read work: observation caches (`sourceAnalysisImages` 410 MB, `settledReads` 87–259 MB,
   `directoryFacts`, row pools with 0.4–0.7 M WeakRefs) are process-wide for the whole read. The recycle
   decision measures `heapUsed` only, while the guard measures `heapUsed+external` (714 MB external on
   g1-m16); aligning the recycle measure with the guard would recycle that worker at its round-2 boundary,
   at the price of a cold inventory. Left as a decision for the graph-memory owner, not changed blindly.
3. `🧪️tests/🤝️slice-share` fails before and independent of these changes: its request roots are never
   created, and `createProcessWorkerV1` now spawns with `cwd:root` (`posix_spawn` ENOENT).
4. Pool tests that pass a `reserve` port read the machine's real warden state; on a host in warden `hold`
   (this coordinator: level `guard`, hold, trigger `headroom`) they wait for ever. Run them with an isolated
   `SEMIO_HOST_CAPACITY_DIRECTORY`.
5. Live fleet processes were not restarted; the fixes take effect when each host's service reloads on the
   new implementation digest.
