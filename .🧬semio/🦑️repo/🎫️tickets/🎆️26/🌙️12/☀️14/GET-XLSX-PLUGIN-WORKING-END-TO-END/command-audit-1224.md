# XLSX editor command audit, 2026-12-24/25

## Scope and limits

- Build: `/Users/ueli/.l/3f08/xlsx-work/site-2/pages` as published 2026-12-24 21:32. It was rebuilt at 23:53; every result here is from the 21:32 build.
- **The audit is incomplete.** The groups annotate/find/rules, drawings/pivot, sheets/print/CSV, typing/undo/clipboard, view tools, large workbooks, formula chains, German panels, data tool run steps and the minimal repro of D2 were queued but never ran: higher-priority builds held the queue and the jobs were then moved to `~/.l/3f08/xlsx-work/queue/later/` (not by this audit). Moving them back into `queue/` runs them; they append to the same results file.
- Commands are run through the command panel (Command, Document, row). There is no search: 109 rows in one list.
- Because of D1, "undo" and "time" on screen are mostly not measurable; "saved file" (openpyxl) is the trustworthy column.
- English only for effects. German: command and menu names of the command panel and menu bar are translated; panels were not checked.

## Counts (109 commands of the panel's Document category)

63 not tested, 27 works, 5 panel or not verified, 5 slow or intermittent, 3 not drawn, 3 does nothing or silent, 3 refused or error.

## Commands

