# 🔍️ Assembly-3D importer/exporter audit (read-only)

Scope: puzzle 2d/3d/5d, block 2d/3d/5d, wfc 2d/grid2d/bitmap/3d/grid3d, fem 2d/3d, shooting (read only, another session is active there). Target rows are taken from `plan.md`: Assembly 3D = gltf/glb E (I where geometry becomes a part), obj E, stl E, ply E, json IE, png E. 2D = svg IE, dxf IE, dwg IE, pdf IE, png E, json IE. Raster (wfc bitmap) = png, jpg, gif, bmp, tiff IE, svg E, pdf E.

No source, build, or git-changing command was run. Scanner: `packages/assembly-3d-audit/scan.sh`.

## 0. Method and evidence

| Question | How it was checked |
|---|---|
| Declared kinds | Three sources: io root `🚪️io/🦀️.rs` (`import_stdio_kinds`/`export_stdio_kinds`), the `ArtifactKindSpec` in `🧬️schema/…` (copied by the framework registry, `🧰️framework/…/🗂️registry/🦀️.rs:120`), and editor `✏️editor/🦀️.rs`. Where they disagree, both are reported. |
| Implementation | Leaf file read (`📥️import/…`, `📤️export/…`), encoder called, stub markers searched (`todo!`, `unimplemented!`: none found in target io trees). `register() {}` is a no-op helper, not a stub. |
| Mounted | `#[path]` search over the whole artifact tree, not only the io root. Puzzle 2d leaves are mounted by the sibling `🧬️mutations/🔤️text/↩️inverse/📦️packages/🦀️rust/🪞️mirror/🦀️.rs:137-180`. |
| Editor reachable | `RequestFileOpen`, `DownloadMediaExport`, and command names (`export*`, `import*`, `save*`) in each `✏️editor`. |
| Tests | Test folders inside the leaf directories. Io-level test files were listed but not opened, so they are "io-level, not checked". |
| Third-party oracle | grep for lopdf, ezdxf, stl_io, tobj, meshio, pypdf, jsonschema, dxf and similar. |

Not checked: en/de labels of the editor commands; content of io-level tests; `BitmapSnapshot` fields; whether puzzle 2d `📦️owned` (871 lines) is a format; `convert(raw,false)` in puzzle 2d json; the 3d editor projection `puzzle3d_projection_value`; mesh resolution of puzzle 3d `Puzzle3dReference`.

## 1. Shorthand

- Impl: **real** = encoder/decoder is implemented and mounted; **stub** = none found; **missing** = no leaf.
- Declared: `io` = io root list, `sch` = schema spec, `ed` = editor spec.
- Reach: **Y** (with file:line) or **n**.
- Tests: `none`, `leaf-unit` (test folder inside the leaf), `round-trip`, `io-level` (not checked), `3rd-party` (oracle found).

## 2. Per artifact

### 2.1 🧩️puzzle 2d (2D row)

Root: `🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/`. io root declares import `json, txt`, export `dwg, dxf, json, pdf, png, svg, txt`. Schema (`🧬️schema/🧱️records/🦀️.rs:581-582`) declares import **and** export `dwg, dxf, json, pdf, png, svg`. Mounted via io root (`📇️routes`, `📤️export/📦️owned`) and the text-inverse mirror.

