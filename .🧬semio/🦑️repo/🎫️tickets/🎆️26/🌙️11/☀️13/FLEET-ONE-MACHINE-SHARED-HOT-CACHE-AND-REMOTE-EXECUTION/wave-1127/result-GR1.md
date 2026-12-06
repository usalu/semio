ready to land: /Users/ueli/semio-wave-sp/1204/GR1/s1 (GR1s1, no `after`, 12 files); queued, precheck prints `GR1s1 OK`

# GR1 (wave 13): `repo graph` fails with `closure-missing`; the repair path could settle one leaf per round

## 1. Reproduction (read-only, live)
`repo graph --graph-policy=current --lang=en`: 1360 s wall (22 min; 20 min in `source.inventory.imports`, then the disk guard's collectors `land-overlays` timed out, `compile-caches` ran ~10 min), then
`Internal error: closure-missing:dbfcd8330fff0936509223a73ba2831021f7e7aa853c768bc1b52fe8b04722a4 build-input-closures leaf is not on this machine (reference f01a3c96)`, exit 1. Note "Internal error": the typed failure was not a typed refusal at the CLI boundary.

## 2. What `closure-missing` means
- Closure = a build input closure leaf `build-input-closures/<sha256>.json` (or `build-lock-closures/`): the content-addressed file list of a project, named by `SEMIO_SOURCE_CLOSURE_<key>` tokens in the owner fragments of the sealed generation (`generations/o/*.json.br`). Produced when a project is inferred (`🏗️build/📥️inputs`), stored in `.cache/b/g/m/build-input-closures`. The graph read expands those tokens (`📁️workspace` `portableInputs`, 32 projects per chunk) and a leaf that is not on disk becomes the typed `closure-missing` (`🩹️closure-repair`).
- Live state: sealed generation 0 (5529 projects, built 12/03 12:21, manifest `dba8ba15…`). Independent census (Python over `generations.closures.json` and the leaf directory): 16,116 leaves named, **17 absent, named by 19 projects** (13 `flow-extension-*-rust`/`wfc-*-rs`, 4 `mit-bestand-*`, `fixture-generator-fem-*`, `gis-gismap-js`). `dbfcd833…` is named by `@semio-tech/flow-extension-text-rust`; it is neither in the leaf directory nor in the lock directory.
- Why they are absent: the cache keeps no deletion log (`storage-events.jsonl` holds 2 reservation rows from 12/01), so the collector that removed them cannot be proven. The closure supersede (`📏️headroom/🧾️closures`) does count generation fragments as references and has a "never deletes referenced" law, so it is not shown to be the cause; a restored-from-fleet generation that names leaves nobody holds is a covered case (`settleRestoredClosuresV1`). Not guessed further.

## 3. Root cause that is fixable and proven
The repair machinery exists (`settleClosure`: fleet fetch, else purge records and re-derive; `refetchClosure`; bounded `CLOSURE_REPAIR_ROUNDS_V1 = 3`), but it settled **one leaf per round**: the expansion threw at the first absent leaf of the first failing chunk, the load carried one `key`. 17 absent leaves exhaust 3 rounds, so `--graph-policy=fresh` also ended in `closure-missing` (as SC4 saw), and `current` (never builds) failed with the raw first leaf and a boundary "Internal error" with no way forward.

## 4. Fix (GR1s1, 12 files; schema first, en/de)
- `🩹️closure-repair/🟨️.mjs` (+ `.d.mts`): `closureMissingSetErrorV1(rows, cause, texts)` (one typed failure with `missingClosures`, the first leaf kept as `missingClosure`/`missingNamespace`/`missingProjects`, bilingual `texts`), `mergeMissingClosuresV1` (one row per leaf, projects united and sorted, capped at `CLOSURE_POLICY_V1.maximumMissing` 4096), `readClosureLeafOfPassV1` (note an absent leaf, read on; any other failure stops).
- `📁️workspace/🟦️.ts`: `portableInputs` reads on after an absent leaf and fails once, after the last leaf, with the whole set.
- `🕰️generations/🔌️load/🟨️.mjs` (+ `.d.mts`): `expandStreamV1` collects the absent leaves of **every chunk** and fails once (other failures still stop at once); `missingClosuresOfV1`; the repair round settles every leaf of the set (`settleClosure` per leaf, one `prepare`, one invalidation, union of the projects asked of the fleet), and the refetch loop tries every leaf; `missingFailure` gives every closure-missing failure bilingual texts: `closureMissing` under `current`/project-scope current (names the count, the first key, the projects and `repo graph --graph-policy fresh`, never rebuilds, settles nothing) and `closureUnrepaired` after the rounds.
- `🗣️messages/🟨️.mjs`, `🧬️schema/🔣️.json` (generations): the two messages in en and de.
- `🗣️language/📣️progress/🧬️schema/🔣️.json`: typed refusal class `closure-missing` (`texts`, exit 1): the boundary renders it as itself, no "Internal error".
- Tests (independent Python oracles): closure-repair (set law equal to the Python merge incl. the 4096 cap; a pass over 8 leaves equal to a Python existence walk, other failure stops), load (`expandStreamV1` over 5 chunks equal to the Python grouping; six absent leaves cost the same builder rounds as one and the graph equals the Python graph model; `missingClosuresOfV1`), current-never-builds (3 absent leaves, en/de typed refusal, nothing built/settled/fetched, pointer unchanged), typed-refusals (class sample).

## 5. Proof (overlay `~/.l/3f08/boot-GR1`, nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, direct bun `--timeout 120000`, pinned python 3.14; hub link never written; deleted)
- Green: load 118 pass, current-never-builds 13, closure-repair 9, typed-refusals 16, portable 3, head-only 3, generations closure-repair 11, remote-exchange closure-leaves 11, edges-env-heal 7, stream and collect-journals pass.
- Red (the 8 impl files of the stage replaced by live bytes): closure-repair, typed-refusals and current-never-builds fail to link (`closureMissingSetErrorV1` missing), and the load law "six leaves cost the same rounds as one" fails by behaviour (3481 ms, bounded rounds exhausted).
- Stage-restricted `tsc` over the 5 touched `.ts`: 0 errors in the stage; one error exists on live in `🧭️discovery/🟦️.ts(84,34)` (not touched). `tsc` caught an out-of-scope variable in `portableInputs` before the fix, now covered by the pass helper test.
- Not run: the repair on the real 17-leaf generation (it needs the fleet cache or a 2-3 h re-derive of 19 projects; not a proof step here); `retire` test 2 fails in this overlay with `Original test artifact directory required` (env gap, file untouched).

## 6. Follow-ups
- After landing, `repo graph --graph-policy=fresh` repairs all 17 leaves in one round (fleet first, then re-derive the 19 projects only).
- The disk guard of a read-only graph query waited ~10 min in the `compile-caches`/`land-overlays` collectors (needs 12 GiB, 9.9 GiB free) and `source.inventory.imports` took 20 min: SI1 owns the latter.
- A deletion log for the closure supersede and the cache GC (who removed which leaf, when) would let the next absent leaf be attributed; not added here.