| Command | Effect | Time | Undo | Saved file | Verdict |
|---|---|---|---|---|---|
| Add Worksheet… (`add-worksheet`) | not run | - | - | - | NOT TESTED |
| Rename Worksheet… (`rename-worksheet`) | not run | - | - | - | NOT TESTED |
| Move Worksheet… (`move-worksheet`) | not run | - | - | - | NOT TESTED |
| Remove Worksheet… (`remove-worksheet`) | not run | - | - | - | NOT TESTED |
| Calculate Now (`recalculate`) | no visible change (nothing volatile) | - | - | - | not verified |
| Insert PivotTable…… (`pivot-create`) | not run | - | - | - | NOT TESTED |
| PivotTable Fields… (`pivot-panel`) | not run | - | - | - | NOT TESTED |
| Refresh PivotTable… (`pivot-refresh`) | not run | - | - | - | NOT TESTED |
| Show PivotTable Detail… (`pivot-detail`) | not run | - | - | - | NOT TESTED |
| Delete PivotTable… (`pivot-delete`) | not run | - | - | - | NOT TESTED |
| Find (`find-open`) | not run | - | - | - | NOT TESTED |
| Find and Replace (`replace-open`) | not run | - | - | - | NOT TESTED |
| Close Find (`find-close`) | not run | - | - | - | NOT TESTED |
| Find Next (`find-next`) | not run | - | - | - | NOT TESTED |
| Find Previous (`find-previous`) | not run | - | - | - | NOT TESTED |
| Find All (`find-all`) | not run | - | - | - | NOT TESTED |
| Cancel Search (`find-cancel`) | not run | - | - | - | NOT TESTED |
| Sort A to Z (`sort-ascending`) | sorted in the model; grid unchanged for 12 s and after an arrow key | never until next change | file restored; screen late | ok | not drawn |
| Sort Z to A (`sort-descending`) | sorted | 5.5 s | file restored; screen after next key | ok | slow |
| Custom Sort (`sort-open`) | panel; Sort applies the level (default was the last direction) | 0.3 s panel | not verified | - | works; Escape ignored |
| Filter (`filter-toggle`) | filter buttons in row 1 | 0.2 s | screen not verifiable | - | works |
| Filter This Column (`filter-open`) | first try: no value list within 8 s, no notice; second try: list after 3.5 s, filter applied | 3.5 s | - | - | intermittent, slow |
| Clear Column Filter (`filter-clear`) | no visible change (column had no filter), no notice | - | - | - | silent |
| Clear All Filters (`filter-clear-all`) | rows come back | 2.3 s | - | - | slow |
| Reapply Filter (`filter-reapply`) | panel redrawn | 4.0 s | - | - | slow |
| Format as Table (`table-open`) | panel; Create table makes the table | 0.5 s | - | ok | works |
| Resize Table to Selection (`table-resize`) | nothing, no notice | - | - | - | does nothing |
| Convert Table to Range (`table-convert`) | table becomes a range | 0.3 s | not verified | ok | works |
| Rename Table (`table-rename`) | asks no name; refused internally (console: RenameTable name ""), no notice | - | - | unchanged | fails silently |
| Remove Duplicates (`dedupe-open`) | panel; opens with notice "The worksheet changed meanwhile; nothing was changed"; run step not tested | 3.4 s | - | - | slow, false notice |
| Text to Columns (`columns-open`) | panel with preview; split not tested | 0.4 s | - | - | panel only |
| Group Rows (`group-rows`) | outline drawn | 0.3 s | not verified | - | works |
| Group Columns (`group-columns`) | outline drawn | 0.3 s | not verified | - | works |
| Ungroup Rows (`ungroup-rows`) | same refusal while rows are collapsed | 1.3 s | - | - | refused (D9) |
| Ungroup Columns (`ungroup-columns`) | outline removed | 0.4 s | - | ok | works |
| Hide Group Detail (`outline-collapse`) | rows hidden | 0.7 s | - | - | works |
| Show Group Detail (`outline-expand`) | with the selection above the group: "There is no group here", rows stay hidden | 0.6 s | - | - | refused (D9) |
| Subtotal (`subtotal-open`) | panel; insert step not tested | 0.3 s | - | - | panel only |
| Remove Subtotals (`subtotal-remove`) | "There are no subtotals here" | 1.2 s | - | - | correct refusal |
| Insert Rows (`insert-rows`) | probe: model changed, grid unchanged for 15 s; by shortcut drawn after 4.4 s | 4.4 s / never | file restored | ok (row inserted) | not drawn |
| Insert Columns (`insert-columns`) | applied; grid stale | late (D1) | - | contaminated run | not verified |
| Delete Rows (`delete-rows`) | nothing for 6 s, drawn only after moving the selection | never until input | - | applied | not drawn |
| Delete Columns (`delete-columns`) | references become #REF! | late (D1) | - | ok (#REF!) | works, drawn late |
| Import CSV or TSV… (`import-delimited`) | not run | - | - | - | NOT TESTED |
| Export Worksheet as CSV or TSV… (`export-delimited`) | not run | - | - | - | NOT TESTED |
| Custom number format… (`custom-number-format`) | code 000 applied; grid draws it late | late (D1) | screen not verifiable (D1) | ok | works, drawn late |
| Copy format to range… (`copy-format`) | notice "The app has not confirmed completion"; source cell was not bold, so the copy itself is unproven | 0.2 s | - | unproven | error notice |
| Bold (`toggle-bold`) | refused: "Select the cells to format first" after selecting by name box (D12); toolbar button shows pressed in a second run | - | not verified | not verified | not verified |
| Italic (`toggle-italic`) | italic applied; grid draws it late | late (D1) | screen not verifiable (D1) | ok | works, drawn late |
| Underline (`toggle-underline`) | underline applied; grid draws it late | late (D1) | screen not verifiable (D1) | ok | works, drawn late |
| Strikethrough (`toggle-strikethrough`) | strikethrough applied; grid draws it late | late (D1) | screen not verifiable (D1) | ok | works, drawn late |
| General format (`number-format-general`) | General applied; grid draws it late | late (D1) | screen not verifiable (D1) | ok | works, drawn late |
| Number format (`number-format-number`) | #,##0.00 applied; grid draws it late | late (D1) | screen not verifiable (D1) | ok | works, drawn late |
| Time format (`number-format-time`) | time format applied; grid draws it late | late (D1) | screen not verifiable (D1) | ok | works, drawn late |
| Date format (`number-format-date`) | date format applied; grid draws it late | late (D1) | screen not verifiable (D1) | ok | works, drawn late |
| Currency format (`number-format-currency`) | currency applied; grid draws it late | late (D1) | screen not verifiable (D1) | ok | works, drawn late |
| Percentage format (`number-format-percentage`) | 0% applied; grid draws it late | late (D1) | screen not verifiable (D1) | ok | works, drawn late |
| Scientific format (`number-format-scientific`) | scientific applied; grid draws it late | late (D1) | screen not verifiable (D1) | ok | works, drawn late |
| More decimals (`more-decimals`) | one decimal more; grid draws it late | late (D1) | screen not verifiable (D1) | ok | works, drawn late |
| Fewer decimals (`fewer-decimals`) | one decimal less; grid draws it late | late (D1) | screen not verifiable (D1) | ok | works, drawn late |
| Clear formats (`clear-formats`) | format removed; grid draws it late | late (D1) | screen not verifiable (D1) | ok | works, drawn late |
| Edit Note (`note-edit`) | not run | - | - | - | NOT TESTED |
| Edit Link (`link-edit`) | not run | - | - | - | NOT TESTED |
| Close Note or Link (`annotation-close`) | not run | - | - | - | NOT TESTED |
| Delete Note (`note-delete`) | not run | - | - | - | NOT TESTED |
| Remove Link (`link-remove`) | not run | - | - | - | NOT TESTED |
| Open Link (`link-open`) | not run | - | - | - | NOT TESTED |
| New Comment (`comment-open`) | not run | - | - | - | NOT TESTED |
| Resolve Comment Thread (`comment-resolve`) | not run | - | - | - | NOT TESTED |
| Reopen Comment Thread (`comment-reopen`) | not run | - | - | - | NOT TESTED |
| Fill Down (`fill-down`) | H3:H5 filled | late (D1) | - | ok | works, drawn late |
| Fill Right (`fill-right`) | I12:J12 filled | late (D1) | - | ok | works, drawn late |
| Conditional Formatting… (`rules-conditional`) | not run | - | - | - | NOT TESTED |
| Data Validation… (`rules-validation`) | not run | - | - | - | NOT TESTED |
| Go To Special…… (`rules-special`) | not run | - | - | - | NOT TESTED |
| Trace Precedents… (`trace-precedents`) | not run | - | - | - | NOT TESTED |
| Trace Dependents… (`trace-dependents`) | not run | - | - | - | NOT TESTED |
| Circle Invalid Data… (`rules-circle`) | not run | - | - | - | NOT TESTED |
| Close Rules… (`rules-close`) | not run | - | - | - | NOT TESTED |
| Clear Rules from Selection… (`rules-clear`) | not run | - | - | - | NOT TESTED |
| Charts and Pictures…… (`drawing-open`) | not run | - | - | - | NOT TESTED |
| Insert Picture…… (`insert-picture`) | not run | - | - | - | NOT TESTED |
| Insert Chart from Selection… (`insert-chart`) | not run | - | - | - | NOT TESTED |
| Insert Shape… (`insert-shape`) | not run | - | - | - | NOT TESTED |
| Insert Text Box… (`insert-text-box`) | not run | - | - | - | NOT TESTED |
| Sparklines…… (`sparkline-open`) | not run | - | - | - | NOT TESTED |
| Insert Sparklines… (`sparkline-insert`) | not run | - | - | - | NOT TESTED |
| Clear Sparklines… (`sparkline-clear`) | not run | - | - | - | NOT TESTED |
| Duplicate Sheet (`duplicate-sheet`) | not run | - | - | - | NOT TESTED |
| Paste Special… (`paste-special`) | not run | - | - | - | NOT TESTED |
| Hide Sheet (`hide-sheet`) | not run | - | - | - | NOT TESTED |
| Unhide Sheet… (`unhide-sheet`) | not run | - | - | - | NOT TESTED |
| Tab Colour… (`set-tab-color`) | not run | - | - | - | NOT TESTED |
| Protect Sheet… (`protect-sheet`) | not run | - | - | - | NOT TESTED |
| Unprotect Sheet… (`unprotect-sheet`) | not run | - | - | - | NOT TESTED |
| Protect Workbook Structure… (`protect-workbook`) | not run | - | - | - | NOT TESTED |
| Unprotect Workbook… (`unprotect-workbook`) | not run | - | - | - | NOT TESTED |
| Named Ranges… (`named-ranges`) | not run | - | - | - | NOT TESTED |
| Page Setup… (`page-setup`) | not run | - | - | - | NOT TESTED |
| Set Print Area (`set-print-area`) | not run | - | - | - | NOT TESTED |
| Clear Print Area (`clear-print-area`) | not run | - | - | - | NOT TESTED |
| Insert Page Break (`insert-page-break`) | not run | - | - | - | NOT TESTED |
| Remove Page Break (`remove-page-break`) | not run | - | - | - | NOT TESTED |
| Reset All Page Breaks (`reset-page-breaks`) | not run | - | - | - | NOT TESTED |
| Page Preview (`print-preview`) | preview above the grid (opened by Cmd+P); Escape does not close it | > 1.5 s | - | - | works; see D7, D8 |
| Next Preview Page (`preview-next`) | not run | - | - | - | NOT TESTED |
| Previous Preview Page (`preview-previous`) | not run | - | - | - | NOT TESTED |
| Close Page Preview (`preview-close`) | not run | - | - | - | NOT TESTED |
| Export as PDF… (`export-pdf`) | not run | - | - | - | NOT TESTED |
| Save File (`saveArtifactFile`) | downloads a file openpyxl reads | 2-4 s repeated, 29-32 s first after a change | - | ok | slow; dead after D2 |

