# 🚪️ CAD import/export, examples and tests (2026-12-24)

Short names as in `brief.md`. Nothing was compiled. Marks: **run** (executed), **read**, **assumed**.

## 1. The missing io leaves

- **Cause (read).** Not an ignore or replica rule: `.gitignore:204` (`!**/🔖️*/**`) re-includes these folders and the replica journal has no delete events. g1-m21 (mesh ticket) published `ANY/🚪️io/🦀️.rs` at 24 Dec 01:13 and never published the nine new leaf files — the loss `COMPLETE-ARTIFACT-IMPORT-EXPORT-MESH/coordination-formats.md` records under "03:45" (39 files). The leaves deleted by commit `82c0bdf59a9a` are the older generation and were not reused.
- **Fix (run).** `repo fleet mesh call g1-m21 read`, sha256 verified, placed only where absent (`place-fetched.py`). Nothing was rewritten at this step.
- **Proof (run).** `python3 -I T/production/check-module-paths.py` checks every `#[path]`, `include_str!` and `include_bytes!` below the CAD plugin; exit 1 lists absent files. 750 checked, 0 absent. With roots `✏️s 🧰️framework` it still lists absent files in other plugins and in framework tests.
- It cannot prove that the crates compile. The coordinator's build does.

## 2. Changes

### Units (two real defects, read)
- STEP export declared millimetres for a model in metres, and STEP import converted files into millimetres. Export now declares metres (`StepExport::metres`, new in the stdio STEP owner) and import reads into metres. The `semio/brep` round trip in the export is gone (it dropped the unit context).
- OBJ, STL, PLY, DXF and DWG files state no unit: their numbers are read as metres, and the export says so.

### Import: several objects
- `📥️import-objects/`: one object per STEP solid, OBJ `o`/`g` part, glTF node (node transforms applied, which the stdio mesh reader ignores), DXF/DWG layer. STL and PLY are one object. Over 512 parts, one object.
- Names kept (OBJ, glTF, STL `solid` line, STEP solid or single product name, DXF/DWG layer); colours kept from glTF materials and STEP styled items; layers from DXF/DWG layers and STEP presentation layers, created in the document when missing (`cad_import_objects_emit`).
- DWG is now an object format. Before, it replaced the document with a handle whose content was never published (read; assumed to have shown empty).

### Export job
- `📤️export-run/` steps one solid or STEP face per turn; `saveCurrent` and `saveInPlay` run it in `CadExportWork` with progress (en/de) and cancel. The inline handlers drain the same plan.

### Drop route
- `importCadFile` is now a command (was an action) with `ActionArgDef::file_drop` for every import extension; `import_maximum_bytes` covers the data URL. The framework assembles the chunks (read).

### Loss notices
- In metres, decimal comma in German, plus the unit notice. Fixture `🧪️tests/🧫️fixtures/📣️export-notices` and a test.

### Examples
- New `house` example, first in the picker: slabs, walls with a door and a window opening, porch posts, roof, four layers with materials, a floor plan reference. Openings are gaps between wall parts, not hosted openings. Layer names and the node label are English data.
- Samples in `📚️examples/🖼️assets/📥️samples`: OBJ, STL, PLY (three.js), GLB (glTF-Transform), STEP (Open CASCADE). Test `🚪️io/🧪️tests/📥️sample-files` with fixture `📥️import-samples`. DXF is written by the `dxf` crate inside the test. **No third-party DWG sample exists** (no writer available).
- **Left/right mismatch: not one.** The example id is `…forest-left` and the loaded model `🎮️play/🔣️.json` holds only left ids. `…forest-right.model.json` is a separate right-hand model that no code references. Left in place.

### Tests and targets
- Two wall-clock bounds replaced: large files are now checked by counted read turns; the mounted import keeps only its 1024-turn cap.
- New target `@semio-tech/cad-cad-rs:verify-language-oracles` (TypeScript laws and Python oracles).

