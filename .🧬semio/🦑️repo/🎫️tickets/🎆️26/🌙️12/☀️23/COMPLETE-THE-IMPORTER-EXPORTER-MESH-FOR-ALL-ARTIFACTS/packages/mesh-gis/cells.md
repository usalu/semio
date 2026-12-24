# 🗺️ mesh-gis: cells (state 2026-12-24 01:30)

**No cell is done.** Nothing in this package has compiled or passed a test. "written" means leaf, declaration, mount and editor path exist in source; `mesh-matrix.py` agrees for lowpoly, remodeling and gisterrain.

| Artifact | State | Cells | Detail |
|---|---|---|---|
| lowpoly | written | gltf/glb, obj, stl, ply, dwg, dxf, json, txt IE; las, png E. n/a: las import (no faces), png import (no geometry) | cells-lowpoly.md |
| remodeling | written | gltf/glb, obj, stl, ply, las, dwg, dxf, json, txt IE; png E | cells-remodeling.md |
| gisterrain | written | gltf/glb, obj, stl, ply, las, dwg, dxf, json, txt IE; png E; GeoJSON (existing path, import limited to 24 KiB although described as 256 KiB) | cells-gisterrain.md |
| gismap | gap, stopped | g1-m07 is rewriting it (ticket 26/11/22/GIS-PLUGIN-END-TO-END); their new files are not on this Mac | cells-gismap.md |
| semio mesh DXF (shared stdio) | written | `SemioMeshFormat::Dxf`, `SemioMeshFromDxf`, `SemioMeshToDxf`, oracle = `dxf` crate | tests in the two dxf leaf folders |

## Commands run and results
- `test -p semio-s-artifact-lowpoly-lowpoly-io --lib` (local, three times): failed in shared framework crates (`semio-os-io`, then `semio-plugin-instance-jobs`); the fourth attempt got no memory. Our crates were never reached.
- `cargo check` lowpoly (fleet, 01:27 and 01:29): no worker ("g1-m13 excluded by absent", "No other machine can take the action").
- `cargo check` gisterrain (fleet, several): no worker.
- DXF mesh tests and every remodeling test: never ran.
- Shared mesh check `🔀️io-mesh` (run once by the lowpoly writer): lowpoly row passed; 18 failures in other artifacts' rows.

## To run, in this order
1. `cargo check` + lib tests: lowpoly (`-io`, `-commands`), remodeling, gisterrain.
2. `test -p semio-s-artifact-stdio-semio-mesh-import --lib dxf` and `…-mesh-export --lib dxf`.
3. After g1-m07's files arrive: gismap (svg and pdf import are missing on both sides).

## Notes
- The mesh export `Cargo.toml` lost its dxf dependency to a file restore at 00:21 and was re-added at 01:2x; check it is still there.
- DWG has no third-party Rust reader: DWG cells rest on our own round trip.
