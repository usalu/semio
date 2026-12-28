# CAD format surface and round-trip gate

Scope: read-only inventory of the current CAD format catalogue and user-facing action wiring, checked against existing exact-release browser records. No browser or build was run for this note.

## User-visible surface

The authored catalogue at `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧾️formats/🔣️.json` exposes ten import formats: STEP, IFC, glTF, GLB, OBJ, STL, PLY, DWG, DXF and JSON. It exposes twelve export formats: those ten plus PNG (picture only) and SVG (view line drawing). STEP and JSON are marked exact; geometry formats except these are marked tessellated at tolerance 0.1. The editor app manifest exposes Import CAD File, Export Model, Export Selection (partial file), and Save In Play; export options are sourced from the CAD format catalogue.

## Existing candidate evidence

The production acceptance record `production-readiness-dec26.md` identifies exact Pages release `3c5f0a81d422`. Its fresh-checkout run `20261226T150838552Z-48817-b83o24` opened 15 objects and passed preview/cancel/commit/undo/redo/reload. Run `20261226T151134831Z-54579-u8a02j` imported two JSON copies and a STEP file, with 15 objects added each time; it also checked cancelling the file choice and repeated import. The earlier strict acceptance run `20261226T144952069Z-6381-wxhlc5` records JSON round-trip restoration of 15/17 objects and further edits.

These records establish JSON and STEP imports on that candidate and JSON round-trip behavior. They do not establish an export-then-import round trip for STEP or any other catalogue format. I found no exact-candidate browser result for IFC, glTF/GLB, OBJ, STL, PLY, DWG, DXF, PNG or SVG in the cited acceptance record.

## Bounded exact-candidate gate

Use the existing `production/reimport-run.mjs <candidate-url> step` once against the exact release URL. The script exports through the visible Export Model action, feeds the downloaded STEP bytes through the visible Import CAD File picker in a fresh store, and records byte length, added object count/bounds, undo, redo and reload. The default fixture is the existing 15-object house, so this is a bounded solids round trip without adding a fixture or product scope. Treat a nonempty export plus expected new geometry and successful undo/redo/reload as the gate; retain the run ID and output in the existing production acceptance record. JSON already has a separate bounded gate in `production/json-import-run.mjs`.

After STEP passes, the same runner can cover the remaining user-visible geometry formats by passing comma-separated IDs; PNG/SVG need an artifact-validity check rather than geometry-count assertions because they intentionally contain no importable geometry.

## Harness selector correction (source-backed, not browser-verified)

The CAD app manifest registers `loadRawRequest` as the visible Import CAD File shell action. The editor action catalogue exposes the same public row, and `saveCurrent` export options are derived from `cad_export_formats()`. Its visible format rows are rendered as `Export ${format.label_en}` in English and `${format.label_de} exportieren` in German. STEP therefore appears as `Export STEP (exact solids)` / `STEP (exakte Körper) exportieren`; the old round-trip script built an English, case-sensitive selector from the lowercase ID (`Export step…`), which cannot match that public row.

Updated ticket drivers: `production/import-cancel-accepted-run.mjs` now opens the exact Actions tab, filters the public Import action, and scopes its bilingual exact button selector to the Shape panel. `production/reimport-run.mjs` now searches the public Export/Import actions, scopes them to Shape, and matches export rows by format ID case-insensitively in either public label form.

Validation without Chrome or build: Bun transpiler syntax checks passed for both drivers; the new export-row matcher passed selector checks for STEP, OBJ, glTF and JSON in English/German forms; the accepted-import fixture-only run passed (1,048,717 bytes, one object, eight vertices, six faces). The import picker and exported STEP round trip remain unverified in a browser after this selector correction.
### Actions opener follow-up

