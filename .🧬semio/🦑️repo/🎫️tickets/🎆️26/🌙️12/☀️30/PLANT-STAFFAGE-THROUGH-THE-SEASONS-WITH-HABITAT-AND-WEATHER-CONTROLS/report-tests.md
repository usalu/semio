# 🧪️ Report `tests`: official runs, parity fix, schemas, types, habitat check

`S` = `🎓️teaching/🏛️architecture/🧍️staffage`.

## The two phenology parity failures
Neither side had a wrong value: `🐍️.py` registered **no oracle** for `calendar` and `suitability` (the diff showed `oracle: null`), so the runner counted one difference each.
- `🧪️tests/🌸️phenology/🐍️.py`: real oracles for both (scipy periodic cubic spline and PCHIP weather, own numpy run of the calendar and of the envelope rules, shapely native regions). The verdict oracle reproduced all 7 authored vectors.
- The `calendar` projection now carries stage days for both hemispheres, the tropics and the waiting calendars (before: one stage id); `expected.calendar` added to the fixture; scipy oracle row in `🔮️oracles/🔣️.json`; feature text updated.
- A later official run failed `calendar` on its 2 ms budget, measured in wall time on a swapping machine (the next two scenarios then errored). The 2 ms stay; they are now processor time (`process.cpuUsage`, as `🚀️season-performance` does).

## Suites

| suite | result | date (CET) | how run |
|---|---|---|---|
| 🌸️phenology | **pass** 12/12, parity 6/6 | 30.12. 11:30 | `repo test-file` |
| 🌦️daily-climate | **pass** 14/14, parity 7/7 | 30.12. 11:18 | `repo test-file` |
| 🍂️season | official **not run** (one attempt ended without any test result, "fault", exit 3; the retry never got memory). Subject 28/28 and python oracle pass | 30.12. | `repo test-file`; `scripts/engine-climate/run-adapters.mjs` and the oracle file directly (no parity comparison) |
| 🌱️habitat-places, 🗺️world, 🔺️polygon-union, 🧊️body-shape, 🧮️evaluation-state, 📏️print-suitability, 🚀️season-performance | pass (from the task, not repeated) | earlier | `repo test-file` |
| 🌱️house-phenology, 🤐️textless-depiction, all 🧊️axonometric-*, 🦥️axonometric-lazy, 🧊️depth-order, 🖊️line-hierarchy, 🙈️visible-feature, 🔗️region-merge, 📕️pdf-reopen, 📑️multiview-sheet, 🎭️cast-export, 🧊️model-exports, 🖊️dwg-reopen, 🚀️export-performance, 🎭️style-*, ✅️asset-validation, 🧬️schema-*, 🏷️tag-titles, 🎯️bounded-catalog-load, 📏️print-size | **not run** | | capacity queue, see below |
| season CLI flags, export file names | **not run** | | no official suite found or reached |

Why not run: one run waited 22–28 min for 512–768 MB, then up to 20 min more on the lease `native-fixed-image:.cache/b/o` behind a `workspace:components` run of another agent (Codex, 4 h old, not touched). Blocker `g1-m03-621`. My queue is stopped, nothing of mine is left running.
Queue script for a later run: `scripts/tests/run.sh <log-dir> <case-folder>…`.
No failure traced to an unfinished step of `engine-season-3` or `speed-3`, so no line in `engine-findings.md`.

