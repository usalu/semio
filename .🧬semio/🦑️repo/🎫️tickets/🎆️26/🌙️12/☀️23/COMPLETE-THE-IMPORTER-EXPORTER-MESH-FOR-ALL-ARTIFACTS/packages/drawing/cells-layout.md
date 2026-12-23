# layout cells

Status: all code and tests are written and reviewed by reading only; NOTHING is compiled or tested yet. `mesh-matrix.py` reports layout complete (declared and mounted). `gap (unverified)` turns into `done` only after a passing run.

## Decisions
- DWG is AC1024 everywhere (the stdio writer's `WRITTEN_VERSION`).
- Opening a file replaces the layout document in one undoable `replaceDocument`; geometry becomes owned Drawing members, svg/dxf/dwg text becomes native text frames.
- One kinds pair: `LAYOUT_IMPORT_STDIO_KINDS` / `LAYOUT_EXPORT_STDIO_KINDS` in the model crate. No `n/a` cells.
- Every format has a `#[path]`-mounted Rust leaf; `import_document` / `export_document` dispatch through the leaves.
- Editor: `importDocumentRequest` (EN "Open Document", DE "Dokument öffnen"), `importDocument`, `exportJson`; dropping a file no card reads opens it.

## Cells
| cell | state | test that must prove it |
|---|---|---|
| import svg, dxf | gap (unverified) | interchange `publish::drawings_publish_editable_text_frames_and_owned_geometry` |
| import dwg | gap (unverified) | `publish::drawing_exports_reimport_with_their_text_and_geometry` |
| import pdf, step, idml, json | gap (unverified) | `publish::documents_publish_from_pdf_step_idml_and_json` |
| export svg | gap (unverified) | `publish::svg_export_states_text_size_family_and_paint_to_an_independent_reader` (roxmltree) |
| export png | gap (unverified) | `publish::png_export_is_read_by_an_independent_decoder` (png) |
| export dxf, dwg | gap (unverified) | `publish::drawing_exports_reimport_with_their_text_and_geometry`; `vector_scene` tests |
| export pdf, step, idml | gap (unverified) | existing interchange tests (lopdf, Part21, zip/xml readers) |
| export json | gap (unverified) | `publish::documents_publish_from_pdf_step_idml_and_json` (serde_json) |
| editor open/export | gap (unverified) | editor-commands `import_document` tests, editor unit tests (window scope) |
| io-mesh layout row | gap (unverified) | `repo test-file -- "✏️s/🔌️plugins/🧪️tests/🔀️io-mesh/🟦️.ts"` |

## Known limits
- A document with drawing members cannot be re-exported by the interchange dxf/dwg/svg/png route: `layout.export.member-source-required` (pre-existing; needs the member read in `InterchangeExportSession`).
- stdio drawing parsers are not resumable: import progress and cancellation act between decode, parse and lift.
- stdio DXF reader drops colours and line widths (reported as `layout.import.dxf-attributes`). Missing stdio features: DXF colour/lineweight read, DWG text size/transform write.

## Runs
- 2026-12-23 fleet `cargo check` of the layout workspace: not taken (`replica divergence report` timeout, /Volumes/semio-store).
- 2026-12-23 `mesh-matrix.py | grep layout`: `📏️layout/🗿️artifacts/📏️layout: complete`.
- Local `test -p semio-s-artifact-layout-layout-io --test interchange` queued, then stopped before it ran (stale lock after new dependencies).

## Next (pick up here)
1. Wait for the coordinator to confirm the refreshed lock of `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout` ("manifests ready" sent).
2. One fleet submission or one queued local run, in the background, from the repo root:
   `repo capacity run --memory=1500 -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-io -p semio-s-artifact-layout-layout-editor-commands -p semio-s-artifact-layout-layout-editor --lib --tests`
   The editor tests include the window scope fixture (`importDocumentRequest`, `exportJson` rows added).
3. Fix what fails, turn the cells above into done, delete `packages/drawing/🗑️generated/`, `repo claim release --fixed "✏️s/🔌️plugins/📏️layout/" --agent=mesh-layout`.

## Changed files (under `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any`)
- `🧬️schema/🦀️.rs` (kinds constants)
- `🚪️io/🦀️.rs` (mounts, composer routes, dwg ac1024, text typography, reporting projection), `🚪️io/📦️packages/🦀️rust/Cargo.toml`
- `🚪️io/📤️export/📐️vector-scene/🦀️.rs`, `🚪️io/{📤️export/🧵️serializers,📥️import/🧩️deserializers}/🗿️artifacts/**`
- `🚪️io/🔀️interchange/🦀️.rs`, `📥️publish/` (module, fixture, tests), `🗣️sentences/`, `📕️pdf`, `📦️idml`, `📐️step` (visibility), `🧪️tests/🦀️.rs`
- `✏️editor/🎮️commands/` (`📂️import-document`, `🗃️import-document-request`, `🔣️export-json`, `📂️import-file`, `🚫️faults`, `🦀️.rs`, Cargo.toml)
- `✏️editor/` (`🦀️.rs`, `🔀️args-bridge`, `🧵️retained-command-factories`, `🕹️layout-play-app`, `🧱️create-layout-app`, `🧪️tests/🔬️unit/window-scope.json`)