| Cell | Impl | Declared | Reach | Tests | Drops |
|---|---|---|---|---|---|
| svg E | real, `📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs` (calls `encode_drawing`, stdio drawing) | io y, sch y, ed n | n (editor exports json only) | none | drawing notices discarded (see §4) |
| svg IE: import | **missing** | sch y (declared, no leaf) | n | none | n/a |
| dxf E | real, `📐️dxf/🔖️r12/✳️any/🦀️.rs` | io y, sch y | n | none | notices discarded |
| dxf I | **missing** | sch y (declared, no leaf) | n | none | n/a |
| dwg E | real, `🖊️dwg/🔖️ac1024/✳️any/🦀️.rs` | io y, sch y | n | none | notices discarded |
| dwg I | **missing** | sch y (declared, no leaf) | n | none | n/a |
| pdf E | real, `📖️pdf/🔖️1.4/✳️any/🦀️.rs` (`encode_drawing_pdf`); separate crate `📦️packages/🦀️rust` | io y, sch y | n | `leaf-unit` + **3rd-party** lopdf (`📖️pdf/🔖️1.4/✳️any/🧪️tests/🔬️unit/🦀️.rs`) | **unmounted**: no composition root depends on `semio-s-artifact-puzzle-2d-pdf-export` (grep of `✏️s`, `🌎️hub`, `🧰️framework` is empty); workspace member only (`◻️2d/Cargo.toml:19`) |
| pdf I | **missing** | sch y (declared, no leaf) | n | none | n/a |
| png E | real, `📷️png/🔖️1.2/✳️any/🦀️.rs` | io y, sch y | n | none | notices discarded |
| png I | **missing** | sch y (declared, no leaf) | n | none | n/a |
| json IE | real export `🔣️json/🔖️rfc8259/✳️any/🦀️.rs` (20 lines), real import `📥️…/🔣️json/🔖️rfc8259/✳️any/🦀️.rs` (37 lines) | io y, sch y | **Y** import `🎮️commands/🧊️document/🗂️open-import-snapshot/🦀️.rs:9` (accept `application/json,.json`); **Y** export `…/📤️export-snapshot/🦀️.rs:33` (`application/json`) | io-level only (`🔣️json/🧪️tests/🦀️.rs`) | not checked (`convert(raw,false)`) |
| txt (extra) | real export `🔤️txt/🔖️utf-8/✳️any/🦀️.rs` (10 lines), real import | io y, sch n | n | io-level only | none (full DSL) |
| `📦️owned` (extra) | real, `📤️export/📦️owned/🦀️.rs` (871 lines, mounted via io root `🦀️.rs:224`) | n/a | n | `📦️owned/🧪️tests` (234 lines, not checked) | not checked |

Geometry the snapshot can produce: 2D board (`nodes`, `edges`, `target_regions`, `camera`). Outlines and labels, no mesh. Possible: svg, dxf, dwg, pdf, png. Source is `puzzle2d_board_drawing`.

### 2.2 🧩️puzzle 3d (Assembly row)

Root: `🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/`. io root declares import and export `json, txt`. Live spec `3d.puzzle` (`🧬️schema/🗿️artifact-identity/🦀️.rs:89-102`) declares **json only**. A second kind in the same file, `kit.catalog`, lists dwg/gltf/json/las/obj/ply/png/stl (line 132-133); its doc says it is "no longer registered" (not checked whether anything calls it).

| Cell | Impl | Declared | Reach | Tests | Drops |
|---|---|---|---|---|---|
| gltf/glb E | **missing** | n | n | none | n/a |
| obj E | **missing** | n | n | none | n/a |
| stl E | **missing** | n | n | none | n/a |
| ply E | **missing** | n | n | none | n/a |
| png E | **missing** | n | n | none | n/a |
| json I | real `📥️…/🔣️json/🔖️rfc8259/✳️any/🦀️.rs` (39 lines) | io y, sch y | **Y** `…/🧊️document/🗂️open-import-snapshot/🦀️.rs:11` (accept json) | none | not checked |
| json E | real `📤️…/🔣️json/🔖️rfc8259/✳️any/🦀️.rs` (30 lines) | io y, sch y | **Y** `…/🧊️document/📤️export-snapshot/🦀️.rs:44` | none (leaf) | editor writes `puzzle3d_projection_value(scene_snapshot)`, not the stdio leaf, so the two may differ (not checked) |
| txt IE (extra) | real (`🔤️txt` 9 and 10 lines) | io y, sch n | n | none | none |

Geometry: `objects` (anchor, coord, object_kind), `attractions`, `target_volumes`, `references` (`source`, `origin`, `width_world`), `CollisionShape`/`CollisionMesh`. No vertex data in the snapshot. Meshes exist only as references, so a mesh export needs reference resolution (not checked). Mesh exports are not possible with the current leaves.

### 2.3 🧩️puzzle 5d (Assembly row)

