# ⚡️ Report speed-2

## Verdict
- Colour-only day steps are now cheap (about 10× faster), close to or under 60 ms.
- Day steps that change leaf size or share are 2–4× faster, but **far above 60 / 150 ms**.
- First drawings are about 2× faster, but **far above 300 ms**.

## Before / after
Bun 1.4.2, 1:50, ms, one process at a time, **machine load 25–27** (all numbers inflated and noisy). Before = the sources as they stood right before installation (with engine-season-3's newest changes).

`scripts/render/steps.ts` (first state at progress 0.5, second at 0.75; transform + shapes + evaluate + depict; median of 3 runs, dormant: range of the runs that finished):

| case | first before → after | second before → after |
| --- | --- | --- |
| common-ash full-leaf (second = colour only) | 4783 → 2293 | 1237 → 241 |
| lombardy-poplar full-leaf (second changes size) | 4516 → 2727 | 2006 → 375 |
| common-ash dormant | 5266–10300 → 3629–13045 | 1181–3938 → 799–1284 |

`bench.ts common-ash fruit-ripe` (colour only, site path, four steps): before 927, 943, 1333, 1232 → after 58, 101, 92, 71 (31–48 ms measured at load 15 before the last merge).

Day-slider sweep (`sweep.ts`, site path, 16 states of the year per row; median / p90 of the states after the first; peak resident memory):

| plant, states | median before → after | p90 before → after | peak MB before → after |
| --- | --- | --- | --- |
| lavender-bush 0–15 | 441 → 175 | 1217 → 447 | 796 → 621 |
| lavender-bush 16–31 | 278 → 105 | 383 → 282 | 1286 → 564 |
| agave 0–15 | 959 → 185 | 2971 → 482 | 775 → 1074 |
| agave 16–31 | 687 → 474 | 731 → 478 | 485 → 417 |
| shrub-rose 0–15 | 408 → 195 | 1378 → 358 | 764 → 1079 |
| shrub-rose 16–31 | 725 → 173 | 903 → 267 | 1355 → 971 |
| japanese-maple 0–15 | 1415 → 928 | 3293 → 1183 | 1296 → 1238 |
| japanese-maple 16–31 | 1368 → 674 | 2750 → 2664 | 1708 → 642 |
| lombardy-poplar 0–15 | 643 → 313 | 1116 → 563 | 1506 → 731 |
| lombardy-poplar 16–31 | 721 → 236 | 1253 → 666 | 1242 → 560 |
| common-ash 0–15 | 636 → 768 | 1519 → 1206 | 870 → 778 |
| common-ash 16–31 | 1466 → 536 | 3079 → 1120 | 969 → 839 |

## What changed
- Evaluation reads only the asked view: a seasoned scale made all three views because `geometryOf` read them. `evaluate` now defers front, plan and kinematics.
- One object per form of a solid (`body`: size/girth form, then paint; `posed.geometryOf/repaintedFrom/replacedFrom`): meshes, measures, casts, unions, world meshes and depth are kept by geometry, so a recoloured solid costs nothing; a resized solid is not tessellated again.
- Depth-grid scene (`standing.sceneIn`) reused while geometry, thinness, freshness and twig flags are the same; extents per projection.
- Outline runs kept per shape while its rings and the rings that can hide or join it are the same (equal rings are one array); simplification once per ring.
- Unions of a body shape kept while it casts the same polygons; authored solids filed by bone, id and material instead of filtered per shape.
- New test scenario `paint-only` in `🧪️tests/🚀️season-performance` (+ fixture, python oracle).

## Proof
- SVG identity, season files and assets frozen for both sides, `light-solid` elevation and front at 1:50: 23 plants × (3 stages × 2 progresses + frost, snow, base) = 414 drawings identical (on the sources at the start of the work); after merging onto engine-season-3's newer drawing/standing: agave, japanese-maple, shrub-rose, saguaro-cactus, lombardy-poplar, common-ash (3 state groups each) identical.
- 120 further drawings identical (lavender, agave, saguaro, boxwood: aquarell rendition, plan, front line, thermal, forces).
- Adapters (subject side): season 26, body-shape 12, evaluation-state 11, season-performance 4, textless-depiction 7 pass on the installed sources; polygon-union 15, loft-shape 11, region-merge 4, visible-feature 6, print-suitability 9, representation-resolution 8, print-size 4, loft-depth 3 passed before the last merge. Python oracles and the repo test runner were not run (the `.py` only parses).
- `tsc` over the changed modules was NOT run: the capacity grant was not given within 25 minutes (host memory critical).

## Open
- Size-changing states: cost is unions of connected crowns, the depth grid with draw order (`Stack`) and outline removal, all of which really change. Reaching 60 ms needs chunked/progressive drawing or a raster or GPU path, not more caching. No cancellation inside one drawing.
- First drawing: tessellation, attachment search and season physics dominate; physics (`poses`, `rig`, `thermal`) is still computed eagerly in `seasonAsset`.
- Dormant ash: depiction (hidden-line removal, `geometry.near`) is the largest part.
- Memory peaks are mostly lower but not bounded by size: 32 states per plant and up to 12 size forms and 12 paints per solid are retained.
- **Pre-existing, not fixed:** `aquarell` renditions with a season fail at some stages with `BodyShapeError` ("names the solid … which the body … does not have"): lavender-bush new-growth, agave spring-growth, saguaro-cactus flower-buds. Identical before this work.
- engine-season-3 edits `✏️drawing` and `🔭️standing` in parallel: an edit made from a copy older than this install would drop these caches (look for `filed(`, `sceneIn` with `SCENES`).

## Tools
Working copies, preloads (`variant-*.ts`), `compare.ts`, `compare2.ts`, `bench.ts`, `sweep.ts` are in the session scratchpad `/private/tmp/claude-501/s/257783524748/scratchpad/speed2/` (not copied into the ticket: source copies exceed the path limit).
