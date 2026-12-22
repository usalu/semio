# XLSX editor: what a user can and cannot do, and a build plan

2026-12-22. Static, read-only audit of the source. Nothing was compiled, run or clicked; no code changed. "Works" means the whole path (input → command → mutation → inverse → view → save) is present in the source, not that it was observed. The last recorded live journey (`live-journey.md`) covered cell edit, array formula, sheet operations, Source apply and save on an older tree.

**Effective source** = `Z/stage-full/tree` where it has the file, else live. Evidence marked `*` is from `stage-full` and is **not landed and not compiled** (bulk paste/cut, localized clipboard, number formats, viewer formatting, formula chains). The live tree has less.

## Path keys

`B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`; `R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`

| Key | File |
| --- | --- |
| E | `B/✏️editor/🦀️.rs` |
| G | `B/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs` |
| C | `B/✏️editor/📋️clipboard/🦀️.rs` |
| Cmd | `B/✏️editor/🎮️commands/🦀️.rs` |
| Wb | `B/✏️editor/🎮️commands/workbook.rs` |
| Rules | `B/✏️editor/🧭️edit-rules/🦀️.rs` |
| Nav | `B/📌️worksheet-pin/🪟️windows.rs` |
| M | `B/🧬️schema/🧬️mutations/🦀️.rs` |
| Rec | `B/🧬️schema/🧬️mutations/🧮️recalculation/🦀️.rs` |
| Can | `B/🧬️schema/🧬️mutations/🧭️canonical-edit/🦀️.rs` |
| Ref | `B/🧬️schema/🧮️calculation/📋️shared-formula/🦀️.rs` |
| Kit | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📊️table/🦀️.rs` |
| Tbl | `R/🗣️Interpreter/🧱️node-tree/🟦️.tsx` |
| In | `R/🗣️Interpreter/✍️input-views/🟦️.tsx` |
| Keys | `R/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts` |
| Shell | `R/🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx` |

## The whole editing surface

- Editor commands: `set-cell`, `set-array-formula`, `create-array-formula`, `add-/rename-/move-/remove-worksheet`, `set-worksheet-pin` (Cmd:8-18, E:751*), plus framework clipboard (E:780*), undo/redo and the raw XML Details/Source windows (Rules:1-12).
- 25 mutation variants (M:157-230*): sheets, cells (single and bulk), arrays, shared strings, OPC entries, calc properties. **None** for rows, columns, styles, merges, panes, names, filters, validation, formatting rules, comments, links, drawings, protection or page setup.
- The grid renders value text only: column letters, rows, inputs (G:87-172, Kit:78-112).

## Capabilities

Verdict: ✅ works, ◐ partial (missing link named), ❌ missing.

### Cells, entry, selection

| Capability | | State and missing link | Evidence |
| --- | --- | --- | --- |
| Edit a cell (undo, save) | ✅ | Revision-guarded set/insert/remove; commits on Enter or blur | E:690*, G:147-161, In:329-339 |
| Entry kinds | ◐ | Number (locale decimal only), boolean, text, `'` literal, `=`formula, empty. **No date, time, %, currency, thousands separator or error literal** (they become text) | E:190* |
| Excel-like keys | ◐ | Arrows move rows even while typing, left/right at caret edge; Enter commits and **stays**; no F2, no edit/select mode, no Ctrl+arrow data jumps, no Delete-clears-range | Tbl:520-560, In:329-339 |
| Go to cell / name box / formula bar | ❌ | None. The formula is visible only inside the focused cell | G:87-172 |
| Row numbers | ❌ | Header has only column letters; there is no row-header cell. Row number appears in the cell's accessible name | Tbl:619-634, G:145 |
| Reach any cell | ◐ | Extent is used range + 50 rows / + 10 columns; 8 columns by default, 16 max per slice | G:57-65, Kit:118-121 |
| Range selection | ◐ | Click, Shift, Ctrl, mouse drag, Shift+arrows. Rectangle holds only materialised cells plus both ends. No row/column/all headers | Tbl:462-482, 705-712; `📊️table-window/🟦️.ts` `tablePickRectangleV1` |
| Copy / cut / paste | ◐* | Typed packet + TSV, relative formula shift, 16,384 cells. **With a cell input focused (the normal state after a click) the app chords are suppressed**, so Ctrl+C/X/V act on input text (inferred from routing; not tried). No formats in the packet; one copied cell is not tiled over a selection; disjoint selections refused | C:26*, 267*, 562*; Keys:54-57; Shell:63 |
| Cut as move | ❌ | Cut+paste shifts formulas like a copy; referrers are not re-pointed (Excel keeps the formula and updates referrers) | C:584-594* |
| Fill handle, series, Ctrl+D/R | ❌ | None | M:157-230* |
| Undo / redo | ✅ | Framework history, concrete inverses; chord yields from a clean cell field | Keys:25-31 |
| Status sum / average / count | ❌ | Status shows only the row/column window | Tbl:735 |