Root: `🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/`. io root declares import `json, txt, zip`, export `json, txt, zip`. Editor spec (`✏️editor/🦀️.rs:237-238`) declares export `json, png, zip`, import `json, zip`. Schema is in `🧬️schema/🧱️document-records`, not checked for the kinds list.

| Cell | Impl | Declared | Reach | Tests | Drops |
|---|---|---|---|---|---|
| gltf/obj/stl/ply E | **missing** | n | n | none | n/a |
| png E | real `📷️png/🔖️1.2/✳️any/🦀️.rs` (13 lines), a 2D board drawing (`puzzle5d_board_drawing`), not a 3D render | io y, ed y | n (editor exports json only) | none | notices discarded (see §4) |
| json IE | real export `🔣️json` (30 lines), real import `🔣️json` (55 lines) | io y, ed y | **Y** import `🖐️5d/…/✏️editor/🎮️commands/🗂️open-import-snapshot/🦀️.rs:16` (accept json); **Y** export `…/🎮️commands/📤️export-snapshot/🦀️.rs:52` | `io-level` only | not checked |
| zip IE (extra) | real export `🎒️zip/🔖️2.0` (10 lines) and import (10 lines) | io y, ed y | n | none | not checked |
| txt IE (extra) | real | io y, ed n | n | none | none |

Geometry: `parts` (`part_2d`, `part_3d` with `Shape` and mesh change), `fasteners`, `target_volumes`, `kind_catalogs`. 3D mesh only by change-mesh mutation; 2D board drawing is the export source. Possible: png (2D), svg/dxf/dwg/pdf (2D, not present). 3D mesh export is not possible without a mesh source (not checked).

### 2.4 🧱️block 2d (2D row)

Root: `🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/`. io root has **no** kinds functions (removed, `🦀️.rs:10-11`). Live kinds are in schema `🧬️schema/📸️snapshot/🦀️.rs:181-182`: import and export `json, txt, zip`. Export root `📤️export/🦀️.rs` mounts json, txt, zip, and a `🧩️puzzle` manifest fragment (not a stdio format, not declared).

| Cell | Impl | Declared | Reach | Tests | Drops |
|---|---|---|---|---|---|
| svg/dxf/dwg/pdf/png E | **missing** | n | n | none | n/a |
| svg/dxf/dwg/pdf/png I | **missing** | n | n | none | n/a |
| json IE | real export `🔣️json` (27 lines), real import (36 lines) | sch y | **n**: block editor has no import/export command or `RequestFileOpen` (grep empty) | none (leaf) | not checked |
| txt IE (extra) | real | sch y | n | none | none |
| zip IE (extra) | real export (51 lines) and import (56 lines), via stdio zip | sch y | n | none | not checked |

Geometry: `presentation` (shape, radius, width, height), `handles` (angle, radius). 2D outlines and handles, possible for svg/dxf/pdf/png. No exporter exists.

### 2.5 🧱️block 3d (Assembly row)

Root: `🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/`. Kinds in schema `🧬️schema/📸️snapshot/🦀️.rs:320-321`: json, txt, zip both ways.

| Cell | Impl | Declared | Reach | Tests | Drops |
|---|---|---|---|---|---|
| gltf/obj/stl/ply/png E | **missing** | n | n | none | n/a |
| json IE | real (32 and 42 lines) | sch y | n (no block editor I/O) | none | not checked |
| zip/txt IE (extra) | real | sch y | n | none | not checked |

Geometry: `representations` (`BlockRepresentation`, mesh url reference, `change-representation-mesh-url` mutation), `vortices` (position, direction, radius). Points and references only, no mesh data. gltf and ply require mesh data first.

### 2.6 🧱️block 5d (Assembly row)

Root: `🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/`. Kinds in schema `🧬️schema/📸️snapshot/🦀️.rs:229-230`: json, txt, zip both ways. Geometry: representations, grip templates. Same as block 3d.

| Cell | Impl | Declared | Reach | Tests | Drops |
|---|---|---|---|---|---|
| gltf/obj/stl/ply/png E | **missing** | n | n | none | n/a |
| json IE | real (31 and 41 lines) | sch y | n | none | not checked |
| zip/txt IE (extra) | real | sch y | n | none | not checked |

### 2.7 🀄️wfc 2d (2D row)

