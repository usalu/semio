# Slice worker memory: what dominates and what was cut

Measured with a real-owner harness (no `repo run`, no service, private staging): `slice-memory-profile.mjs` (ticket folder) opens the farm deriver (`🏭️farm/👷️deriver`) on the real workspace, infers every 40th owner of the registry through the same `observeOwnerFactsMemoizedV1` / row pool / owner-facts pages the worker uses, then walks the memo stages (pack, write, read, sealed admission, encode, decode) with `bun:jsc` heap statistics after two full collections. `slice-memory-rows.mjs` and `slice-memory-write.mjs` are single-stage microbenchmarks on the 72,196 real rows the harness dumped (`🗑️generated/rows.json`, 23.5 MB, 50,825 distinct paths of 154 characters on average, emoji so UTF-16). Numbers are heap + extra memory (MB). The host was at load 6-8 with 16 GB swap used, so only 8 owners (6 inferred, 2 refused as the registry says) were affordable.

## Top retainers (measured)

| # | Retainer | Cost | Scales with |
|---|---|---|---|
| 1 | Fixed cost of the first owner: modules, source-analysis caches, the registry (held twice: producer and deriver), string tables | 338 MB heap + 183 MB extra, 2.35 M objects after ONE owner (live part 170 MB in the snapshot: ModuleLoader 31 MB, texts 19 MB, arena 8 MB) | process |
| 2 | Weak row pool key text: every distinct row held its identity text (path + stamp, about 500 bytes of UTF-16) as Map key and finalization-registry token | 1157 bytes/row over a freshly parsed row (2125 B/row total at 153-character paths, 4500 B/row at 453); 36 MB of 72k rows in the snapshot (`FinalizationRegistry.dead`) | distinct rows, path length |
| 3 | Admission entries of `sealedOf` materialised all at once (`facts` and `rows` read eagerly for every owner) | +111 MB and +2.05 M objects for 6 owners (248,239 row references, about 450 B each); at 1343 owners with about 1 M references this is the "verified memo rows" figure | row references |
| 4 | Memo observations as objects (`readAdmissionMemoV1`, the `lent` rows and the `remembered` result) | 940 B/row (68 MB for 72k rows) | rows of the memo |
| 5 | Packed row store (typed columns + arena) | 450 B/row (32.5 MB for 72k rows), 240 B of it arena | distinct rows |
| 6 | Authority encode text + decode | 1116 B/row for the encoded text, about the same again parsed | rows |

Not dominant: `writeAdmissionMemoV1` (0 MB retained, streams in 1 MiB chunks), the owner-facts pages (paged to a file, 3.3 MB of facts JSON for 6 owners), the string sharing of facts.

## Fixes (behaviour and hashes unchanged)

1. Row pool keyed by a 53-bit hash, never by the text (`👁️observation/🔢️row-table/🟨️.mjs`, `createRowPoolV1`): the identity text is built transiently, hashed, and a hit is verified field by field against the pooled row, so a collision never merges two rows (the later one stays unpooled). `createRowPoolV1({hash})` lets a test force collisions. Identity classes are byte-identical to before (`factKey` is the old tail of `identity`).
2. `sealedOf` hands the streamed publication admission entries whose `facts` and `rows` are getters (`🤝️selected-exchange/🔌️attempt/🟦️.ts`): the publication reads one entry at a time (rows in the index pass, facts in the write pass) instead of every owner's facts and row objects before its first blob.

## Before and after

| Measure | Before | After |
|---|---|---|
| Row pool, 72,196 real rows (`slice-memory-rows.mjs pool`) | 2125 B/row, 146 MB | 1144 B/row, 79 MB (pool overhead over a parsed row 1157 -> 176 B/row) |
| Pool test fixture, 153-character paths (`🪶️slice-memory`) | 2103 B/row | 1187 B/row |
| Same, 453-character paths | 4500 B/row | 2383 B/row (overhead 288 B, independent of path length) |
| 8-owner read, heap + extra after owners (harness) | 814 MB | 747 MB (-67 MB, -8%; 72k rows, row pool share only) |
| Sealed admission for 6 owners | +111 MB, +2.05 M objects, held at once | 0 MB retained, one entry at a time (a blob is stored before the first row is read) |
| Pool CPU, 72k rows | 42 ms first, 48 ms hits (with parse) | 67 ms first, 88 ms hits: about +0.5 s per million row hits |

