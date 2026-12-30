# 🌵️ Report m14: saguaro-cactus, prickly-pear, yucca, agave

Scripts: `T/scripts/m14/` (`lib.ts` shared helpers, one `<asset>.ts` per plant, `run.sh` build/static/check/sheet, `batch.sh` all sheets, `crop.mjs`). Files: `S/🗂️catalog/🌳️vegetation/<asset>/🍂️season/🔣️.json`. Sources of the botanical facts are the references of the habitat files (NPS Saguaro: https://www.nps.gov/sagu/learn/nature/flowers.htm, https://home.nps.gov/articles/000/sagu-saguaro-cacti-plant-story.htm; Arba et al. 2017 for Opuntia; NCSU for Yucca; Nobel 1988 for Agave); no further source was used, sizes of organs are those of the calendar descriptions.

## Defects found outside my files (one line each)

1. **Engine, colour**: `🔨️modules/🍂️season/🟦️.ts:130` `painting.materialOf = shape.material` and `repaint` only when the shape has a material: authored `poly` shapes bound by region only (all of saguaro, prickly-pear, yucca) stay tone-grey in every stage, `colours` and stage materials never reach them (blocker `g1-m03-570`). Parts and reshaped tissues are coloured, so the sheets show grey plants with coloured organs.
2. **Contract, girth**: `Look.size` scales a solid evenly about its pivot. Succulents change girth, not length (saguaro pleats, opuntia pad thickness, agave leaf thickness): a size across the bone axis only (`girth`) is missing. Tried for the saguaro: repeating every stem as a "lean" part works (0.99 MB) but jumps at stage borders, and its true projection does not meet the authored rib lines of arm 3 (the authored `arm-3-f` outline is wider than the solid). Dropped; water shows as colour only.
3. **Contract, pose**: a stage cannot bind a pose. The agave asset has the poses `drought-infolded` and `frost-sag` that are exactly the calendar stage `drought-infolded` and the frost weather; the season file can only leave them out of `poses`.
4. **Contract, tissue ids**: `Tissue.ids` are prefixes, so `pad-a1` cannot be named without `pad-a111`: the young pads of the opuntia cannot be a tissue of their own.
5. **Tooling**: node or bun started directly on check or preview was terminated from outside (exit 143) after 10 to 30 s; `repo tools exec --light` works. About 20 renders of all modellers waited for the 3 render slots, a sheet took 5 to 15 minutes of queueing.
6. **Calendar**: a perennial that keeps its growth (new opuntia pads, yucca leaves) cannot close its year without a reset; I put it where it shows least (see below).

## saguaro-cactus (6 stages, 265 kB)

- Tissues: stem, apex, bark (by material and region; rib lines by `strokes`). Parts: buds, flowers (corolla + stamens as one organ), fruits, fruit-stars (seed core + three lobes as one organ), snow.
- Places: a loose golden-angle spiral over the top 6 to 30 cm of each of the six apices, 17 on the trunk, 8 to 13 on an arm; keys chosen so that the engine's rank is the blooming order.
- Stages: buds grow (size 0.4 to 1); flowering opens 4 to 36 % of the flowers on the tubes the buds have become while fruits swell on the other places; fruits redden and split; leftovers dry and drop while the skin greens after the rain.
- Scales: 1:50 single organs; 1:100 ovals and discs on 2/3 of the places; 1:200 4 to 6 an apex; 1:500 3 to 4 white or red dots an apex, no buds, no stars.
- Weather: snow caps on apices and pillows on flat arm parts; drought yellows the stem. No frost (damage shows months later).

## prickly-pear (5 stages, 135 kB)

- Tissues: pads, fruit, wood. The 24 authored fruits are the ovaries: 40 to 55 % size and green under the flowers, turning, ripe, then 45 to 12 % shrivelled leftovers in winter.
- Parts: young-pads (10, on six in ten terminal pads, away from the fruits; grow 20 % to 100 %), buds (36: every fruit place and rows of three on the four fruitless pads of that age), flowers (cups, yellow turning orange), snow (ridge on every free upper margin).
- Reset: the young pads vanish at the start of budding.
- Scales: buds none at 1:200 and 1:500; flowers one yellow row a pad at 1:500.
- Weather: snow, drought (dull yellowish), frost (violet-brown pads, half the fruit lost).

## yucca (5 stages, 206 kB)

- Tissues: leaves-old (the three lowest of each rosette, by id), leaves, stem. Parts: young-leaves (cone of 5 blades a heart), hanging-leaves (skirt), panicles (stalk in four lengths + twelve branches with their bells as organs, foot first, on rosettes a and c), dry-stalks (same wood, ranked tip first so that it replaces the withering panicle length by length), snow.
- Cycle: old leaves yellow and brown in autumn, fold down one by one over winter (tissue share 1 to 0 while the skirt comes 0 to 1), leaves take their place again in spring (share 0 to 1, size 0.7 to 1).
- No fruit: the calendar allows "dry stalk or fruits"; outside its range the species lacks its moth. The dry stalk is cut at the start of autumn-ageing (a jump the calendar asks for: "no flower stalk").
- Scales: bells single at 1:50, half as many at 1:100, one cream spindle a branch at 1:200 and 1:500; thin stalks are `slender`.

## agave (5 stages, 27 kB)

- Tissues: leaves-lowest (leaves 01 to 04), leaves (with the spear), caudex. Colour alone carries rest, turgor, drought (lowest leaves drying yellow-brown) and recharge, see defects 2 and 3.
- Parts: unfolding-leaves (three leaves coming off the spear in spring, joining the rosette in summer), snow (heart and leaf channels).
- Weather: snow, drought, frost (limp grey-brown).

## Proof

See the end of this file (validator output and sheets looked at).
