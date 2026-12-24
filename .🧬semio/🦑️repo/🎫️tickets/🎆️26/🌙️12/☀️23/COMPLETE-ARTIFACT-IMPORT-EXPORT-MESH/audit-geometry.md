# 🧭 Geometry artifact import/export audit (read-only)

Scope: `✏️s/🔌️plugins/` puzzle (2d, 3d, 5d), block (2d, 3d, 5d), cad, lowpoly, bim, process (process3d), procedural (generation2d, generation3d), remodel, wfc (2d, 3d, bitmap, grid2d, grid3d), fem (2d, 3d), gis (gismap, gisterrain).

## Registration mechanisms found

There are two registries. Only one of them is what `io_route` walks.

| Code | Type | Declared via | Registered by | Visible to `io_route` |
|---|---|---|---|---|
| IO | `IoEntry` (`serializer_entry`, `deserializer_entry`, `*_text`) | subset `IoDeclaration { entries: ... }` (`🚪️io/🦀️.rs` `io()`) | `io_register` into `io_mechanism_registry` (`🧭️io-mechanism/🦀️.rs:423`), called from `🛬️lifted/🌳️tree/🦀️.rs:120` | yes (`io_route` reads only this map, `🧭️io-mechanism/🦀️.rs:519-527`) |
| CMP | `ComposerEntry` (`composer_entry_of`, `serializer_entry_of`, `deserializer_entry_of`, literal rows) | `.composers(...)` in the artifact `🦀️.rs`, or subset `register()` / `declare()` | `register_composer_entries` / `io_registry()` (`📇️composer-entries/🦀️.rs`) | no, unless `io_registry` feeds `io_mechanism_registry` (not found; unconfirmed) |

Consequences:
- The semio hubs themselves (`s.stdio.semio` mesh, brep, drawing, image) register their converters as CMP (`🗄️stdio/.../🔺️mesh/🚪️io/📥️import/🦀️.rs:96` uses `deserializer_entry_of`, `📤️export/🦀️.rs:109` uses `serializer_entry_of`). So `io_route` cannot see any hub edge. Routes through hubs are only resolved by `io_dispatch` / `io_compose_via` (`🌉️compose-dispatch/🦀️.rs:59,89`), which read the composer registry.
- `io_route` therefore only sees the IO rows: puzzle 2d/3d/5d, block 2d/3d/5d, bim model, fem 2d/3d, remodel, wfc bitmap, wfc grid2d.
- Fidelity values of CMP rows were not extracted (unconfirmed for every CMP row).
- Empty stubs: 78 non-test `pub fn register() {}` leaves in scope. They are leaf placeholders; the real rows sit in the parent `entries()` / `ComposerEntry` table. None of the stubs is a registration point.
- Always-error leaves: none confirmed. The `Err(ComposeError ...)` lines in composers are only "no source in a known read dialect" fallbacks. Validation refusals in obj/ply importers are data checks.

Hub subsets (for reference): `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/{🔺️mesh,🧊️brep,🖊️drawing,🖼️image}`. Hub converters (all CMP):
- mesh in: gltf, las, obj, ply, stl; out: gltf, las, obj, ply, png, stl
- brep in/out: step
- drawing in: dxf, pdf, svg; out: dxf, pdf, png, svg
- image: no ENTRIES found in its io folder (unconfirmed beyond that)

Dialect strings (`artifact_kind` / standard / subset `*` unless noted):

