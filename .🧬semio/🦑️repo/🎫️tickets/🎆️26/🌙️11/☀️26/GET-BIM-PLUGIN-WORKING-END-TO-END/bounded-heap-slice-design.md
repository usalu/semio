# Bounded-heap slice read: measured breakdown and design

Ticket `26/11/26/GET-BIM-PLUGIN-WORKING-END-TO-END`. Goal: any slice read stays near 1 GB resident whatever the repo size. Nothing is landed while BIM activation run 14 is alive; all code goes to whole-file scratch copies in `scratch/bounded/` of this folder.

## 1. Measured breakdown

Sources: the service's own `[slice-release]` telemetry of run 14 (host log `host-891a9436aa83.log`), the real `first-owner` probe of `🪶️slice-memory` (run with the managed bun, light, nice 10), and a heap summary of that probe written with `writeHeapSummaryV1` (`scratch/heap/slice-heap-*.json`, scratchpad of this session).

### 1.1 The 3.8 GB worker of run 14 (`taken 530 of 1149`)
| source | value |
| --- | --- |
| `[slice-release]` (three samples in the owners round) | resident 1959 to 2893 MB, JS heap 1507 to 1724 MB, external (typed arrays, packed rows) 971 to 1138 MB, footprint after collection 2457 to 2802 MB |
| `infra-activate-react14.log` | worker reaches 1687 MB then 2247 MB of live heap (handover 1 and 2 of 3); the read is `owners 530 of 1149 done, 530 inferred here (3 to 4 running)` |
| capacity | the worker is booked at 3.4 to 4.8 GB and holds 3.8 GB; the host has about 9 GB outside our tools, so the warden pauses it on swap churn |

The heap and the external memory are about equal at that point (1.6 GB and 1.1 GB), the remaining 1 GB or so of the footprint is code, malloc fragmentation and mapped files. Dividing by the 530 finished owners gives about 2.5 MB of JS heap and 2 MB of external memory per finished owner that stays resident after it is finished.

### 1.2 What one owner costs (probe, real workspace, 46 595 rows)
| | value |
| --- | --- |
| baseline after bootstrap | 60 to 62 MB, 
| after the first owner (heap + extra memory) | 725 to 730 MB (two different owners: identical 725.2 MB), 3.27 M objects |
| after releasing the inference memory | 722 to 823 MB (it does not go back: the retained set is not the capture) |
| heap summary at that point | 436 MB of JS objects |

Of those 436 MB (`classes`, `retainerPaths` in the summary):
- strings: 274 MB (63 %), 1.03 M strings. Largest groups by retaining path: `witness.extra.live` arrays 38.8 MB, row `typed` sparse arrays 38.4 MB, the string table `texts` 20.6 MB, `edges` 11.2 MB, `witness.extra.paths` 8.9 MB, 72 MB of strings not attributed to a path;
- `Cell Butterfly` (Map and Set backing stores): 59.7 MB, with six 3.4 MB maps (`records`, `reverse`, `verdicts`, `answers`, `ids`, `tuples`) that exist once per process;
- `Uint8Array`: 26.8 MB in 2538 buffers (`bytes` of the packed row store);
- ordinary objects 19.9 MB, arrays 10.6 MB, sparse array maps 7.4 MB;
- module records and code: 12 MB of records, about 8 MB of executables.

So the fixed floor of a worker that has seen one owner is already about 0.7 GB, and it keeps the observation witnesses (path strings per row, about 8 KB per row) after the owner is done. The 1 GB aim is therefore not reachable by recycling or by a smaller batch alone: the row representation and the fixed floor are the structure.