### Structure and view

| Capability | | State | Evidence |
| --- | --- | --- | --- |
| Insert / delete rows and columns | ❌ | No mutation or command. `insert-cell`/`remove-cell` do not shift neighbours | M:157-230* |
| Move, resize, hide, group rows/columns | ❌ | Fixed pixel column width; `<cols>`, row height, hidden and outline are not read | `📊️table-window/🟦️.ts` `tableWindowColumnTemplate` |
| Merge / unmerge | ❌ | Merges not drawn; covered cells are editable. Only array creation checks them | G:87-172, E `ARRAY_CREATE_UNAVAILABLE` |
| Freeze panes | ❌ | Only the column-letter header is sticky | Tbl:619 |
| Split view | ◐ | A second Worksheet window with its own pin scrolls independently; no split of one grid | Nav:25-33, E:777* |
| Zoom | ❌ | None for the grid | |
| Sort | ❌ | None | |
| AutoFilter, tables (ListObjects) | ❌ | Parts preserved, not read. Typing below a table does not extend it | no `autoFilter`/`tableParts` in editor or schema |
| Find and replace | ❌ | None | E:751* |

### Formatting and rules

| Capability | | State | Evidence |
| --- | --- | --- | --- |
| Number format display | ◐* | Built-ins and custom date/time masks; custom numeric masks (`0.000`, `"USD "0.00`) show the raw number | G:126-160*, `number-format/display.rs*:10-20` |
| Number format picker | ❌ | No style mutation | M |
| Font, fill, border, alignment, wrap | ❌ | Neither drawn nor editable; a cell keeps its style index through edits | G:152-164, E:690* |
| Cell styles, themes | ❌ | Preserved only | |
| Conditional formatting | ❌ | Preserved, not evaluated or drawn | |
| Data validation | ❌ | Preserved, **not enforced** | |
| Protection | ❌ | `sheetProtection` / `workbookProtection` **ignored: protected sheets are editable** | no reference in editor or schema |
| Named ranges | ◐ | Formulas evaluate them; no UI to list, create or edit | Rec:120-121 |

### Sheets and formulas

