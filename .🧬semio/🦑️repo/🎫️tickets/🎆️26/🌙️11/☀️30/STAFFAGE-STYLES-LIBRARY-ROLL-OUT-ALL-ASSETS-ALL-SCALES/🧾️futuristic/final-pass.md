# Futuristic final pass

The catalog contains 382 Futuristic renditions. All 81 queue groups have a done marker and a retained group review. Drawing eligibility accounts for 1,444 drawings across the four catalog scales. Every asset carries four volumes, for 1,528 total.

| Category | Assets | Eligible drawings | Volumes |
|---|---:|---:|---:|
| Humans | 77 | 306 | 308 |
| Vegetation | 67 | 263 | 268 |
| Animals | 14 | 47 | 56 |
| Furniture | 39 | 153 | 156 |
| Objects | 63 | 239 | 252 |
| Vehicles | 9 | 34 | 36 |
| Appliances | 39 | 125 | 156 |
| Components | 58 | 221 | 232 |
| Machinery | 16 | 56 | 64 |
| **Total** | **382** | **1,444** | **1,528** |

## Validation

The whole-style semantic checker validated 382 renditions, 1,444 drawing scales and 382 manifest rows, with zero problems. The dedicated Ajv and completeness check validated all 382 rendition documents, checked each drawing and volume against the corresponding asset’s scale eligibility, and verified the paper pens and model outline for all 77 human assets. Both processes exited successfully. The retained checks are [the semantic checker](../🧰️check-styles-all.ts) with `--style futuristic` and [the Futuristic catalog check](../🧰️futuristic/final-catalog-check.ts).

## Native and visual review

The numbered reports in this folder cover groups 00–80. Groups 68–80 added 56 assets and 224 native scale proofs, including volume-only outputs. Proofs used the default pose at 1:50, 1:200 and 1:500, and sampled the default clip at 0.35 seconds at 1:100. The review included elevation, front, plan and opposing solid views where the drawing was eligible. Each group’s report records its measured deviations and observed appearance.

The spiral stair’s tread profiles, wheel loader’s tipped scoop and beach court’s raised sand rim were corrected and rerendered. Both volleyball players use a 0.04 mm body pen and outline, with 0.03 mm details at 1:500. Native light and dark stage checks confirmed a 0.020 m shell offset. Expanded plans distinguish the beach boundary tapes from the indoor court's centre and attack lines. [Spiral stair](69-components.md) · [Loader](78-machinery.md) · [Volleyball players](79-humans.md) · [Court equipment](80-objects.md)

Prior figure, watch and volume-only fixes are documented in the [figure review](final-pass-figures.md) and [watch and volume review](volume-only-and-watch.md). Author inputs and their review scripts remain in the ticket. Temporary outputs from the final groups were removed after visual inspection.
