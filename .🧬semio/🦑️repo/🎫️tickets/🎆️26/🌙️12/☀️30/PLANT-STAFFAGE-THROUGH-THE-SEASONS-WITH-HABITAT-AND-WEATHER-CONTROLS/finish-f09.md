# 🏁️ Finish f09: date-palm, windmill-palm, banana-plant, tree-fern, agave, yucca, prickly-pear, saguaro-cactus

Generators changed: `scripts/m13/{date-palm,windmill-palm,banana-plant,tree-fern}.ts`, `scripts/m14/{agave,yucca,prickly-pear,saguaro-cactus}.ts`. Own tools: `scripts/f09/proofs.sh` (several plants in one hold of a proof slot, same slots and `pass.sh` as `proof.sh`), `zoom.mjs` (same crop out of several tiles), `stack.mjs`, `probe.ts` (bones and world boxes of asset solids), `ranks.ts` (order a share shows the organs of a part in).

Final check of every plant (second full pass, sheets A, B, C with `check`): **rule findings 0, detached at 1:50 0**, no tile refused. Files 28 to 598 kB; most solids of a stage at 1:50: 813 (windmill-palm fruit-ripe, 388 of them the asset's own).

Sheets looked at for each plant: A (all stages, zoomed into the crown), B (axonometric, plan, front, snow, drought, frost, aquarell, manga), C (1:100, 1:200, 1:500). The first pass showed all three sheets of all eight; after the second pass I looked again at A of date-palm, windmill-palm and yucca, B of date-palm and C of agave, yucca, prickly-pear and saguaro. Not looked at again after the last change: sheets of banana-plant, tree-fern, agave A/B, prickly-pear A/B, saguaro A/B (their last changes were courses, a snow slope, the pad places; the check passed).

## date-palm

- The boot under the crown was green (the asset's `crown-outline` carries the frond material): a tissue `boot` now dresses it in a fibre brown at 1:50, as the coarser scales already show it.
- Flowering: spathes and brooms moved to the feet of the later fruit stalks, steeper, 21 thicker strands a broom; a third inflorescence in front is thinned out after flowering.
- Green dates: the bunches no longer appear at full length. A part `young-bunches` (stalk, strands and six own dates a strand, one organ a side with a pointed foot on the stem axis) grows from 0.3 to 1 out of the boot; khalal and ripe use the asset's bunches, kept just under size 1 so that the dates are drawn as clean beads instead of the black scribble of the authored marks, yellow to red, then to dark brown.
- Ripe: fallen dates on the ground, cleared in winter.
- Not perfect: the brooms are pale on pale paper and partly behind the frond bases; the young dates read as knobbly fingers rather than single fruits; white unfilled stretches of fronds in plan are the asset's.

## windmill-palm

- Winter rest carries no inflorescences any more (stalks and last drupes go in the first third).
- New leaves: a third spear, the pleated club of the next fan (1.3 m), stands above the crown from the middle of the stage; stalks come in the last third.
- Fruit: drupes are knobbly bunches of 9 cm strung along every branch instead of 13 mm dots; ripening runs bunch by bunch through two parts in opposite order (`drupes-unripe` out, `drupes` in), so the middle of the stage is blue-black, not a muddy mix.
- Snow uses the asset pose `snow` (fans pressed down); drought keeps the pleats (size 1).
- Not perfect: no fan really opens (the club shortens again); the right-hand panicle is mostly behind a fan in elevation; single fans lose their pleats where a part lies in front (engine, noted).

## banana-plant

- Full leaf: the entire leaves (part) at full size instead of the asset blades at 0.985, whose tear marks exploded; tears come with wind-torn.
- Frost-scorched and drought are shown in the asset pose `midday-wilt` (leaves sagging and folded); the pose is no longer listed as an all-year pose.
- Collapsed winter leaves hang kinked, twisted and of uneven width.
- Not perfect: tears appear at once at the begin of wind-torn; entire leaves ignore weather (engine, noted); a small collar bar shows at one leaf joint in full-leaf.

## tree-fern

- Full crown: the upright young fronds leave within the first half, one stays as "the newest, still lighter".
- Drought uses the asset pose `dry-spell`; snow lies on blades up to 52 degrees.
- Not perfect: crosiers stay hidden behind the fronds in elevation and axonometric (they sit in the cup); a dying frond shows a gap where it passes behind another; the lowest tier returns green at the begin of full-crown (the one jump of the modeller).

## agave

- Leaves change girth with their store (0.93 in winter, 1 turgid, 0.8 at the end of the drought); the calendar stage `drought-infolded` is shown in the asset pose of that name, frost in `frost-sag`, drought weather infolded and thinner.
- Not perfect: stray tooth dashes beside the spear (engine, noted).

## yucca

- The panicle grew in random order (a lone solid is ranked by its id, not by bone and key): every stalk length is now two solids, so stalk first, then branch by branch. 18 branches instead of 12, more and larger bells, full bloom from the middle of flowering.
- The dry stalk overlaps the withering panicle (no gap, was 12 detached); old leaves return without resizing (were detached); snow uses the asset pose `snow`.
- Not perfect: bells still hang in rows under their branch; the young cone hardly shows in elevation.

## prickly-pear

- Pads thin a little in winter and in drought (girth); withered flowers go in the first third of fruit-green so the green fruits show.
- Young pads sat on the pad axis and were resized about a point 7 cm up the pad (14 detached): they now leave the margin further from the tip and sink 3 cm.
- Not perfect: young pads vanish at the begin of budding (modeller's reset).

## saguaro-cactus

- Girth of stem, apex and bark follows the water: 0.95 in winter, 0.84 through flowering and fruit, filling to 1 within the first quarter of the monsoon stage, 0.9 at the end of autumn; drought a further tenth.
- Not perfect, and visible: on the arms the rib lines do not follow the narrowed body but slide beside it, and with fruits in front the arms lose their ribs altogether. Both are faults of the drawing module (exact place in `engine-findings.md`); the data is right and was not bent around it.