Root: `🗿️artifacts/◻️2d/🏅️standards/🔖️1/🦀️.rs:35-36` and io root `🚪️io/🦀️.rs:14-19`: kinds **empty**. Leaves: none.

| Cell | Impl | Declared | Reach | Tests | Drops |
|---|---|---|---|---|---|
| all targets (svg, dxf, dwg, pdf, png, json IE) | **missing** | n | n | none | n/a |

Geometry: tiles and slots with 2D positions and sizes. Outlines possible, no exporter.

### 2.8 🀄️wfc grid2d (2D row)

Root: `🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🦀️.rs:36-37`. io root kinds json, txt both ways (`🚪️io/🦀️.rs:6-9`).

| Cell | Impl | Declared | Reach | Tests | Drops |
|---|---|---|---|---|---|
| svg/dxf/dwg/pdf/png E | **missing** | n | n | none | n/a |
| json E | real `🔣️json/🔖️rfc8259/✳️any/🦀️.rs` (35 lines) | io y, ed y | n | `leaf-unit` (`…/🧪️tests/🔬️unit`, 15 lines) | "empty json" refused (`:38`), not silent |
| json I | real (38 lines) | io y, ed y | n | none | not checked |
| txt E | real (22 lines) | io y, ed y | n | `leaf-unit` and `round-trip` (`🧪️tests/🔁️dsl-txt-round-trip`) | none |
| txt I | real (17 lines) | io y, ed y | n | none | none |

No third-party oracle. Editor exports (`📌️` and `🎮️commands`) do not expose import or export: grep empty.

Geometry: cell grid (x, y, tile id). Cells and tile ids, possible raster-like output (png, svg), no exporter.

### 2.9 🀄️wfc bitmap (Raster row)

Root: `🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🦀️.rs:36-37`, io root kinds json, txt both ways (`🚪️io/🦀️.rs:10-13`). Schema `🔖️1` is outside `subsets/` here.

| Cell | Impl | Declared | Reach | Tests | Drops |
|---|---|---|---|---|---|
| png/jpg/gif/bmp/tiff IE | **missing** | n | n | none | n/a |
| svg E, pdf E | **missing** | n | n | none | n/a |
| json E | real (29 lines) | io y, ed y | n | `leaf-unit` (14 lines) | not checked |
| json I | real (32 lines) | io y, ed y | n | `leaf-unit` (13 lines) | not checked |
| txt E | real (28 lines) | io y, ed y | n | `leaf-unit` (14 lines) | not checked |
| txt I | real (31 lines) | io y, ed y | n | `leaf-unit` (13 lines) | not checked |

No third-party oracle. Geometry: `BitmapSnapshot` (content not checked). Raster output is the target, so pixel data should be encoded through a png/jpg leaf that does not exist.

### 2.10 🀄️wfc 3d (Assembly row)

Root: `🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/` (io root kinds `🚪️io/🦀️.rs:2-5`: txt only; editor `✏️editor/🦀️.rs:348-349`: txt only).

| Cell | Impl | Declared | Reach | Tests | Drops |
|---|---|---|---|---|---|
| gltf/obj/stl/ply/png E | **missing** | n | n | none | n/a |
| json IE | **missing** | n | n | none | n/a |
| txt E | real `📤️…/🔤️txt/🔖️utf-8/✳️any/🦀️.rs` (15 lines, serialize via DSL) | io y, ed y | n (no wfc editor I/O) | none (leaf) | none |
| txt I | real `📥️…/🔤️txt/…/🦀️.rs` (14 lines) | io y, ed y | n | none | none |

Geometry: `TileMedia3d::Mesh { positions, indices, color }` (a real triangle mesh per tile) or `MeshChild` (reference) (`🧬️schema/📸️snapshot/🦀️.rs:35-47`). Mesh export is possible for mesh tiles, and no leaf exists.

### 2.11 🀄️wfc grid3d (Assembly row)

Root: `🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs:8-13` declares txt both ways. Mounts: `💾️binary` and `📝️text` only (`:62-65`). **No import or export leaf folder exists.** The txt path is the native DSL in `📝️text/📸️snapshot/🦀️.rs`, used by the derived composition, not a leaf (plan rule 1 is not met).

