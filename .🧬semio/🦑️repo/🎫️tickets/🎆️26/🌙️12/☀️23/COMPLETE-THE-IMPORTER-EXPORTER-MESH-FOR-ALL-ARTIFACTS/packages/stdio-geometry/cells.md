# 📋️ Cells of package `stdio-geometry`

**Snapshot while work is running (2026-12-23). Nothing below marked `written` has been compiled or tested yet.**
States: `done` (test run and green), `written` (code and test in the tree, not yet run), `existing` (leaf was there before this package, not re-run), `working` (a subagent holds it), `gap`, `n/a`.

## Hub subsets `🧿️semio/v1`

| Subset | Format | Import | Export | Oracle | Note |
|---|---|---|---|---|---|
| mesh | stl obj ply gltf las dwg | existing | existing | mesh oracle | hub `mesh` IO is claimed by `mesh-gis` |
| mesh | dxf | working (`mesh-gis`) | working (`mesh-gis`) | dxf | |
| mesh | png | n/a: a picture carries no geometry | existing | | |
| mesh | glb, binary stl, binary ply | existing | gap | | export variants wait for `mesh-gis` to release the folder |
| cad | dxf | written | written | `dxf` | |
| cad | step | written | written | `ruststep` | only lines and circles; the rest is reported |
| cad | dwg | written | written | none: no third-party DWG reader is available | round trip only |
| cad | svg pdf png | n/a: page graphics belong to `drawing` | n/a | | |
| brep | step | written | written | `ruststep` | |
| brep | dwg | written | written | none, as above | exact wireframe plus planar 3/4-sided faces; losses reported |
| brep | dxf | gap | gap | `dxf` | waits for the DXF codec's `3DFACE`/`SPLINE` |
| brep | gltf obj stl ply | n/a: tessellation goes through `mesh` | n/a | | |
| model | ifc | written | written | `ruststep` | |
| model | bcf | written | written | `zip` | export holds topics only; the rest is reported |
| model | gltf dxf dwg | n/a: the hub model holds geometry references, not geometry | n/a | | |
| drawing | svg dxf dwg | existing | existing | dxf oracle | DXF R13+ reading: working |
| drawing | pdf | written | written (`encode_drawing`) | `lopdf` | paths, text, axial/radial gradients; images and patterns reported |
| drawing | png | n/a: a raster carries no vector geometry | existing | raster oracle | |
| image | png jpg gif bmp tiff | written | written | raster oracle | byte API `encode_image`/`decode_image` |
| image | svg pdf | n/a: import stays explicit error | written | | |

## Codec gaps (`🗄️stdio` artifacts)

| Codec | Gap | State |
|---|---|---|
| dxf | R13+ entities (LWPOLYLINE, ELLIPSE, SPLINE, MTEXT, 3DFACE, POINT, MESH, polyface) | working |
| las | point formats 4–10, 1.4 header | working; LAZ stays out, refused with a message |
| tiff, bmp | LZW/Deflate/16-bit reading; V4/V5 headers, RLE | working |
| gltf | external buffers, node transforms, materials | working |
| obj | `.mtl` | working |
| stl, ply | binary reading | existing, already worked |
| dwg | AC1015 (R2000) and older are refused; writing is AC1024 only | gap, not attempted |

## Byte API
See `api.md`. `encode_cad/decode_cad`, `encode_model/decode_model`, `encode_brep/decode_brep` are written.

## Tests run
None yet. `cargo check` of the `cad` and `model` hub crates is queued. A fleet check of `🧿️semio` found no worker (2026-12-23 22:10). Locks of `🧿️semio`, `🧊️gltf`, `🗽️obj`, `🖋️dxf`, `☁️las`, `🪟️bmp`, `🖼️tiff` await the coordinator's central refresh.

## Resume here (order)
1. After the lock refresh, compile and test `🧿️semio` drawing, cad, mesh export/import crates (`repo capacity run --memory=1500 -- repo cargo --store=shared --configuration=prototype -- test --manifest-path <🧿️semio/Cargo.toml> -p <crate> --lib`).
2. `-p semio-s-artifact-stdio-dxf-snapshot` (DXF R13+ reading is written).
3. brep, model, image hub crates.
4. `semio-s-artifact-stdio-gltf-model-schema`, `semio-s-artifact-stdio-obj-inferences` (glTF buffers/transforms/materials and OBJ `.mtl` are written).
5. Only then: mesh leaves use the glTF/OBJ helpers (`default_scene_mesh_instances`, `gltf_material`, `resolve_external_buffers`, `face_materials`, `parse_mtl`, `write_mtl`); binary STL/PLY and GLB export; brep DXF.
- GIF export: opaque black no longer shares the transparent palette entry (reported by `wfc-fem`); test `opaque_black_stays_opaque_next_to_transparent_pixels` in `semio-s-artifact-stdio-semio-image-export` checks it with the `gif` decoder behind `image`; written, not yet run.
- 🔺️mesh/🚪️io released by mesh-gis (2026-12-24): StlBinary/PlyBinary/Glb/encode_mesh_reporting are this package's, after the written codecs pass. Mesh DXF leaves (theirs) never compiled. Keep the dxf dependency in the mesh export Cargo.toml.

## Fleet runs, 2026-12-24
- glTF import unit: not run (test file not yet on the workers).
- LAS natural unit: compile error in the oracle call (`las` 0.11 has no `Reader::points`), fixed, resubmitted.
- BMP headers unit: not run. `semio-s-artifact-stdio-bmp` mutation and canonical tests (not this package's files) no longer compile: `PaintDirectRegion::{diff,inverse}` missing, `RetainedWorkPoll::unwrap`, borrow of `decode_steps`.
- TIFF document unit: not run (scheduler had no registration for g1-m10), resubmitted.
