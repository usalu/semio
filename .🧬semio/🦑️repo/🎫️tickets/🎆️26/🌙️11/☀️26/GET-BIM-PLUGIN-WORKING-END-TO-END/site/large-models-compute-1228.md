# 📐️ Large models: analysis, compute and memory

The drawing half (what the plan, section and sheet windows send) is with another agent, see `large-models-1228.md`.

## Method
`incremental-tests --test large_models -- --ignored --nocapture` in `~/.sbct/next`: the Family House copied n times 20 m apart, native, opt-level 1 (not a release build), machine under load. Times are single samples.

## Before and after (ms; "after" = first linear version, before the rooms rewrite)
| stage | x1 before | x1 after | x3 before | x3 after | x10 before | x10 after | x30 after | x76 after |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| energy envelope | 1137 | 499 | 12469 | 1634 | 135135 | 6133 | 18419 | 214 (invalid, rooms refused) |
| rooms | 1091 | 1055 | - | 3500 | 15866 | 11271 | 33944 | 422 (invalid, all refused) |
| 3D solids | 423 | 479 | - | 1344 | 6869 | 5804 | 14864 | 45003 |
| solids, kept MB | 15 | 15 | - | 44 | 147 | 147 | 442 | 1117 |
| clash sets | 151 | - | 435 | - | 1569 | 1412 | 4527 | 17871 |
| edit of one wall, everything | 2479 | - | 5993 | - | - | 6070 | 16143 | 25599 |
| edit of one wall, plan | 6 | - | 18 | - | 53 | 28 | 95 | 474 |

Office Building x1: rooms 167 then 79, energy 150 then 39, solids 17.

The rooms rewrite (below) is not measured yet.

## Causes
1. Energy envelope: one graph node per space, each listing every solid of its storey as parent (quadratic plan memory, about 500 MB at x76) and hashing the whole storey; floors and ceilings ran a boolean against every room of the neighbouring storey.
2. Plan walls, wall solids and quantities scanned all openings for every wall; plan hatches were clipped against every cut face.
3. Rooms: the three arc walls of the house were flattened to 1 micrometre (about 900 chords an arc) and each room grown by an offset boolean; one boolean over every wall of a storey, which at x76 exceeds its edge limit and silently answered "no faces".

## Changes (NEXT only)
- One envelope node per storey; openings index per host; bbox prefilters; hatch covers in a spatial grid.
- Rooms: walls cut out per group of touching walls; bounding walls read from the face outline; a refused boolean gives status `NotComputed` and the finding `space.not-computed` (English, German).
- Analysis refuses with `bim.analyse.memory` (English, German) above the refusal share of the granted memory.
- Shell intake: one refused surface no longer drops the others (6 bun tests pass).
- Laws: polygon cutting against the boolean; boolean limit reported; x10 and x30 copies have the rooms of x1; examples against one global boolean; cutting of the plan within its budget.

## Open
- Solids are not shared between equal shapes; all are held at once.
- The background analysis still computes views and sheets nobody shows.
- Rooms and envelope of a storey are single nodes: they are not sliced.
- No memory refusal at import time.
- Rooms of one storey are recomputed for every wall edit on it.

## Not verified
Rust tests of these changes (queued as `large7`), release timings, browser behaviour. The wasm component check passed.
