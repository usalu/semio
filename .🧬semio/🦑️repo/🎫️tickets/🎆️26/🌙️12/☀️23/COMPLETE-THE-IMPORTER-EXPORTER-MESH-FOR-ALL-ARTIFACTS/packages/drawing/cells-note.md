# note: import/export cells (stopped by coordinator, save usage)

## State

- Written: Cargo manifests only. `N/Cargo.toml` gained workspace deps and the v1 package gained `drawing-export`, `drawing-pdf-export`, `drawing-import`, `drawing-pdf-import`, `md`, `html-snapshot`, `docx-base`, `docx-base-model` plus dev-deps `comrak`, `dxf`, `html5ever`, `lopdf`, `markup5ever_rcdom`, `png`, `quick-xml`, `zip`. Every new dependency path was checked to exist; the TOML was not parsed (no parser on this machine); no code uses the new deps yet. `main` was told "manifests ready"; `N/Cargo.lock` must be refreshed before any `--locked` build.
- Untested: nothing has been compiled or run. No cargo test or io-mesh check has completed.
- Not started: every leaf, the kinds constants, the mapping modules, the mounts and the editor commands. No `.rs` file was changed by this writer (note has earlier uncommitted edits by others; merge, do not revert).

## Cells

| cell | state | today (observed in code) |
| --- | --- | --- |
| import svg | gap | stub: keeps 512 characters of raw XML |
| export svg | gap | one text node per block, table/math/group drawn as grey outline; no EN/DE choice in editor |
| import dxf | gap | LINE entities only |
| export dxf | gap | ink only, ignores block x/y |
| import dwg | gap | line, polyline, text only; rest dropped without diagnostic |
| export dwg | gap | via svg to polylines; text lost |
| import pdf | gap | first page text only |
| export pdf | gap | one page of concatenated text |
| import png | gap | image block leaf exists; not reachable from the editor |
| export png | gap | blank white image |
| import json | gap | exact leaf exists; not reachable from the editor |
| export json | gap | exact leaf exists; only native save download |
| import md | gap | no leaf |
| export md | gap | no leaf |
| import docx | gap | no leaf |
| export docx | gap | no leaf |
| import html | gap | no leaf |
| export html | gap | no leaf |

No cell is n/a.

## Remaining, in order

Root below: `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note` (N), S = `N/🏅️standards/🔖️1/🪆️subsets/✳️any`.

1. `repo claim add "✏️s/🔌️plugins/🗒️note/" --agent=note-io` (expires after 2 h).
2. `NOTE_IMPORT_STDIO_KINDS` / `NOTE_EXPORT_STDIO_KINDS` (docx dwg dxf html json md pdf png svg, "stdio.x") in the schema crate `S/🧬️schema/🦀️.rs`; `import_stdio_kinds()`/`export_stdio_kinds()` in `S/🚪️io/🦀️.rs`, `ArtifactKindSpec` in `N/🏅️standards/🔖️1/🦀️.rs` and the editor choices read them. Add each kind only together with its mounted leaf. Today both lists hold dwg dxf json pdf png svg, all with mounted leaves; md docx html are not declared.
3. Tests first: language-neutral fixture, round trip per format, third-party oracle (lopdf already a dev dependency in `N/🔮️oracles`).
4. `S/🚪️io/🖊️drawing/🦀️.rs`: note <-> SemioDrawingSnapshot (svg, dxf, dwg, pdf, png). Text per paragraph with size metadata, table grid plus cell text, math as tex text, images, ink with colour/width/round caps at block x/y and rotation. Import walks the DrawNode tree composing transforms (`geometry::{matrix_of,compose_affine,transform,flatten}`), paths to ink, text to text blocks, images to image blocks plus asset. Loss notices: `semio_framework_diagnostic::notice::Notice::new(code, params, en, de)`.
   - framework types: `DrawingSourceTextSize::{unitless,as_unitless}`, `DrawingSourceTextMetadata {family,size,transform}` (re-exported by the drawing schema), `Notice::new(code, params, en, de)`, `Diagnostic { code, severity, span, message, expected, scope }`.
   - stdio entry points: `drawing-export::encode_drawing_reporting(snapshot, SemioDrawingFormat::{Svg,Dxf,Dwg,Png})`, `drawing-pdf-export::encode_drawing_pdf_reporting(snapshot, "1.4")`, `drawing-import::decode_drawing(bytes, format)`, `drawing-pdf-import::decode_drawing_pdf(bytes)`.
5. md and docx leaves: note blocks in reading order (y, then x) <-> `MdSnapshot` (`parse_markdown_blocks`/`render_markdown_blocks`) and `DocxDocument` (`build_minimal_docx`, `encode_docx`, `decode_docx`, `project_document`). html leaf: note <-> `HtmlSnapshot` (`parse_html_document`/`write_html_document`), inline svg for ink, data-URI images.
6. `S/🚪️io/🔀️exchange/🦀️.rs`: `export_file(snapshot, format)` and `import_file(name, bytes)` dispatching to the leaves.
7. Mount all note leaves in `N/🏅️standards/🔖️1/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` (today spread over the mutations, diff, insert-table-row and mut-family-4 mirrors); update re-exports there and in `N/🦀️.rs`; add Cargo dependencies (workspace `N/Cargo.toml` and the v1 package).
8. Editor: append (never reorder) `exportDocument {format}`, `importDocumentRequest` (`Effect::RequestFileOpen`, read_as dataUrl), `importDocument {name,payload}` with file drop, EN and DE labels, notices via `Effect::Notify`. Second retained factory with a larger raw-byte bound for import, as in lowpoly (`▶️play-app/🦀️.rs` 201-212).
9. `repo capacity run --memory=1500 --language=en -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-note-note-v1 --lib`, then `repo test-file -- "✏️s/🔌️plugins/🧪️tests/🔀️io-mesh/🟦️.ts"`. The fixture row for note already lists all nine kinds in both directions.

## Stdio gaps (not ours to change)

pdf import yields text only (no vector paths); document hub docx has no image bytes, links or sizes; document hub md flattens tables; semio document hub has no html bridge.

## Design notes for md, docx, html (not written)

- Headings are text blocks by font size (32/24/20/18/16/14 for levels 1-6, bold); lists are paragraphs prefixed `- ` or `1. ` inside one text block, turned back into real lists on export.
- md: tables as `HtmlBlock`, math as a `tex` code block, images as data URIs, ink as an SVG data-URI image (read back through svg import). Underline is lost (notice).
- docx: `DocxRun` holds text, bold, italic, underline; `DocxBlock` holds only paragraphs and tables, so images and ink are notices; links are notices; math is a paragraph styled `Math`.
- html: full runs (b, i, u, a), headings, lists, tables, `<img src=data:>`, inline svg for ink.
- Third-party checks: comrak (md), quick-xml plus zip (docx), html5ever (html), quick-xml (svg), lopdf (pdf), png, dxf.
- Every leaf mount for note moves into the v1 mirror; the import/export blocks in the mutations, diff, insert-table-row and semio-protocol-conformance mirrors then go away, and `N/🦀️.rs` lines 127-147 re-export from v1.
