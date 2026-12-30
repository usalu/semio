# 🌿️ Report m06: black-locust, honey-locust, wisteria-pergola

Scripts: `scripts/m06/black-locust.ts`, `honey-locust.ts`, `wisteria-pergola.ts` (run with `node`, write the season file), shared `common.ts` (`crooked`, `recrooked`, `spurs`, `stalks`, `spines`, `loose`, `swatches`). Tools: `look.sh` (own fast look at any stage, scale, view without the engine, `CROP=x,y,size` for a detail: for shaping only, it is no proof), `schema.mjs` (the season schema with Ajv alone), `sheet.sh` and `check.sh` (clients of `render.sh`), `chain.sh` (runs a list of them one after the other).

STATUS: see the last section; it says what is proven and what is not.

## black-locust (Robinia pseudoacacia)

- Tissues: `sun-leaves`, `shade-leaves`, and three hidden ones: `racemes` (the asset's racemes stand upright inside the leaf clusters in every pose but `flowering`, bones `raceme-*` at 0° against 178°), `straight-limbs` (all `locust-bark-young`), `straight-leader` (`ld1..3` with the `ld1-ridge` strokes).
- Parts: `limbs` (every limb, side branch and the leader of the asset on its own bone between its own ends, bowed up to 20 cm and kinked), `twigs` (space colonisation, then kinked node by node, alternate end shoots), `spines` (paired, 1:50 only), `buds` (appear only at bud break, the winter buds are sunk under the leaf scars), `leaf-tufts`, `racemes` (hanging from the leaf axils of the outer shoots), `pods`, `stalks` (bare rachis after the leaflets fall), `litter`, `snow`.
- Scales: 1:50 all; 1:100 no spines and buds, racemes and pods as masses; 1:200 limbs, twigs, masses; 1:500 limbs, leaders, litter disc, snow; blossom at 1:500 is the paler crown colour `locust-leaf-bloom`.
- Courses: racemes come with the leaves in `leaf-out` and are white at its end; `flowering` runs white to spent and from all to a tenth, because a course is linear and cannot rise and fall inside one stage.

## honey-locust (Gleditsia triacanthos f. inermis)

- Tissues: `sun-leaves`, `shade-leaves`, hidden `straight-limbs` (all `honey-locust-bark-young`, replaced by gently crooked limbs; the blunt `br-*` ends are drawn out to a point).
- Parts: `limbs`, `twigs` (flat two-ranked zigzag sprays in the flat leaf clusters), `knobs` (swollen nodes; they turn green and swell in `bud-swell`), `leaf-tufts` (23 leaflets), `spikes` (greenish, shown from late `leaf-out` into `full-leaf`), `pods` (16 pairs only: most thornless forms fruit little), `stalks`, `litter`, `snow`.
- The calendar has no flowering stage; the spikes are barely visible and ride on `leaf-out` and `full-leaf`.
- Census: the asset alone has 467 solids at 1:50 (420 leaf lobes), so the leafed stages lie above 700.

## wisteria-pergola (Wisteria sinensis)

- Tissues: `leaves`, hidden `straight-leaders` (`leader-r`, `leader-x`) and hidden `racemes`: the asset draws 39 racemes as 13 hubs with three stacks of three polyhedra; no id rule makes a stack one organ, so a share or a size would pull them apart. Every raceme is now one organ on a spur, and the same organ is the tassel of `bud-swell` at a tenth to a third of its size.
- Parts: `leaders` (twisting), `arms` (seven arms across the rafters, through the places of the asset's raceme hubs), `spurs`, `buds`, `racemes`, `leaf-tufts`, `whips` (long twining summer shoots, cut back to under half in winter), `pods`, `stalks`, `petals` (lilac carpet), `litter`, `snow` (on rafters, beams, leaders, arms).
- Poses: `flowering-calm` → "Calm", `breezy`, `storm` → "Storm"; `flowering-night` left out (names the season).
- Scales: arms keep their true 28 to 14 mm at every scale and are slender lines from 1:100 on; spurs to 1:100; racemes hang from the arms at 1:200 and 1:500.

## Sources

- Robinia: NC State Extension Plant Toolbox, https://plants.ces.ncsu.edu/plants/robinia-pseudoacacia/ (paired spines beside each leaf scar, 7 to 23 leaflets, dark blue-green, yellow in autumn, pendant white racemes to 20 cm, flat purple-brown pods of 5 to 10 cm that persist through winter, brittle branches); Trees and Shrubs Online, https://www.treesandshrubsonline.org/articles/robinia/robinia-pseudoacacia; Silvics of North America, https://web.archive.org/web/2023/https://www.srs.fs.usda.gov/pubs/misc/ag_654/volume_2/robinia/pseudoacacia.htm.
- Gleditsia: NC State Extension, https://plants.ces.ncsu.edu/plants/gleditsia-triacanthos-f-inermis/ (shiny red-brown to greenish zigzag twigs with enlarged nodes, no end bud, 20 to 30 leaflets, late leaves, yellow early in autumn, greenish-yellow catkin-like flowers late May to June, pods 18 to 20 cm, most thornless cultivars fruitless); University of Connecticut Plant Database, https://plantdatabase.uconn.edu/detail.php?pid=194.
- Wisteria: NC State Extension, https://plants.ces.ncsu.edu/plants/wisteria-sinensis/ (brown-grey stems twining counterclockwise, 7 to 13 leaflets, racemes of 15 to 30 cm before the leaves fully emerge, flowers open almost simultaneously, velvety pods of 10 to 15 cm); Wikipedia (de), https://de.wikipedia.org/wiki/Chinesischer_Blauregen.
- Read from the pages on 2026-12-30: the three NC State pages. The zigzag shoots and sunken buds of Robinia, the flowering spurs and summer whips of Wisteria and the butter-yellow autumn colour are from the calendar descriptions of the habitat files and general dendrology, not from a page read today.

## Defects and gaps outside my files

- Check, `🔨️modules/🍂️season/🩺️check/🟦️.ts` line 176: each part is tested alone against the whole authored body, so litter (role `ground`) and organs on grown twigs fail, and `detachmentIssues` never runs. Reported as blocker `g1-m03-582`.
- A course is linear: blossom cannot rise and fall inside one stage. The calendars of black-locust and wisteria-pergola lack a stage after peak blossom (petal fall), honey-locust lacks a flowering stage.
- black-locust asset: racemes are upright inside the foliage in the default pose `calm`; summary says "sinuous leader", the leader solids are nearly straight.

## Proof

State at 03:30 on 2026-12-30. The three season files are written to the catalog, but they are NOT proven through the engine and no official sheet has been looked at. The render queue (`render.sh`) held 128 waiting jobs and worked on one for minutes when I stopped; blocker `g1-m03-587`.

Proven:

- Schema (Ajv, `schema.mjs`): all three catalog files `schema ok`.
- Reference rules (`rules.py`, own, not the engine): all three `rules ok`: every tissue in every stage, every look, weather, swatch, bone, region and pose exists, parts are shown, ids unique per scale, stages equal the calendar in id, order and title; no jump of share or size above 0.05 between the end of a stage and the begin of the next, the year round.
- Twigs on wood (`loose`, own): 0 loose twigs at every scale for all three plants (foot of every grown or crooked axis within 4 mm of another axis; wisteria 8 mm).
- Census at 1:50 (largest share of every course): black-locust 631 to 911, honey-locust 419 to 988, wisteria-pergola 275 to 461. Files 1.32 MB, 0.89 MB, 0.44 MB.
- One engine run early on (black-locust, older draft, `--static`): schema and reference rules passed; failures were only the per-part attachment rule (litter and organs, blocker `g1-m03-582`) and one bud of 9.9 mm, since enlarged to 10.5 mm.

Not proven, in order of risk:

1. No season preview seen for any plant. Everything was shaped with `look.ts`, which drops solids by its own hash, scales about the first point of a solid and draws hulls instead of outlines. Whether an arborist names species and month from the real sheets is open.
2. The per-stage attachment rule (`--attach`) has not run on the final files. Shrunken leaf masses in `leaf-out`, `flowering` and `leaf-fall` of black-locust (size 0.25 to 0.45 about the centre) may come off the twigs.
3. The size rule of the check on the final files (the feature became 0.2 mm on paper while I worked), the colour rule (`greyIssues`), and the full pipeline per stage.
4. honey-locust and black-locust leafed stages exceed 700 solids at 1:50.

Queued and still running when I stopped: `scripts/m06/chain.sh 🗑️generated/m06/list2.txt` (42 jobs, one at a time: `check --static --attach`, then all stages at 1:50 in four viewpoints, 1:100, 1:200, 1:500 in elevation and plan, snow, aquarell, full check, for the three catalog files). Its answers land in `🗑️generated/m06/chain.log`, the sheets in `🗑️generated/m06/<asset>-<view><scale>/`. Kill it with `pkill -f m06/chain.sh` if it is not wanted.

Known weaknesses seen in my own looks:

- black-locust: several twigs leave one fork side by side; a step in thickness where a grown leader continues a limb end of the asset; 120 racemes are few for a 20 m crown.
- honey-locust: thin twigs on stout limbs remain in places; the bare crown is a cross of four limbs in plan because the asset is.
- wisteria-pergola: in the side elevation the beam (2.55 to 2.75 m) hides most of the racemes, which hang from 2.9 to 2.6 m, as it hid those of the asset; the arms run nearly parallel.
