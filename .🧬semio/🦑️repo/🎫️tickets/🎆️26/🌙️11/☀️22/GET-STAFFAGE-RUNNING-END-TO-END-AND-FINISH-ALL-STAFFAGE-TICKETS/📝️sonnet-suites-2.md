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

## 5. Reds for the modelling lanes

None proven yet. `beach-volleyball-court` (model-catalog shard 4) reported `red` once, no message in the log: to be repeated alone (see the serial rerun).

## 6. Infrastructure observed

- Live-tree promotion failed once with "promotion module: single-flight exports missing" (`🏛️sealed/🚦️trampoline` expects `claimBackgroundPromotionV1` in `📤️promotion`, which then had no export; the exports are present again) and the run used the last sealed snapshot: results of that run discarded, rerun.
- 24 model-catalog shards and 7 silhouette shards failed with `ResourceLoanDeadlineExhausted`, `not-run` units (a resource fault, never a pass) or host exit 124: contention of this lane's three concurrent runs plus other agents. Rerun serially.
