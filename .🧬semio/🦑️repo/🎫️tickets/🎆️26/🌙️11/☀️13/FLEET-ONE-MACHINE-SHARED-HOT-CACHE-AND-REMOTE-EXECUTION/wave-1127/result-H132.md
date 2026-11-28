not ready: the typecheck gate of `repo land check` hit its 600 s compiler cap twice (620 s, 617 s at load 90-110, swap full) with no diagnostic; every other gate passed and all 4 declared test files pass (stage: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H132/stage). H129: rerun `repo land check` on that stage when the load is below about 70 (H126's typecheck took 113 s at load 66); if it passes, it is ready to land.

# H132: where the parent's 11-12 GB go, bounded retention, learned grant, per-owner time
Deutsch: H132: wohin die 11-12 GB des Elternprozesses gehen, begrenzte Haltung, gelernte Zusage, Zeit je Projekt.

Sources (no new read was started; the coordinator has 16 GB-class memory, swap 33 of 34 GB used, load 80-100): `SP/H108/graph.log` (68,802 lines), and the process's own trace `$TMPDIR/semio-footprint/7419.log` (the reading child of H108's read, pid 7419, grant 2341 MB, 545 sample rows, 31 owner-clock rollups of 50 owners). `SP` = the scratchpad.

## 1. Memory attribution (measured from those two files)
Pid 7419 is the process that really infers (the door parent 41584 holds 38 MB). Series from the sample rows, MB:

| time | step | footprint | resident | managed | external | ArrayBuffers | objects |
|---|---|---|---|---|---|---|---|
| 01:44 | plan.facts | 1728 | 1415 | 1034 | 777 | 111 | 5.0 M |
| 03:10 | wave 1 | 4127 | 2884 | 2339 | 1319 | 110 | 21.6 M |
| 05:10 | wave 3-5 | 8266 | 3963 | 4567 | 2183 | 235 | 55.0 M |
| 07:15 | before main phase | 11353 | 7950 | 6377 | 2875 | 347 | 83.0 M |
| 08:57 | main phase | 11677 | 10343 | 7652 | 3419 | 322 | 99.0 M |
| 09:52 | main phase (peak) | 12529 | 6940 | 8019 | 3691 | 474 | 101.7 M |

What the 12.5 GB footprint consists of at the peak:
- Managed JS heap 8.0 GB (101.7 M objects: 32.7 M strings, 29.7 M arrays, 10.2 M plain objects, 1 M cell butterflies, 0.16 M promises, 0.14 M structures). External (runtime-owned backing stores of those strings/arrays) 3.7 GB, native ArrayBuffers 0.47 GB. Together about 11.7 GB of the 12.5 GB footprint; the rest is allocator overhead.
- Resident (3.5 to 10 GB, swinging) is a different number from the footprint: the machine has swap full, so about 5 to 9 GB of the footprint sit compressed or swapped; the footprint (what the capacity grant is judged by) counts them.
- The registered collections explain none of it: at every `after the wave` line the named collections sum to 0.2 to 1.0 GB (`generation:carry.upserts` 790 MB constant, frontier 42 MB, closure entries 96 MB), while managed was 3.7 to 6.1 GB. At the last wave settle (`line 44602`) managed fell from 5479 MB to 302 MB in one forced collection, and in the last collection of the read (11:10) managed fell from 8012 MB to 339 MB (objects 103 M to 0.2 M) while the footprint stayed at 12120 MB.
- Therefore: (a) the 8 GB is reachable until some owner of it is dropped (the census after 631 `collected and shrunk` collections kept finding it live), it is not allocator slack; (b) it is released in one piece when the holder lets go, so it is state kept per owner/per wave, not growth inside the inference; (c) the footprint does not follow it down (a collection returns managed bytes, the allocator and the compressor keep the pages): 631 gate collections moved the footprint 384 MB to 12.1 GB monotonically ("held 13281 MB, collected and shrunk to 12191 MB").
- Per owner: managed grew about 2 GB over the 3141 owners of the main phase (many adopted from the fleet), and about 6 GB over the 565 owners of waves 3 to 5 (about 10 MB per owner), so the holder is wave-scoped and per owner.

Which structure holds the 8 GB is NOT proven (no heap profile was taken: it needs a bounded read, see section 5). The code candidate this lane confirmed and fixed is the taken memo: per taken owner it keeps `JSON.stringify(project)` plus the owner's whole observation row array, with NO byte bound (`createTakenMemoV1`, kept for the life of the read by `createReadTakenMemoV1`, filled for every inferred owner by `keepTakenThenReleaseV1`); the strings and arrays by count (32 M and 30 M, about 10 000 each per taken owner) match observation rows of cargo owners. Its share of the 8 GB is unmeasured.

