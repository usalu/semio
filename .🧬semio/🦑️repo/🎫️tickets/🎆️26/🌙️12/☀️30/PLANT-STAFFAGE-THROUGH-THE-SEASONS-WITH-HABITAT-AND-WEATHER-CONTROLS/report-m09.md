# 🌲️ Report m09: norway-spruce, scots-pine, european-larch, dawn-redwood

Scripts: `T/scripts/m09/<asset>.ts` (run with `node`, first argument a draft path), shared `lib.ts` (true surfaces of crown polyhedra as places, snow as a lifted copy of a tier, limb centre lines, swatches of the five styles), `sheet.sh` and `check.sh` (clients of `T/render.sh`). Drafts were written to `T/🗑️generated/m09/<asset>.json`.

STATE (see the last section): what is validated, what was looked at and what is not.

## norway-spruce (evergreen, 5 stages)

- Tissues: `sun-needles`, `shade-needles` (never thinned). Parts: `may-shoots` (tufts of five shoots on the needle surface, 384 / 244 / 106 / 0 at 1:50 / 100 / 200 / 500), `pollen-cones` (100 at 1:50 only), `conelets` (45 / 36), `cones` and `old-cones` (45 / 36 / 24, the old ones a few millimetres larger at the same places, so the stage change shows nothing), `snow` (the tier itself lifted 9 to 30 cm and drawn in 8 %, caps on the sprays).
- Decisions: buds (5 mm) are below the printable feature at every scale; at 1:500 only the needle colour carries the year. Needle colour runs winter-dull, May-light (sun and shade), summer, yellow-brown inner needles at cone ripeness.
- Weather: snow, drought (needles redden, 7 to 15 % of the sprays go). No frost body: a late frost browns the May shoots, which are a part, and weather can only change tissues or add parts in every stage.
- Census 1:50 (largest shares): winter-rest 207, flowering 352, new-shoots 781, full-foliage 618, cones-ripe 207; file 1.39 MB.
- Sources: https://de.wikipedia.org/wiki/Gemeine_Fichte, https://www.baumkunde.de/Picea_abies/ (the references of the habitat file).

## scots-pine (evergreen, 5 stages)

- Tissues: `sun-needles`, `shade-needles`, with the 28 marks without material bound by exact `strokes` prefixes (`pl-…-arcs`, `-leaves`, `-fine`) per plate. Parts: `candles` (clusters of three, 287 / 163 / 93 / 0), `pollen-cones` (106 / 60), `cones` and `old-cones` (37 / 30 / 13), `shed-needles` (tan brushes under the plates, 109 / 75 / 81), `snow` (a cap on each of the 122 needle masses).
- Decisions: the red female conelets (5 mm) are below the printable feature at every scale. Candles and May shoots run as far into the needle mass as out of it and are sized about their centre, so they rise out of the surface and stay attached at every eighth.
- Weather: snow, drought. Census 1:50: winter-rest 350, candles 528, flowering 634, full-foliage 671, needle-shed 350; file 0.43 MB.
- Sources: https://de.wikipedia.org/wiki/Waldkiefer, https://www.baumkunde.de/Pinus_sylvestris/, https://blumwald.thuenen.de/en/level-ii/auswertungen/phenology.

## european-larch (deciduous, 7 stages)

- The asset has no branches, only needled storeys. Parts: `branches` (a whorl under every storey along its real surface, sagging, turned up into the tip masses; 123 / 84 / 84 / 82), `long-shoots` (combs of plumb straw-yellow shoots as stepped solids and one branchlet per spray; 236 / 139 / 78 / 0), `needle-garlands` (the tufts of a long shoot as one soft garland; same counts), `pollen-cones`, `conelets`, `young-cones`, `old-cones`, `litter` (patches, a needle cannot be printed), `snow` (ridges on the branches only, so it is right bare and leafed).
- Decisions: short shoots (4 to 6 mm) and the first needle tips are below the printable feature (10 mm at 1:50) at every scale. In needle-flush the garlands grow first and the storeys come in over the stage; under the full storeys only 30 % of the bare long shoots stay.
- Weather: snow, drought, frost (young needles browned). Census 1:50: dormant 452, flowering 542, needle-flush 918 (largest shares; about 740 at any one moment), full-needle 632; file 0.64 MB.
- Sources: https://en.wikipedia.org/wiki/Larix_decidua, https://de.wikipedia.org/wiki/Europ%C3%A4ische_L%C3%A4rche, https://www.baumkunde.de/Larix_decidua/, https://www.waldwissen.net/de/lebensraum-wald/baeume-und-waldpflanzen/nadelbaeume/die-laerche.