## 3. Untested, and risks

- **No Rust compiled or run.** The edited files parse (`rustc -Z parse-crate-root-only`, run). No rustfmt on this toolchain.
- The new target was not run: `bun` is not on the PATH here.
- Python oracles run by hand: all 14 in `🎬️interaction-spec`, 3 engine fixtures, curve-corners, unique-keys and spatial limits pass. **Fail:** `🌐️languages/🐍️.py` (87 attribute assets, 86 expected), `🌐️languages/🧮️commit-geometry` (`plane.fromFace` differs), `🗂️layers` (no `jsonschema`), `🎨️appearance` (no `PIL`), `📐️mutate-cad-1` (no `semio_repo_test`; not in the new target). So the target fails today.
- `house` DSL (especially `layers=[…]`) is hand written and was never parsed. It is now the first example, so the history laws run on it and the shell may announce it at boot.
- Changing `importCadFile` from action to command: manifest or dispatch tests that expect an action may fail.
- Drop of large files: whether the retained command's raw-wire ceiling (49 152 bytes) applies to the assembled arguments was not verified. Picked files are unaffected.
- STEP names, colours and layers assume the reader answers solids in ascending entity id order.
- Not carried: DXF/DWG layer colours, OBJ materials, PLY vertex colours, object and layer names on **export**.
- A new dependency `cad-transform → cad-mut-nodes` was added to `Cargo.toml` and by hand to the CAD and hub `Cargo.lock`.
- The TypeScript engine twin was not updated (DWG as object, several objects).

## 4. Not done

- **IFC, SVG, PDF routes.** They need new crate dependencies in cad io and lock updates in every workspace that holds it. Route for SVG/PDF: the existing `CadIntoDrawing` hub edge, then stdio's drawing → SVG/PDF writers (export only). IFC: stdio IFC → `semio/model` for import; needs its geometry to reach a brep or mesh first.
- **Import progress inside the decode.** Agent `a96589f17c6c7ec91` owns it (audit finding 8); the seam is `import_objects::mesh_objects` / `step_objects`.
- Import loss notices (unit unknown on import).

## 5. Files

New: `ANY/🚪️io/📥️import-objects/🦀️.rs`, `📤️export-run/🦀️.rs`, `🗺️geometry-import/🏠️house/🦀️.rs`, `🧪️tests/📥️sample-files/🦀️.rs`; `✏️editor/🧵️retained-command-tools/📤️export/🦀️.rs`; `✏️editor/🎮️commands/📥️io/🧪️tests/🔬️unit/🦀️.rs`; `📚️examples/🏠️house/…`, `🖼️assets/🏠️house-plan/🖼️.png`, `🖼️assets/📥️samples/*`; fixtures `📣️export-notices`, `📥️import-samples`; `T/production/check-module-paths.py`, `write-import-samples.mjs`, `draw-house-plan.mjs`.
Fetched: the nine leaves (five of them then edited: the four imports and the STEP export).
Edited: `ANY/🚪️io/🦀️.rs`, `🛡️import-admission`, `🗺️geometry-import/🦀️.rs`, all import leaves, STEP export leaf, io tests; editor `🦀️` neighbours: `🎮️commands/📥️io`, `🎮️commands/🗺️model-definition`, `🧵️retained-command-tools`, `🪟️editor-and-interaction-scope`, `🧭️app-manifest`, `📤️media-export-job`, `🎭️modes/✏️edit/🛠️tools/🧭️transform` (+ `Cargo.toml`), editor tests; `📚️examples/🎬️demo` (`🦀️.rs`, test); `🧪️tests/🔬️rust-package-commands`, `📦️packages/🦀️rust/📋️project.json`; stdio STEP `📐️geometry/🦀️.rs`; two `Cargo.lock`.

## 6. Second round (2026-12-24, ~05:15–06:00)

Still nothing compiled. This section supersedes §3 and §4 where they differ.