| Artifact | Dialect |
|---|---|
| puzzle 2d | `s.puzzle.puzzle2d` |
| puzzle 3d | `s.puzzle.puzzle3d` |
| puzzle 5d | `s.puzzle.puzzle5d` |
| block 2d | `s.block.block2d` |
| block 3d | `s.block.block3d` |
| block 5d | `s.block.block5d` |
| cad | `s.cad.cad` |
| lowpoly | `s.lowpoly.lowpoly` |
| bim model | `s.bim.model` |
| process3d | `s.process.process3d` |
| generation2d | `s.procedural.generation2d` |
| generation3d | `s.procedural.generation3d` |
| remodel | `s.remodel.remodeling` |
| wfc 2d | `s.wfc.wfc2d` |
| wfc 3d | `s.wfc.wfc3d` |
| wfc bitmap | `s.wfc.bitmap` |
| wfc grid2d | `s.wfc.grid2d` |
| wfc grid3d | `s.wfc.grid3d` |
| fem 2d | `s.fem.fem2d` |
| fem 3d | `s.fem.fem3d` |
| gismap | `s.gis.gismap` |
| gisterrain | `s.gis.gisterrain` |

Hub edge notation: "hub-in" = edge from a format or artifact into `s.stdio.semio@v1/<subset>`; "hub-out" = edge from that hub into a format or artifact. Neither was found registered for any scope artifact, so every hub column below reads "missing" (confirmed by grep: no scope converter has `Dialect` with `subset("mesh"|"brep"|"drawing"|"image")` as its INTO or FROM).

## Per-artifact edges

### puzzle

| Artifact | Dir | Edge | Counterpart | Fidelity | Mech | Registered at |
|---|---|---|---|---|---|---|
| puzzle 2d | `🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io` | import | json | Exact | IO | `📇️routes/🦀️.rs:72-79` via `routes::rows()` |
| puzzle 2d | same | import | txt | Exact | IO | same |
| puzzle 2d | same | export | json | Exact | IO | same |
| puzzle 2d | same | export | txt | Exact | IO | same |
| puzzle 2d | same | export | dwg | Exact (unconfirmed) | IO | same |
| puzzle 2d | same | export | dxf | Exact (unconfirmed) | IO | same |
| puzzle 2d | same | export | png | Exact (unconfirmed) | IO | same |
| puzzle 2d | same | export | svg | Exact (unconfirmed) | IO | same |
| puzzle 2d | `📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4` | export | pdf | Lossy | IO | only in `entries()` at `pdf/🦀️.rs:34`, but the root `entries()` uses `routes::entries()` (`🦀️.rs:101`). The pdf route is added only in `artifact()` of that file. Registration is conditional on the composition root; unconfirmed where it is used |
| puzzle 2d | - | hub-in (drawing) | - | - | - | missing; `puzzle2d_board_drawing` (`🚪️io/🦀️.rs:71`) is internal to the dxf/svg/png/dwg/pdf exports |
| puzzle 2d | - | hub-out (drawing) | - | - | - | missing |
| puzzle 3d | `🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io` | import | json, txt | Exact | IO | `📇️routes/🦀️.rs:42-45` |
| puzzle 3d | same | export | json, txt | Exact | IO | same |
| puzzle 3d | - | hub-in/out (mesh, brep) | - | - | - | missing (no mesh/brep converter at all) |
| puzzle 5d | `🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io` | import | json, txt, zip | Exact (unconfirmed) | IO | `📇️routes/🦀️.rs:61-67` |
| puzzle 5d | same | export | json, txt, zip, png | Exact (png: unconfirmed) | IO | same |
| puzzle 5d | - | hub-out (drawing) | - | - | - | missing; `puzzle5d_board_drawing` (`🚪️io/🦀️.rs:84`) feeds png internally |
| puzzle 5d | - | hub-in/out (mesh) | - | - | - | missing |

### block

| Artifact | Dir | Edge | Counterpart | Fidelity | Mech | Registered at |
|---|---|---|---|---|---|---|
| block 2d | `🧱️block/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io` | import | json, txt, zip | unconfirmed | IO | `🦀️.rs:58-63` via `entries()` |
| block 2d | same | export | json, txt, zip | unconfirmed | IO | same |
| block 2d | - | hub-in/out (drawing) | - | - | - | missing |
| block 3d | `🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io` | import | json, txt, zip | unconfirmed | IO | `🦀️.rs:58-63` |
| block 3d | same | export | json, txt, zip | unconfirmed | IO | same |
| block 3d | - | hub-in/out (mesh, brep) | - | - | - | missing |
| block 5d | `🧱️block/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io` | import | json, txt, zip | unconfirmed | IO | `🦀️.rs:58-63` |
| block 5d | same | export | json, txt, zip | unconfirmed | IO | same |
| block 5d | - | hub-in/out | - | - | - | missing |

