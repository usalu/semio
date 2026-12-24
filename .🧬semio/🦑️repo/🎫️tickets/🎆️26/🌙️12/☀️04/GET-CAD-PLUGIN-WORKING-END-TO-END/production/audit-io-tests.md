# 🔎️ CAD import/export and test audit (2026-12-24)

**Method.** I read and grepped the files named below. I compiled nothing and ran no test, `repo` command or Python oracle. Every claim is marked **(read)** for what I saw in a file, or **(assumed)** where I inferred it. Paths are abbreviated: `CAD` = `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad`, `ANY` = `CAD/🏅️standards/🔖️1/🪆️subsets/✳️any`, `IO` = `ANY/🚪️io`, `STDIO` = `✏️s/🔌️plugins/🗄️stdio`.

## 0. Summary

- **Blocker (read):** the uncommitted `IO/🦀️.rs` declares CAD import leaves for STEP, glTF, OBJ, STL and export leaves for STEP, glTF, OBJ, STL, PNG. Those folders do not exist under `IO/📥️import` or `IO/📤️export`. HEAD declares only JSON, so the crate as it sits on disk cannot compile. Another worker may be mid-move, so check with the coordinator before touching it.
- CAD reaches 10 export ids and 9 import kinds, all from `IO/🧾️formats/🔣️.json` and `IO/🛡️import-admission/🦀️.rs`. Of the 12 formats you named, CAD reaches STEP, OBJ, STL, glTF, DWG, DXF and PLY (plus a non-tested JSON scene). It does not reach IFC, SVG, PDF, 3MF or 3DM.
- Import has real progress and cancel. Export is one synchronous call with no progress, no cancel and no drop route. There are no drag-and-drop tests.
- Third-party checks exist for 8 readers (glTF, STL, OBJ, PLY, DXF, PNG, STEP, JSON) but each reads one 2×3×4 box and checks extents only.
- Python oracles cover CAD mutations (one differential) and 11 interaction fixtures, none wired to a `repo` target. There is no OpenCASCADE oracle for CAD; OpenCASCADE appears only as the TS engine's `brepjs-opencascade` dependency and as the source of one bundled STEP sample.
- Examples: one playground model and one empty demo document. Not good enough as a first impression.

## 1. Import and export

### 1.1 What CAD reaches today (read)

Source: `IO/🧾️formats/🔣️.json`, `IO/🛡️import-admission/🦀️.rs` (`CadImportFormat::ALL`), `IO/🦀️.rs` (`export_solids_as`), `✏️editor/🧭️app-manifest/🦀️.rs`.

| Format | Import | Export | Fidelity and loss | Refusal | Drag and drop | Progress and cancel |
|---|---|---|---|---|---|---|
| STEP `.step/.stp` | yes, one object | yes, exact, curves kept | exact; curves kept; names, colours, units, assemblies not checked | `cad.import.unreadable` etc. | not wired (see 1.4) | import yes; export no |
| OBJ | yes, one object | yes, tessellated, tolerance 0.1 | triangles only; curves counted as omitted and reported | same | no | import yes; export no |
| STL | yes (binary by exact size, ASCII by `solid`) | yes, via ASCII leaf | triangles only | same | no | import yes; export no |
| glTF `.gltf` / GLB `.glb` | yes | yes, tessellated, Z-up turned to Y-up | triangles; Y-up | same | no | import yes; export no |
| PLY | yes | yes, tessellated | triangles | same | no | import yes; export no |
| DXF | yes, one object | yes, tessellated (3DFACE) | triangles; layers and colours not checked | same | no | import yes; export no |
| DWG | yes, whole document, one object per non-empty layer | yes, tessellated | triangles; DWG layers become objects on import | `cad.import.unreadable` | no | import yes; export no |
| JSON (CAD scene) | yes, whole document replaces it | yes, exact | native | same | no | n/a |
| PNG | no | yes, picture only | no geometry; notice says so | n/a | n/a | no |