### 1.3 What is retained per finished owner (from the code, not yet measured per class)
`🕸️graph/📥️inference/📦️project-nodes/🟨️.mjs`:
- `results[...]` keeps every inferred project node (`result.projects[name]` with all targets) for the whole read; the final graph is assembled from it;
- `keepTakenThenReleaseV1` puts each project in `takenMemo` and keeps `projectInferenceObservationsV1(cachePath)` rows behind a release that runs only under governor pressure;
- `jobs` keeps the JSON of every project (`owners:jobs (real JSON)`), `resolvedProjects`, `taken`, `ledger`;
- `ownerFactsMemoV1` (admission) is already paged (`📚️owner-facts-pages`) but its row witnesses are retained (`retainObservedRowsV1`).

## 2. Design: a read whose resident set is O(batch), not O(closure)

Principle: after an owner is finished it exists in memory only as an index entry (name, segment, offset, length, digest), at most about 100 bytes; everything else lives in the on-disk memo, checkpoint and node segments and is read back one owner at a time.

1. **Node spill store** (`owner-spill`, new, pure): an append-only segment file per read plus an in-memory index `name -> {offset,length,digest}`. `spill(name, project)` writes the JSON text of the finished project node and drops `result.projects[name]` (replaced by a stub `{name,root}`); `take(name)` reads and parses exactly one. Idempotent, crash safe (length-prefixed records with a trailing digest, the index is rebuilt by scanning), bounded resident bytes `index entries * 100`. Reuses the owner-checkpoint pack format where the record fits; one file per read otherwise.
2. **Observation rows as ids**: a row keeps `kind` (1 byte), `pathId` (u32 into a path table that lives in a file and is memory-mapped, the table format of `📍️path-table`) and `fact` (typed record). The `witness.extra.live/paths` string arrays become `Uint32Array` of path ids (strings 63 % of the heap today). The path table is paged by directory block with an LRU of a few MB; lookups by id are O(1) on a mapped file.
3. **Admission memo paged**: `readAdmissionMemoV1` keeps the header and the path table; the `observations` and `owners` sections are read by offset (the header already lists them in order), so a warm read never holds the whole 126 to 176 MB file.
4. **Batch admission by heap budget**: the owner loop runs at most `K` owners in flight where `K` is derived from the measured heap, not a constant: `K = clamp(floor((budget - floor - spilledIndex) / perOwnerPeak), 1, limit)`; after each batch the finished owners are spilled and `Bun.gc(true)` runs. `perOwnerPeak` is the largest in-flight growth measured so far (EWMA), `budget` is `min(1 GB, share of the grant)`.
5. **Assembly streams**: the project graph consumer reads stubs and calls `take(name)` in dependency order; the graph keeps indexes (names, edges as `Uint32Array`) and materializes targets per project on demand. This is the largest consumer change and is the last step; until then the assembled graph (all 1149 nodes) is the remaining O(closure) term and is measured separately.
6. **Safety net stays**: the recycle (need-driven limit, replacement booking, shrink verdict) bounds anything the above misses.

Expected resident set with 1 to 4: fixed floor 150 MB (modules, interner, maps once), batch of 3 owners at 8 MB, path-table cache 32 MB, index 1149 * 100 B = 0.1 MB, assembly of the requested slice only. The target is below 1 GB for the 1149-owner BIM read; this is a design target, not a measurement.

## 3. Plan and what each step must prove
| step | scratch artefact | proof |
| --- | --- | --- |
| 1 node spill store | `scratch/bounded/owner-spill` + vectors + Python oracle of the record format and index | round trip equals JSON, torn tail dropped, resident bytes bounded (law test with 2000 synthetic owners: heap after spill is flat) |
| 2 batch budget | `sliceBatchSizeV1` + vectors + oracle | K never exceeds the budget; K=1 floor; larger measured peak shrinks K |
| 3 path ids for rows | design only first, measured on the probe: 436 MB before, target below 200 MB after one owner | heap summary diff |
| 4 paged memo reads | offsets in the memo header, read of one owner section | byte-identical owner facts versus whole read, peak below 20 MB for a 176 MB memo |
| 5 streaming assembly | consumer API change | graph digest equals the whole read |

Nothing lands before run 14 ends and the set is promoted as a whole.