## 2. Time breakdown (31 rollups of 50 owners, 1550 owners, from the owner clock in the trace of pid 7419)
Average per owner, wall 63,983 ms:

| step | ms | share |
|---|---|---|
| queue (waiting for the memory governor / footprint gate to admit the owner) | 55,910 | 87.4 % |
| observe (the inference itself, farm or inline) | 6,302 | 9.8 % |
| inline (parent-side inference) | 1,886 | 2.9 % |
| authority (assembly authority) | 587 | 0.9 % |
| refs | 411 | 0.6 % |
| other / publish / release | 292 | 0.5 % |
| result merge / observations | 0 | 0.0 % |

Reading: the 7.5 owners per minute are not bound by inference, dispatch, merge, hashing or store writes (together about 12 %), but by admission: `headroom of -6395 MB is below one project (2048 MB), inferring one project at a time`, 342 waits of looks at the gate summing 34,539 s. The footprint (12 GB) stands far above the grant (2341 MB) for the whole main phase, so the gate admits one owner at a time and every other owner queues. One parked owner (`norm-en1994-mut-stud-rows`, a single-thread cargo closure walk) held 1773 s with 0 rows on top. The cause is the retention of section 1; no dispatch parallelism helps until the footprint falls under the grant, which is why no parallel-dispatch change is staged (it would only queue more owners at the same gate).