- Import route: one file → `decode_cad_import` → `CadImportDecoded::Object` or `Document` (read). Each object route returns one `CadImportedObject` with one handle (`model_element_from_solid_handle`), so a multi-solid STEP/OBJ/STL file is likely merged or truncated to one object. **Assumed.** The leaf that would show it is missing (see §0).
- Export loss notices are real: `export_notices` in `✏️editor/🎮️commands/📥️io/🦀️.rs` says "exact surfaces were written as triangles within 0.1 model units" and "N curve(s) are not in the file" (read). Those notices appear only for `saveCurrent`.
- Export exports one pane. `saveCurrent` picks the current pane; `saveSelected` writes spatial JSON only and has no format choice; `saveInPlay` writes STEP of all solids fused (read, `✏️editor/🎮️commands/📥️io/🦀️.rs`).
- Units: CAD says "model units" in some places and "metres" in others (`CAD_TESSELLATION_TOLERANCE` 0.1, read). No test pins the unit of any import or export.
- Refusal messages: codes `cad.import.oversize`, `unknown-format`, `unreadable`, `memory`, `truncated` (read, `🛡️import-admission`). The bilingual notice is driven by the code; the fault text itself is hard-coded English (read). The accept filter lists all import extensions, so the Open dialog offers `.dwg .dxf .glb .gltf .json .obj .ply .step .stl .stp` (read).

### 1.2 Formats CAD could reach but does not

| Format | Where it exists today (read) | CAD status | Work to reach it |
|---|---|---|---|
| IFC | full codec `STDIO/🗿️artifacts/🏗️ifc` (619 `.rs`, 471 `.ts`); official sample `.ifc` files in its tests | no route; `formats/🔬️formats/🟦️.ts` asserts "ifc has no CAD route" | M: a route from IFC geometry to the Shape pane; the mesh plan's CAD row does not list IFC (its Building row does) |
| SVG | codec `STDIO/🗿️artifacts/🎨️svg` (2D) | no CAD file route; hub edge `cad -> drawing` only | M: 2D projection of solids → drawing → SVG |
| PDF | codec `STDIO/🗿️artifacts/📖️pdf` (1273 `.rs`) | no route | M: drawing → PDF export only, since PDF is not a solid format |
| 3MF | none found anywhere (`grep`, read) | no | L: new stdio codec plus CAD leaves |
| 3DM (Rhino) | none found anywhere (read) | no | L: new stdio codec plus CAD leaves; no open reader in the repo |

The mesh plan's CAD row (`COMPLETE-THE-IMPORTER-EXPORTER-MESH-FOR-ALL-ARTIFACTS/plan.md`, "Solid 3D") lists STEP, glTF/GLB, OBJ, STL, PLY, DWG, DXF, JSON (import and export) and PNG (export) only. IFC, SVG, PDF, 3MF and 3DM are outside the CAD target. That is a decision for the coordinator, not a bug.

### 1.3 What the two 2026-12-23 tickets already do for CAD (read)

- `COMPLETE-THE-IMPORTER-EXPORTER-MESH-FOR-ALL-ARTIFACTS/plan.md` defines a cell as done only when it has a leaf, a declaration, a UI route, a third-party oracle and an explicit loss report. Its CAD target row matches §1.1 exactly. It says the shooting session builds DXF, DWG, PDF, glTF, OBJ and STL, and "these are ours" (for the mesh owners). It also records that the cad session "has reported nothing yet" (lock pass 3).
- `COMPLETE-ARTIFACT-IMPORT-EXPORT-MESH/audit-geometry.md` (line 109) lists the CAD edges as missing at the time: cad → step, obj, stl, gltf, dwg (export) and back (import), and the cad↔mesh and cad↔brep hub edges.
- `COMPLETE-ARTIFACT-IMPORT-EXPORT-MESH/report-cad-bim-process.md` (2026-12-23) adds the hub edges `cad↔brep`, `cad→mesh`, `cad→drawing`, `drawing→cad` in `IO/🕸️hubs/🦀️.rs`, with loss diagnostics `s.cad.io.*`. It says the hub tests run, and records two open points: "Editor export commands still do not use the registered edges" and "the CAD export code (`CAD_FORMATS`, `export_solids_as`) was changed by someone else during this session; unify with `CadIntoBrep` / `CadIntoMesh`".
- **Overlap to avoid:** the uncommitted `IO/🦀️.rs` declarations for step/gltf/obj/stl/png are the mesh ticket's CAD work in progress. Do not write a second CAD leaf for those formats until the mesh owner confirms.
- **Also a copy:** the STEP, DXF and DWG leaves exist in a second place, `STDIO/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📐️cad/🚪️io` (the hub subset `s.stdio.semio@v1/cad`). Read: that copy holds step, dxf and dwg import and export only; gltf, obj and stl are missing there too.

