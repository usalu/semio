# 🏁️ Finisher f07: italian-cypress, english-yew, boxwood-ball, privet-hedge, cherry-laurel, rhododendron

Generators: `scripts/m10/italian-cypress.ts`, `scripts/m10/english-yew.ts` (shared `scripts/m10/conifer.ts`), `scripts/m11/boxwood-ball.ts`, `scripts/m11/privet-hedge.ts`, `scripts/m11/cherry-laurel.ts`, `scripts/m11/rhododendron.ts`. Helpers of mine: `scripts/f07/row.mjs`, `scripts/f07/crop.mjs` (crops of proof tiles side by side).

Shared change in `scripts/m10/conifer.ts`: `blobsOn` takes `group.scatter`; the group is then two solids of one organ (`<prefix>-n` and `<prefix>core-n`), the smaller share of the copies on an inner ring with its own step, so the groups no longer draw as rings of dots. Default unchanged, so stone-pine and atlas-cedar (f06) are not touched. `snowOn` of the same file is now also used by boxwood, cherry laurel and rhododendron.

## italian-cypress

- Seen first: organs drawn as dotted rings (seven copies on one circle); snow was three white balls; drought and frost painted the whole column in one flat colour; manga tile refused.
- Changed: pollen cones and shoot tips as scattered groups of eight (190 groups each at 1:50, 100 at 1:100); places anywhere on the skin (`openM` 0.9 → 0.35); shoot tips leave by share while darkening instead of shrinking to black dots; snow as 30 cm drifts on shoulders and steep flanks (slope up to 81°, 309 / 278 / 151 / 9 drifts); drought and frost keep the two tones of the column (own shaded materials, frost is a bronze tinge, not brown).
- Check (final): rule findings 0, detached at 1:50 0. File 709 kB. Solids 1:50: 550 to 983 nominal in new-shoots (falling pollen cones and coming tips counted at their largest share; about 700 at one time), asset 37.
- Sheets looked at: A (all five stages, crops of the middle of the column), B (axonometric, plan, front, snow, drought, frost, aquarell), C.
- Not perfect: in elevation only about a fifth of the organ groups show (engine, see `engine-findings.md`, f07 line), so flowering and new growth read mostly by the colour of the column; plan shows them all. Manga tile is REFUSED (engine, f08 line). At 1:200 the trunk shows through the foliage foot in winter-rest and cones-ripe but not in the other stages (drawing order, not in the data).

## english-yew

- Seen first (07:13, after the same scatter change as the cypress): flowering looked exactly like winter-rest, arils-ripe showed no red at all, snow lay as a few separate white ovals, drought and frost flat in one colour.
- Changed: groups scattered instead of rings (pollen 180, flush 190, arils 175 groups at 1:50); flowering dusts the needle masses with pollen (own sunlit and shaded tints, 15 % and 9 % towards cream) and runs on into the lighter flush colour; pollen strings 6.6 by 1.8 cm; arils drawn 1.75 cm (1.6 times, the most the guide allows); flush leaves by share instead of shrinking to dots; snow 148 / 137 / 99 / 28 overlapping drifts of 85 cm up to 50° slope; drought and frost keep sun and shade apart.
- Check (final): rule findings 0, detached at 1:50 0. File 722 kB. Solids 1:50: 392 to 810, asset 25.
- Sheets looked at: A twice (with crops), B twice, C.
- Not perfect: on a tree of 12 by 11 m an aril of 1.75 cm is 0.35 mm on paper and its outline swallows the red, so arils-ripe still differs from winter-rest only at close zoom; most organ groups on the faces are hidden in elevation (engine, f07 line). The tree shows pollen cones and arils although the species is dioecious (calendar describes both; provenance says so). Manga rendition draws the lower masses as one black band (rendition, not season).

## boxwood-ball

- Seen first: winter bronze as 260 thick orange-brown discs with heavy outlines (at 1:200 lumps standing off the outline); the snow cap drawn as one white disc over the whole face of the ball; the aquarell ball ochre in flowering.
- Changed: bronze as 420 smaller, flatter patches sunk into the skin (2.6 cm; 200 of 4.8 cm; 70 of 8.5 cm), colour a bronze-olive `#84703a` instead of orange-brown; snow as overlapping drifts lying in the skyward skin (`snowOn`, 31 / 27 / 15 / 5), a lumpy cap with a ragged edge; aquarell swatch of the winter leaf is `sap-green`.
- Check (final): rule findings 0, detached at 1:50 0. File 365 kB. Solids 1:50: 57 to 608 (flowering), asset 6.
- Sheets looked at: A twice, B twice, C (all stages, snow, drought, frost, aquarell, manga, three scales).
- Not perfect: flower knots and capsules are 1 cm bodies and read as small rings, which is right for an inconspicuous flower but tells little; the clip between new-shoots and capsules is a jump (it is one in reality); in the front view the hatched core is drawn over the face in recoloured stages (engine, f08 line on redrawn tissue solids). During one pass (05:30) all leaf marks were missing in elevation; they were back at 06:35 without a change of the data (engine was being edited).

