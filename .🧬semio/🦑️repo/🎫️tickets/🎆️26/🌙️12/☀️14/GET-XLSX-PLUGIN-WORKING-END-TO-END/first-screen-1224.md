# 🖥️ The first screen of the XLSX editor (2026-12-24)

Edited in the stage `xlsx-work/features-large` and in the rebased tree `xlsx-rebased` (it was briefly renamed to `xlsx-next` while this work ran). Live sources are unchanged. Window model: `…/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL` (navigator, grid, Details and Source windows, one action bar per window). No second toolbar system was added.

Edit scripts (input files, kept): `first-screen-rust.py`, `first-screen-client.py`, `first-screen-quick.py`, `first-screen-rebased.py` (rebased tree only), `first-screen-laws.py`, `first-screen-fix.py`, `first-screen-testfix.py`.

## Owners and changes

| Issue | Owner | Change | Law |
|---|---|---|---|
| 1 "stdio · xlsx" | app definition (`.document([...])`) | the six editors and viewers declare a `native` terminology document: Spreadsheet / Tabelle (plus Strict/Streng, Transitional/Übergang). The builder accepts `native` without declaring it. The tab title is then "`<workbook>` — Spreadsheet" through the existing `useDocumentTitleV1`; the workbook name button already exists in the rebased navbar | `every_dialect_is_named_as_a_spreadsheet_in_english_and_german` |
| 2 Details and Source open | `📌️worksheet-pin/🪟️windows.rs::layout` | navigator 0.18, grid stack 0.82 with Details and Source as inactive tabs behind the grid. Window > Details/Source raises them. A phone shows one window at a time and keeps the same four in the same order | `source_apply_is_localized…`, `edit_layout_titles…` updated |
| 3 no vertical lines | cell-grid view; guest never read `showGridLines` | cells and headers carry a right border; `showGridLines="0"` removes column and row lines of the body | grid-view law; `🔲️gridlines.rs` against an openpyxl workbook |
| 4 11 columns, 50 rows | guest extent `grid_extent` was used + 50 rows / + 10 columns and the client clamped to it | the extent grows past what the host asks for (scroll windows and active cell), up to XFD1048576; the name box, Ctrl+Arrow and arrows reach past the shown end; "Row: 1–48 / 50 · Column: 1–11 / 11" is gone for spreadsheets | `reach_laws`, `tableGridReachV1` (bun), grid-view law |
| 5 no commands visible | the action bar (engagement) had only a status line until a cell was picked; its selects never showed folded | before a pick it shows and formats A1; the folded window's quick row carries the selects (number format, font, size, colours, borders; not on phones) and undo, redo, B/I/U, alignment, sort, filter first; short codes like "Bold (B)" as icon text; AutoSum and Merge sit in the grid's formula row | `the_toolbar_shows…` updated, AutoSum (bun), grid-view law, compact-code law |
| 6 cut labels | `📌️worksheet-pin` navigator | visible words Up, Down, Remove, New sheet + Add (de Hoch, Runter, Entfernen, Neues Blatt + Neu); accessible names stay complete | `the_visible_navigator_words_are_short…` |
| 7 sheet tabs at the bottom | window model: the navigator owns the worksheet pick | not added: a tab strip would be a second navigation inside the grid window. The navigator is made readable instead | |

## Consequences to know

- A whole row or column picked by its header covers the guest's sheet extent, not the grown grid; `whole_lines` now tests equality, so a drag past the extent is not taken for a whole column.
- At 25 million px of scroll height, Firefox (limit near 17.9 million) cannot scroll to the last rows; the name box and keys still select them. Not verified.
- The merge button of the formula row warns before dropping values, as the Sheet view tools do.

## Verification

| Check | Result |
|---|---|
| bun, `🗣️Interpreter/🧮️cell-grid` (includes the new reach and AutoSum laws) | 217 pass, 5 fail: the five `panel-focus.test.tsx` cases need a DOM, which plain bun does not give |
| openpyxl `🐍️gridlines.py` | ok |
| vitest, ui `Engagement` and `Window` (rebased) | 213 pass, 4 fail: `Window` "Dock accessible names" finds no Focus/Close button; that test mounts no engagement |
| vitest, renderer interpreter (rebased), last complete run | 250 pass, 34 fail. Most came from `treeLabelWords is not defined` in the rebased `🌳️Tree/🍃️item` (live's version was taken by the rebase, one call was left; repaired there). One was the new merge/AutoSum law, since corrected. The new gridline, XFD1048576 and window-range laws passed. At least two concern scene and mesh cases and were not examined |
| same suite after the two repairs | NOT RUN: no memory grant (12.5 GB held by other programs). Queued as `65-first-screen-interpreter.sh` |
| type check | The coordinator's `24-rebase-typecheck` found `GridSize` not imported and two casts in the grid-view law; both are corrected in stage and rebased tree (another worker edited those files at 20:58). Not re-run |
| Rust laws | NOT COMPILED. `63-first-screen-laws.sh` and `64-first-screen-typecheck.sh` were moved to `queue/later`. `rustfmt` parses the changed files |

The `content-hosts` error of that type check (`tableGridFormatPainter` not in the label type) and its duplicate identifiers in `📚️I18n` need a second run to tell whether anything remains.

## Only a browser run can show

The default layout and navigator widths at 1280 px, whether the quick row fits or scrolls, gridline contrast at 1x/2x light and dark, scrolling growth and jumps with a real guest, the tab title and workbook name, and the phone screen.