### 1.4 Editor behaviour (read)

- **Import, picked file:** `importCadFile` and `loadRawRequest` (retained, paged, `📂️picked-import-job`, `🧵️retained-command-tools/📂️import-picker`). Progress is staged by turn with `cx.should_yield()`; cancel is handled by `CadImportRun` (cancel releases the buffer and keeps no partial file).
- **Export:** `save_current::handle` is synchronous and returns `Emit::effect`. No progress, no cancel, no job. The `📤️media-export-job` folder is for import media only (read).
- **Drag and drop:** the framework routes a dropped file to the editor declaring it a "natural" file (`🧭️natural-route.rs`, requires `formatKind`, extension, `mediaType`, `binary` on the Open and Save actions). The CAD `loadRawRequest` and `saveCurrent` declare no such arguments, so a dropped `.step` is most likely not routed to CAD. **Assumed; not run.** No CAD test covers drop.

## 2. Tests

### 2.1 Rust

| Scope | File(s) | Kind | Named checks (examples) | Third party? |
|---|---|---|---|---|
| CAD io unit | `IO/🧪️tests/🔬️unit/🦀️.rs` (about 40 fn, incl. helpers) | round trips, sniff | `export_solids_as_obj_uses_real_stdio_mesh_codec…`, `export_solids_as_step_round_trips_through_real_semio_brep_bridge`, `every_importable_solid_export_round_trips_to_the_same_extents`, `curves_are_counted_as_omitted_by_mesh_formats_and_kept_by_step`, `analyzer_sniff_*` | no (round trip) |
| CAD io third-party | `IO/🧪️tests/🔮️third-party-readers/🦀️.rs` (8 tests) | external readers read our export of a 2×3×4 box | `gltf_rs_reads_both_containers_standing_y_up`, `stl_io_reads_the_binary_stl_as_twelve_facets`, `tobj_reads_the_obj`, `ply_rs_reads_the_ply`, `dxf_rs_reads_twelve_3d_faces`, `png_reads_a_non_blank_picture`, `ruststep_reads_the_step_exchange_with_exact_faces`, `serde_json_reads_the_document_record_and_it_round_trips` | yes: gltf, stl_io, tobj, ply-rs, dxf, png, ruststep, serde_json |
| CAD io DWG | `IO/🧪️tests/🔬️dwg-import/🦀️.rs` (3) | builds a DWG drawing in code | `cad_document_from_dwg_creates_one_object_per_layer_with_geometry` | no; no real DWG file |
| CAD io hubs | `IO/🕸️hubs/🧪️tests/🦀️.rs` | hub edges | — | no |
| CAD io spatial | `IO/🗺️spatial/**/🧪️tests` (13 files) | archive and document contracts | — | n/a |
| Editor import | `✏️editor/🧪️tests/📥️import-and-progress/🦀️.rs` (32 fn) | admission, truncation, cancel, memory, picker, notices, DWG, OBJ/STEP import into Shape pane | `cancelling_mid_read_releases_the_buffer_and_no_later_turn_resurrects_a_partial_file`, `open_file_accepts_exactly_the_declared_stdio_kinds_one_fixture_case_per_kind`, `import_notices_match_the_fixture_and_fill_in_both_languages_from_the_fault`, `valid_obj_and_step_files_import_into_the_shape_pane_through_the_mounted_command` | fixtures from Python generator (below) |
| Editor other | `✏️editor/🧪️tests/🔬️unit/⚙️operations-and-file-effects/🦀️.rs` (`saveSelected`), `🧬️geometry-media-and-owners` (OBJ export), `🧰️command-fixtures-and-retained-lanes` (command lanes) | export effects | — | no |
| Schema mutations | `🧬️schema/🧬️mutations/🧪️tests/` | 21 mutation kinds | — | Python second implementation (below) |
| CAD mutation exhaustive | `🧪️tests/📐️mutate-cad-1/🦀️.rs` | replays 52 vectors | — | Python `🐍️.py` (differential) |

