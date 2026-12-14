# Lane fable-plants: Volume Cure of the 14 Plants (2026-12-12)

Full report: `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/STAFFAGE-PLANT-COLLECTION-WAVE/📝️volume-cure-final.md` (P below is that ticket folder).

Status: finished 23:16. All 14 plants: 0 findings as a whole asset, check CLI ✓, silhouette and three-views guard ✓, renders looked at. Nothing of this lane is running.

## Result

- 12 plants with volume-rule findings (102 in sum): each now `VALID ... schema 0, validateAsset 0, checkVolumes 0` as a whole asset, check CLI ✓, silhouette guard 0 failing rows, three-views guard 0 findings. Evidence per plant: `P/🗑️generated/volume-cure/landed/<plant>.{check,guard,validate}.txt`.
- rowan 30,494,786 B to 8,583,977 B and tulip-tree 25,776,747 B to 8,396,841 B, both VALID with 0 findings, check CLI ✓, guard ✓.
- Second agent of the lane: the first one landed 11 plants and stopped without a report. This pass validated and landed common-ash, cured and landed horse-chestnut and european-beech (carried twigs below the smallest feature; cause in `typify.ts`), and after looking at the renders cured the depth order and tone of the coarse crown outlines of norway-maple, sycamore-maple, field-maple and european-larch (proven again in full) and five English decision texts of common-ash, horse-chestnut and european-beech.

## Left for the Coordinator or the Dev

- Whole-catalog suites (`🧊️catalog-silhouette`, `🧊️model-catalog`, staffage suite, site build) were not run by this lane, as instructed.
- Judgement notes (in the full report): hawthorn 1:500 has a small see-through gap in the crown that finer scales do not have; tied depth values among crown outlines of one tone in five plants; twigs of common-ash showing beyond the crown in plan.
- `P/🗑️generated` is kept: it holds the evidence. Delete it when the ticket closes. The ticket was not closed.

## Files Changed

Catalog (`🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/<plant>/🔣️.json`): by this pass common-ash, horse-chestnut, european-beech, norway-maple, sycamore-maple, field-maple, european-larch; by the first agent (unchanged since) norway-spruce, hawthorn, black-alder, stone-pine, olive-tree, rowan, tulip-tree.

Scripts in `P/🧰️scripts/volume-cure/`: `typify.ts`, `cure.sh`, `queue.sh` changed; `orig.sh`, `inside.sh`, `sheet.py` new.

Reports: this file and `P/📝️volume-cure-final.md`.
