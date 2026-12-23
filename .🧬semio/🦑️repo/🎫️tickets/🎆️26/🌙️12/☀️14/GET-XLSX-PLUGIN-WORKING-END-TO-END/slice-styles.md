# Slice 7: cell formatting

2026-12-22. Staged, not landed: `/private/tmp/claude-501/s/738254330466/scratchpad/styles-2` (`tree/`, `registration.md`, `grid-contract.md`). The stage sits in a session scratchpad, so land or copy it before a cleanup. **No Rust was compiled or run.** It does not compile until `registration.md` is applied on top of `Z/integration-2`.

`B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`

## Built

| Part | Behaviour | Where |
| --- | --- | --- |
| Style writes | New mutation `set-cell-formats` (tag 38): number format, font flags, name, size, colour, fill, borders, horizontal/vertical alignment, wrap, indent, clear, paint (copy), inherit. Equal entries of `numFmts`, `fonts`, `fills`, `borders`, `cellXfs` are reused, new ones appended, existing ones never change; a missing `styles.xml` is created. One mutation per gesture; its inverse carries the original nodes of worksheet and style sheet | `B/🧬️schema/🧬️mutations/🎨️set-cell-formats` |
| Large ranges | A range spanning all rows takes `<col style>`, one spanning all columns takes row styles; only existing cells and row/column crossings get entries. Limits: 100,000 cells per rectangle, 20,000 created cells, 10,000 rows | same |
| Commands | `format-cells`; shortcuts Ctrl/Cmd+B, I, U, 5 and Ctrl/Cmd+Shift+~, 1-6 (general, number, time, date, currency, percentage, scientific); more/fewer decimals, clear formats, custom number format, copy format to a range | `B/✏️editor/🎨️cell-format` |
| Toolbar | Window engagement bar: 16 buttons with pressed state and 6 selects (number format with the 12 categories, font, size, font colour, fill, borders), en/de labels, standard shell controls (keyboard and screen reader as they provide). Disabled with a status text on a protected sheet | same, main window |
| Protection | Refused when `sheetProtection` is on without `formatCells="0"`. Z/data-safety has no format check, so this is new here | same |
| Typed entry | `=TODAY()` / `=NOW()` (± days) on a General cell gets `mm-dd-yy` / `m/d/yy h:mm` in the same undo step | `with_entry_format` |
| Line formats | A newly typed or pasted cell takes the style of its row or column (before, it would have hidden it) | `with_inherited_formats` |
| Mask language | Sections, conditions, colours, literals, `\ ! _ *`, `0 # ?`, grouping and scaling commas, percent, scientific, fractions, dates, elapsed time, fractional seconds, text section, en/de. `calendar.rs` is deleted, its fixture stays | `B/🧬️schema/💡️inferences/🔢️number-format/mask.rs` |
| Display | Font, theme/indexed/tinted colours, fill, borders, alignment, wrap and mask colours in the grid style table of editor and viewer, visible cells only; row and column styles apply to empty cells | `B/✏️editor/🎨️cell-appearance`, `number-format/styles.rs`, `set-sheet-layout` (new `column_styles`, `row_styles`) |

## Mask expectations

Documented in `B/🧪️tests/🧫️fixtures/🎨️cell-formats/mask.json` (47 values, texts, invalid codes, decimal buttons). Decisions that are not verified against Excel:

- A negative number loses its minus sign in the positional negative section and in a condition that admits only negatives (`[<0]`, `[<=-1]`); otherwise it keeps it.
- No matching condition, a date outside the calendar or an invalid code shows the plain number (Excel shows `####` for the first two).
- `*x` writes `x` once; `_x` writes one space.
- Built-in ids keep their previous rendering (`mm-dd-yy` in both languages).

## Differs from the request or from Excel

- Copy format is a palette command with a target range (`C1:D4`, `C:D`, `3:5`), not a painter button; a single target cell expands to the source size.
- The toolbar state and the decimal buttons use the top-left cell of the first pick, not the active cell.
- A pick reaching over every row or column the grid shows counts as whole columns or rows.
- On whole columns no bottom border is written (it would sit in row 1,048,576). "No border" does not clear the shared edge of neighbouring cells.
- Rows hidden by a filter are formatted too. Copying a format does not copy merges or column widths.
- The `TEXT` worksheet function still uses the old, smaller mask reader.
- Indent is stored but not drawn; see `grid-contract.md` for this and the other contract gaps.
- The non-data-window grid path (native shell) shows no cell styles.

## Files shared with other stages

Start points and merge notes (all other files are new):

| File under `B` | Started from | Change |
| --- | --- | --- |
| `number-format/🦀️.rs`, `display.rs`, `cell-value.rs` | integration | mounts, custom codes to the mask, text section |
| `✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs` | grid-3 | appearance, `sheet_extent`, toolbar fallback in `engagements` |
| `👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/🦀️.rs` | grid-3 | appearance |
| `🧬️mutations/📐️set-sheet-layout/🦀️.rs` | grid-2 | two style fields, `inherited_style`, helpers `pub(super)` |

`integration-2` was not used as a base: re-apply these edits where it changed the same files. `work.rs` and the registration anchors follow its `XlsxHostContext` and `xlsx_native_work`.

## Checked

- `rustfmt` parses every staged `.rs` (syntax only; types, borrows and lints were checked by reading).
- `🎨️cell-formats.py`: openpyxl reads the expected `styles.xml` and worksheet and finds the intended properties. The Rust law asserts that the changes produce exactly these two trees; that half has not run.
- `🎭️number-mask.py`: 18 mask cases (decimal, datetime, fractions, scientific, date classification) and 17 colours agree. The other mask cases have no independent oracle (no `ssf`, `numfmt` or LibreOffice here).

## Unverified

- Everything in Rust, including the hand-derived golden trees.
- That shortcuts reach `FormatWork` with the live grid selection, that the engagement bar re-renders after a format change, and that no shell chord takes Ctrl/Cmd+B, I, U.
- That `xlsx_recalculation_after` keeps a `set-cell-formats` step inside an entry plan.
- Item counts of a change that creates thousands of cells against the store limits.
- Speed: every format command clones the workbook once to drop no-op changes; the toolbar parses the style sheet on each selection change.
- No browser run; the toolbar with 16 buttons and 6 selects has not been looked at.

## Cargo targets

Manifest `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml`, after registration.

| Package | Target |
| --- | --- |
| `semio-s-artifact-stdio-xlsx-base-mutations` | `--lib set_cell_formats`, `--lib set_sheet_layout` |
| `semio-s-artifact-stdio-xlsx-base` | `--lib cell_format`, `--lib cell_appearance`, `--lib` (main windows, viewer), `--test editor_laws`, `--test mutation_laws` |
| `semio-s-artifact-stdio-xlsx-base-number-format` | `cargo check` |
| `semio-s-artifact-stdio-xlsx-strict`, `-transitional` | `cargo check` |

Also `bun test` on `number-format/🧪️tests/cases.test.ts` (calendar fixture, unchanged) and both Python oracles with `.venv/bin/python -I`.
