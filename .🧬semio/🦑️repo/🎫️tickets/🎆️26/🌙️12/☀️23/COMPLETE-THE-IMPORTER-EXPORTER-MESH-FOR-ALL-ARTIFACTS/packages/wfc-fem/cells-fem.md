# 🏗️ fem cells (agent fem)

`written` = declared, mounted and wired, never compiled or run. No cell is done.

| artifact | format | direction | state | evidence |
| --- | --- | --- | --- | --- |
| fem 2d, fem 3d | input tables as csv (zipped, one file per table) and xlsx | import + export | written | tests `zipped_csv_tables_are_read_by_third_party_readers_and_read_back`, `xlsx_tables_are_read_by_a_third_party_reader_and_read_back` (csv, zip, calamine oracles); not run |
| fem 2d, fem 3d | results csv and xlsx | export | written | test `result_tables_hold_the_cantilever_solution` (analytic PL^3/3EI, calamine); not run |
| fem 2d | svg, dxf, dwg, pdf, png, stl, obj | export | written | tests `every_export_format_writes_a_file`, `exported_lines_are_read_back_as_the_same_members`; not run |
| fem 3d | gltf, obj, stl, ply, png, dxf, dwg, ifc | export | written | same test names; not run |
| fem 2d | dxf | import | written | test `a_third_party_dxf_becomes_members` (dxf crate); not run |
| fem 3d | dxf, dwg, ifc | import | written | `a_third_party_dxf_becomes_members`, `exported_lines_are_read_back_as_the_same_members`; not run |
| fem 2d, fem 3d | json, txt | import + export | written | existing leaves; not run |
| fem 2d, fem 3d editors | exportMedia, loadMediaRequest, importMediaFile (EN, DE) | command | written | editor command tests extended (wire bytes written by hand); not run |

Tests: `…/🚪️io/🔀️exchange/🧪️tests/🔬️unit/🦀️.rs`, fixture `…/🔀️exchange/🧫️fixtures/🔣️.json` per artifact.

## n/a

- "import gltf", "import obj", "import stl", "import ply" (3d): a surface mesh holds no nodes, members, materials, supports or loads
- "import obj", "import stl" (2d): the same reason
- "import png", "import svg", "import pdf": a picture of the structure holds no analytical model

## Gaps

- 3d glb (binary glTF): only JSON glTF is exported.
- 2d import dwg: not wired (DXF only).

## Shared issues

- Blocker g1-m21-378: fem `🧬️schema/🏗️structure/🦀️.rs` (2d, 3d) lacks `FemSupportSpring` and `FemLoad` variants its users name, and the 2d editor enum lacks commands the play app dispatches. fem probably does not compile until that is synchronized.
- Lock files of the fem workspaces not yet refreshed for the new dependencies ("manifests ready" sent).
- Fleet store blocked by a network-volume consent prompt; local builds limited by replica memory (blocker g1-m21-377).
