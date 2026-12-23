# writer cells

Status (interim): code and tests written; NOTHING compiled or run yet. No writer build until the coordinator refreshes the locks
(`✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer`, `✏️s/🔌️plugins/✒️writer/🏭️bridge`). `mesh-matrix.py`: writer complete (declared and mounted only).

Paths are relative to `S = ✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Cells

`done` needs a passing test, so every cell is `gap` (unverified) until the run.

| format | direction | state | leaf | evidence (not run) |
|---|---|---|---|---|
| md | import / export | gap: not run | `🚪️io/…/📝️md/🔖️commonmark` | `markdown_export_is_read_by_comrak`, `markdown_and_plain_text_round_trip_verbatim` |
| txt | import / export | gap: not run | `🚪️io/…/🔤️txt/🔖️utf-8` | `text_export_is_the_readable_document`, round trip above |
| json | import / export | gap: not run | `🚪️io/…/🔣️json/🔖️rfc8259` (unchanged) | `json_export_is_the_whole_snapshot_and_reads_back_exactly` (serde_json) |
| docx | import / export | gap: not run | `🚪️io/…/📜️docx/🔖️ecma-376` | `docx_export_is_read_by_zip_and_quick_xml`, `structured_formats_round_trip_what_they_hold` |
| html | import / export | gap: not run | `🚪️io/…/🌐️html/🔖️5` (new) | `html_export_is_read_by_html5ever`, round trip above |
| pdf | import / export | gap: not run | `🚪️io/…/📖️pdf/🔖️1.7` (new, replaces the 1.4 page-text leaves) | `pdf_export_is_read_by_lopdf`, round trip above |
| all | payload leaves | gap: not run | registry `🚪️io/🦀️.rs` | `every_leaf_round_trips_through_its_stdio_payload` |
| all | editor | gap: not run | `✏️editor/🎮️commands/📤️media` | `an_imported_file_is_one_undoable_edit_and_exports_back` (editor tests), 4 command tests |

Tests: `🚪️io/🔀️exchange/🧪️tests`, `✏️editor/🎮️commands/📤️media/🧪️tests`, `✏️editor/🧪️tests`.
Intended commands: `repo test-file -- "<S>/🚪️io/🔀️exchange/🧪️tests/🔬️unit/🦀️.rs"`, same for the other two.

## Decisions

- One mapping module `🚪️io/🔀️exchange` over `semio-s-artifact-stdio-exchange-document`; no own parser or writer.
- One constant pair `WRITER_IMPORT_STDIO_KINDS` / `WRITER_EXPORT_STDIO_KINDS` in the schema crate.
- md and txt are verbatim when the language matches; json is the whole snapshot; docx/html/pdf go through the exchange document.
- Editor: `exportDocument {format}`, `loadDocumentRequest`, `importDocumentFile {name,payload}`; one import is one edit; file at most 4 MiB, text at most 1 MiB; losses shown as one notification.
- Artifact preparation now admits whole-text edits up to 1 MiB and the id/uri/language mutations (import needs them); splices stay at 4096.

## Not run

Everything: cargo check, all tests, the mesh check.

## Shared issues

- Writer builds depend on the exchange-document crate, owned by `stdio-docs`.
