# 🍏️ Report m07: apple-tree, crab-apple, hawthorn, rowan

Season files written to `S/🗂️catalog/🌳️vegetation/<asset>/🍂️season/🔣️.json` by `T/scripts/<asset>.ts` (shared helpers `T/scripts/m07/lib.ts`). Status of proof at the end: read it first.

## Shared decisions

- **Two wood parts.** Grown wood that lies wholly inside the leaf lobes (`twigs`, every station within 0.62 of a crown mass) stays all year; the rest (`bare-twigs`) is shown only while the crown is open. The first sheet of the apple showed forty sticks drawn in front of the summer crown; with the split the authored summer stage is the asset again.
- **Garlands** (`lib.garland`): blossom, bud knots, leaf rosettes and late fruit are strung along stretches of twig, five to ten organs a solid. One cluster a place gave 110 dots of 0.7 mm on a bare tree; a cluster is now one dome of 9 cm (single flowers are all outline at 1:50), 150 stretches give some 900 clusters at 750 solids.
- **Blossom of the species that flower in leaf** (hawthorn, rowan) lies on the outer faces of the crown masses (`lib.onMasses`, exact ellipsoid point and normal, sunk 3 cm). It needs its lobes at full share and size, so the lobes are complete at the end of leaf-out and autumn colour of the hawthorn runs without thinning.
- **Crown split in two tissues** by solid id (upper rings and top / lower rings and skirt): the upper crown turns and thins first.
- `lib.rooted` drops grown twigs whose parent fell to the loft budget (kit defect, see below); `lib.marks` binds the leaf marks and crown arcs without material to the leaf tissue.
- Courses: blossom is full at the begin of the flowering stage (opening by size and colour) and thins to a rest that goes in the next stage, because a linear course cannot rise and fall inside one stage.

## Plants

