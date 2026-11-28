# XLSX Editor Feature Coverage Matrix (2026-11-27)

Sources reconciled: editor manifest `✏️s/…/📕️xlsx/…/🧱️base/✏️editor/🦀️.rs`, edit rules `🧬️mutations/🧭️edit-rules/🦀️.rs`, calculation `🧬️schema/🧮️calculation/🦀️.rs`, hub catalog actions (`🌎️hub/🧩️compositions/🗄️stdio/…/🔣️.json`), artifact definition `📕️xlsx/📜️artifact-definition.json`, acceptance row `🧪️tests/🎯️artifact-acceptance/🧫️fixtures/🔣️.json`, goal `RUNNING-XLSX`, earlier reports in this ticket.

Scope decision: the product surface is (a) the A1 grid with sheet tree and typed cell entry, (b) the Details pane that edits the workbook's XML parts (cell nodes incl. style index, shared strings, sheet insert/rename/remove, relationships, content types), (c) the generic shell actions Open File, Save File, Export Document, Undo/Redo, reopen from the local catalog. Out of scope (not exposed anywhere in the product): style/number-format editors, row/column insert/delete, sort, freeze, charts, comments, clipboard (shell declares `mod+c/v` but no xlsx handler exists), recalculation-on-open (caches are preserved on open; recomputed on every edit), functions outside the 19 implemented ones (`#NAME?`).

Status (updated 2026-11-28 from `e2e-journey.ts`/`e2e-features.ts` en+de, see claude-e2e-gaps-2026-11-28.md). Status legend: PASS (end-to-end evidence through the browser app plus third-party oracle where relevant), FAIL, OPEN (not yet run).

| # | Feature | Expected behavior | Entry point | Status | Evidence |
|---|---|---|---|---|---|
| F1 | Open natural .xlsx (Transitional) | Picker open spawns the transitional editor; grid shows values | Actions rail Open File | PASS | journey open, render:values (en, de) |
| F2 | Open Strict workbook | Strict editor shows values | Open File | PASS | features open:strict + Strict edit/save/oracle (gaps run 2026-11-28) |
| F3 | Refuse malformed / foreign file | Localized refusal notice, document unchanged | Open File | PASS | refuse:Broken/Foreign with open document unchanged (2→2 windows, 35→35 cells) |
| F4 | Render values and types | text, number, boolean, formula text, inline/shared strings | grid | PASS | journey render:values/sheets, features render:shared-string |
| F5 | Sheet tree / switch sheets | one item per sheet; selecting shows its grid | sheet tree | PASS | journey render:sheets, features sheet:rename |
| F6 | Edit cell: number | typed number stored as `n` | grid input | PASS | journey edit:Data!B3 + saved:types n |
| F7 | Edit cell: boolean | `true`/`TRUE` stored as `b` | grid input | PASS | journey C3, features D1 TRUE→b |
| F8 | Edit cell: text, leading-zero `'007` | stored as string `007` | grid input | PASS | journey A6, features D3 "007"/s |
| F9 | Edit cell: formula | `=expr` stored as `<f>`, cache computed | grid input | PASS | journey B5 + saved:formulas, cache 160.05 |
| F10 | Insert into vacant cell / clear cell | vacancy insert; clearing removes unstyled cell | grid input | PASS | journey E5 insert/clear; saved XML has no <c r="E5"> (also after resave) |
| F11 | Recalculation of dependents | dependent caches updated in same command | grid edit | PASS | Details shows recomputed B1/B2/C1/F1 before save; saved caches |
| F12 | Cross-sheet formulas | `=SUM(Data!B2:B3)` evaluates | grid edit | PASS | Summary!B1, C16 =Other!A1*2 |
| F13 | Formula error values | `#DIV/0!`, `#NAME?`, `#REF!` cached | grid edit | PASS | #DIV/0!, #NAME?, #REF! (literal and removed sheet) displayed + cached, matches `formulas` |
| F14 | Supported function set vs third-party oracle | 19 functions + operators match `formulas` lib | native fixture + browser | PASS | all 19 functions + all operators; 43 cells agree with `formulas` recalculation |
| F15 | German locale entry/display | `1,5` → 1.5; displayed `1,5` | grid (de) | PASS | de 1,5→1.5/n, 0,1 |
| F16 | Undo / Redo | revert and reapply edit + caches | rail / `mod+z` | PASS | rail undo/redo and Meta+z / Meta+Shift+z, two steps, dependent caches checked |
| F17 | Cell style change (details) | `s` attribute edit → bold/number format | Details pane | PASS | bold (s 2→3), 0.00 (s 5), 0% (s 4) confirmed by openpyxl after save/resave |
| F18 | Sheet rename (details) | tree + formulas follow rename | Details pane | PASS | Other→Other Data rewrites C16 reference; saved |
| F19 | Sheet insert / remove (details) | new empty sheet; removal | rail insert/removeSnapshotValue | PASS | insert empty sheet persisted; removal persisted |
| F20 | Shared strings edit (details) | `<si>` edit changes referencing cells | Details pane | PASS | xmlParts shared string edit → E1 |
| F21 | Save File (download .xlsx) | original name; valid package; values/types/formulas/styles/merges/widths preserved | Save File | PASS | Budget.xlsx download, values/types/formulas/styles/merges/widths |
| F22 | Reopen from local catalog | edits persist | catalog button | PASS | reopen:open/grid/sheets |
| F23 | Reload + reopen | edits persist across reload | page reload | PASS | reload-reopen:open/grid/sheets |
| F24 | Export Document archive | archive download, no failure, also after window close | Export Document | PASS | .semio-archive (~24 KB, version 1, payload marker); after close shell.documentTransfer.no-document |
| F25 | Shared formulas in imported files | dependents display/evaluate translated formula | open | PASS | shared-formula:display + saved:shared-formulas |
| F26 | Preservation of untouched formatting | fills, fonts, numFmts, merges, widths survive save | Save File | PASS | fill FFFFE699, merge D1:E1, widths A=18 B=14 survive save/resave |
| F27 | Third-party independent open of saved file | openpyxl + `formulas` recalculation agree | oracle | PASS | openpyxl + `formulas` agree on saved file |

## Defects found and fixed
(filled as work lands)

## Reproducible checks
(filled as work lands)


## Open (2026-11-28)
- D1: sheets with more than ~32 used rows make the editor tree remount every ~150 ms (claude-d1-large-sheet-flicker.md).
- Native gates rs-test, rs-sqlite, ts-check, ts-test and the artifact-acceptance contract test: blocked by infrastructure faults (overlay node_modules hijack, orphaned warden suspensions, registry descriptor label), fixes in progress.