Extrapolation to the 1343-owner closure (about 200k distinct rows, about 1 M references): pool -230 MB, sealed admission -450 MB or more at publish time. That is roughly 0.7 GB of the 3.2-4.3 GB, not the whole way to under 2 GB; the fixed baseline (item 1, about 0.5 GB live plus garbage that the resident size shows as 1.1-2 GB RSS) and the row objects below remain.

## Still open (largest first, not done)

1. Hold memo and captured observations as packed ids with lazy row views instead of 940 B objects (`readAdmissionMemoV1`, `lent`, `remembered`, `captured.observations`): about 500 B/row, but nine consumers (hold check, journal, forgotten, seal, authority encode) take arrays of row objects.
2. `sealedOf` still parses the whole graph text and the whole receipt (`JSON.parse(source)` only to index project roots; `authority.observations` as objects): stream the roots, decode rows lazily.
3. The first-owner baseline (2.35 M objects): the registry is held twice (producer and deriver) and the script-closure caches are filled for all owners at the first one.
4. The streamed publication keeps `byRow`/`byText` for all distinct admission rows during the index pass; key by packed row id to drop the neutral row objects.

## Tests

- New `🕸️graph/📥️load/🧪️tests/🪶️slice-memory/` (`🔣️.json` budget case in the language-agnostic fixture, schema, `🟦️.ts`): pooled bytes/row under 1500 and 2600, pool overhead under 360 B/row at both path lengths (fails on the old pool with 2103 and 4500 B/row, verified by running the same test file against `git show HEAD:` of the old module), model count of distinct rows, stamp-differing rows never merged, forced hash collisions never merged. 5 pass.
- Added to `🤝️selected-exchange/🧪️tests/🔌️attempt/🟦️.ts`: admission entries are read lazily (first blob put before the first row read, one `rows` read per entry). 8 pass (the file exited rc 1 once on the loaded host, passed on re-run).
- Existing: `🔢️row-table` 12 pass, `🪢️row-pool` 6 pass, `🧠️admission-memo` 14 pass, `📚️owner-facts-pages` 6 pass, `🛡️publish-bound` 3 pass, streamed publication 3 of 4 (the worker-size peak test is SIGTERMed by the warden on this host; the others pass individually).
- `🧪️tests/🕸️graph/🩹️repair-rounds` has 2 failures (`stableOwnerFailureHoldsV1 is not defined` in the extracted owner closure), unrelated: another edit of `🕸️graph/📥️load/🟦️.ts`.

# Round 2 (2026-12-01): first-owner cost and compact memo observations

Harness changes: `slice-memory-profile.mjs` settles (`SETTLE=300` ms, then two full collections; unsettled readings carried 50-100 MB of garbage that the next event-loop turn frees, so round-1 and round-2 absolute numbers are not comparable), and measures the memo observation read as objects (the old reader) against packed (hot store, cold store). New: `slice-memory-first.mjs`, `slice-memory-caches.mjs` (direct discovery, heap snapshot holders by named variable), `🪶️slice-memory/🔭️first-owner/🟨️.mjs` (the same as a test probe).

## What the first owner is
- The first owner of the registry is a Rust crate that observes 38,942 rows; every other sampled Rust owner observes about 39k as well. After it: 2.2 M objects, 398 MB settled (heap + external), before any change here.
- The registry is NOT the cost: parse 6 MB, admitted clone 17 MB, source 3.7 MB. Real but small.
- Dropping the deriver, its `caches.native/closures` (83 + 2 keys) and the bounded caches frees nothing. `releaseInferenceMemoryV1` frees 41 MB (row table 21 MB, analysis images, settled reads).
- Named holders in the heap snapshot (Maps with 3.4 MB butterflies): `witnessTuplesV1` (process-wide table of every typed witness row of every loaded closure graph, limit 4 M tuples, kept 51 k inner Maps and 415 k tuples alive after the graph was gone: 560 B per typed row, measured), `machineLocalFileMemo` (up to 65,536 full paths of 150 characters, about 25 MB), `observationIdentities`/`observationMeanings` (per live row object, die with compact rows), registry indexes (`byName`, `byRoot`, `within`, one set per clone).
- Still held after the host's release pipeline: about 180 MB of strings and array storage behind `answers`, `verdicts`, `walkNodes`, `files`, `modules` of the script-input cache `state` (closure walk of the tool scripts). Not fixed; these are the next target.

