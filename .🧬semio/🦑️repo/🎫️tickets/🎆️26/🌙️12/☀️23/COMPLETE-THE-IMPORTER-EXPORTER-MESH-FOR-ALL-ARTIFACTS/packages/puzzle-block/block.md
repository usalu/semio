# Block: importer and exporter cells

`mesh-matrix.py` reports 2d, 3d and 5d complete (declarations and mounted leaves). Nothing is compiled or run yet: manifests were just completed, locks await refresh.

| cell | state | proving test | command | result |
|---|---|---|---|---|
| exchange module (shared by the editors) | written | `🔨️modules/🔀️exchange/🧪️tests/🔬️unit` | `cargo check` block root | pending |
| 3d export gltf/glb, obj, stl, ply, png | written | `🧊️3d/…/🚪️io/🧪️tests/🧊️mesh-files` | `cargo check` 3d | pending |
| 3d import gltf/glb (adds a representation) | written | same | same | pending |
| 3d json/zip | written | same | same | pending |
| 3d editor export/import commands | written | editor unit tests | same | pending |
| 5d export gltf/glb, obj, stl, ply, png | written | `🖐️5d/…/🚪️io/🧪️tests/🧊️mesh-files` | `cargo check` 5d | pending |
| 5d import gltf/glb, json/zip | written | same | same | pending |
| 5d editor export/import commands | written | editor unit tests | same | pending |
| 2d export svg, dxf, dwg, pdf, png | written | `◻️2d/…/🚪️io/🧪️tests/🖼️picture-files` (roxmltree, acadrust, lopdf, png) | `cargo check` 2d | pending |
| 2d import svg, dxf, dwg, pdf | written | same | same | pending |
| 2d json/zip | written | same | same | pending |
| 2d editor export/import commands | written | editor unit tests | same | pending |

## Decisions and open points

- Mesh formats take the first representation that has a mesh url; other representations, vortices and grips are reported as not exported.
- Segmented (large) downloads carry no loss notice.
- Imported documents are limited to 4 MiB, an imported part url to 1,000,000 characters (one-item store limit).
- `/mesh/...` package asset declarations are not registered anywhere (same for puzzle); `data:` urls work.
- 2d picture: presentation shape as the outline (default size from the handle radii), each handle template as a 6-unit circle at `radius`/`angle` (100 drawing units per unit), labelled with its handle kind. Import replaces presentation shape, size and handles and keeps the rest.
