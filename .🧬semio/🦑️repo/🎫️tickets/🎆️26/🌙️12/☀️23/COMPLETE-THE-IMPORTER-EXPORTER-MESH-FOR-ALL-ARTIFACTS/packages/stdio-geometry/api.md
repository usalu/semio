# 🔀️ Byte API for domain plugins (package `stdio-geometry`)

Domain plugins never call a codec crate or reimplement a format. They project their document into a **stdio semio hub snapshot** and call one function. All functions are synchronous, pure (bytes in, value out) and report every adjustment.

Status column: **now** = callable today; **adding** = being added by this package, signature is final.

## Meshes: `SemioMeshSnapshot`

| Crate | Item | Status |
|---|---|---|
| `semio-s-artifact-stdio-semio-mesh` | `schema::snapshot::{SemioMeshSnapshot, SemioMesh, SemioPrimitive, SemioMaterial, SemioTexture, SemioTopology}` | now |
| `semio-s-artifact-stdio-semio-mesh` | `io::SemioMeshFormat::{Stl, Obj, Ply, Gltf, Las, Dwg, Png}` | now |
| `semio-s-artifact-stdio-semio-mesh` | `io::SemioMeshFormat::Dxf` | written by `mesh-gis` |
| `semio-s-artifact-stdio-semio-mesh` | `io::SemioMeshFormat::{StlBinary, PlyBinary, Glb}` | adding |
| `semio-s-artifact-stdio-semio-mesh-export` | `encode_mesh(&SemioMeshSnapshot, SemioMeshFormat) -> Result<Vec<u8>, String>` | now |
| `semio-s-artifact-stdio-semio-mesh-export` | `encode_mesh_reporting(&SemioMeshSnapshot, SemioMeshFormat) -> Result<Noticed<Vec<u8>>, String>` | adding |
| `semio-s-artifact-stdio-semio-mesh-import` | `decode_mesh(&[u8], SemioMeshFormat) -> Result<SemioMeshSnapshot, String>` | now |

- `decode_mesh` takes ASCII or binary STL and PLY, and `.gltf` or `.glb`, for either variant of the pair.
- `Stl` writes ASCII, `StlBinary` writes binary; `Ply`/`PlyBinary` likewise. `Gltf` writes one `.gltf` JSON with data URIs; `Glb` writes one binary file. Offer `StlBinary`, `PlyBinary` and `Glb` to users by default.
- `Png` is export-only.

## Drawings: `SemioDrawingSnapshot`

| Crate | Item | Status |
|---|---|---|
| `semio-s-artifact-stdio-semio-drawing` | `schema::snapshot::{SemioDrawingSnapshot, DrawCanvas, DrawLayer, DrawNode, PathSegment, DrawStyle}` | now |
| `semio-s-artifact-stdio-semio-drawing` | `io::SemioDrawingFormat::{Svg, Dxf, Dwg, Png}` | now |
| `semio-s-artifact-stdio-semio-drawing` | `io::SemioDrawingFormat::Pdf` (import reads paths and text of every page, one layer per page) | written, not yet compiled |
| `semio-s-artifact-stdio-semio-drawing-export` | `encode_drawing`, `encode_drawing_reporting` (page axis, y down), `encode_world_drawing` (DXF/DWG, y up) | now |
| `semio-s-artifact-stdio-semio-drawing-import` | `decode_drawing(&[u8], SemioDrawingFormat) -> Result<Noticed<SemioDrawingSnapshot>, String>`, `decode_world_drawing` | now |

`Noticed<T> { value, notices }` is `semio_framework_diagnostic::notice::Noticed`; `notice_line` renders one notice for the user. Show the notices: that is the "faithful" rule of the plan.

## Other hubs

| Hub | Functions (`-export` / `-import` crate of the subset) | Formats | Status |
|---|---|---|---|
| image | `encode_image`, `decode_image` | png jpg gif bmp tiff; svg, pdf export-only | written, not yet compiled |
| cad (2D drafting) | `encode_cad`, `decode_cad` | dxf dwg step | written, not yet compiled |
| brep | `encode_brep`, `decode_brep` | step dwg (dxf follows) | written, not yet compiled |
| model | `encode_model`, `decode_model` | ifc bcf | written, not yet compiled |

Each has a `SemioImageFormat` / `SemioCadFormat` / `SemioBrepFormat` / `SemioModelFormat` enum in the subset's `io` module, and returns `Noticed<_>`.

## Cargo

Add the three crates you need as `{ workspace = true }` dependencies. The mesh export crate's default features `dwg` and `png` must stay on for `encode_mesh`.
