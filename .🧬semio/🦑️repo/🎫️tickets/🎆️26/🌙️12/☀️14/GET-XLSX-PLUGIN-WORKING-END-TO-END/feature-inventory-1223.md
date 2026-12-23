# XLSX artifact editor: feature inventory against a production spreadsheet editor

2026-12-23. Read-only static audit. No build, no run, no source edits.

## Scope and evidence

- **Effective source** = a merged view: live tree `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx` and renderer `🧰️framework/.../📺️renderer`, with every file from the staged tree `integration-8/tree` overlaid (staged file wins). Merged copy: `/private/tmp/claude-501/s/738254330466/scratchpad/feature-audit-merged`.
- Path keys below: `B` = `…/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`; `E` = `B/✏️editor`; `R` = `…/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧮️cell-grid`.
- "Present" means an authored command or action, a UI entry point (dialog, palette, grid control or key), and a save path, all found in source. "Partial" names what is missing. "Absent" means no authored path was found.
- Stages not landed: integration-8 (base split and most features), xlsx-multi-user (`multi_user_laws` target), speed, atomic-gesture, native-grid. Nothing was compiled or executed, so runtime behaviour is unverified.
- The prior `feature-audit.md` (2026-12-22, stage-full) is stale: it lists sort, filter, find, freeze, merge, row/column insert and cell formats as missing. integration-8 adds them.

## Inventory

Verdict: P = present, Q = partial, A = absent.