Run `20261226T200333090Z-99944-wqaegn` showed the public Actions tab can lack a usable text/accessibility name, so role-name lookup was still too brittle. Both ticket drivers now locate the visible pane toggle by `[data-slot="window-engagement-overlay"] [data-slot="window-pane-chrome-toggle"]`, focus it, and send Enter before waiting for the search field. This matches the verified framework surface; it avoids pointer activation when Inspector overlays the pane. Static Bun transpilation and exact-selector source checks passed for both drivers. This does not claim the interaction has passed in a browser.

## Frozen format dispatch audit

The authored format list in the frozen rc5 source has the same SHA-256 as live (`d6ba073c28df177af0cad402668a8fed0f225a2a4742e708c81c4516cfffa320`). The exact frozen import dispatcher and export runner also match live byte-for-byte (`import-admission`: `d2c6896e…e0de4dd344`; `export-run`: `6edd82bc…6340ebbe5a`). I found no catalogue row for DXF, DWG, IFC, glTF/GLB, STL or PLY without a corresponding user-action dispatch.

| Format | Import route | Export route | Existing source-backed evidence |
| --- | --- | --- | --- |
| DXF | `decode_cad_import_objects` → `readers::dxf::v_r12` → stdio mesh file parts | `dxf::v_r12::serialize_mesh` | `sample-files` imports a `dxf`-crate drawing and checks two named layers/bounds; `third-party-readers` reads our export with `dxf` and checks 12 faces/bounds. |
| DWG | `readers::dwg::v_ac1024` → stdio DWG mesh parts; layered import plan | `dwg::v_ac1024::serialize_mesh` | `io/tests/unit` exports then reads bytes with stdio’s DWG reader and reimports through `Part.DWG`; the independent DWG reader also confirms the emitted drawing has entities. |
| IFC | `readers::ifc::v4` | `ifc::v4::serialize_mesh` | `sample-files` exports then imports IFC and checks metre extents, colour, layer, and loss flags. |
| glTF | `readers::gltf::v2_0` with `object-gltf` | `gltf::v2_0::serialize_mesh` | `third-party-readers` opens the emitted glTF with the `gltf` crate and checks Y-up extents; source tests check exported accessor bounds and sniff the generated glTF. |
| GLB | `readers::gltf::v2_0` with `object-glb` | `gltf::v2_0::serialize_mesh_binary` | Third-party `gltf` crate opens exported GLB and checks bounds; internal export/import test checks colour survival. |
| STL | `readers::stl::v_ascii` accepts ASCII/binary | `stl::v_ascii::serialize_mesh` writes binary STL bytes (then base64-encodes for command transport) | `stl_io` reads 12 faces/bounds; an internal STL→CAD test checks 6 merged faces and two separated solids. |
| PLY | `readers::ply::v1_0` | `ply::v1_0::serialize_mesh` | `ply-rs` reads emitted PLY and checks 12 faces/bounds; internal PLY→CAD test checks separated solids and shape extents. |

`CadExportFormat` selects the exact implementation in `export-run/🦀️.rs:98–108`; `import-admission/🦀️.rs:366–383` routes each format to its typed reader. `import-objects/🦀️.rs:191–199` marks DXF/DWG as layered mesh inputs. The STL catalogue’s `binary: true` is consistent: the serializer emits binary STL and `finish` base64-encodes it only for the app command transport; the downloader/test decodes that transport before writing or reimporting.

Conclusion: the frozen release does not advertise an absent DXF, DWG, IFC, glTF/GLB, STL, or PLY code route. This is source/test evidence, not proof of the exact candidate’s browser file chooser and downloaded file round trip. The queued RC10 Chromium preflight remains the end-to-end gate. No product build, test execution, browser session, or product source edit was made for this audit.

## Packed RC10 format diagnostic

Run `20261227T035420006Z-86750-oaaaht` completed all seven strict browser cases on `9bd4062ddf58` with exit zero. Each exported file added 15 objects to the 15-object house, produced the same spatial bounds, undid to 15, and redid and reopened all 30. Browser console error lists were empty. Imports took approximately 8.3–9.8 seconds and reloads 8.8–10.4 seconds on loopback with concurrent host work. DXF and DWG explicitly import faces and report skipped lines, arcs and text. IFC reports geometry, names, layers and colours while leaving out properties and the spatial hierarchy. glTF and GLB report faceted solids. This diagnostic verifies the geometry-format routes on RC10. The exact final release follows the same strict format suite after its byte verification and primary browser gates.