## 4. Implementation status and measurements per step (scratch only, nothing landed)

All files are whole-file scratch copies in `scratch/bounded/`: `paged-strings.mjs`, `columnar-rows.mjs`, `owner-spill.mjs`, `batch-budget.mjs`, `vectors/*.json` with the Python oracles `vectors/oracle-strings.py` and `vectors/oracle-batch.py`, `tests/bounded.test.ts` (6 tests, all pass with the managed bun: `bun test ./tests/bounded.test.ts` in that folder), `measure-rows.mjs`, `measure-spill.mjs`, `probe-series.mjs.txt` (the one-owner probe looped over several owners).

### 4.1 Step 0: fixed floor versus marginal cost (one-owner probe, 2 owners in one process)
| after | live heap + extra memory |
| --- | --- |
| bootstrap | 60 MB |
| owner 1 (`agent-sessions-rs`, 46 595 rows) | 726 MB |
| owner 2 (`2d-text-rs`, 46 353 rows) | 747.5 MB (+21.5 MB) |
| after `releaseInferenceMemoryV1` | 693 MB |

So about 660 MB of the first-owner cost is a fixed floor of the worker (modules, shared closure graph with its witnesses, string tables), and a further admission owner of 46 k rows adds about 21 MB. The 3.8 GB at 530 inferred owners is the sum of that floor (0.7 GB) and a retained cost of roughly 2 MB of heap plus 2 MB external per inferred owner, which comes from the inference round (results, taken memo, rows kept behind `keepTakenThenReleaseV1`), not from the admission witnesses.

### 4.2 Step 2 (done first, as asked): path-id rows (`paged-strings` + `columnar-rows`)
Real rows of the probe owner (`rows0.json`, 46 595 rows, 34 671 distinct paths averaging 175 characters, facts about 122 characters of JSON):
| representation | resident |
| --- | --- |
| rows as `{kind, path, fact}` objects | 47.1 MB (1060 bytes a row) |
| columns (`Uint8Array` kind, `Uint32Array` path id, `Uint32Array` fact id) | 0.59 MB (13 bytes a row at 46 595 rows) |
| paged string table (45 194 distinct strings, offsets, lengths, hash slots, 1 MB write buffer) | 2.6 MB, texts in a file, 2048-entry read cache |
| total | about 3.2 MB, 69 bytes a row, 7 % of the object form |
Pack 102 ms and read all 95 ms for 46 595 rows; the row read back is deep-equal (type-tagged facts: string, JSON, undefined). The 1 MB write buffer is a fixed cost per table.

### 4.3 Step 1: node spill (`owner-spill`)
500 synthetic owners of about 58 KB JSON each: held as objects 83.9 MB, spilled 0.18 MB resident (the index, about 100 bytes an owner) with a 29 MB segment on disk; spill 0.26 ms and take 0.14 ms an owner. A reopened segment recovers every finished owner and truncates a torn or corrupt tail (test).

### 4.4 Step 4: batch size by heap budget (`batch-budget`)
Vectors and oracle agree on six cases (roomy, measured peak, unmeasured guess, exhausted budget still runs one, index of 500 k spilled owners counts, limit caps).

### 4.5 What is not done
- The modules are not wired into the worker: wiring means editing `project-nodes` (spill after `keepTakenThenReleaseV1`, stubs in `result.projects`), the row retention of the observation capture, the admission memo reader and the assembly consumer in the live tree. Those edits must land together after run 14 ends.
- The 0.66 GB floor is mostly strings of the shared closure graph witnesses (`witness.extra.live`, `typed`, `paths`): converting that structure to the columnar form is step 3 of the plan and needs a consumer change (`witness.typed` is read as an array of tuples).
- The assembled graph of all 1149 projects is still O(closure) until step 5.

### 4.6 Closure-graph witnesses as columns (scratch, nothing landed)
Whole-file copies in `scratch/bounded/land/`; staged load check `land-check.mjs`, equivalence check `land-equivalence.mjs`.

