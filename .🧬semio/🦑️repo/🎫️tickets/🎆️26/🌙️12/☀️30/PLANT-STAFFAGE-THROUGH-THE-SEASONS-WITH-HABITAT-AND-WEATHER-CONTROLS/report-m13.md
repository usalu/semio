# 🌴️ Report m13: windmill-palm, date-palm, banana-plant, tree-fern

Scripts: `scripts/m13/<asset>.ts` (one per plant, own numbers), `craft.ts` (lumps, quad-strip blades, prisms, snow on flat blades, carried solids, collars, ids and organ tags whose hash order is the order of growth), `common.ts` (calendar titles, swatches), `run.sh` (build, check, sheet through `T/render.sh`), `sheets.sh` (queues every sheet). Season files are published in `S/🗂️catalog/🌳️vegetation/<asset>/🍂️season/🔣️.json`.

State of proof (see "Open" for what the render queue still owes): file rules 0 failures for date-palm, banana-plant, tree-fern; windmill-palm only the known per-part false alarm (flowers and drupes sit on the separate stalk part, blocker g1-m03-569). Per-stage detachment (all eighths, all scales): 0 for all four. Full pipeline run windmill-palm (earlier draft): 6 states x 4 scales, 0 failed. Census at 1:50, largest stage: windmill 643, date 620, banana 306, fern 463 solids (limit about 700); files 417, 113, 371, 380 kB.

## windmill-palm (Trachycarpus fortunei), authored `new-leaves`