## dawn-redwood (deciduous, 5 stages)

- Parts: `twigs` (grown with the kit per tier from the limbs into the spray masses, opposite pairs behind the ends; 352 / 157 / 46 / 22), `pollen-tassels` (46 / 30), `cones` (round, on stalks; 60 / 40), `feathers` (opposite branchlets as sheets with the feather outline; 200 / 150 pairs, masses at 1:200), `litter` (whole branchlets), `snow`.
- Decisions: the kit reads a curved limb polyhedron as the long axis of its box (radius up to 1.3 m for a 10 cm limb); `lib.ts` `axisOf` gives the script the true centre lines. The branch budget is shared out per tier, else the long branches of the lowest tiers take all. Buds (3 to 5 mm) are below the printable feature.
- Weather: snow, drought, frost. Census 1:50: dormant 598, leafing-out 769, full-leaf 548, autumn-colour 548, leaf-fall 839 (largest shares); file 1.14 MB.
- Autumn: one blend per stage, so the colour runs yellow-green to copper and misses the pure salmon pink in between.
- Sources: https://de.wikipedia.org/wiki/Urweltmammutbaum, https://www.conifers.org/cu/Metasequoia.php.

## Defects found (not edited)

- `S/🔨️modules/🍂️season/✏️drawing/🟦️.ts`, the sorting of added shapes by the nearest point of a solid (about lines 85 to 109): a part solid on the surface of a large authored mass is drawn under that mass in elevation, front and plan. May shoots, candles, pollen cones and conelets of the evergreens therefore show only along the outline; the needle colour of the stage carries the rest.
- `T/scripts/kit/🟦️.ts` `woodOf`: a polyhedron limb becomes the long axis of its bounding box with the box as radius (dawn-redwood `wood-branch-2-4`: 1.30 m).
- `T/scripts/kit/sketch.ts` draws neither revolve stems nor the copies of a `repeat`.
- Weather bodies cannot depend on the stage: frost on spruce May shoots and snow caps on deciduous storeys cannot be authored.

## State

- In the catalog: `norway-spruce/🍂️season/🔣️.json` and `scots-pine/🍂️season/🔣️.json`. Both: `--static --attach` with 0 rule failures (logs `🗑️generated/m09/norway-spruce-check2.txt`, `scots-pine-check2.txt`).
- NOT in the catalog, drafts only (`🗑️generated/m09/european-larch.json`, `dawn-redwood.json`; `node T/scripts/m09/<asset>.ts` without an argument installs them):
  - european-larch: the last finished check (`european-larch-check3.txt`) had 0 file-rule failures and 48 detachment lines, all of them storey sprays and tips left hanging in needle-flush and needle-fall when their storey disc is thinned away first. The script was changed since (branch ends and spray branchlets now end at the centroid of their tip and spray masses); this is not verified.
  - dawn-redwood: the last finished check (log not kept) had 6 file-rule failures of the kind the modelling guide names (tassels, cones, feathers on grown twigs outside the authored masses, tested part by part) and 0 detachment lines; organs were since moved from the paired ends to the grown branches only, not verified.
- Looked at: ONE real sheet, norway-spruce 1:50 elevation with flowering, new-shoots, cones-ripe (before the last colour change), and kit sketches of the larch and redwood wood (elevation, front). None of the other sheets of the modeller brief (four viewpoints, 1:100 to 1:500, plan, style, snow) exists for any of the four plants: step 7 is open for all four.
- Why: direct runs were stopped by the memory warden (blocker g1-m03-577), the slot queue starved, and the ticket render server took no jobs and then disappeared (blockers g1-m03-588, g1-m03-602). My queued jobs (larch, redwood, pine, spruce sheets at 1:50 elevation, larch and redwood checks) still wait in the render queue and write into `🗑️generated/m09/` when a server returns.
- Doubts to settle on the sheets: whether the larch whorls read as too umbrella-like (branches follow the cone of the storey), the density of the combs, the size of the pine candle clusters, the redwood twigs of the upper tiers, every colour.
