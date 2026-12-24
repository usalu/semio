# gisterrain io cells

State on 2026-12-24: implemented, nothing compiled or run. The lock is refreshed; the fleet had no eligible worker (pinned to g1-m13, absent). The coordinator submits the check after lowpoly and remodeling. `mesh-matrix.py` reports `complete`.

All mesh cells go through `🚪️io/🔀️exchange/🦀️.rs` (inferences crate). Tests named below are in `🚪️io/🔀️exchange/🧪️tests/🔬️unit/🦀️.rs`, fixture `🚪️io/🔀️exchange/🧫️fixtures/🔣️.json`.

| cell | state | test (not yet run) | third-party oracle |
|---|---|---|---|
| export gltf, glb | implemented | the_gltf_crate_reads_gltf_and_glb, every_format_round_trips_the_authored_grid | gltf |
| export obj | implemented | tobj_reads_the_obj | tobj |
| export stl | implemented | stl_io_reads_the_stl_and_its_binary_form_imports | stl_io |
| export ply | implemented | ply_rs_reads_the_ply | ply-rs |
| export las | implemented | the_las_crate_reads_the_las | las |
| export dwg | implemented | every_format_round_trips_the_authored_grid | none exists for DWG |
| export dxf | implemented | the_dxf_crate_reads_the_dxf | dxf |
| export png | implemented | the_png_crate_reads_the_picture | png |
| export json, txt | implemented | every_format_round_trips_the_authored_grid | serde_json (existing txt test) |
| import gltf, glb, obj, stl, ply, las, dwg, dxf | implemented | every_format_round_trips_the_authored_grid, fixture_files_are_sampled_into_the_elevation_grid | stl_io (binary STL input) |
| import json, txt | implemented | every_format_round_trips_the_authored_grid | - |
| import/export GeoJSON | existing, unchanged | existing editor tests | - |

No cell is n/a.

## Behaviour
- Mesh export writes true metres (document exaggeration not applied, notice), local metres around the grid centre, no CRS (notice); overlays omitted (notice). PNG keeps the exaggeration.
- glTF/GLB are Y up; all other formats Z up.
- Import samples triangles or points into the 2..129 grid: highest height wins (overhang notice), uncovered nodes are marked missing (gap notice), irregular input is resampled (notice), projected coordinates are recentred (notice). Placement is the current grid centre, else 0N 0E (notice).
- GeoJSON keeps WGS84 both ways and refuses a `crs` member (existing codec).

## Editor
`importTerrain` (picker), `importTerrainFile` (drop, stepwise and cancellable), `exportTerrainFile {format}`; en and de labels, faults and notices. `.json` drops stay with GeoJSON; the picker accepts `.json`. Editor command tests, retained-limits fixture and `🚪️io/🧪️tests/🔬️unit` updated.

## Not run
Everything: no build, no tests. Pre-existing and also not run: the mounted editor tests (the retained-limits tool list was already behind by two ids, `exportElevationGrid` was missing from the test filter; both adjusted).

## Open outside this scope
- stdio glTF import ignores node transforms; gisterrain applies them itself.
- GeoJSON editor import is limited to 24 KiB while the action description says 256 KiB.
