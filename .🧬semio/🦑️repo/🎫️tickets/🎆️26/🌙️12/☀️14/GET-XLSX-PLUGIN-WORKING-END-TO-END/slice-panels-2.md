# 🧩️ Panels 2: threaded comments, conditional formatting, charts, small screens (2026-12-23)

Source stage `scratchpad/feat-panels` (`tree/`, `base/`, `sha256.txt`, `registration.md`), layered over `next/a/tree` over live. **No Cargo, no
typecheck, no DOM test, no browser, no device, Excel not tried.** Closes gaps 5 to 8 of this task (verdict rows 8, 12, 13 and the threshold editing of row 2).

## Built

| Area | Behaviour |
| --- | --- |
| Threaded comments | new thread, reply, edit own, resolve, reopen, delete reply (own) and thread; author from the session identity, else `Author`/`Autor`; time from the host clock in UTC, else absent; threadedComment, persons, legacy comments and VML parts; `mod+shift+f2`; new notes now have an author |
| Conditional formatting | 2 or 3 stops, thresholds min, max, number, percent, percentile, formula, colours, bar only, icon only, reverse, bar direction and axis (x14 extension), existing stop-if-true and order; editing a stored rule keeps thresholds, theme colours and further attributes (before, a stored scale was rebuilt from the first preset) |
| Charts | axis minimum, maximum, major and minor unit, titles, number format, gridlines, series name, values range, colour, order, secondary axis with bounds and title, data labels; live preview of the selected chart in the grid; a change of type, grouping or series keeps every setting the new type holds, with series followed by identity (index, values, name cell, first cell, name), never by position; undo restores the parts; other chart types are kept and say so |
| Small screens | below 600 px grid width the view tools are an overflow menu and the name box narrows; with a coarse pointer rows, header and controls are at least 44 px and handles have 44 px hit areas; long press sends `contextmenu`; the edited cell scrolls above the on-screen keyboard; grid is a tab stop when its active cell is not rendered; touch handles are no longer clipped |

Every confirmation is one mutation (comments reuse `set-annotation`, rules `set-sheet-rules`, charts `set-sheet-drawing`), inverse by package diff.

## Second round

| Item | Result |
| --- | --- |
| Chart type change | groups, series and axes continue the stored ones; dropped only what the schema of the new type cannot hold (trend line also when stacked, label positions it cannot show); pie keeps all series |
| Data bars | axis none, automatic or middle, negative bars in their colour, right to left, gradient or solid (new form field) in grid, viewer and PDF; new bars carry the x14 extension |
| Touch resize | 44 px grip inside the header that closes a selection of whole columns or rows, so no neighbour is covered; columns and rows at least 44 px |
| Panels at 375 and 768 px | one region that scrolls on its own; rows wrap; with a narrow or touch grid the grid keeps at least 55 % of the window |
| `planning.rs` | current constructors for the array, table and note leaves; other calls checked against signatures by reading |
| Review | two borrow errors found and fixed (scrutinee borrow in the series rename, mutable and shared borrow in `definition`); tags and opcodes do not collide |

## Run

