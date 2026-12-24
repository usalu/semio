# Import of document files and dead code

Closed out early. **Nothing here has been compiled or run.** My queued builds are cancelled.

## Written
`L` = the Layout artifact, `E` = its `✳️any/✏️editor`, `C` = `E/🎮️commands`.

- `importFile` opens json, idml, zip (replace the document), pdf, step (append pages, with drawing children), dxf, dwg (vector card via SVG). Card media, SVG included, unchanged. One `Emit` per file.
- New `C/📂️import-file/📄️document/🦀️.rs`, `C/📂️import-file/🧭️picker/🦀️.rs` (retained tool `pickImportFile`, "Import File…" / "Datei importieren…").
- Changed: `C/📂️import-file/🦀️.rs`, `C/🦀️.rs`, `C/🚫️faults` (3 notices EN/DE), `C/📦️packages/🦀️rust/Cargo.toml` (io, base64, stdio drawing + import + export deps), `E/🦀️.rs`, `E/🧵️retained-command-factories` (lanes WindowTransient + Child for `importFile`, stage `layout.import.read`, report), `E/🔀️args-bridge`, `E/🧱️create-layout-app`, `E/🧪️tests/🔬️unit/🧪️cases.rs`, Blueprint `🫧️transient/🦀️.rs` (import heading and lines EN/DE, reuses `export_report`).

## Tests that matter (never run)
- `-p semio-s-artifact-layout-layout-editor-commands`: five new tests in `C/📂️import-file/🧪️tests` (fixture `🧫️fixtures/🔣️documents.json`). Written together with the code, not seen red. PDF, IDML and package inputs are produced by our own writers; no third-party oracle.
- `-p semio-s-artifact-layout-layout-editor-tests`: `command_ids_are_unique_and_match_the_declared_manifest_actions`.

## Open
- 1a: progress is one stage plus importer checkpoints; `import_document` and drawing decoding run in one turn (IO would need a resumable import session). The report only reaches an addressed Blueprint window. A file arriving through `canvasDrop` (not `importFile`) is not opened as a document. `🌎️hub/.../🧩️component/🔣️.json` not regenerated. `.zip` is routed to the io owner's `zip` arm.
- 1c (not started, `🧬️schema` is another agent's): format lists at `🧬️schema/🦀️.rs:908`, `E/🧱️create-layout-app/🦀️.rs:89`, `E/⚙️engine/🦀️.rs:46` still differ; `import_document` now also reads zip.
- 1d, card owner: `semio-framework-pixels-webp` (`WebpDecodeJob`) decodes lossy and lossless WebP. Add `image/webp` to the media of `🃏️card/🧩️extensions/🖼️image/🦀️.rs` and a Webp arm to its `Format`/`Codec`; `linked_picture` (schema) needs WebP too. The picker already accepts it.
- 1e (not done): picked images still have `proxy_data_url: None` (`E/🎞️reserved-import-job/📎️committed-image.rs`). The preview has to be collected inside the upload job under its retained grants, and no test drives that job.
- 2 f (nothing deleted). Seen: `references.rs` in `⚙️job` changed 12-22 18:28 and `page-drawing-source.rs` 12-23 21:50 (leave both). Older than 48 h: `📥️interaction-source.rs`, `⚙️job/📋️packet.rs`, `⚙️job/🧪️scan.rs`, `📋️clipboard-integration-tests.rs`, `📄️page-command`, `🪟️window-actions`, `🧵️retained-page-drawing`. Reachability not proven; no claims live.
- 2 g `original-body`, 2 h `declared-action-law` (still missing, so `layout-editor` lib tests do not compile): not started.

## Deleted paths
None.
