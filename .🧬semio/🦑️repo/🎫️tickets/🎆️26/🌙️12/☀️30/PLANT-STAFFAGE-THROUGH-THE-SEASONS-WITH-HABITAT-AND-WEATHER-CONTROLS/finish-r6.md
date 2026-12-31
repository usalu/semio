# r6: twenty plants after the strangers' criticism

Generators: `scripts/r6/<plant>.ts` rebuild asset, five renditions and season; `scripts/r6/make.sh <plant> r6/<x>.ts` works in a shadow copy and goes live only with 0 schema issues. `scripts/r6/bg.sh <plant> <gen|-> ABC` runs the whole gate (make, proof check, print). Shared parts: `scripts/r6/lib.ts`.

## What changed

| Plant | Fault named in the task or seen | Now |
|---|---|---|
| ivy-on-trellis | | single lobed leaves in three greens, trailing shoots, crooked stems (`ivy.ts`) |
| wisteria-pergola | | twisted stem, pinnate leaves, hanging racemes, joined timber frame (`wisteria.ts`, `wisteria-frame.ts`) |
| grapevine-row | | five-lobed leaves with stalks on upright shoots, knobbly bunches, crooked trunks; inner masses with a ragged rim (`vine.ts`, `bunch.ts`) |
| prickly-pear | | pads standing on edges of pads, areoles, cork foot (`pear.ts`) |
| pampas-grass | | arching blades, feathered plumes (`pampas.ts`) |
| date-palm | | pinnate fronds, scarred trunk, hanging date bunches, snow on the ribs (`date.ts`) |
| windmill-palm | | fans on stalks, fibre trunk, dead fans; snow also on steeper fans (`windmill.ts`) |
| tree-fern | | pinnate fronds, fibre mantle, dead skirt (`fern.ts`) |
| banana-plant | | slit paddles, bunch with bud, dry sheaths (`banana.ts`, `paddle.ts`) |
| yucca | | sword rosettes on ringed stems, panicles (`yucca.ts`) |
| saguaro-cactus | | ribbed columns with rounded ends, wreaths of buds, flowers and fruits, cork foot (`saguaro.ts`) |
| bamboo-clump | black bar at the foot | low bed of leaf litter (`bamboo.ts`); culms and leaves as they were |
| snake-plant | black arrow marks | filled swords with pale wavy bands, soil inside the pot (`snake.ts`) |
| fiddle-leaf-fig | floating leaves | violin-shaped blades on stout stalks, veins (`ficus.ts`) |
| rhododendron | stacked ovals | whorls of long leaves on shoots, lumpy domed trusses, new shoots as stars, low root collar, no hatching (`rhodo.ts`, starts from `rhodo-bodies.json`) |
| maize-row | cloned plants, floating leaves, fork tassels, box of soil | six different plants, filled strap leaves from the nodes, nodding tassels, crumbled bank, snow that follows it (`maize.ts`) |
| multi-stem-birch | dark stump blob | three separate feet of ragged dark bark on a low swelling, paler bark (`birch.ts`); crown untouched |
| dawn-redwood | tiers of lenses, paddles | feathery sprays along the limbs and between the tiers (`dawn.ts`, `dawn-masses.json`) |
| lombardy-poplar | | convincing; only the pens under 0.1 mm of two renditions raised (`pens.ts`) |
| miscanthus-grass | | convincing; only pens under 0.1 mm of the renditions raised (`pens.ts`) |

Season generators of other modellers that I edited: `scripts/m17/{ivy-on-trellis,snake-plant,fiddle-leaf-fig}.ts`, `scripts/m06/wisteria-pergola.ts`, `scripts/m15/{grapevine-row,maize-row}.ts`, `scripts/m14/{prickly-pear,yucca,saguaro-cactus}.ts`, `scripts/m16/pampas-grass.ts`, `scripts/m13/{date-palm,windmill-palm,tree-fern,banana-plant}.ts`, `scripts/m11/rhododendron.ts`, `scripts/m09/dawn-redwood.ts`, `scripts/multi-stem-birch.ts`.

## Checks

- `scripts/q1/validate.ts`: 0 issues on every plant when it went live.
- `scripts/r1/print.ts` (realistic): 0 violations on the plants with a changed base asset.
- Season rules 0, detached solids at 1:50 0, pens under 0.1 mm 0 on all twenty (`proof.sh … check` or `scripts/r6/gate.sh`).
- `proof.sh … check` stops with `barked is not defined` in the shared `groundedIssues` (season check, since 22:17) on grapevine, tree fern, banana, rhododendron, birch, dawn redwood and miscanthus (seen), probably on every plant with stem outlines drawn by hand. The stem rule is not judged there; the other rules come from `scripts/r6/gate.sh`. The file is shared, so I left it alone and reported it as blocker `g1-m03-628` with the missing line.
- The foliage rule for renditions was judged only on some plants: the memory warden stopped it on ivy, wisteria, saguaro, birch and dawn redwood.
- I read sheets A, B and C of all twenty; not redrawn since: yucca and saguaro after small season changes, birch and miscanthus after the pen change.

## Not perfect

- **Birch, bamboo, miscanthus, poplar renditions** are still the old abstract ones (birch manga: balloons; birch and poplar aquarell: twigs without their branches). The foliage rule finds birch (full leaf, 1:500) and miscanthus (winter straw, 1:200 and 1:500, 65 lines). Redrawing them from the solids would make files of many MB. The birch foot was changed without redrawing its five renditions.
- **Over the size limits:** poplar 21.0 MB (as before), birch 12.8 MB (was 19.4), bamboo 10.5 MB (was 16.4), dawn redwood 8.2 MB (was 5.6), rhododendron 5.3 MB, wisteria 5.1 MB.
- **Over 1,200 solids at 1:50:** bamboo 2,370 to 3,750, birch up to 2,423; both as before.
- Pampas grass, miscanthus and bamboo are almost black in the axonometric: the renderer outlines every narrow blade.
- Dawn redwood: the winter litter is a closed brown disc in plan. Rhododendron: dark smooth areas remain between the whorls, a few trusses at the rim show their shoot as a cone.
- Prickly pear: the lowest pad ends in a straight edge over the cork foot.
