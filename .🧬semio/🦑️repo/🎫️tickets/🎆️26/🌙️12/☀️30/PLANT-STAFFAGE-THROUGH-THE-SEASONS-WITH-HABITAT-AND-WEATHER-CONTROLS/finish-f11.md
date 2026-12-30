# 🏁️ Finisher f11: hosta-clump, potted-monstera, fiddle-leaf-fig, snake-plant, bamboo-clump

Generators: `scripts/m17/{hosta-clump,potted-monstera,fiddle-leaf-fig,snake-plant}.ts`, `scripts/m16/bamboo-clump.ts`. Sheets: `🗑️generated/proof/<asset>-{A,B,C}.png` (all three looked at for every plant after the last change, B and C also cropped).

Shared change (`scripts/m17/lib.ts`): `idsOf(plant, materials, holds)` names a tissue by the whole ids of its solids over the asset **and all five style renditions** at every scale (chosen by bone), `disjoint` refuses overlapping tissues. Before, tissues named asset ids only (`blade-07`), so a rendition whose solids are called `heart-07`, `spoon-07`, `low-east` … kept its summer look in every stage and `seasonedRendition` refused some tiles (hosta flowering aquarell: "names the solid heart-08"). With the tissues named over the renditions that tile is drawn. This is the data side of the f08 line in `engine-findings.md`.

## hosta-clump (373 kB)
- **Collapse by pose**: `autumn-yellow` has `pose: "autumn-collapse"` (the authored blades themselves lie on the soil, butter yellow → ochre, dry scapes with capsules standing above); the frost weather body has the same pose instead of the added flat leaves. The copies `leaf-remains` are now only the dormant stage (ochre → straw, thinning).
- Scapes: were slender rods cut off at 0.4 m with a hidden rachis inside; now three pieces of one organ from the crown (printable: 10 / 20 / 40 mm), so the piece in the mound is hidden by the leaves and the scape still stands on the ground when the leaves collapse. Flowers and capsules sit in the scape (no rachis). Capsules 3 cm as the calendar says. Scapes stay whole in autumn (capsules hung in the air when a scape left: 6 detached before).
- Shoots: were mid grey (purple and blue-green blended); now two parts, four blue-green rolls of 16 to 20 cm and eight purplish sheaths beside them, stout (28 to 34 mm). The sheaths dry away under the unfurling leaves.
- Unfurling: young leaves 0.5 → 1 (0.25 m at mid stage, about 0.33 m at the end; was 0.6 → 1.3 = 0.44 m against the calendar's 0.3 m).
- Dormant: bud scales are their own tissue (hidden at rest; `shoot-1-scale-1` hung detached at size 0.55). Snow drift raised to 8 cm and 0.84 m so that it covers the remains and the buds.
- Flower colour a little more lilac (`#ddd3ea`).
- Check: `rule findings: 0`, `detached at 1:50: 0`. Census 1:50: 18 / 35 / 44 / 628 / 672 / 656 / 656 (asset 616).
- Not perfect: (1) seed-capsules → autumn-yellow is a jump of pose (standing → collapsed at once), unfurling → full-leaf a jump from the 0.33 m young leaves to the authored mound of 0.62 m: a pose has no course within a stage, and blades cannot shrink leaf by leaf (every blade is 22 solids, each its own organ). (2) 1:100 and 1:200: the scape is drawn in front of the heart blades (no hidden-twig removal there), at 1:200 the scape is a solid only from 0.28 m up (so that it does not cross the whole mound, yet still meets the collapsed leaves) and its 40 mm half covers the raceme. (3) 1:500 autumn changes colour only (that scale's pose does not collapse). (4) The unfurling leaves read as a fan of spades rather than cupped shells in the side view.

## potted-monstera (39 kB)
- Tissues over the renditions (aerial roots also in the aquarell material `coir`); drought weather has `pose: "drought-wilted"` (petioles sink, blades hang, dull olive, lowest leaf yellow).
- Otherwise as m17 left it; all stages match the calendar (9 leaves in winter, spear, half-unrolled yellow-green blade, entire lighter leaf, lowest leaf yellowing with brown tip).
- Check: `rule findings: 0`, `detached at 1:50: 0`. Census 1:50: 25 to 29.
- Not perfect: winter-rest → growth-resumes is the conveyor jump m17 describes (lowest leaf back, new leaf small again). In manga the yellowing leaf has the same tone as the others.

## fiddle-leaf-fig (45 kB)
- Tissues over the renditions; drought weather has `pose: "drought-drooping"`; `ficus-yellow` a little more yellow-brown (`#b8963f`).
- Check: `rule findings: 0`, `detached at 1:50: 0`. Census 1:50: 50 to 55.
- Not perfect: growth-resumes → bud-break is the conveyor jump (two lowest leaves back, flush small again). In drought a dropped leaf leaves its petiole behind.

## snake-plant (16 kB)
- Leaf tissue named by bone over the renditions (the futuristic glaze ring has the leaf material and is no leaf); drought weather has `pose: "drought-stressed"` (blades splay).
- Tried `girth` 0.9 for the "slightly leaner" winter blades and 0.86 in drought: blades vanished and their band strokes hung in the air (see `engine-findings.md`, f11); taken out again, the leaner blades are not drawn.
- Check: `rule findings: 0`, `detached at 1:50: 0`. Census 1:50: 13 to 16.
- Not perfect: in the plan of winter-rest and growth-resumes the rings of the compost surface are not drawn while the compost is dressed dry.

## bamboo-clump (326 kB)
- Leaf change varied within the crown: the old foliage is two tissues, split by a hash of the id over asset and renditions. `old-leaves` (two thirds) stays green; `shed-leaves` (one third) yellows (`#b5a652`) and falls 0.95 → 0.05 in old-leaf-shed, comes back bright green in shooting and culm-extension ("old canopy full again"). Before, the whole canopy was tinted olive-yellow and thinned.
- Shoots and canes keep their girth while they lengthen (`girth` course against the `size` course): a shoot of 25 cm is as stout as one of 1 m, a cane is as thick at 0.9 m as at 3 m. Before they grew like a balloon.
- Young leaves 0.6 → 1 in the first half of new-foliage (one leaf hung detached at 0.75 when it appeared in the second half).
- Check (07:56, after the last change): `rule findings: 0`, `detached at 1:50: 0` (the run before had 3 schema findings, girth 5 above the limit of 4, and one detached leaf: both fixed). Census 1:50: 3750 / 2683 / 2436 / 2768 / 3765 / 3750, of which parts at most 66. In aquarell the leaf change now shows as one ochre fan among green ones instead of an all-ochre clump.
- Not perfect: at 1:50 the dark 0.2 mm pen of the asset's leaves swallows most of the seasonal colour (m16's note stands); the asset alone has 3750 solids at 1:50. The new leaf spears of old-leaf-shed are not drawn (below any printable size).
