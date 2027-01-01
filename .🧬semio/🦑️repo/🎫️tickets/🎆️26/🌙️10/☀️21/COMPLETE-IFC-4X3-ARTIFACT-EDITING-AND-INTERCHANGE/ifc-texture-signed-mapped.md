# Signed texture mapped occurrence acceptance

The new native fixture keeps the original tessellated representation #46 directly owned by type map #44 and routes the product's separate shape representation #1004 through an identity IfcMappedItem. The earlier product fixture referenced #46 directly while the same representation was still owned by the map. The new fixture preserves the source location, indexed face winding and signed UV coordinates.

The actual installed R370 geometry and texture preparation accepted both signed cases on the mapped item. It retained leaf #48 and occurrence #1001, matching the native triangle indices and exact authored UV corner positions. Three.js independently verified the signed repeat formula. The focused run passed 33 assertions (`20261231T201625121Z-47250-uwluw1`).

Managed physical Chromium, Firefox and WebKit verification is `20261231T201709162Z-74352-bfss1r`. It uses both native type and placed paths on the same correctly owned shape, checks visible texture pixels, edits and exports the new occurrence name, and verifies byte-identical native IFC after Undo. This receipt is separate from the existing R370 qualification.

Both exact 66-entity mapped IFC4X3_ADD2 specimens passed IfcOpenShell 0.8.4 with whole-file EXPRESS rules and zero statements in `20270101T043900291Z-76399-pluytv` and `20270101T043900291Z-76398-zhybco`. The authenticated R372-based viewport candidate passed both real GPU backends and the software-only WebKit route, including section redraws and byte-exact native IFC exports. [Preview evidence](ifc-repeat-cpu-editor.md)
