# 🌳️ Report m01: European beech, English oak, red oak

Scripts: `scripts/m01/` (`european-beech.ts`, `english-oak.ts`, `red-oak.ts`, `lib.ts`; `run.sh <asset> [out.json]` writes a season, `sketch.sh` draws the wood, `sheet.sh` and `check.sh` go through `render.sh`). Drafts were written to `🗑️generated/m01/{beech,oak,red}.json`.

## Status (03:45): files written, NOT validated, NOT looked at as sheets

- Season files are in the catalog for all three plants (`…/<asset>/🍂️season/🔣️.json`: beech 1883 kB, English oak 1200 kB, red oak 1089 kB).
- **No full check and no attach check has passed or failed for the final files**: my requests waited in the render queue until it was reset by the coordinator. The only validator output I have is one `--static` run of an earlier beech draft: schema, materials, swatches, tissues and stages raised nothing; it listed the known per-part attachment rule (organs on twig parts, litter) and one bud of 9.9 mm, since replaced by slender buds. English oak and red oak have never been through the validator.
- **No sheet of the real preview was seen.** Everything was judged on my wood sketcher only (1:50 elevation of all three, 1:200 of both oaks, wood and buds only). Leaves, tufts, catkins, fruit, litter, snow, colours, courses between stages, the coarse scales of beech, plan, front and axonometric views and the styles are unseen.
- Census 1:50 (solids, largest per stage): beech dormant 1039, leaf-out 1415, full-leaf 1059, leaf-fall 1471; English oak dormant 840, flowering 1117, full-leaf 986; red oak dormant 743, flowering 961, full-leaf 917. 1:100: beech 652 to 1129, English oak 479 to 652, red oak 305 to 565.

Likely findings of the central pass, in the order I would look: (1) organs detached where a stage thins `sprays`, `end-shoots` or `twigs` under organs that sit on them (beech leaf-out to autumn, red oak `twigs` at 0.5 in summer); (2) tissues that share one material and split by `ids` (all three plants) and `regions` given only on the shade tissue; (3) the slender beech buds; (4) too many solids.


## Shared findings

- **Kit, real defect (not edited, worked around in `lib.ts`)**: `woodOf` in `scripts/kit/🟦️.ts` reads a polyhedron limb as the long axis of its box with the box half-width as radius (beech `t1-4`: radius 1.85 m). Beech and English oak have all limbs as polyhedra. `tubed(plant)` cuts every polyhedron square to its principal axis and returns the true centre line and radii; `grow`, `snow` and the sketcher then work. The kit sketcher skips polyhedra too; `scripts/m01/sketch.ts` draws them.
- **Solids per stage at 1:50 are above 700** for beech and English oak. The assets alone have 922 (beech) and 520 (oak) solids in summer; see the census below.
- Machine: generators were terminated (exit 143) five times before the render server existed; grown wood is therefore kept between runs (`kept` in `lib.ts`, cache in `🗑️generated/m01/cache`, left in place for the callback). With the cache a generator needs 0.5 s of CPU and 230 MB, the beech without it 5 s and 330 MB; `run.sh` starts them directly.

## european-beech

- Tissues: sun leaf clusters in four tiers by id (`lobe-0…` skirt, `lobe-1…`, `lobe-2…`, `lobe-3/4…` dome), shade clusters, and `sticks` (`tw-`, the 367 straight sticks of even thickness, hidden in every stage).
- Parts: `shoots` (one swept, tapered long shoot on the course of every stick, run on to the far side of its leaf cluster, low ones sagging with lifted ends), `sprays` (250 side shoots grown from the shoots into the clusters), `buds` (true 24 by 3 mm spindles, slender), `kept-leaves` (tan dead leaves on shoots below 7 m), `leaf-tufts`, `tassels` (male flowers), `cupules`, `litter`, `snow`.
- Decisions: leaves flush from the skirt upwards, colour and fall from the dome downwards (tiers), buds only at 1:50, sprays at 1:50 and 1:100, kept leaves as masses at 1:200 and 1:500.
- Weather: snow, drought (scorch from the top), frost (young leaves, worst low).
- Doubts: the feet of the shoots are set back along their limb by up to 1.6 m so that they do not leave a limb end from one point, some fans remain; the lowest shoots still stand as near-vertical lines under the skirt; bud scales on the ground in leaf-out are below the printable size and left out; a mast year is not a calendar stage (the asset has a `mast-year` pose).