Note: the block 2d/3d/5d `🦀️.rs` each carry 309 lines. Their `io()` (line 42) passes `entries: entries()`. The `export/zip` leaf (`🧵️serializers/.../🎒️zip`) has an `entries: vec![` (line 33) inside, so zip rows are defined inside a leaf.

### cad

| Edge | Counterpart | Mech | Registered at |
|---|---|---|---|
| import | json (`DEP_JSON`, `s.stdio.json` rfc8259) | CMP | `🚪️io/🦀️.rs:176` (`composer_entry_of::<CadAnyComposer>`), reads `[DIALECT, DEP_JSON]` (`:81`) |
| export | json | CMP | `🚪️io/🦀️.rs:176` (`compose_export_json`) |
| solid export | obj, stl, step, gltf, dwg | not registered | format table `CadSolidExportFormat` (`🚪️io/🦀️.rs:237-241`), consumed by the editor command `✏️editor/🎮️commands/📥️io/🦀️.rs:116` (app path, not the io graph) |
| import | step (brep), obj/stl/gltf (mesh) | not registered | `semio_brep_snapshot_from_step_text` (`:291`) and `SemioBrepFromStep` use is internal |
| hub-out, mesh | semio mesh | not registered | `semio_mesh_snapshot_from_solids` (`:269`), `semio_mesh_snapshot_from_mesh_data` (`🧬️schema/📐️geometry/🦀️.rs:603`) |
| hub-out, brep | semio brep | not registered | `brep_of_geometry` (`🧬️schema/🔁️transformation/🧱️brep-bridge/🦀️.rs:85`), `topology_of` (`✏️editor/⚙️engine/🕹️interaction/🧱️results/🦀️.rs:50`) |
| hub-in, mesh/brep | semio mesh, brep | not registered | `cad_mesh_from_document` (`:551`), `cad_document_from_mesh` (`:623`), `cad_bundled_pane_topology` (`🗺️geometry-import/🦀️.rs:119`) |

Missing registered edges: cad -> step, obj, stl, gltf, dwg (exports); step, obj, stl, gltf, dwg -> cad (imports); cad <-> mesh hub; cad <-> brep hub.

### lowpoly

| Edge | Counterpart | Mech | Registered at |
|---|---|---|---|
| import (composer reads) | dwg (ac1024), gltf (2.0), json, obj (3.0), ply (1.0), stl (ascii), txt | CMP | `🚪️io/🦀️.rs:247-249` `reads()`; `composer_entry_of::<LowpolyAnyComposer>` and the `LowpolyComposerComposition` row in `🦀️.rs:58` |
| export | las (1.0), ply (1.0), png (1.2), json, dwg (ac1024), stl (ascii), gltf (2.0), obj (3.0), txt | CMP | `🚪️io/🦀️.rs:453-461` |
| import | las, png | missing | las and png have no reader in the composer |
| hub-in | mesh | missing | none; reachable only via format hop (`gltf`/`obj`/`stl`/`ply`) and then mesh-hub `SemioMeshFrom*` (CMP), which io_route cannot see |
| hub-out | mesh | missing | none |

### bim

| Edge | Counterpart | Mech | Registered at |
|---|---|---|---|
| import | bcf, ifc2x3, ifc4 | IO | `🚪️io/🦀️.rs` `entries()`, lines 51-53 (`bcf::BcfIntoModel`, `Ifc2x3IntoModel`, `Ifc4IntoModel`) |
| export | bcf, csv, gbxml, ifc4, ifc2x3, glb (gltf), sheets pdf, svg, energy, json | IO | lines 41-50 |
| hub-in/out (mesh, brep) | - | missing | glb is a direct format export, not a mesh-hub edge |

