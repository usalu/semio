# Integration 7: integration-6 plus sheet operations and print, grid fixes, typing speed, live tree, 2026-12-22

Stage `Z/integration-7` (`tree/`, `base/`, `stage.json`), 449 files (290 new, 157 differ from live). Not landed; no other stage or live
source was written. **No Cargo, no compile, no `tsc`, no browser.** `B` = XLSX base subset, `E` = `B/✏️editor`.

## 1. Merge of sheets-print

Its files copied, `registration.md` applied to the base, Strict and Transitional editors. Binary tags 53, 54; command opcode 20
(`Sheet`). `worksheet-pin` was unchanged from its base. The registration's deflate dependency is a path dependency, so `X/Cargo.toml`
is unchanged. The pypdf oracle has no entry of its own in `B/🔮️oracles/🔣️.json` (kinds added only).

## 2. Dependencies

- `pdf-conformance-support`, `pdf-tables`, `deflate`, `framework-hash`, `xml`, `zip` resolve from the XLSX workspace. No third-party
  package is added, so `--locked --offline` holds once the rows exist. No cycle: nothing in the PDF closure reaches an XLSX crate.
  PDF crates inherit from their own workspace (`package.workspace`), which cargo reads for path dependencies.
- Cost: 42 new path packages (the whole PDF 1.4/1.7 model, mutations and conformance stack) for a page writer, two tables and SHA-512.
- **XLSX lock:** reconciled copy is already in the stage (585 rows, 42 packages, additions only).

### Rows other workspaces need (not written)

Computed with `integration-7-locks.py` (this folder; `repair-locks.py` on overlaid copies, without git). Reconciled copies:
`Z/integration-7-<lock path>.after`. Rerun before applying: live moves.

| Lock | Rows for this stage | Also stale from earlier stages or the live tree |
|---|---|---|
| `✏️s/Cargo.lock` | 6: `xlsx-base` → `semio-framework-hash`, `…deflate`, `…pdf-conformance-support`, `…pdf-tables`; `worksheet-pin` → `…xml`, `…zip` | number-format, worksheet-cells, pixels, raster, remodel |
| `demonstrator/…/playground`, `demonstrator/🏭️bridge`, `vcs` | the XLSX set: the same 6 rows, 42 packages, 585 rows | number-format, worksheet-cells and others |
| `forms` | same 6 rows, 33 packages, 555 rows | as above |
| `architect` program and bridge | same 6 rows, 41 packages, 585 rows | as above |
| `🌎️hub/Cargo.lock` | PDF already present: `xlsx-base` → `semio-framework-hash`, `…deflate`, `…pdf-conformance-support`, `…pdf-tables`; `worksheet-pin` → `…xml`, `…zip` | `xlsx-base` → `…csv-snapshot`; `xlsx-base-mutations` → `…number-format`, `…worksheet-cells` (package missing) |

The hub could not be reconciled by the script: a BIM mutation manifest it names does not exist
(`🏙️bim/…/🎪️set-roof-type-of/📦️packages/🦀️rust/Cargo.toml`). Its rows were read from the lock by hand.

## 3. Connected

| Topic | Now |
|---|---|
| Duplicate | Copies drawings, charts, pictures, rules, notes, links, tables, local names (parts below the sheet). Now recalculates: the copy's structured references were cached before its tables existed. |
| Hidden sheets | Grid, viewers, navigator, clipboard, toolbar, find (workbook scope), line edits, CSV export, rules, data and drawing jobs never settle on one (`worksheet_pin::shown_sheet`). A stale selection of a just hidden sheet acted on it before. PDF of the workbook takes visible sheets only. |
| Print looks | Uses the grid's `Appearance` (with table bands and number colours), `styled` overlay and `Highlights`; vacant cells take row and column formats. |
| Pictures | From `drawings::objects`: PNG (all depths, Adam7), GIF (first frame, new), JPEG; SVG through its raster fallback. |
| Charts | Printed as drawings: `E/🖨️print/chart.rs` ports the grid's geometry over the same `chart_model`; law against the `🗽️figures` fixture. Shapes and other chart types stay labelled frames, said in the export dialog. |
| Password | New `ArgPresentation::Password`: React input `type=password`, wgpu dialog shows dots. Rust enum, generated TS, projection string. |

