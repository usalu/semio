# 🧬️ DWG codec model (published early for the scene and edits lanes)

Crate `semio_s_artifact_stdio_dwg_snapshot_objects_entities`. New `DwgEntityBody` variants; `body.common()` / `body.common_mut()` work for all.

| Variant | Struct | Geometry fields (WCS/OCS as stored) |
|---|---|---|
| `MText` | `DwgMTextEntity` | `insertion`(3), `x_axis_direction`(3), `height`, `rectangle_width`, `attachment` 1–9, `value` (raw MTEXT format codes), `style_handle`, `line_spacing_factor` |
| `Hatch` | `DwgHatchEntity` | `elevation`, `extrusion`, `solid`, `pattern_name`, `pattern_angle/scale`, `pattern_lines[{angle,base(2),offset(2),dashes}]`, `gradient{enabled,angle,colors[{position,color}]}`, `paths[{flags,edges,closed,has_bulges,vertices[{point(2),bulge}],boundary_handles}]`, `seeds`(x,y…) |
| | `DwgHatchPath` | `flags & 2` → polyline (`vertices`), else `edges` |
| | `DwgHatchEdge` | `kind`: `Line` `points`=[x1,y1,x2,y2]; `CircularArc` `points`=[cx,cy], `radius`, angles, `counter_clockwise`; `EllipticalArc` `points`=[cx,cy,majorX,majorY] (major relative to centre), `axis_ratio`; `Spline` `degree`, `knots`, `control_points`(x,y…), `weights`, `fit_points`(x,y…), `tangents` |
| `Solid`, `Trace` | `DwgSolidEntity` | `corners` 8 = four OCS (x,y); fill order 1,2,4,3; `elevation` |
| `Polyline2d` | `DwgPolyline2dEntity` | `flags & 1` closed, `elevation`, `vertex_handles`, `sequence_end_handle` |
| `Vertex2d` | `DwgVertex2dEntity` | `point`(3), `bulge`, `start_width`, `end_width`, `flags` |
| `Attribute`, `AttributeDefinition` | `DwgAttributeEntity` | TEXT fields (`insertion`(2), `height`, `rotation`, `value`, …) + `tag`, `prompt`, `flags` (1 = invisible) |
| `DimensionAligned` | `DwgAlignedDimensionEntity` | `extension_line_1/2`, `definition_point` |
| `DimensionAngular3Point` | `DwgAngular3PointDimensionEntity` | `vertex`, `extension_line_1/2`, `definition_point` (arc point) |
| `DimensionAngular2Line` | `DwgAngular2LineDimensionEntity` | `line_1_start/end`, `line_2_start`, `definition_point` (line 2 end), `arc_point`(2) |
| `DimensionRadius`, `DimensionDiameter` | `DwgRadialDimensionEntity` | `definition_point` (centre / near chord), `chord_point`, `leader_length` |
| `DimensionOrdinate` | `DwgOrdinateDimensionEntity` | `definition_point`, `feature_location`, `leader_endpoint`, `flags & 1` = X ordinate |
| `Leader` | `DwgLeaderEntity` | `points`(x,y,z…), `arrowhead`, `annotation_handle`, `dimension_style_handle` |
| `Ray`, `XLine` | `DwgRayEntity` | `point`(3), `direction`(3) |
| `MInsert` | `DwgMInsertEntity` | `insert: DwgInsertEntity`, `columns`, `rows`, `column_spacing`, `row_spacing` |
| `Opaque` | `DwgOpaqueEntity` | preserved verbatim; only `common` is meaningful (MLEADER, WIPEOUT, IMAGE, TOLERANCE, 3DSOLID, custom classes …). `DwgLogicalObject.class_name` names it |

Dimensions keep `DwgDimensionEntityCommon` as `.dimension` (its picture is the block `dimension.dimension_block_handle`).

`DwgLogicalObjectBody::Opaque(DwgOpaqueRecord)` = a non-entity kept verbatim.
Notices: `semio_s_artifact_stdio_dwg_snapshot_objects::dwg_notices(&drawing.objects) -> Vec<DwgNotice { handle, class_name, reason: DwgOpaqueReason::{UnknownClass, UnsupportedContent, Damaged}, detail }>`.
An opaque entity's `common` may be edited (layer, colour); it cannot be moved. Editors must not offer geometry edits for it.