## Schemas and catalog
- `scripts/tests/schema.py` (python jsonschema) and `schema.mjs` (ajv): 67 habitat, 67 season, climate and world file: 0 invalid, both.
- japanese-cherry, saucer-magnolia, crab-apple: `validateAsset` 0 issues (`scripts/tests/assets.ts`). The **full catalog check CLI (renditions, evaluation, depiction) was not run**.
- Manifest (`scripts/tests/manifest.ts`, the catalog's `validateManifest` over 465 lean assets): titles all match; **4 issues, none a plant**: `representations` of pigeon, red-fox, red-squirrel (🐕️animals) and used-viola (🪑️objects) say `unavailable` where the asset (changed 29.12. 15:29) says `authored`. Owner: whoever authored those scales; not touched.

## Habitat check
`node 🔨️modules/🌸️phenology/🩺️check/🟦️.ts --quiet`: **67 pass, 0 fail**.

## Types
`repo typecheck` of the library and its importers was **not run** (6.8 GB request on a swapping machine). `scripts/tests/typecheck.mjs` (TypeScript API rooted at the keyer, model-catalog and phenology tests) reported the 11 known errors plus one artefact of the rooted run (`gltf-validator` typing not listed as a root).
Fixed all 11; the **re-check never got memory**, the two modules only import cleanly in node:
- `⚖️moment/🎹️keyer`: `StructuralResult` imported from `🔗️contracts` (6 errors with the implicit `any`s), readonly `key.bones` through one `bonesOf` helper (3), dropped the printout of the non-existent `overhangM` (1).
- `💰️budget`: `budgetIssues` takes a `ModelBudget` of numbers, so a test can tighten it (model-catalog, 1).

The React target and other importers were not checked here (report-ui-2: React 0 errors).

## Stale processes
Ended the two stale `repo typecheck` trees of this session (28 min and 2 h 54 min old, both children of this session's `repo mcp`); nothing else touched.

# tests-2 (30.12., official `repo test-file`)

`S` = `🎓️teaching/🏛️architecture/🧍️staffage`.

| suite | result |
|---|---|
| 🌊️flow-obstacles | **pass** 18/18, parity 9/9 |
| 🎭️style-schema | **pass** 10/10, parity 5/5 |
| 🍂️season | **fails**, on `styles` only (lavender-bush): 49 passed, 1 failed, 12 errored, parity 18/31 |
| 🌱️house-phenology | **fails**: 2 passed (subject), 2 errored (oracle), parity 0/2 |

## 🌊️flow-obstacles
- `🧪️tests/🌊️flow-obstacles/🧱️mesh.ts` was a second copy of `🧱️mesh/🟦️.ts` (only the relative paths differed), referenced by nothing. Removed; docstring paths in `🧱️mesh/🟦️.ts` corrected.
- Then `figure-no-run-through` failed: the figure mesh in the fixture was older than the deviation tessellation of speed-4 (4020 → 6596 triangles). `expected.figure` regenerated by the trimesh oracle (`🐍️.py --write --mesh`); all figure checks pass on it.

## 🎭️style-schema
`complete-matrix` compares the manifest too. `🗂️catalog/🔣️.json` said `unavailable` for 5 authored cells: pigeon 500, red-fox 500, red-squirrel 200 and 500, used-viola 500. Set to `authored`.

## 🍂️season
- The oracle was registered for every scenario. The 1-difference rows are a cascade: the first failed subject closes the process admission, every later subject errors and counts one difference.
- `stages` failed first: lavender-bush was redrawn (12:10) after the fixture (11:43). `expected.stages` regenerated by the oracle (only that key changed); passes now.
- `styles` fails only on lavender-bush: `asset "lavender-bush" has no suitable representation at 1:100` (goofy and following). Its pens at 1:50 and 1:100 are 0.1/0.06/0.05 mm, below the 0.1 mm minimum (report-speed-4). Catalog drawing not edited.
- The 12 scenarios after `styles` have no official result. `scripts/engine-climate/run-adapters.mjs` on the subject: 30 of 31 pass, `styles` alone fails; the oracle reproduces the fixture. That is not a parity run.
- Weak oracles: `kept`, `mixed` and `outlived` return a constant empty list (an invariant, not a computation of their own).

## 🌱️house-phenology (not ours, not edited)
`🧪️tests/🌱️house-phenology/🐍️.py`: `def shifts():` and `def states():` take no argument, the host calls `handler(context)` → `TypeError`. Fix for the owner: `def shifts(ctx):`, `def states(ctx):`. Called directly, both oracles equal the subject's projections (0 differences). The subject does not fail.

## Oracle tags
Every `@oracle-<id>` of all features under `S/🧪️tests` has a registry row (`@oracle-input-subject-raw` is a separate tag, not an oracle id). The guard already exists: `🧪️test/📃️case-contract` breach `unknown-oracle`. None added.

## Note
Loading a test's `🐍️.py` by hand writes `__pycache__` into the case folder, and the suite then does not run (`testing/taxonomy`). Use `sys.dont_write_bytecode` or `python -B`.

# tests-3 (30.12., until 20:52 CET, not finished)

`S` = `🎓️teaching/🏛️architecture/🧍️staffage`.

## 📕️pdf-reopen (cause found and fixed, official pass still open)
Cause: `writePdf` reads `metadata.queryTitle`; the hand-written scene `🧫️fixtures/📕️pdf-reopen/🔣️.json` did not have it (`text.en` of undefined). The first error closed the process admission, so all five scenarios failed.
Fix: `queryTitle` added to the fixture; the oracle now reads it from the fixture and requires it in the PDF subject. Checked directly (subject writes, pikepdf reads title and subject); the one official rerun was not run (capacity).

## Suites

| suite | result |
|---|---|
| 📑️multiview-sheet | **pass** 44/44 (queue `tests7`) |
| 📐️dxf-reopen | **pass** 10/10 (queue `tests7`) |
| 📕️pdf-reopen | fixed, **no official result yet** |
| 🖊️dwg-reopen, 🗜️zip-reopen | **not run** (capacity) |
| 🖊️line-hierarchy | running |
| 🤐️textless-depiction, 🪪️scoped-ids, 📐️paper-dimensions, 📐️dimension-clearance, 🧊️axonometric-exports, 🚀️season-performance | queued |
| final rerun 🌸️phenology, 🌦️daily-climate, 🌱️habitat-places, 🎭️style-schema, ✅️asset-validation, 🔤️caption-fit | queued, **no result yet** |

## Still running, detached
In the session scratchpad `/private/tmp/claude-501/s/257783524748/scratchpad`: `tests7.sh` (log `tests7.log`), then `tests8.sh` (pdf-reopen and the six final suites, retries on capacity; log `tests8.log`, details `test8-<suite>.log`), then `tests9.sh` (repeats the `tests7` suites skipped for capacity). Nobody reads these results unless someone opens the logs.

# tests-4 (31.12.)

`S` = `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests`. All stray files were stale copies of files already in `S/🧰️support` (nothing newer in them, no importer): removed, no import changed.

| suite | removed | official result |
|---|---|---|
| 📏️print-size | `🧰️d3-format.d.ts` | **pass** 8/8, parity 4/4 |
| 🌊️flow-exports | `🧱️expect.ts` | **pass** 14/14, parity 7/7 |
| 🔭️multiview-coverage | `🗃️cells.ts`, `🧰️.ts`, `📊️matrix.ts`, `⚓️landmarks.ts`, `🔎️scan.ts`, `🪞️derived.ts`, `🖨️proofs.ts` | **pass** 84/84, parity 42/42 |
| 🧊️three-views | `🧰️.ts` (shards import `🟦️.ts`, not it) | **pass** 12/12, parity 6/6; shards not rerun |
| 🖊️dwg-format | — | **pass** 12/12, parity 6/6 |
| 🖊️dwg-reopen | — | **pass** 20/20, parity 10/10 |
| 👥️house-staffage | not touched: stray `🔣️.json` (other worker) | not run |

No other stray file in any case folder. Run logs (session scratchpad): `t4-<suite>.log`.

Type check of the four case files next to the removals: **no result** (waiting for 3192 MB in the capacity queue since 31.12. 03:34, left queued; log `t4-typecheck.log`).