### process3d

| Edge | Counterpart | Mech | Registered at |
|---|---|---|---|
| import (composer reads) | json, txt | CMP | `🚪️io/🦀️.rs` `Process3dComposerComposition` reads `[DIALECT, DEP_JSON, DEP_TXT]` (`:99-100`); registered in `🦀️.rs:63` via `io_registry::entries()` |
| export | json | CMP | `🚪️io/🦀️.rs:477` |
| hub-out (brep) | semio brep | missing | `brep_snapshot_for_working_solid` (`🧬️schema/📸️snapshot/🧱️brep-converters/🦀️.rs:13`), `brep_snapshot` (`:53`) are internal |
| hub-in (brep) | semio brep | missing | `imported_brep_snapshot` (`:115`) internal |
| brep member | semio brep member | missing | `🔨️modules/.../👥️members` uses `semio_s_artifact_stdio_semio_brep_member`, not registered |

### procedural

generation3d:

| Edge | Counterpart | Mech | Registered at |
|---|---|---|---|
| import (composer reads) | dwg (ac1018), gltf (2.0), json, obj (3.0), ply (1.0), stl (ascii), txt | CMP | reads `[DIALECT, DEP_DWG, DEP_GLTF, DEP_JSON, DEP_OBJ, DEP_PLY, DEP_STL, DEP_TXT]` (`🚪️io/🦀️.rs:402`); branches per dep at `:418-472` |
| export | txt only (registered table) | CMP | `🚪️io/🦀️.rs:540` |
| export json/other leaves | json, txt (leaf files) | not wired | `📤️export/🧵️serializers/.../🔣️json` and `🔤️txt` leaves have stub `register() {}` (`:11`, `:16`). Registered table holds txt only |
| import leaves | stl, dwg, ply, obj, gltf | helper only | `mesh_from_bytes` / `mesh_from_snapshot` in leaf files (e.g. `📥️import/.../🔺️stl/...:29`); leaf `register()` is a stub |
| hub-in (mesh) | semio mesh | missing | `semio_mesh_from_mesh_data` (`🔺️mesh-bridge/🦀️.rs:101`), `semio_mesh_from_meshes` (`:201`) are internal |
| hub-out (mesh) | semio mesh | missing | none registered |

generation2d:

| Edge | Counterpart | Mech | Registered at |
|---|---|---|---|
| import (composer reads) | json, txt | CMP | reads `[DIALECT, DEP_JSON, DEP_TXT]` (`🚪️io/🦀️.rs:32`) |
| export | svg, png, json, dxf, txt | CMP | `🚪️io/🦀️.rs:183-187` |
| export | pdf | CMP leaf, wiring unconfirmed | `📖️pdf/🔖️1.4/✳️any/🦀️.rs:34` defines `pub fn entries()`; its call site was not found |
| hub-in (drawing) | semio drawing | missing | `semio_drawing_from_scenes` (`🚪️io/🦀️.rs:197`) and import leaf `🖊️drawing/🦀️.rs:116` are internal |
| hub-out (drawing) | semio drawing | missing | `generation2d_drawing` (`:303`) feeds svg/png/pdf internally |

### remodel