## rhododendron

- Seen first (never seen by the modeller): flowering showed about 15 trusses on a dome that should flower at every shoot tip (the asset has 52, and the buds on 90 further tips simply vanished); the snow cap was two white balls in front of the dome and thin crescents; five shoots hung free while small; the shaded core drew as a hatched ellipse over the lobes in the recoloured stages.
- Changed: new part `more-trusses`, a domed truss of 17 cm on each of the 90 further tips that carry a bud (40 at 1:100), opening with the asset's trusses and wilting with them; seed stalks on all 142 tips; trusses and buds run `[0.3, 0.85, 1, 1]` / `[1, 0.3, 0, 0]` so that the bloom is full from the first third of the stage and joins bud-swell; snow as overlapping drifts on the skyward skin of the lobes (85 / 64 / 54 / 9); new leaves rooted 3 cm deeper.
- Check (final): rule findings 0, detached at 1:50 0. File 637 kB. Solids 1:50: 247 to 548, asset 114.
- Sheets looked at: A three times, B twice, C.
- Not perfect: the hatched core is drawn over the front lobes in every stage and in plan since the sheets of 07:14 (engine, f07 line; at 05:25 the unrecoloured stages still drew right; a tissue of its own for the core changed nothing and was taken back). Late frost and drought brown only the asset's trusses, the 90 added ones stay pink, because weather acts on tissues, not on parts. At 1:200 only the asset's trusses flower, at 1:500 flowering has no pink at all (tissue colours are the same at every scale). No litter: the asset has no ground under the dome.

## cherry-laurel

- Seen first: flowering at mid-stage showed few, grey candles for a shrub that should stand full of them; drupes were hardly to be found in fruit-ripe; snow was thin white crescents, one of them hanging in front of the middle mass; 9 organs detached (shoots while small, one raceme).
- Changed: racemes run `[0.3, 1, 1]` in share and `[0.65, 1, 1]` in size, so the shrub is in full cream bloom from the middle of the stage; drupes 240 racemes of 14 mm fruit and 70 late red ones; snow as overlapping 50 cm drifts on the skyward skin of the five masses (55 / 46 / 37 / 10); candles and young shoots rooted 6 cm inside the masses (the attachment mesh of a round mass lies up to 4 cm inside its drawn skin), the shoots' leaves lengthened to 15 cm so that as much shows as before, shoots grow from size 0.6.
- Check (final): rule findings 0, detached at 1:50 0 (08:00). File 789 kB. Solids 1:50: 232 to 820 (fruit-green), asset 12.
- Sheets looked at: A three times, B twice, C once.
- Not perfect: winter bud spikes hardly show since they stand as deep as the candles; frost is colour only (drooping, rolled leaves are not modelled); at 1:500 the sheet of 05:58 drew the crown in bark colour in the two stages without a foliage colour course and the stems over the crown in the others (engine, f07 line); the manga rendition draws the lower masses as a black band; aquarell candles stand partly outside the rendition's washes (rendition masses differ from the asset's).

## privet-hedge

- Seen first: winter-thin was bare besoms with a few dark specks for leaves; leafing-out showed "sleeves", light green bodies of 40 by 5 cm that read as giant leaves; the wall jumped from twigs to opaque; at 1:200 the winter besoms hung 20 cm above their stems.
- Tried and dropped: true opposite leaf pairs repeated along the twigs (sheet of 07:17). A leaf of 4.6 by 1.8 cm is 0.9 by 0.36 mm at 1:50 and prints as its outline only: the hedge turned into black fishbones.
- Changed: winter leaves and young leaves are leafy shoots, one flat silhouette a branch with a pair of leaves every 2.6 to 3.4 cm as forward teeth on a narrow body (`shootOutline`), turned to the faces of the hedge, on two young branches in five a second one across it; they fill with their colour (olive in winter on 80 % of the branches, thinning to 40 %; light green growing from size 0.45 to 1 in leafing-out). Leaders start at the open foot of the wall at every scale. Brushes and winter leaves are gone by the end of leafing-out.
- Check (final, 08:36, after the last change): rule findings 0, detached at 1:50 0. File 2004 kB. Solids 1:50: 33 to 852 in winter-thin, leafing-out 1090 nominal (about 790 at one time), asset 33.
- Sheets looked at: A three times, B twice, C twice, and the 1:200 winter tile and the leafing-out tile of the last pass.
- Not perfect: the end of leafing-out (leafy twigs covering about two thirds of the face) and the begin of full-leaf (opaque wall) still do not join, nor do leaf-thinning and winter-thin; the eight blocks of the asset cannot thin, and shrinking them opens slits between the plants. Leaf-thinning thins by yellow and bronze flecks only. At 1:100 the winter twigs are heavy with outline. One block lost its leaf marks in flowering and fruit-green on the first sheet (05:27) and had them again at 07:17 (engine). No frost body. Styles: aquarell and manga drew at 08:15.
