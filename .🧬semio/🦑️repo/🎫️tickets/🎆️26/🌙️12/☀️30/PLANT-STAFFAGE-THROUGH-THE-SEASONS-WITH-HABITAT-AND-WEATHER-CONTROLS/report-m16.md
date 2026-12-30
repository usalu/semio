# 🌾️ Report m16: pampas grass, common reed, miscanthus, bamboo

Season files: `S/🗂️catalog/🌳️vegetation/<asset>/🍂️season/🔣️.json`. Scripts: `T/scripts/m16/` (`grass.ts` swept blades, stalks, spindles and `merged`; one script per plant; `coverage.py` proves that every solid of the asset and of the five renditions at every scale lies in exactly one tissue; `go.sh`, `sheets.sh` call `T/render.sh`). Botanical facts come from the habitat calendars and their references only (NC State Extension Plant Toolbox pages of the four species, Clemson HGIC for the cut-back of grasses, Chan et al. 2024 for bamboo shoots); no source of my own was added.

## Proof and what is missing
- All four files written to the catalog; `--static` check: 0 rule failures for each (pampas, reed, miscanthus before the last edit of their courses and snow pose; bamboo before `strokes`, `apex$` and the snow pose; the generators ran clean after these edits, the check did not run again).
- `coverage.py`: every solid of asset and five renditions at four scales in exactly one tissue (bamboo: barrier and litter bed in none, on purpose).
- Looked at, 1:50, all stages: pampas elevation, front, plan; reed elevation, front (older stubs), plan (older stubs); miscanthus elevation; bamboo elevation (before the node marks were bound: their dashes still stood where culms 5 and 6 were removed).
- NOT looked at: axonometric, 1:100, 1:200, 1:500, any style, snow, drought, frost of all four; front and plan of miscanthus and bamboo; pampas emergence after its course became multi-point. NOT run: the full check and `--attach` of all four. Reason: direct runs were stopped by the memory warden, the render queue stood still from 03:10 to 03:35 and was then reset by the coordinator for a central pass (the answer of `render.sh` said: do not submit again, write the report).
- Likely findings of the central pass: `--attach` on the reed and pampas growth parts (pivot of part organs was redefined after I built them), the snow patches of pampas and miscanthus in the snow pose, part solids at 1:500.

## pampas-grass (668 kB)
- Tissues: blades, culm-leaves, tillers, culm-lower, culm-upper, plumes, tussock (ids list the families of the asset and of all five renditions, since renditions name and even dress their solids differently).
- Parts: `old-tussock` (combed brown dome 0.8 m), `straw-skirt` (dead outer blades), `spring-shoots`, `panicle-spears` (sheathed panicle with a core down the upper culm, so it rises with it), `snow-crown`, `snow-blades`.
- Courses: shoots 0.4→1, then ×2.1 while the authored blades fade in; in plume-emergence the upper culm and its spear rise 0.2→1 in the first half, then the plume opens 0→1 (pinkish → silver) and the spears leave, so the stage ends as flowering begins; plumes cream→buff→weathered and shrink to 0.82 in winter; skirt 0→0.75→1.
- Scales: single blades at 1:50, broader and fewer at 1:100 and 1:200, lobes or a dome at 1:500; spears thickened to stay printable.
- Weather: snow (crown lumps, patches on the blade crests, dusted foliage; the blade patches are switched off in the cut-back stages), drought (rolled, 10 % lost), frost (browned).
- Doubts: the culms and plumes vanish with the cut-back at winter → spring, as the calendar says; one straw blade of the skirt bends at a right angle in the front view; the combed dome reads a little like spokes in plan (swing was raised afterwards, not seen again).

## common-reed (1235 kB)
- Tissues: culm-lower, culm-upper, shoots, leaves, shoot-leaves, panicles, panicle-branches, litter.
- Growth uses the plant's own solids joined per culm (`merged`): `spring-spears` 0.3→1 at the culm feet, `young-culms` (lower culm + leaves + rolled top leaf) 0.55→1, then `grown-lowers` with `rising-tops` (upper culm + leaves + rolled leaf) 0.15→1 and `side-shoots` 0.3→1; at the end of full-leaf the body equals the authored plant without panicles.
- Parts beside: `old-stubs` (snapped bleached canes, 8/7/6/4 per scale), `fallen-leaves` (none at 1:500), `snow-litter`.
- Autumn and winter: leaves dull → golden → straw and fall 1→0.6→0.08, panicle branches thin to half, culms straw.
- Weather: snow, drought (dried bank), frost (leaves straw at once).
- Doubts: the panicles appear at the boundary full-leaf → flowering; in the merged growth stages culm and leaves share one colour.

## miscanthus-grass (210 kB)
- Tissues as pampas with the miscanthus families. Parts: `stubble` (36/19/9 cut stalks, none at 1:500), `green-shoots` (0.3→1 in new-shoots, ×2.2 in leafing, cross-fade into the authored blades in full-foliage), `snow-crown`, `snow-blades`.
- The lower culms appear one by one hidden in the fountain during full-foliage; upper culms and panicles appear with flowering (the calendar has no emergence stage: worth adding "panicles emerging").
- Colours: green → yellow-streaked → golden-copper → buff straw; panicles purplish silver → silver white → cream → bleached.
- Doubt: the authored fountain is 0.9 m high, the calendar says 1.2 to 1.4 m.

## bamboo-clump (255 kB)
- Tissues: old-wood, old-leaves (culms 1 to 4), young-culms, young-branches, young-leaves (culms 5 and 6); the id prefixes are computed from the bones over asset and renditions; node marks bound by `strokes`. Ids without a number are named whole (`apex$`).
- Decision: the clump keeps six culms. Culms 5 and 6 are this year's: absent from old-leaf-shed (as if two old canes were thinned in late winter), `new-shoots` 0.2→1 at their feet, `young-canes` 0.3→1 along their axes, then the authored culms with bare branches and leaves unfolding 0→1 at half to full size.
- Leaf change: old leaves 0.95→0.68→0.86→1 with olive → yellowing → green; `fallen-leaves` on the bed (64/34/14, none at 1:500). The new leaf spears of the calendar are below any printable size and are not drawn.
- Weather: snow (`snow-bed`, `snow-branches` on old wood only, leaves loaded), drought and frost (leaves rolled: size 0.9 and 0.92).
- Doubts: the calendar does not say that canes are removed; without it the two new culms would have to vanish in summer. The asset alone has 3750 solids at 1:50, far above the 700 of the guide.

## Defects elsewhere (one line each)
- Habitat miscanthus-grass: no stage between full-foliage and flowering in which culms and panicles emerge.
- Brief "Speed" and my blocker g1-m03-572: exit 143 was the memory warden, not a pattern kill; the blocker can be closed.
- Assets pampas, reed, bamboo: blades and leaves are drawn at 1:50 with a dark 0.2 mm pen that hides the daylight colour of thin leaves; miscanthus, drawn without, shows its seasons far better.
