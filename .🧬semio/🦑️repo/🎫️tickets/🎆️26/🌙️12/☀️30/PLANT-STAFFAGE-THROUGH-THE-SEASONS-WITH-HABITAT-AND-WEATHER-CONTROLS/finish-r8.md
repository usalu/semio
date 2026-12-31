# 🌳️ Finisher r8: plants that two strangers did not recognise

## What changed

- **common-ash, tulip-tree, hawthorn, sweetgum, small-leaved-lime, crab-apple**: at 1:50 and 1:100 the crowns are ramified shoots (a rule per species: opposite or alternate, angle, zigzag, spurs) with tufts of the real leaf shape at their ends: pinnate ash with black buds and keys, four-lobed tulip leaves, lobed haw leaves on thorny wood, stars, hearts, plain ovals. 1:200 and 1:500 keep the old masses. The lime's red twigs grow out of grey limbs. The crab-apple flowers in single five-petalled flowers with pink buds and carries apples.
- **boxwood-ball**: leaf rosettes in three greens over a small dark core, no rings; flowers, capsules and shoots sit in the rosettes.
- **privet-hedge, hornbeam-hedge**: twigs fan out of the stems to the shears under a skin of shoot ends with the leaf of the species; larger dark sprays in the middle plane give depth. No block and no sprig marks at 1:50 and 1:100; plain blocks at 1:200 and 1:500.
- **hydrangea**: mopheads of florets on the stem ends, also in the dormant and leaf-fall stages; heart leaves in opposite pairs.
- **hosta-clump**: collapsed ribbed leaves, resting buds, rolled spears with purple sheaths, young leaves that taper into their petioles.
- **lavender-bush**: shoots run from the heart to the skin, no dashed arc, every spike has its stalk, snow lies as drifts.
- **rosemary-bush**: every shoot is an axis with whorls of single needles in two greens.
- **banana-plant**: torn dead leaves; regrowth of scroll, half-open leaf and two paddles out of the brown sheath top; a mulched mound over the corm.
- **sunflower**: seedlings with thick cotyledons and crossed leaf pairs; stubble of slant-cut stalks with pith, a dry head lying on the soil, shrivelled leaves.
- **common-reed**: spears with first leaves; broken canes with nodes and hanging dry leaves standing in the litter.

## Assets and renditions

Base assets changed: all but hosta-clump, sunflower and common-reed (season only). `scripts/r7/make.sh` ran after each change; it rebuilt the five styles for the trees, hydrangea, hornbeam-hedge and nothing but the palette for boxwood-ball, lavender-bush, rosemary-bush, privet-hedge, hosta-clump, sunflower, common-reed, banana-plant (the renditions of banana-plant come from `scripts/r6/banana.ts`, those of lavender-bush from its own generator). The palette-only plants keep the bodies of their old renditions: boxwood-ball, privet-hedge and rosemary-bush therefore still show single leaf marks or saw-toothed shoots in the five styles.

## What to know about the engine

A season resizes a repeated solid about the centroid of its FIRST copy, not of all copies. Every shoot therefore runs on under its first leaf to that point (`scripts/r8/crown.ts`, `ledOn`), otherwise small young tufts hang in the air.

## Generators

`scripts/r8/go.sh <plant> ABC check <generators…>` runs shadow folder, validation, going live, style lane and sheets; `try.sh` stops before going live.

| Plant | Generators |
|---|---|
| common-ash | r8/ash-asset.ts kit/common-ash.ts |
| tulip-tree | r8/tulip-asset.ts tulip-tree.ts |
| hawthorn | r8/hawthorn-asset.ts hawthorn.ts |
| sweetgum | r8/sweetgum-asset.ts sweetgum.ts |
| small-leaved-lime | r8/lime-asset.ts m03/small-leaved-lime.ts |
| crab-apple | r8/crab-asset.ts crab-apple.ts |
| boxwood-ball | r8/boxwood-asset.ts m11/boxwood-ball.ts r8/tidy-boxwood-ball.ts |
| privet-hedge | r8/privet-asset.ts m11/privet-hedge.ts |
| hornbeam-hedge | r8/hornbeam-asset.ts m03/hornbeam-hedge.ts |
| hydrangea | r8/hydrangea-asset.ts m08/hydrangea.ts r8/hydrangea-styles.ts |
| hosta-clump | m17/hosta-clump.ts |
| lavender-bush | q1/lavender-bush.ts r8/tidy-lavender-bush.ts (now r9b/tidy-lavender-bush.ts, see r9b) |
| rosemary-bush | q1/rosemary-bush.ts r8/tidy-rosemary-bush.ts |
| banana-plant | r6/banana.ts (runs m13/banana-plant.ts) |
| sunflower | m15/sunflower.ts |
| common-reed | m16/common-reed.ts |

`tidy-*` takes shapes out of the 1:50 and 1:100 drawings of which neighbours leave less than 0.2 mm; the solids stay in the body.

## Final checks (31 December, 04:35)

All 16 plants went live. Each has 0 validation issues, 0 rule findings, 0 detached solids and 0 style findings in its last `proof.sh ABC check`. `scripts/r1/print.ts` finds 0 print violations in the 13 changed base assets. No pen is under 0.1 mm (`scripts/r8/pens.py`). Largest asset: common-ash with 5.4 MB; the others are under 5 MB.

## Open

- **common-ash, sheet B**: the memory warden stopped the four axonometric tiles and `flowering plan` three times each, and the proof gave them up. A second run kept that result. I did not reset its counter. These five views of the final ash are therefore not seen; the checks do not depend on them. An earlier version of the ash drew them.
- **Sheets read**: sheet A of the last version of all 16 plants. Sheets B and C of tulip-tree, hawthorn, sweetgum, crab-apple, hosta-clump, banana-plant and common-reed, and in part of hydrangea, rosemary-bush, privet-hedge and hornbeam-hedge, were read one or more versions before the last; later changes touched shoot ends, sizes and single parts.
- **lavender-bush** is with r9b since 04:30: the live drawing is theirs, not mine, and the checks above are those of my version of 02:45.
- **tulip-tree and hawthorn** are live with straight elbows at the shoot ends under the leaves (visible in winter). The generators now draw a soft bow there, as in the other trees; the next run of their generators brings it.
- **Styles**: boxwood-ball, privet-hedge and rosemary-bush keep their old rendition bodies (see above).
- **hosta-clump, unfurling**: the leaves taper into their petioles now, but the middle of the clump still reads as one mass at 1:50.
- **common-reed**: the reddish sheaths are mostly hidden behind stubble and spears in the elevation.