### House document
- **Run** (`T/production/check-house.py`, repository Python): an independent reader of the record text parses the whole document; `jsonschema` validation against `🧬️schema/📸️snapshot/🔣️.json` answers 8 errors, all `orientation`/`scale` required on references — the existing demo document answers the same 8, so the schema is stricter than the text printer (not fixed). No Python reference reader for the CAD text exists; the reader is mine, the Rust parser was not run.
- **Rendered and looked at** (`🗑️generated/house.png`, z-buffer of the Rust `PARTS` table with the layer colours; not the app's renderer): a small house with porch, door, window and roof; reads well. No door leaf or glazing.

### IFC import and export (done, manifests changed)
- Import: `📥️import/…/🏗️ifc/🔖️4` reads with stdio's Part 21 codec and `stdio-ifc-geometry` (not the IFC artifact crate): one object per product with geometry, name, layer, styled colour, project length unit → metres. IFC 2x3 by header.
- Export: `📤️export/…/🏗️ifc/🔖️4` writes IFC4, one `IfcBuildingElementProxy` with a triangulated face set per solid, metres, layer name, colour.
- `.ifc` joins the format table, chooser, drop route, sniff (Rust and TS: `FILE_SCHEMA` names IFC), fixtures. Manifests: cad-io and CAD workspace `Cargo.toml`, CAD `Cargo.lock` (+`ifc-geometry`, +`ifc-geometry-rings`), hub `Cargo.lock` (edge). Locks edited by hand, not verified by cargo.
- Loss notices: import and export, English and German, fixtures `📣️import-notices` and `📣️export-notices`; the picked job passes `request.ui_axes`.
- Exported STEP/IFC/glTF layers now carry layer names instead of layer ids.
- Tests written, **not run**: IFC round trip and import notices in `📥️sample-files`. The IFC files were never read by a third-party IFC library (IfcOpenShell is in the repository Python environment; an oracle test on a compiled export is owed). No third-party IFC sample was added.

### SVG and PDF (prepared, not mounted)
- **Slim route found (read):** `Effect::IconRenderExport` — the host draws SVG (and PNG) from an inline GLB data URL, with visible and hidden lines, outlines, sections and scale, outside the guest. CAD needs no new crate and no manifest edit. Prepared in `T/production/pending-svg-export/` (request builder, effect, test). Untested: whether the host expects glTF Y-up camera coordinates, and the inline size budget for large models.
- **PDF:** the host request knows only `svg` and `png`. The codec route costs 52 crates. Cheaper candidates: run `cad → drawing` (existing hub edge) → PDF in the stdio guest, or add PDF to the host renderer. stdio's drawing export `entries()` lists svg, dxf and png only, not pdf. Decision open.

### Oracles and target
- The target now runs Python through `uv run --locked --no-sync python` (repository environment: `jsonschema`, Pillow) and runs `mutate-cad-1` through the repository Python host with a plan built by `buildCasePlan`.
- **Run directly** (not through the graph, as asked): TypeScript 20/20 pass; `mutate-cad-1` 90/90 scenarios pass; 23 other oracles: 21 pass, 2 fail — `🌐️languages/🐍️.py` and `🌐️languages/🧮️commit-geometry`. Their failures changed between two runs while interaction assets were being edited by another agent; I did not touch them. The target fails until they pass.
- **Not run:** `verify-language-oracles` through `repo run` (cancelled: the graph planner reserved 3.5 GB). Its mutate block was therefore never executed as written.

### Extensions and hub composition
- **Read:** the four CAD extensions declare `commands: []` and no artifact kinds; they depend on plugin `cad` only. Nothing to align.
- The hub composition `📐️cad` registers the same Rust declaration, so it follows the code. Its **generated** descriptor `🧩️component/🔣️.json` is stale: export kinds `dwg, gltf, json, obj, step, stl` (missing `dxf, ply, png, ifc`), `importCadFile` as before. It must be regenerated from a built component; not hand edited.

## Round 3 (SVG, PDF, schema, language oracles, outside readers)

### 1. SVG export (read; not compiled, not run)
- `saveCurrent` offers `svg` (row 12 of `CAD_FORMATS`, fidelity `drawing`). The export run writes the pane's solids to GLB, then emits `Effect::IconRenderExport` with `cad_drawing_request` (window camera, orthographic, fit 5 %, visible/hidden/outline lines, up +Z, +Y for a plan view). The host already stands GLB Y-up back to Z-up (`glb_world_frame`, read).
- Models over 16 MiB of base64 are refused (`cad.export.drawing-too-large`, en/de). Loss notice en/de.
- Files: snapshot schema, `🧾️formats/🔣️.json`, `🚪️io/🟦️.ts`, declared-formats and export-notices fixtures, `🎮️commands/📥️io` + its unit tests, fault notices, kit (the emit admission now accepts `IconRenderExport`), editor file-effect test, io unit test. No manifest change.
- Untested: everything in Rust; the host drawing itself has not been run with this request (camera framing is the main risk). TS format test 8/8 (run, before the last Rust-only edits).

### 2. PDF (read)
No existing host means: `IconRenderFormat` is `svg|png`, no print effect in the kernel, no `window.print`/print-to-PDF found in the renderer. PDF is left out; a `saveCurrent` with `pdf` is refused with `cad.export.pdf-unavailable` (en/de: export SVG and print it).

### 3. `orientation`/`scale` schema errors (run)
The Rust reader defaults `orientation`, `scale` and `opacity` (`#[value(default)]`), and the `replace-references` payload schema does not require them. The artifact schema was wrong: the three are no longer `required`. `check-house.py`: 0 schema errors. Document contract oracle (170 snapshots, 56 diffs): pass. The TS type still says `T | null` (not optional).

### 4. `🌐️languages` oracles (run: both exit 0)
- `🐍️.py`: expected asset counts now typology 64, action 120, interaction 94, attribute 87 (no duplicate ids; typology/interaction growth confirmed by the tools agent, action +63 and attribute +1 accepted as found, author unknown); a path-valued commit param named `text` is no label.
- `🧮️commit-geometry/🐍️.py`: added `annotation_cases()` (annotate.*, measure.angle/keep.dimension, plane.*; values from vector geometry); `--check` compares numbers to 1e-9 because `math.dist` differs in the last digit between the system Python 3.9 that wrote the fixture and 3.14.

### 5. Outside-reader check of our exports (prepared; run after native binaries exist)
Writer: the cad-io library test binary (`semio-s-artifact-cad-cad-io`, `--lib`), test `writes_the_export_check_files`; it writes `check.{step,ifc,glb,stl}` only when `SEMIO_CAD_EXPORT_CHECK_DIR` is set.

    SEMIO_CAD_EXPORT_CHECK_DIR=<T>/🗑️generated/exports <cad-io test binary> writes_the_export_check_files
    <repo python> -I <T>/production/check-exports-ifc.py <T>/🗑️generated/exports
    node <T>/production/check-exports-occt.mjs <T>/🗑️generated/exports

Expected: box 2×3×4 m "Walls" #336699 (volume 24, 6 STEP faces, 12 IFC triangles) and cylinder r1 h2 "Posts" #cc3333 (volume 2π, 3 STEP faces); IFC4 in metres; OpenCASCADE reads millimetres (24e9 mm³, extent 2000×3000×4000).
Tried (run): the OpenCASCADE script on the third-party sample STEP (10 mm box, reads 1000 mm³, 6 faces); the IFC script on an IfcOpenShell-made stand-in (all checks on the box pass; the stand-in's second body is not a cylinder). Neither has read a file of ours. GLB and STL are written but no script reads them. Colours and layers of STEP are not checked by the OpenCASCADE script.