## 3. What is staged
Stage: `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H132/stage` (10 paths, nothing applied, nothing live edited; `B` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`). Touches graph-read and memory code: it lands in a graph/build slot after the running whole read has ended.

### 3.1 Bounded taken memo (goal 2, the one confirmed unbounded per-owner structure of the parent)
- `B/🕸️graph/📥️inference/📦️project-nodes/♻️taken-memo/🧬️schema/🔣️.json` (new, schema first, bilingual): Policy `maximumMegabytes` 256, `rowBytes` 160; the test table schema.
- `♻️taken-memo/🟨️.mjs` + `🟨️.d.mts`: `createTakenMemoV1({holds,retain,policy})` keeps `retainedBytes` = text length + `rowBytes` per row (a declared estimate, never a heap walk); the owner kept longest ago leaves first (insertion order, remembering again moves it to the end), an owner whose own answer exceeds the budget is not kept; every removal path (`evictReferencing`, replay evictions, `forget`, `clear`) keeps the counter exact. `stats()` adds `retainedBytes`, `peakBytes`, `budgetBytes`, `evictedBudget`. An evicted owner is simply taken again by the next pass (the behaviour before the memo existed); no caller changes.
- Test `♻️taken-memo/🧪️tests/📏️budget/` (5 tests, written first): language-agnostic table `🔣️.json` (5 cases: FIFO, re-remember moves to end, oversized owner, forget, small after big) equal to an independent CPython `OrderedDict` model run in the test; N=100 and 4N=400 synthetic owners (2 MB+ offered, 1 MB budget): retained and peak bytes stay <= budget, `large.retainedBytes < 2 x small.retainedBytes`, `entries` likewise, `evictedBudget = remembered - entries` (deterministic, no wall time, no RSS); replay answers exactly the kept owners with their remembered project; default budget = the declared one; clear/evict leave no bytes. Existing taken-memo tests 5/0 unchanged.
- HONEST SCOPE: this bounds what the memo keeps (at most 256 MB + the rows it references); the memo's real share of the 8 GB is not measured. If the next profile shows another holder, the same pattern (byte budget in the schema, counters exposed, N vs 4N test) applies to it.

### 3.2 The read declares its measured peak to its grant (goal 3)
- Mechanism that already existed: a run may declare what it needs (`declareHostCapacityNeedV1` writes `<grant>.need`), the holder reads the largest declaration when the run ends and `hostRunAfterNeedV1` teaches the class estimate (`limited`, learnable even for a failed or cancelled run), the next request of the class is scaled/clamped by `measuredHostPeakV1` and `hostLearnCeilingV1`. Nothing in the graph read ever declared: the footprint gate measured `stats.peakBytes` (12.5 GB here) but kept it to itself, so the grant stayed at the static figure (3072 MB door, 2341 MB parent) and a read that was stopped (as H108 was) taught nothing.
- `B/🧠️memory/🦶️footprint/🟨️.mjs`: `createFootprintGateV1({declare})` declares the peak footprint in MB each time it rose by `declareStepMegabytes` (schema Policy, 256), at most once per step (about 50 writes for 12.5 GB), a throwing port never disturbs the gate; `stats().declaredBytes`; `useEnvironmentGateV1` (the gate of the sealed reading child inside the granted run) passes `declare: need => declareHostCapacityNeedV1(environment, need)`; `bindProcessGateV1(grant,{declare})` forwards it; slice-worker gates declare nothing (they hold no grant of their own). `🧬️schema/🔣️.json`: `declareStepMegabytes`; `🟨️.d.mts`: types.
- The static figure stays only as the first-run seed (no previous measurement = the existing declared class bound `hostClassBoundV1` source `declared`); the learned bound is the existing `measured` source, capped by the existing ceilings. Learning stays off for a host under memory pressure (`pressured`): a thrashing host (H108) does not teach, by the existing rule.
- Test `🦶️footprint/🧪️tests/📣️declare/` (4 tests): table `🔣️.json` (readings -> declared MB) equal to an independent CPython model; the gate declares exactly the table's rises; a throwing or absent port keeps measuring; the environment gate writes the largest declaration (2048 of 512/300/2048/1024) into the real need file of a fresh grant id. Existing footprint tests 54/0 unchanged.

### 3.3 Gate output (`repo land check <stage>`, load 80-100, swap full)
- debug-lines passed, dangling-imports passed, rust and suite-law skipped.
- tests passed (447 s): taken-memo budget 5/0, taken-memo 5/0, footprint declare 4/0, footprint 54/0.
- typecheck: `timeout typecheck.compiler.timeout {"seconds":600}` (620 s) on the first run: the compiler hit the 600 s cap on this host; no diagnostic was printed, so it is NOT proven green. A second full run gave the same timeout (617 s) with tests passed again.


## 4. Not done / design only
### 4.1 What still has to be measured (goal 1, the last step)
The holder of the 8 GB is not named. Measure on the 16 GB-class worker that took the slice (not the coordinator), with the repo's own tools and no whole read: run the bounded slice read of a few hundred owners (`ownerRoots` of the owners of waves 3 to 5, e.g. the cargo norms) with `SEMIO_GRAPH_HEAP_PROFILE=<dir>` (the existing `profileHeapV1`: snapshot at 1200 MB then every 1024 MB, at most 4, `holders.string`/`holders.Array` of the last against the first, `process.unreachedMegabytes`, `externalMegabytes`), and `SEMIO_GRAPH_COMPONENT_EDGES=1` as in H108; read the grouped holders of the last snapshot. The expected answer by the counts above is rows/strings retained per owner (taken memo rows, observation scopes (`observation:scopes` 882,240 entries), owner-pool wave units with the project JSON, `results.projects`). The parent of the next whole read prints `owners:*` collections only when `registerSliceCollectionsV1` is read by a slice report; add the memo's `stats()` to that line when the profile names it.
### 4.2 Streaming per-owner results (goal 2, the full design)
After the profile names the holders: the parent keeps per owner only `{name, recordDigest, rowCount, bytes}` and writes the project fragment and the observation rows to the store at the moment the owner is taken (`onOwnerObservations` already receives them; `storing 61 project fragments` already stores them per wave), then releases the object; `results.projects[name]` becomes a lazily read fragment by digest. The N versus 4N test of 3.1 is the template (retained bytes under a declared bound, exposed counters). It is a large change in the 142 KB `project-nodes/🟨️.mjs` (one dense file) and in the generations merge; not staged because the holder is unproven.
### 4.3 Footprint does not follow the heap down
631 collections moved the footprint monotonically up (384 MB to 12.1 GB) while the final collection freed 7.7 GB of managed memory without lowering it: macOS keeps the freed and compressed pages in `phys_footprint` of a swapped host. The gate therefore waits for a number that never falls. Two design options, neither staged: (a) judge admission by `managed after collection + external + ArrayBuffers` (what the process still holds) when the host is swapping, and keep the footprint only for the host-level guard; (b) run the main phase of a whole read in a fresh child process per N owners (the parent keeps digests, the child's pages are returned when it exits), which is what makes RSS independent of the owner count. Both change admission semantics; they need the profile first.
### 4.4 Rate (goal 4)
Per owner the queue is 87 % of the wall: the cure is a footprint under the grant (4.2/4.3), not parallel dispatch; the fleet adoption lane (H126: 7.5 owners/min locally plus 7.5 adopted) and worker slot issue (0 to 1 of N slots running) are outside this lane. Once the footprint stays under the grant the governor admits `limit` owners at once (8 here) and the unthrottled rate is bounded by `observe` (6.3 s) + `inline` (1.9 s) per owner per slot: 8 slots / 8.2 s is about 58 owners/min, so 5054 owners would take about 90 minutes locally instead of 11 hours (derived, not measured).

