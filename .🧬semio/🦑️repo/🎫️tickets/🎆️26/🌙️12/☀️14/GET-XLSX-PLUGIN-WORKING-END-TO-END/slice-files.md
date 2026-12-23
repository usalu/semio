# Slice: files, previews, Unicode PDF (2026-12-23)

Stage `/private/tmp/claude-501/s/120007659144/scratchpad/feat-files` (`tree/`, `base/`, `registration.md`). Source stage only: **no Cargo was run, nothing in the live tree was changed except this note.**

## Built

| Gap | Behaviour |
| --- | --- |
| Workbook types | `.xlsx`, `.xltx`, `.xlsm`, `.xltm` open and save with the main content type they had. Macro projects, external links, custom XML, slicers and unknown parts stay; macros are never run. The editor says so above the grid (en, de) |
| Byte fidelity | The bytes of every XML member are kept once (`XlsxSources`, shared by every copy of the snapshot), given up when the member is first changed, and compared only at save. No XML is written at open. In the native pack an unchanged part is stored as bytes only and read back in 64 KiB slices with progress and cancel. Binary parts are verbatim |
| Calculation chain | Unchanged behaviour: entries whose cell lost its formula are pruned; an empty chain goes with its relationship and override. A law now covers it |
| `.xlsb` | Listed for Open so that it reaches the editor, which refuses it with an en/de notice |
| Save name | The extension and media type follow the content type of the workbook main part, never the remembered name: React Save and Export, the query lane `semio.natural-file.v1`, the guest natural port descriptor, MCP `artifact_export` (`fileExtension`, `mimeType`), native wgpu Save. The hub has no natural-file export path |
| Previews | New domain-neutral lane `semio.artifact-preview.v1` on `document_query` (schema, paging, per revision cache in guest and shell, progress, cancel). XLSX: first visible sheet, at most 12 x 8 visible cells with number formats, fonts, fills, borders, merges; sheet names, used size, text alternative. Shown under "Files on this device" |
| PDF text | Text outside Windows-1252 is set in Libertinus Serif; box drawing and 22 common symbols the Serif lacks (✓ ✗ ✕ ✖ ☐ ☑ ☒ ➔ ➜ ➤ ⇨ ▪ ▫ ◯ ► ◄ ☆ ⚠ ✅ ❌ ❗ ✦) are vector outlines of our own; Libertinus Mono covers the rest it has. All embedded as Type 3 subsets with `ToUnicode`. An export that could not draw a character names it (with code point) in an en/de notice |

## Cost of a large workbook (computed from the code)

A 50 MB workbook does not open, before or after this slice: the paged path admits 16 MiB of file, and the natural-file contract retains at most 32 MiB (33 554 432 bytes) of archive-independent output, per member and in total. The figures below are per byte, shown for 50 MB of XML to answer the question as asked, and hold up to those ceilings.

| Step | Work | Memory |
| --- | --- | --- |
| Open (stepped, 4 096 units a turn) | inflate 50.0 M units + text check 0.8 M + parse 50.0 M = 100.8 M units, about 24 600 turns with progress and cancel | source 50 MB once, plus the trees (their size depends on node count and was not measured). No second copy, no writing of XML |
| Snapshot copy | one reference count for the bytes | 0 |
| First edit of a part | bytes of that part released | minus its size |
| Store (native pack) | copy 50 MB of member bytes; only changed parts are written from their trees | |
| Reload | parse 50 MB in about 760 slices of 64 KiB with progress and cancel | as after open |
| Save `.xlsx`, nothing changed | per part one pointer comparison; content types and relationship lists parsed again (small); copy 50 MB; deflate 50 MB | 50 MB transient copy plus the archive |
| Save, one sheet changed | as above, and that sheet alone is written from its tree | |

**Save is still one unsplit call.** The framework's natural-file export is the synchronous `encode_natural_file_in`; the per-part comparison and copy are cheap, but the deflate of all members has no progress or cancel. Splitting it needs a retained media export job for the natural port, which was not built.

## Limits