| # | Expected feature | Verdict | Where (file) | Missing or note |
|---|---|---|---|---|
| 1 | Cell entry and in-cell editing | P | `R/🖼️view/🟦️.tsx`, `R/✍️input-views/🟦️.tsx`; `E/🔢️typed-entry/🦀️.rs` (dates, times, fractions, percent, currency); `set-cell` in `E/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs` | Edit by typing, F2, Enter commit. |
| 2 | Formula bar and name box | P | `R/🧰️bar/🟦️.tsx` (`GridFormulaBar`, `GridNameBox`) | Name box shows active address and navigates. |
| 3 | Autocomplete and signature help | P | `R/✍️input-views/formula-completion.ts`, `formula-signature.ts`; `B/🧬️schema/🧮️calculation/🎛️functions/signatures.json` | Localized names in `E/🔤️formula-entry/localized-names.json`. |
| 4 | Formula coverage and error values | P (coverage not measured) | `B/🧬️schema/🧮️calculation/🎛️functions/🔣️.json` (500 names); cached error values displayed; spill in `automatic-spill.rs` | No measured comparison against the function set of a production editor. |
| 5 | Number formats, dates, locales | P | `B/🧬️schema/💡️inferences/🔢️number-format/` (`calendar.rs`, `mask.rs`, `display.rs`, 1904 date system); `E/🎨️cell-format/🦀️.rs` (currency, date, percent, scientific, time, custom) | Custom mask coverage not measured. |
| 6 | Fonts, fills, borders, alignment, wrap, merge | P | `E/🎨️cell-format/🦀️.rs` (`font-name`, `font-size`, `font-color`, `fill`, `border`, `horizontal`, `vertical`, `wrap`, `indent`, `paint`); `B/🧬️schema/🧬️mutations/🎨️set-cell-formats/`; painted via `tableCellStyleCssV1` in `R/🖼️view/🟦️.tsx`; merge in `🧬️mutations/📐️set-sheet-layout/🦀️.rs` | Fill colour picker UI not verified. |
| 7 | Row and column insert | P | `E/🎮️commands/lines.rs` (`insert-rows`, `insert-columns`); `B/🧬️schema/🧬️mutations/📐️line-edit/` | Runtime shifting of formulas and merges not verified. |
| 8 | Row and column delete | P | `lines.rs` (`delete-rows`, `delete-columns`); `🧬️mutations/📐️line-edit/` | As above. |
| 9 | Hide, unhide | P | `E/🗺️sheet-view/🦀️.rs` (`rows-hide`, `rows-show`, `columns-hide`, `columns-show`); `R/🖼️view/🟦️.tsx` (`hide`) | |
| 10 | Resize rows and columns | P | `sheet-view/🦀️.rs` (`rows-size`, `columns-size`); `GridViewTools` `SizeField` in `R/🧰️bar/🟦️.tsx`; drag and double-click in `R/🖼️view/🟦️.tsx` | |
| 11 | Auto-fit | P | `sheet-view/🦀️.rs` (`columns-fit` via `widest`, `rows-fit`); `autoFit` in view | |
| 12 | Freeze panes | P | `sheet-view/🦀️.rs` (`freeze`); `GridTools.freeze` (cell, row, column, none); sticky headers in view | |
| 13 | Multi-range selection | Q | `R/🖼️view/🟦️.tsx` (`pick` with `replace` or `invertive`; Ctrl); clipboard refuses disjoint selections (`CLIPBOARD_DISJOINT_SELECTION`) | Selection is a union of rectangles. Copy, cut, delete and formatting across disjoint ranges are refused or unverified. Row and column header selection is present (`selectRows`, `selectColumns`). |
| 14 | Keyboard navigation | P | `R/🖼️view/🟦️.tsx` handles arrows, Home and End, PageUp and PageDown, Ctrl+arrow (edge), Tab, Enter, Escape, F2, Delete, Backspace, Alt+ArrowDown | Ctrl+Shift extension not verified. |
| 15 | Copy and paste: formats, values | P (partial) | `E/📋️clipboard/` (typed packet with `style` and `format`, `paste_placement`, `paste_moves`); `text/plain` and `text/html` output in renderer `*.ts(x)` | Paste-special (values only, formats only) not found. |
| 16 | Transposed paste | A | No `transpose` paste in `E/📋️clipboard` (only the `TRANSPOSE` function exists) | |
| 17 | External TSV and HTML paste | Q | Output of `text/html` and `text/plain` present in renderer | Inbound HTML or TSV paste parsing not verified. |
| 18 | Cut | P (partial) | `paste_moves` and `cut_*` in `E/📋️clipboard/` | Formula referrers not re-pointed on cut-move (inherited from prior audit; not re-verified). |
| 19 | Fill handle and series | P | `E/🖌️fill/` (`series.rs`: linear, dates, weekdays and months in EN and DE, Ctrl toggle); commands `fill-down`, `fill-right`, `fill-range`; `R/🪣️fill/` | |
| 20 | Undo and redo | P | Framework history; `isHistoryChord` in `🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts` (Mod+Shift+Z); `history_undo` and `history_redo` MCP tools | Inverse per mutation not run. |
| 21 | Find and replace | P | `E/🎮️commands/find-actions.rs` (`find-open`, `find-go`, `find-next`, `find-previous`, `find-all`, `replace-one`, `replace-all`, `find-cancel`); `E/🔎️find/` | |
| 22 | Sort | P | `E/🎮️commands/data-actions.rs` (`sort-open`, `sort-add-level`, `sort-run`); `B/🧬️schema/🧬️mutations/🗃️data-region/sort.rs` | Multi-level UI present; header detection not verified. |
| 23 | Filter (AutoFilter) | P | `data-actions.rs` (`filter-toggle`, `filter-apply`, `filter-clear`); `🗃️data-region/filter.rs`; `set-row-filter` mutation | |
| 24 | Tables (ListObjects) | P | `data-actions.rs` (`table-create`, `table-resize`, `table-convert`, `table-rename`); `🧬️mutations/📋️create-table/`, `↔️resize-table/`, `➖️remove-table/`; structured references in `🧮️formula/🗂️structured/` | Banded style UI not verified. Typing below a table extends it: unverified. |
| 25 | Data validation | P (partial) | `E/🚦️rules/` (`rules-validation`, `rules-set`); `E/🔽️choices` in `R/🔽️choices/🟦️.tsx` (dropdown); `store-invalid-entry` (confirm warning or information) in `E/🛡️cell-rules/` | Stop-type refusal of invalid entry not verified. |
| 26 | Conditional formatting | P (partial) | `E/🚦️rules/` (`rules-conditional`, `highlights.rs`, `model.rs`); dxf styles in `🎨️set-cell-formats/stylesheet.rs`; painted in renderer | Rule-type coverage (colour scales, data bars, icon sets) not verified. |
| 27 | Comments and notes | P (partial) | `E/📌️annotate/` (`note-set`, `note-edit`, `note-delete`); `B/🧬️mutations/📌️set-annotation/` | Threaded comments: partial (the annotate module mentions threads). |
| 28 | Hyperlinks | P | `E/🎮️commands/annotate-actions.rs` (`link-set`, `link-edit`, `link-open`, `link-remove`); grid underlines linked cells (`annotation?.link`) | |
| 29 | Images | P | `E/🖼️drawings/` (`insert-picture`, `insert-picture-file`, `drawing-*`); `🧬️mutations/🖼️set-sheet-drawing/` | |
| 30 | Charts, view | P | `E/🎮️commands/lines.rs` (`insert-chart`); `B/🧬️mutations/🖼️drawings/chart.rs` (read and write); `R/📈️chart/🟦️.ts`; `R/🗽️figure-layer/🟦️.tsx` | Chart types are limited to `KINDS`; other types are labelled frames. |
| 31 | Charts, edit | P (partial) | `drawing-set`, `drawing-gesture`, `drawing-apply` in `E/🖼️drawings/`; `chart.rs` `write` and `change` | Series and axes edit UI depth not verified. |
| 32 | Shapes | A | Only as labelled frames in PDF output (`export-pdf` text). No shape authoring or drawing. | |
| 33 | Named ranges | P (partial) | `E/🗂️sheets/surface.rs` (dialog `NAMES`: load, delete, edit name and scope; save replaces); formulas evaluate names | No "list all and validate reference" view. |
| 34 | Sheets: add, rename, reorder | P | `E/🎮️commands/workbook.rs` (`add-worksheet`, `rename-worksheet`, `move-worksheet`, `remove-worksheet`); navigator `E/🗂️sheets/` | |
| 35 | Sheets: hide, tab colour, duplicate | P | `sheet-actions.rs` (`hide-sheet`, `unhide-sheet`, `set-tab-color`, `duplicate-sheet`) | |
| 36 | Print setup and page preview | P | `E/🖨️print/` and `sheet-actions.rs` (`page-setup`, `print-preview` with next and previous, `set-print-area`, `insert-page-break`, `reset-page-breaks`) | |
| 37 | PDF export | P (partial) | `E/🗂️sheets/job.rs` (`EXPORT_PDF`, `PdfOutput`); dialog scopes sheet, selection, workbook | Labelled frames for shapes and other charts; characters outside Windows-1252 print as `?`. |
| 38 | Protection | P | `sheet-actions.rs` (`protect-sheet`, `unprotect-sheet`, `protect-workbook`, `unprotect-workbook`); enforcement in `E/🛡️cell-rules/` (`refuse_locked`, `refuse_locked_lines`, `refuse_locked_format`) | Password hashing not verified. |
| 39 | Pivot tables | A | Preserved as OPC parts only; no authoring, refresh or view | |
| 40 | Sparklines | A | No authored path | |
| 41 | External links and macros preserved on save | Q | Unknown OPC parts kept by the package layer (`B/🧬️mutations/🔗opc-layer/`, `🧺remove-content-type`, `📇set-content-type`); no `vbaProject`, `xlsm` or `externalLink` handling in the source | Macros are not preserved or run. External links are not interpreted. Round-trip of preserved parts unverified. |
| 42 | CSV import and export | P | `E/📑️delimited/` (`import-delimited`, `export-delimited`, preview, `delimited-import`, `delimited-export`) | |
| 43 | Status-bar sums and averages | P | `E/🧮️selection-summary/` (`table.selection-summary.v1`; Count and AVERAGE); renderer `R/📊️summary/🟦️.ts` | Sum, min and max not confirmed by name. |
| 44 | Zoom | P | `sheet-view/🦀️.rs` (`zoom`); `GridTools.setZoom` with levels 25 to 400 in `R/🧰️bar/🟦️.tsx` | |
| 45 | Thumbnails and file previews | A | No thumbnail generation found; only a rejection string mentions thumbnails | |
| 46 | Accessibility | Q | ARIA: `role="group"`, `aria-label`, `aria-live`, `aria-colspan` and `aria-rowspan`; listbox pattern in `R/🔽️choices/🟦️.tsx` | No runtime screen-reader test. Focus order not verified. |
| 47 | English and German texts | P | `LocalizedLabel::native(en, de)` throughout `E/🎮️commands/` and `🗂️sheets/surface.rs`; `locale` argument on cell commands; localized formula names; `semio-ui-locale` | |
| 48 | Touch and mobile | Q | Touch and pointer selection in `R/🖼️view/🟦️.tsx` (comment); no mobile layout verified | |
| 49 | Large files | Q | Windowed load (`load_cells`, `data-window`); speed stage not landed | Paging and windowing present. Performance not measured. |
| 50 | Progress and cancel | Q | `InteractiveJobClassification`; `find-cancel` | Cancel is authored for find only. Sort, fill, print, PDF and import progress and cancel not verified. |
| 51 | Multi-user presence | Q | `B/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/👥️presence/` in the main window; presence referenced in grid and in `✏️editor/👥️presence/` (transitional) | xlsx-multi-user stage not landed (`multi_user_laws` target staged, not compiled). |
| 52 | Viewer versus editor | P | `B/👁️viewer/🎭️modes/👁️view/` (view mode with own main window and commands); `XLSX_VIEW_MODE_ID` and `XLSX_EDIT_MODE_ID` | |
| 53 | Strict and Transitional parity | Q | `sort-run`, `find-go`, `protect-sheet`, `insert-chart`, `note-set`, `table-create` present in base (3 files each), strict and transitional (1 file each); transitional has a `presence` module; strict and transitional mostly re-register base commands | Feature-by-feature parity not verified. |

