# 🌲️ Report m10: stone-pine, atlas-cedar, italian-cypress, english-yew

Scripts: `scripts/m10/<asset>.ts` (one a plant, `node <file> [draft.json]`), shared `scripts/m10/conifer.ts` (places on the true skin of the crown masses by ray casting, cones, candles, cushions, needle carpets, snow drifts, style swatches), `sketch.ts` / `sketch.sh` (2 s true-depth picture of masses and organs, any window and view), runners `run.sh`, `sheets.sh`, `submit.sh`, `static.sh` (all through `T/render.sh`), probes `inspect.ts`, `near.ts`, `spotcheck.ts`, `debug.ts`. Season files are in the catalog (`…/<asset>/🍂️season/🔣️.json`, 0.46 to 0.66 MB each).

Common decisions: evergreens keep every authored solid (share 1, size 1), so the authored drawings stay; the seasons are carried by organs on the skin of the masses and by colour courses of the sunlit tissue. Organs grow with `size` about `centre`: each is built so that its centre lies on the skin (candles and pollen cones are capsules half buried, cushions are half sunk), which keeps it attached at every eighth without a `base` pivot (my foliage is tissue, so the engine finds no wood to hang it on). Small organs that come in thousands (pollen tips, shoot tips, arils) are one solid a loose group of 4 to 10 copies (`repeat` about the normal), placed only where the skin looks into the open (`openM`), so 330 solids give about 2000 to 3300 visible organs. Multi-year cones never change place during the year: the young cone sits inside (pine, cypress) or 7.5 cm beside (cedar) the older one.

## stone-pine (Pinus pinea)

- Parts: `buds` (150, 1:50), `candles` (240 / 150 / 90 lines / none), `pollen-cones` (120 / 70), `conelets` (50, one solid with its shoot axis), `cones` and `cones-old` (60 / 44 / 36 enlarged / none), `old-needles` (80 / 40), `needle-litter` (9 / 7 / 3 / 1 patches), `snow` (96 / 90 / 82 / 30 drifts).
- Courses: winter dull → candles 14 % to full → flowering: candles green, pollen swells, old cones fall and show the green cone behind → summer: candles sink into the pads, cones 72 % to full → autumn: cones green to red-brown, old needles yellow, carpet grows. Drought: both needle tissues to yellowish grey-green plus old needles. No frost body (hardy to −12 °C, no typical mark).
- Census 1:50 (asset 204 solids): 553 to 743 a stage. Static check: 0 rule failures.
- Sources: Gymnosperm Database https://www.conifers.org/pi/Pinus_pinea.php (needles, cone 8–15 cm, three years), baumkunde.de https://www.baumkunde.de/Pinus_pinea/.

## atlas-cedar (Cedrus atlantica)

- Parts: `flush` (330 / 170), `pollen-cones` (300 solids / 150 lines), `cones` and `cones-young` (90 / 64 / 40 enlarged / none), `spindles` (50 / 30 lines), `old-needles` (70 / 36), `needle-litter`, `snow` (182 / 155 / 114 / 67 overlapping drifts on the plate tops).
- Courses: winter cones pale green → purplish; spring flush 25 % to full with lighter upper plates; summer flush darkens in, old needles yellow, young cones rise; autumn pollen cones grow pale green → buff, lower plates dusted; then ripe cones break up (share 1 → 0), spindles 40 % → all, young cones reach full size.
- The plates are bodies of revolution: the attachment rule measures on a mesh of at most 12 segments, up to 8.6 cm inside the drawn skin. `spots` therefore keeps a place only where both meshes agree (`flushM`), and cushions are centred on the coarse mesh.
- Census 1:50 (asset 50): 198 to 658. Static check: 0 rule failures before the flush was regrouped; see "Checks".
- Sources: Gymnosperm Database https://www.conifers.org/pi/Cedrus_atlantica.php, https://de.wikipedia.org/wiki/Atlas-Zeder.

## italian-cypress (Cupressus sempervirens 'Stricta')

- Parts: `pollen-cones` (330 / 180 tips), `shoot-tips` (330 / 180), `cones` and `cones-old` (90 / 56), `brown-sprays` (40 / 22), `snow` (7 / 4 / 4 / 9: the steep column holds little). Nothing but colour and snow at 1:200 and 1:500.
- Courses: winter closed pollen cones, cones brown → grey; flowering golden-olive column; new shoots lighter tips, small green cones where 30 % of the old grey ones go; summer tips darken in; autumn cones green → brown, brown inner sprays. Drought: brownish olive plus brown sprays. Frost: bronze.
- Census 1:50 (asset 37): 500 to 883 nominal (new-shoots counts falling pollen cones and growing tips at their largest share; never more than about 700 at one time). Static check: 0 rule failures.
- Sources: https://www.baumkunde.de/Cupressus_sempervirens/, https://en.wikipedia.org/wiki/Cupressus_sempervirens.

