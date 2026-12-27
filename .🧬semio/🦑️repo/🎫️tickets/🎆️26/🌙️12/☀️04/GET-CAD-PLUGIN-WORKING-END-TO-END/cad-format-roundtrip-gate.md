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