## Ranked absent and partial items by user impact

1. **Pivot tables (A).** Common in production work. Preserved but not authored, refreshed or viewed.
2. **Macros and external links on save (Q, high).** `.xlsm` macros are not preserved or run. External links are not interpreted. A user saving a real workbook can lose behaviour without warning.
3. **Shapes (A).** Common in business workbooks. Drawn only as labelled frames in PDF output.
4. **Sparklines (A).** Common in dashboards. No authored path.
5. **Data validation stop refusal (Q).** Invalid entry is confirmed, not refused, if stop-type is not enforced. Verify.
6. **Multi-range selection (Q).** Copy, cut and format across disjoint ranges are refused or unverified.
7. **Transposed and paste-special paste (A).** Values-only and formats-only paste not found.
8. **Thumbnails and file previews (A).** Files show no preview in the artifact list.
9. **Progress and cancel outside find (Q).** Long sort, fill, import, print and PDF jobs cannot be shown to be cancellable.
10. **Large files (Q).** Windowing is present; speed stage not landed, so performance is unmeasured.
11. **Multi-user presence (Q).** Presence code exists; the xlsx-multi-user stage is not landed.
12. **Threaded comments (Q).** Notes are present; threads are partial.
13. **Conditional formatting rule types (Q).** Colour scales, data bars and icon sets not verified.
14. **Charts: types and edit depth (Q).** Limited chart kinds; edit depth not verified.
15. **Touch and mobile (Q).** Touch selection exists; no mobile layout.
16. **Accessibility (Q).** Authored ARIA; no runtime screen-reader or focus-order check.
17. **PDF export (Q).** Windows-1252 limit; shapes and other charts as frames.
18. **Strict and Transitional parity (Q).** Command sets overlap; feature parity not verified.
19. **Cut as move (Q).** Referrer re-pointing not verified.
20. **Named ranges (Q).** No reference validation view.

## Notes on method

- Keyword counts across the tree were noisy (XML schema code matches generic terms), so each verdict was checked against a command definition, UI wiring or a specific file.
- Renderer TypeScript never names command ids; UI wiring runs through the Rust plugin builders (`E/🦀️.rs`, builder chain at about line 662).
- No runtime or journey was run. Every P verdict is source-level only, consistent with the stated rule that present needs action, UI and save path in source.
