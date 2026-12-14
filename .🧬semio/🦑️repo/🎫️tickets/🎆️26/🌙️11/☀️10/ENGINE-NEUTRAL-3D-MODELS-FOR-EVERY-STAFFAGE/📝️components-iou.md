# 📝️ Components 2D/3D IoU: panel-radiator, sectional-garage-door, spiral-stair (2026-12-12)

Lane `fable-components`. Scripts: `🧰️components-iou/`. Tool output was under `🗑️generated/components-iou/` and is deleted; the numbers below are copied from it.

## Finding: the three misses of `authoring-components.md` are stale

`authoring-components.md` (2026-11-12) reports elevation 0.468 (radiator), 0.320 (garage door) and 0.687 / 0.732 (stair) with the first draft measure (`volume-check.ts`: closed shapes only, `asset.volume`, gate 0.80). That tool no longer runs (`tessellateSolid` moved, the asset now holds `volumes` per scale). The three assets were reworked between 2026-11-20 and 2026-12-02 (git log of the three `🔣️.json`):

- `panel-radiator`: the 1:50 elevation is declared as section A-A (`sections.elevation`, plane 0), the convector gap is closed by the filled side cover `end-cap-far`, brackets, H-block, unions and pipe are closed filled shapes; 1:100 and 1:200 draw one filled body.
- `sectional-garage-door`: track band, track angle, hangers, ceiling feet, brace, end bar, brackets, bearing post and flag are closed filled shapes at every scale; the elevation is declared as section A-A.
- `spiral-stair`: balusters, newels and the helical handrail stay strokes, which is the right drawing of a 12 mm bar and a 42 mm tube; the guard (`🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette`) counts a stroke at the width of the member it draws, taken from the volume.

Measured today with the measure and the gate of the catalog silhouette guard (`measureAsset`, `GATE.iou` 0.92, Hausdorff at most two features, bounding box within one feature, `presentation.defaultPose`, every authored scale), nothing changed: **all three pass in every view at every scale**. No rule, threshold or test was touched.

## One drawing change: ceiling feet in the garage-door plan at 1:100 and 1:200

The 1:200 plan passed with no margin: IoU 0.92027 against 0.92. The overlay (`diag.ts`) showed the cause: the six ceiling feet of the hangers and the brace (55 x 80 mm angle feet, body solids `ceiling-foot-l/r`, `brace-foot-l/r` at every scale) were drawn in the 1:50 plan but missing in the 1:100 and 1:200 plans. Seen from above they are the topmost parts, so they belong in the plan.

`add-ceiling-feet.py` copies the six rectangles of the 1:50 plan (`ceiling-foot-left-a/b`, `brace-foot-left`, `ceiling-foot-right-a/b`, `brace-foot-right`) into both plans after `brace-right` as a text insertion (180 lines, every other byte unchanged, checked by comparing the parsed documents). On paper a foot is 0.55 x 0.8 mm at 1:100 and 0.275 x 0.4 mm at 1:200, above the 0.2 mm office-laser feature.

| plan, pose `closed` | IoU before | IoU after | Hausdorff before | after |
|---|---|---|---|---|
| 1:100 | 0.939 | 0.964 | 0.0262 m | 0.0150 m |
| 1:200 | 0.920 | 0.945 | 0.0571 m | 0.0571 m |

## Guard measure, default pose, after the change

IoU elevation / front / plan, largest Hausdorff distance of the three views against its bound (two features).

| asset | scale | IoU e / f / p | Hausdorff max / bound (m) | bbox (m) | result |
|---|---|---|---|---|---|
| panel-radiator (`rated`) | 1:50 | 1.000 / 0.999 / 0.989 | 0.0056 / 0.015 | 0.1365 x 0.7100 x 1.1025 | pass |
| | 1:100 | 0.977 / 0.996 / 0.990 | 0.0250 / 0.030 | 0.1365 x 0.7100 x 1.0965 | pass |
| | 1:200 | 0.980 / 0.999 / 0.977 | 0.0277 / 0.060 | 0.1365 x 0.7100 x 1.0965 | pass |
| | 1:500 | representation unavailable (below printable feature), no drawing to compare | | | |
| sectional-garage-door (`closed`) | 1:50 | 0.999 / 1.000 / 0.989 | 0.0094 / 0.015 | 2.675 x 2.850 x 2.500 | pass |
| | 1:100 | 0.997 / 0.991 / 0.964 | 0.0262 / 0.030 | same | pass |
| | 1:200 | 0.997 / 0.995 / 0.945 | 0.0571 / 0.060 | same | pass |
| | 1:500 | 0.995 / 0.987 / 0.948 | 0.1336 / 0.150 | same | pass |
| spiral-stair (`self-weight`) | 1:50 | 0.998 / 0.997 / 0.999 | 0.0109 / 0.015 | 1.9314 x 3.7359 x 1.6000 | pass |
| | 1:100 | 0.998 / 0.997 / 0.997 | 0.0191 / 0.030 | same | pass |
| | 1:200 | 0.996 / 0.998 / 0.995 | 0.0270 / 0.060 | same | pass |
| | 1:500 | 0.998 / 0.999 / 0.982 | 0.0752 / 0.150 | 1.9453 x 3.7442 x 1.6233 | pass |