### 2.2 TypeScript

- `IO/🧪️tests/🔬️formats/🟦️.ts` (8 `test(...)`, `bun:test`): format table equals the fixture, accept filter, tolerance labels, sniffing, slices, memory admission, and large files generated byte for byte and sha256-checked.
- `🧪️tests/🔗️linked-editing/🟦️.test.ts` (`bun:test`, Ajv): linked edit against fixture.
- `🗿️artifacts/📐️cad/📦️packages/🟦️typescript/package.json` and `⚙️engine/📦️packages/🟦️typescript/package.json` define packages only. **No `📋️project.json` exists in either** (read), so I found no `repo` target that runs these TS tests.
- `⚙️engine/🏗️construction/🧪️tests/🔬️unit/🏘️aec-building-oracle/🟦️.test.ts` is the only `.test.ts` under `⚙️engine` (read). The TS engine is a second implementation and has almost no tests.

### 2.3 Python and OpenCASCADE oracles

- `🧪️tests/📐️mutate-cad-1/🐍️.py`: independent Python second implementation of the `s.cad.cad` mutations, registered as `cad-python-independent` in `🔮️oracles/🔣️.json`. Its own note says the SUBJECT half does not run our codec, and that `parity` for one case timed out (ETIMEDOUT) under shared cargo lock contention. **Read.**
- `🎬️interaction-spec/🧪️tests/🧫️fixtures/*/🐍️oracle.py` (11 fixtures): regenerate or check fixture JSON, run as `python3 -I 🐍️oracle.py` (check) or with `--write`. Their Rust consumers read the fixture JSON. **No `repo` target and no caller of `oracle.py` found (read).**
- `✏️editor/⚙️engine/🕹️interaction/🧪️tests/🌐️languages/🐍️.py` and siblings: EN/DE label checks in stdlib Python, run by `python3 🐍️.py`. Used by Rust tests `every_label_and_description_carries_english_and_german`.
- **OpenCASCADE:** no CAD oracle. The TS engine uses `brepjs-opencascade` in `⚙️engine/🧱️brepjs/🟦️.ts` (read). BREP comments mention OCCT conventions. The only real OpenCASCADE output in CAD is the bundled sample `IO/📥️import-admission/📦️base.step` (its header says "Open CASCADE Model"). **Read.**

### 2.4 Commands (documented; **not run**)

- CAD Rust package (`📦️packages/🦀️rust/📋️project.json`, name `@semio-tech/cad-cad-rs`): `repo run @semio-tech/cad-cad-rs:test` (runs `repo ./📜️script.ts test`); `…:test-snapshot-sqlite`, `…:verify-cad-document-contract`, `…:verify-cad-document-contract-native`, `…:verify-activation-source`, `…:canonical-architecture`; `…:test-browser-acceptance` (time-travel in a running app, cache disabled).
- Single crate, from the mesh report: `repo cargo --configuration=prototype --store=shared -- test -p semio-s-artifact-cad-cad-io --lib -- hubs`. The editor crate is `semio-s-artifact-cad-cad-editor` (`✏️editor/📦️packages/🦀️rust/Cargo.toml`, read): `repo cargo --configuration=prototype --store=shared -- test -p semio-s-artifact-cad-cad-editor`. **Assumed pattern; not run.**
- Stdio mesh oracle: `STDIO/🔮️oracles/🧊️mesh/` (Rust + TS) compares OBJ and STL with a `semantic-mesh-v1` profile, and its Rust file uses `dxf`, `ply_rs` and `ruststep` (read). Its target is `STDIO/📦️packages/🦀️rust/📋️project.json` → `repo ./📜️script.ts test`.

### 2.5 Features without a language-agnostic test or a third-party comparison