| Capability | | State | Evidence |
| --- | --- | --- | --- |
| Add, rename, reorder, remove sheet | ✅ | Navigator buttons and palette, name rules, last-sheet guard, inverses | Wb:14-104, Nav:39-189 |
| Duplicate, hide/unhide, tab colour | ❌ | Hidden sheets are listed like visible ones (inferred: index reads no `state`) | Nav:61-77 |
| Calculation | ✅ | 487 function names; scalar caches recalculated after edits, else `fullCalcOnLoad` | Rec:113-183, `🎛️functions/🔣️.json` |
| Autocomplete, signature help | ✅ | English names; German parameter labels | In:362-386, `✍️input-views/formula-signature.ts` |
| Draft result preview | ◐ | Numeric literals and ranges only | E:286-300*, `B/✏️editor/🔍️draft-reference.rs` |
| Localized formulas | ❌ | German names (`SUMME`), `;` and decimal comma are stored verbatim | E:201*, 222-232* |
| Formula validation on entry | ❌ | Any text after `=` is stored; `set-cell` never calls the parser. A malformed or localized formula is likely to make Excel reject the file (inferred) | E:201*, only caller of `parse_formula`: `automatic-spill.rs:29` |
| Point mode, reference highlighting, F4 | ❌ | None | In:325-386 |
| Error display | ◐ | Shows cached `#DIV/0!` etc. No explanation | E:160* |
| Trace precedents / dependents | ❌ | None | |
| Array (CSE) formulas | ◐ | Create through tool `a` + selection, edit at anchor. No resize or delete except cutting the full range | G:175-201, E:605-616* |
| Spill formulas | ◐ | Automatic for dynamic expressions, `#SPILL!`. Editing refused when old spill > 64 cells; typing empty on a multi-cell anchor is refused | `automatic-spill.rs:44-95`, E:626-633* |

### Objects, output, platform

| Capability | | State | Evidence |
| --- | --- | --- | --- |
| Comments, notes, threads | ❌ | Preserved, invisible | |
| Hyperlinks | ❌ | Preserved, not shown or followed | |
| Images, shapes, charts | ❌ | Preserved, invisible | |
| Pivot tables | ❌ | Preserved; caches not refreshed | |
| Print settings, page layout | ❌ | Preserved, no UI | |
| CSV / TSV file import and export | ❌ | Only clipboard TSV. The only composer reads XLSX/ZIP | `B/🚪️io/🦀️.rs:30-73` |
| PDF export | ❌ | No converter | same |
| Open / save `.xlsx` | ✅ | Lossless OPC: XML parts as trees, binary parts verbatim | `B/🧬️schema/📸️snapshot/🦀️.rs`, `B/🚪️io/📤️export/🧵️serializers/🦀️.rs:9-17` |
| `.xlsm`, `.xltx`, `.xls`, encrypted | ❌ refused | Only the `sheet.main+xml` workbook type; non-ZIP fails. Over 16 MiB refused by the paged source | `🗣️vocabulary/🦀️.rs:92-97`, `📥️import/🔁️controlled/🦀️.rs:19,78` |
| Read-only viewer | ✅* | Formatted values and results | `B/👁️viewer` |
| Keyboard shortcuts | ◐ | Framework chords and tools `v`/`a` (suppressed while in a cell). No spreadsheet shortcuts | `B/✏️editor/🎭️modes/✏️edit/🦀️.rs:24-28` |
| Screen readers | ◐ | `role=grid`, row/column counts and indices, `aria-selected`, combobox for formulas. No row headers, no selection announcement. Not tested with a reader | Tbl:603-735, In:430-440 |
| Touch | ◐ | Tap and type. Range drag uses mouse events only; no long-press menu (inferred) | Tbl:693-712 |
| Multi-user | ◐ | Peer selections broadcast; stale cell revision is refused with a fault. Bulk ops conflict on the whole sheet; sheet and shared-string ops declare no conflict target. Not exercised with two users | C `install_interaction`, E:697-716*, M `conflict_path` |
| en / de | ✅ | Labels and fault texts present in both; clipboard locale* reaches paste. Clipboard fault texts are passed `None` locale in places (`xlsx_partial_array_fault(None)` in C) | E:95-108*, Rules:64-90, C:430* |
| Progress and cancel | ◐ | Activity tab for operations; a plain edit clones and recalculates synchronously (cost unmeasured) | `📶️activity/🦀️.rs` |

## Reference rewriting