| Cell | Impl | Declared | Reach | Tests | Drops |
|---|---|---|---|---|---|
| gltf/obj/stl/ply/png E | **missing** | n | n | none | n/a |
| json IE | **missing** | n | n | none | n/a |
| txt IE | native DSL, no leaf | io y, ed y | n | `io-level` (`📝️text/…/🧪️tests`, not checked) | none |

Geometry: `Grid3dMesh { positions: Vec<f64>, indices: Vec<u32>, color }` per tile and voxel cells (x, y, z). Mesh export is possible, no leaf exists.

### 2.12 🏗️fem 2d (2D row)

Root: `🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🚪️io/🦀️.rs`. Kinds in the io root `artifact_kind` (`🦀️.rs:98-99`, `:121-122`): export `csv, json, obj, stl, txt`, import `json, txt`. Editor has no import or export.

| Cell | Impl | Declared | Reach | Tests | Drops |
|---|---|---|---|---|---|
| svg/dxf/dwg/pdf/png E | **missing** | n | n | none | n/a |
| json IE | real export (34 lines), real import (41 lines) | io y, sch y | n | `io-level` (`🧪️tests/🔬️unit`, `dialect-conformance`, not checked) | not checked |
| csv E (extra) | real (38 lines) | io y | n | `io-level` | not checked |
| stl E (extra) | real `🔺️stl/🔖️ascii/✳️any/🦀️.rs` (42 lines) | io y | n | `io-level` | triangulate failure skipped via `continue` in `📤️export/🧩️geometry/🦀️.rs` (silent) |
| obj E (extra) | real `🧊️obj/🔖️3.0/✳️any/🦀️.rs` (42 lines) | io y | n | `io-level` | not checked |
| txt IE (extra) | real | io y | n | `io-level` | none |

No third-party oracle found. Geometry: nodes, elements, `FemSolid` outlines, sections, supports. Triangulated domain (`🧩️geometry`). STL and OBJ are possible, 2D SVG/DXF/PDF are not present.

### 2.13 🏗️fem 3d (Assembly row)

Root: `🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🚪️io/🦀️.rs:271-296`: export `csv, json, obj, stl, txt`, import `json, txt`. Editor has no import or export.

| Cell | Impl | Declared | Reach | Tests | Drops |
|---|---|---|---|---|---|
| obj E | real `🧊️obj/🔖️3.0/✳️any/🦀️.rs` (42 lines), mounted | io y, sch y | n | `io-level` (not checked) | not checked |
| stl E | real `🔺️stl/🔖️ascii/✳️any/🦀️.rs` (42 lines), tet-boundary mesh via stdio `SemioMeshToStl` and `encode_stl_ascii` | io y, sch y | n | `io-level` (not checked) | **Lossy**: bar and frame elements contribute no geometry, so a bar-only model exports an empty STL with no diagnostic (documented only in the file header). No section, material, support or load data |
| gltf/ply/png E | **missing** | n | n | none | n/a |
| json IE | real export (34 lines), real import (41 lines) | io y, sch y | n | `io-level` | not checked |
| csv/txt (extra) | real | io y | n | `io-level` | not checked |

Geometry: nodes, elements (bar, frame, solid), solids, mesh settings. Solid boundary mesh is possible for stl and obj. No inverse import (refused by design).

### 2.14 🎥️shooting (Assembly row, read only)

Root: `🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/`. io root declares import and export `json, txt`. Editor spec (`✏️editor/🦀️.rs:230-231`) declares json both ways. The editor manifest also declares `png` import and export for some kind (`✏️editor/📋️manifest/🦀️.rs:25-26`, not checked which).

