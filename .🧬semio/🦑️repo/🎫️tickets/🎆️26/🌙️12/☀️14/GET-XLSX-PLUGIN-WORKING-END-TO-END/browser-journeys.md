# XLSX browser journeys (2026-12-22)

Selectors, labels, shortcuts and commands come from `Z/integration-5/tree`. **No journey has run in a browser**; the pane must serve a
build of those sources (integration-5 landed, Office component rebuilt).

## Run

From the repo root, with the XLSX pane served:

```
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END"
repo tools exec --light bun -- "$T/xlsx-user-journeys.ts"                       # all journeys, en and de
repo tools exec --light bun -- "$T/xlsx-user-journeys.ts" --only=fill           # one, both languages
repo tools exec --light bun -- "$T/xlsx-user-journeys.ts" de --only=fill,find   # some, one language
repo tools exec --light bun -- "$T/xlsx-user-journeys.ts" --failed              # those that failed last time
repo tools exec --light bun -- "$T/xlsx-user-journeys.ts" --list
```

- Default URL `http://127.0.0.1:6272/` (`--url=…` or `XLSX_PANE_URL`). The runner starts no server, only its own browsers.
- Environment: `XLSX_ORACLE_PYTHON` (default `.venv` Python with openpyxl), `XLSX_JOURNEY_TIMEOUT_MS` (default 20 min per journey).
- Exit code 0 only if every step passed. Output in `🗑️generated/user-journeys`: screenshots, saved files, `results.json`. The directory is
  replaced on each run, so `--failed` means the failures of the latest run.
- Browser-free tests: `XLSX_SOURCE_ROOT=<stage>/tree repo tools exec --light bun -- test "$PWD/$T/xlsx-user-journeys.test.ts"`. Without
  `XLSX_SOURCE_ROOT` the four source laws are skipped until the sources are landed.

## Journeys, most basic first

Each runs in a fresh browser with its own workbook, in English and German. "file" means the download is checked with openpyxl.

| Name | Asserts |
|---|---|
| `roundtrip` | type, save, reopen in a new browser, same cells and source, save again (file) |
| `localized` | typed and pasted decimals and booleans per language, copy gives the displayed text (file) |
| `selection` | arrows, Shift, command arrows, Home, End, columns, rows, all, Shift-click, Delete over a range |
| `formula-bar` | name box address, range, far cell, unknown reference; source in the bar, entry and Escape there (file) |
| `formula-entry` | `=SUMME(1;2)`, decimals, a range; a broken formula is refused and not stored (file) |
| `history` | undo and redo one by one |
| `bulk` | large paste, undo/redo; cut leaves the cells, paste moves them, one undo (file) |
| `structure` | insert and delete rows and columns, formulas follow (file) |
| `layout` | column width, hide and unhide, freeze, merge with and without warning (file) |
| `formats` | number, date and time formats, plain source, copy of the displayed text (file) |
| `styles` | bold, italic, fill, border, number formats by toolbar and shortcut (file) |
| `fill` | number series by fill handle keys, Ctrl/Cmd+D, weekday names, one undo (file) |
| `find` | Ctrl/Cmd+F count, Ctrl+H replace all, one undo (file) |
| `sort-filter` | descending sort, AutoFilter, SUBTOTAL over shown rows, clear (file) |
| `tables` | create, calculated column, structured reference from outside (file) |
| `notes` | Shift+F2 note, Ctrl/Cmd+K link (file) |
| `rules` | conditional format, list validation with drop-down and refusal (file) |
| `protection` | unlocked cell edits; locked cell, row insert and bold refused (file) |
| `today` | `=TODAY()` / `=HEUTE()`, date format (file) |
| `csv` | export (checked with Python `csv`), import with preview into a new sheet (file) |
| `viewer` | same displayed texts, nothing editable |
| `arrays` | array tool, dynamic spill, undo/redo (file) |
| `chain` | 4096-link forward chain (file) |
| `window-model` | the eight-step journey of two grids, pins, navigator, Source, save (file) |
| `large` | 5000 × 8: open, wheel scroll, jump, type, paste (file) |
| `screen` | 5000 × 30 at 3200 × 1900: at least 60 × 30 cells on screen, scroll through all rows with no blank cell, typing during the scroll, edit, screen paste, sort (file) |

Measurements in `results.json` (no limits): open, first render, viewer first render, scroll step, edit, paste, move, sort, save,
chain recalculation, jump, longest frame gap. In `screen` the step detail also counts scroll steps that were blank before they settled.

## Files

`xlsx-user-journeys.ts` (journeys), `xlsx-user-grid.ts` (grid gestures), `xlsx-user-workbook.ts` (workbooks, pure rules),
`xlsx-user-journeys.json` (data, texts, labels, shortcuts), `xlsx-window-model-oracle.py` (openpyxl and csv oracle).

## Likeliest first-run failures of the scripts

- `notes`: by source reading Shift+F2 never reaches the app, because a selected cell's input keeps keys without Ctrl/Cmd and the grid
  treats F2 as "edit". The shortcut step is expected to fail (a product defect); the journey goes on through the command.
- `screen`: typing during a scroll unmounts the edited row; nothing in the source proves the draft survives.
- Commands with arguments from the command panel (form, then execute button), and whether they reach the focused grid window.
- Formatting toolbar: folding, option buttons by label, selects by `xlsx-format/{window}/{key}`.
- Import and export dialogs (`ui.dialog.submit`, the `preview` field) and the two file pickers of an import.
- Array line name and search toggle (never run), headless clipboard and native `paste`.
- Stored spelling checked for table formulas is only "contains" the column and table names.

## Not covered

Strict and Base dialects, touch, screen readers, pointer drag (fill handle, resize, range), rule types beyond one of each, progress and
cancellation display, several users, files written by Excel or LibreOffice.
