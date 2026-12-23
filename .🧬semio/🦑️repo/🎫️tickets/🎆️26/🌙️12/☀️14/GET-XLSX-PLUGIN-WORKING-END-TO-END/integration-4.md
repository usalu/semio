# Integration 4: integration-3 plus fill, notes, links, structured references and typed entry, 2026-12-22

Stage `Z/integration-4` (`tree/`, `base/`, `stage.json`): 365 files, 316 bases, 1 delete. 111 files differ from integration-3, 62 of them new.
Not landed. No other stage was edited. **No Rust was compiled or run, no `tsc`, no DOM test, no browser.**
`B` = XLSX base subset, `E` = `B/✏️editor`, `R` = the React renderer's `🧱️elements`.

## Merge

`fill-notes`, then `table-formulas`, three-way against integration-2. One textual conflict (`E/📋️clipboard/🦀️.rs`: fill-notes split
`write_moved` where styles-2 had added line formats). Both `registration.md` files applied, grid main window and Strict and Transitional
included. Filters, hidden rows and styles of the grid windows are integration-3's. Tags and opcodes: see `integration-2.md`.

Registration lines deliberately not followed:

- fill-notes 4d: its eleven ids are **not** added to `bounded_native_editing_editor!`; they have their own factories and would get two.
- fill-notes 4e: paste is not wrapped in `with_inherited_formats` again; the clipboard planner applies it.
- table-formulas 3c: line and typed formats are appended after recalculation and the spill route, not before. Before, a dynamic array
  typed into a formatted row or column was refused (the route takes exactly one mutation).

## Connected

| Gesture | Typed values | Formats | Tables (grow, calculated columns) |
|---|---|---|---|
| Typed entry | yes | typed over General | yes; now skipped on a protected sheet |
| Paste of plain text | yes; text cells keep the text | typed over General | yes |
| Paste of a copy or cut | values are already typed | copied formats come along; a cut leaves General behind | yes |
| CSV import | with type detection on; preview shows such fields unquoted | typed over General | at a cell |
| Replace, replace all | yes | typed over General | yes |
| Fill | series as before | copy of the source's formats | yes |

- New: `E/✍️written` (formats and table follow-ups of a writing gesture), `E/🔢️typed-entry` `TypedCells`, set-cell-formats property `style`
  (the index of a cell format). The clipboard packet gained `formats`, only when a copied cell is not in the default format. A look is
  applied by index only where that index still looks the same (another workbook gets the number format code only).
- A column becomes calculated when the gesture writes one formula cell into it.
- Notes and links: sort and insert/delete rows or columns already moved them (by reading); cut and paste does through `annotations::moved`.
- Protection: tables never grow and calculated columns are not filled on a protected sheet; formats only where `formatCells` is released.
- One undo step: all of the above is in the gesture's one `Emit`. Cut then paste is still two (unchanged).

## Shortcuts

| Chord | Clash | Now |
|---|---|---|
| Ctrl/Cmd+F | shell find reserved the same string | shell find yields: the reserved filter skips it, its listener uses `yieldWhenConsumed`, an unowned chord falls through |
| Ctrl/Cmd+Up | grid jump and shell "up" both ran | shell yields |
| Ctrl+Shift+~, 1-6 | `~` untypable on German; Cmd+Shift+3/4/5 are macOS screenshots | Control on every platform; General also Ctrl+Shift+0 |
| Ctrl/Cmd+Alt+= | `=` needs Shift on German | also with Shift |
| any `alt` chord on macOS | Option changes `event.key` | matched by physical key with Cmd |

Left as they are: Ctrl+H, Ctrl/Cmd+D, +R, +K, +I, +U, +5, +Shift+L are consumed by the app before the browser; inside a text field the
browser's own action runs (Ctrl/Cmd+R reloads). Ctrl/Cmd+B as in integration-3. F9 needs Fn on a Mac. The wgpu shell still reserves
Ctrl/Meta+F and +B.

## Defects found

1. `fill-notes` does not compile: `E/🖌️fill/job.rs` used `refused` in `Run::step` where no such name exists. Fixed here.
2. Defects also in integration-3: `integration-3-fixes.md`.

## Checks

rustfmt parses 62 changed `.rs`; 21 JSON parse; Bun transpiles 18 `.ts`/`.tsx`; the new oracle `E/✍️written/🧪️tests/🐍️oracle.py` (openpyxl)
passes. The new law `E/✍️written/🧪️tests/🦀️.rs` and every other law are unrun. The staged oracles of the two stages were not rerun.

## Remaining doubts

| Where | Doubt |
|---|---|
| `E/✍️written/🦀️.rs:44,119,163` | All new. Every native paste now clones and replays the plan once for formats; table follow-ups clone once per table. |
| `E/📋️clipboard/🦀️.rs:310,483,854,905` | Hand-merged and extended. A paste from an unformatted range now resets formatted targets (as Excel); an older law expecting kept formats would fail. |
| `E/🦀️.rs:860` | Order of entry, line and typed format; table-formulas laws expecting the format before follow-ups would fail. |
| `E/🖌️fill/job.rs:127` | Follow-ups that fail to replay are cut off silently. |
| `B/🧬️schema/🧬️mutations/🎨️set-cell-formats/stylesheet.rs:98` | Closure lifetimes in `look`. |
| Editor laws | Command values of localized numbers now carry the `U+001F` form (table-formulas). |
| `R/🛠️ShellHelpers/…/⌨️keyboard-chords`, `R/🏛️ShellHost` | No `tsc`, window-scope tests unrun, no browser. |
| Grid view | `cell-grid/🖼️view/🟦️.tsx` and table kit merged without conflict; fill handle, filters and styles together were never run. |
| Notes | Threaded comments still do not move with a cut. A link typed into an empty cell below a table does not grow it. |
| German Mac | Option+= and Option+- sit on other physical keys; insert and delete rows stay without a chord there. |

Cargo and test targets: those of `slice-fill-notes.md`, `slice-table-formulas.md` and `integration-3.md`, plus
`cargo test -p semio-s-artifact-stdio-xlsx-base --lib written` and the renderer's window-scope tests.