1. **Export notices (EN/DE text)** of `export_notices`: no test asserts the text.
2. **Export progress and cancel:** none (the export is synchronous).
3. **Drag and drop** onto CAD: none.
4. **IFC, SVG, PDF, 3MF, 3DM:** no route; the only test is the IFC "no route" assertion.
5. **DWG import of a real third-party file:** none. The DWG test builds the drawing in code and round-trips our own export.
6. **DXF import of a third-party file, OBJ/STL/PLY/glTF import of third-party files:** none. The only third-party-authored input is `IO/📥️import-admission/📦️base.step` (Open CASCADE sample).
7. **Units, orientation and names:** only glTF's Y-up is tested. Metres, layer names, colours, object names and assemblies are not pinned for any format.
8. **Multi-solid import (one file → several objects):** no test; the route returns one handle (§1.1).
9. **Export of a multi-pane document:** `saveCurrent` exports one pane; no test says that is intended.
10. **TypeScript engine import and export:** only the declared table is tested.
11. **Browser import flow (Open dialog, accept, progress UI):** `test-browser-acceptance` covers time-travel, not import.

### 2.6 Tests that look stale or disabled

- `✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧲️richness/🦀️.rs:549`: `#[ignore = "timing budget, run alone in a release build"]`. Disabled by default (read).
- `✏️editor/🧪️tests/📥️import-and-progress/🦀️.rs` `every_large_file_class_decodes_within_a_time_bound`, and `🔬️unit/📈️load-budget/`: wall-clock bounds, flaky on a loaded 16 GB machine (assumed).
- `IO/🧪️tests/🔮️third-party-readers/🦀️.rs:56`: `stl_io_reads_the_binary_stl_as_twelve_facets` but the export leaf is `stl::v_ascii` (`IO/🦀️.rs:462`). Name and leaf disagree. **Verify which format is written.**
- `IO/🧪️tests/🔬️formats/🟦️.ts` and `🧪️tests/🔗️linked-editing/🟦️.test.ts`: no `repo` target found (§2.2). They may never run.
- `IO/🦀️.rs` mod tree vs disk: declares import and export leaves that are absent (§0). Every test that uses `export_solids_as` for STEP, glTF, OBJ, STL or PNG (`IO/🧪️tests/🔮️third-party-readers`, `🔬️unit`) cannot compile against the tree as it sits.
- `🧪️tests/📐️mutate-cad-1/🦀️.rs`: replays vectors without the codec (own admission in the Python file). Its "parity exhaustive" result is not measured (read).

### 2.7 Example documents and first impression

- `ANY/📚️examples/🖼️assets/🎮️play/🌲️hexagonal-cut-concrete-forest-right.model.json`: schema `spatial.modelspace`, one model `spatial.shape` with one object (439 primitives). **The file says "right"; the declared example is `CAD_EXAMPLE_FOREST_LEFT = "hexagonal-cut-concrete-forest-left"`** (`🧬️schema/💡️inferences/🖥️scene-compute/🦀️.rs:13`). Which file the app loads was not traced (read).
- `ANY/📚️examples/🖼️assets/🎮️play/🔣️.json` (229 KB): models `spatial.shape` (1), `aec.building` (11), `aec.building.energy` (1), `aec.building.structure.classic` (11). The full forest; not clear which file the playground opens (read).
- `ANY/📚️examples/🖼️assets/🌲️concrete-forest-reference/🖼️.png`: a plan image of a hexagonal-cut concrete forest, not a 3D view. It is a reference picture, not a demo (read, viewed).
- `ANY/📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio`: a `cad.document` whose drawings and breps lists are empty (read). `demo/🟦️.ts` and `🦀️.rs` expose it as "Demo". It contains no geometry.
- **Verdict:** not a good first impression. There is one playground model, one empty demo and no sample file for any import format. A new user cannot try STEP, OBJ, glTF or DXF import without bringing their own file.

## 3. Ranked gaps

