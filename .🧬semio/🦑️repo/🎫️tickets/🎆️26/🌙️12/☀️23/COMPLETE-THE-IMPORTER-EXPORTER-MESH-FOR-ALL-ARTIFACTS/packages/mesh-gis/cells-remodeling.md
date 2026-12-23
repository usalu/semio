# 📸️ remodeling: import/export cells

State: written, **not yet compiled or tested** (see "Verification").

## Cells

All formats go through one table, `…/✳️any/🚪️io/🔀️exchange/🦀️.rs`; kinds come from `REMODELING_{IMPORT,EXPORT}_STDIO_KINDS` in the schema crate.

| Format | Import | Export | Editor | Third-party oracle in the test |
|---|---|---|---|---|
| glb/gltf | written | written (glb) | Import Model…, drop, Export As… | gltf |
| obj | written | written | same | tobj |
| stl | written (ascii and binary) | written (ascii) | same | stl_io |
| ply | written | written | same | ply-rs |
| las | written (points → sparse cloud) | written (cloud only) | same | las |
| dwg | new leaves | new leaves | same | none: no third-party Rust DWG reader (gap) |
| dxf | new leaves | new leaves | same; skipped entities reported | dxf |
| json | written (loads the document) | written | same | serde_json |
| txt (DSL) | written (loads the document) | written | same | none: native carrier |
| png | photo import (unchanged) | raster product, else texture, else rendered mesh view | Import photos / Export As… | png |

No cell is `n/a`.

## Editor
- New commands `importModel` (file open), `importModelFile` (also reached by a single-file drop on the Media drop zone), `exportModel {format}`; labels in English and German.
- A mesh or point set lands through mutations (`append-content`, `replace-mesh-result`, `replace-sparse`, `replace-dense`) in one edit. JSON and DSL load a whole document with `LoadDocument`, as the example picker and lowpoly do; that is not an edit in history.
- A notice after each export names what the file does not hold; import notices name what was dropped.
- The existing GLB "Export Mesh" streaming job (`mesh:out`) is unchanged.

## Test
`…/🚪️io/🧪️tests/🔀️exchange/🦀️.rs` with the neutral `🧫️fixtures/🔀️exchange.json`; dev-dependencies dxf, las, ply-rs, stl_io, tobj added.

## Verification
- `python3 mesh-matrix.py | grep remodeling` → `complete` (static: declared and mounted, not working).
- Nothing compiled or run. The local check was stopped unfinished; the fleet submission of the mesh check found no worker.
- Waiting for the central lock refresh of `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling` (and `…/🏭️bridge`); "manifests ready" was sent.

## Next step after the lock refresh
1. `bash fleet-when-fresh.sh --on any --seconds=900 --language=en cargo check "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling"` (in the background).
2. Tests of `semio-s-artifact-remodel-remodeling` (`exchange_tests`, `io_tests`) and of the editor crate (retained-command catalogue: 40 routes).
