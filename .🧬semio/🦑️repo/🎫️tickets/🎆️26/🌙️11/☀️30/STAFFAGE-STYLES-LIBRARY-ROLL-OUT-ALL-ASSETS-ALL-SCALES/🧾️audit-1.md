# 🔍️ Audit 1: Staffage styles roll-out (read-only)

Scope: 375 assets, 5 styles (goofy, aquarell, manga, futuristic, retro), 79 queue chunks. Nothing in the catalog, registries or renditions was edited. Checks run: `rollout-status.py --validate`, `queue.py status`, `check-styles-all.ts`, `check-volumes.ts` (all styles, all scales).

## Totals per style

"Complete" = rendition has every scale the asset offers in 2D (authored `representations`) and in 3D (authored `volumes`). "Partial" = rendition file exists but misses an offered scale. "Missing" = no rendition file.

| Style | Complete | Partial | Missing | Chunks done / claimed / open |
|---|---:|---:|---:|---|
| goofy | 31 | 0 | 344 | 4 / 3 / 72 |
| aquarell | 22 | 0 | 353 | 3 / 3 / 73 |
| manga | 20 | 1 | 354 | 3 / 3 / 73 |
| futuristic | 25 | 2 | 348 | 4 / 3 / 72 |
| retro | 35 | 1 | 339 | 5 / 3 / 71 |

Partial assets: manga `domestic-cat` (volume 500 missing); futuristic `domestic-cat` (volume 500) and `kneeling-gardener` (volumes 200 and 500; its 2D is offered only at 50/100); retro `kneeling-gardener` (same as futuristic). Details in the done-chunk table below.

## Validator problems

`check-styles-all.ts`: 19 problems = 17 `manifest-styles-mismatch` + 2 style problems.

| Problem | Where | Detail |
|---|---|---|
| style-envelope volumes.500.body | goofy, `person-checking-watch` | body at rest 28.3 % vs 25.0 % allowed |
| style-envelope representations.500.geometry.elevation | futuristic, `person-checking-watch` | elevation 6.1 % vs 6.0 % allowed |

`check-volumes.ts`: 1 of 137 files has issues, the goofy `person-checking-watch` one above. Other files: 0 volume issues.

Manifest mismatches (17, counted separately): every entry where the manifest `styles` list differs from the rendition folders. Examples: `person-cooking`, `person-drinking-coffee`, `person-eating-standing`, `person-hanging-laundry`, `parent-with-child-on-shoulders`, `parent-with-stroller`, `person-in-rain-poncho` have retro files but declare no style; `elderly-with-cane`, `hiker-with-trekking-poles` have aquarell files that are not declared. No declared style lacks a file. Fix: re-run `T1/🧰️manifest-styles.py` (coordinator task, not done here).

## Claimed, not done

`done` marker absent, `claim.json` present. Per asset: rendition file present or not, and scales versus the asset's own offer.

| Style | Chunk | Asset | Rendition | Missing against asset offer |
|---|---|---|---|---|
| goofy | 04-humans | all 5 | complete | none; chunk could be marked done |
| goofy | 05-humans | parent-with-child-on-shoulders | no file | 2D 50/100/200/500, vol 50/100/200/500 |
| goofy | 06-humans | person-cooking, person-drinking-coffee, person-eating-standing, person-hanging-laundry | no file | 2D 50/100/200/500, vol 50/100/200/500 each |
| goofy | 06-humans | person-checking-watch | file | none for scales, but style problem at vol 500 (see above) |
| aquarell | 03-humans | jogger, leaning-person | no file | 2D 50/100/200/500, vol 50/100/200/500 each |
| aquarell | 03-humans | kneeling-gardener | no file | 2D 50/100, vol 50/100/200/500 |
| aquarell | 04-humans | mobility-scooter-user, painter-at-easel, parent-carrying-toddler | no file | 2D 50/100/200/500, vol 50/100/200/500 each |
| aquarell | 05-humans | parent-with-child-on-shoulders, parent-with-stroller, person-carrying-ladder | no file | 2D 50/100/200/500, vol 50/100/200/500 each |
| manga | 03-humans | leaning-person | no file | 2D 50/100/200/500, vol 50/100/200/500 |
| manga | 04-humans | nurse-walking, office-worker-carrying-laptop, painter-at-easel, parent-carrying-toddler | no file | 2D 50/100/200/500, vol 50/100/200/500 each |
| manga | 05-humans | parent-with-child-on-shoulders, parent-with-stroller, patient-with-iv-pole, person-carrying-ladder, person-carrying-shopping-bags | no file | 2D 50/100/200/500, vol 50/100/200/500 each |
| futuristic | 04-humans | painter-at-easel | no file | 2D 50/100/200/500, vol 50/100/200/500 |
| futuristic | 05-humans | parent-with-child-on-shoulders, parent-with-stroller, patient-with-iv-pole, person-carrying-ladder | no file | 2D 50/100/200/500, vol 50/100/200/500 each |
| futuristic | 06-humans | person-cooking, person-drinking-coffee, person-eating-standing, person-hanging-laundry | no file | 2D 50/100/200/500, vol 50/100/200/500 each |
| futuristic | 06-humans | person-checking-watch | file | none for scales, but style problem at 2D 500 (see above) |
| retro | 05-humans | person-carrying-ladder | no file | 2D 50/100/200/500, vol 50/100/200/500 |
| retro | 06-humans | all 5 | complete | none; chunk could be marked done |
| retro | 07-humans | person-in-winter-coat, person-on-crutches, person-pushing-bicycle, person-queuing | no file | 2D 50/100/200/500, vol 50/100/200/500 each |

Assets without a rendition file in claimed-not-done chunks: goofy 5, aquarell 9, manga 10, futuristic 9, retro 5. Every other asset in those chunks is complete.

## Done chunks with missing offered scales

| Style | Chunk | Asset | Missing |
|---|---|---|---|
| manga | 00-approval | domestic-cat | vol 500 (2D 50/100/200 is complete; 2D 500 is unavailable) |
| futuristic | 00-approval | domestic-cat | vol 500 |
| futuristic | 03-humans | kneeling-gardener | vol 200, 500 (2D 50/100 complete) |
| retro | 03-humans | kneeling-gardener | vol 200, 500 (2D 50/100 complete) |

All other done-chunk assets are complete.

## Anomalies

1. `rollout-status.py` totals are one short for aquarell (21 vs 22 renditions), futuristic (26 vs 27) and retro (35 vs 36). The validator and a direct file count agree on 22/27/36. Cause not diagnosed. Its `--validate` per-scale problem counts also do not reconcile with the full run (goofy 1:50 = 15, 1:200 = 16; the full run has only 2 non-manifest problems plus 17 manifest entries, and the per-scale filter output was not reproduced).
2. `check-styles-all` summary reports "styles 6" but there are 5 style ids; renditions 137 match the 5 styles (31+22+21+27+36).
3. Chunk `00-approval` declares scales 100/200/500 but its assets offer 50 as well. The renditions already include 50, so this is a queue-definition gap, not a rendition gap.
4. Chunks goofy 04-humans and retro 06-humans are complete but not marked done.
5. `person-checking-watch` is in chunk 06-humans and fails the envelope check in goofy (volume 500) and futuristic (representation 500). Both need fixing before those chunks can be marked done.
6. 17 manifest style declarations differ from the rendition folders (see Validator problems).
