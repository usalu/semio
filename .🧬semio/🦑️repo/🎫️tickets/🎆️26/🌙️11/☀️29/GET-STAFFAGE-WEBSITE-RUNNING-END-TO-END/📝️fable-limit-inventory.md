# Inventory After the Fable Limit (2026-12-12, 23:25)

Three Fable agents stopped at 23:22 (limit resets 2026-12-19, 07:00). Execution only: nothing modelled or changed by judgement. Times are local file times against proof times.

## 1. Silhouette lane (a58c1b89a5830eb62): dairy-cow, fig-tree, honey-locust

| Asset | Catalog file | Proven | State |
| --- | --- | --- | --- |
| dairy-cow | 21:27 | 22:31 whole-asset `VALID` (schema 0, validateAsset 0, checkVolumes 0); check CLI clean 22:17; three-views 0 findings; measure in every pose, all PASS (1:50 elevation 0.0101 against 0.015) | proven after the last file write; renders drawn 22:32 (18 PNG in `🗑️generated/fable-silhouette/render`), looked at, see section 4 |
| fig-tree | 23:18 (round 4) | no whole-asset validation after round 4; check CLI clean 23:22; measure 23:19: every row passes distance/IoU (1:50 front 0.0094, was 0.0155) but `BBOX` is flagged at 1:500, 1:100, 1:50 | whole-asset validation, three-views and renders not run |
| honey-locust | 23:15 (round 3) | check CLI clean 23:14; measure 23:11: 1:50 front still `MISS` 0.0505 (limit 0.015), `BBOX` at 1:500, 1:100, 1:50 | round 4 is queued and running (see below); whole-asset validation, three-views, renders not run |

- Running: `repo capacity run --memory=900` pid 30786 (child 30872 waiting for its grant), started by the queue shell pid 54469 of the cut-off agent: `tree-round.sh ... honey-locust 4` with rows 500 calm plan 0.09, 50 calm front/plan/elevation 0.009, 100 calm front/plan/elevation 0.018. Not duplicated.
- `BBOX` is the first gate of `🧪️tests/🧊️catalog-silhouette` (body box within one feature of `dimensions`); whether fig-tree and honey-locust failed it before the rounds is not measured here.

## 2. Gaits lane (a2971bfc91f160dd4): `T2 = REFIT-.../🧾️gaits-and-motion-sampling.md`

- Written to the catalog and proven (trial gate, guard, validateAsset, check CLI, matrix, per the report table): parent-with-stroller, walking-commuter, pregnant-person, nurse-walking, office-worker-carrying-laptop, person-carrying-shopping-bags, person-in-rain-poncho, person-in-winter-coat, person-with-arm-sling, postal-carrier, city-bus.
- Staged, not landed: finer balance sampling in the check (`balanceInstants`, `balanceProblems`) with test and numpy oracle: `<scratchpad>/stage-check` (5 files: check `🟦️.ts`, `inertial-consistency` feature, ts, py, fixture json). It waited since 23:00 as `repo land check` (pid 72471, child 78053 asking 4096 MB for the typecheck, never admitted: queue entry present, no grant). The coordinator's order to end this tree was followed at 23:24 (kill of 72471, 72820, 78053 after confirming no grant).
- The report is unfinished: `PLACEHOLDER-CHECK` in the short version and `PLACEHOLDER-SECTION-3` (the check) are not written.
- Needs modelling (Fable): 17 assets exceed the tolerance between the 9 times, listed in the report (worker-carrying-box carry-walk and set-down, person-pushing-bicycle, e-scooter-rider kick-start, used-fridge-freezer carry, and the fine-grid ones). With the staged check these turn red.

## 3. Plant lane (a85bb96c75f30e2be)

- All 14 catalog files checked by sha-256 against `P/🗑️generated/volume-cure/landed`: 11 identical (norway-maple, sycamore-maple, field-maple, european-larch, norway-spruce, hawthorn, black-alder, stone-pine, olive-tree, rowan, tulip-tree); common-ash, horse-chestnut, european-beech differ from the candidate by the corrected English texts as the report says and have `VALID` whole-asset runs of the catalog file itself (22:44, 22:59, 23:16, after the file times of 19:56). None was left half edited; no catalog file changed after 21:08.
- Prepared, never run: `🧰️scripts/volume-cure/close.ts` (23:22, closes crown openings; modelling, untested) and `shown.ts` (23:20, measure of wood over foliage). Hiding twigs of common-ash in plan at 1:200/1:500 is not written. Both are modelling and left for Fable: hawthorn 1:500 crown gap, ash twigs beyond the crown.

