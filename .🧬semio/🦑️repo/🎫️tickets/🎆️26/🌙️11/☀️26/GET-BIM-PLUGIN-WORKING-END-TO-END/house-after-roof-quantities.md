# House IFC4 after roof quantities

IfcOpenShell 0.8.4.post1 opened both held exports; they have identical product IDs, types, tags and GlobalIds for this sequence. The immediate family after the last Main Roof layer relation #4821 is four Qto_CoveringBaseQuantities sets, with Width, GrossArea and NetArea followed by set and relation. Width is in metres; areas in square metres. Runs 20261213T085746675Z-71060-l5givo and 20261213T085754468Z-71169-efsdba.

| Product / tag | Rows including relation | Width | GrossArea | NetArea |
|---|---|---:|---:|---:|
| #2022 ce-g-kitchen | #4822–4826 | 0.0625 | 16.47 | 16.47 |
| #2036 ce-g-living | #4827–4831 | 0.0125 | 28.67 | 28.67 |
| #2046 ce-u-child | #4832–4836 | 0.0625 | 19.52 | 19.52 |
| #2053 ce-u-master | #4837–4841 | 0.0125 | 25.62 | 25.62 |

The warm ceiling writer maps these to takeoff row.width, row.gross_area and row.net_area; no 3D slope-area assumption is implied by these captured values. The first three geometry sources are OriginalCeilingQuad and the fourth OriginalRakedCeilingQuad. Their source lends flat geometry and corners via geometry_step / corners_step, while raked geometry lends depth_step and point_step; identity_step supplies the source identity. The private fixture retains the kitchen and raked sources, body and product until final retirement, but its loop explicitly retires the second and third flat source, outline, placement, body and product as each next ceiling is produced. Any later typed QTO publication needs a compact scoped proof captured before that retirement, or must retain the required owners. The existing spatial containment receipt proves the emitted product but does not itself supply area and width.

Subsequent quantity order: three stair flights #4842–4853, four railings #4854–4869, two ramp flights #4870–4877, three landing slabs #4878–4889, ramp #4890–4896, twelve component groups #4897–4956, cable carrier #4957–4962, twelve spaces #4963–5082, three zone totals #5083–5106, five dimension values #5107–5121. The next property set begins at #5122 and its Semio_Authoring relation is #5124. No new material association is interleaved into this range. These are historical capture observations, not proof of current source execution.

## Independent geometry vectors

For each capture IfcOpenShell triangulated each actual product body; each has 8 vertices and 12 triangles. Shapely unioned the XY projections of nondegenerate faces. Independent surface area summed the 3D areas of faces with positive Z normal. Run 20261213T085935487Z-71705-4737yz.

| Tag | Width quantity | Gross / net quantity | Shapely XY area | 3D top face area |
|---|---:|---:|---:|---:|
| ce-g-kitchen | 0.0625 | 16.47 | 16.470000000000002 | 16.470000000000002 |
| ce-g-living | 0.0125 | 28.67 | 28.670000000000005 | 28.670000000000005 |
| ce-u-child | 0.0625 | 19.52 | 19.520000000000003 | 19.520000000000003 |
| ce-u-master | 0.0125 | 25.62 | 25.620000000000005 | 25.640509672803507 |

The warm ceiling_quantity calculates gross from the plan boundary, net from gross less holes, and width as the sum of nonnegative authored layer thicknesses. The raked slope area is a separate takeoff field, not the IFC gross/net field. The flat extrusion source instead forms a depth from inferred bounds, where subtraction may change the floating bits; do not infer the raw takeoff width by that subtraction. The IFC text stores rounded values.

The warm ceiling emitter records the literal Qto_CoveringBaseQuantities and the authored id. The data emitter resolves the emitted product back to its authored id and forms the raw rooted key as <id>:Qto_CoveringBaseQuantities for both the IfcElementQuantity and its IfcRelDefinesByProperties. For example, the first is ce-g-kitchen:Qto_CoveringBaseQuantities; the other keys replace the prefix with the corresponding tag above.