## Changes
1. Memo observations compact: `readAdmissionMemoV1` streams rows into a packed list (`createPackedRowListBuilderV1` in `🧠️memory/🗜️packed-rows`), 4 bytes per row over the shared row store, row objects only while read (`at`, `freshAt`, `slice`, iterator, `some`, `kindAt`, `pathAt`, `rows()`). Consumers updated: `ownersOfAdmissionMemoV1` (fresh rows per owner), `journalCleanRowsV1` (candidates keep their number, not the row), `rowsForgottenV1` (`some`, no row made), `buildGraphSourceFactsHoldV1`/`observationsHold` (verified `holdChunkRows` = 50,000 at a time, chunk rows released before the next), the load inventory (journal call, hold at the receipt read; the memo-hit path now returns the packed list in `observations`).
2. `createWitnessSharingV1` replaces the process-wide `sharedTypedTupleV1` table: one table per closure graph load, dies with it (`chunkRecordsV1`, `poolBasesV1`).
3. `isMachineLocalPathV1`: verdict memo keyed by directory (a file is its directory's verdict), bound 16,384. Fuzz against the old function on 400,000 random paths: 0 differences.
4. Registry: `readBuildOwnerRegistryV1` returns an already admitted registry as is (no 17 MB clone per discovery call); `readBuildOwnerRegistryTextV1(source)` shares one registry per file text (owner deriver and registry-follow use it). The load module keeps `readBuildOwnerRegistryV1(JSON.parse(...))` because the extracted-closure tests mock that name and the admission-memo test matches its text; switching those 6 sites is the open follow-up.

## Numbers (settled, same host, load 6)
| Measure | Before | After |
|---|---|---|
| First owner, direct discovery (`slice-memory-caches.mjs`) | 398 MB, 2.18 M objects | 303 MB, 2.08 M objects (-95 MB) |
| Same, after `releaseInferenceMemoryV1` | 357 MB | 259 MB |
| First-owner probe (test, with deriver; baseline 51 MB) | about 400 MB | 295 MB, 1.53 M objects; 254 MB released |
| Memo observations, 38,944 rows | 41.7 MB as objects (1,072 B/row) | 2.4 MB hot (62 B/row); 26.1 MB cold (670 B/row) |
| Memo observations, 72,207 rows (8 owners) | 69.1 MB (957 B/row) | 2.8 MB hot (39 B/row); 34.5 MB cold (478 B/row) |
| Test fixture, 50,000 rows of 150 characters | 883 B/row | 55 B/row hot, 468 B/row cold |
| 8 owners, heap + external after owners | n/a (747 MB unsettled in round 1) | 570 MB settled, 2.6 M objects |
| Typed witness row left by a dropped graph | 560 B | 9 B |
| Machine-local memo per asked file | about 400 B | 0.5 B |

Extrapolation to 1 M memo rows: observations as objects about 0.9 GB, packed hot 40-60 MB, cold about 0.5 GB (the distinct rows are in the store either way).

## Tests
- `🪶️slice-memory` (`🔣️.json` + schema extended: `memoRows`, `witnessLoad`, `registry`, `machineLocalMemo`, `firstOwner`): 10 pass; the first-owner test spawns the probe (about 14 s, skipped without a registry above it).
- New: packed list builder/view (packed-rows, 8 pass), hold of a packed list in chunks equals the array (admission-memo, 16 pass), journal clean over a packed list (10 pass), forgotten paths over a packed list (6 pass), witness sharing per load (3 pass).
- Rerun, unchanged: closure-graph 9 + layered-witness 3, source-names 10, machine-local-dirs 3, registry-follow 5, owner-facts-pages, sibling-seed, owner-checkpoint, selected-exchange (26 + attempt 8), seal-under-churn, stale-facts, candidate, children farm (with `SEMIO_TEST_ARTIFACT_DIR` set).
- Failing, not related to the changed modules as far as read: machine-local-paths (1, `global` kind), inventory await vectors (3), repair-rounds (2), selected-exchange wiring/revision, body-edits, source-demand (4), pinned-publication, heavy-child (missing fixture), several "real authority ancestry /var" tests. No HEAD baseline could be run (shared worktree).