| Edge | Counterpart | Mech | Registered at |
|---|---|---|---|
| import | gltf, json, las, obj, ply, png, stl, txt | IO | `📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs:185-200` (`entries()`, `:215`) |
| export | gltf, json, las, obj, ply, png, stl, txt | IO | same, `serializer_entry` rows |
| import (unregistered) | jpg | missing | `SemioImageFromJpg` is used for textures only (`🚪️io/🦀️.rs:47`) |
| hub-in (mesh) | semio mesh | missing | `scene_mesh_semio` (`🚪️io/🦀️.rs:161`), `scene_textured_mesh_semio` (`:170`), `scene_cloud_semio` (`:187`), `scene_mesh_or_cloud_semio` (`:207`), `mesh_data_to_semio_mesh` (`:66`) are helpers, not edges |
| hub-in (image) | semio image | missing | `semio_image_snapshot_from_image_asset` (`:374`), `semio_image_from_png_bytes` (`:358`) are helpers |
| hub-out (mesh/image) | - | missing | none |

### wfc

| Artifact | Edge | Counterpart | Mech | Registered at |
|---|---|---|---|---|
| wfc 2d | any | - | none | `🚪️io/🦀️.rs:96` `entries: &[]`; no composer row found. Native only |
| wfc 2d | hub-in/out (drawing) | - | missing | - |
| wfc 3d | import (composer reads) | txt | CMP | `Wfc3dAnyComposer`, `reads [DIALECT, DEP_TXT]` (`🧊️3d/.../🚪️io/🦀️.rs:24-26`), registered at `:66` |
| wfc 3d | export | - | none | - |
| wfc 3d | hub-in/out (mesh) | - | missing | mesh references are only snapshot child handles (`🧬️schema/📸️snapshot/🦀️.rs:318`) |
| wfc grid3d | any | - | exists but unregistered | `🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs`: `ArtifactComposition` impl with `reads [DIALECT, DEP_TXT]` (`:22-32`) but no `composer_entry_of`/`ComposerEntry` row; `entries: &[]` (`:37`). Unreachable |
| wfc grid3d | hub-in/out (mesh) | - | missing | - |
| wfc bitmap | export | txt, json | IO | `🖼️bitmap/.../🚪️io/🦀️.rs:31-34` |
| wfc bitmap | import | txt, json | IO | same |
| wfc bitmap | hub-in/out (image, pixels) | - | missing | no `s.stdio.semio` image converter; `SemioImageSnapshot` only in schema |
| wfc grid2d | export | json, txt | IO | `🔲️grid2d/.../🚪️io/🦀️.rs:79-82` |
| wfc grid2d | import | json, txt | IO | same |
| wfc grid2d | hub-in/out (image) | - | missing | `SemioImageSnapshot` used only in snapshot/text files |

### fem

| Artifact | Edge | Counterpart | Mech | Registered at |
|---|---|---|---|---|
| fem 2d | import | json, txt | IO | `🏅️standards/.../🌐️any/🚪️io/🦀️.rs:231-237` |
| fem 2d | export | csv, json, obj (3.0), stl (ascii), txt | IO | same |
| fem 2d | hub-in/out (mesh, drawing) | - | missing | `build_semio_mesh_snapshot` (`📤️export/🧩️geometry/🦀️.rs:24`) is an internal export helper |
| fem 3d | import | json, txt | IO | `🧊️3d/.../🚪️io/🦀️.rs:103-109` |
| fem 3d | export | csv, json, obj, stl, txt | IO | same |
| fem 3d | hub-in/out (mesh, brep) | - | missing | `build_semio_mesh_snapshot` (`⚙️engine/🧊️3d/🕸️meshing/🦀️.rs:280`) internal |

### gis

gismap:

| Edge | Counterpart | Mech | Registered at |
|---|---|---|---|
| import (composer reads) | dwg, dxf, geojson, json, txt | CMP | reads `[DIALECT, DEP_DWG, DEP_DXF, DEP_GEOJSON, DEP_JSON, DEP_TXT]` (`🚪️io/🦀️.rs:30`); row via `🪪️artifact-declaration/🦀️.rs:128` |
| export | txt, svg, png, json, geojson, dwg, dxf | CMP | `🚪️io/🦀️.rs:237-243` |
| export | pdf | CMP leaf, wiring unconfirmed | `📤️export/.../📖️pdf/🔖️1.4/✳️any/🦀️.rs:34` |
| hub-out (drawing) | semio drawing | missing | `gis_map_snapshot_to_drawing` (`🧬️schema/🖼️drawing-bridge/🦀️.rs:119`) internal |
| hub-in (drawing) | semio drawing | missing | `gis_map_snapshot_from_drawing` (`:140`) internal |
| image | semio image | missing | `map-composition` uses `semio_s_artifact_stdio_semio_image` (not registered) |

