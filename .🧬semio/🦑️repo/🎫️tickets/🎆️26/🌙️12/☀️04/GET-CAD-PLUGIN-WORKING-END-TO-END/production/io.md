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
