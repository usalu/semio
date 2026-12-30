# 🌳️ Report m04: birch, alder, Lombardy poplar, weeping willow

Scripts: `scripts/<asset>.ts` (one per plant, each writes the catalog file), helpers in `scripts/m04/`: `scaffold.ts` (branches on a through-going stem), `tube.ts` (true axes of baked polyhedra, centre lines of curtains, re-attaching grown twigs), `swatch.ts` (five palettes), `view.ts` / `view.sh` (stage sketch in a second, no queue), `sheet.sh`, `check.sh`, `queue.sh`.

Sources: Wikipedia and NC State Extension pages of the four species, The Morton Arboretum (golden weeping willow), NaturaDB (Pyramiden-Pappel); URLs in the `@see` lines of each script and in the `references` of the habitat files. No source disagreed on what is drawn.

## black-alder
- Parts: `twigs` (own scaffold: a branch about every 36 cm on the stem between the 13 limbs, level below, ascending above; alternate twigs in three rows grown into the leaf masses), `buds` (stalked, violet, 1:50 only), `catkins` (groups of four at shoot ends; drawn at flowering size, 0.6 in winter), `cones` (this year's: green, brown, black), `old-cones` (constant, black), `leaf-tufts` (notched round blade), `litter`, `snow`.
- Decisions: leaves fall green to blackish olive, no autumn stage colour; female catkins (5 mm) left out at all scales; this year's cones fade out over leaf-out so that the new green ones can appear at the same places (the count of black cones thins in spring, a simplification).
- Tissue: `sun-leaves` only; `alder-leaf-shade` has no solid in the asset (a tissue for it fails the check).
- Poses kept: summer-calm, fresh-breeze, gale; summer-flood and early-wet-snow are season loads. `summary` rewritten without seasons.

## weeping-willow
- Parts: `whips` (a bough through each of the 24 leaf arches from the nearest limb, and two to three golden whips inside every hanging curtain from wood to the curtain's end: 372 at 1:50), `sprigs` (lanceolate leaves strung down every second whip, one repeated sheet a whip), `catkins` (same, on three whips in ten), `litter`, `snow`.
- Tissues: `curtains` (all leaf solids), `switches` (the asset's eight whips, recoloured golden yellow all year).
- Decisions: curtains are never scaled (a shrunken curtain would hang in the air), they come and go by share; leaf-out is carried by the sprigs. Order of the calendar kept: leaf-out before flowering. No frost body.

## multi-stem-birch
- The asset is baked polyhedra; `tube.ts` recovers the ring axes (stems 10 cm radius, branches 2 cm), so the kit grows from real wood.
- Parts: `twigs` (arching shoots that end hanging, with up to three plumb side shoots), `catkins` (three at a shoot end, closed in winter, yellow at flowering, next year's green from autumn), `fruit-catkins`, `leaf-tufts` (toothed triangular blade), `litter`, `snow`.
- Tissues: `leaves`; `strands` (107 thread polyhedra that hang inside the leaf sprays: hidden, the grown shoots replace them); `thin-branches` (`branch-`, `tip-`, `leader-`: recoloured purple-brown, only wood thicker than a few centimetres is white).
- Pose `ice` left out (season load).

## lombardy-poplar
- Parts: `twigs` (steep ochre shoots grown from the baked limbs, side shoots at 22 degrees), `catkins` (crimson, hanging, at the most exposed shoot ends, that is the upper column; male clone, no fruit part), `leaf-tufts` (diamond blade), `litter`, `snow` (only where a limb is flatter than 62 degrees).
- Tissues: `leaves`; `thin-twigs` (all `…-t<n>` solids) recoloured ochre. Frost body: young leaves blackened.
- Doubt: the calendar says the colour starts at the top or inside; the leaf solids of the asset are named by tier and limb, not by height, so a tissue cannot pick the top: the whole column turns at once.

## Proof
- Files written by the scripts: black-alder 796 kB, weeping-willow 875 kB, multi-stem-birch 730 kB, lombardy-poplar 528 kB (limit 3 MB).
- Census 1:50, bare stage / fullest stage: alder 702 / 934, willow 428 / 880, birch 661 / 1248, poplar 633 / 1090. 1:100: 415 / 646, 282 / 652, 420 / 983, 417 / 814. 1:500: 40 / 118, 61 / 252, 89 / 537, 67 / 87.
- Static check (03:03, before the last edits): no schema, id, swatch, stage, feature or pose failure in any of the four; all remaining lines are "touch neither the plant nor an attached part" for organs on the twigs part and for litter rings (alder 16, willow 6, birch 12, poplar 5 lines). The birch had 14 + 3 real loose twigs in that run; `reattached()` was added for them afterwards and is NOT yet re-checked. The poplar lost its two leaf tissues for one after that run, also not re-checked.
- Full check: black-alder `dormant` 1:50 passed (transform 4.9 s, depict 166 s under load). No other stage of any plant went through the pipeline.
- Sheets of the real preview: NONE. The render queue held 128 jobs and served about one in several minutes when this report was written; a chain of mine is still waiting in it (static check of the four catalog files, then the 1:50 elevation sheet of all stages for each) and will write `🗑️generated/m04/log-*.txt` and `sheet-<asset>-50-elevation/`.
- What I looked at instead: the stage sketch of `scripts/m04/view.ts` (hulls of all solids with the shares, sizes and colours of a stage; no hidden lines, baked tubes look thicker than they are): alder dormant, flowering, leaf-out, full-leaf at 1:50, dormant at 1:500; willow dormant (elevation, front, plan), leaf-out detail; birch dormant, flowering detail, leaf-fall at 1:50, dormant at 1:200; poplar dormant, flowering detail, leaf-fall at 1:50. Not looked at in any form: axonometric, styles, snow, drought, frost, most 1:100 to 1:500 stages.
- So "done" of the guide is not reached: points 1 (full validator) and 3 to 4 (sheets) are open for all four plants.

## Defects and doubts for the coordinator
- Kit `grow`: `lifted()` bends the end of a branch after its side branches were placed, so side branches of `weeping`/`upturned` parents start in the air (birch: up to 0.7 m). Worked around with `reattached()` in `scripts/m04/tube.ts`; the fix belongs in the kit.
- Kit `readPlant`: wood stored as polyhedra becomes its bounding box (birch stem "radius" 0.28 to 0.57 m, branch 0.5 m). `withTubes()` in `scripts/m04/tube.ts` replaces it; worth moving into the kit for every baked asset.
- Kit `grow`: a wood node only serves points within `coneDeg` of the limb's own direction, so an upright stem cannot send out level branches; a species with a through-going stem needs `scaffold.ts`.
- Census at 1:50 is above 700 in the leafed stages of birch (asset alone 715 solids) and poplar (asset 520); the parts add 380 to 480.
- Static rule "touch neither the plant nor an attached part" still reports organs that sit on the twigs part, and litter rings.
- A linear course over a whole stage cannot delay leaf masses to the end of leaf-out; leaf-out therefore shows small masses growing next to the tufts.
