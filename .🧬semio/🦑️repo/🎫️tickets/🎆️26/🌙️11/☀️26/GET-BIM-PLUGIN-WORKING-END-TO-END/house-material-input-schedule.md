# House material input schedule

Warm source: export/🏗️ifc/🦀️.rs STAGES; data/🦀️.rs emit_types and emit_links; walls, wall-sweeps, frame, horizontal, ceilings, circulation and ramps emitters. This is insertion order before stable sorting by definition IFC ID; it describes retained House IFC4 captures, not a universal hard-coded count.

| Stage | House bindings | Insertion order |
| --- | ---: | --- |
| types | 15 | 13 layer-set/type pairs: wall 6, slab 3, ceiling 2, roof 2; then column type #343 and beam type #350 direct material. |
| walls | 30 | One usage per issued wall, source/emission order #503 through #923; retain IfcWallMaterialInput before carrier close. |
| wall-sweeps | 7 | #1733, #1752, #1771, #1790, #1809, #1828, #1847; source sweep then run. Emitted run count is not source sweep count. |
| frame | 2 | Column #1864 then beam #1872, both steel #210. |
| slabs-and-roofs | 12 | Slab usages #1881, #1904, #1930, #1956, then roof parts #1965, #1971, #1977, #1985, #1991, #1997, #2003, #2009. |
| ceilings | 4 | Usage #2022, #2036, #2046, #2053; retain IfcHorizontalMaterialInput before repeated owners retire. |
| stairs-and-railings | 6 | Warm emitter iterates stairs first, then railings. The six binding events are railing infill #2100, parent #2094, baluster #2112, parent #2106, parent #2118, parent #2124; part_of inserts before parent material. |
| ramps | 1 | Ramp #2126 to concrete #114, staged IfcRampMaterialBinding. |

Total 77 = 15 + 30 + 7 + 2 + 12 + 4 + 6 + 1; grouping produces 58 relationship rows. Stable per-definition ordering matters: steel is #343,#350,#1864,#1872,#2112,#2106,#2118,#2124; timber is #1733,#1752,#1771,#1790,#1809,#1828,#1847,#1977,#1991,#2100,#2094. Sorting related IDs would be wrong.

## Scope and no-binding conditions

Warm stages add a binding only when a product or part was emitted and its material definition lookup succeeds. Wall/slab/ceiling usage additionally requires a resolved layer set; roof iterates inferred solid groups with a generated mesh and records groups whose material exists. A rail may omit baluster/infill (no mesh) or omit a material lookup; the parent may also lack its material. Stairs generate parts via part_of and may or may not have a material group; House stairs contribute zero. Ramp material is optional on failed lookup. Curtain members use material lookup too; the retained House has no additional curtain bindings. Other stages are not inferred empty solely from the numeric fixture.

Count and coverage must derive from the same immutable read and issuance predicates, not from 77 alone. Available hooks include ifc_wall_type_inventory_len, ifc_slab_type_inventory_len, ifc_ceiling_type_inventory_len, ifc_roof_type_inventory_len; ifc_column_type_inventory_len and ifc_beam_type_inventory_len; ifc_wall_sweep_count; ifc_slab_product_count, ifc_ceiling_product_count, ifc_roof_product_count; ifc_material_inventory_len and ifc_material_at; ifc_roof_layer_at and ifc_ramp_material_at. Scan source and paid emitted-product proofs for resolved material and group/run multiplicity; source dictionary lengths alone cannot prove skipped material, missing inferred body, or split sweep runs. Wall owner has material usage proof; compact roof layer, ramp and horizontal inputs authenticate graph bindings. A completeness certificate must cover every applicable source event, including zero-binding events, reject duplicate, missing and reordered events, and freeze before publication. Current ledger ordered() checks only sort and graph nonce.
