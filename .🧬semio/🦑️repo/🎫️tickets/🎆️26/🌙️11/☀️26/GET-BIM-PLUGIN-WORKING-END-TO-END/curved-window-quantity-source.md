# Curved window quantity source

The House curved windows at authored opening ordinals 6, 7 and 8 map to IFC products #1103, #1124 and #1145. IfcOpenShell independently read both historical captures `acceptance-1796803866284-2d4b3063/Family-House.ifc` and `house-content-preview/ifc-flight-without-body.ifc`. Each product has overall height 1.6 and width 0.9, with height, width and area quantities [1.6, 0.9, 1.44].

The completed curved opening owner holds a typed `OriginalIfcCurvedWindowProof` and cuts; `CurvedBayWall::opening_host_at` supplies the original curve proof and opening index. Capture must occur inside the existing issuance loop after each successful fill and before advancing to the next opening. The staged source proof captures width and height from the authenticated geometry, computes area, and checks the same read lease, revision, operation, generation and source parent on later access. The writer also authenticates the product receipt.

The private source and export hook passed rustfmt parsing. Compilation and integration were not run.