## Defects, worst first

**D1. The grid is not repainted after a command.** The workbook changes, the cells keep showing the old state until a later input (often the next change), so the screen is one step behind.
Steps: open a workbook; click B2; Command > Document > Sort A to Z; wait 12 s. The rows are unsorted; Save File writes them sorted. Same with Insert Rows (A3) and, by shortcut, Delete Rows (repainted only by an arrow key). After Undo the screen shows the state that was just undone.

**D2. A typed entry is rejected and Save File stops working.** Observed once, in one long sequence; minimal repro not yet run.
Steps: select A3; Cmd+Plus; Cmd+Minus; toolbar Z→A; Command > Sort A to Z; Command > Delete Rows; type a word in A3, Enter. The cell gets "entry not applied"; Undo and Redo answer "The command was not run, because entries before it were not applied: A3"; Save File then produced no file in 5 tries of 61 s, with one notice "The app has not confirmed completion" and afterwards none.

**D3. The first Save File after a change takes 29 to 32 s with no progress shown.** Steps: open; type in H2; Save File (29 s). Same after Bold and Insert Rows; a repeat without a change takes 2 to 4 s. One untouched first save also took 32 s, others 1.7 s.

**D4. Rename Table does nothing and says nothing.** Steps: make a table (Format as Table > Create table); select a cell in it; Command > Rename Table. No name is asked, no notice; the console logs `APPLY-CHECKED refused RenameTable(... name: "")`.

