# 🪴️ Report m17: hosta-clump, ivy-on-trellis, potted-monstera, fiddle-leaf-fig, snake-plant

Scripts: `T/scripts/m17/<asset>.ts` (run with `node`, each writes `S/🗂️catalog/🌳️vegetation/<asset>/🍂️season/🔣️.json`), shared helpers `lib.ts` (organs as single closed meshes whose first vertex is the attachment, `seated` refuses a solid that would resize about another point, swatch table for the five styles), `frames.ts` and `probe.py` (reading a plant), `sheet.sh` / `check.sh` (clients of `T/render.sh`), `stack.mjs`. Botanical facts are those of the habitat files (their `references`: NCSU Plant Toolbox pages of the five species, RHS Hosta sieboldiana, waldwissen.net and Info Flora for ivy, UVM Extension for the indoor rest); no source was added.

One decision shared by the three indoor plants: a plant that only grows has no closed year, so the year is closed as a conveyor. The flush of the year is a part on top of the authored plant, it hardens and stays over winter, the oldest leaves yellow in autumn and are gone in winter; where the new flush starts, the plant jumps back by one node (new part small again, oldest leaves back). Leaf counts then match the calendar in every stage (monstera 9 in winter, fig 23 for "about twenty-two"). The jump is at one stage boundary only: monstera winter-rest → growth-resumes, fig growth-resumes → bud-break, snake plant autumn-slowdown → winter-rest (the calendar asks for ten leaves and no young shoots in winter).

## snake-plant
- Tissues: leaves (with the band strokes `leaf-`), compost. Parts: `pup-buds` (2 buds, 1:50 only), `pup-leaves` (3 young blades in two offsets, 22 to 30 cm, grow by size 0.3 → 1 over pup-growth and active-growth, darken in autumn; 1:200 4.4 cm wide, none at 1:500).
- Weather: drought (grey-olive blades, pale compost). No snow, no frost: indoor.
- Young blades carry no cross bands: 0.6 mm wide on paper at 1:50.
- Proof and sheets: see the table at the end.

## potted-monstera
- Tissues: leaves (blade-02…09), oldest-leaf and oldest-petiole (01), stems, aerial-roots, compost. Parts: `spear` (10 → 20 cm), `unfurling-leaf` and `new-leaf` (each one mesh of petiole and blade from the node above petiole 9, entire blade 30 × 25 cm), `root-tips` (1:50), `brown-tip` (sheet on the tip of blade 1 in autumn).
- Weather: drought (dull olive, lowest leaf yellow, compost pale).
- Doubt: in winter and autumn the petiole of the new leaf takes the dark leaf colour (one mesh, one material).

## fiddle-leaf-fig
- Tissues: leaves (03…16), upper-leaves (17…22, fresher in growth), lowest-leaves and lowest-petioles (01, 02; midrib strokes bound by `strokes`, else their lines stayed when the leaves were gone), compost. Parts: `terminal-bud` (28 mm, lengthens to 5 cm, 1:50), `new-leaves` (3 violin-shaped leaves of 15 to 23 cm, each one mesh from the trunk tip, size 0.38 → 1), `stipule-scales` (1:50).
- Weather: drought (dull olive, leaves drop: share 0.86, lowest 0.5).

## hosta-clump
- Tissues: outer-blades (01…10), inner-blades (11…25), petioles, crown (shoot necks, pivot base: at 0.55 they are the four brown resting buds). Parts: `shoot-spears` (12), `young-leaves` (20 cupped leaves, one mesh each, size 0.6 → 1.3, two tints so that leaves read against each other), `leaf-remains` (14 limp leaves flat on the soil: ochre in autumn, straw and shrinking in dormancy, also the frost part), `scapes` (4, bowed, only the part above the petioles is a solid: a whole scape was drawn over the leaves in front of it), `flowers` (11 nodding bells a scape, one-sided, on a rachis inside the scape; one raceme mass at 1:200), `capsules`, `snow`.
- Weather: snow (drift over the crown, hidden by the mound while it stands; blades whiten), drought, frost (glassy olive-brown, collapsed leaves appear).
- Jumps the engine cannot avoid: unfurling → full-leaf (parts of 0.3 m to the authored mound) and autumn-yellow → dormant (the standing mound goes at once): a blade is 22 solids, so neither share nor size can lower single leaves. A calendar stage "collapsed" would not help either; a pose per stage would (asset has `autumn-collapse`, `spring-emerging`).
- Poses kept: summer-full as "Calm", rain-bowed. `summary` replaced (the asset summary is a summer text).