- Tissues: fans, spear, dead-fans. Parts: young-spears (2), panicle-stalks (4 panicles: sheathed stalk, 2 boat bracts, rachis, 9 branches), flowers (lumps on the branches), drupes, snow.
- Year: spears short in winter, lengthen and lighten in spring, shorten again after opening; stalks grow from the base outwards in `new-leaves` (ordered ids), flower masses swell bud-green to yellow, fade while drupes set green, turn yellowish, then bloomed blue-black; dry stalks stay through winter.
- Scales: 1:50 drupes single (12 a branch as two repeated solids on a spiral about a knobbly core); 1:100 strands; 1:200 one stalk and 3 masses a panicle; 1:500 one mass a panicle, no stalk, spears left out.
- Weather: snow slabs on every fan band flatter than 48 degrees and a crown cap; drought and frost recolour fans and stunt the spear.
- Decisions: female plant (dioecious); no fan opens, because a steady evergreen crown cannot shift leaf identity with fixed solids; one jump a year: the dry stalks are cut when the new ones start.
- Sources: habitat references `vt-trachycarpus` (https://dendro.cnre.vt.edu/dendrology/syllabus/factsheet.cfm?ID=1105), `pfaf-trachycarpus` (https://pfaf.org/user/Plant.aspx?LatinName=Trachycarpus+fortunei).

## date-palm (Phoenix dactylifera), authored `fruit-khalal`

- Tissues: fronds, spears, fruit-stalks, dates (strands, date beads, clusters; strokes bound). Parts: spathes (3 woody boats), flower-strands (3 brooms of 13 cream strands, each broom with its stalk one organ), stalk-stubs (2), snow.
- Year: cut stubs in winter; spathes push out under the lowest fronds and the brooms grow out of them; the two kept stalks hang with green dates that swell and yellow; khalal runs yellow to red; ripe turns dark brown, shrinks a little, strands thin; harvest (bunches cut) ends the year.
- Scales: strands single at 1:50 (1.6 cm) and 1:100 (7, thicker), one cream mass a broom at 1:200 and 1:500; spathes and stubs to 1:200.
- Decisions: the inflorescences were first set among the upper leaf bases and were completely hidden by the frond layers in elevation; they now leave the boot where the fruit stalks arch out. Two jumps the species allows: bunches appear full length at the begin of `fruit-green` (asset stalk and strands cannot grow together: separate organs), and the harvest.
- Sources: `zaid-2002` (https://www.fao.org/4/Y4360E/y4360e08.htm), `pfaf-phoenix` (https://pfaf.org/user/Plant.aspx?LatinName=Phoenix+dactylifera).

## banana-plant (Musa basjoo), authored `wind-torn`

- Tissues: blades (strokes `lf-`: tears and veins), cigar, sucker-leaves, dead-leaves, pseudostem, sheaths. Parts: entire-leaves (the nine leaves of the asset carried to their lower bone, one organ a leaf with a collar at the joint), collapsed-leaves (7 limp folded brown leaves), snow (caps on sheaths and suckers).
- Year: winter brown bundle on a brown-green stem with black sheath tops, cut away one by one; cigar and first paddles (0.35 to 1 m) in regrowth; leaf after leaf appears and grows entire to full size; `full-leaf` uses the asset blades at 0.985 to 1 so their tear marks stay away until `wind-torn`; frost-scorched yellows and browns.
- Scales: the leaf organs use the solids of each scale; rib pieces under the feature are declared slender, joint fillers left out.
- Decisions: no segment thinning anywhere (it left floating pieces); leaves cannot hang limp in `frost-scorched` (a pose, not a look); snow only on what stands all year; no inflorescence (rare in temperate gardens).
- Sources: `rhs-banana` (https://www.rhs.org.uk/plants/banana/growing-guide), `pfaf-musa` (https://pfaf.org/user/Plant.aspx?LatinName=Musa+basjoo).

## tree-fern (Dicksonia antarctica), authored `full-crown`

- Tissues: fronds (14), lowest-fronds (4), buds (asset crosiers), skirt. Parts: rising-crosiers (8 coiled brown stalks), unfurling-fronds (8 upright fronds with rolled tips, stalk and stepped blade one organ), dying-fronds (the 4 lowest fronds as whole organs), snow.
- Year: winter dull, lowest fronds yellow to brown and leave whole, one after the other; crosiers rise; each uncoils into a light green upright frond; in `full-crown` they arch into the umbrella one by one; `old-fronds` yellows the lowest tier.
- Scales: 8 crosiers at 1:50 and 1:100, 5 at 1:200, one brown knot at 1:500; frond blades with 15, 11, 7 stations, plain at 1:500.
- Decisions: the crown renews from above, so the lowest tier returns green at the begin of `full-crown` (the one jump); crosiers of 25 to 60 cm are hidden by the steep centre fronds in elevation and show in plan and axonometric; spore dots are below every feature.
- Sources: `rhs-tree-fern` (https://www.rhs.org.uk/plants/types/ferns/tree-ferns/growing-guide), `anbg-dicksonia` (https://anbg.gov.au/gnp/interns-2003/dicksonia-antarctica.html).

## Defects and limits found (not mine to edit)

- Season check, static rule: a part that hangs on another part is reported detached (g1-m03-569). `SEASON_WORDS.de` matches "winterhärteste" and "winterharten" (hardiness, not a season): summaries of windmill-palm and banana-plant are restated in the season file.
- Engine: a tissue organ is one asset solid, so a leaf of the asset cannot grow or leave as a whole; weather acts on tissues only, not on parts (entire banana leaves and young fern fronds ignore drought and frost).
- Depth: added shapes are sorted by the nearest box corner; anything inside a crown is painted over by the frond layers in elevation.
- Calendars: date-palm has no stage for the harvest; banana `frost-scorched` asks for limp leaves, which is a pose.

## Open

- Sheets looked at (all stages, 1:50, bare): windmill-palm elevation (3 rounds) and front; date-palm elevation (3 rounds, the last with winter and flowering only); banana-plant elevation (2 rounds) and plan; tree-fern elevation (2 rounds). Fixed from them: panicles too small and hidden, date inflorescences hidden, floating frond and leaf segments from thinning, banana leaves growing from a wrong pivot, fern flush too short to show.
- NOT looked at, because the render queue was reset by the coordinator for a central pass (my 45 queued sheets and 4 `--static --attach` checks were not answered): 1:50 front, plan, axonometric of date-palm and tree-fern, plan and axonometric of windmill-palm, front and axonometric of banana-plant; every sheet at 1:100, 1:200, 1:500; snow, drought, frost; any style. The date-palm flowering parts in their last position (lower, 28 cm from the axis, strands 1.6 cm) are unseen. `scripts/m13/sheets.sh <asset>…` queues exactly these.
- Full pipeline check not rerun on the final files of any plant (windmill-palm passed on an earlier draft; the final files passed the file rules and the per-stage detachment rule, the latter run with node on the check module before the rule against that came; that helper is deleted).
- Doubts to look for in the central pass: windmill drupes at 1:50 are 13 mm dots and read thin in `fruit-ripe`; banana `full-leaf` plan shows joint lines across three leaves (blades redrawn from the body at size 0.985 fall into different depth slices); collapsed banana leaves look stiff, like a closed umbrella; fern crosiers are invisible in elevation; snow slabs of all four plants and the 1:500 masses are unseen; swatches of the five styles are unseen.
