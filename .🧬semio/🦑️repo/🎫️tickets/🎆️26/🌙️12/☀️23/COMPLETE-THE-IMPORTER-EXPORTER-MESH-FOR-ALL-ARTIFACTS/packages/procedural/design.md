# Work package procedural: design decisions

## Shared rules
- One path per cell: format code lives in the artifact's leaf under `🚪️io/📥️import/🧩️deserializers/🗿️artifacts/<format>` or `🚪️io/📤️export/🧵️serializers/🗿️artifacts/<format>`. Editor tables, composer entries and io roots call the leaf. Delete the other route (no wrappers, no deprecations).
- A leaf composes a `🗄️stdio` codec (semio/drawing, semio/mesh, step, dxf, dwg, json); it never writes a format grammar itself.
- Declared in `import_stdio_kinds()` / `export_stdio_kinds()`, derived composition, composer entries and identity claims (`composition_route` claims name source and target, so two artifacts may claim the same target).
- Editor: reachable by file open / export choice, English and German labels, a diagnostic for every loss.
- Test: language-neutral fixture under `🧫️fixtures`, round trip, third-party oracle (test dependency only).

## generation2d
- Export leaves svg, pdf, png, dxf, dwg (new), json, txt own their writer; `serialize_noticed` drives the same writer the editor steps; `🗂️formats` only lists leaf rows. Add dwg, json, txt rows.
- Import leaves svg, dxf, dwg, pdf decode the drawing; `🖊️drawing` turns it into graph sources by calling them. Declare the kinds. json/txt load a whole document from the editor.

## Shared mesh codecs (semio/mesh), used by generation3d and process3d
- New: `serializers::artifacts::{dxf::v_r12,step::v_ap214}::any::{SemioMeshToDxf,SemioMeshToStep}` and `deserializers::artifacts::{dxf::v_r12,step::v_ap214}::any::{SemioMeshFromDxf,SemioMeshFromStep}`; `SemioMeshFormat::{Dxf,Step}` in `encode_mesh` / decode.
- DXF: triangles as `3DFACE`. STEP: faceted B-Rep of the triangles.
- Existing and reused: stl, obj, ply, gltf, las, dwg, png.

## generation3d
- Add export step, glb, dxf, json, png; import step, glb, dxf, ply. gltf means both `.gltf` and `.glb`.

## process3d
- Move step/obj/stl/glb out of the io root into leaves; add ply, gltf, dwg, dxf, png (export). STEP keeps the exact B-Rep path; mesh formats use the evaluated mesh and semio/mesh.