## english-oak

- Tissues: sun clusters in three patch groups by limb (`leaves-a/b/c`, so that autumn comes patchily), shade clusters. No wood is hidden: the asset's branches and twigs are real tapered wood.
- Parts: `twigs` (240 crooked twigs grown at up to 45° of turn a metre), `end-shoots` (crowded short shoots behind the ends), `buds` (the cluster of end buds as one knob), `kept-leaves`, `leaf-tufts` (lobed leaves in rosettes), `catkins`, `acorns` (nut, cup and 5.5 cm stalk as one organ), `litter`, `snow`.
- Doubts: the limbs of the asset are fairly straight herringbones, so the bare crown is less gnarled than an old oak; Lammas shoots are not modelled (no stage).

## red-oak

- Tissues: sun clusters in three tiers by limb number (low 1–5, mid 6–10, top 11–14 and the top), shade clusters.
- Parts: `twigs` (300 stout branches held to 12° of turn a metre, ends lifted), `end-shoots`, `buds` (pointed knob), `acornlets` (last year's set acorns on the bare twigs), `kept-leaves`, `leaf-tufts` and litter with an own bristle-lobed blade (`bristleLeaf`), `catkins` (8.5 cm), `acorns` (nut in a flat cup, stalkless, on the places of the acornlets), `snow`.
- `summary` is given: the asset summary says "in full leaf".
- Doubts: the calendar has no `fruit-green` stage, so the acornlets swell during `full-leaf`.

## Sources

| id | citation | url |
|---|---|---|
| wiki-fagus-sylvatica | Wikipedia. Fagus sylvatica (buds 15–30 mm by 2–3 mm, smooth silver-grey bark, dead leaves kept on low branches of mature trees, sensitive to spring frost and drought). | https://en.wikipedia.org/wiki/Fagus_sylvatica |
| baumkunde-fagus | baumkunde.de. Rotbuche, Fagus sylvatica (leaves 5–10 cm, silky when young, flowers with the leaves, beechnuts 2 cm). | https://www.baumkunde.de/Fagus_sylvatica/ |
| baumkunde-robur | baumkunde.de. Stieleiche, Quercus robur (leaves 7–12 cm with 5–7 round lobes, catkins 2–4 cm at the base of the long shoots, acorns on stalks of 4–6 cm, yellow to brown autumn). | https://www.baumkunde.de/Quercus_robur/ |
| wt-english-oak | Woodland Trust. English oak (rounded buds in clusters, acorns 2–2.5 cm on long stalks, broad spreading crown). | https://www.woodlandtrust.org.uk/trees-woods-and-wildlife/british-trees/a-z-of-british-trees/english-oak/ |
| baumkunde-rubra | baumkunde.de. Rot-Eiche, Quercus rubra (leaves 10–25 cm, acorns 2–3 cm short-stalked in a flat cup, round high crown, red on young and brownish on old trees). | https://www.baumkunde.de/Quercus_rubra/ |
| wiki-quercus-rubra | Wikipedia. Quercus rubra (buds red-brown, ovate, acute, 6 mm; stout branches; acorns ripen in the second season in a saucer cup). | https://en.wikipedia.org/wiki/Quercus_rubra |
| muenster-red-oak | Universität Münster, Kleine Baumschule. Roteiche (acorns tiny in the first year, ripe in the second; red to orange on young trees, yellow to brown on old ones). | https://www.uni-muenster.de/KleineBaumschule/roteiche.html |

Sources disagree on the red oak's autumn colour of older trees (red against brownish); the habitat calendar ("deep red, scarlet and orange-brown; some crowns stay yellow-brown") is followed with red in the top and orange-brown low and inside. Sizes not named here come from the habitat calendars. The courses "beech flushes from the low crown upwards" and "colours from the top and outside inwards" follow the calendar text and common forestry knowledge, without a page checked for them.
