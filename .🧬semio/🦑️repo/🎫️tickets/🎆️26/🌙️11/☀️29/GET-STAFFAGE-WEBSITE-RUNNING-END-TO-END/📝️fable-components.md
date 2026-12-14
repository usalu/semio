# 📝️ Lane fable-components: 2D/3D IoU of Three Component Assets (2026-12-12)

Full report: `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/📝️components-iou.md`; scripts in `🧰️components-iou/` of that ticket.

## Result

- The three misses of `authoring-components.md` (`panel-radiator` 0.468, `sectional-garage-door` 0.320, `spiral-stair` 0.687 / 0.732) are stale. The assets were reworked between 2026-11-20 and 2026-12-02; measured today with the measure and gate of the catalog silhouette guard (IoU at least 0.92, Hausdorff at most two features, bounding box within one feature, default pose) all three pass in every view at every authored scale. Lowest IoU after this lane: radiator 0.977, garage door 0.945, stair 0.982.
- One drawing change: the garage-door plan at 1:200 passed with IoU 0.92027 against 0.92. The six ceiling feet of hangers and brace (in the volume at every scale, drawn in the 1:50 plan) were missing in the 1:100 and 1:200 plans; they are now drawn there as the same six filled rectangles. Plan IoU 1:100 0.939 to 0.964, 1:200 0.920 to 0.945. No rule, threshold or test changed.
- Per asset: catalog check CLI with `--volumes` ✓; three-views rules 0 findings at every authored scale over every pose and clip instant; guard measure pass; `model-catalog` narrowed to the three through `repo test-file` 6 of 6 passed, parity 3/3 (rerun for the garage door after the change: 6 of 6).
- All 66 drawings (every authored scale, three viewpoints, en and de) were exported, rasterised and looked at; the two changed plans again after the change.

## Left

- The catalog-wide `three-views` and `catalog-silhouette` suites were not run (hours); the per-asset scripts call the same functions and constants.
- Garage door in the poses `open` and `half-open` at 1:100 and 1:200 is below the gate values in some views (front IoU 0.897 and 0.913, Hausdorff up to 0.21 m). The guard gates only the default pose for this asset; the cause is the print generalisation of the track bar and the undrawn jamb brackets weighing on an edge-on leaf. Not changed.
- The 1:200 plan of the garage door draws the `anchor-bracket` stroke without a 1:200 solid.

## Files changed

- `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/sectional-garage-door/🔣️.json`
- New in the 3D ticket: `📝️components-iou.md`, `🧰️components-iou/` (`measure.ts`, `diag.ts`, `diag.sh`, `shapes.ts`, `three-views.ts`, `check.sh`, `verify.sh`, `render.sh`, `render-all.sh`, `render-after.sh`, `png.ts`, `sheet.ts`, `sheets.sh`, `add-ceiling-feet.py`)
- New in this ticket: `📝️fable-components.md`