## english-yew (Taxus baccata)

- Parts: `pollen-cones` (340 / 180 rows under the shoots), `flush` (360 / 190), `arils` (330 / 180 dots for two or three), `old-needles` (60 / 32), `needle-litter`, `snow` (60 / 55 / 60 / 28).
- Courses: winter closed buds, last arils eaten (share 1 → 0); flowering cream pollen cones; new shoots yellow-green flush, lighter sunlit masses; summer green seeds 50 → 75 %, old needles yellow; autumn seeds → scarlet arils, buds set. Drought: yellowish olive. Frost: olive-brown.
- Doubt: the yew is dioecious; the tree shows pollen cones and arils, as the calendar describes the species. The provenance notes say so.
- Census 1:50 (asset 25): 372 to 770. Static check: 0 rule failures.
- Sources: https://de.wikipedia.org/wiki/Europ%C3%A4ische_Eibe, https://en.wikipedia.org/wiki/Taxus_baccata.

## Sheets looked at

- Engine sheets, 1:50 elevation, all stages: stone-pine (two rounds), atlas-cedar, italian-cypress. Fixed after looking: pine summer tint too light, old needles hung like fruit (now flat, duller, half sunk); cedar flush too weak at the rims (now rooted on the coarse mesh, grouped), old needles too yellow; cypress organs nearly all hidden (see first defect).
- Own true-depth sketches at 1:50 (`scripts/m10/sketch.sh`): cypress flowering and new shoots, yew new shoots and arils, pine flowering, cedar new shoots, cedar plan with snow. Fixed after looking: organs far too sparse on cypress and yew (groups, `openM`), cypress pollen ends enlarged to 5 cm, cedar snow patchy (more, overlapping drifts of varied size).
- Not looked at, because the render queue was reset for the central pass before my requests were served: english-yew engine sheets (its first sheet ran over 20 minutes on the server and I withdrew it), front, plan and axonometric at 1:50, all sheets at 1:100, 1:200, 1:500, snow, drought, frost, the style sheet. These remain to be judged from the central pictures.

## Checks

- `--static`: 0 rule failures for all four on the state before the last shaping round (groups, `openM`, snow density, cedar flush). The last round changed places and counts, not the construction; it is unchecked.
- `--static --attach` and the full pipeline run were queued and cancelled by the queue reset; none has run. Expect possible attachment findings on: cedar flush and old-needle cushions at plate rims (group copies about the normal on a sharp rim), yew aril groups in creases between masses.

## Defects and open points for others

- Engine, `🔨️modules/🍂️season/✏️drawing/🟦️.ts` `nearnessOf` / `interleave`: an added part sorts by the nearest box corner of solids, so an organ on the visible face of a large crown mass is drawn under the mass. On the cypress about 15 of 750 organs show in elevation; pine pads and cedar plates show the organs at their silhouettes only. Reported as blocker g1-m03-584. Until it is fixed the planar views of these four plants tell the season mostly by colour; the solids are right in the 3D model.
- Engine, `🩺️check/🟦️.ts` `SEASON_WORDS.de`: `reif` matches "St**reif**en" in the yew summary, so the check demands a summary; the season file repeats the asset summary unchanged.
- Engine, `🧲️attachment/🟦️.ts` `COARSE`: the attachment mesh of a revolve differs from the drawn one by up to 8.6 cm on a 5 m plate (atlas-cedar); a part that touches the drawn skin can fail.
- Engine, `🧱️body` pivot `base`: the attachment point is searched on solids of no tissue only; organs on foliage that is a tissue (all evergreens) get no base.
- Kit `featureOf` returns 0.15 mm, the validator measures 0.2 mm; `conifer.ts` carries its own.
- A dressed tissue takes one swatch in a style rendition (`swatchFor`), which flattens renditions that paint one material with several swatches (cedar, cypress) while a colour course runs.
- Calendars: atlas-cedar has no stage for the conelets' first winter and pine none for seed fall; not needed for the drawings.
- Rendering: direct runs were stopped (exit 143) until the render server existed; the queue then held over 120 jobs. Blocker g1-m03-576.