| Measure (real closure graph, 25 266 nodes, 1011 witnesses JSON-verified) | Objects | Columns |
| --- | --- | --- |
| Graph heap, offline model | 361.4 MB | 168.1 MB |
| Loaded through the real `loadClosureGraphV1` | 219.4 MB | 102.7 MB |
| Saved graph: head digest | 90f7565f3f255225 | 90f7565f3f255225 (identical bytes, 257 chunks) |

The save retains about 400 MB of garbage during the write in both modes; a streaming save is the next candidate. Remaining graph heap is edges (~56 MB) and keys, names and record shells (~110 MB).

### 4.7 Probe benchmarks, wiring status, streaming save (scratch, nothing landed)
Probe `🔭️owners` (series of owners in one process, real workspace, 46 k rows per owner), measured on the current tree before any wiring: baseline 61.6 MB; after owner 1 755.5 MB, 2 830.4 MB, 3 863.0 MB, 4 878.8 MB; released 777.9 MB. The slice-memory contract gains `ownerSeries` budgets (first owner < 850 MB, fourth < 1024 MB, each owner after the second adds < 40 MB, released < 900 MB), so a regression fails the suite; they tighten when the wiring below lands.

| Wiring item | State |
| --- | --- |
| Closure-graph witnesses as columns, observation verdict reader | done, byte-identical saved graph, loaded graph 219.4 -> 102.7 MB |
| Owner checkpoints: progress outside the optional quota, content key, counted declines | done with tests |
| Project nodes spilled after the owner is taken (`💤️lazy-projects` in `project-nodes`) | wired; reads, spreads, serializes, assigns and deletes like the node (test); the end-of-read assembly still materializes every node it reads, so the peak at assembly is unchanged and only the read phase shrinks |
| Admission memo reader | already streaming (observations pushed into the packed row list, owners yielded one by one); no change needed |
| Streaming graph assembly | not done: needs the graph assembly consumer of `results`; to be measured after the spill |
| Streaming save of the closure graph | first step done: the base pool no longer keeps the JSON text of every base (digest keys); peak external memory of a save 536 -> 346 MB (heap 601 -> 411 MB). The rest is per-chunk text, its toJSON arrays and the brotli buffers; next step is incremental hashing and a compressing stream per chunk |

### 4.8 What landed with promotion 661c79dcc315 and run 15 evidence
Landed in the tree (suites green in the candidate: grant-growth 24, owner-checkpoint 20, warden 82, verification 13, read-session 1, memo 3, pause holds 2):
- **Typed refusals instead of text.** The capacity gate raises `HostCapacityRefusedV1` with a `refusal` (`memoryNeverFits`, `memoryUnreachable`, `growthExceedsHost`) and the offered capacity or reach as values. The pool cuts to what the host can give and never reads text; a denied growth ends the worker with `plan-grant-unfundable`.
- **Shrink after repeated kills.** `killsBeforeCut` (2, schema `GRAPH_CUT_POLICY_V1`): a worker killed twice at the same cut level (not by cancellation) is restarted one level lower, so run 15's loop of identical restarts at concurrency 8 now walks the ladder (8, 4, 2, ...). Test: kill/kill cuts to concurrency 4.
- **A paused worker is waiting, not dead.** The watchdog never respawns a stopped worker, and only a real exit counts as an end (test with `watchdog` dead after 40 ms, no `terminate` call).
- **One owner per pause.** Pause holds are counted per reason (`growth`, `parked`, `plan`) in `createProcessHoldsV1` (`warden/⏯️resume`); SIGSTOP is sent on the first own hold, SIGCONT only when no own hold remains and the warden's record does not hold the process. The warden's hold is read from its suspension journal (`hostWardenHoldsProcessV1`), the source of truth, and a continue it deferred is sent by `reconcile` once the warden has released. This removes the fight in which the pool's SIGCONT undid the warden's stop. The warden's own release is the only other SIGCONT site.
- **Checkpoints survive.** See `owner-checkpoint-survival-investigation.md` (volume-relative guard, cleaning before declining).
Run 15 evidence: restart loop at the same cut with 0 owners restored (guard, above), no shrink (no count of kills per level), and a pool SIGCONT against the warden's SIGSTOP (holds). Benchmarks of sections 4.2 to 4.7 (heap-limit probes, streaming assembly, streaming-save garbage) are on hold while run 16 owns the host.

