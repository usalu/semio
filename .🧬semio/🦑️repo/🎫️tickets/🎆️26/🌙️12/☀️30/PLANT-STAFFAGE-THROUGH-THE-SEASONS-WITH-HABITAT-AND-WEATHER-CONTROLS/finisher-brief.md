# 🏁️ Finisher brief: from draft to finished plant

Every plant has a season file, drafted by a modeller who mostly could not see real drawings. You see them, and you finish them. Read `brief.md` (architecture and rules), `modeller-brief.md`, `modelling-guide.md`, and for each plant its habitat calendar (`🌱️habitat/🔣️.json`: the specification) and its section in `report-m*.md` (`groups.md` says which). The generator of a plant is `scripts/<asset>.ts` or `scripts/m??/<asset>.ts`; change the generator, run it, never the JSON by hand.

See: `"$T/proof.sh" A no-check <asset>` → sheet A (every stage, 1:50) in `T/🗑️generated/proof/`; `B` = axonometric, plan, front, snow, drought, frost, two styles; `C` = 1:100, 1:200, 1:500; `check` instead of `no-check` adds rule findings and detached organs. Read the PNGs with the Read tool, zoom into parts (crop with node_modules/sharp). It is the only way to render; never start node or bun on the engine yourself and never get around the memory warden. If a sheet shows a fault that is the engine's (same in several plants), write one line to `engine-findings.md` and go on; do not work around it in the data.

For each plant, in this order, until each answer is yes:
1. Would an arborist name the species from the bare or resting picture alone? Continuous tapering limbs, crown filled evenly, right habit.
2. Is every stage what the calendar text says, sizes and colours included? Leaf-out = small separate young leaves or tufts at the shoot ends (never whole crown masses appearing at full size); full leaf = closed crown; blossom where the species carries it and as rich as the species is; fruit visible; autumn colour varied within the crown; leaf fall thinning, with leaves on the ground.
3. Do neighbouring stages join (end of one = begin of the next)? Look with `--progress`-like tiles where in doubt.
4. Sheet B: plan and axonometric right, snow lies on top, drought and frost believable, both styles in their palette.
5. Sheet C: reads at every scale, simplified by design.
6. `check`: 0 rule findings, 0 detached organs. Solids at 1:50 at most about 900 a stage beyond the asset's own; file under 3 MB.

Finish a plant completely before the next. Update the plant's section in `T/finish-<your-name>.md` (what you changed, final check output, sheets looked at, what is still not perfect, honestly). Final message at most 12 lines.

## Groups and first findings of the coordinator

| Finisher | Plants |
|---|---|
| f01 | common-ash, european-beech, english-oak, red-oak, small-leaved-lime, horse-chestnut |
| f02 | japanese-cherry, apple-tree, crab-apple, hawthorn, rowan, saucer-magnolia |
| f03 | norway-maple, field-maple, sycamore-maple, japanese-maple, sweetgum, tulip-tree |
| f04 | multi-stem-birch, black-alder, lombardy-poplar, weeping-willow, ginkgo, london-plane-pollarded |
| f05 | black-locust, honey-locust, wisteria-pergola, grapevine-row, ivy-on-trellis, hornbeam-hedge |
| f06 | european-larch, dawn-redwood, norway-spruce, scots-pine, stone-pine, atlas-cedar |
| f07 | italian-cypress, english-yew, boxwood-ball, privet-hedge, cherry-laurel, rhododendron |
| f08 | common-lilac, hydrangea, shrub-rose, lavender-bush, rosemary-bush, fig-tree, olive-tree |
| f09 | date-palm, windmill-palm, banana-plant, tree-fern, agave, yucca, prickly-pear, saguaro-cactus |
| f10 | sunflower, maize-row, pampas-grass, common-reed, miscanthus-grass |
| f11 | hosta-clump, potted-monstera, fiddle-leaf-fig, snake-plant, bamboo-clump |

- common-ash: bare crown is the reference for quality. Flower tufts and buds are invisible in bud-swell and flowering; leaf-out shows big ovals instead of small tufts; key bunches barely visible.
- japanese-cherry 'Kanzan': flowering is a cloud of deep pink double blossom that hides most of the wood, with little bronze leaf; now a few pink dots on brown masses. Dress the crown masses as blossom masses (pink, two tones) with single pompons in front, bronze tufts between. Petal-fall: pink carpet on the ground.
- crab-apple, apple, rowan, hawthorn: fruit must be visible on the crown's face and lower rim; blossom covers the crown. crab-apple: long whips arching over the dome are wrong.
- english-oak: shoot ends at the top hang free, the limbs that carry them are missing in the drawing.
- hydrangea: leaf-out and leaf-fall show whole masses at full size; grow small leaf pairs along the canes instead, masses fade by size and share together.
- banana-plant: tear marks must follow the leaves in full-leaf.
