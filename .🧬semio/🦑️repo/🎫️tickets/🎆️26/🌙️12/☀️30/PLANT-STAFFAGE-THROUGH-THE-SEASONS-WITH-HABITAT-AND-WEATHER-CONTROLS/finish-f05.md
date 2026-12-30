# 🏁️ Finisher f05: black-locust, honey-locust, wisteria-pergola, grapevine-row, ivy-on-trellis, hornbeam-hedge

Generators changed in place: `scripts/m06/black-locust.ts`, `scripts/m06/honey-locust.ts`, `scripts/m06/wisteria-pergola.ts`, `scripts/m15/grapevine-row.ts`, `scripts/m17/ivy-on-trellis.ts`, `scripts/m03/hornbeam-hedge.ts`.
Own tools: `scripts/f05/lib.ts` (`drifts`: fallen leaves in overlapping drifts; `stalked`: a rachis that makes a hanging cluster one organ; `emergent`: shoots that run on until they stand clear of the leaf masses), `scripts/f05/look.sh` + `look.ts` (the fast look of m06 with courses of any length and whole-id tissues; shaping only), `scripts/f05/proof.sh` and `all.sh` (waiters for `T/proof.sh` that do not starve), `scripts/f05/probe.ts`, `scripts/f05/nest.ts` (how crown masses nest: decides which tissue may be scaled without coming loose).

What I learnt and applied to every tree of the row:

- A crown mass scaled about its centre floats. Masses are split into tissues by whole ids (`…$`): the heart of a cluster (it surrounds its limb, pivot `base`) grows first and shrinks last; the lobes, whose centres lie inside the heart, follow. Leaf-out itself is carried by small tufts (`flush`) at the nodes, not by masses.
- An organ inside a mass is hidden in every view: the shoots that end near the face of a leaf cluster run on until they stand clear of it (`emergent`), and racemes and pods hang from these.
- Leaves with many narrow leaflets print as black scribbles at 1:50: leaflets are drawn fewer and broader, and said so in `decisions`.
- The engine leaves out every long solid that is more than half hidden (`TWIG_LOST`), also a limb: one loft a limb vanishes whole. The leader of the black locust is therefore left to the asset (in the first sheets the asset's `ld1` was dropped all the same, see engine-findings.md; in the last ones it is drawn).
- An authored outline that depicts several solids (black-locust: one `fol-lN-sun` path a cluster of six lobes) is painted by the tissue that claims the shape id; tissues given by whole solid ids must also list the shape id (`fol-lN-sun$`), or the cluster keeps its authored green in every stage that does not reshape it.
- An organ scaled far below its size can come off: its pivot is where it first touches anything attached, which may be a rafter or a neighbour. Racemes therefore keep their size and come by share; what is small first (wisteria tassels, leaf tufts) is a part of its own.
- `proof.sh` hands a free slot to whoever polls first, and all waiters poll every 2 s: a waiter can starve for an hour behind another's phase. `scripts/f05/proof.sh` restarts its waiter every 40 to 80 s while it holds no slot.

Status per plant below; "check" is the output of `proof.sh … check`.

## ivy-on-trellis — finished

- Changed: the umbels. One 3.7 cm umbel a shoot was lost in the drawing; ivy flowers in a raceme of umbels, so the sixteen top shoots now carry an end umbel of 4.4 cm and two side umbels of 3.4 cm on peduncles of 5 to 6 cm (side umbel and peduncle one organ), every umbel with a heart of rays that holds wreath and pole berry together (before, wreath and pole did not touch their peduncle and came off when scaled). Top shoots 17 to 24 cm instead of 12 to 17. Flowering starts at size 0.76 instead of 0.55. Snow: ridge 12 cm and clear of the mat top, more and larger shelves on leaves.
- Check (06:20): `rule findings: 0`, `detached at 1:50: 0`.
- Looked at: A (all six stages), B (axonometric, plan, front, snow, drought, frost, aquarell, manga), C (1:100, 1:200, 1:500), crops of the top shoots in flowering and ripe-berries.
- Not perfect: at 1:500 nothing but the mat colour changes (bronze and umbels are below the feature, by decision). Snow reads as white shelves on single leaves and post caps; the ridge on the top is thin. The lower stems in the styles (aquarell) are the asset's.

## hornbeam-hedge — finished

- Changed: the twigwork. The modeller ran leaders and 24 curved twigs a plant through the block; the engine draws part solids over the mass that holds them, so every stage was a net of black arcs and dashes. The leaf mass is closed all year, so only the cut ends are modelled now: 42 stubs of 11 cm a plant square out of the faces, 6 in the top (a part of their own, `top-twigs`, because they carry the summer flush), 8 at each end of the row; in elevation they are dots and ticks at the outline. Face twigs leave in full-leaf and come back in autumn.
- New part `dry-leaves` (three leaves at every face stub): yellow in autumn while the wall behind browns, copper then pale through the winter, pushed off in leaf-out. Mass and face leaves have different colours now (darker wall, lighter leaves), bud-swell greys, leaf-out greens the wall behind bright young leaves (four of 3.5 to 6 cm a stub) instead of repainting the whole box at once. Autumn joins summer (green to copper; it began yellow before).
- Tissue `spray-shoots` split from `sprays` (whole ids): a face leaf of the asset hangs on its shoot, so the shoots stay while the leaves thin (was 19 detached).
- Check (07:42): `rule findings: 0`, `detached at 1:50: 0`. Census 1:50: 661 to 1205 with the asset's 589.
- Looked at: A three times, B (axonometric, plan, front, snow slab, drought, aquarell, manga), C.
- Not perfect: the large feather-like outlines in the faces are the asset's own drawn sprays and do not thin with the season. The calendar has no leaf fall and no flowering, so the hedge never stands bare. No frost body (hornbeam leaves are not marked by it).

## black-locust — finished

- Wood: the leader stays the asset's (the kinked copy printed as stacked vertebrae and vanished behind the crown); the limbs are sinuous (bent every 1.1 m, bowed 22 cm) instead of kinked every 42 cm; twigs stouter (13 mm ends). New: 190 `emergent` shoots that stand 20 to 40 cm clear of the leaf clusters.
- Leaf-out: no crown mass at all; 160 pale tufts (`flush`, one body of 25 by 15 cm a node) grow along the outer shoots, leaf sheets with nine broad leaflets instead of fifteen narrow ones (those printed black).
- Flowering: 150 racemes of 20 cm (seven groups of flowers on a rachis) hang from the emergent shoots in front of the pale crown, which grows meanwhile: first the main lobe of every cluster from its limb end, then the outer lobes. Racemes come and go by share at full size.
- Pods: 120 bunches of five pods of 10 cm on the same shoots, visible at the rims; green, red-brown, dark and thinning through the winter.
- Autumn: three groups of clusters turn to three colours (pale yellow, dull yellow, yellow-green); leaf fall takes the outer lobes first, the hearts shrink back to the limb ends, yellow tufts stay last. Litter in five drifts instead of rings about the trunk. Snow ridge 9 cm on wood from 22 mm.
- Tissues: `sun-mains-a/b/c`, `sun-lobes-a/b/c` (whole ids), `shade-leaves`, hidden `racemes` and `straight-limbs`.
- Check (07:58): `rule findings: 0`, `detached at 1:50: 0`. Census 1:50: 634 to 1112 with the asset's own (the asset keeps about 130 in the leafed stages; flowering lies about 80 over the 900).
- Looked at: A six times, B (axonometric and plan of four stages, front, snow, drought, frost, aquarell, manga: both styles draw now), C.
- Not perfect: flowering is white at the rims of the clusters only; a Robinia in full bloom is whiter (more racemes would break the solid budget, and racemes inside a mass never show). Autumn at mid-stage is olive: a course blends two colours in a straight line. The crown stays the asset's eleven separate clusters.

## wisteria-pergola — finished

- Racemes: 24 flowers of 24 mm a raceme printed as dotted black strings; a raceme is now eleven groups of 5 cm on a rachis and prints lilac. 150 instead of 96, on spurs every 9 cm (was 13). They come by share at full size; the scaly tassels of bud-swell are a part of their own (`tassels`, 7.5 by 3 cm), because a raceme scaled down came off its spur wherever it touched a rafter (57 detached in the draft). New `second-bloom`: nine small racemes that come and go in the stage of the pods, as the calendar says.
- Leaves: flowering no longer shows leaf plates at half size in the air; 120 bronze tufts (`flush`) unfold along the arms, the first small mats spread at the end and close in full-leaf. The two small crests of every bay (`leaf-crests`, they detached) follow once the mats below them are full. Leaf sheets with seven broad leaflets instead of eleven. Autumn butter yellow in two tones; leaf fall shrinks the mats and leaves tufts last.
- Petals and litter in drifts instead of rings; leaders 100 mm at 1:500 (rule finding of the draft).
- Check (07:58): `rule findings: 0`, `detached at 1:50: 0`. Census 1:50: 341 to 1001 with the asset's own.
- Looked at: A four times, B twice (axonometric, plan, front, snow, drought, frost, aquarell, manga), C once (before the last change of the racemes; that change touches sizes in bud-swell and flowering at 1:50 only).
- Not perfect: in the side elevation the beam hides the racemes that hang between the rafters, only those in front of it show (true to the object). The whips are slender and print as dark lines. The pods hang behind the beam in elevation. One tile (flowering axonometric) was refused once for memory and drawn in the next run. Frost cannot mark the racemes (engine: weather dresses tissues only).

## grapevine-row — finished

- The draft was sound (spurs, tufts, leafy shoots, flower clusters, bunches, canes); I changed the courses only.
- Flowering: the leaf wall is the shoots with their own leaves for most of the stage; the hedged masses of the asset come in the last third (they popped in at full size among the shoots from the start). Fruit-green begins with shoots and flower clusters still there and lets them go inside the closed wall, so the stages join; the bunches of the asset come within the first eighth, whole (a berry hangs on the berry above it; a partial share detached six).
- Leaf fall: the red patches go first, then the masses, and the withered wall is again the shoots with single leaves, yellow to brown, which thin out while the canes come to stand in the wires (before: whole brown lobes dropping, seven detached patches).
- Check (08:10): `rule findings: 0`, `detached at 1:50: 0`. File 2931 kB (limit 3072): no room for another part.
- Looked at: A three times, B (axonometric, plan, front, snow, drought, frost, aquarell, manga), C (before the last change of courses, which does not touch what B and C show except leaf fall).
- Not perfect: at the middle of leaf fall large brown lobes still hang between the shoots. Frost and drought cannot mark the shoots (engine: weather dresses tissues only), so the frosted row in flowering keeps green shoots. The trunks are the asset's turned posts. At 1:500 one trunk prints thicker than the others (asset or drawing, not the season file).

## honey-locust — finished

- Wood: limbs gently sinuous (bent every 1 m) instead of kinked every 50 cm; the leader was and stays the asset's.
- Tissues: every flat spray of the asset is a heart (`sun-cores`, `shade-cores`, whole ids of all four scales, pivot `base`) and its small lobes (`sun-lobes`, `shade-lobes`, pivot `centre`; every lobe centre lies inside its heart, `nest.ts`). The draft showed half the lobes at 60 to 85 % anywhere in the crown in leaf-out (78 detached) and left the masses of 1:500 in no tissue at all.
- Leaf-out: 230 bright tufts (`flush`) from the knobs along the shoots, then the first small hearts about the branches; the crown stays transparent. Full-leaf widens the hearts and feathers them with the lobes. Leaf sheets with eleven leaflets instead of 23.
- Autumn joins summer (it began at a colour of its own) and turns gold in three tones (rims paler, shade sprays deeper); leaf fall takes the feathered rims first, then the sprays shrink back to their branches, golden tufts stay last. Litter in drifts. Snow ridge 9 cm.
- Check (08:16): `rule findings: 0`, `detached at 1:50: 0`. Census 1:50: 551 to 1256 with the asset's 467.
- Looked at: A three times, B once (06:37: axonometric, plan, front, snow, drought, frost; the styles were refused then and not looked at again), C by the fast look at 1:200 and 1:500 and the sheet of 06:37.
- Not perfect: sheets B and C of the last run were not looked at again after the last change of courses (lobes and hearts in full-leaf and leaf fall); A and the check were. At the middle of leaf fall the hearts still stand whole, the thinning comes in the second half. The crown is the asset's cross of four limbs with a bare pole of a leader above it; no flowering stage in the calendar, the spikes ride on leaf-out and full-leaf and are barely seen, as the calendar says.