## 4. Additions

| Addition | Result |
|---|---|
| Grid fixes | Nothing to merge: the seven files that differ from the backup were already identical in integration-7. |
| Typing speed | Merged, no textual conflict. **It did not compile:** it removed `xlsx_prepare_edited_worksheet`, still used by fill (2), annotate (1) and clipboard (2). Restored beside `xlsx_read_edited_cell`; both share `xlsx_edited_relationship`. |
| Live tree | `rebase-stage.py --write`; four conflicts, not three (`✍️input-views` too: live's colour swatches plus our completion label). Preview now lists only the five expected `NOBASE`. |

Rebase decisions: one map `YIELDING_SHELL_CONTROLS` (`bound`: back, forward; `owned`: find) replaces both constants; one table
`PHYSICAL_PUNCTUATION_CODES` serves Shift brackets and macOS Option. The window-scope fixture had merged into **two `yielding` keys
without a conflict**; now one, plus `owned`. The window-scope test is CRLF again, as live.

## Checks

rustfmt parses every staged `.rs`; every staged `.ts`/`.tsx` transpiles; staged JSON parses without duplicate keys. `figures` and
`rules` tests 73 pass; grid DOM laws 56 of 57 (the failure is the harness stubbing the missing swatches module); resolved
window-scope and chord functions agree with the fixture (scratch test). GIF decoder logic checked in a Python transcription against
Pillow. The window-scope law itself and all Rust laws are unrun.

## Live tree breakage seen

`🗣️Interpreter/✍️input-views/🟦️.tsx` imports `../🎨️swatches/🟦️.tsx`, which does not exist in the live tree (2026-12-22 17:36).

## Remaining doubts

| Where | Doubt |
|---|---|
| `E/🖨️print/layout.rs:289`, `E/🗂️sheets/job.rs:455-470` | Planning (cells, pictures, charts, rules) is one uncancellable step, repeated on every preview render and page turn. |
| `E/🖨️print/layout.rs:347` | Rule highlights are evaluated once per printed area. |
| `E/🖨️print/layout.rs:697` | Area charts paint opaque (no transparency in the writer use), so a later series covers an earlier one; chart text is Helvetica 11 px. |
| `E/🖨️print/view.rs:84` | Chart paths make the preview SVG address much larger; the UI bound is unmeasured. |
| `E/🖨️print/pictures.rs:153,262` | PNG and GIF decoders are new and uncompiled; laws `pictures_decode_to_the_pixels_pillow_reads`. |
| `E/🗂️sheets/surface.rs:140-152` | The password travels in the command; whether a command journal keeps command arguments was not traced. |
| `E/🗂️sheets/duplicate.rs` | Uncompiled; `xr:uid` values are copied; recalculation follow-ups make the undo chain longer (InsertSheet, AddSheetParts, names, cells) and its exactness is unrun. |
| `E/🗂️sheets/password.rs`, `E/🖨️print/{pdf,fonts}.rs` | PDF crate paths checked by name against the carve mirrors; `PdfWriter` use by signature. |
| `B/🧬️schema/💡️inferences/📘️workbook/🎯️cell-read/🦀️.rs` | Typing-speed's reader: names exist, types unverified. |
| `B/🧬️schema/🧬️mutations/🖼️drawings/🦀️.rs:517` | `plan` reviewed: no defect found; exact undo after deleting a middle object still needs its law run. |
| `🧬️schema/📽️projection/🧾️rows-a-h` | `ArgPresentation` text changed without raising its `SchemaMetadata` version. |
| Live merges | The auto-merged framework Rust (`🔌️plugin`, editor trait, framework root) was parsed, not reviewed. |

## Targets

Those of integration-6.md, slice-sheets-print.md and slice-typing-speed.md, plus `bun test` of `🧪️tests/⌨️window-scope` through the
renderer's vitest and `.venv/bin/python -I E/🖨️print/🧪️tests/🐍️pictures.py`.
