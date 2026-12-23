# Slices 16 and 17: data validation and conditional formatting, 2026-12-22

Stage `Z/rules` (`tree/`, `base/` = start copies of modified files, `registration.md`). **No Rust compiled or run, no TypeScript typecheck, no DOM
test, no browser, Excel not tried.** `B` = XLSX base subset. `repo land checkout` was not used, so there is no `stage.json`; `base/` is the merge base.

## Built

| Part | Behaviour | Where |
| --- | --- | --- |
| Display | `cellIs`, formula, text, date occurring, blanks, errors, duplicate/unique, top/bottom (count, percent), above/below average (std dev), 2/3-colour scales, data bars, icon sets; priority, `stopIfTrue`, dxf merged over the cell style; editor and viewer (once wired, §6/§7) | `B/✏️editor/🚦️rules/highlights.rs`, `decorate.rs` |
| Once per change | Range statistics and formula results are built once and kept per document revision, sheet, language, day and preview (4 entries) | `Highlights::cached` |
| Commands | Panel: add, edit, move up/down, delete, clear range; presets for highlights, scales, bars, icons; live preview of the draft in the grid | `rules/{view,job,model}.rs` |
| Kept rules | x14 `extLst` rules stay untouched and are listed with range and type as not shown; unknown rule types can be moved and deleted | `rules/view.rs` |
| Validation | Create, edit, remove: list, whole, decimal, date, time, text length, custom; input and error message; style; ignore blank; drop-down flag | same panel |
| Drop-down | Literal, range and defined-name lists; button and listbox (Alt+Down, arrows, Home/End, typing, Enter, Escape, touch targets, `listbox` roles); input message beside the cell | `🧮️cell-grid/🔽️choices` |
| Circle invalid | Command `rules-circle`: ring around invalid cells and a list with go-to (first 40 buttons, 1,000 found) | `cell_rules::invalid_cells` |
| Warning, information | **The shell has a confirmation route** (`Effect::OpenDialog` with seed arguments). The entry is not stored; the dialog's submit dispatches `store-invalid-entry`; cancel stores nothing. The file's error text arrives as a notice next to the dialog, because dialog bodies are static manifest labels. Information asks too, as Excel's OK/Cancel | `cell_rules::check_entry` |
| Following cells | Insert/delete: already done by `line_edit` (read, not changed). Sort: rules stay in place (as Excel; see [community reports](https://learn.microsoft.com/en-us/answers/questions/5268018/how-can-i-sort-data-and-still-keep-my-conditional), no official page found). Copy/paste, tiled paste, cut/move, fill: new | `MU/🚦️sheet-rules`, clipboard, fill |

## Contract changes (domain neutral)

- `TableCellStyle` gains `bar: TableBar{length,color,gradient}`, `icon: TableIcon{glyph,color,label}`, `ring`. Wire keys `bar`, `icon`, `ring`.
- `TableDataSource::prompt(row, column) -> TableCellPrompt{choices,title,message}` (default empty); head keys `choices` (at most 256) and `hint`.
- The drop-down commits through the editor control's own `commit` binding, so validation, revision check and undo are those of typing.
- Label `ui.host.tableGridChoices` (en, de).
- Mutation `set-sheet-rules` (tag 40): whole rule lists of one worksheet plus dxfs to intern; inverse is the package diff, admitted only if redo matches.
- `XlsxRuleEvaluator` (calculation crate); validation no longer recalculates a probe copy of the workbook.
- List entries are now compared exactly (before: a range list matched ignoring case).

## Files shared with other stages

| Stage | Files (mine are its copies plus my changes) |
| --- | --- |
| fill-notes | clipboard `🦀️.rs`, `🖌️fill/{🦀️,job}.rs`, `🪟️grid-window`, `🔎️find/job.rs`, `🗃️data/job.rs`, `📌️annotate/job.rs`, table kit `🦀️.rs`, grid view TSX, both i18n files |
| integration-2 | data-grid kit, data-window TS and test, `🛡️cell-rules` (+ tests, fixture) |
| styles-2 | `number-format/{🦀️,styles}.rs`, `🎨️cell-appearance` |

Not staged: editor root, command and mutation enums, both main windows (lines in `registration.md`).

## Checked

- `rule` oracle (`ED/🚦️rules/🧪️tests/🐍️oracle.py`): 22 cases from a Python model of the documented behaviour; openpyxl writes and reads each rule family.
- Transfer oracle (`MU/🚦️sheet-rules/🧪️tests/🐍️oracle.py`): 5 cases, per-cell model with openpyxl's formula translator. The Rust law compares against it; not run.
- `data-window.test.ts`: 7 pass on an overlay copy. Staged TS/TSX transpile; `rustfmt` parses the staged Rust; JSON parses.

## Unverified

- All Rust, types and borrows checked by reading only. Most doubtful: `rules/*`, the new `OpenDialog` path from the native reducer, and whether the
  dialog passes seed arguments to the command unchanged.
- Drop-down, hint, icons and bars in a browser, on touch and with a screen reader; hint and list may be clipped at the grid edge.
- Excel behaviour taken from knowledge: rule anchor is the bounding box's top-left cell; population standard deviation for `stdDev`; bars 10 to 90 %.
- openpyxl has not read a file written by this editor (needs a build).

## Limits

- Data bars are the 2007 form: one direction from the minimum, no negative axis (x14). dxf number formats apply to numbers only; dxf border styles
  other than thin and dotted draw dashed. Icons are Unicode glyphs.
- Formula rules are evaluated up to 100 rows and 20 columns past the used range, at most 200,000 cells. No progress or cancel for that step.
- A partly moved (cut) rule follows like a copy. A formula shifted above row 1 or left of column A does not wrap round as in Excel.
- Paste from plain text, and from a copy whose source changed meanwhile, carries no rules. Rules do not cross workbooks.
- x14 rules do not follow copy, cut or fill. Copy-format does not copy rules.
- The panel lists 8 rules of the selection; select fewer cells for the rest. Undoing a confirmed entry is one step.
- wgpu has no cell grid, so none of this shows there.

## Targets

- `cargo test -p semio-s-artifact-stdio-xlsx-base` (`--lib`: `rules::tests`, `cell_rules::tests`, `cell_appearance`, `fill::tests`; `--test editor_laws --test mutation_laws`)
- `cargo test -p semio-s-artifact-stdio-xlsx-base-mutations --lib sheet_rules`
- `cargo check` of `-xlsx-base-calculation`, `-commands`, `-number-format`, `-strict`, `-transitional`
- `cargo test -p semio-plugin-window-kits -p semio-plugin-window-kits-rich` (`data_grid_laws`)
- `bun test …/🧮️cell-grid/🗜️data-window/data-window.test.ts`; `@semio-tech/framework-renderer-react:test` and typecheck of it and `@semio-tech/ui-react`
- Python: the two oracles above and `…/📕️xlsx/🔮️oracles/🔭️third-party-generators/🛡️cell-rules.py`
