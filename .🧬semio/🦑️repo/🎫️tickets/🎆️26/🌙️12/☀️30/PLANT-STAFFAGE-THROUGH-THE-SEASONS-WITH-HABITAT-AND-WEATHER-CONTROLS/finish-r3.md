# Finisher r3 (Opus 5.6), 30 December 2026

Shared tools in `scripts/r3`: `crown-asset.ts` (irregular leaf tufts for the authored crowns, sprays as drawn shapes, fruit on the true skin), `lib.ts` (panicles, tufts, places on skin and branches), `validate.ts` and `install.sh` (a candidate goes live only with 0 issues), `go.sh`/`chain.sh` (candidate, seasons, proof). `scripts/q3-b/asset.ts` got `fit` (drawn extents to the declared dimensions) and writes one line per solid. `scripts/f02/lib.ts`: `skinSites` and `cloud` follow the true skin of irregular tufts.

## common-lilac

Extents fitted, thermal regions kept at 1:500, tufts sunk (0 detached). Panicles are knobbly cones in two lilacs on the faces of the crown and at the shoot ends, inner shoots green in leaf, crown closed towards the middle, stems at 1:500 stay bark.

## hydrangea

One mound on the ground, no hatch, heads larger and out in front, up to 34 more heads on their own stalks on the flanks, leaves keep clear of them.

## shrub-rose

Eleven canes with arches at staggered heights and nodding tips, larger ragged tufts, canes drawn behind the foliage, more and larger ragged blooms, leaf fall in small leaves only.

## hawthorn, crab-apple, apple-tree, rowan, japanese-cherry

Base assets (`crown-asset.ts <asset>`): every smooth leaf ball is an irregular tuft, varied in size and nudged off its ring, hatch and loose arcs gone, extents fitted, regions kept. Ids of solids, bones, materials, dimensions unchanged; the drawn foliage shapes have new ids (`spray-…`). Size-off-1 workaround removed. Leaf fall: the closed crown goes in the first third, ragged tufts in two colours along the twigs take over and thin out one by one.

- hawthorn: white and faintly pink domed corymbs outlined on the crown; dark red knobbly bunches of haws, on bare twigs too.
- crab-apple: green crown with white and deep pink clusters, groups of small yellow and red-flushed fruit, crooked dense crown.
- apple-tree: low spreading crown on heavy limbs, larger paler clusters, single large orange-red apples (drawn 12 cm), windfalls.
- rowan: feathered leaves in leaf-out, on the summer crown and in leaf fall (orange, red), hanging orange-red bunches, cream corymbs.
- japanese-cherry: petal fall is a fading pink crown, the fresh foliage closes only in its second half; no olive discs.

## fig-tree

Clusters irregular, star marks and hatch gone; 420 large leaves with five broad round lobes on the crown, pairs of them along the shoots in leaf fall.

## Proof, final

All nine: asset validation 0 issues, `proof.sh ABC check` 0 rule findings, 0 detached, 0 refused tiles; `why.ts` lists no `realistic` violation. Sheets A, B, C read for each.

## What is still not perfect

- Weight: season files 4.2 to 5.3 MB for hawthorn, crab-apple, apple-tree, rowan, japanese-cherry (the old brief wished 3 MB), and 1:50 stages of 1100 to 2100 solids in flowering and leaf fall (wished 900). Assets of hawthorn 5.2 MB and rowan 5.5 MB.
- Style renditions keep their old bodies. They pass the envelope rule, but the drawn canes of the manga and retro rose are still the old straight ones, so single season leaves stand beside them; in aquarell and manga the blossom of the trees sits around fewer, rounder masses. Their pens under 0.1 mm at small scales (retro, futuristic; `why.ts`) were there before and are untouched.
- Crab-apple and apple-tree in flower are told apart mainly by habit and bud colour; the difference is clear only in fruit.
- japanese-cherry petal fall at the middle of the stage is a pale pink crown with few leaves; the green comes in the second half.
- fig-tree at 1:500: bare limbs are painted leaf green (engine line of f08, still open). rowan has no blossom at 1:500, shrub-rose canes at 1:200 and 1:500 are drawn as ink lines (authored decision).
- The cane joints of the shrub rose left the rig joints by up to 20 cm; at rest nothing shows, in the storm pose small steps at the joints are possible (not looked at).