### Picture export

The strict format runner now downloads PNG and SVG through the actual Export actions. Chromium decodes both formats and checks that rasterization contains visible geometry. The PNG has the correct file signature. The SVG must be well-formed SVG with at least one vector geometry element. Both outputs must have meaningful dimensions and more than one sampled pixel value. Runner syntax checks passed in `20261227T051432251Z-83530-bewvxu` and `20261227T051432251Z-83529-hfpzfg`. The RC10 picture-only preflight is queued in `20261227T051432671Z-83553-9cpw3y`. The final strict formats gate includes both picture outputs.

The RC10 picture preflight passed. Chromium independently decoded the 43,266-byte PNG at 512 by 512 with 481 sampled colors. It decoded the 10,042-byte SVG at 1,600 by 1,200 with 34 vector elements and 330 sampled colors. Neither export produced a browser exception. The run is `20261227T051432671Z-83553-9cpw3y`.


## Current live source and action audit (2026-12-28)

This pass reads the current shared worktree, not a frozen guest. It did not build, run a browser, or change product source.

The authored format schema 🚪️io/🧾️formats/🔣️.json declares 10 imports (STEP, IFC, glTF, GLB, OBJ, STL, PLY, DWG, DXF, JSON), 12 exports (those shared formats plus PNG and SVG), and the labels, extension, MIME, binary/text and fidelity claims. Rust CAD_FORMATS mirrors those rows; io/tests/🔬️unit/🦀️.rs::the_format_table_matches_the_language_neutral_table asserts exact row equality. The same test suite ties the stdio kind arrays to the rows and exercises each non-JSON, non-SVG solid exporter. every_importable_solid_export_round_trips_to_the_same_extents round-trips the shared mesh formats; DWG has a separate export→import route test.

Import UI and dispatch are sourced from that table: CadImportFormat::row maps JSON to the spatial-scene reader, extensions reads catalogue extensions, of_name resolves names case-insensitively, and cad_import_accept() derives the chooser filter from CadImportFormat::ALL. The app manifest describes the public picker for the same non-JSON geometry formats plus a spatial scene. It feeds the retained import command, which admission-checks and reads in charged slices before typed decoding. No missing or extra chooser extension was found in the live route.

saveCurrent options and the editor catalogue both derive their format choices from cad_export_formats(). SVG intentionally does not use the solid serializer match in io/📤️export-run/🦀️.rs: commands/📥️io/🦀️.rs::CadStagedExport::step routes drawing fidelity to the host IconRenderExport effect and renames the result .svg. The editor-level save_current_offers_and_downloads_every_shared_export_format test checks that effect and extension; the existing RC10 Chromium evidence below independently decoded the emitted PNG and SVG. saveSelected is a partial spatial JSON export, saveInPlay writes back the playground document, and JSON saveCurrent is the full document copy.

No objectively false advertised file extension or absent live import/export route surfaced. PDF is explicitly described as unavailable with the stated SVG-and-print recovery, so it is a declared product boundary rather than a silent missing route. Historical exact-candidate browser evidence is recorded above, but this pass did not establish that the current live source has been packed into the latest candidate. The remaining actionable release gate is to run the existing production/reimport-run.mjs matrix against the exact newly packed candidate, including the actual file chooser and downloaded bytes; source tests alone do not prove that surface.

The app manifest currently documents a broad interactive set (selection, transforms, annotations, construction planes, layer controls, visibility, sectioning, reference overlays and file actions) and classifies migrated interactive jobs. This audit found no source-level manifest-to-handler absence during the bounded IO and action review. Browser-only accessibility and interaction claims remain dependent on the focused exact-candidate probes already listed in this ticket; the current-source read does not upgrade those older browser records.
