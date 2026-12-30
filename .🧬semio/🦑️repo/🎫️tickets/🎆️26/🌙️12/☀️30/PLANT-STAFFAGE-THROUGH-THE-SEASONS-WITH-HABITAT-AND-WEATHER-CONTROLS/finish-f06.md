# 🏁️ Finish f06: european-larch, dawn-redwood, norway-spruce, scots-pine, stone-pine, atlas-cedar

Generators: `scripts/m09/<asset>.ts` (larch, redwood, spruce, Scots pine), `scripts/m10/<asset>.ts` (stone pine, cedar). Helpers of this pass: `scripts/f06/crop.mjs` (enlarged crops of proof tiles), `scripts/f06/chain.sh` (proofs one after the other). Sheets: `🗑️generated/proof/<asset>-A|B|C.png`.

What holds for all six: organs half sunk in a crown mass are drawn only where the mass turns its face to the view, so organs now also sit on the flanks; a snow body that wraps a mass is drawn under it (engine-findings.md), so snow is many flat drifts on the upward faces. The proof tiles show a 20 to 30 m tree at about 37 px a metre: a 10 cm organ is 4 px, single cones and candles are at the limit of the picture, not of the model.

## scots-pine

- Changed: candles and pollen clusters on the flanks of the plates as well as on top (353 clusters of three, 13 cm, 22 mm thick; before 287 on top only, of which the side view showed a handful); the flowering stage dresses both needle tissues, which keeps the authored arcs and needle marks of the plates (they vanished in elevation and plan); snow as 309 drifts on the upward faces of every plate (before: caps as large as the pads, drawn on four of nine plates); the inner-needle tint of autumn and winter is greener (#5c6c53), the tan brushes under the plates carry the shed.
- Also: drought keeps every plate and draws it in instead of dropping plates by share.
- Check: rule findings 0, detached at 1:50 0 (last run after the drought change). Solids 1:50: 350 to 762 a stage (asset 204); file 0.57 MB.
- Looked at: A (all five stages, crops of candles and flowering at 1.5 times), B (four axonometrics, four plans, front, snow, drought), C (1:100, 1:200, 1:500).
- Not perfect: candles are pale ticks of 3 to 5 px, the stage reads by them only close up; the red conelets stay below the printable feature; aquarell and manga tiles are refused by the engine (rendition names other solids, engine-findings.md f08); the snow drifts read as separate patches, not as one blanket.

## stone-pine

- Changed: the needle carpet is smaller (patches within 4.4 m of the stem instead of 6.4 m; before, nine ochre discs under the tree ruled every axonometric and plan); snow 167 drifts instead of 96, only where the skin is flatter than 34 degrees, at least two a pad.
- Check: rule findings 0, detached at 1:50 0. Solids 1:50: 553 to 743 a stage (asset 204).
- Looked at: A (all stages), B (axonometrics, plans, front, snow, drought), C (three scales).
- Not perfect: candles stand on the pad tops only and show at the silhouettes; the snow drifts on the shoulders of the pads read as white patches; aquarell and manga tiles are refused by the engine (as above).

## dawn-redwood

- Changed (generator `scripts/m09/dawn-redwood.ts`):
  - Leafing-out and leaf-fall no longer drop whole spray masses by share (a stack of balls with gaps, the stem cut): every mass swells from a core about its limb (size 0.1 to 0.84) and shrinks the same way, while new `sprays` (one flat soft lens about each first branch, 172, 30 to 50 cm wide) open as thin tufts along the branch and swell to feathers, with the sheet feathers (120 pairs) between.
  - New `loose-branches` (35 ascending branches at uneven heights between the upper seven tiers) with their sprays; the summer masses are drawn at 0.84 so that sprays and feathers make the outline: the crown is one narrow soft cone instead of ten lumps on a pole.
  - Twigs started on the believed skin of the limb axes and hung free once the masses were gone (36 detached): limb and upper stem axes now carry drawn-in radii (`inner`), the leader its true taper (`stemAxis`).
  - Colour: summer ends yellow-green, autumn runs to copper (sun masses, sprays), salmon (shade masses) and pink (feathers), leaf-fall to rust; before, one blend from mid green gave olive brown.
  - Litter is a soft carpet of fourteen patches within 3.6 m (the 34 dotted rings of single branchlets read as a target in plan). Frost and drought keep every mass and draw it in instead of dropping some.
  - Fewer solids: twigs 219 (352), cones 40, tassels 30.
- Check: rule findings 0, detached at 1:50 0. Solids 1:50: dormant 424, leafing-out 715, full-leaf 713, autumn-colour 713, leaf-fall 757 (asset 87); file 1.02 MB.
- Looked at: A all five stages (five rounds), B: four axonometrics, four plans, front, snow, drought, frost, aquarell, manga; C: 1:100, 1:200, 1:500 of four stages. Final run: every tile drawn.
- Not perfect: the middle of autumn-colour is ochre, not salmon pink (one blend a stage from yellow-green to copper); in drought and frost only the masses change colour, sprays and feathers stay as the stage has them (weather cannot dress parts); the lower three tiers are still three clear lumps in summer; snow on the bare limbs is a line too thin for the proof tile. Sprays as rows of overlapping pads looked finer but their axonometric was stopped for memory every time (overlapping solids, not their number, cost the memory), hence one lens a branch.

## european-larch

- Changed (generator `scripts/m09/european-larch.ts`), after the coordinator's note that the crown read as a pagoda:
  - Needle flush and needle fall no longer drop whole storeys by share: the storeys are a dense core at the stem that fills outwards (size 0.06 to 0.6) and the veil is made of new `needle-tufts` (one flat soft lens about each of two stretches of every storey branch and about every loose branch, 213, which opens as a thin tuft along the branch and swells to the spray) and of the garlands on the hanging shoots. First green tips already dot the branches in flowering.
  - New loose branches between the storeys (five a gap at uneven heights, all directions, drooping then turned up, each with a comb of hanging shoots, sprays and garlands; three a gap at 1:100 and 1:200, two at 1:500), bare in winter. In leaf every storey of the asset stays drawn in to 0.6, so the outline is one airy narrow cone of sprays and the roofs are gone.
  - Storey branches leave the stem at staggered heights (the bare whorls were umbrellas from one point); the branchlet of each hanging spray and each branch end run through the centroid of their needle mass, so sprays and tips swell about them and stay attached (the draft had up to 70 hanging loose).
  - Colour: sun storeys turn first, lower storeys and garlands go ochre, tufts lemon; the middle of autumn-gold is yellow, not olive. Litter: eight patches within 3.2 m instead of thirteen within 4.6 m.
  - Four needle tissues (sun and shade, storeys and sprays), parts `spray-shoots` split from `long-shoots` so that the branchlet of a spray never leaves it.
- Check: rule findings 0, detached at 1:50 0. Solids 1:50: dormant 450, flowering 741, needle-flush 1021 by largest shares (about 830 at one moment), full-needle to autumn-gold 807, needle-fall 931 by largest shares (asset 103); file 0.84 MB.
- Looked at: A all seven stages (seven rounds), B: dormant, flowering and cones-ripe axonometric, four plans, front, snow, drought, frost, aquarell, manga; C: three scales of four stages.
- Not perfect: the full-needle axonometric was stopped for memory in the last run (cones-ripe, the same body in another colour, drew); needle-flush and needle-fall are above the 900 solids by largest shares; the leafed crown is no longer the authored drawing of the asset: its storeys show as cores only, and the manga and aquarell renditions still paint the full storeys; snow lies on the branches as a line too thin for the proof tile; pollen cones and conelets are single pixels at this size.

## norway-spruce

- Changed (generator `scripts/m09/norway-spruce.ts`):
  - May shoots: the tufts of five 22 mm capsules were invisible (a few dots on the whole tree). Now 568 solids of three flat light green fans of 24 by 10 cm side by side on the needle surface, about 1700 fans, slightly sunk so that they stay attached from the first day; they fade over the first half of full-foliage into the needle colour.
  - Cones as clusters of three (70, 16 by 4.5 cm) at the rims of the upper tiers, conelets 70, pollen ovoids 113 of 5 cm.
  - Snow: the lifted copy of each tier was drawn under the tier and showed as a white halo behind the tree; now 386 flat drifts on the upward faces.
  - Drought keeps every tier and draws it in (dropping tiers by share cut holes into the cone).
- Check: rule findings 0, detached at 1:50 0. Solids 1:50: winter-rest 232, flowering 415, new-shoots 1053 by largest shares, full-foliage 842, cones-ripe 232 (asset 162); file 0.78 MB.
- Looked at: A all five stages (four rounds), B: axonometrics, plans, front, snow, drought; C three scales.
- Not perfect: the tiers of the asset are a regular stack of fifteen skirts and stay so (an evergreen keeps its body; loose branches as on the larch would need needle masses of their own); cones are marks of 5 px at the rims; some snow drifts and shoot fans at tier rims stand a little proud of the outline; the manga tile is refused by the engine (engine-findings.md f08). The trunk below the crown, missing in the first proofs, is drawn since the engine was corrected.

## atlas-cedar

- Changed (generator `scripts/m10/atlas-cedar.ts`): the needle carpet stays within 4.6 m of the stem (the eight ochre discs ruled plan and axonometric); snow drifts 1.1 m instead of 1.5 m wide (253), which no longer hang over the plate rims as much; the spring flush starts at half size and leaves by share at the end of full-foliage instead of shrinking to a tenth (seven tufts hung free).
- Check: rule findings 0, detached at 1:50 0. Solids 1:50: 198 to 658 a stage (asset 50).
- Looked at: A all five stages (two rounds), B: axonometrics, plans, front, snow, drought, aquarell, manga; C three scales.
- Not perfect: the asset is ten plates on straight limbs with sky between, as its summary says; I did not add foliage between them. The flush shows as pale dots at the plate edges, pollen cones and barrel cones as marks on the plate tops, at the limit of the tile; a few drifts still reach past a rim.