- No font or outline here covers CJK, Arabic or emoji: those show as `?`, are named by the export and are still found and copied as themselves. Right-to-left scripts are drawn in logical order.
- Bold is the regular outline with a stroke; advances are not widened.
- The preview ignores conditional formats, charts and pictures; volatile formulas show as not calculated.
- A preview of a file that is not open loads it into a throwaway instance. The guest keeps one built preview.
- The source bytes are not part of the value (JSON) form of the snapshot: a snapshot rebuilt from JSON is written canonically. The native pack and SQLite keep them.
- A workbook with a UTF-16 XML member is still refused as not UTF-8; a byte order mark was not checked.
- wgpu, native Save: the dialog still proposes `.xlsx`; the file is written under the content's extension, and a different existing file of that name is refused, not replaced. Browser wgpu: no natural Save branch was found in the shell, so nothing was changed there.
- wgpu has no preview. The file list exists (`LocalFileRow`, the "Files on this device" band) and so does the transport (`Event::Request` over `exchange_events`, used for extensions). Missing: a bridge method that sends the preview query to a document instance and settles the other effects of that turn, and the card in the band (render step, accessibility node, en/de texts, progress and cancel).
- Content merged from several authors, or brought back by undo, can pass the memory limit of the reader: edits stop 68 MiB below it (4 authors x 960 KiB x 18), which is a reserve, not a proof. Such a workbook still saves (added formula results left out) and does not reopen.
- The admission estimates the written file as binary parts plus half the XML. XML that compresses worse than 2:1 makes the real file, and the memory of opening it, larger than estimated.
- The bounds that admit an edit without applying it are argued for cell writes, shared strings, relationships, content types, pasted cells, stored results, line inserts and deletes, sorting and sheet renames; a random law checks single cells and shared strings only. All other kinds are applied to a copy first.

## Checked

- Python, run again after the follow-up: `🔬️workbook-types/🐍️oracle.py` (4 types), `🐍️unicode.py --write` (7 texts; fontTools coverage and widths, pypdf reads a Type 3 reference file). `🐍️preview.py` (openpyxl) ran in the first pass; its inputs are unchanged.
- bun: natural representation 8/8 (scratch copy). First pass, inputs unchanged: XLSX sqlite snapshot 12/12, artifact preview 4/4.
- `tsc`: no errors in `🔶️scope/🟦️.tsx`, the new helper and its test (only errors of the live tree elsewhere).
- `rustfmt` parses all staged `.rs`; staged JSON parses; no base file drifted (`tools/rebase.py`).

## Not run

All Rust compilation and laws (including the new ones: workbook representation and shared bytes, representation answer, MCP export fields, wgpu content path, shapes, missing-character notice), the browser, Excel, any timing or memory measurement. The written-package branches of the Python oracles (they need files the Rust laws write).

## Targets

- `cargo check -p`: `semio-font-libertinus-serif`, `semio-plugin-decl-natural-file-media`, `semio-plugin-decl-surface`, `semio-plugin-decl-app`, `semio-plugin`, `semio-s-artifact-stdio-zip-opc`, `semio-s-artifact-stdio-xlsx-base-model`, `-base-io`, `-base-print`, `-base-commands`, `-base`, `-strict`, `-transitional`, `semio-s-artifact-stdio-xlsx`
- `cargo test -p semio-plugin-decl-app --lib artifact_preview`
- `cargo test -p semio-s-artifact-stdio-xlsx --test base_io_laws --test sqlite_laws --test model_laws --test edit_rules_laws`
- `cargo test -p semio-s-artifact-stdio-xlsx-base-print --lib` (`preview`, `glyphs`); `-base --test editor_laws --test mounted_store`
- `SEMIO_XLSX_TYPES_OUT=<dir> cargo test ... base_io_laws`, then `.venv/bin/python -I <workbook-types oracle> <dir>`
- `SEMIO_XLSX_UNICODE_PDF=<file> cargo test ... --lib glyphs`, then `.venv/bin/python -I <unicode oracle> <file>`
- `cargo check -p`: the MCP gateway tools `semio-os-mcp-tools-gateway`, the run crates, the wgpu renderer (native), and the test targets that build a `MediaArtifactDescriptor` (cad, mp3, mp4, avi, wav, jpg, pdf, puzzle)
- `cargo test -p semio-plugin-decl-natural-file-media --lib representation`; `cargo test -p semio-os-mcp-tools-gateway --lib an_export_states`
- TypeScript: `🔎️artifact-preview`, `🧳️natural-representation`, the XLSX sqlite snapshot test
