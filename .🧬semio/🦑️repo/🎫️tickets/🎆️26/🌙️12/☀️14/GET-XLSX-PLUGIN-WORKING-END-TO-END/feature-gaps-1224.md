# 🔎️ XLSX feature gaps, state now (2026-12-24)

Read-only static audit of the merged tree `/Users/ueli/.l/3f08/xlsx-next`. Nothing compiled, run or edited. Base editor is `B/✏️editor` where `B` = `…/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`. Renderer grid is `cell-grid` under `…/🧰️framework/…/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧮️cell-grid`. Every evidence line below was opened in this pass unless marked "not re-checked".

Scope: all Q and A rows of `feature-inventory-1223.md`, all Gap verdicts of `feature-verdicts-1223.md`, and the extra spreadsheet features.

## 1. Inventory rows marked Q or A

| # | Feature | State | Evidence | Missing part |
|---|---|---|---|---|
| 13 | Multi-range selection | Partial | `B/✏️editor/📋️clipboard/🦀️.rs:190` (copy and cut refuse disjoint selections); `B/✏️editor/🖌️fill/job.rs:80` (fill plans over a selection, bounding box per verdict, not re-checked) | Copy, cut and paste over disjoint areas refused. Fill across disjoint areas not confirmed. |
| 15 | Paste special (values, formats) | Present | `B/✏️editor/📋️clipboard/✨️special/🦀️.rs:20-33` (Values, Formats, ValuesFormats); `:57` (transpose, operation, skipBlanks); `B/✏️editor/🗂️sheets/surface.rs:17` (Ctrl+Shift+V) | Inventory was wrong. |
| 16 | Transposed paste | Present | `B/✏️editor/📋️clipboard/✨️special/🦀️.rs:148` (context menu "Transposed"); `B/✏️editor/📋️clipboard/🦀️.rs:1040` | Inventory was wrong. Formula re-pointing for transposed formulas not run. |
| 17 | External TSV and HTML paste | Present for HTML, Partial for plain text | `…/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts:161` (reads `text/html`); `:197` (writes it); `B/✏️editor/📋️clipboard/🦀️.rs:882` (parses HTML fragment); `B/✏️editor/📋️clipboard/🌐️html/🦀️.rs:357` (`parse`, with number codes at `:211`) | Plain TSV carries no display formats. Verdict 4 ("HTML never read") is stale. Runtime against Excel and Sheets not run. |
| 18 | Cut as move | Present | Not re-checked this pass. Verdict 5 of 1223 traced it. | None known. |
| 25 | Data validation, stop type | Partial | `B/✏️editor/✒️cell-edit/🦀️.rs:131` (`check_entry`, its only non-test caller); the paste planner (`📋️clipboard/🦀️.rs`) and fill (`🖌️fill/job.rs`) do not call it | Paste and fill skip validation. Excel also skips it on paste, so this may be intended. |
| 26 | Conditional formatting | Partial | `B/✏️editor/🚦️rules/model.rs:11` (six highlight presets); `:43` (colour scale, data bar, icon set listed); `:71` (presets only) | Custom colour-scale stops, data bar and icon set authoring beyond presets. |
| 27 | Comments and notes | Partial | `B/✏️editor/📌️annotate/🦀️.rs:192` (note mutation takes an author) | Replies cannot be added, resolve state ignored (verdict 13). |
| 31 | Charts, edit | Partial | `B/✏️editor/🖼️drawings/session.rs:7-17` (editable: kind, grouping, title, legend, range, name, description) | Axes, series colour, number format are stored but not editable. |
| 32 | Shapes | Present (partial) | `B/🧬️schema/🧬️mutations/🔷️shapes/🦀️.rs:11` (14 presets); `B/✏️editor/🖼️drawings/shape-edit.rs:44-68` (insert-shape, insert-text-box, order) | Inventory and verdicts ("labelled frames only") are stale. No freeform (custGeom) authoring. |
| 33 | Named ranges | Partial | `B/✏️editor/🗂️sheets/surface.rs:25`, `:132-134` (NAMES dialog: load, delete, edit) | No view that lists all names and validates references. |
| 37 | PDF export | Partial | `B/✏️editor/🖨️print/glyphs.rs:1,74,133` (Unicode face Libertinus Serif for characters outside Windows-1252, `?` only when the face lacks the glyph); `🖨️print/fonts.rs:49-52` (Windows-1252 encoder) | Verdict 9 ("replaced with ?") is stale for body text. Charts and shapes still labelled frames in `B/✏️editor/🖨️print/shapes.rs`. |
| 39 | Pivot tables | Present (partial) | `B/✏️editor/🦀️.rs:408` (tools pivot-create, pivot-panel, pivot-set, drop, add-rows and so on); `B/✏️editor/🔄️pivot/job.rs:318` (create); `🔄️pivot/view.rs:45` (Refresh PivotTable) | Inventory "absent" is stale. Runtime not run. |
| 40 | Sparklines | Present | `B/✏️editor/🖼️drawings/view.rs:43-46` (open, insert, apply, clear); `B/✏️editor/🖼️drawings/sparks.rs`; `B/🧬️schema/🧬️mutations/✨️set-sheet-sparklines`; renderer `…/cell-grid/✨️sparkline/🟦️.ts` | Inventory "absent" is stale. Runtime not run. |
| 41 | Macros and external links kept on save | Partial | `B/✏️editor/🦀️.rs:620` (macro notice: "kept in the file but never run"); `B/🧬️schema/📸️snapshot/🦀️.rs:344-345` (`vbaProject` relationship detected); `B/🧬️schema/🗣️vocabulary/🦀️.rs:97` (`.xlsm` content types accepted); `:107` (`.xlsb` binary type) | `.xlsb` refused with a named reason (`B/🧬️schema/🛡️refusal/🦀️.rs:64`). No `externalLink` handling found (search empty). Round-trip of macro parts not run. Verdict 6 ("xlsm refused") is wrong. |
| 45 | Thumbnails and previews | Absent | Only `…/🛠️ShellHelpers/…` and `…/🔌️PluginRuntime/🧺️handle-ui-intake/rejection.ts` mention thumbnail (a rejection string) | No generator. `ArtifactApp::document_query` is the hook to build on. |
| 46 | Accessibility | Partial | `B/✏️editor/🧪️tests/♿️names/names.test.ts` (6 name checks, run not done); ARIA per verdict 12 | No screen-reader run. Guest dialogs checked from declarations only. |
| 48 | Touch and mobile | Partial | `…/cell-grid/📱️compact/🟦️.ts` and `compact.test.ts` exist; touch selection per verdict 12 | No mobile layout checked on a device or emulator. |
| 49 | Large files | Partial | `…/cell-grid/🗜️data-window` (windowed view) | Speed stage not landed; performance unmeasured. |
| 50 | Progress and cancel | Partial | `B/✏️editor/📶️activity/🦀️.rs:9` (app-wide operation status), `:36` (cancel controls) | Explicit cancel verified only for PDF, find and CSV import (verdict 7). Sort, fill, print and recalculation not verified. |
| 51 | Multi-user presence | Absent (stub) | `B/✏️editor/👥️presence/🧬️schema/🦀️.rs:6` (`NoPresence {}`, generated projection) | No presence logic in base. Transitional has its own schema file only (`🌉️transitional/✏️editor/👥️presence`). Multi-user stage not landed. |
| 53 | Strict and Transitional parity | Partial | `B/✏️editor/🦀️.rs:402` (base tools), `…/🔒️strict/✏️editor/🦀️.rs:229`, `…/🌉️transitional/✏️editor/🦀️.rs:227` (same command ids) | Command level only. Feature-level parity not run. |