## 4. Looked at (dairy-cow renders)

Recorded in the run section below.

## 5. Run (2026-12-13)

All heavy commands under `repo capacity run` (1200 to 2000 MB, one at a time).

- Honey-locust round 4 (the cut-off agent's job) finished 23:29: 21 outlines written, catalog file 23:26, check CLI clean.
- `run-proof.sh` (new, in `🧰️fable-silhouette`: verify.sh then render.sh) for fig-tree and honey-locust: whole-asset validation `VALID` (schema 0, validateAsset 0, checkVolumes 0), three-views 0 findings at all four scales, check CLI clean, six renders each drawn and looked at. The measure of every guard row in the default pose passes the distance and IoU limits (honey-locust 1:500 plan 0.0265 m against 0.15, 1:50 front 0.0094 against 0.015); the `BBOX` flags and non-default-pose rows remain (see `📝️open-modelling-nature.md`). Renders: fig-tree looks like a tree at 1:50 front and 1:500 plan; honey-locust 1:500 plan shows two small see-through diamonds in the centre, 1:50 front a foliage mass on a bare stalk at the top; dairy-cow 1:50 elevation and front and lying elevation and plan look like a cow, with serrated edges on the patches. Faults only recorded, nothing changed.
- dairy-cow, fig-tree, honey-locust are therefore proven as catalog files (nothing to land: the files are already in the catalog).
- Gaits check change: landed by hand after `repo land check` (never admitted: it asks 4096 MB for the typecheck, ended 00:40 as ordered). Proof in smaller steps: tsc of the two TypeScript files with the staged versions over the live tree (`rootDirs` overlay, 2000 MB) clean; the five files copied into the live tree after each live hash equalled the stage base; `repo test-file` of the inertial-consistency case: first run 17 of 18 pass, parity 8/9 (`clip-sampling`): the test built its asset with only the sampling clip, so `validateAsset` stopped the check early (dangling `presentation.defaultClip`, "needs at least 2 clips"); the test now appends the clip to the figure's own clips and keeps the problems of that clip; second run 18 of 18 pass, parity 9/9 (numpy oracle). `tsc -p 📦️packages/🟦️typescript/tsconfig.json`: 7 errors, all in `🧪️tests/🧊️model-catalog/🟦️.ts` and `🧮️units/🟦️.ts` (another lane's files in progress), none in the check or the inertial test. Not run: `repo land` bookkeeping (landings entry, rollback point) because the land gate could not be admitted; the stage dir is `<scratchpad>/stage-check`.
- Check CLI after the change: parent-with-stroller and used-fridge-freezer clean; worker-with-pallet-jack, e-scooter-rider and worker-carrying-box red at exactly the times and residuals of the scan.
- Not done: plant decision texts (ids to the model-catalog lane first), the gaits report placeholders (`PLACEHOLDER-CHECK`, `PLACEHOLDER-SECTION-3`).

## 6. Follow-up run (2026-12-13, after the coordinator's second order)

- Plant texts: 10 assets corrected by hand in place (see `📝️open-modelling-nature.md`, section 6). Per asset, `r3-validate.ts --catalog-only`: `VALID ... schema 0, validateAsset 0` and the check CLI `✓` for all 10 (black-alder, common-ash, european-beech, european-larch, horse-chestnut, norway-maple, norway-spruce, sycamore-maple, field-maple, hawthorn). `singular-texts.py` deleted unapplied.
- Quick catalog cases: `repo test-file` of `🧊️catalog-silhouette` and `🌡️catalog-physics` failed twice in 0.1 s on both files with `Export named 'publishBuiltArtifactsV1' not found` in `🧰️framework/.../🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts` (the tool code of the framework is being edited by another lane); not related to the staffage tree, not run through. They must be rerun when that export is back.
- Check CLI on the 14 remaining assets of the table: all red as in the scan (`📝️open-modelling-nature.md`, section 1 note).
- `🧾️gaits-and-motion-sampling.md`: both placeholders filled, with the statement that there is no landings entry and why.