## ivy-on-trellis
- Tissue: leaves (materials, regions, strokes `leaves-`). Parts: `adult-shoots` (26 stiff shoots with 3 unlobed rhombic leaves each, all year), `umbels` (wreath of 8 + 1 at 1:50, one globe coarser; flower → green → green-brown → blue-black, eaten in new-shoots), `bronzed-leaves`, `shoot-tips`, `yellow-leaves` (copies of a hashed share of the plant's own leaves, proud of the mat, in another dress), `snow` (ridges on the upper mats, post caps, shelves on leaves).
- Weather: snow, drought (yellow leaves), frost (bronzing).
- Defect, reported as blocker g1-m03-578: every shape of this asset is bound by region or body reference and has no `material`; `🔨️modules/🍂️season/🟦️.ts` (`painting.materialOf` reads `shape.material` only) and the depiction paint only shapes with a material, so mats, stems and trellis stay tone grey in the planar views in every stage; only the parts are coloured. The season file is written for the fixed engine (tissue lists the regions, stages dress the mats winter / flush / deep green).
- Census 1:50: 2450 to 2680 solids a stage, 2260 of them the asset's own; the parts add 100 to 420.

## State of proof (03:42, when the coordinator reset the render queue)

| Plant | Last validator run | Sheets looked at | Changed since |
|---|---|---|---|
| snake-plant | full: 0 rule failures, 6 states × 4 scales, 0 failed | 1:50 four viewpoints; 1:100, 1:200, 1:500 elevation and plan; aquarell; drought (`🗑️generated/m17/snake-plant/final-a.png`, `final-b.png`) | second offset moved 2 cm inwards (so that it does not reach the pot wall and resize about it): not checked, not rendered |
| potted-monstera | full: 0 failures, 6 × 4; `--static` 0 failures after the last change | the same set (`potted-monstera/final-*.png`) | `brown-tip` taken out of the drought parts (it floated in winter, when blade 1 is gone): static only |
| fiddle-leaf-fig | full: 0 failures, 6 × 4 | the same set (`fiddle-leaf-fig/final-*.png`) | nothing |
| hosta-clump | `--static` 0 failures (scapes cut to the part above the petioles) | 1:50 elevation, front, axonometric of dormant, shoots, unfurling (`hosta-clump/early.png`); 1:50 elevation of the four leafed stages and plan of flowering and autumn-yellow, before the scape change (`late.png`) | scapes, racemes on the upper quarter, flowers and capsules to pivot `base`: static only for the scapes; no full run ever; coarse scales, snow, frost, style never rendered |
| ivy-on-trellis | `--static` 0 failures before the last two changes | 1:50 elevation of summer-leaf and winter-hue, before the shoots were shortened (`ivy-on-trellis/a.png`) | shoots 12 to 24 cm with three leaves, face shoots moved onto the main stems, umbel wreath and pole one organ (tag), umbels to pivot `base`: neither checked nor rendered; no full run ever |

`--attach` (new) was never answered for any of the five; the three indoor plants were proved before the engine got organs.

## Open points
- Owed, in this order: `check --static --attach` for all five, full check for hosta and ivy, all sheets of hosta and ivy (four viewpoints at 1:50, coarse scales, snow on dormant and leafed hosta, snow and frost on ivy, one style), re-render of snake-plant pup-growth.
- Ivy stays grey in planar views until blocker g1-m03-578 is fixed (see above).
- Hosta: the two jumps named above; if they are not acceptable the engine needs a pose per stage.
- Engine note: a part organ with pivot `base` hangs on "wood" = solids of no tissue; hosta has none (every solid is blade, petiole or neck tissue), so its parts fall back to the point nearest the bone axis, which is what the scripts assume and `seated` asserts.
- `🗑️generated/m17/` holds only the nine stacked sheets named above.
