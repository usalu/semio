# 🌿️ Report m11: boxwood-ball, cherry-laurel, rhododendron, privet-hedge

All four season files are written to `S/🗂️catalog/🌳️vegetation/<asset>/🍂️season/🔣️.json` and pass `check --static` (0 rule failures each). What was looked at and what was not is stated per plant and under "Open": only the 1:50 elevations of three plants came back before the render queue was reset for the central pass. No full (non-static) check has run on the final files.

Scripts (`scripts/m11/`): `<asset>.ts` one per plant (`node <asset>.ts [draft.json]`), `skin.ts` (places on the true surface of a foliage solid: polyhedron, ellipsoid, revolve, loft, extrusion; mottled drifts; litter strewn on the mulch), `shot.sh` and `queue.sh` (sheets through `T/render.sh`), `crop.ts`, `dump.ts`.

Approach: none of the four has a bare state the kit's `grow` could fill. Three are opaque evergreen masses whose year stands on their skin, so every organ is set on the real surface of the asset's foliage solid (never on the bounding ellipsoid), in mottled drifts, with its foot sunk. The privet wall cannot thin (its foliage is eight opaque lofts, which `readPlant` reads as degenerate masses), so the thin winter hedge and the leafing-out are a twigwork built inside the clipped profile.

## boxwood-ball (5 stages, 288 kB, at most 517 solids at 1:50)

- Parts: `bronze` (flat patches of bronzed shoot tips, dense on top and one side, running into drifts), `flower-knots` (groups of axillary knots, 1:50 only), `shoots` (soft shoots of 2.5 to 8.5 cm, a few long whips, none beneath), `capsules`, `snow-cap`.
- Scales: 1:100 keeps bronze patches of 7 cm and shoot tufts; 1:200 fewer and larger; 1:500 only colour and the snow cap. Knots (5 mm) and capsules (8 mm) are drawn 10.5 to 13 mm at 1:50 because the feature is 10 mm, and left out coarser.
- Courses: winter olive and bronze rise over the stage, flowering greens again, flush, clipped back (the cut is a real jump), capsules brown and drop.
- Looked at: 1:50 elevation, all stages. Winter and flush read at once; flower knots are small rings, as they should be for an inconspicuous flower.
- Doubt: the ball must keep size 1. A resized mass is redrawn from its body, loses its leaf marks and hid every shoot on its face, so the flush shows by shoots and colour, not by a larger ball.

## cherry-laurel (6 stages, 730 kB, at most 738 solids at 1:50)

- Parts: `bud-spikes`, `racemes` (upright candles of 8 to 13 cm, dressed from bud green over cream to spent brown), `new-leaves` (shoots of four upright leaves with the true outline), `yellow-leaves`, `litter` (on the mulch), `drupes` and `late-drupes` (racemes of eight drupes, green to red to black, the late ones still red), `snow-cap`.
- Scales: 1:100 candles, three-leaf shoots, raceme bodies; 1:200 fewer, enlarged within 1.5 times; 1:500 nothing but colour and snow.
- Weather: snow caps, drought (dull, old leaves yellow and fall), frost (darker, duller; the drooping itself is not modelled, see Open).
- Looked at: 1:50 elevation, all stages. Stages are distinguishable on the outline and along the edges of the five masses, but weak on the faces: see the engine defect below. Candles were widened to 30 mm after that sheet.

## rhododendron (6 stages, 521 kB, at most 421 solids at 1:50)

- Authored in bloom; `summary` replaced by a season-free one, poses `flowering-calm`, `flowering-breeze`, `storm` offered as Calm, Breeze, Gale; `late-frost` left out.
- Parts: `flower-buds` (fat pointed buds where every truss of the asset stands and on 90 further tips; size 1.5 swells them, material runs to purple-pink), `new-leaves` (upright light shoots below the spent trusses), `seed-stalks` (rings of eight capsules on the truss places, green to brown, some kept into winter), `yellow-leaves`, `rolled-leaves` (leaves hanging and rolled to tubes: frost and drought), `snow-cap` on the top lobes only.
- Tissue `trusses` opens over the flowering stage (share 0.55 to 1, size 0.6 to 1) and wilts in new-shoots; frost and snow brown it.
- No litter: the asset has no ground solid for it to lie on, and the dome reaches to 25 cm above the ground.
- Looked at: NOTHING through the preview. Geometry is only checked by the static rules; this plant needs the central pass most.

## privet-hedge (7 stages, 938 kB, about 780 solids in winter, 880 at the end of leafing-out at 1:50)

- Tissues: `wall` (the eight blocks), `far-wall` (the single body of 1:500, which keeps the hedge there in winter colour), `wood`.
- Parts: `twigwork` (a besom on each of the 24 stems: leader to the clipped top, one or two low steep uprights, short steep opposite branches in quarter-turned pairs, all cut at the profile of the asset), `brushes` (short twigs under the shears, one repeated solid a branch), `winter-leaves` (seven leaves a branch as one solid, so a falling share bares whole branches), `young-leaves` (a sleeve of leaves about the outer branch, because 1 to 3 cm leaves are below the feature), `panicles` (dense on top, sparse on the faces, none on the ends), `berries`, `winter-berries` (on branch ends, since the skin they sat on is gone), `yellow-leaves`, `bronze-leaves`, `litter`, `snow-top`.
- `summary` replaced: the German one contains "Pflanzstreifen", which the season-word rule reads as "reif".
- Looked at: 1:50 elevation of winter-thin, leafing-out, flowering, leaf-thinning. Winter reads as a clipped hedge of privet besoms with a flat top; flowering and late autumn read. The first leafing-out (single small leaves) did not close the face and was replaced by sleeves, not yet seen.
- Doubt: the change from the opaque wall to twigs (end of leaf-thinning, begin of full-leaf) is a jump. Shrinking the blocks would open slits between the plants, so it was not done.

## Defects and requests (not mine to fix)

1. Season drawing, depth of added shapes: a part solid on the face of a mass is drawn only if it reaches beyond the front-most point of that mass; everything else on the front half is sorted behind the authored shape. Evergreens therefore show their organs on the outline and little on the face. Wanted: compare the organ with the surface of the mass at its own place.
2. Season drawing, resized tissue: a mass with `size` other than 1 loses its authored marks and covers the parts on it.
3. Check, `SEASON_WORDS.de` has no word boundaries: "Streifen" matches "reif" (`🔨️modules/🍂️season/🩺️check/🟦️.ts`).
4. Attachment is tested on a coarse mesh that lies up to 3 cm inside a true ellipsoid; organs on ellipsoid lobes must be sunk 3 cm to count as touching.
5. Kit `readPlant`: a loft as foliage gets radii 0 in two axes (privet blocks), so `grow` and `snow` cannot use it.

## Open

- Not seen: rhododendron entirely; every plant in front, plan, axonometric and at 1:100, 1:200, 1:500; snow, frost, drought; a style sheet; privet with sleeves. My 22 sheets and four full checks were cancelled by the queue reset and are left to the central pass.
- Privet leafing-out can reach about 880 solids at 1:50, above the 700 of the guide.
- Frost on cherry laurel is colour only; the rolled-leaf part of the rhododendron would suit it too.
- Calendar: boxwood has no stage for the second, late-summer cut; privet none for the summer clipping that removes most panicles on a clipped hedge.

Sources are those of the habitat files (Wikipedia de/en, NCSU Plant Toolbox, baumkunde.de, Forestry Commission practice guide, Trees and Shrubs Online); no further source was used.