| Cell | Impl | Declared | Reach | Tests | Drops |
|---|---|---|---|---|---|
| gltf/obj/stl/ply E | **missing** | n | n | none | n/a |
| png E | **not a leaf**: `exportActiveShot`/`exportAllShots` emit icon-render requests (`✏️editor/🎮️commands/🖨️export/🦀️.rs`), rendered in the shell | ed y (manifest) | **Y** `🖨️export/🦀️.rs` (command registered `📋️manifest/🦀️.rs:106-107`) | none | not checked |
| json E | real `📤️…/🔣️json/🔖️rfc8259/✳️any/🦀️.rs` (26 lines, `register() {}` helper plus `serialize_bytes`) | io y, ed y | **n**: `saveDownload` writes `shooting.shooting.ops` as `text/plain` DSL (`🎮️commands/📄️document/🦀️.rs:92`), not JSON | none (leaf) | not checked |
| json I | real `📥️…/🔣️json/…/🦀️.rs` (27 lines) | io y, ed y | **n**: `importSnapshotJson` takes command args, no `RequestFileOpen` (`🎮️commands/📄️document/🦀️.rs:10-17`) | none (leaf) | not checked |
| txt E | real (9 lines) | io y, ed n | **Y** via `saveDownload` (`…/📄️document/🦀️.rs:92`, `text/plain`, `.ops` extension) | none (leaf) | none |
| txt I | real (10 lines) | io y, ed n | n | none | none |
| glb (asset import, not a stdio format) | `RequestFileOpen` with `.glb` (`🎮️commands/📦️asset/🦀️.rs:164,183`) | n/a | **Y** | none | `dataUrl` reference only |

Geometry: `ShootingSnapshot` with shots (shape, drawing), lighting, cameras, assets by url or dataUrl. No mesh of its own. Possible: png (rendered), and only references for geometry.

## 3. Geometry each snapshot can produce

| Artifact | Snapshot geometry | Possible exports |
|---|---|---|
| puzzle 2d | 2D nodes, edges, target regions | svg, dxf, dwg, pdf, png |
| puzzle 3d | object anchors and references, collision shapes (no vertices) | none until reference meshes are resolved |
| puzzle 5d | parts (`Shape`, `part_2d`, `part_3d`), fasteners | png (2D board); 3D only after mesh resolution |
| block 2d | shapes, handles (2D) | svg, dxf, pdf, png |
| block 3d | vortex points, mesh **references** | none |
| block 5d | representations (references), grips | none |
| wfc 2d | tiles and slots with 2D positions | svg, png (no exporter) |
| wfc grid2d | cell grid | png, svg (no exporter) |
| wfc bitmap | `BitmapSnapshot` (not checked) | png, jpg, gif, bmp, tiff (no exporter) |
| wfc 3d | per-tile triangle meshes or mesh references | gltf, obj, stl, ply, png |
| wfc grid3d | per-tile `Grid3dMesh` and voxel cells | gltf, obj, stl, ply, png |
| fem 2d | nodes, elements, domain outlines | stl, obj (present), svg/dxf/pdf (not present) |
| fem 3d | nodes, elements, solids | stl, obj (present), gltf, ply, png (not present) |
| shooting | shots, lights, cameras, asset references | png (rendered); no mesh |

## 4. Silent drops

- **Drawing notices discarded.** `encode_drawing` returns `Ok(encode_drawing_reporting(...)?.value)` (`🗄️stdio/…/🖊️drawing/🚪️io/📤️export/🦀️.rs:99-101`), so the adjustments collected in `Noticed.notices` never reach the puzzle leaves. This affects puzzle 2d svg, dxf, dwg, png (and puzzle 5d png). The puzzle leaves call `encode_drawing`, not the reporting variant.
- **Fem 3d STL and OBJ.** Bars and frames are dropped silently (the header of the stl leaf documents this, no runtime diagnostic). Sections, materials, supports, and load cases are not carried. Declared Lossy in the leaf, but no diagnostic is emitted.
- **Fem 2d STL and OBJ.** `triangulate` errors are skipped with `continue` (`📤️export/🧩️geometry/🦀️.rs`).
- **Puzzle 3d editor JSON vs stdio JSON.** The editor download uses the scene projection, while the stdio leaf serializes `Puzzle3dSnapshot`. They may diverge (not checked).

## 5. Unmounted, dead, or inconsistent

