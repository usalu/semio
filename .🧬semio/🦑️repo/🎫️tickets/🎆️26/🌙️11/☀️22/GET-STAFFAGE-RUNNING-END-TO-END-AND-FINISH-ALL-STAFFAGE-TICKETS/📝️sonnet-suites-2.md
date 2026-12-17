# 📝️ sonnet-suites-2 (2026-12-14)

Status: interim (serial rerun of the red shards in progress, `🗑️generated/sonnet-suites-2/serial/*.index`; scripts `🧰️sonnet-suites/run-group.sh`, `run-serial.sh`, `🧰️sonnet-suites-2/`).

## 1. Oracle registry

`S/🔮️oracles/🔣️.json` checked against every `@oracle-*`, `@capability-*`, `@no-oracle-*` tag of every `🥒️.feature` under S (library tests, `🌐️site`, `🎯️targets`): 135 oracles, 136 capabilities. Nothing missing: loft-shape, clip-keys, `numpy-staffage-moment-balance`, `vite-staffage-browser-externalized`, `rollup-staffage-deferred-payload`, dwg, dimension, lateral-spread, keyer and sway all resolve. `input-subject-raw` is a subject tag and `staffage-bounded-model-export` is covered by a `noOracleDecisions` row. No edit.

## 2. Results (quick unless stated)

| Folder | Result |
| --- | --- |
| ⚖️moment-balance | pass (8) |
| 🎭️style-scales / style-schema / style-volumes | pass (16 / 8 / 22) |
| 🎭️style-paint | pass (18) after removing 3 stale files |
| 🧊️catalog-silhouette | pass (10) after the two fixes below |
| 🧊️model-catalog | red once (plan fixture), fixed; rerun in the combined run `r2` |
| catalog-silhouette shards (long, they have no quick scenario: at quick they report not-exercised, which exits 1) | 15 of 22 pass; 1, 9, 15, 17, 20, 21, 22 stopped by "no progress for 10 min" (machine load, host exit 124) |
| model-catalog shards (long) | 55 of 79 pass; 24 not passed: see below |

## 3. Fixes (code or test infrastructure)

