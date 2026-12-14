# 📝️ Lane fable-stacked: stacked-box-house HG-4 (angled section planes) and HG-5 (1:500 tiny windows)

Lane taken over on 2026-12-12 after the first agent was cut off during its final proof. The first agent had finished the edits; this pass re-verified everything from the files on disk, published, rendered and wrote this report. House ticket (H): `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY`. Staffage (S): `🎓️teaching/🏛️architecture/🧍️staffage`.

## What changed

**HG-4, schema first.** `ViewSection` carries an optional `angleDeg` in (-90, 90): a vertical section (`viewpoint` `elevation` or `front`) is turned about the world vertical axis, counter-clockwise on plan; `plane` stays the signed distance of the cut plane from that axis. The three standard views keep cuts along the axes (`StandardViewSection`, no `angleDeg`). Files: `S/🧬️schema/🔣️.json`, `S/🧬️schema/🟦️.ts`.

**HG-4, modules.**
- `S/🔨️modules/🎨️depiction/🔭️views/🟦️.ts`: `SectionFrame`, `sectionFrame`, `turnAboutVertical` (a turned side section of θ is the front elevation of the asset turned by 90° − θ).
- `S/🔨️modules/🎨️depiction/🏛️drawing/🟦️.ts`: a turned section is drawn in its turned view (the twin of the drawing stands on a frame bone that turns the rig).
- `S/🔨️modules/🎨️depiction/✂️section/🟦️.ts`: `sectionMarker(…, angleDeg)`, `chordIn`, `nearMarker`, `drawSectionMarker`: the plan carries the cut line along the turned cut across its extent, arrows in the turned viewing direction, letters beyond the ends.
- `S/🔨️modules/🎨️depiction/🟦️.ts`: hosted markers pass the angle.
- `S/🔨️modules/🎨️depiction/🏛️drawing/📏️agreement/🟦️.ts`: rule `volumes-drawing-cut` measures a turned section in its turned view.
- `S/🔨️modules/🗂️catalog/🏠️house/🟦️.ts`: finding `drawing-section-angle` (angle on a plan section or outside (-90, 90)), `planeRange` for the plane-outside-body and the cantilever rule of a turned plane.
- `S/🎯️targets/⚛️react/🔨️modules/🏠️overview/🟦️.tsx`, `S/🌐️site/🧪️tests/🧳️deferred-payload/🟦️.ts`: follow the type.

**HG-4, tests (language-agnostic, with oracle).** `S/🧪️tests/🏠️house-drawings/🥒️.feature` with fixture `S/🧫️fixtures/🏠️house-drawings/🔣️.json` (`turned`: a U-shaped volume, section T-T turned by 15° at 3 m) has three new scenarios, each run by the TypeScript adapter (`🟦️.ts`) and by the shapely oracle (`🐍️.py`, tag `@oracle-shapely-staffage-house-drawings`): `turned-cut` (cut rectangles and area 9.532 m² equal the shapely intersection of the turned line with the footprint), `turned-marker` (line, thick ends, arrow tips and letters equal the shapely chord across the plan), `turned-cut-rule` (distance of a drawn cut in paper millimetres; only the 0.2 m shift and the unturned cut are findings). `S/🧪️tests/🏠️house-building/🥒️.feature` and `S/🧫️fixtures/🏠️house-building/🔣️.json` cover `drawing-section-angle`; `S/🧪️tests/🏠️house-drawing-set/🐍️.py` (numpy oracle) turns the cantilever ranges with the plane.

**HG-4, house.** `H/assets/stacked-box-house/author-stacked-box-house.py`: section A-A is `{ viewpoint: elevation, plane: 1.0695, angleDeg: 15 }` at 1:50, 1:100, 1:200 and 1:500, along the centre line of the middle box. Bridge walls, loggia and east cantilever are cut square and in true length. The plans and the roof plan carry the marker A-A along the turned line at 1:50, 1:100 and 1:200. At 1:500 the plans carry no section markers: the depiction draws markers at 1:200 and larger only (rule unchanged), so the 1:500 markers asked for in the task are not there.

**HG-5.** The 1:500 body splits both bridge walls at the ten windows 0.50 × 0.50 m and carries one glass solid each (`middle-s-opening-3…7-glass`, `middle-n-opening-0…4-glass`); they show as squares in the four 1:500 elevations and in section A-A. `tinyPanes` is 10 at all four scales (`🗑️generated/facts.json`).

**Other houses.** No other catalog house carries `angleDeg`; their documents were not touched. Their sections are covered by the unchanged scenarios of `🏠️house-drawings`, `✂️section-views` and `🏠️house-drawing-set` (results below).

## Evidence (this pass, 2026-12-12 evening)

The author script reproduces the candidate byte for byte (run in a scratch copy): sha1 `4f7b84bdedfecbb7a30a3a87e47a25c7bb786345`.

Full proof, `repo capacity run --memory=2000 -- bun r3-validate.ts --file H/assets/stacked-box-house/🔣️.json --volumes` (17:51 to 18:09, peak about 1.9 GB resident):

```
VALID file/stacked-box-house (file as it is): schema 0, validateAsset 0, checkVolumes 0
```

Check CLI, `repo capacity run --memory=2000 -- bun S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts --file …`:

```
✓ stacked-box-house (1/1)
  1:500 authored, suitable under office-laser: min stroke 0.100 mm, min gap – mm, min feature 0.300 mm
  1:200 authored, suitable under office-laser: min stroke 0.100 mm, min gap – mm, min feature 0.270 mm
  1:100 authored, suitable under office-laser: min stroke 0.130 mm, min gap – mm, min feature 0.280 mm
  1:50 authored, suitable under office-laser: min stroke 0.130 mm, min gap – mm, min feature 0.383 mm
```