### 4.9 Streaming assembly of the neutral owners (staged in `scratch/bounded/node-stream/`, nothing landed)
Where the whole-closure peak comes from (`discoverBuildGraphPartV1`, `🕸️graph/🧭️discovery/🟦️.ts`, the tail after the primary contributions): `merge` spreads every contribution node (which materializes each lazy, spilled node), then `listed`, `contextProjects`, the `nodes` map of `createMetadata` and the edge discovery hold all projects, and the final `neutral = Object.fromEntries(...)` plus the `owners` list build a SECOND full copy of every node's targets while `projects` is still alive. So the peak at the tail is about 2x the merged closure.
Staged: `stream.mjs`
- `planNodeBatchesV1(sizes, budget)`: pure batching (greedy, an oversized owner is its own batch), compared with the Python oracle `vectors/oracle-node-batches.py` (77 vectors).
- `assembleOwnersEagerV1`: the current neutral construction, copied.
- `streamNeutralOwnersV1({names, read, neutralize, estimate, budgetBytes, signal})`: reads one node at a time from the spill (`take`, nothing kept), neutralizes with the real `neutralBuildTargetV1`, yields batches within the byte budget, yields to the event loop between batches and stops at the next batch on abort.
Proof (5 tests pass, `stream.test.ts`, managed bun): streamed batches concatenate to exactly the eager output (same order, deep-equal canonical JSON), the batch plan equals the oracle's, the canonical sha256 of both outputs is computed by Python and agrees, an oversized owner and an empty closure behave, abort and neutralizer errors reach the consumer, and on 1500 synthetic owners (135 MB of JSON, budget 2.3 MB) the eager assembly holds 147 MB live while the streamed one stays below measurement noise over the baseline (live set after a forced collection with the batch still referenced).
What it does NOT yet do, so landing needs two consumer changes, not only this module: (1) the part result `owners` must become an async iterable (or a callback per batch) consumed by the part merge and the save instead of an array; (2) `createMetadata` and the edge discovery read `Object.entries(contextProjects)` and so still materialize every node; they need to read through `read(name)` per owner. Until (2), the merged closure stays resident once, but the second copy (about half of the tail peak) is gone with (1) alone. Plan: land the module and its tests under `🪶️bounded/🌊️node-stream/`, wire (1) behind the part result, measure the tail with `warm-bim.sh`, then (2).