| Operation | Cell formulas | Array formulas | Defined names | CF / DV / charts / links |
| --- | --- | --- | --- | --- |
| Sheet rename | rewritten | rewritten | **not rewritten** (broken names) | not rewritten |
| Sheet remove | `#REF!`, 3-D endpoints shrink | same | `localSheetId` rebased, names of that sheet dropped; **global names keep the dead sheet text** | not rewritten |
| Sheet move | 3-D ranges adjusted | same | `localSheetId` rebased | charts unaffected; 3-D text not rewritten |
| Sheet insert | none needed | | `localSheetId` rebased | |
| Row / column insert, delete, move | operation does not exist; no rewriter exists either (`translate_formula` only offsets copies) | | | |

Evidence: Rec:236-264 (iterates `workbook.sheets[].cells` only), Rec:291-322, Can:1272-1283 (rename changes only the `name` attribute), `🗣️vocabulary/📑️sheet-metadata/🦀️.rs:14-78`, Ref:23, Ref:175-189.

## Parts the editor does not understand

Preserved. The snapshot is the OPC package plus every XML part as a tree; edits are sparse node diffs, so unknown elements and binary parts survive. Refusal applies only to whole files (above), to Details-window edits of unmodelled nodes (Rules:12), and to partial array edits. The risk of preservation is **staleness**: `calcChain`, table column names, chart caches, pivot caches, CF/DV ranges are never updated. Whether Excel complains after removing a formula cell or renaming a table header cell is inferred, not tested.

## Build plan

Size: S < 300 changed lines, M 300-1000, L 1000-3000, XL > 3000 (including tests and fixtures). Lane = file ownership; slices in different lanes can be built at the same time.

**P0 (coordinator, not ranked):** compile and land `stage-full` (bulk paste, localized clipboard, number formats, formula chains). Everything below starts from it.

**Shared choke points.** Every new mutation or command touches `E`, `Cmd`, `M` (+ `.ts`, `.proto`, `.graphql`, `.json`, text codec, oracle manifest) and the Strict/Transitional editors. So each slice delivers its leaf mutation crates and planner in **new files**, and one integrator applies the registration arms. Without that, no two mutation slices are disjoint.

| Lane | Owns |
| --- | --- |
| UI | Tbl, `📊️table-window/🟦️.ts`, Kit, UI contract table component, wgpu twin |
| IN | In and its helpers (formula text editing) |
| REF | Ref and a new reference-rewrite module, Rec, `📑️sheet-metadata` |
| ENTRY | parse/render functions in E (split into their own file first), number-format inference |
| STRUCT | new row/column mutation crates |
| STYLE | new style mutation and projection crates, G |
| DATA | new sort/filter/find crates |
| IO | new CSV/TSV/PDF codec directories |

### Top ten (ranked by daily need)

| # | Slice (smallest complete) | Lane / files | Needs | Size |
| --- | --- | --- | --- | --- |
| 1 | **Spreadsheet keyboard and selection**: select vs edit mode, typing replaces, F2, Enter/Tab move, Ctrl+arrows, Delete clears the range (existing `ClearCells`), Ctrl+C/X/V/A act on cells | UI, IN, Keys; one `clear` command (registration) | P0 | L |
| 2 | **Grid chrome**: row headers, name box with go-to, formula bar, reach any address, selection sum/average/count | UI (same owner as 1, or after it), G | 1 | M |
| 3 | **Data safety**: validate formulas on entry, accept German names/`;`/decimal comma and store canonical; rewrite defined names on sheet rename/remove; refuse edits to locked cells; cut moves instead of copies | REF (names), ENTRY (formulas, protection), C (cut) | P0 | M |
| 4 | **Insert / delete rows and columns** with rewriting of cell, array, shared and defined-name references, merges, CF, DV, tables, autofilter, hyperlinks, comments; inverse restores exactly | STRUCT + REF; row/column header menu in UI | 2, REF part of 3 | XL |
| 5 | **Typed entry**: dates, times, percent, currency, thousands in en/de, applying the matching number format | ENTRY; needs the style write of 7 | P0, 7a | M |
| 6 | **Column width, row height, hide/unhide, merge/unmerge, freeze panes**: read, draw, edit | UI (contract: sizes, spans, frozen counts), STRUCT crates for `cols`/`row`/`mergeCells`/`pane` | 2 | L |
| 7 | **Cell formatting**: 7a style write mutation (`styles.xml` xf interning) + number format picker; 7b draw and set font, fill, border, alignment, wrap | STYLE, G; UI contract for cell appearance | 7a: P0; 7b: 6's contract | L + L |
| 8 | **Fill**: Ctrl+D/R, fill handle, number/date/weekday series, tile paste over a selection | new fill planner (reuses `translate_formula`, bulk mutations); handle in UI | 1, 2 | M |
| 9 | **Find and replace** (values and formulas, sheet or workbook, cancellable) | DATA; a small panel; `ReplaceCells` | 2 (go-to) | M |
| 10 | **Sort and AutoFilter** (selection or table; filter hides rows) | DATA; header buttons in UI | 6 (hidden rows), REF | L |