All 44 drawings suitable (smallest feature 0.213 mm).

Publish, `repo capacity run --memory=1500 -- bun H/publish.ts stacked-box-house` (18:56):

```
published stacked-box-house: …/🧍️staffage/🗂️catalog/🏠️houses/stacked-box-house/🔣️.json
manifest row replaced; collection single-family-houses has 8 assets; powerW 4150
```

Catalog file and candidate are identical (sha1 `4f7b84bd…`).

Renders (`T/🧰️fable-stacked/render.sh`, 16 grids of four drawings, en and de, 1:50, 1:100, 1:200, 1:500, in `H/assets/stacked-box-house/🗑️generated`). Read in this pass: 1:50 sections and elevations (en), 1:50 plans (de), 1:100 plans (en), 1:100 sections and elevations (de), 1:200 sections and elevations (en), 1:200 plans (de), 1:500 sections and elevations (en), 1:500 plans (de). Seen: A-A cuts the middle box square at every scale, the stair and the bridge walls are no longer sheared; the marker A-A runs at 15° through the middle box in the ground, middle, top floor and roof plans at 1:50 to 1:200 with its letters clear of the drawing; at 1:500 the five tiny windows per side show in the south and north elevations and in A-A; German and English lettering stand clear.

Tests: see "Tests" below.

## Tests

`repo --language=en test-file -- S/🧪️tests/{🏠️house-drawings,🏠️house-building,🏠️house-drawing-set,✂️section-views,🧬️schema-twin,🧬️schema-conformance}/🥒️.feature` (20:13 to 20:20, after both publications and after the removal of the cantilever exemption; every scenario runs in TypeScript and in the Python oracle, `parity` counts the scenarios on which both agree):

```
[test] level=quick cases=1 executed=18 passed=18 failed=0 errored=0 parity=9/9     🏠️house-drawings (shapely; turned-cut, turned-marker, turned-cut-rule among them)
[test] level=quick cases=1 executed=10 passed=10 failed=0 errored=0 parity=5/5     🏠️house-building
[test] level=quick cases=1 executed=8 passed=8 failed=0 errored=0 parity=4/4       🏠️house-drawing-set (numpy; cantilever rule, all eight houses pass)
[test] level=quick cases=1 executed=24 passed=24 failed=0 errored=0 parity=12/12   ✂️section-views
[test] level=quick cases=1 executed=6 passed=6 failed=0 errored=0 parity=3/3       🧬️schema-twin
[test] level=quick cases=1 executed=12 passed=12 failed=0 errored=0 parity=6/6     🧬️schema-conformance
test-file: 6 passed, 0 failed, 0 SKIPPED (not passed), 0 not run, 275.5 s
The 339 files this command used are unchanged on the live tree: the result holds for it.
```

The fleet had no idle machine (`--remote-only`: `no-idle-machine`), so the run was local under the gate of `repo test-file`.

Typecheck: **not run, with the coordinator.** `repo typecheck --no-importers` asks the gate for 4096 MB and did not start in 24 minutes; it was cancelled on the coordinator's request (it would have stalled the other lanes), and the coordinator runs one typecheck for the whole library. Source files of this lane to cover: `S/🧬️schema/🟦️.ts`, `S/🔨️modules/🎨️depiction/🟦️.ts`, `S/🔨️modules/🎨️depiction/🔭️views/🟦️.ts`, `S/🔨️modules/🎨️depiction/✂️section/🟦️.ts`, `S/🔨️modules/🎨️depiction/🏛️drawing/🟦️.ts`, `S/🔨️modules/🎨️depiction/🏛️drawing/📏️agreement/🟦️.ts`, `S/🔨️modules/🗂️catalog/🏠️house/🟦️.ts`, `S/🎯️targets/⚛️react/🔨️modules/🏠️overview/🟦️.tsx`, `S/🌐️site/🧪️tests/🧳️deferred-payload/🟦️.ts`, `S/🧪️tests/🏠️house-drawings/🟦️.ts`. The React and site test suites were not run in this pass either.

## Files changed by the lane

- Schema: `S/🧬️schema/🔣️.json`, `S/🧬️schema/🟦️.ts`.
- Modules and targets: the ten TypeScript files listed under the typecheck above (the test adapter among them).
- Tests and fixtures: `S/🧪️tests/🏠️house-drawings/🥒️.feature`, `🐍️.py`; `S/🧪️tests/🏠️house-building/🥒️.feature`; `S/🧪️tests/🏠️house-drawing-set/🐍️.py`; `S/🧫️fixtures/🏠️house-drawings/🔣️.json`, `S/🧫️fixtures/🏠️house-building/🔣️.json`.
- House: `H/assets/stacked-box-house/author-stacked-box-house.py`, `🔣️.json` (candidate); `S/🗂️catalog/🏠️houses/stacked-box-house/🔣️.json` and the row of the house in `S/🗂️catalog/🔣️.json` (publish).
- Notes: `H/requests.md` (HG-4, HG-5 status), `H/reports/stacked-box-house.md`.
- `T/🧰️fable-stacked/` (`cut-probe.ts`, `schema-probe.ts`, `subject-probe.ts`, `render.sh`), this report.

## Left

- 1:500 plans without section markers (depiction rule, see above). Drawing them would need a decision to change the marker scale limit of the depiction.
- HG-5 for slope-cantilever-house and courtyard-pool-house belongs to other lanes.