## 2. Gap verdicts not covered above

| Gap | State | Evidence and missing part |
|---|---|---|
| Verdict 3 fill on disjoint selection | Partial | See row 13. Verdict says fill silently uses bounding box; source comment at `🖌️fill/job.rs` says disjoint areas are planned per area for fill down and fill right. Contested, not settled. |
| Verdict 7 progress and cancel | Partial | See row 50. |
| Verdict 8 chart kinds | Partial | `…/🧬️mutations/🖼️drawings/chart.rs:7` (seven kinds: column, bar, line, area, pie, doughnut, scatter). Editing depth as row 31. |
| Verdict 10 status bar | Present | Verdict 10 of 1223 (sum, average, count, min, max). Not re-checked. |
| Verdict 14 Strict and Transitional | Partial | See row 53. |

## 3. Spreadsheet features the inventory did not list

| Feature | State | Evidence | Missing part |
|---|---|---|---|
| Paste special | Present | Row 15. | Excel shortcut is Ctrl+Shift+V (surface.rs:17). |
| Format painter | Partial | `B/✏️editor/🎨️cell-format/🦀️.rs:32,115,133` (`copy-format` takes a typed target range, property `paint`) | No click-to-paint brush mode found. |
| Text to columns | Absent | No command id, no text in source. | Whole feature. |
| Remove duplicates | Absent | Only a test name mentions dedupe (`🧬️schema/🧪️tests/…`). | Whole feature. |
| Group and outline rows | Absent | No command. `outlineLevel` appears only in base `🚪️io/🦀️.rs` (not checked further). | Grouping commands, outline UI, collapse. |
| Go to special | Absent | No command found. Name box navigates (inventory row 2). | Go To and Go To Special. |
| Split panes | Absent | No split command found. Freeze is present (row 12). | Split view. |
| Custom sort lists | Absent | No command found. Multi-level sort present (row 22). | Custom list definitions. |
| Subtotal | Absent | No Data command. `SUBTOTAL` recognised as a read in `…/🧮️calculation/👓️reads/🦀️.rs:193`. | Subtotal command and outline. |
| Chart types offered | Partial | Seven kinds (chart.rs:7). | Area, radar, bubble, combo and others. |
| Trace precedents | Absent | Dependency graph exists internally (`🧬️schema/🧮️calculation/🕸️dependencies`), no UI command. | Trace precedents and dependents. |
| Recent files | Not settled | No recent list in the xlsx tree. Framework search too noisy to settle. | Check the shell start screen. |
| New blank workbook on start screen | Partial | `B/✏️editor/🦀️.rs:133` (`new_xlsx_editor_workbook`, one blank "Sheet1"), used as reference birth at `:494`. Start screen entry not traced. | Start-screen entry not confirmed. |
| Drag and drop of a file | Partial | Framework `…/🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts:1-12` (drop goes to a command that declares `fileDrop` args). `B/✏️editor/🖼️drawings/view.rs:63` (only picture insert declares it). | Dropping a workbook or CSV to open it not found. |
| Keyboard shortcut help | Partial | `…/🐚️Shell/…/⌨️keyboard-and-palette/🦀️.rs:13-14` (shortcut table), `…/📌️ChromePanels/⌨️settings-keybindings/🟦️.tsx` (remapping). | No cheat-sheet or help list of shortcuts found. |

## 4. Rows not settled

- Row 18 (cut), verdict 10 (status bar), recent files, and the start-screen path for a new workbook were not opened in this pass.
- Fill across disjoint areas (row 13 and verdict 3) is contested between source comment and verdict.
- Runtime behaviour of every row is unverified. Strict has no run.
- Verdicts from 1223 that said "xlsm refused", "HTML never read", "shapes labelled frames", "PDF `?`" and "pivot and sparklines absent" are contradicted by this pass.