### 4.10 Streaming set, consumers (1) and (2) staged and green (`scratch/bounded/node-stream/`, nothing landed)
Files: `stream.mjs` (batches, eager reference, `streamNeutralOwnersV1`), `tail.mjs` (`lightOwnerV1`, `withMetadataV1`, `assembleTailEagerV1`, `streamTailV1`), `owners.mjs` (`lazyOwnerEntriesV1`), tests `stream.test.ts` (5) and `tail.test.ts` (7), Python oracle `vectors/oracle-node-batches.py`. 12 pass with the managed bun.
- **(2) metadata and edges read the spill, not the nodes.** What `createDependenciesImplementation`, `createMetadataImplementation`, `createStreamingEdgesV1` and `validateGeneratorOutputProducersV1` read of a project is its name, root, `metadata.nativeRoot`, `metadata.semio` and the names of its targets. `lightOwnerV1(node)` keeps exactly that (a few hundred bytes), so the discovery tail builds `contextProjects` and the `createMetadata` nodes from light records while the full nodes stay in the spill. Proof on 5 seeded worlds (8 to 48 owners, nodes with extra fields, tags, nativeRoot and semio on 40 %): the edges and the metadata computed on the light records deep-equal the ones computed on the full nodes through the real implementations (the same harness as `🌊️streaming-edges`). The metadata map is consumed per owner and each entry is deleted as the stream passes it (test), so the clone of the module facts is released owner by owner.
- **(1) owners as a stream.** `streamTailV1` folds the metadata of an owner into its node exactly as the eager tail does (same validation error text, `semio` merged field by field), neutralizes and batches. `lazyOwnerEntriesV1` consumes the batches in one pass: each neutral node goes to a spill file, the owner entry keeps everything but the node, and `node` is an enumerable accessor that parses it back on read and retains nothing, so `length`, `map`, `filter`, `Map`, iteration, spread and `JSON.stringify` equal the eager list (test, 400 entries: 8.3 MB eager against 0.2 MB resident).
- **Landing as one unit** (when told): add the three modules and their tests under `🪶️bounded/🌊️node-stream/` (target `🟨️.mjs` names), then in `discoverBuildGraphPartV1` (a) build `contextProjects` and the `createMetadata` nodes from `lightOwnerV1` of the merged nodes after `merge` spilled them (`createLazyProjectsV1` already does that for the primary contributions), (b) replace the metadata loop and `neutral`/`owners` construction by `lazyOwnerEntriesV1({batches:streamTailV1(...),entryOf})`. The consumers `announceWithheldProjectsV1` and the generation state (`🕰️generations/🟨️.mjs` lines 329 to 343, `🔌️load/🟨️.mjs` 147 to 153) already use only array operations on `owners`, which the lazy list supports.
- **What it does not remove.** `🔌️load` line 153 copies `owner.node` into its own `owners` output, so the loaded graph still holds every node until the saved graph is streamed from the spill (the streaming save, next). The tail peak (merged closure plus a second full copy plus the metadata clones) is what this set removes. No real cached closure was read: the closure graph stored in the cache holds observations, not the nodes of a part read, so the fixtures and the 5 seeded worlds stand in for it; the first real measurement is run 17's tail.

### 4.11 Streaming the save from the spill, and the parse count of the lazy `node` (staged, `scratch/bounded/node-stream/shape.mjs`)
- **Where the nodes were kept.** The save is already per owner: `🕰️generations/🟨️.mjs` stores one fragment per owner in batches (`stored` jobs, `mapBatchesV1`, cold runs release each job). What kept every node resident was `shapeComputeResultV1` (`🔌️load/🟨️.mjs` line 153), which copied `owner.node` into the shaped owner and read `owner.node` a second time for `Object.keys(owner.node?.targets)`.
- **Repeated parse found.** With lazy entries that is two parses per owner at shaping time (test: every node parsed exactly twice by the current construction) and a resident copy of every node until `result` is dropped.
- **Fix staged.** `shapedOwnerLazyV1(owner, edges)`: the target names come from `owner.targetNames` (a non-enumerable field `lazyOwnerEntriesV1` records at spill time, so no node is parsed to list its targets) and `node` is an accessor delegating to the part owner. Shaping parses nothing (0 parses, test); the stored body reads `node` once per owner when its fragment job runs (1 parse per owner, test with a parse counter, `onParse`), and nothing holds the node afterwards: 300 owners (about 6 MB of nodes) stored in batches of 16 retain 0.1 MB. The stored bodies are byte-identical to the eager ones (sha256 of the canonical body per owner, key order of the shaped owner equal). Other consumers read `owner.unavailable` or `owner.tag`, never the node; `component.stamp` reads the reads, not the node.
- **Landing edit** (with the set): in `shapeComputeResultV1` replace the `owners.push({...})` of line 153 by `owners.push(shapedOwnerLazyV1(owner, orderedEdgesV1(edgesOf.get(owner.name)??[])))`; no consumer reads `.node` more than once per pass.