- Python (`.venv/bin/python -I`): `🧵️threads.py` (9 steps, 5 times), `🧵️visuals.py` (4 rules), `🧵️axes.py`, `🧵️refit.py` (8 chart changes, from openpyxl's series schema), `🧵️bars.py` (54 positions); existing annotate, rules, sheet-rules and drawing
  oracles from the stage A.
- `bun test` on a scratch copy of `cell-grid`: compact, figures, geometry, fill, data-window, rules: 109 pass.
- `rustfmt` parses all staged Rust; Bun transpiles the staged TS and TSX; JSON parses.

## Not run or not verified

- All Rust, including the new laws (thread fixture, threshold round trip, data bar direction and position, chart read, edit and type change). Types,
  borrows, visibility and matches by reading only; this is not a compile.
- Panel and grid layout at 375 and 768 px: derived from the source, not rendered or measured. Wrapped shared-border rows were not seen.
- TypeScript typecheck, DOM tests, browser, touch device, screen reader, Excel opening the written parts.
- openpyxl has not read a file written by this editor.
- ARIA check was by reading the source only.

## Limits

- Data bar borders and the axis colour of the file are not drawn (the axis takes the text colour in the grid, black in PDF); the PDF fade is eight steps.
- A series that no identity links to a stored one starts without settings. The chart preview draws major units, not minor.
- Group settings only one type has (gap width, overlap, hole size) are not carried to another type.
- The panel lists the first comment and the last five replies; comments over 512 bytes are read-only. Mentions are dropped from an edited comment.
- Cut and paste does not move threads (sort, insert and delete do).
- Long press opens the app menu only with the `feat-figures` menu, else the tools menu.
- On touch a resize grip shows only for a header that closes a selection of whole lines.
- wgpu has no cell grid.

## Targets

- `cargo test -p semio-s-artifact-stdio-xlsx-base-annotations -p semio-s-artifact-stdio-xlsx-base-rules -p semio-s-artifact-stdio-xlsx-base-drawing-panels`
- `cargo test -p semio-s-artifact-stdio-xlsx-base-sheet-annotations -p semio-s-artifact-stdio-xlsx-base-drawings`
- `cargo test -p semio-s-artifact-stdio-xlsx-base` (`--test editor_laws --test mutation_laws`)
- `cargo check` of `-xlsx-base-mutations`, `-commands`, `-grid-window`, `-strict`, `-transitional`, `-xlsx-base-print`
- `cargo test -p semio-plugin-window-kits -p semio-plugin-window-kits-rich` (`data_grid_laws`)
- `cargo test -p semio-s-artifact-stdio-xlsx-base` performance laws (`planning`)
- `bun test` of `cell-grid/📱️compact/compact.test.ts` and `🖼️figures/figures.test.ts`; `@semio-tech/framework-renderer-react:test` and typecheck of it and `@semio-tech/ui-react`

## Third round: review findings 17, 19, minors and the multi-area anchor (edited in `features-large/tree`)

| Item | Fix | Law (fails without the fix) | Python check |
| --- | --- | --- | --- |
| 19 | one set of positions for all series and the categories (ends, each series' lowest, highest, first gap; stacked sum extremes); line and area points state their value on hover | `every_series_and_the_categories_are_drawn_at_the_positions_the_oracle_names`, figures test "chart values on hover" | `🧵️positions.py` |
| 17 | `cell_rules::{Comparand, comparand, excel_order}`: numbers < texts < logicals, blank as the empty value of the other side, errors never match; rules and validation bounds use it; reversed between bounds are swapped; a blank validation bound with ignore blank accepts | `comparisons_follow_the_type_order_...`, `a_validation_bound_that_is_a_text_orders_above_every_number` | `🧵️order.py` (56 comparisons, 12 values) |
| Hidden rows | `plotVisOnly` (default on) leaves hidden rows and columns out of grid, preview and PDF | `a_chart_leaves_out_the_points_of_hidden_rows` | `🧵️positions.py` (`hidden.json`) |
| 200,000 cells | only cells of rule areas are enumerated; print prepares the printed rows and columns in one pass (`Highlights::over`), the grid keeps its per-window limit | `a_whole_sheet_is_prepared_...`, `a_cell_far_down_the_sheet_prepares_only_the_cells_of_the_rule_areas` | none |
| Multi-area anchor | one `rule_anchor` (reference-transform) for evaluator and line edits: the first cell, column before row, of the areas' first cells | `a_rule_over_several_areas_is_respelled_for_the_anchor_the_evaluator_reads` | `🧵️rule-anchor.py`; sheet-rules oracle updated |

After re-check: the first 200,000 fix walked the whole extent repeatedly and was replaced. A blank validation bound is now recognised through the
referenced values (a blank reference calculates to 0); law `a_blank_referenced_bound_allows_any_entry_only_while_blanks_are_ignored`.

Anchor evidence: LibreOffice `ScRangeList::GetTopLeftCorner` takes the smallest area start in (column, row) order
(`oox/source/xls/condformatbuffer.cxx`, read 2026-12-23). openpyxl has no behaviour here. No ECMA-376 or MS-OI29500 text was found that
decides a multi-area `sqref`; [MS-XLS] CondFmt stores the bounding range, which differs only when no area starts in its top left corner.
Excel was not tried.

Run: the Python checks above and the earlier rules, visual, bar, chart oracles; 110 `bun` tests on a scratch copy of `cell-grid`; rustfmt
parse of the edited Rust. No Rust compiled.

## Failures of laws-m3.log (-base lib and editor laws)

Changed in features-large/tree. Nothing was compiled or run in Rust.

Code defects:
- Built-in date formats 14 and 22 ignored German: now `22.12.2026` / `22.12.2026 09:00` (display.rs; fixture column `de`, TS law against Intl). English keeps `12-22-26`.
- A grid of a duplicate sheet name could bind the second part under the first part's address: sheet-index now refuses "worksheet part identity mismatch".
- A conditional-format operand that refers to an empty cell calculated to 0 and missed blank text and FALSE: it is now compared as blank (highlights.rs; base-rules order law).
- Input labels missing in set-row-filter, restore-data-region (parts and lines hidden), set-calculated-column, set-sheet-drawing, change-pivot-table.

Laws brought to the current shape:
- Copy and cut of a volatile formula show the date in en and de and carry 46378.
- A vacant cell offers its content revision; an entry at it is saved (calamine).
- Entries end in a result-free update-formula-results registration (intended, confirmed by ab4936945e236b760); saved values are read back.
- Recalculated caches travel as formula results.
- A neighbour insertion keeps a blank address valid; content invalidates it.
- Export stores the result of every formula that lacks one.
- RANDARRAY: without a host reading a notice and no mutation; with one a saved array in range.

Open:
- quick::history_edits_end_to_end (insert-cell, no drafted value accepted): cause not found by reading. It appeared with the line-identity cell address. Labels, the index entry of cell-address.json and the insert plan show nothing wrong. The law reports no reason; `editor.refused` or the blocked review after drafting `/value/value = 43` needs to be printed in a run.
- Not mine: shell archive laws and examples::demo (a2c83bf4ec7dd7a44).

## Large pictures (features-large/tree; no Rust compiled or run)

Done:
- `insert-picture-file` is declared as a file action (`FILE_ACTIONS`, hidden `fileAccept`/`fileMediaType`/`fileMaximumBytes`): the file arrives in pieces, with the shell's progress and cancel. The request carries sheet, cell, language and the replaced picture.
- PNG, JPEG, GIF, BMP, TIFF, SVG up to 16 MiB, judged by content; cut files, more than 40 megapixels and unknown content are refused with en/de notices.
- "Insert Picture…" and "Replace Picture…" in the grid menu; replace is one gesture (delete and insert at the same anchor).
- Laws: `🖼️drawings/🧪️tests/picture.rs` (content verdicts, 5 MB bitmap in pieces as one gesture, replace, refusals) with `🧵️pictures.py` (Pillow and openpyxl; 5.5 MiB photo generated in memory). openpyxl has not read a workbook our code wrote. No bun law: no TypeScript changed.

Open:
- Other users: the picture bytes are still base64 inside `SetSheetDrawing.data`. One operation syncs up to 252 KiB and one edit up to 960 KiB, so by these limits a larger picture cannot reach other users (read from source, not tried). It needs media parts that name blobs (snapshot model, store, export).
- Drop on the grid and paste of a clipboard picture: the framework's media and drop ports hand the file reader no sheet or cell (paste gives surface coordinates, drop nothing). Not declared.
- Display: a picture whose data URL exceeds 4 MiB (about 3 MB) and every TIFF show no image in the grid; no scaled preview or off-thread decode.
- Native (wgpu) shell: whether it takes the file route is unchecked.

## Drop, paste, display, reduced copy (features-large/tree; no Rust compiled or run)

Built:
- Neutral file target `{scope, row, column}`: the cell grid marks its root (`data-file-target*`), the shell adds `target` and `locale` to the file request of a drop or paste. Line identities are derived by the guest from the snapshot; the grid does not know them.
- `insert-picture-file` declares the media-clipboard and file-drop ports and `clipboardPrecedence: text` (text wins; "Paste Picture (Paste Special)" in the cell menu sends `mediaOnly`). Rust twin of the media route updated.
- Reduced copy: over `picture::SYNCED_BYTES` the shell makes a JPEG/PNG copy (PNG/JPEG/GIF/BMP only; EXIF orientation applied, EXIF dropped; long side not below 1000 px) and asks in en/de, Insert/Cancel, "remember for this session". The shown size in the sheet is unchanged (same aspect ratio).
- Per-file `fileSeed` from the host gives each insertion its own object identity; an insertion that would exceed the workbook memory admission is refused.
- Display: long picture addresses travel as several window resources; long ones are drawn as previews decoded with createImageBitmap, cached by content and size; a picture the browser cannot decode shows a labelled frame. TIFF up to 8 megapixels is converted by the repository's TIFF and PNG codecs.

Checks: bun 33 pass in the overlay (file actions, figures, picture, file target, reduction), media route and reduction also in scratch; Python oracles (blank operand, pictures, reduction) agree; typecheck-stage.py: 37 "new" errors, none in a file of this work (the same count before and after these edits).

wgpu shell: it has no file route, no media or drop ports and no reduced copy. A picked picture is sent as a data URL in the action arguments (512 KiB cap, one import chunk, so only small pictures), and "Replace Picture" there inserts a second picture, because the command path carries no `replace`. Missing: the chunked natural-source route, the two ports, the question dialog and figure previews.

Open: `Cargo.lock` of the XLSX workspace needs the png and tiff entries; a GIF copy keeps only the first frame; openpyxl has not read a workbook written by our code; nothing was tried in a browser.
- Update: a53907d145266fcee landed the multi-operation picture in features-large; `picture::SYNCED_BYTES` (the reduce threshold) is now 700,000 bytes. Parse-checked, not compiled.

## laws-r1

- Worksheet lifecycle laws, the navigator law and both shell archive laws panicked on registration: `fault notice stdio.xlsx.drawing.data: duplicate`. Cause: the picture work chained `drawings::FAULTS` in the editor although `edit_rules` already holds them. Reverted in features-large; this broke the whole XLSX editor, not only the laws. Not rebuilt or re-run.
- `history_edit_inputs_resolve` and `history_edits_end_to_end`: the `editor_laws` binary embeds both the live and the staged `cell-address.json` (byte search), and the live one without `$defs` is registered first. Stale build; needs a rebuild with the staged files touched.
- `typed_volatile_formulas…`, `a_copy_shows…` (run again: no stored value) and `a_random_array…` (`array-create-unavailable` with a reading): cause not established; asked ab4936945e236b760 (recalculation).
- `every_chorded_command_fires_without_a_form`: told aafa010367e528522.

## Grid laws that never finished (-base lib)

Cause: the test helper `saved_entry` (mine, windows/main tests) read the saved workbook with calamine `worksheet_range`, which builds the dense rectangle of the used cells; the `worksheet-boundary` case (cells up to XFD1048576) needs about 17 billion cells. The process grew past 7 GB and paged (hence the low CPU); the three viewer laws were only starved by it, each passes alone in 0.4 s, and the other 40 finish in 5 s. No lock or process-wide budget, and no product code involved: calamine is a test dependency. Fixed with the streaming cells reader (not compiled).

## Reviewer's picture findings (features-large/tree; not compiled)

- Strict and Transitional editors now declare the same `picture::FILE_ACTIONS` and reader as base; the common editor scan (`workbook-types`, `every_xlsx_editor_admits_authored_edits`) requires it.
- A refused `insertPicture` with staged pieces now removes them and warns `mutation.picture-discarded` (laws: missing piece, worksheet gone). A refused replacement delete with an applied insert still leaves both pictures (both visible).
- A long alternative text on replace: the last piece is staged too.
- "Remember" is stored only on Insert (bun law).
- Deleting or replacing a picture whose undo operation would exceed the operation limit is refused (`stdio.xlsx.drawing.picture-undeletable`), so large pictures of loaded files cannot be deleted until media blobs land. Other paths that remove pictures (deleting a sheet) were not checked.

## Removing large pictures without losing undo (features-large/tree; not compiled)

Agreed with a53907d145266fcee: no contradiction with media blobs. The refusal (`picture-undeletable`) is gone.
- "delete" retypes the media part to `ORPHANED_MEDIA_TYPE` and keeps its bytes; the inverse restores type, relationship and anchor only. Export (whole and in turns) writes no orphan, no staged piece and no part that only removed parts name; a part an opened file carried without any name is still written. Orphans count for the workbook memory admission and stay in the document until blobs land.
- Replace: pieces, insert, then `removeReplaced`, which applies only beside its successor; a refused insert leaves the old picture.
- Sheet removal already kept the media; its undo needs no bytes (law). Line and column deletion move the anchor and keep the picture; cut, clear, paste and table conversion change cells only (read, not tried). Sheet duplication shares the media.
- Undo of an insertion still removes the bytes (its redo carries them).

## Export filter, second review (features-large/tree; not compiled)

- A part is left out only if it carries this editor's mark (orphaned media type or a staged piece) and no relationship of any part targets it, names compared without case. Everything else is written.
- Add-sheet-parts refuses a relationship to a part that is gone and gives an orphaned target its declared type back; its undo orphans media only it named.
- Laws: deletion and drawing duplication in both orders; odd casing and an unnamed part survive a save byte for byte.
- Consequence: the pictures of a removed sheet are written into the file again, inside its drawing that nothing names, as before this work: nothing marks them.

## Parts of removed sheets, dangling targets, remaining editor laws (2026-12-23, staged, not compiled)

Sheet removal:
- Cause: `remove-sheet` removed only the worksheet and its relationships. Its drawing, pictures, charts, comments and VML stayed in the document and were written to the saved file.
- Fix: new `🧾️plan/🗑️orphans` (`owned_parts`, `mark_orphans`, `revive_parts`). Removal marks the parts only that sheet reaches; `insert-sheet` (undo) and `add-sheet-parts` (duplicate) revive what is named again. `ORPHANED_MEDIA_TYPE` is now `ORPHANED_PART_TYPE`.
- The mark lives on the part only; the package keeps declaring the real type, so undo restores it exactly. `validate_authority` allows that difference. Found on the way: the earlier picture mark would have made `validate_authority` and `encode_opc` refuse the save.
- Export: a marked part is left out only if no written relationship targets it; relationships of left-out parts are not written (both serializers).
- Laws: `✏️editor/🗂️sheets/🧪️tests/🦀️.rs` (removal with own and shared pictures, undo/redo, removal and duplication in both orders, dangling target). Oracle `🗑️removal.py` (openpyxl builds, zipfile lists) ran and agrees; fixture `removal.json`.

Dangling targets (review finding): `AddSheetParts.absent` records targets already missing at authoring.

`history_edits_end_to_end`: `insert-cell` now addresses by line identity (all fields hidden) and its `value` union is recursive, so the input deriver yields `ArgSchema::Any`; it was the only committed case, so nothing could be edited. Added a committed `rename-sheet` case. Open: `insert-cell` value is still edited as one opaque value in history.

Open:
- See the next section for shared strings, document properties and pivot caches.

## Deleted and overwritten text in saved files (2026-12-23, staged, not compiled)

- New `📤️export/🧵️serializers/🧽️scrub`, used by both writers, only for edited workbooks: unused shared strings become `<si><t/></si>` without renumbering; a pivot cache no written pivot table uses leaves with its records; `TitlesOfParts` lists present sheets only. The document itself is unchanged, so undo restores everything.
- One pass over worksheet rows, 512 cells per turn in the writer in turns, counted in its progress (no per-page set of used indexes exists; confirmed with the page-facts owner). Emptying the string table goes in turns of 512 entries too, copying only the pages it changes.
- Law in `🗂️sheets/🧪️tests/🦀️.rs` (compiled by `sheet-panels`); oracle `🗑️removal.py` ran and agrees.
- `Cargo.lock`: zip for `mutation-plan` and `sheet-panels` (dev), calamine for `sheet-panels` (dev), plus png and tiff; told to the lock owner.

Open:
- Accepted, as in Excel: charts on other sheets keep the cached values and labels of a removed sheet in the file; their ranges show `#REF!`.
- A pivot cache that a pivot table still uses keeps its records, as in Excel.
- Second landing: `insert-cell` value editable field by field in history.

## Third review of the save scrub (2026-12-23)

- A pivot cache stays while any written part names it: by relationship, by a workbook extension, or by `pivotCacheId` or `cacheId` in slicer caches, timeline caches and the workbook.
- The string scan walks every descendant of every written XML part and empties nothing if a sheet the workbook relates was not read.
- Laws: slicer keeps the cache of a removed sheet's table; a cell wrapped in `mc:AlternateContent` keeps its text. The oracle ran with the new `sliced` workbook.
- Key-to-event audit: see the second pass at the end of `feature-verdicts-1223.md`.

## `mutation_laws` failures of the save scrub (laws-k4, staged fix, not compiled)

- Cause: both laws compare the whole string table after a save; the emptied entries are named by no cell. No cell text was lost.
- Rule now (narrower): an entry is emptied only if a cell of the opened file or of an earlier state of this session named it and no written cell does. Entries no cell ever named stay. The two laws are unchanged.
- The record of named indices is kept beside the source members (`XlsxSources::named`): filled from an opened sheet when it is first changed, and from the cells each diff brings; moved when entries are removed from or inserted into the table.
- Safety: an unreadable index, an index past the table, an unexpected table child or a failed comparison of the used entries writes the table as held.
- New law `no_saved_workbook_changes_the_text_of_a_cell`: 200 random workbooks, every conformance class, read back by calamine.
- Open (privacy): the record lives as long as the process holds the workbook. After a reload, text whose cell was removed before the reload is written again. Closing this needs the record in the persisted snapshot.
- Closed (a29f's two LOW): the record moves by entry number, not child position, and a diff that changes a cell names it again as a whole.
- The scrub does not land before `mutation_laws`, `editor_laws` and the sheet-panel removal laws are green.

## Reds of `laws-k3.log` (staged fix, not compiled)

- `laws-k3.log` holds `mounted_store` (8 red, held by aafa) and `array_mutation_laws` (1 red); no `editor_laws` ran at 09:05.
- `array_operations_match_independent_workbook_witnesses`: an empty `ReplaceArrayCells` had become "vacate the group" for every array. It now vacates only a dynamic (spilled) group; a legacy array formula refuses it again. The law is unchanged; a53907 has no objection.

## `editor_laws` test gap (laws-k7, staged, not compiled)

`the_real_growth_of_bounded_gestures_never_exceeds_their_bounds` judged no format gesture because it sent `FormatCells` through the cell-entry planner, which refuses it, and swallowed the error. It now goes through `cell_format::plan`, the planner `handle` uses, and fails loudly if planning fails. Whether the format bound holds is shown by the next run.

## Picture laws of build n4 (first run; staged fixes, not compiled)

| Law | Finding |
| --- | --- |
| `a_replacement_is_all_or_nothing` | Law set-up: the partial gesture's removal is refused by design; the law now replays it like a history. No product fault seen |
| `a_refused_insertion_leaves_no_byte` | Law set-up: it built an invalid workbook (worksheet removed, relationships kept). It now aims the insertion at a sheet that is not there |
| `long_series_keep_their_extremes` | Wrong expectation: with these values each of the 200 stretches keeps its two ends only (402 positions) |
| `the_largest_panels_stay_within_the_node_budget` | Law set-up: no UI arena admitted |
| `the_real_growth_of_bounded_gestures` | The random format sent `true` for a switch, which the planner refuses; it sends `1` |
| `deleting_the_sheet_of_a_large_picture` | **Product fault, cause unknown**: the removal applied but its undo was empty, because `RemoveSheet::inverse` swallowed a planning error. It now returns that error; the next build shows the cause |

- The sheet-panels test program is not built, so the sheet-removal, wrapped-cell and slicer laws have never run.
- Browser: ad263265d60ebfbde traced and fixed the broken-formula message (wire codec) and holds the keyboard edit (`B2` = 0).

## Browser faults: filter Apply and toolbar fill (2026-12-23)

- Toolbar fill left `B2` unfilled after picking `B1:B2`: every toolbar action carried the ranges picked when the bar was drawn. They now state none, so the command formats what is picked when it runs. Likely cause by reading; not reproduced, not compiled.
- Filter Apply answered `stdio.xlsx.data.range`: by reading, `filter-apply` raises it when the window holds no filter session. Why the session is gone is not determined; the notice "has not confirmed completion" seen with it points at a command of the panel whose publication never arrived. Needs a traced browser run.

## Stored-size admission (2026-12-23, staged, not compiled)

Rule (`🧮️budget`, the one admission of all three editors):
- Limit `XLSX_STORED_MAXIMUM_BYTES` = `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` less 4 authors x 960 KiB (about 12.25 MiB).
- Estimate = written XML + 2 x binary parts (held once, and once in the history that brought them). One comparison for bounded kinds; kinds without a bound are applied to a copy as before; the pack is encoded only when the estimate passes the limit. An edit that does not grow the estimate is never refused.
- Refusal (en, de) names pictures or cells as what takes the room.
- A workbook whose XML plus binary parts exceed the archive maximum (a large file just opened) shows a line above the grid (en, de): view and save as a file, not kept in the app.

Orphaned media cannot be dropped for room: undo of the removal needs the bytes, undo history is not cut anywhere, and an operation that purged them would carry them into the history itself. Possible only together with history compaction.

Open, and not solvable in the admission:
- **The history of cell edits is not counted.** The archive is pack plus history, and the admission sees the snapshot only. A long editing session, or repeated large pastes, can still pass 16 MiB. Needed: the host hands the history's byte length to `admit_authored_edit`, or the store compacts history.
- The first store of a too-large file is not prevented. The folder write refuses it (`folder/write` 🟦️.ts) and the archive load refuses it; what the hub and native paths show at that moment was not traced.
- Native folder restore stops at 8 MiB until aafa's `feat-restore-bound` lands.
- That the pack is never larger than XML plus binary parts is an assumption (measured 0.87 for numeric cells); the ceiling law checks it for cells only.

Laws: `ceiling.rs` now fills to whichever limit comes first and asserts the pack fits the archive; `pictures_are_refused_before_the_document_could_no_longer_be_kept`; `a_file_above_the_stored_bound_is_not_said_to_be_kept`.

## Array line range (2026-12-23, staged, not compiled)

The array formula line no longer carries the range picked when it was drawn: `create-array-formula` without a range takes the picked cells and their sheet when it runs (`xlsx_array_target`, retained work in all three editors). Programs may still state both. The line label can lag a pick that has not reached the guest yet; it writes what is picked.

## Build 11:08 reds (staged, not compiled)

| Red | Cause and fix |
| --- | --- |
| `text_of_a_removed_sheet…` zip error | **Product fault, every export and save through the writer in turns gave a corrupt zip**: `ZipRecords::record` wrote one field too many into local and central headers (2 bytes each). Removed. Reproduced in Python: held layout refused by `zipfile` and `unzip -t`, fixed layout passes both |
| five duplicate laws | **Product fault**: a new `sheet` entry needed the relationships prefix on the workbook root. It now declares it on itself when the root does not; law with three spellings |
| `a_cell_wrapped_in_alternate_content…` | Fixture: openpyxl writes texts inline, so there was no shared string table. The oracle now writes one, as Excel does |
| `deleting_the_sheet_of_a_large_picture…` | Cause still unknown; the error now names the refused step, its kind and why |
| `largest_panels…` | Law set-up: the built panel stayed borrowed |
| growth law | Law set-up: the pasted block stated one text for many cells; it now picks it for all |

Older copies of the faulty writer remain in the scratchpad stages `feat-large`, `final` and `hold` (a2c83): do not land them or build a shipped component from them. The live tree has no `ZipRecords`.

## Build A4 reds (state 11:46)

- an_html_table_is_pasted_in_turns, many_merged_areas_are_written_at_once: the laws put the markup into dslText; HTML travels in packBytes. Test set-up, fixed; product code unaffected.
- Browser HTML and TSV paste (10:24 run): the text was inserted natively into the focused cell input. The stage already routes it (ShellHost command-bar chord + paste-route.test.ts, not mine).
- Sheet removal undo of a picture sheet: the structural places were applied with stale expected elements before the inverse was assembled (recalculation). Now expect_places names the met elements first. The newer diagnostic belongs to a different line.
- Largest panels: the law dropped the component tree without retiring it; now project_and_retire_fixture_tree.
- Printing: print computes a formula stored without its result, so "Other" prints. Law now states 2 pages, and 1 after removing the formula (dev-dependency canonical-edit added to the print crate).
- Ellipse outline: kappa 0.5523 put the control points on a rounding tie that Rust and Python break differently. Both now use 0.5522847498; fixture rewritten by the oracle.
- Filter criteria: the XML matches CT_DateGroupItem; the writer only wraps between attributes. Law compares with whitespace collapsed.
- Strict VML law: validation accepted a well-formed VML part in the binary lane. Only VML that does not parse as XML may stay binary now (the importers already do this).
- Strict/Transitional cell edit laws: expect the closing result-free UpdateFormulaResults like the base laws.
- Not run: nothing was compiled (rustfmt parse check only).

## Memory admission (features-large, not compiled)

### The factor and its measurement

| `XML_MEMORY_FACTOR` (🚪️io/📥️import/🧮️budget/🦀️.rs) | browser measurement behind it |
|---|---|
| 115, provisional | 100,000 cells, 3,314,588 XML bytes: guest linear memory 380 MB (before any copy was removed) |

Lower it as soon as the copies are gone, from a new browser measurement, and add the row here. Target: 100,000 cells comfortably now, 500,000 after the compact node stage; refusing about 120,000 numeric cells is not the end state. Native (memory-1223.md): parsed tree about 31 per XML byte, peak 40.

### Free memory

- Free = 85% of 512 MiB (`guest_linear_memory_refusal_ceiling_bytes`, the other 15% is the fragmentation margin) less live heap less the 8 MiB stack. Without a heap count: less the linear memory; natively `XLSX_MEMORY_BYTES`.
- Live heap: `GuestHeap` in semio-framework-trace (one relaxed counter), installed as global allocator of the two Office components on wasm32 only.
- Cost, native arm64 release, 5,000,000 allocate and release pairs, best of 7: system 16.03 ns, counted 16.45 ns (+0.4 ns, 3%). Not measured in the guest.
- Law `a_large_file_opens_again_after_one_was_closed` (budget).
- Correction: I reported `HeapWitness::alloc_zeroed` as forwarding to `System.alloc`. That was wrong: the file (unchanged since Dec 20, also in HEAD) calls `System.alloc_zeroed`. All other allocators in the tracked Rust sources either forward zeroed requests to `alloc_zeroed` or keep the trait default. No fix needed; law `a_reused_block_comes_back_zeroed` added for `HeapWitness` and `GuestHeap`.

### Admission

- Opening and every growing edit (`admit_authored_edit`, so paste, fill, insert) are refused past the free figure, en/de, with both sizes and what still works. The mounted decoder stops at the ceiling instead of trapping; per-member expansion stays capped by the framework contract (32 MiB).
- Edit ceiling = reader limit less an eighth (the former reserve times the new factor would have been 431 of 448 MiB).
- Laws: `memory_stays_within_the_factor` (performance, native, wide slack), `what_does_not_fit_in_the_free_memory_is_refused` (workbook-types); admission fixture recomputed; growth law room 2 -> 16 MiB.
- Lock: XLSX lock gains base-io -> semio-framework-trace. The two Office component manifests gain semio-framework-trace.
- The guest peak has no automatic law, only a browser run can check it.
- Edits are in features-large only; some are in files of the running pass and go in after half B (ab4936945e236b760).

## Check boxes and the state they deliver (features-large, not compiled)

Cause of "Apply Filter hides nothing" (browser, ad263265d60ebfbde): the shell merges a toggle's payload over the authored arguments (`{...args, value: <boolean>}`, `🎬️intent-descriptor`), and `from_action` reads only text, so `value` arrives empty.

- Filter value list: the entry was passed as `value`; it now travels in `name` (`value:<entry>`).
- PivotTable items, date grouping and totals: passed as `value`, now as `item`.
- Drawing and rule forms: they relied on `value` "1" or empty, so a box could be cleared but never set. `from_action` now reads the delivered truth value.
- Sort and find boxes flip by name and were not affected.
- Laws: panel law through `from_action` (data), one per form (drawings, rules, pivot). Not run; the browser has to confirm.

## Open before the landing: panels, pictures, sheets, print, touch

- Panels: nothing compiled since the last build; chart and rule panels unmeasured at 375/768 px; `insert-cell` value not editable in history (second landing).
- Pictures: over about 700,000 bytes reach other users only by the reduced copy or the multi-operation path (not tried); wgpu has no file, drop or paste route; openpyxl has not read our written pictures; history bytes are not counted against the 16 MiB.
- Sheets: after a reload, text removed before it is written again (scrub record not persisted); A4 fixes unbuilt.
- Print: PDF draws no data-bar border or axis colour; the computed-value law change and previews (stage feat-previews, not landed) await a build.
- Touch: never tried on a touch device or screen reader; layout derived from source only.

## Removal never refused, stored named strings, three of the four items (features-large, not compiled)

- `xlsx_takes_away`: a gesture of removals and clearings (with their follow-ups) is admitted by the kind of its operations. Laws: workbook-types and mounted-store/growth.rs. Open (a29f, LOW): a deletion that parts a large shared formula is admitted unchecked; edits whose results rewrite above about 1.7 MiB of XML apply twice.
- `growth_stops_at_the_ceiling_and_saving_still_works` red at 12:01: its message met both text conditions with 56 strings added, so the count threshold of that source failed it; the current law asks for more than 8 and has 16 MiB of room. Not run.
- A check box with an authored argument `value` is now refused by the builder (law in the builder file); no other plugin binds one on a toggle. Selects and inputs author `value` as the current value that the gesture replaces, which is intended.
- Named shared strings are stored in their own field `namedStrings` (JSON schema, TS, protocol, grammar, SQL table, three decoders, fixtures, demo assets), indices only. Law `removed_text_stays_out_of_the_file_after_a_reload`.
- PDF data bars draw the border and the axis colour of the file, negative borders their own. `TableBar` has `border` and `axis_color`; the grid does not draw them. Independent check `🐍️bars.py` (pypdf) reads a PDF the law writes under `SEMIO_XLSX_BARS_PDF`; it has not been run against one.
- History: the cell value of `set-cell` and `insert-cell` is edited field by field: the input deriver (framework) reads a discriminated union property that asks for a choice; a formula's stored result is no longer recursive in the schema.
- NOT done: history bytes against the 16 MiB. The store offers no size of the log to `admit_authored_edit`, and the history-fold design (design-history-fold.md: the oldest history gives way, only the document's size may hit the bound) is the opposite of refusing edits for history. Needs a decision.

## Grid bar colours, chart title, shared split (features-large, not compiled)

- The grid draws a data bar's border and axis colour from the same `TableBar` the PDF reads: the bar record grows by two entries only when a colour is stated. Laws: data-grid record (Rust) and `data-window.test.ts` (12 pass with bun in the stage).
- Chart title: insert-chart with a selection closed the drawing session, so `xlsx-drawing-title` never appeared. The panel now stays open on the inserted chart (`show_inserted_chart`). Law in the drawing tests.
- Dropped by decision: refusing edits for history bytes (the history fold handles it).
- Known limit (a29f, LOW): a line deletion that removes the master of a shared formula writes the formula out in every surviving follower, and the admission does not count it. Re-anchoring is not a small change: `📐️line-edit/worksheet.rs` decides it in the scan per group, and keeping the group needs a new master chosen there, its `t`/`si`/`ref` and text written where today each follower is expanded, and the range of the survivors.

### Guest linear memory, merged-3, debug component (ad263265d60ebfbde)

| book (plain integers) | linear memory after | growth |
|---|---|---|
| none, after boot | 97.3 MiB | |
| empty workbook | 97.1 MiB | 0 |
| 1,000 cells | 98.9 MiB | 1.6 MiB |
| 10,000 cells | 140 MiB | 43 MiB |
| 30,000 cells | 269.9 MiB | 172.6 MiB (about 6 KiB per cell) |

The XML bytes of these books are not yet known (asked). If a plain integer cell is about 30 bytes of XML, the growth is about 200 bytes per XML byte, above `XML_MEMORY_FACTOR` = 115, and the admission would accept workbooks that lose the instance. The factor must not be lowered; it may have to rise until the copies are gone.

## Factor set from the browser (features-large, not compiled)

`XLSX_GUEST_MEMORY_FACTOR` = 219 (measured 57.5 / 156 / 199 bytes per XML byte at 1,000 / 10,000 / 30,000 numeric cells, after open only, plus 10 %), used by the component; native keeps 115. Measurements in `🧮️budget/🧫️fixtures/📏️guest-memory.json`, law `the_guest_factor_covers_every_browser_measurement`. Landing condition in merge-features-1223.md. This replaces the provisional 115 above: in the component about 57,000 to 66,000 numeric cells are admitted, not 100,000.

## Phone and touch findings (ad263265d60ebfbde, merged-3; changes in features-large, parsed only)

- Toolbar buttons off screen (375: 8, 768: 3): the window engagement put its options into one clipped row. The row now scrolls sideways, and a written option takes its text's width instead of a square icon cell (framework `Engagement`, all plugins).
- Long press opens no menu: the touch events that follow the press probably closed it; the grid now cancels them after a fired press. Not verified.
- Double tap at 768 does not edit: cells now opt out of double-tap zoom (`touch-manipulation`). Cause assumed, not verified.
- Selection handle 16 px at 375: it has a 44 px hit area through its pseudo element; no change.
- Not changed, shell: at 375 the Worksheets tab is in front after opening; Close, window tabs, Menu and Editor/Viewer are under 44 px. Open File is reachable by Menu > File (harness gap only).
- Still open on the grid: no screen reader check.

## Shell items on phones and touch (features-large)

- Compact layout: the windows that just opened take the front, the primary one first (largest share of the declared split); before, the first tab (Worksheets). Pure rule `compactFrontWindowId` in the layout model, used by `Mode`. Law `📱️compact-front.test.ts`.
- Coarse pointers: window tabs, their close and focus buttons and the navbar buttons (Menu, Editor/Viewer) are at least 44 px, under `@media (pointer: coarse)` only. Law `👆️touch-targets.test.ts` (reads the style sheet; the measured sizes need the browser).
- Laws ran with bun in the stage: 6 pass. TypeScript files parse. Not typechecked. The wgpu shell was not changed.

### Touch rerun on merged-3 (ad263265d60ebfbde) and second changes (features-large)

- Passed: desktop unchanged; 768 grid in front; 768 targets; 375 Close/Menu/Panel; 375 double tap edits.
- Changed now, not yet rerun: first sight and every successful open on a phone take the primary window (opening into a mounted app adds no window id, so the shell clears the active window); tab button and grouped navbar buttons (Editor/Viewer) get the touch size; the format buttons were in the window's quick actions, not the engagement pane: that row scrolls and text buttons take their label's width.
- Open: long press: the cell's contextmenu is prevented but no menu appears (desktop right click shows 6 items); 768 double tap: dblclick arrives, mode stays select. Causes unknown; both need logging in the running build.
- Type check of the stage: 2 new errors, both in `parked-width.test.tsx` (not from this work); none in the files of this work.

## Save chord and Excel's common keys (features-large)

- `saveArtifactFile` has `mod+s`, `openArtifactFile` `mod+o` (framework command definitions, so the menu shows them and they can be rebound). Both run from a text field, which is left first so the entry commits, with the browser's own handling prevented. Only apps with a natural file codec have these commands; elsewhere Ctrl+S stays the browser's.

| Excel key | state |
|---|---|
| Ctrl+S, Ctrl+O | added (shell) |
| Ctrl+F, Ctrl+H, F2, F9, Ctrl+Home/End, Ctrl+arrows, Ctrl+Space, Shift+Space, Ctrl+B/I/U, Ctrl+D/R | present |
| Ctrl+; (today), Alt+= (sum), F4 (absolute reference while editing a formula) | added in the cell grid (not in the command table, so not rebindable) |
| Ctrl+1 (Format Cells) | missing: there is no Format Cells dialog to open |
| Ctrl+N | missing: browsers keep it |
| Ctrl+P | conflict: the XLSX page preview binds `mod+p`, so does the shell's search toggle (`ui.search.toggle`); which one wins is not tested |

- Laws: `natural_file_key_laws` (Rust, not run), `document-chord.test.ts` (2 pass on the overlay), `excel-keys.test.ts` (4 pass). Type check 0 new. Not tried in a browser; the wgpu shell was not looked at.

## Shortcut decisions (2026-12-23 afternoon, staged, not compiled)

- Ctrl/Cmd+P now belongs to the document (XLSX page preview; no other editor has a print command). The shell search moved from `mod+p` to `alt+q` (Ctrl/Cmd+K is XLSX "Edit Link"; Alt+Q is Office's search key and no editor binds it). Changed in React and wgpu tables, fixtures, wgpu laws and the browser drivers that pressed Ctrl+P.
- Ctrl/Cmd+1 opens the window's format pane and focuses "Number format" (grid key `ui.grid.formatCells` -> event `semio:reveal-engagement-control` -> `Window`). Nothing happens on a protected sheet (no controls).
- Grid keys (20 chords) are a table `TABLE_GRID_KEYS` with en/de names, listed in the shortcut settings and rebindable; arrows, Enter, Tab, Escape, Delete, Backspace, Home/End and page keys stay fixed.
- Laws: `excel-keys.test.ts` (8 pass), Rust `no_chord_is_bound_twice` over the editor's table plus the grid chords (`chords.json`, held equal to the TypeScript table).
- Open: browser check of Alt+Q, Ctrl+P, Ctrl+1 (a browser may keep Ctrl+1 for tab switching), Alt+Q on macOS in the wgpu shell; the Rust laws were not run.

## Stage reconstructed after the reboot (2026-12-23, about 18:55)

- Stage now at `/Users/ueli/.l/3f08/xlsx-work/features-large`; landing scripts in `xlsx-work/bin` (`landing-check.py`, `landing-apply.py`, `landing-merge.py`, `landing-guard.py`, `landing-hourly.sh`, `register.py`; stage and live paths from `XLSX_STAGE`, `XLSX_LIVE`).
- `stage.json`: 1801 bases, 813 new, 722 changed, 266 deletes (14:05: 801 new, 693 changed, 266 deletes).
- Deletes were recomputed as the stdio files live has and `xlsx-next` lacks, unchanged since 14:22; all 24 of the 11:50 list are among them.
- Restored from the 11:50 backup: 13 files of other plugins the rebuilt tree lacked. Restored from `xlsx-next`: trace allocator (`GuestHeap`), 6 browser drivers with the new search chord, the pack-hash claims file, and store/plugin files an agent wrote in the stage.
- Base assumed to be HEAD (not provable): trace, activation registry, documentless laws, member facets, viewer head, program matrix. Activation registry may be a stale overlay copy, not a stage change; its owner should check.
- Possibly lost: stage edits of `workbook-commit/preflight.rs` and `post-preflight.rs` made between 11:50 and 14:22 (both now equal the live file).
- Set aside, not deleted: `xlsx-work/restore/dropped/` (overlay traces and files equal to live).
- Merge onto live: not run. 51 recorded files have moved; the guard finds live unsettled.
- Unproven bases settled: activation registry, trace export, trace allocator, viewer head, documentless laws and program matrix are now today's live plus the intended lines only (base = live). Member facets and space member were stale copies (confirmed by a2c83bf4ec7dd7a44) and are out of the stage. The healing law and its change in `close-host-drop-and-pair-merge` are in the stage, not compiled. Registry and documentless confirmed by a53907d145266fcee. Scripts: `bin/live-diff.sh` shows a stage file against live.

## Candidate for the next check build (2026-12-23, live of 19:28)

- `/Users/ueli/.l/3f08/xlsx-candidate` = clone of `xlsx-next` + live `🧰️framework`, `🌎️hub`, `✏️s` and top-level files + the stage (1795 paths applied, 0 differ). `xlsx-next` untouched. Live never became quiet; its only missing module targets are `🚧️declared-action-law` test modules (bim, fem, layout, playbook), which neither XLSX build compiles.
- 38 moved stage files merged cleanly, 6 by hand: media export lifecycle (live's `advanced` replaces `moved`; live's optional yield in delivery), document transfer scope (retry and omitted-results both), shell core state imports, scene paging and its oracle (`paint-2d` and `table`), media export producer (both counters).
- Locks resolve offline; only workspace crates differ (hub +36 -12, xlsx +2, framework -2), no new third-party crate. The stdio workspace lock needs `json-patch` from live, absent from the offline registry `xlsx-cargo-home`; neither XLSX build reads that workspace.
- Semantic check (`bin/semantic.py`, static): no stage file uses a changed public name or signature in a way that needs adapting.
- Component closure: 668 of 747 crates to recompile.
- `bin/locks.sh`, `bin/semantic.py`, `bin/conflicts.py`. The guarded merge is on hold (`landing-guard.hold`) until the candidate is checked.
- `json-patch` (for the landing, stdio workspace lock): `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing/📦️packages/🦀️rust/Cargo.toml` names it as a dev-dependency, `4.1.0`; it is in HEAD (last change of that line's history: 1bae6115bc56, 2026-10-16) and in the live stdio lock. Only the offline registry of `xlsx-cargo-home` lacks it; not a new crate of ours.
- Live moves after the candidate: `live-moves-after-candidate.md` (`bin/observe.py`).
- Approval table in `merge-features-1223.md` refreshed from the newest logs with `bin/approvals.py`; all those builds predate the candidate.

## Grid laws, preview, "only our lines" (2026-12-23, about 20:40)

- Grid laws: two of four failed alone, the other two only after them. Causes: (a) the view handed per-cell inputs the queued commit that only the packed editor can send, so a typed value was never committed; (b) the keyboard guard gave Alt+ArrowDown on a selected cell to the app although the grid's fixture says the cell owns it. Both failed already in the 14:22 stage (identical files). 26 of 26 grid laws and 274 of 274 interpreter laws pass on a clone of the new base with the fix.
- Preview: xlsx-shell's cell-grid root change is staged; mine (growing-stack basis) is withdrawn.
- Removed live lines: the 22 files with recent live lines read per removed line that lost a word; each removal is a rename or an extension by the stage (yielding controls, bracket chord table, paste hooks, typed bytes, table picks, XLSX mutation and calculation refactors). XLSX files with removals are unchanged in live since 22 December except files merged three-way. The puzzle drivers lacked the new search chord and have it now.
- Still to merge later (live moved after the overlay's snapshot): mp3 and wav editor unit laws, the hub lock, one more (`landing-check.py`).
- Bootstrap restore suite: 9 pass, 1 fails; the failure is live's own.