- `🎭️style-paint`: taxonomy breach "Unknown file inside a test case": removed stale reset copies `🧰️shapely-dots.py` (no reader), `📕️pdf-reference.py`, `📕️pdf-pattern.py` (successors live in `🧰️support/🐍️oracles/`, which the test imports). Copies in `🗑️generated/sonnet-suites-2/stale-style-paint/`.
- `🧊️catalog-silhouette`: removed stale `🐍️.py` (python adapter without `adapter()`) and `🔍️oracles/` (relocated to `🧰️support/`), same breach family. Copies in `🗑️generated/sonnet-suites-2/stale-catalog-silhouette/`.
- `body-listing`: the probe `🧰️sonnet-suites-2/body-drawers.ts` over the live catalog gives agave, bamboo-clump, beach-volleyball, courtyard-pool-house, date-palm, fig-tree, honey-locust, hosta-clump, olive-tree, slope-cantilever-house, volleyball, volleyball-net-system. Both houses still draw a body (consistent with `T/📝️fable-houses.md`: the lists stay). The three trees fig-tree, honey-locust, olive-tree draw one now (Fable tree lane): added to `everyPose` in `S/🧫️fixtures/🧊️catalog-silhouette/🔣️.json`, so the guard now also holds them to the gate in every pose. Test passes.
- `model-catalog` plan fixture `S/🧫️fixtures/🧊️model-catalog-plan/🔣️.json`: regenerated with `bun 🧮️units/🟦️.ts` (the test's own instruction): only `person-pushing-bicycle` differs, clip `push-walk` 568 frames to 59 (a modelling edit of the human lane).

## 4. Files restored from the lost-work cache (coordinator request: 7 files at the old sha)

Decision by consumers, every pair diffed; originals in `🗑️generated/sonnet-suites-2/before-restore/`. All eight restored to the newer (lost) version:

| File | Decision and reason |
| --- | --- |
| `export/🗜️zip/🟦️.ts` | newer: browser-safe, exports `zipRecord`/`zipEnding`, no Node import; the live `💾️file/🟦️.ts` imports exactly those two and the model-catalog test imports `writeZipFile` from `💾️file`. The old file would break both. |
| `export/📦️batch/🟦️.ts` | newer: imports `writeZipFile` from `🗜️zip/💾️file` (the old import no longer exists in the newer zip). |
| `export/🖊️dwg/…/📜️script.ts` | newer: uses `serves` and `Configuration`, both exported by the live `🔏️digest/🟦️.ts`. |
| `🌐️site/🧪️tests/🧳️deferred-payload/🟦️.ts` plus its `🥒️.feature` | newer: adds the scenarios `after-write` and `failure` using `STAFFAGE_SWAP_SUFFIX`/`STAFFAGE_UNFINISHED_MARK`, both exported by the live vite plugin. The newer feature (also in the cache) carries those scenarios; restored together, the test alone would add scenarios the feature does not state. |
| react `🧬️svg/🟦️.ts` | newer: selects every `[fill]` element; behaviourally equal to the old `fill^="url(#"` selector (a non-url fill has no entry in `renamed`), taken for consistency with its test. |
| react `svg-templates/🟦️.tsx` | newer: builds its scene on the shared `drawingScene()` fixture (exists in `🧰️support/🧰️.ts`). |
| `🧫️fixtures/🎭️style-paint/🔣️.json` | newer: the old copy has an extra `countTolerance`, which no test reads. |

Not decided by test: the react tests are not `test-file` cases; the combined rerun covers deferred-payload, zip-reopen, model-batch, dwg-format, style-paint (see end of report).

## 5. Reds for the modelling lanes (✗)

- ✗ `slope-cantilever-house` (Fable houses), unit red in model-catalog shard-38, reproduced alone (`unitFindings`, probe `🧰️sonnet-suites-2/unit-findings.ts`, `ASSETS=… bun`): six findings, all one cause, the body scene does not match `dimensions`. Rows: `bounds pose:self-weight 1:50, 1:100, 1:200, 1:500: body scene misses dimensions by -28.3 % / -12.1 % / -39.1 %`; `bounds slope-cantilever-house: default pose self-weight misses dimensions by -28.3 % / -12.1 % / -39.1 % (best pose self-weight, miss 4.89)`; `presentation pose self-weight misses the dimensions`. The check CLI on the asset is `✓`; the silhouette gates pass; the declared `dimensions` (width, height, depth) are larger than the posed body scene on every axis.
- ✗ `stacked-box-house` (Fable houses), same unit and same cause: `1:50 -28.9 % / -7.3 % / -30.3 %`, `1:100, 1:200, 1:500 -14.8 % / -7.3 % / -30.3 %`, default pose `-28.9 % / -7.3 % / -30.3 % (miss 3.78)`, `presentation pose self-weight misses the dimensions`. Check CLI `✓`.
- ✗ `fig-tree` (Fable trees): in shard-38 the unit `fig-tree` ran 10 minutes without output and the runner ended the case ("no progress for 10 min", host exit 124); once it reported `not-run`. The unit is too slow under load (or hangs); not diagnosed further.
- `beach-volleyball-court` reported `red` once in the earlier shard-4 run (no message kept). Shard 4 not yet green in a repeat run; see the table.

## 6. Infrastructure observed

- Live-tree promotion failed once ("promotion module: single-flight exports missing", trampoline ahead of `📤️promotion`); that run used the last sealed snapshot and was discarded. Another run died with `optionalModuleSpecifiersV1` not exported by `🔎️module-references` (framework in flux): rerun fine.
- Stale reset files came back at 06:06/06:07 on 2026-12-14: `🧊️catalog-silhouette/🐍️.py` and `🔍️oracles/`, and in `🎭️style-paint` `🧰️shapely-dots.py`, `📕️pdf-pattern.py`, `📕️pdf-reference.py` (taxonomy and contract breach, red until removed). Removed again each time (2 occurrences).
- Many long shards failed with `ResourceLoanDeadlineExhausted`, host exit 124 or `not-run` units: contention (three parallel lanes of mine plus other agents). `not-run` is a resource fault, never a pass. The last unit of shard 1, `vacuum-cleaner` (clip `run-and-park` of 22501 frames, 4.6 GB estimated peak), faults repeatedly (disk room after other lanes' reservations or code change during the run: not diagnosed, the ledger of that run was not written).
- `everyPose` of `🧫️fixtures/🧊️catalog-silhouette/🔣️.json` is co-maintained by the tree and people lanes; I added 14 plants/trees (cherry-laurel, common-ash, common-reed, hawthorn, horse-chestnut, italian-cypress, japanese-cherry, lombardy-poplar, norway-spruce, pampas-grass, privet-hedge, red-oak, shrub-rose, tulip-tree) so the list equals the probe (90 assets). It will need the same upkeep whenever an asset gains a `body` shape.

## 7. State at the end of this report

- model-catalog quick: pass. catalog-silhouette quick: pass (90-asset list). style-paint, moment-balance, style-*: pass.
- Long shards: serial rerun with `run-serial3.sh` still running when written; results in `🗑️generated/sonnet-suites-2/serial3/l.index` (exit 0 is pass). Not yet confirmed green: model-catalog shards 1 to 11, 13, 27, 28, 33 to 38 and silhouette shards 15, 21 (resource faults except as listed in section 5). All other shards passed in the earlier parallel pass but model-catalog shard membership was re-dealt (79 to 38 folders), so shards 12, 14 to 26, 29 to 32 passed in the new numbering in the serial pass of 2026-12-14.