**D5. After reopening, Open File kept the previous workbook (seen once).** Steps: edit a workbook for a few minutes (the last command, Copy format, ended "not confirmed"); reload; Open File with another workbook. Save File then saved "Audit-format-....xlsx" with the old content.

**D6. Banner says nothing is saved.** After edits the bottom bar still reads "Not saved yet: saving starts with your first change. Saved documents (0)", although a reload brought the edits back.

**D7. No command palette: Cmd+P opens Page Preview.** Steps: click a cell; press Cmd+P. The preview appears above the grid; no palette.

**D8. Escape closes no panel.** Page Preview, Sort, Filter, Table, Dedupe, Text to Columns and Subtotal stay open after Escape; only their Close button works.

**D9. Collapsed groups cannot be expanded from a cell above them.** Steps: select A2:A4; Group Rows; Hide Group Detail; select A1; Show Group Detail: "There is no group here". Ungroup Rows says the same. Not tried from the row below the group.

**D10. Resize Table to Selection does nothing, with no notice** (table A1:F9, selection A1:F8).

**D11. Filter This Column sometimes opens no value list** (first try after sorting: nothing for 8 s).

**D12. A selection made in the name box does not make the grid the active window.** Right after opening, select by name box, then run Bold or Insert Rows: "Select the cells ... first".

**D13. Remove Duplicates opens with the notice "The worksheet changed meanwhile; nothing was changed."**

**D14. Right-click on a cell showed no context menu** (one observation after 0.8 s; to be confirmed by the queued view group).

**D15. Labels and forms.** Double ellipsis ("Insert PivotTable……", "Go To Special……", "Charts and Pictures……", "Sparklines……", German alike); "…" on commands that ask nothing (Insert Shape, Delete PivotTable); Paste in the Edit category asks "Position x y z" and "Anchoring"; Cmd+O and Cmd+S are each listed for two entries of the File menu.

## Measurements

- Open of the 12-row workbook: 13 to 17 s in a fresh browser, 4 to 6 s afterwards.
- Page JS heap: 53 to 110 MiB after open, 45 to 190 MiB at group end. Browser processes (all, resident): 1.3 to 2.0 GB after open, 0.8 to 2.8 GB at end; 2.8 GB after eight saves in one session.
- A reload kept the typed cells.

## Scripts

`site-publisher-1224/command-audit.ts`, `command-audit-kit.ts`, `command-audit-cases.ts`, `command-audit-extras.ts`, `command-audit-probe.ts`, `command-audit-discover.ts`, `command-audit-book.ts`, `command-audit-book.py`, `command-audit-check.py`. Raw rows and screenshots: `🗑️generated/command-audit/` (`results.jsonl`); keep it until the parked groups have run. Known harness faults in the first runs: the structure group ran on the format group's workbook (D5), and the first command of a group was refused (D12); both are worked around in the current scripts.