### Following

| # | Slice | Lane | Needs | Size |
| --- | --- | --- | --- | --- |
| 11 | CSV/TSV import and export with delimiter, encoding, locale | IO (fully disjoint) | P0 | M |
| 12 | Point mode, reference highlighting, F4 | IN, UI | 1 | M |
| 13 | Paste formats / values only / transpose | C | 7a | M |
| 14 | Sheet duplicate, hide, tab colour | Nav, Wb, new mutations | none | S |
| 15 | Custom numeric masks in display | `number-format` (disjoint) | P0 | M |
| 16 | Data validation: enforce, drop-down list, edit | DATA, UI | 3 | L |
| 17 | Conditional formatting: draw, then edit | STYLE | 7b | L |
| 18 | Names manager | REF, small panel | 3 | S |
| 19 | Tables: create, auto-extend, header sync, structured references | DATA, REF | 4, 10 | L |
| 20 | Comments/notes and hyperlinks | new crates, UI marker | 2 | M |
| 21 | Images and charts: draw, then insert/move | new drawing lane, UI overlay | 6 | XL |
| 22 | Error explanation and precedent tracing | calculation, UI | 2 | M |
| 23 | PDF export, print area and page setup | IO | 6, 7b | L |
| 24 | Touch selection handles, screen-reader announcements | UI | 1 | M |
| 25 | Concurrency: row/column-level bulk conflict targets, targets for sheet ops, two-user laws | M `history_target` | P0 | M |
| 26 | Pivot tables: show cached, then refresh and create | new lane | 19 | XL |
| 27 | Large sheets (> 16 MiB, scroll cost); `.xlsm` open with macros preserved | IO, inferences | none | M + S |

### What can run at once

- **Wave 1:** slice 1+2 (UI, IN), slice 3 (REF, ENTRY), slice 11 (IO), slice 15 (number-format), slice 7a (STYLE).
- **Wave 2:** slice 4 (STRUCT, REF), 5 (ENTRY), 8 (fill), 9 (DATA), 12 (IN). Then 6 and 7b one after the other, since both change the table contract.
- Never two agents on Tbl/Kit/UI contract at once. Split Tbl's `TableView` (currently about 350 lines inside the 800-line interpreter) into its own folder first to reduce collisions.

Each slice needs, per CLAUDE.md: a language-neutral fixture, a third-party oracle (openpyxl or LibreOffice for structure, styles and rewriting), en and de texts, undo equality of the whole snapshot, and a browser journey step.

## Limits of this audit

Not read: the TypeScript mirrors, the wgpu renderer's table, SQLite export, agent (MCP) paths, Strict/Transitional editor bodies beyond their command and clipboard wiring, and the ticket's large-workbook performance notes. "Preserved" is from the snapshot and serializer design, not from a fresh round trip.
