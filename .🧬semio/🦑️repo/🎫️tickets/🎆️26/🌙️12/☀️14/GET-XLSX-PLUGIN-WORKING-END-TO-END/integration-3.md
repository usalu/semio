# Integration 3: integration-2 plus cell formatting, 2026-12-22

Stage `Z/integration-3` (`tree/`, `base/`, `stage.json`). Not landed. `Z/integration-2`, `Z/styles-2` and the feature stages were not edited.
**No Rust compiled or run, no `tsc`, no DOM test, no browser.** `B` = XLSX base subset, `E` = `B/✏️editor`.

## Merge

- Start: copy of integration-2. `styles-2` three-way merged with `git merge-file`: ancestors integration (number format), grid-3 (editor and viewer
  windows), grid-2 (set-sheet-layout). Only the editor main window conflicted (imports, `SheetSource` construction).
- `registration.md` applied, all nine sections (9 had nothing to add). `calendar.rs` is deleted (`stage.json` `deletes`).
- `XLSX Cargo.lock`: mutations now depend on number-format (no cycle). The root `Cargo.lock` has no entry for that package.

## Connected

| Topic | Result |
|---|---|
| Protection | `formatCells` check of the styles lane; same attribute rules as `cell_rules`. |
| One undo | Entry format and line format are appended to the entry's own mutations. Line format moved from the three editors' paste into `clipboard::write_moved`, so paste and import into a sheet both get it. |
| Sort, row and column insert | By reading: sort moves whole `<c>` elements with `s`; `line-edit` gives new rows the style and height of the row above, new columns the left neighbour's. No change needed. |
| Clear, copy | Clear keeps cell styles (unchanged). Copy's plain text is now the displayed text under the cell's format; the typed packet is unchanged. |
| Tables | `E/🎨️cell-appearance`: header, striped rows (hidden rows skipped) and totals from `tableStyleInfo`, editor and viewer. Cell formats win. |
| Find, CSV export | Both use the mask display. Export now reads the format of text cells too, so text sections apply. |
| Style table | 256 styles and a new 32 KiB cap (`TABLE_DATA_STYLE_BYTES`) so the head stays a few records; beyond it a cell has the default look. |

## Grid contract

- `TableCellStyle.indent` (CSS padding, 1.5em per step).
- `TableCellStyle.figure` (`general`/`fixed`): a number that overflows its cell drops decimals, then turns scientific (general only), else `####`.
  Measured in the DOM; the full value stays for screen readers. A string cell is never cut to `#`.
- Fill: a `* ` fill is marked with U+001F (`TABLE_DATA_FILL`) in the data-window record; the renderer strips it and spreads both halves.
  Other fill characters are still written once. `XlsxMaskOutput.fill` carries the place.

## Shortcuts (checked in the React shell source)

- **Ctrl/Cmd+B was taken:** `ui.shell.panelAnchor.topLeft` (`ctrl+b,meta+b`, mounted by `usePanelChromeHotkeys`). The reserved-chord filter
  compares strings, so `mod+b` passed it and both handlers ran: bold and a panel toggle.
  Decision: the panel toggles now yield to a key an app has already consumed (`yieldWhenConsumed`). While an app binds Ctrl/Cmd+B, the
  top-left panel has no keyboard toggle there. Without this, keep the shell chord and drop or rebind bold.
- wgpu shell: reserves Ctrl/Meta+B, so bold by key does not work natively (no cell grid there anyway).
- Ctrl/Cmd+I and +U: no shell binding (only if a user remaps one to it). The app handler calls `preventDefault`, so the browser's own action does not run.
- Live selection: they are app commands, dispatched while no text field is being edited; `FormatWork` reads `interaction.selection["cells"]`
  (same path as Insert Rows). By reading only.
- Not fixed, also in integration-2: XLSX Find declares `mod+f`, identical to `ui.find.toggle`, so the reserved filter drops it. Ctrl/Cmd+F opens the
  shell's find, not the workbook's. Ctrl+H, Ctrl/Cmd+Shift+L are free.
- `mod+shift+~` needs a layout where Shift gives `~` (US); not reachable on German keyboards. The digit chords match by key code.

## Review of the unchecked logic

Read against the definitions they call: `data` job (with `sort`, `filter`, `tables`, `session`), `line-edit` (all four files), `data-region`
(all files), `sheet-view`, plus compile risks 4-9 of the integration-2 review.

- One defect, certain compile error, also in integration-2: `clipboard::copy` used `shown` before declaring it. See `integration-2-fixes.md`.
- Nothing else found in the ten listed places.

## Checks run

rustfmt parses all 178 staged `.rs`; Bun transpiles all 36 `.ts`/`.tsx`; staged JSON parses; `data-window.test.ts` 6/6 from the stage
(with new figure, fill and indent cases); `🎨️cell-formats.py` and `🎭️number-mask.py` agree.

## Doubts, ranked

1. Rust is uncompiled. Newest, unrun: `E/🎨️cell-appearance/🦀️.rs` (table looks, style ids are now multiples of 64), the two main windows,
   `number-format/{mask.rs,🦀️.rs}`, `E/📋️clipboard/🦀️.rs`.
2. `WindowEngagementSelectItem` is assumed to be exported by `semio_ui_layout::layout` (registration step 1).
3. No new Rust law for table looks, fill marking, the style byte cap, formatted copy text or line format on import.
4. Existing tests that expect unformatted copy text for formatted cells would now fail.
5. `GridCellText` (`🧮️cell-grid/🖼️view/🟦️.tsx`) and the hotkey option have no DOM test; the grid DOM suites were not rerun.
6. Table colours are approximations of Excel's style families (Dark 8-11 and Medium 22-28 treated like their neighbours, no column stripes or first/last column).
7. Pasting does not carry the source cells' formats (only Copy format does).
8. Entry and line formats are appended after recalculation and the spill route (which takes exactly one mutation); they rely on `apply_checked` replaying that whole plan.