## Checks per asset

| check | how | panel-radiator | sectional-garage-door | spiral-stair |
|---|---|---|---|---|
| catalog check CLI with `--volumes` | `check.sh` | ✓ | ✓ (before and after the change) | ✓ |
| three-views rules (`missingViews`, `sweep` over every pose and clip instant, `consistency`) at every authored scale | `three-views.ts` | 0 findings, 17 instants x 3 scales | 0 findings, 29 instants x 4 scales (before and after) | 0 findings, 22 instants x 4 scales |
| silhouette guard | `measure.ts` (same `measureAsset`, same gate constants as `🧪️tests/🧊️catalog-silhouette`) | pass | pass | pass |
| `🧪️tests/🧊️model-catalog` narrowed with `SEMIO_STAFFAGE_MODEL_ASSETS` through `repo test-file` | 6 executed, 6 passed, parity 3/3, 347.5 s, scales 50/100/200/500 each (before the change) | pass | pass; rerun after the change: see below | pass |

The catalog-wide suites `three-views` and `catalog-silhouette` (all 152 assets, hours) were not run; the per-asset scripts call the same functions with the same constants.

Model-catalog rerun for the garage door after the plan change: 6 executed, 6 passed, parity 3/3, 95.7 s.

## Renders looked at

All 66 drawings (three assets, every authored scale, elevation / front / plan, en and de, dark line, default pose) were exported with the export CLI (`render-all.sh`), rasterised and read as contact sheets (`sheets.sh`); the two changed plans were exported again in en and de (`render-after.sh`). Titles, view labels, section marks A-A, dimension chains and scale bars are present in both languages. The drawings read correctly: the radiator section shows panels, convector zigzag, grille, brackets and valve; the door section shows track, arc, hangers, brace and drum; the stair shows treads, column, balusters and the helical rail, the plan the tread fan with the walking line.

After the change the 1:100 and 1:200 plans show the feet as small tabs on the inner side of both tracks at the two hangers and the brace, as the 1:50 plan does; nothing else moved.

## Observations left as they are

- Garage door, poses that the guard does not gate for this asset (it draws no `body`-kind shape, so only the default pose is gated): at 1:100 and 1:200 the `open` front view reaches IoU 0.897 and 0.913, and `half-open` / `open` exceed the Hausdorff bound in some views (1:200 `half-open` front 0.21 m, `open` plan 0.15 m). Cause: with the leaf edge-on the compared area is tiny, so the deliberate print generalisations weigh in (track bar drawn 38 mm wide for the 0.2 mm minimum feature against the 30 mm rail, jamb brackets and bearing post not drawn in the front). 1:50 and 1:500 pass in every pose. Changing these would trade print suitability for a measure that is not a gate here.
- Garage door 1:200: the plan draws the `anchor-bracket` stroke, the 1:200 body list has no `anchor-bracket` solid (the 1:100 list has it). Small drawn-only area.
- Dimension labels: the radiator plan reads 1.09 m at 1:100 against 1.10 m at 1:50 and 1:200 (drawn extent 1.0965 m against 1.1025 m, inside one feature); the door front reads 2.84 m at 1:500.
- `authoring-components.md` and `volume-check.ts` are the state of 2026-11-12 and no longer describe the assets.

## Files

Changed asset: `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/sectional-garage-door/🔣️.json`.

Scripts in `🧰️components-iou/`: `measure.ts` (guard measure, `--poses` for every pose), `diag.ts` + `diag.sh` (overlay of volume and drawing), `shapes.ts` (evaluated shapes and solid extents of a view), `three-views.ts`, `check.sh`, `verify.sh` (guard, three-views and check CLI in one capacity request), `render.sh`, `render-all.sh`, `render-after.sh`, `png.ts`, `sheet.ts`, `sheets.sh`, `add-ceiling-feet.py`.

Commands (each under `repo capacity run --memory=1000 --`): `verify.sh panel-radiator sectional-garage-door spiral-stair`; `repo tools exec bun -- measure.ts --poses <slug>`; `render-all.sh`; `sheets.sh`; `SEMIO_STAFFAGE_MODEL_ASSETS=<ids> repo test-file -- 🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🟦️.ts`.