- **Puzzle 2d PDF** (`📖️pdf`): a compiled workspace crate with no composition root consumer. Reachable nowhere.
- **Puzzle 2d declarations disagree.** Schema declares import of `dwg, dxf, pdf, png, svg` but only json and txt leaves exist. Io root declares import `json, txt`. The framework copies the schema list (`🧰️framework/…/🗂️registry/🦀️.rs:120-121`), so the app advertises imports that refuse at runtime.
- **Puzzle 3d.** Io root `json, txt`, schema `3d.puzzle` declares json only. `kit.catalog` spec in the same schema file is documented as unregistered (not checked whether it is referenced).
- **Puzzle 5d.** Three lists differ: io root (json, txt, zip import; json, txt, zip export), schema (zip and json in import, json, png and zip in export, not checked in detail), editor (export json, png, zip; import json, zip).
- **Shooting editor** declares png import and export for a kind (`📋️manifest/🦀️.rs:25-26`). No png import exists.
- **Wfc grid3d** txt has no leaf, only native DSL.
- **Block 2d-5d** io roots have no kinds functions. Declarations live only in schema (`📸️snapshot`).
- **Leaf test folders** under wfc grid2d and bitmap export and import have zero `#[path]` references in the tree. They may be compiled by `#[cfg(test)]` includes (not checked).

## 6. Test coverage per cell

- Third-party oracle: only puzzle 2d PDF (lopdf). There is also an artifact-level `🕸️third-party-puzzle-2d-1` test folder (`◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/`, not checked whether it covers exports).
- Leaf round-trip: wfc grid2d txt (`🔁️dsl-txt-round-trip`).
- Leaf unit: wfc grid2d json and txt, wfc bitmap json and txt (export and import), puzzle 2d pdf.
- No leaf tests: puzzle 3d, puzzle 5d, block (all), wfc 3d, wfc grid3d, fem (all), shooting.
- Io-level test files exist for most artifacts; not checked whether they exercise the leaf functions.

## 7. Ranked gap list

1. **No gltf, ply, or png export for any assembly-3D artifact** (puzzle 3d/5d, block 3d/5d, wfc 3d/grid3d, shooting). Only fem 3d has stl and obj. Biggest gap against the Assembly row.
2. **Puzzle 2d: five export leaves exist but are unreachable** (svg, dxf, dwg, pdf, png). The editor exports only json (`🧊️document/📤️export-snapshot/🦀️.rs:33`), and no import leaf exists for dwg, dxf, pdf, png, svg, although the schema declares them.
3. **Puzzle 2d PDF route is dead** (compiled crate, no composition root).
4. **Block 2d/3d/5d and wfc 2d have no editor import/export at all**, so even their json/zip/txt leaves have no user path. Same for fem 2d/3d (json, csv, stl, obj).
5. **Drawing notices silently discarded** in puzzle 2d and 5d png, svg, dxf, dwg (`stdio …/🖊️drawing/🚪️io/📤️export/🦀️.rs:99-101`).
6. **Fem 3d STL/OBJ drop bars and frames silently** and carry no section, material, support, or load data; fem 2d skips triangulation failures.
7. **Declared kind lists disagree** (puzzle 2d schema vs io root; puzzle 3d schema vs io root; puzzle 5d three lists; shooting manifest png). The registry copies the schema, so advertised imports are not implemented.
8. **wfc 3d and grid3d have mesh geometry in the snapshot but no mesh export** (`TileMedia3d::Mesh`, `Grid3dMesh`). wfc 3d has no json leaf either; grid3d has no leaf at all (txt is native DSL).
9. **Wfc bitmap raster targets** (png, jpg, gif, bmp, tiff, svg, pdf) are all missing; only json and txt.
10. **Test coverage**: only one third-party oracle exists (puzzle 2d PDF). No leaf round-trip test exists for any assembly-3D artifact, and no third-party oracle for fem, puzzle 3d, puzzle 5d, block, wfc 3d, or shooting.

## 8. Things that look broken or unmounted (summary)

- Puzzle 2d PDF crate: no consumer.
- Puzzle 2d schema lists unimplemented imports.
- Wfc grid3d txt has no leaf.
- Wfc grid2d and bitmap leaf test folders have no `#[path]` reference.
- Shooting manifest declares png import with no png import leaf.
- Puzzle 3d `kit.catalog` spec remains in the schema although documented as unregistered.
