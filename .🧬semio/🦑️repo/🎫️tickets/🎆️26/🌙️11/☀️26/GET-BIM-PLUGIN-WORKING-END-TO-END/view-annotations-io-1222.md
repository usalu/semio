# IFC and storey_of: annotations hosted on a view

Implemented in the live tree.

## Findings

- IFC export: `io/export/ifc/annotations` skips `on: View` silently.
- IFC import reads no annotation at all, storey-hosted ones included. "Read back" is a new import stage for every annotation, not a fix.
- Views and annotation styles are not written to IFC, so both must travel with the annotation, or import cannot restore a view-hosted one.
- `editor/entities/project-and-lookup::storey_of` returns the view id for a view-hosted annotation.
- gbXML: writes no annotations by design (stated in its header). No DXF writer exists. PDF, SVG and sheet writers draw from `view_linework`, which holds view-hosted annotations.

## Design

- `storey_of`: a `view` resolves to the storey of `resolved(view)` (none for a section or elevation); a parent that is a view resolves through it.
- Export: one `IfcGeometricRepresentationSubContext` per annotated view (`TargetView` PLAN_VIEW, SECTION_VIEW or ELEVATION_VIEW, `TargetScale` 1/scale, `UserDefinedTargetView` the view name). Representation from `inferred.view_linework[view]`. Plan detail: contained in its storey. Section and elevation: contained in the building, placed in the plane (local X along the plane, local Y up).
- `Semio_Authoring`: the annotation record, its style record, and for a view host the view record (and the parent view of a detail).
- What cannot be written is counted in one note per reason.
- Import: stage `annotations` after `attach` and `components`: restore styles, views (remapping building and storey ids), then annotations (remapping element ids in anchors and tags). An `IfcAnnotation` without `Semio_Authoring` is reported with a count.
- Check: the export needs `view_linework` in its inference selection.
- Tests: fixture with a detail-view note and a section-view dimension; round trip; `ifcopenshell` reads kind, text, context `TargetView`, scale and placement. `storey_of` unit cases.

## Done (live, not compiled)

As designed. Views travel only with their annotations. No ifcopenshell case yet: it needs a committed export of a model with view annotations, which only a compiled exporter can write.
