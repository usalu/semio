# 🏁️ Finisher f10: sunflower, maize-row, pampas-grass, common-reed, miscanthus-grass

Helpers kept in `scripts/f10/`: `lib.ts` (`everySolid`, `heightOf`, `split`, `classes`: the whole ids of one material over the asset and its five renditions, so a tissue holds them in every style), `coverage.ts` (which tissue holds which solid, per source), `leaf-heights.ts`, `progress.ts` + `progress.sh` (chosen moments `stage@progress[:view][:scale][:style][:weather]` on one sheet in one frame, in a proof slot like `proof.sh`; this is how the joins were looked at), `crop.mjs`.

Common findings (also in `engine-findings.md`):
- `render.sh` is dead (jobs unanswered since 03:41); only `proof.sh` renders, and a proof slot took 5 to 60 minutes to get. The styles were refused in the first passes and drew in the last ones (the engine was mended meanwhile).
- Pampas, reed (and the axonometric of miscanthus) are drawn by the asset with a dark 0.2 mm pen on thin blades and culms: at 1:50 and 1:100 the seasonal colour of foliage and culms hardly shows (it does at 1:200 and 1:500). Not in the season data.
- A share between 0 and 1 or a size other than 1 on blades made of segments draws them dashed; such tissues are now 0 or 1.

## sunflower (`scripts/m15/sunflower.ts`, 1356 kB)

- Tissues now hold the solids of all five renditions (stems by material; lower and upper leaves by whole ids, split at 0.8 m height). The `necks` tissue is gone: manga calls its upper stem `neck-N`, hiding it cut the plant in two.
- Seed filling and ripe-dry use the asset's own `ripening` pose (heads 40 degrees lower, with the seed load); the back and seed-face parts are rebuilt about the axis of the head as drawn, so they hang with the neck in every style.
- Joins: growing starts at the seedling's 0.2 m and darkens; budding ends at full height; rays unfold from 0.45 and wilt away through seed filling; leaves leave and limp leaves come over the whole of ripe-dry instead of jumping at its start.
- Snow follows the hill to the ground (was a lens over the rim that hid two stubs); stubs 12 to 21 cm.
- Check: `rule findings: 0`, `detached at 1:50: 0` (final file, all three sheets drawn, no tile refused). At most 184 solids a stage at 1:50.
- Looked at: A, B, C; joins sheet (11 moments, three fronts, seed-filling manga).
- Not perfect: in aquarell the lengthened rays make very large soft heads (the ray course 1.3 to 1.8 also scales the rendition's big corolla; not re-proved with a smaller course). The head drops by the pose in one step at flowering → seed filling; the last bud is upright, the first head nods. In the styles the limp leaves hang from the asset's petiole ends. Snow lies on the hill only. Stubs at 1:500 are blocks of 14 cm. Frost and drought do nothing to the young stages (they are parts).

## maize-row (`scripts/m15/maize-row.ts`, 1579 kB)

- Tissues by `classes` over asset and renditions: stalks, brace roots, shanks (stalk material on ear bones), lowest leaves (leaf bones 1 and 2), leaves, ears, silk. Before, aquarell, manga, retro and futuristic had no solid in any tissue.
- Young plants and stubs now stand on the crest of the ridge (their foot was at ground level inside it: seedlings showed half, three stubs ran through the ridge). Stubs carry three brace roots of their own; the asset's braces are off in stubble (they drew as blobs under the ridge at 1:200 and 1:500). Seedling at 1:500 is one bud-shaped mass. Litter stays on the ridge.
- Ripe follows the calendar ("ears hang slightly"): the asset's `ripe-ears` pose (25 degrees) from milk ripeness on, the ears stay, wrapped by a part of papery husks along the whole ear that spread at the tip, with a cap of golden kernels. Before, the ears were replaced by cobs hanging tip down.
- Joins: knee-high 0.2 → 0.77 m, shooting 0.85 → 2.3 m; in tasseling the ears thicken by `girth` and the silk appears; leaves break over through the whole of ripe. Tassels are no longer thinned (their branches were left detached).
- Check: `rule findings: 0`, `detached at 1:50: 0` (final file, all three sheets drawn, no tile refused). At most 235 solids a stage at 1:50.
- Looked at: A, B, C; joins sheet (10 moments); enlarged ears of ripe.
- Not perfect: seen end-on the ripe ears stay grey-olive between the pale husks (shaded underside of the hanging ear in the light-solid view, or the ear drawn over its husk part; not resolved). The tassel pops in at the start of tasseling (a size course detaches its branches from the spike); knee-high plants turned edge-on draw as dark lines; in the drought tile two tassels are drawn tan and four black (engine or asset drawing, not the data); snow is a band on the ridge only; the ears and tassels at 1:50 keep the asset's dark pen.

## pampas-grass (`scripts/m16/pampas-grass.ts`, 687 kB)

- Blades and culm leaves are 0 or 1 everywhere (winter, ripening, drought, frost had shares that dashed the blades and, at 1:500, left the culms standing in the air above a thinned mass); full-foliage no longer resizes blade segments (8 detached before).
- Full foliage begins exactly as spring regrowth ends (shoots and combed dome), the fountain comes in during the first quarter while the shoots lengthen and leave.
- The straw skirt bends less sharply (one blade stood as a right angle).
- Check: `rule findings: 0`, `detached at 1:50: 0` (final file, all three sheets drawn, no tile refused). 
- Looked at: A, B (aquarell drawn), C; joins sheet (12 moments).
- Not perfect: drought and frost show only as colour, which the asset's pen hides at 1:50; the plumes are the asset's smooth spindles; culms and plumes vanish at winter → spring (calendar: cut back).

## common-reed (`scripts/m16/common-reed.ts`, 1236 kB)

- Flowering now starts as full leaf ends: the panicles push out one after the other in the first eighth and spread their branches in the second; from the middle the plant as drawn.
- Nothing else needed: stages, snow pose, scales read. The dark leaning sticks in every stage are the asset's own dead culms.
- Check: `rule findings: 0`, `detached at 1:50: 0` (final file, all three sheets drawn, no tile refused).
- Looked at: A, B (aquarell drawn), C; joins sheet (10 moments).
- Not perfect: the rolled top leaf of full leaf ends at the boundary to flowering (the culms look 0.3 m shorter for a moment); straw and autumn colours hardly show at 1:50 and 1:100 under the asset's pen; in the growing stages culm and leaves of a merged shoot share one colour (m16).

## miscanthus-grass (`scripts/m16/miscanthus-grass.ts`, 211 kB)

- Blades, culm leaves and plumes are 0 or 1 and size 1 in every stage and weather: winter, autumn, drought, frost and snow drew the fountain dashed (15 detached findings).
- Flowering starts as full foliage ends: the culms rise out of the fountain in the first quarter, then leaves and fans appear; from 0.4 the plant as drawn. Full foliage takes over from the lengthened shoots within its first eighth.
- Snow: the patches on the blade crests hung in the air as empty rings in the snow pose and are out; the clump is bent, dusted and has snow on the crown.
- Check: `rule findings: 0`, `detached at 1:50: 0` (final file, all three sheets drawn, no tile refused).
- Looked at: A, B (aquarell and manga drawn), C; joins sheet (12 moments).
- Not perfect: the fountain is 0.95 m high (calendar 1.2 to 1.4 m: the asset); fans appear whole, not unfolding; leafing is stiff upright blades until the fountain replaces them.
