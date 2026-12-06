# Graph Slice Read: Checkpoint Reuse and Peak Memory

Ticket: GET-CAD-PLUGIN-WORKING-END-TO-END. Scope: `repo run --source=snapshot @semio-tech/framework-os-dev:activate-cad-react-prototype` exits 75 (plan stage grew to 7895 MB, cap 6553 MB).

## Measurements (this host, 16 GB, shared)

- The stopped attempt (`🗑️generated/activate-snapshot-attempt-memory-stop.txt`) took all 1116 owners (`owners done 1116 of 1116`) and then stood silent for ~5 min while the worker grew to 7.9 GB. The inventory phase (scoped discovery of 1113 admitted owners) before it had been running in one worker for ~2000 s.
- Live worker reports (`.cache/f/ready/slice/*/slice-memory.json`, polled every 20-30 s) of two concurrent reads show the growth starts in the inventory phase, linear in finished owners: ~1.8 GB heap + 1.2 GB external after 634 owners (800 s), i.e. ~3-5 MB per discovered owner. Both workers were killed by the host warden near 3 GB.
- A heap summary of a worker at 2.1 GB (`🗑️generated/heap/slice-heap-*.json`, taken with the existing `SEMIO_SLICE_HEAP_SNAPSHOT_*` control file, removed afterwards): 5.6 M nodes, 1.13 GB; 2.07 M strings = 779 MB; observation rows with their witness/listing/text payloads, `Dirent`/`Stats` caches and two 72 MB strings held by suspended async frames. No single leak: the retained set is the per-owner discovery working set, which only grows because one worker discovers every owner of the closure.
- Owner checkpoint packs (`.cache/b/g/m/inference/selections/<scope>/oc`) exist for several scopes at once (256 packs / 324 MB, 100 packs / 548 MB, 37 packs / 138 MB), and every older scope directory is empty.

## Root cause (a): checkpoints are never restored across runs

1. A checkpoint scope is `sha256(selection + sourceRoot)` (`buildGraphScopeKeyV1`). With `--source=snapshot` the source root is the snapshot lane (`.l/3f08/s/repo`, `repo-2` ... `repo-8`), taken from a pool by whichever lane is free. A new `repo run` on another lane has another scope, so none of the owners finished by the previous run (they are in the other scope's packs, 1100+ saves) are looked up. Rows record absolute paths under the lane root, so they cannot simply be shared by scope.
2. Within one run (retries on the same lane) restores work (94, 222, 439 restored owners in the log), which is why only the first lines of each attempt read `0 restored owner checkpoints`.
3. The pin that protects `oc/` packs from optional-cache retirement lived exactly as long as the pid of the worker that wrote them; the memory guard kills that worker, so the packs of the stopped run were retired by the next LRU pass.

## Fixes

- Cross-lane restore (`💾️owner-checkpoint`): a pack header records the `root` it was written under; `openSiblingOwnerCheckpointsV1` reads the newest other scopes of the same admission format, never writes, and returns an owner as it reads under the live root (`rebaseBetweenRootsV1`, boundary-exact, refused for nested/relative/equal roots). The caller still revalidates every row against its own tree (`hold`) before adopting, and the entry is re-saved into the own scope. Wired in `📥️load/🟦️.ts` (`recover` asks the own scope, then the siblings).
- Pin grace (`⚡️caching/.../🔎️scan`): the pin of a dead holder keeps its `oc/` packs for `OPTIONAL_PIN_GRACE_MILLISECONDS_V1` (6 h, counted from the first read that saw the holder gone), so a retry queued behind host capacity resumes.
- Bounded peak (`♻️owner-recycle`): every 8 finished owners (never before 16) the worker measures its live heap and, above the recycle threshold, flushes the checkpoint and hands the read to a fresh worker through the existing recycle protocol (`SEMIO_SLICE_RECYCLE_*`, at most 3 handovers, no handover when a fresh worker is not smaller than its predecessor). A worker's live set is therefore bounded by the threshold plus one check interval instead of the whole closure; the fresh worker restores the finished owners from the checkpoint instead of observing them again.

## Tests (language-agnostic case tables)

- `🕸️graph/📥️load/💾️owner-checkpoint/🧪️tests/🌱️sibling` (`🔣️.json` case table, Python oracle `🐍️.py` for the rebasing, real sibling packs across two scopes, foreign format / same scope / nested roots refused).
- `🕸️graph/📥️load/♻️owner-recycle/🧪️tests` (`🔣️.json`: decision table and the memory-bound simulation of 1116 owners at 3.3 MB each: peak <= threshold + 8 owners, at most 4 workers, all owners finished).
- `⚡️caching/.../🧪️tests/♻️lru` (`🧾️dead-pin-grace.json`: alive, first sight, inside the grace, after the grace).

## Open

- The owners-round assembly after the inventory (taken memo, project texts, module-graph metadata of 52 k source files) was not profiled: no worker survived to it on this host. The heap summary hook is armed by writing `{directory, thresholdMegabytes}` to `$TMPDIR/semio-repo/<uid>/slice-heap.json`.

## Update after the first live runs

- Activation after the first fixes (`activate-memory-stop-2.txt`): the inventory now restores 1088 of 1226 owners from checkpoints (138 discovered), and its recycles work; the stop at 6674 MB (was 7895 MB) happens after `owners done 1116 of 1116`, inside the `owners-round` step (`discoverBuildGraphV1`: owner take, dependency-edge import parsing of ~52 k files, `createMetadata`).
- Heap summary of a dry-run worker at 2604 MB (inventory phase, before the next handover): strings 826 MB (3.36 M), observation row objects (`Object.path`) 233 MB (745 k), source texts held by `texts`/`witness.live` ~90 MB, the shared witness-string pool held live.
- The earlier memory-bound test failed on a test bug (the carried recycle state overwrote the heap limit with the host-scaled one); fixed, the simulated peak stays within threshold + one check interval.

## Further reductions

- Inventory handover (`inventoryHandoverV1`, `♻️owner-recycle`): after the inventory and before the owners round, when the admission memo is on disk (`durable`), the worker above the recycle threshold hands the read to a fresh worker. The fresh worker restores the memo and the owner checkpoints instead of carrying the inventory working set (observation rows, pools, restored owner facts) into the owners round; same recycle protocol, same futility and maximum-recycle guards.
- Witness string pool (`👁️observation/🧵️string-pool`): the table of shared witness strings was bounded by 4 M entries (a limit declared in bytes, used as an entry count) and pinned every string of the whole walk; it is now bounded by characters (`witnessPoolCharacters`, 128 M) and starts a new generation above it.

## Verification status

- Run directly with bun (`repo test-file` stayed starved on the shared host): sibling checkpoint 3/3, `♻️lru` 12/12, owner-recycle 15/15 (decision table, memory-bound simulation, inventory handover table), string pool 5/5, witness 6/6, inventory 11/11, discovery-round 2/2. Owner-checkpoint 11/12: the one failure is environmental (`image-host-free-insufficient`, 3.0 GiB free of 3.1 GiB required in the test sandbox).
- Not measured yet: the peak of the owners round with the inventory handover. The dry-run was stopped on request so the real activation keeps the memory; rerun it alone with the heap hook (`{directory,thresholdMegabytes:4500}` in `$TMPDIR/semio-repo/<uid>/slice-heap.json`) to take the owners-round summary and record the peak and the restored/memoized counts here.