gisterrain:

| Edge | Counterpart | Mech | Registered at |
|---|---|---|---|
| import (composer reads) | json, txt | CMP | reads `[DIALECT, DEP_JSON, DEP_TXT]` (`🚪️io/🦀️.rs:28`) |
| export | txt, las, ply, stl, gltf, obj | CMP | `🚪️io/🦀️.rs:202-207` |
| import from las/ply/stl/gltf/obj | - | missing | no composer reads from them |
| hub-out (mesh) | semio mesh | missing | `gis_terrain_mesh_from_snapshot` (`🧬️schema/🗺️imported-map/🦀️.rs:190`) internal |
| hub-in (mesh) | semio mesh | missing | none |

## Unconfirmed

- Fidelity of every CMP row (composers do not carry fidelity in the registration code read).
- Whether `io_registry()` (CMP) ever feeds `io_mechanism_registry()` (IO). Not found in the files read.
- Whether `io_dispatch`'s `resolve(key)` reads only the CMP registry (not read).
- Call sites of the pdf routes for puzzle 2d and generation2d / gismap (`📖️pdf` `entries()` functions).
- Bodies of all converter leaves; only branch presence was checked (procedural generation3d, cad, lowpoly, process3d, wfc).
- Whether the hub `image` subset has any converter (its io folder has no ENTRIES).
- Exact `Dialect` string rendering (`s.x.y@v1/<subset>` format) for subset-specific rows; only artifact_kind, standard, subset `*` were read.

## Summary: hub-in / hub-out per artifact

| Artifact | Natural hub | Hub-in | Hub-out | Missing registered edges (short) |
|---|---|---|---|---|
| puzzle 2d | drawing | no | no | drawing in/out |
| puzzle 3d | mesh, brep | no | no | all hub edges; no 3D import beyond json/txt |
| puzzle 5d | drawing, mesh | no | no | drawing out (png via helper), mesh |
| block 2d | drawing | no | no | drawing |
| block 3d | mesh, brep | no | no | all hub edges |
| block 5d | mesh | no | no | all hub edges |
| cad | mesh, brep | no | no | all format edges (step/obj/stl/gltf/dwg); hub edges |
| lowpoly | mesh | no | no | mesh hub edges; las/png import |
| bim model | mesh | no | no | hub edges (glb is direct) |
| process3d | brep | no | no | brep hub edges; no step import/export |
| generation2d | drawing | no | no | drawing edges; pdf wiring unconfirmed |
| generation3d | mesh | no | no | mesh edges; only txt exported |
| remodel | mesh, image | no | no | mesh/image edges (helpers only) |
| wfc 2d | drawing | no | no | all |
| wfc 3d | mesh | no | no | mesh; export |
| wfc grid3d | mesh | no | no | unreachable (unregistered composer) |
| wfc bitmap | image | no | no | image |
| wfc grid2d | image | no | no | image |
| fem 2d | drawing, mesh | no | no | drawing, mesh |
| fem 3d | mesh, brep | no | no | mesh, brep |
| gismap | drawing, image | no | no | drawing, image |
| gisterrain | mesh | no | no | mesh |

Stubs and always-error leaves: 78 empty `register() {}` leaves in scope (placeholders). No always-error leaf confirmed. Unregistered converter that exists: wfc grid3d composer. Helper-only converters (no registration): cad solid export and step bridge, procedural mesh-bridge, remodel scene helpers, process3d brep converters, fem mesh builders, gis drawing/mesh bridges.