**apple-tree** (Malus domestica). Parts: twigs, bare-twigs (190 branches, 14 upright year shoots, 115 kinked spurs that swell into the flower bud), flower-buds, flowers, rosettes, late-fruit (on the asset's fruiting branches), windfalls, petals, litter, snow. Scales: 1:50 as said; 1:100 same wood at 20 mm, 90 spurs; 1:200 branches at 40 mm, no spurs, garlands of 16 cm domes; 1:500 limbs at 100 mm, five domes a metre. Census 1:50: dormant 388, bud-burst 578, flowering 753, full-leaf 732, fruit-green 296, fruit-ripe 302, autumn 332, leaf-fall 506; 673 kB. Doubt: the asset's apples are 8 cm, the calendar's green fruit 4 to 6 cm: the fruit tissue runs 0.4 to 0.75 in `fruit-green`, so the authored stage shows smaller fruit than the asset.

**crab-apple** (Malus sylvestris). As the apple, finer and denser (170 branches, side shoots near the ends, 85 stiff short shoots tapering to a thorn), late fruit as garlands of 3 cm crab apples on the bare wood, 200 windfalls. Census 1:50: 437, 563, 717, 802 (fruit-green, peak of two courses that never meet), 347, 373, 598; 751 kB.

**hawthorn** (Crataegus monogyna). Parts: twigs, bare-twigs (170 branches, side shoots, 90 thorn shoots), leaf-tufts, corymbs (up to 300 patches of 38 cm on the dome, 1:500 30 patches of 1 m), haws (rings of nine knots on the dome), late-haws (garlands on the twigs, into winter), litter, snow. True thorns (1 to 2.5 cm) and buds (2 mm) are below the feature at every scale; drawn are thorn-tipped short shoots. Census 1:50: 429, 635, 508, 698, 462, 584, 676; 757 kB. Doubt: the haws on the dome leave at the begin of leaf fall in one step (their lobes go), the haws on the twigs are already there.

**rowan** (Sorbus aucuparia). Parts: twigs, bare-twigs (150 ascending branches turned up at the ends, one or two stout side shoots), buds (16 by 11 mm, 120), leaf-tufts (four pinnate leaves standing steeply), corymbs (up to 130 plates of 15 cm on the lobes), late-berries (22 hanging corymbs inside the crown), litter, snow. Berries are the asset's 39 corymbs as a tissue: green and small, then ripe, half stripped in autumn. Census 1:50: 427, 626, 272, 311, 210, 288, 581; 599 kB.

Weather: snow on all four (ridges on wood, leaves whiten), drought on all four, frost on apple and crab apple (blossom and young leaves browned, fruit set thinned).

## Proof

- Generators run clean; `T/scripts/m07/schema.py` (tissue overlap and cover, materials, swatches, parts shown, colours; jsonschema is not installed for the system python, so no schema run): 4 of 4 ok.
- `check --static` of an earlier apple file (before the wood split): only the known "touch neither the plant nor an attached part" lines for organs on the twigs part and for ground parts (litter, petals, windfalls), 18 lines, no other rule.
- **Not done: the engine check and the sheets of the final files.** The render queue stood from 03:10 to about 03:25 (blocker g1-m03-586) and is since blocked by its first job, which kills the server every 50 s and returns to the front (g1-m03-593); 128 jobs wait. Still queued from me, answers land in `T/🗑️generated/m07/`: `apple-e3` (apple 1:50 elevation, four stages) and `check-crab.log`, `check-haw.log`, `check-rowan2.log` (`--static` on the drafts, same content as the catalog files). Looked at with the engine: apple 1:50 elevation, dormant, flowering, fruit-green, twice (before the garlands and the wood split). Everything else was judged on my own rough pictures (`m07/sketch.ts` wood in three views, `m07/stage.ts` stages in elevation and plan without outlines or hidden lines): all four bare crowns, apple 5 stages, hawthorn 5, rowan 4, crab apple wood only. Not looked at: front and axonometric, 1:100 to 1:500, snow, styles.

## Open points

1. Run `render.sh check --asset <id>` for the four files; expected: the known static lines, and possibly floaters while `bare-twigs` leaves in crab-apple `fruit-green` (course 1 to 0 with rosettes on it). If so, set both to 1 there and to 0 in `fruit-ripe`, as the apple does.
2. Bare crowns: the kit grows towards crown masses that form a shell, so hawthorn and crab apple keep long thin strands along the dome and a thin middle; rowan and apple are better.
3. Kit: `grow` returns branches whose parent was dropped by `lofts` or `minLengthM` (floating arcs in the first apple sheet); `lib.rooted` filters them, the kit should.
4. Engine: the static attachment rule tests each part alone and has no exemption for the role `ground`.
5. Calendar: none of the four has a stage for petal fall; the apple's `full-leaf` (about seven weeks) begins with it.

## Sources

Botanical facts are those of the habitat calendars and their references, no page was fetched by me:

| id | citation | url |
|---|---|---|
| ncsu-malus-domestica | North Carolina State University Extension, Plant Toolbox: Malus domestica | https://plants.ces.ncsu.edu/plants/malus-domestica/ |
| wikipedia-malus-sylvestris | Wikipedia (en): Malus sylvestris | https://en.wikipedia.org/wiki/Malus_sylvestris |
| tso-crab | Trees and Shrubs Online, Malus sylvestris | http://www.treesandshrubsonline.org/articles/malus/malus-sylvestris/ |
| uconn-crataegus | University of Connecticut Plant Database: Crataegus monogyna | https://plantdatabase.uconn.edu/detail.php?pid=149 |
| wikipedia-crataegus-monogyna | Wikipedia (en): Crataegus monogyna | https://en.wikipedia.org/wiki/Crataegus_monogyna |
| landcare-hawthorn | Flora of New Zealand (Landcare Research), Crataegus monogyna | https://floraseries.landcareresearch.co.nz/taxa/1b9ecaed-4344-4e5b-b52c-851c2711ba33 |
| wikipedia-sorbus-aucuparia | Wikipedia (en): Sorbus aucuparia | https://en.wikipedia.org/wiki/Sorbus_aucuparia |
| waldwissen-rowan | waldwissen.net, The rowan in Switzerland | https://www.waldwissen.net/en/forest-ecology/forest-plants/deciduous/the-rowan-in-switzerland |

Without a source and from general knowledge only: spurs and upright year shoots of the orchard apple, thorn-tipped short shoots of crab apple and hawthorn, the order in which the crowns colour (upper first), all colours.