| # | Gap | Files | Size |
|---|---|---|---|
| 1 | CAD io declares import and export leaves that are absent (step, gltf, obj, stl, png). The crate does not compile as it sits. Coordinate with the mesh owner before writing leaves. | `IO/🦀️.rs` (mod tree); `IO/📥️import/🧩️deserializers/🗿️artifacts/`; `IO/📤️export/🧵️serializers/🗿️artifacts/` | M (leaves wrap `STDIO` codecs; step leaves exist in the hub copy) |
| 2 | Export has no progress, no cancel and no job; large STEP or glTF exports run in the reducer. | `✏️editor/🎮️commands/📥️io/🦀️.rs` (`save_current::handle`); `✏️editor/📤️media-export-job/` | M |
| 3 | No drag-and-drop route for CAD files; CAD actions declare no natural file format. | `✏️editor/🧭️app-manifest/🦀️.rs` (`loadRawRequest`, `saveCurrent` args); framework `🧭️natural-route.rs` | S to declare; M with a test |
| 4 | Multi-solid import returns one object (one handle); no test. | `IO/🦀️.rs` (`model_element_from_solid_handle`, `import_cad_object_by_extension`) | M |
| 5 | No third-party-authored DWG, DXF, OBJ, STL, PLY or glTF inputs; the DWG test builds its drawing in code. | `IO/🧪️tests/🔬️dwg-import/🦀️.rs`; `IO/🧪️tests/🔮️third-party-readers/🦀️.rs` | M |
| 6 | IFC, SVG, PDF have codecs in stdio but no CAD route; 3MF and 3DM have no codec anywhere. | `IO/🧾️formats/🔣️.json`; `IO/🕸️hubs/🦀️.rs`; `STDIO/🗿️artifacts/🏗️ifc`, `🎨️svg`, `📖️pdf`; new codecs for 3MF and 3DM | M (IFC, SVG, PDF); L (3MF, 3DM) |
| 7 | Units, orientation, names and layers are not pinned by any test. | `IO/🧪️tests/🔬️unit/🦀️.rs`, `third-party-readers` | S |
| 8 | Export loss notices (EN/DE text) untested. | `✏️editor/🎮️commands/📥️io/🦀️.rs` (`export_notices`) | S |
| 9 | Python oracles and the TS tests have no `repo` target; they run only by hand or may never run. | `🎬️interaction-spec/🧪️tests/🧫️fixtures/*/🐍️oracle.py`; `✏️editor/⚙️engine/🕹️interaction/🧪️tests/🌐️languages/`; `IO/🧪️tests/🔬️formats/🟦️.ts`; `🧪️tests/🔗️linked-editing/🟦️.test.ts`; missing `📋️project.json` in `🗿️artifacts/📐️cad/📦️packages/🟦️typescript` | S |
| 10 | Stale or flaky tests: `#[ignore]` richness test; wall-clock bounds in import and load-budget; STL test name vs `v_ascii` leaf. | `✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧲️richness/🦀️.rs:549`; `✏️editor/🧪️tests/📥️import-and-progress/🦀️.rs:649`; `IO/🧪️tests/🔮️third-party-readers/🦀️.rs:56` | S |
| 11 | Mutation oracle: subject half does not run our codec; the `cad_mutation_report_json` bridge is missing; parity never measured. | `🧪️tests/📐️mutate-cad-1/🦀️.rs`, `🐍️.py`; `🔮️oracles/🔣️.json` | M |
| 12 | Examples: one playground model whose filename ("right") does not match its declared id ("left"); one empty demo; no sample file per import format. | `📚️examples/🖼️assets/🎮️play/`; `📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio`; `🧬️schema/💡️inferences/🖥️scene-compute/🦀️.rs:13` | M (author four samples: STEP, OBJ, glTF, DXF) |
| 13 | Refusal fault text is hard-coded English; only the bilingual notice is localised. | `IO/🛡️import-admission/🦀️.rs` (`CadImportRefusal::fault`) | S |
| 14 | No browser test of the import flow (Open dialog, accept list, progress UI). | `🧪️tests/⏪️time-travel/` only | M |

**Not run, so not confirmed:** whether the import and export tests pass; whether the drag-and-drop route fails; whether the Python oracles still agree with the Rust subject. The coordinator's build would settle the first and third; a browser run would settle the second.
