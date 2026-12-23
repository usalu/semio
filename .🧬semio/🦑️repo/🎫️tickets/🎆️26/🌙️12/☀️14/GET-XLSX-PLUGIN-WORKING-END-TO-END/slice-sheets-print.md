# Slice: sheet operations and print, 2026-12-22

Stage `Z/sheets-print` (`tree/`, `base/`, `registration.md`, `files.txt`, `stage.json`), built against integration-5 then live.
`B` = XLSX base subset, `E` = `B/✏️editor`. **No Rust compiled or run, no tests of the laws, no `tsc`, no browser, Excel not tried.**
The stage does not compile without `registration.md`.

## Built

| Gesture | Behaviour |
| --- | --- |
| Duplicate sheet | `name (2)` next to the source: cells, styles, sizes, merges, rules, links, notes, drawings, charts, VML (new shape ids), threaded comments (new ids), tables (new names `Prices_2`, new ids), local names; references to itself point to the copy. Binary parts (pictures) are shared. Pivot tables are dropped. `InsertSheet` + `add-sheet-parts` + `set-document-settings`, one `Emit` |
| Hide, unhide | Hidden sheets leave the navigator and the grid falls back to a visible one; very hidden is kept and not offered; the last visible sheet is refused; active tab moves |
| Tab colour | `sheetPr/tabColor`; shown in the navigator as `● #RRGGBB` |
| Protect / unprotect | Sheet (nine allow switches) and workbook structure; SHA-512, 100,000 spins, salt per gesture, written and checked in steps with progress and cancel; SHA-256 and the legacy 16 bit hash are checked too. Other algorithms are refused |
| Named ranges | Dialog with overview, name, scope (empty = workbook, else sheet name), reference, comment; Load, Save, Delete; name and reference validation; recalculates |
| Page setup | One dialog: paper, orientation, percent or fit, margins (cm), order, first page, gridlines, headings, centring, print area, repeated rows/columns, breaks, odd header/footer in three sections (even/first are kept, not edited) |
| Print commands | Set/clear print area, insert/remove/reset page breaks |
| Preview | Panel above the grid: page as SVG picture, page/row/column/scale text, previous, next, setup, export, close; Escape closes; `Ctrl/Cmd+P`. Named ranges `Ctrl+F3` |
| PDF | Active sheet, selection or visible sheets; `PdfWriter` of the PDF artifact; Helvetica with WinAnsi (German, euro); title, language; 4 pages per step with progress and cancel; same input gives the same bytes; 5,000 page limit |

Printed: number formats, fonts, fills, borders, alignment, wrap, spill into empty neighbours, `###`, merges, conditional formats
(fills, fonts, borders, data bars, icons as squares), JPEG and PNG pictures, header/footer field codes, breaks, titles, fit.

Code: `B/🧬️schema/🧬️mutations/{🗂️set-document-settings,🧩️add-sheet-parts}`, `E/🗂️sheets` (settings, duplicate, password, surface,
job), `E/🖨️print` (setup, layout, fields, fonts, pictures, pdf, svg, view), `E/🎮️commands/sheet-actions.rs`, `B/📌️worksheet-pin`.

## Reused

`PdfWriter`, `sha512` (PDF encryption) and the Helvetica metrics of the PDF artifact; the deflate artifact's inflate. The print
product is LaTeX and TypeScript only, nothing of it runs in the guest.

## Limits

- Charts and shapes print as a labelled dashed frame: the only chart renderer is the TypeScript one of `Z/drawings`.
- Characters outside Windows-1252 print as `?`; no embedded fonts. Rich text runs print with the cell's one font.
- Preview pictures are grey boxes; the preview plans the whole sheet on each render and page step (large sheets: unmeasured).
- Planning an export (reading cells, pagination) is one step; only page writing is chunked.
- `&Z` (path), `&G` (header picture) print nothing; `&F` prints the document title; `&D`/`&T` come from the host clock.
- Password fields are plain text inputs (the dialog contract has no password presentation). The password is in the command on its way
  to the job (redacted in `Debug`, never in a mutation or the file).
- Hidden sheets: clipboard commands still use `displayed_index`.
- Sheet rename/remove behaviour is unchanged; `docProps/app.xml` titles are not updated on duplicate.

## Shared with other stages

- Changed existing files: `B/📌️worksheet-pin/🦀️.rs`, `🪟️windows.rs` (`stage-full` does not hold them).
- `registration.md` touches what drawings touches: mutation enum, command enum and codec (tag 20), editor root, grid window and the four
  job literals. Binary tags 53 and 54.

## Checked

- openpyxl oracle (`E/🗂️sheets/🧪️tests/🐍️oracle.py`) writes the fixture and agrees with itself on a second run; my legacy hash formula
  equals openpyxl's `hash_password` on seven inputs; pypdf reads WinAnsi Helvetica `Grüße € – „x“` back (hand-written PDF, not ours).
- `rustfmt` parses the staged Rust; staged JSON parses.

## Unverified

All types, borrows and signatures (by reading only). Most doubtful: cross-workspace dependencies on the PDF crates and their compile
cost; `PdfObject` stream construction; `add-sheet-parts` owner and override indices; the inverse diff pattern on workbook children;
duplicate undo exactness; `image_with_source` with an SVG data address in a panel; `ArtifactCommandWork` needing `Send` for
`Document`; every law; the number text `2,50 €` expected by the page law; Excel opening duplicated, protected or page-set files.

## Targets

- `cargo check -p` of `semio-s-artifact-stdio-xlsx-base-mutations`, `-base-commands`, `-worksheet-pin`, `-base`, `-strict`, `-transitional`
- `cargo test -p semio-s-artifact-stdio-xlsx-base --lib sheets::tests`, `--lib print::tests`; `--test editor_laws`, `--test mutation_laws`
- `SEMIO_XLSX_PDF=<file> cargo test … --lib print::tests`, then `.venv/bin/python -I E/🖨️print/🧪️tests/🐍️oracle.py <file>`
- `.venv/bin/python -I E/🗂️sheets/🧪️tests/🐍️oracle.py` (with an `.xlsx` holding a duplicated `Data` as argument to check it)
