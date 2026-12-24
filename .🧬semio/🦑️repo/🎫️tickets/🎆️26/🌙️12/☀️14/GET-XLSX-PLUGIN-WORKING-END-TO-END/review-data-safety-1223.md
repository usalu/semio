# 🔎️ Data-safety review of the merged XLSX editor (2026-12-23)

<!-- approvals:begin -->
## Approval counts only when green

This table is the condition for landing. Every approval in this file is by reading, not run. State is the latest result in `🗑️generated/laws-*.log`; a result older than the last change to the code does not count. Lib-test results of n4, n6 and q4 between 09:36 and 10:53 do not count.

| approval | law | state |
|---|---|---|
| Save scrub (shared strings, pivot caches) | `inline_text_preserves_whitespace_in_each_conformance_class` | green (laws-A4.log, 13:52) |
| Save scrub (shared strings, pivot caches) | `cell_mutations_encode_escaped_text_in_each_conformance_class` | green (laws-A4.log, 13:52) |
| Save scrub (shared strings, pivot caches) | `no_saved_workbook_changes_the_text_of_a_cell` | green (laws-A4.log, 13:52) |
| Save scrub (shared strings, pivot caches) | `text_of_a_removed_sheet_and_of_an_overwritten_cell_is_nowhere_in_the_saved_file_until_undo` | green (laws-A4.log, 13:52) |
| Save scrub (shared strings, pivot caches) | `a_cell_wrapped_in_alternate_content_keeps_its_text` | green (laws-A4.log, 13:52) |
| Save scrub (shared strings, pivot caches) | `a_pivot_cache_a_slicer_still_names_stays_when_the_sheet_of_its_table_is_removed` | green (laws-A4.log, 13:52) |
| Export filter, duplicate revival, deleted-sheet parts | `a_removed_sheet_takes_its_own_pictures_charts_and_comments_out_of_the_file_and_undo_brings_them_back` | green (laws-A4.log, 13:52) |
| Export filter, duplicate revival, deleted-sheet parts | `a_removal_and_a_duplication_of_the_same_sheet_keep_what_the_copy_shows_in_either_order` | green (laws-A4.log, 13:52) |
| Export filter, duplicate revival, deleted-sheet parts | `a_sheet_whose_drawing_names_a_missing_picture_can_still_be_duplicated` | green (laws-A4.log, 13:52) |
| Export filter, duplicate revival, deleted-sheet parts | `a_deletion_and_a_duplication_of_the_same_picture_keep_it_in_the_file_in_either_order` | green (laws-A4.log, 13:52) |
| Export filter, duplicate revival, deleted-sheet parts | `a_saved_file_keeps_every_part_an_opened_file_carries_whatever_its_casing_or_reach` | green (laws-A4.log, 13:52) |
| Export filter, duplicate revival, deleted-sheet parts | `a_large_loaded_picture_is_deleted_in_one_small_operation_that_undo_brings_back_and_no_file_keeps` | green (laws-A4.log, 13:52) |
| Export filter, duplicate revival, deleted-sheet parts | `a_replacement_is_all_or_nothing` | green (laws-A4.log, 13:52) |
| Export filter, duplicate revival, deleted-sheet parts | `deleting_the_sheet_of_a_large_picture_needs_no_bytes_for_undo` | red (laws-A4.log, 13:52) |
| Growth bounds and admission | `the_real_growth_of_bounded_gestures_never_exceeds_their_bounds` | red (laws-u1.log, 11:14) |
| Growth bounds and admission | `typing_over_a_shared_formula_master_stays_within_its_bound` | green (laws-u1.log, 11:14) |
| Growth bounds and admission | `a_cell_entry_and_a_paste_past_the_ceiling_change_nothing_and_saving_still_works` | green (laws-A2.log, 12:43) |
| Growth bounds and admission | `a_sheet_duplicate_past_the_ceiling_changes_nothing` | green (laws-A2.log, 12:43) |
| Recalculation driver and refused calculation | `a_refused_calculation_leaves_no_result_silently_old` | green (laws-b1.log, 12:04) |
| Recalculation driver and refused calculation | `a_range_read_defers_all_its_uncalculated_cells_at_once` | green (laws-c6.log, 09:41) |
| Arrays (clipping, UNIQUE, limits, large-array undo) | `a_product_of_whole_columns_is_calculated` | green (laws-c6.log, 09:41) |
| Arrays (clipping, UNIQUE, limits, large-array undo) | `whole_column_arguments_give_the_results_of_the_filled_rows` | green (laws-c6.log, 09:41) |
| Arrays (clipping, UNIQUE, limits, large-array undo) | `filter_sort_unique_fixture_evaluates_bounded_array_owners` | green (laws-A4.log, 13:52) |
| Arrays (clipping, UNIQUE, limits, large-array undo) | `unique_case_folding_and_filter_error_preservation` | green (laws-A4.log, 13:52) |
| Arrays (clipping, UNIQUE, limits, large-array undo) | `a_spill_past_the_gesture_budget_is_typed_saved_and_reopened` | green (laws-A3.log, 14:06) |
| Arrays (clipping, UNIQUE, limits, large-array undo) | `a_large_spill_is_resized_by_one_source_edit_and_undone` | red (laws-A3.log, 14:06) |
| Circular components | `circular_cells_and_their_values_do_not_depend_on_where_a_cycle_is_entered` | green (laws-A4.log, 13:52) |
| Circular components | `cycles_of_any_size_and_number_iterate_on_a_small_stack` | green (laws-c6.log, 09:41) |
| Circular components | `circular_references_are_named_or_iterated` | green (laws-A4.log, 13:52) |
| Codec growth, XML and OPC (aafa) | `an_entry_typed_as_a_large_workbook_opens_reaches_its_dependents_in_one_undo_step` | green (laws-A2.log, 12:43) |
| Fifth round: export receipt | `a_natural_export_is_counted_cancellable_at_every_boundary_and_keeps_unchanged_parts` | red (laws-A2.log, 12:43) |
| Stage feat-fallback-2 mounted | `large_workbook_shell_archive_keeps_original_pages_through_instance_close` | green (laws-sh1.log, 13:36) |
| Stage feat-fallback-2 mounted | `wide_shared_strings_use_original_close_authority` | green (laws-sh1.log, 13:36) |
| Fifth round: reload close | `mounted_array_edit_requests_calculation_and_reopens` | red (laws-A2.log, 12:43) |
| Fifth round: array stage | `a_plain_formula_of_a_file_keeps_its_result` | green (laws-A4.log, 13:52) |
| Fifth round: array stage | `every_readable_formula_is_entered_as_an_array_with_its_value_or_its_error` | green (laws-u1.log, 11:14) |
| Fifth round: validation and row cache | `a_reader_of_an_input_without_a_stored_result_has_no_inputs_revision` | green (laws-b1.log, 12:04) |
| Fifth round: validation and row cache | `formulas_without_a_stored_result_are_calculated_before_aggregating` | green (laws-A4.log, 13:52) |
| Paste bound by wire bytes (aafa) | `a_mounted_dense_cut_changes_nothing_until_its_paste_moves_the_cells_in_one_edit` | green (laws-A2.log, 12:43) |
| Paste bound by wire bytes (aafa) | `a_large_paste_is_counted_and_cancellable_at_every_turn_and_one_undo_step` | green (laws-A2.log, 12:43) |
| One item per turn (aafa) | `mounted_xlsx_relationship_publication_reopens` | green (laws-A2.log, 12:43) |
| One item per turn (aafa) | `mounted_xlsx_calculation_properties_reopen` | red (laws-A2.log, 12:43) |
| Failed encode refused (aafa, helper only) | `a_document_past_the_pack_ceiling_is_refused_in_both_languages_without_a_panic` | no result yet |
| feat-fallback (agreed 09:30, log fallback-3.log) | `a_text_artifact_reopens_from_its_pages` | green (laws-B4.log, 12:01) |
| feat-fallback (agreed 09:30, log fallback-3.log) | `a_binary_artifact_reopens_from_its_pages` | green (laws-B4.log, 12:01) |
| feat-fallback (agreed 09:30, log fallback-3.log) | `a_zip_artifact_reopens_from_its_pages` | green (laws-B4.log, 12:01) |
| feat-fallback (agreed 09:30, log fallback-3.log) | `an_xml_artifact_reopens_from_its_pages` | green (laws-B4.log, 12:01) |
| feat-fallback (agreed 09:30, log fallback-3.log) | `a_workbook_reopens_from_its_pages` | green (laws-B4.log, 12:01) |
| Typed entries across a replaced document | `entries.test.ts`, `retirement.test.ts` | author reports 35 passing; not in laws-*.log |
| A failed encode never panics anywhere in the product (not approved; deferred to the stage after landing) | none exists | condition asked for now: a law that the largest admitted workbook opens and encodes |
| Fifth round: ordered command queue (agreed after the dialog fix) | `commands.test.ts`, `entries.test.ts` | author reports 45 passing; not run by me |
| Sort and filter of unstored formulas (agreed in features-large) | sorting_and_filtering_formulas_do_not_depend_on_whether_their_results_are_stored, unstored-results law | not run |
| Stage history-fold A (agreed after race fix) | archive-capacity, native sync, history-growth laws | not run |
| Stage feat-fallback-2 with whole-pack.rs 11:35 (agreed) | 8 `whole_pack_reopen` laws, two shell archive laws | green (laws-fb7, laws-fb8) |
| feat-history-split cut rules and Load handling | split laws incl. an_import_after_the_cut_keeps_its_way_back | not run (not compiled) |
| features-large deletion admission and namedStrings (agreed) | what_takes_away_is_admitted_with_no_memory_free, a_cell_is_cleared_undone_and_redone_with_no_memory_free, what_does_not_fit_in_the_free_memory_is_refused, growth_stops_at_the_ceiling_and_saving_still_works, removed_text_stays_out_of_the_file_after_a_reload | not run (ceiling law red in laws-B4 12:01) |
| feat-fallback-4 read-back and save shortcuts (agreed) | a_read_back_of_held_events_parses_no_pair_and_heals_damage, 8 whole_pack_reopen, both shell archive laws | not run on this change |
| Folder compare-and-append, stages/cas (aafa010367e528522): agreed (read, not run) | 🧷️folder-archive-conflict 8, compare-and-append, hub durability, native durability, wait-helpers-and-folder-external-edit (restored record: no archive, unchanged, foreign edit; watcher on and off) | TS: author reports 8/8; Rust not compiled (46-cas queued); not run by me |
| stages/own-actors (ae4a2f5ebf8f3b0b9): agreed (read, not run) | own-actors corpus and Rust law, db engine history-transition laws, fold invariants, own-actors wire, app-channel codec, history notices, ops text round trip | Rust not compiled; not run |
| stages/delete-document (aafa010367e528522): agreed (read, not run) | 🗑️stored-document-deletion 13, route 1, shell 10, conflict 10, compare-and-append 4, hub durability 7, Rust twin | TS: author reports green; Rust parses only (job 245); not run by me |
| xlsx-memory: source Apply records named strings and recalculates (ccc2f491, 623134068a1c, fee450c0): agreed (read, not run) | text_a_replaced_source_took_away_is_in_no_saved_file_until_undo, existing scrub and source-edit laws | not run |
| a2c Save sequence (natural-save-settle ab4af26a8ee8, scope 2dff6e5f9673): agreed, one MEDIUM open (read, not run) | 💾️natural-save-settle tests, folder-archive-persistence, folder-hub-durability | not run |
<!-- approvals:end -->

Static review of `scratchpad/features-large/tree` layered over the live tree. No builds, no runs, no browser, no edits to code.
"Confirmed" means the code path was followed to its end; none of it was executed, and no file was opened in Excel.

Short paths: `B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`,
`G` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧮️cell-grid`.

## Confirmed, most serious first

### 1. Delete, paste, fill or cut over a table header writes a file Excel repairs

- Where: the only guard is `check_entry` (`B/✏️editor/🛡️cell-rules/🦀️.rs:579-582`), called only by typed entry
  (`B/✏️editor/✒️cell-edit/🦀️.rs:120`). Delete (`📋️clipboard/🧹️clear/🦀️.rs`), paste and cut (`📋️clipboard/🦀️.rs`
  `plan_moved`), fill (`plan_values`) and replace (`write_entries`) do not call it. The follow-up
  `B/🧬️schema/🧬️mutations/🧮️recalculation/table-headers.rs:24-28` then skips the column: `continue` when the new header is
  empty, not text (number, boolean, formula) or a duplicate.
- Input: table `A1:B3` with headers `Name`, `Qty`. Select `B1`, press Delete (or paste `5` or `Name` over it).
- Result: the cell is empty (or `5`, or `Name`), `tableColumn name` stays `Qty`. Excel requires header cells to equal the
  column names and unique names: "Repaired Records: Table".
- Fix: in `table_header_mutations`, do not skip. For a changed header that is empty, non-text or duplicate, write a unique
  text back into the cell (as Excel does: the number as text, `Column2`, `Name2`) and rename the column to it. That covers
  every writer, because all of them recalculate through this function.

### 2. A queued or refused grid entry is written into another sheet or another workbook

- Where: `G/🖼️view/🟦️.tsx:117,230,249-250`: queues live in a module map keyed `"${context.windowPath ?? ""}|${record.key}"`.
  `windowPath` is set only for tree rows (`node-tree/🟦️.tsx:219`), and the grid key is `xlsx-sheet-{ordinal}-grid`
  (`B/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs:317`). The key names neither document nor sheet. `drain`
  (`:485-500`) matches only row and column.
- Input: in workbook A, sheet 1, type values faster than they commit, or leave one refused; open workbook B (sheet 1). Or:
  type into sheet 2, then delete or move sheet 1.
- Result: B's grid (or the sheet now at that ordinal) takes over the queue and `drain` writes A's text into it; refused
  texts show in B's cells. The sheet that owned the entries loses them.
- Fix: key the guest's table id by sheet identity (`sheet_id`), and put the document identity into the client key.

### 3. Queued entries go into the wrong row after a row or column insert or delete

- Where: `G/📬️entries/🟦️.ts:8,45` and `🖼️view/🟦️.tsx:485-500`: an entry is `{row, column, text}`; when it drains it
  takes the guard of whatever cell stands there now.
- Input: type `1`,`2`,`3` down `A5:A7` while commits lag; a second user (or a toolbar action) inserts a row at 3.
- Result: the remaining texts are written one row off, over the shifted content, without a refusal. The same happens when
  another user changed the target cell meanwhile: the queued text is written with the new guard and replaces it.
- Fix: capture the cell's content revision (or line names) in `GridEntry` at `put`; on drain, refuse the entry (it stays
  visible as refused) when the editor at that place no longer carries it.

### 4. `set-reference-places` replaces whole elements without a guard: concurrent names, rules and links are lost

- Where: `B/🧬️schema/🧬️mutations/🧭️canonical-edit/reference-places.rs:184-206` checks only that the child at `index` has the
  same element name. Producers that carry nodes computed on the author's state: `xlsx_move_references`
  (`🧮️recalculation/🦀️.rs:606`, every cut and paste) and table-column rename (`table-headers.rs`, `places`).
- Input: A cuts `A1:A5` to `C1`, where a defined name refers to `A1:A5`; concurrently B defines the name `Tax`. B's
  mutation is ordered first.
- Result: A's mutation replaces the whole `definedNames` element with A's copy; `Tax` is gone without a message. On a
  worksheet with several `conditionalFormatting` elements, one added by B shifts the indices and A's node overwrites a
  different rule.
- Fix: carry the expected former node in `XlsxReferencePlace` and skip or refuse a place whose current node differs (as
  `set-document-settings` does with `expected`), or re-derive the places from the transform at apply time, as
  `rename-sheet` already does.

### 5. Text longer than 32,767 characters is stored and saved

- Where: no length check on the write path (`B/🧬️schema/🧬️mutations/✍️set-cells/🦀️.rs:248-249`); the limit exists only in
  delimited import (`📑️delimited/🦀️.rs:35`). The clipboard allows 1 MiB.
- Input: paste plain text whose one field has 40,000 characters.
- Result: Excel repairs the file and cuts the cell.
- Fix: refuse in `authored_entry` (and in the replace and concatenation paths that reach it) when
  `text.encode_utf16().count() > 32_767`.

### 6. Deleting a sheet that holds a table leaves structured references to it in other sheets

- Where: `rename/remove` follow-ups rewrite cell formulas only through `ReferenceTransform::RemoveSheet`
  (`🧮️recalculation/🦀️.rs:693`), which rewrites sheet-qualified references; the table part stays in the package
  unreferenced (`remove_sheet_plan` drops the worksheet part only).
- Input: `Table1` on `Data`, `=SUM(Table1[Qty])` on `Summary`; delete `Data`.
- Result: the formula still names `Table1`, which no sheet has. Excel writes `#REF!` here; a file with a reference to a
  missing table is one Excel rejects or repairs (the Excel side is not verified).
- Fix: collect the tables of the removed sheet and rewrite references to them to `#REF!` in the same follow-up, and remove
  the table parts with the sheet (restoring both in the inverse).

## Suspected in round one, settled in round two

- **Another user's sort after your undo**: left to the separate trace (ab4936945e236b760); not followed further here.
- **Pending text moves to another cell: confirmed, narrow.** `G/🖼️view/🟦️.tsx:531-537` changes the selection for a
  mirrored range without flushing `pending`, and the effect at `:473-479` then seeds that text into the new cell's editor.
  It needs a selection from outside the grid within the one round trip before the typed cell's editor arrives. The same
  `pending` is dropped if the grid unmounts in that window. Fix: `if (pending !== null) enqueue(selection.active, pending)`
  and `setPending(null)` in that effect and in an unmount cleanup.
- **Reload drops queued entries: confirmed.** The queues are a module map with no persistence and no unload warning.
- **A blocked queue head: narrower than suspected.** Hidden and merged positions still get an editor. The guest clamps the
  requested position to the grid size (`🪟️window-kits/📊️table/🧮️data-grid/🦀️.rs:251`), so only an entry whose row or column
  lies beyond the shrunken grid (another user deleted rows) never matches and blocks every entry behind it. Fix: refuse a
  head entry that lies outside the grid.
- **Duplicate sheet and legacy threaded comments: code confirmed, effect open.** `🗂️sheets/duplicate.rs:164-176` renumbers
  `id` and `parentId`; the copied legacy comments part keeps `tc={old id}` as author. What Excel does with that cannot be
  settled without Excel. Fix in any case: map the authors with the same `guid(path + old)`.
- **Two page breaks collapse into one id: code confirmed** (`📐️line-edit/worksheet.rs:426-458`, `first.min(at)`); Excel's
  reaction is unverified. Fix: drop a `brk` whose new id was already written, and count after that.
- **Pasting very many merged areas: confirmed as quadratic.** `📋️clipboard/🦀️.rs:1275-1283` applies one layout mutation
  per merge and tile in one turn, each rebuilding the merge list. Only extreme tables (thousands of merges) are felt.

## Followed and found sound

Row and column edits against formulas, shared formulas, names, tables, validations, conditional formats, sparklines, charts,
drawings, comments, hyperlinks, merges, views, breaks and the calculation chain; sheet rename and delete conflicts
(`revision`, `identity`); `set-cells` revision guards; paste special arithmetic with text, errors and formulas; export of
unchanged parts from the source bytes, the stepped deflate framing, the pruning of stale `calcChain` entries, recalculation
of marked and missing results at export, `_x….._` and `xml:space` handling of constants.

# Round two

Same rules. Numbering continues. Severity relative to round one: 7 and 8 rank with 1, 9 and 10 with 4, 11 and 12 with 5.

## Confirmed

### 7. A workbook whose VML holds an unclosed `<br>` cannot be opened

- Where: every `.vml` part is parsed as strict XML (`B/🧬️schema/📸️snapshot/🦀️.rs:106-110`,
  `B/🚪️io/📥️import/🔁️controlled/🦀️.rs:345-355`, `…/🧩️deserializers/🦀️.rs`); a mismatched tag fails the whole import
  (`📰️xml/…/📸️snapshot/🧵️document-cursor/🦀️.rs:167`).
- Input: an `.xlsm` or `.xlsx` with a form-control button whose VML caption reads `<div …><font …>Run<br>macro</font></div>`.
  Excel writes legacy VML like this (a known reason other libraries pre-process VML); no sample file was opened here.
- Result: "closing tag mismatch", the workbook does not open.
- Fix: a `.vml` part that does not parse is kept as an opaque binary part (byte for byte); note edits on that sheet then
  refuse instead of replacing the drawing.

### 8. A control character in a note or other non-cell text writes a file Excel refuses

- Where: cell text goes through `encode_cell_text`; note, reply, link tooltip, chart title, shape text and validation
  message text does not (`B/🧬️schema/🧬️mutations/📌️annotations/🦀️.rs`, `leaf`). The XML writer escapes only `& < > \r`
  (`📰️xml/…/🚪️io/📝️text/📸️snapshot/🦀️.rs:559-571`), and `validate_xml_document_boundaries` does not look at characters.
- Input: paste text containing U+000B (a manual line break from Word or Outlook) into a note.
- Result: the comments part is not well-formed XML 1.0; Excel rejects or strips the part.
- Fix: in the XML writer, refuse characters XML 1.0 forbids; encode or drop them where the text is authored.

### 9. Text that looks like a number is read in English notation by the calculator, also in a German workbook

- Where: `B/🧬️schema/🧮️calculation/🦀️.rs:260` with `parse_number`/`formatted_number` (`:285-312`);
  criteria use `parse_number` only (`🔎️criteria/🦀️.rs:71`).
- Input (German): `A1` holds the text `1,500` (imported, or a text-formatted cell); `=A1*2`. And `=COUNTIF(B1:B9;">1,5")`
  over numbers.
- Result: `3000` instead of `3`, stored as the cached value and saved; `COUNTIF` returns `0` because `1,5` is compared as
  text. `=A1+1` with `A1` text `1.234,5` gives `#VALUE!`.
- Fix: give the calculation environment the user's separators and use them in all three functions; where the locale is
  unknown, leave such a formula uncalculated instead of guessing.

### 10. Print preview and PDF export freeze on sheets with many sized rows

- Where: `B/✏️editor/🖨️print/layout.rs:140-145` searches `layout.rows` linearly for every row; `lines` and `offsets`
  (`:157,296`) call it for every row. `layout.rows` holds every row with `ht` or `hidden`. Preview next and previous plan
  the whole document again (`🗂️sheets/job.rs`, `PREVIEW_NEXT`), synchronously.
- Input: a sheet with 50,000 rows that each carry `ht`.
- Result: more than a billion comparisons per plan, no progress and no cancel.
- Fix: `binary_search_by_key` on the already sorted `layout.rows`; keep the planned document in the preview session.

### 11. Validation titles longer than Excel allows are saved

- Where: the rule form cuts every field at 255 characters (`🚦️rules/session.rs:54`); `promptTitle` and `errorTitle` are
  written as they are (`🚦️rules/model.rs:478`). Excel's limit for both is 32.
- Input: a 40-character input title.
- Result: a value outside Excel's limit; Excel is known to repair such files (not verified here). Header and footer texts
  have no 255-character check either.
- Fix: refuse titles over 32 and header or footer codes over 255.

### 12. A date before 1904 typed into a 1904 workbook is stored as a negative serial

- Where: `B/✏️editor/🔢️typed-entry/🦀️.rs` `entry` and `TypedCells::serial` subtract 1462 unconditionally.
- Input: `1.1.1903` in a workbook with `date1904="1"`.
- Result: the cell holds a negative number with a date format and shows `####` in Excel; Excel itself keeps such input as
  text.
- Fix: keep the text when the shifted serial is negative.

## Suspected

- Pivot cache dates round to `T24:00:00` when a time lies within half a second of midnight (`🔄️pivot/cache.rs`, `iso`).
  XML Schema allows it; Excel may not. Round the whole serial to seconds first.
- Pivot shared items over 255 characters are written without `longText="1"` (`🔄️pivot/write.rs`, `shared_items`).
- A new note box drawing takes `o:idmap data` from its file number, which another sheet's drawing may already use
  (`📌️annotations/🦀️.rs`, `set_note`), giving two shapes the same `_x0000_s` id.
- No writer checks Excel's style limits (64,000 cell formats); reaching them needs thousands of distinct formats.

## Followed and found sound

Sort and row reorder: formulas are translated, shared groups spelled out, styles travel with cells, merged areas that would
tear are refused, comments, note boxes, links and the calculation chain follow their rows. Drawings: insert, move, delete
with release of chart and picture parts, stacking order. Chart writing and editing: element order in series, groups, axes
and scaling. Sparkline element and colour order. Style interning appends only, so cells sharing a format are not changed.
Order of inserted worksheet, workbook and style sheet children (only `drawingHF` is missing from `WORKSHEET_ORDER`, which
matters for files that have it). Typed, pasted and filled dates in 1904 workbooks apart from finding 12. `.xlsm`, `.xltx`
and `.xltm` keep their main content type, their extension on export and the macro project. The stepped save works on a
pinned snapshot, so cancelling it leaves nothing behind.

## Not covered

Incremental against full recalculation was **not** verified: only the trigger for hidden rows was followed (row hide, show
and resize do recalculate). Pivot layout and aggregation numbers, data validation and conditional format evaluation, and
chart drawing on screen and paper were not reviewed. Undo is replay, so the drawing, sparkline, pivot and annotation
inverses were not traced as an undo path.

# Round three: calculation, pivot, rules, charts

Same rules; nothing run. One independent Python check (finding 19). `X` = `B/✏️editor`, `S` = `B/🧬️schema`.

## Confirmed

### 13. A list validation refuses valid entries after the 256th

- Where: `Rule::accepts` checks a typed value against `self.choices`, which reads at most `MAX_CHOICES = 256` values of the
  source, blanks included (`X/🛡️cell-rules/🦀️.rs:47`, `Rule::values`, `S/🧮️calculation/rule-evaluation.rs` `values`).
- Input: validation `list` with `=$A$1:$A$500`; type the value of `A300`.
- Result: rejected with the stop message. Excel accepts it.
- Fix: check membership over the whole source; keep 256 only for the drop-down, and do not count blanks.

### 14. Refreshing a pivot table drops "percent of parent" and similar settings

- Where: Excel stores them as `x14:dataField pivotShowAs` in the data field's `extLst`, with no `showDataAs`.
  `S/🔄️pivot/read.rs:278` therefore reads `Normal`, and `write.rs:377-391` writes every `dataField` fresh, without the held
  children.
- Input: an Excel file with a value shown as "% of Parent Row Total"; refresh or edit the table.
- Result: plain sums replace the percentages, and the setting is gone from the file.
- Fix: refuse the table as unsupported when a data field carries `pivotShowAs`.

### 15. Label and value filters of a pivot table are ignored on refresh

- Where: `read.rs` and `plan.rs` never look at the table's `filters` element or the cache's `calculatedItems`; `write.rs`
  preserves `filters` as unmanaged.
- Input: a pivot with a "Top 10" or "label begins with" filter; refresh.
- Result: every item is written to the sheet and totalled, while the definition still states the filter.
- Fix: refuse such tables as unsupported.

### 16. Pivot sums leave out errors and formulas without a stored result

- Where: `S/🔄️pivot/compute.rs` `step` counts an error as "other", so `Sum`, `Average`, `Min`, `Max` skip it; Excel shows the
  error in the total. `source.rs` `step` reads stored values only (no `missing_values`, unlike grid, print and export).
- Input: a source column with `=1/0` in one row; or a formula column without cached results (files written by libraries, or
  formulas not yet calculated after an edit by another user).
- Result: a smaller total or `0` without any sign, while the grid shows the values.
- Fix: carry the error into the aggregate; feed the reader the values the grid shows.

### 17. Conditional format: a blank cell counts as greater than any text

- Where: `X/🚦️rules/highlights.rs` `compares`: for an empty value against a text operand none of the arms applies and the
  last one answers `Greater`.
- Input: "Cell value greater than `m`" on a range with blank cells.
- Result: every blank cell is highlighted. Excel compares a blank as the empty text, which is smaller.
- Fix: `(None, None)` also when the value is empty.

### 18. A blocked dynamic array stays blocked when the workbook has a second array

- Where: a freed spill is re-evaluated only when the workbook holds exactly one array
  (`S/🧮️calculation/🕸️dependencies/🦀️.rs` `blocked_array`, `S/🧬️mutations/🧮️recalculation/🦀️.rs` `unblocked`). Full and
  incremental recalculation share the limit.
- Input: two dynamic arrays; one shows `#SPILL!` because `B3` holds text; clear `B3`.
- Result: the anchor keeps no result. Both guards were read; the affected-array selection between them was not traced.
- Fix: mark every dynamic anchor without a result whose intended range meets a changed cell.

### 19. Charts over more than 1,000 points pair values with the wrong categories

- Where: `X/🖼️drawings/figures.rs` `reduced` picks each series' own minima and maxima, the categories are those of the
  longest series, and `G/📈️chart/🟦️.ts` places all series by position.
- Input: a two-series line or column chart over 3,000 rows. A Python copy of `reduced` on random data: 747 of 1,000 drawn
  positions of the two series refer to different rows.
- Result: series shifted against each other and against the axis labels; stacked charts add values of different rows. Grid,
  preview and PDF share the model. Scatter charts are not affected (x is picked with the same positions).
- Fix: choose one set of positions for all series (by the extremes of their sum or of the first series).

## Minor, confirmed

- Charts draw rows hidden by hand or by a filter, although the file says `plotVisOnly` (`figures.rs` `values`).
- Conditional formats stop being evaluated after 200,000 cells, so a large PDF loses them without notice
  (`highlights.rs` `MAX_EVALUATED`, used by `Highlights::of` for print).
- A pivot refresh keeps items that left the source; `Cache::dates` and `numeric` look at them, so a column that once held a
  text cannot be grouped by date after it was cleaned (`source.rs` seeding, `cache.rs` `apply_groups`).

## Suspected

- The cell a rule's relative references are written for is taken differently: the line edit uses the first area of `sqref`
  (`📐️line-edit/worksheet.rs` `anchored`), evaluation the top-left of all areas (`🚦️sheet-rules` `anchor`). With a
  multi-area range whose first area is not the top-left one, one of the two is wrong. Which one Excel uses was not verified.

## Followed and found sound

Dependency index: no unregistered precedent found for defined names (including local scope, redefinition and names that
do not exist yet), structured references and table resize, spill references, 3-D references when sheets are inserted,
moved, renamed or deleted, `INDIRECT`/`OFFSET` and unreadable formulas (volatile), `SHEET`/`SHEETS` (volatile), hidden rows,
shared formulas and moved rows. Undo is replay, with results re-applied only on unchanged inputs. Pivot: counts, percent of
total, row and column, subtotals, grand totals, empty values, date grouping and ordering, apart from the findings above.
Rules: priorities, stop-if-true, percentile, top-N percent, relative references per cell, icon and bar thresholds. Charts:
gaps for blank and error cells, stacked and percent-stacked extents, secondary axis, axis scaling.

## Not covered

Incremental and full recalculation were compared by reading, not by running both on workbooks. The affected-array selection,
`GROUPBY`, individual function results and Excel's population-or-sample choice for "standard deviations above average" were
not checked.

# Fix review: ab4936945e236b760 (findings 1, 4, 5, 6, 13, 18, undo case)

Read in `features-large/tree`; nothing compiled or run, so "agreed" means agreed by reading.

| Item | Verdict | Condition or remainder |
| --- | --- | --- |
| 1 table headers | agreed, one defect to fix | `data_region/headers.rs:185-191` `renamed_columns` applies the renames one after the other: swapping two headers turns both names into one inside calculated column formulas. Use the placeholder pass of `table-headers.rs` there. Header texts over 255 characters still become column names |
| 4 reference places | agreed | No overwrite any more. One stale place refuses all places of the mutation, so an unrelated new defined name leaves charts and rules at the old area: skip per place instead |
| 5 cell text limit | agreed | — |
| 6 removed sheet with table | **not agreed: does not compile** | `recalculation/🦀️.rs:768` moves `run.after`, `:787` uses it again (E0382). Use `run.after.clone()` at 768. Logic read as right; the composed package diff (table removal then sheet removal) needs its law to run |
| 13 list validation | agreed | The invalid-cell circles now scan the whole source once per validated cell |
| 18 blocked arrays | agreed for the second-array case | Missed by my finding: `unblocked` still does nothing above `xlsx_bounded_array_edit` (2,048 nodes, any merged cell), so larger workbooks keep the `#SPILL!`. Two arrays freed by one edit, one reading the other, resize from the state before the first |
| undo case (`table_revision`, `plan_replace`) | agreed | — |

## Re-check after the changes to 6, 1, 4 and 18

Read only, nothing compiled. **6 agreed** (`run.after.clone()`; no other use after move seen). **1 agreed**
(`rename_columns` passes through placeholders in both places; names are cut to 255 UTF-16 units with their suffix; the
import follows). **4 agreed** (only the stale place is skipped). **18** agreed for the second array and the reading array;
large workbooks remain open, reported to the coordinator. The pack schema hash note matches the merge notes.

**Still open, concurrent edits only (new, `table-headers.rs`):** the header cell and the whole `tableColumns` element are two
separate writes. When two users rename two headers of one table at the same time, the second mutation's cell write applies
while its `tableColumns` place is stale and skipped: the cell says the new name, the column keeps the old one, and Excel
repairs the file. Before the change the first user's column name was overwritten instead, so this is not a regression.
Fix: express each column rename as its own `rename-table-column` mutation, or apply places of `tableColumns` column by
column by old name; then re-run the header rule after replay.

# Fix review: a13ff30d2967f686d (findings 17, 19, hidden rows, 200k, anchor)

Read against `scratchpad/panels-r3/base`; nothing compiled or run.

| Item | Verdict | Condition or remainder |
| --- | --- | --- |
| 17 blank against text | agreed | The added exemption "ignore blank with a blank bound" (`cell-rules`, `matches!(bound, Some(XlsxCellValue::Empty))`) never fires: `Val::Empty.into_cached()` gives `Number(0.0)` (`calculation/🦀️.rs:257`). Make it work or remove it |
| 19 chart positions | agreed | One position set for all series and categories; at most 1,000 positions up to 32 series |
| hidden rows in charts | agreed | A row hidden on one series' sheet drops that position from every series |
| conditional formats past 200,000 cells | **not agreed: makes a freeze** | `Highlights::of` repeats `prepare` until nothing is new, and each call walks the whole extent again. With one cell far down (`A1048576`, extent about 22 million) that is about 110 passes over 22 million positions and a set of 22 million entries, on print preview. Before, it was one pass. Prepare only the rule areas cut to the printed area, page by page |
| multi-area anchor | agreed | Line edit and evaluator now share one rule (LibreOffice's). Excel's choice is still unverified |

## Re-check of the 200,000-cell and blank-bound changes

Read only. **Agreed.** `Highlights::over` prepares, in one pass, only the positions of evaluated rule areas inside the printed
rows and columns (the page limit is checked before it), and the grid keeps its cap. The blank-bound exemption now asks
`values(.., 1)`, which is empty for a blank reference and not for a literal, an expression or `""`. Note: each title row and
column is passed as its own range, so 500 title rows make about 100,000 range pairs; merging them into one range avoids it.
All items of this fix set are now agreed.

## Fix review: ad263265d60ebfbde (findings 2 and 3, `enter-cell`) - not agreed yet

Static reading only; nothing compiled or run. View = `🧮️cell-grid/🖼️view/🟦️.tsx`. Sent to the author in one message.

1. Queue keyed by the focused document's owner, not the window's (spawned windows share it; id changes on attach/reconnect): entry can be written into another workbook, or becomes invisible.
2. `guard_chunks` cap (about 1300-1600 guards) is below the 90 x 64 window: false `cell-conflict` in dense sheets.
3. Warning/information validation returns "applied without commit": entry forgotten, next queued entry replaces the dialog.
4. `previous` check treats an Ask result (no mutations) as "cell holds it": overwrites another author's value.
5. Entries over 500 bytes block the queue once the selection moved; they have no content guard.
6. `seenAt` kept after Escape: false conflict.
7. Leave-page warning counts saved ("applied") entries on sheets not on screen; ignores `pending`.
8. `pending` text follows selection changes that bypass `select()`.
9. `previous === ""` dropped: false conflict.

Smaller: close with held entries discards them; undo/save/export do not wait for the queue.
Framework changes (stepped clipboard, export job, save names, preview): no break for other artifacts found; Save rewrites a file's extension to the codec's alias (suspected cosmetic).

## Fix reviews: later hand-overs (static reading; nothing compiled or run)

- ab4936945e236b760 (respill without bounds, typed blocked array, concurrent header rename): agreed. The earlier open points (blocked `#SPILL!` never re-evaluated, two renamed headers) are addressed. Suspected: `t="e"` `#SPILL!` is written to the file untranslated; not verified in Excel.
- aafa010367e528522 (7 to 12): agreed. Not checked in detail: page-break merge, thread ids, merged-area paste turns.
- a42e8b25231351933 (14 to 16, date grouping): agreed. Percent-of-parent XML rests on the author's oracle.
- ab4936945e236b760 (non-classic errors written as `#VALUE!` with `ca`, both save paths): agreed by reading; closes the suspected `#SPILL!` point. Open, suspected: pivot cache error items are outside the rule; not verified in Excel.

## Re-review: ad263265d60ebfbde, corrections to findings 2 and 3 (static, state of 2026-12-23 06:38)

- Agreed: points 4, 5, 6, 7, 8, 9 (previous check, long entries, Escape, leave warning, pending text, empty previous).
- Not agreed, data entry broken: the guest sends guards as one run per row, the view still parses `row:col:revision`, so entry over a filled cell is refused as a conflict.
- Not agreed: the confirmation is detected by any `[role=dialog]` in the page within 100 ms (blocked queue and false refusal with an unrelated dialog; old loss with a late one).
- Point 1 agreed except: opening another file into the same window keeps the document id, so held entries carry over.
- Small: control-character refusal tests each page of a long formula separately.
- Guard decoder (`gridGuardsV1`): agreed; point 2 closed. Still open from this round: dialog detection, queue on document load (ad263265d60ebfbde), paged control-character check (aafa010367e528522).
- Paged control-character check (aafa010367e528522): agreed. Still open: dialog detection and queue on document load (ad263265d60ebfbde).

## Re-check: ad263265d60ebfbde, queue gate (static; nothing run) - not agreed

`📬️entries/🟦️.ts`, shell gate in `shell-actions`, `command-bar`, `close-document`.

1. Ending verbs delete the queue from the registry while the mounted grid keeps it: later entries are invisible to the gate and the leave warning (loss).
2. `onAction`/`onCommand` pass instance `null`: waits, take-back, questions and discards span every document; an unmounted queue never becomes idle.
3. Ending verbs include actions that keep the document (`import-delimited`, `importImage`, `loadExample`).
4. `gridEntriesHeldV1` tests `queue.sending !== null` on a boolean.

Agreed: dialog detection through shell state, `commandIngressFaultError`, paste shortcut. Paths past the gate: natural-file drop, `loadDocument` effects, backbone document replacement, check-in; spawned panel close not verified.

## Re-check: ad263265d60ebfbde, queue gate corrections (static, 2026-12-23 06:57) - agreed

The four defects are fixed (clear in place on document close only, one instance per gate, `idle` ignores queues without a grid, boolean `sending`). Open: remote replacement and spawned panel close are not gated (recorded by the author). Minor: the refused question can be asked twice; old refused entries stay after an import into the same instance.

## Trace: dependency-laws :937 and :946 (laws-m3.log; reading and log, nothing run)

Both fail on the line mutation applied alone, which only marks readers of deleted lines (`🪢️kinds/lines.rs`, `marked`) and never calculates; results travel in `update-formula-results`. The stale lines are in the laws (`for next in [alone, wrapped]`, `assert_eq!(alone, ...)`). :946: alone 5, wrapped 7 (correct). :937: wrapped not observed. This does not explain :234, :610, :674; the earlier incremental-vs-full conclusion does not cover them.

## Queue changes after the verdict, and keyboard layouts (static, 2026-12-23 07:25)

- ad263265d60ebfbde (chord extraction, gate, spawned close, role/app switch, remote replacement): agreed. Known limit: after a remote replacement, a cell with equal content still takes the entry.
- aafa010367e528522 (AltGr, `plus`, labels, capture): not agreed: Delete/Backspace no longer reaches other plugins' Delete binding from a pickable table (grid preventDefaults `clear` without an edit binding; `CELL_SELECTED_SELECTOR` claims it); Alt-only chords are claimed on a selected cell. Note: key names follow the browser language.
- Today's test-round fixes (a13ff30d2967f686d, a42e8b25231351933, a2c83bf4ec7dd7a44): not received yet.

## Today's test round: laws and code against the 06:57 backup (static, about 07:30; nothing run)

Base: `stage-backup-1223/features-large.tgz`, unpacked into `scratchpad/review-before.3RgLBq`. 28 test files and 55 other files differ.

| Changed law | Verdict | Note |
| --- | --- | --- |
| number-format `date-display` fixture and `cases.test.ts` (German) | agreed | English column unchanged; German checked by Intl |
| clipboard host-clock (shown date instead of serial) | agreed | serial still asserted |
| editor unit: settle registration, saved value read by calamine | agreed, stronger | |
| editor unit: blank address after a neighbour insert now stands | agreed | row shifts are carried by line ids |
| editor unit: RANDARRAY accepted with a host reading | agreed | |
| main window unit, canonical-save, mounted-store | agreed, stronger or equal | |
| array-laws, formula-laws (saved copy holds calculated values) | agreed | values from openpyxl/formulas fixtures |
| line commands: whole-column cases (openpyxl oracle) | agreed | |
| multi-user settle (several result operations) | agreed | |
| dependency-laws: over-budget results marked | **not agreed, narrowed** | no longer asserts that 1,000 rows are all stored (nothing marked), nor that 100,000 carry any; a carry of zero would pass |
| review-laws: a line edit without a mutation returns the snapshot | minor, narrowed | the `unwrap` caught an unexpected no-op |
| set-cells batch law starts with one filled cell | minor | the empty-sheet batch is no longer covered here |
| entries, chords, ingress-fault, poll-pacing (new) | agreed | |

| Code change | Verdict | Note |
| --- | --- | --- |
| German date display (formats 14, 22) | agreed | |
| blank operands in conditional rules | agreed, **law missing** | no rule test changed |
| duplicate sheet names | agreed | law present |
| `followerCount` | agreed, **law missing** | nothing asserts that a partial follower set is refused |
| no-op save (`holds_the_file`) | agreed | unedited-member laws exist; none added for kept calculation marks and chain |
| zip bomb check | agreed, **law missing** | no XLSX law in this diff; 200x above 16 MiB |
| results split into several operations within the edit budget | agreed | later operations dropped silently if an earlier one fails to apply (cells stay marked) |
| keyboard: Delete and Alt fixes (aafa010367e528522) | agreed | key-name words still follow the layout; decision passed on |

Not reviewed: schema JSON label additions, wgpu docs, search-items, the IDML change.

- Follow-up, key-name words (aafa010367e528522): agreed by reading. German words now follow `documentElement.lang` (set by the i18n module) on non-Apple platforms; keycaps and chord choice follow the layout.

## Performance laws, line rule, retirement wiring, part ceiling (static, about 07:40; nothing run)

| Item | Verdict | Open |
| --- | --- | --- |
| performance: typed value in a formula-free book | not agreed | `recalculation < cell_count` is not derived and grows with the sheet |
| performance: session window law | not agreed | session only sees freshly decoded snapshots |
| planning: spill gestures | not agreed | second sheet emptied, cross-sheet and 3D references gone |
| performance: rebuilt rows `<=` on undo/redo, revision split, typing | agreed | |
| over-budget, no-op line edit, empty-sheet batch laws | agreed | close the earlier points |
| every admitted line edit records its step | agreed | steps accumulate without bound; the new multi-user law has no undo step |
| `typed-entries-retirement` wiring | not agreed | asks twice; a second "no" is ignored by close-document and strands the lease in canvas-footer |
| 64 MiB part ceiling with no-op save | not agreed | save can write a part the import refuses |
| no-op save, paged members, bomb check | agreed | |

- a53907d145266fcee: the three performance laws are now agreed (ten-times-rows comparison, same-state session, both spill variants). Not compiled; its run failed to compile in `semio-plugin`. Still open: retirement wiring (ad263265d60ebfbde), 64 MiB ceiling on save (a2c83bf4ec7dd7a44).
- ad263265d60ebfbde retirement wiring: agreed (asks once). Non-blocking: entries typed between the question and the close are dropped unnamed. Still open: 64 MiB ceiling on save (a2c83bf4ec7dd7a44).
- 64 MiB ceiling on save: confirmed by a2c83bf4ec7dd7a44, not fixed yet (planned: same notice on export, limit unchanged). Unchecked: whether the export job holds a part in one buffer above 64 MiB capacity.

## Picture insertion and last queue change (static, about 07:45; nothing run)

- ad263265d60ebfbde, discard names unapplied cells: agreed.
- a13ff30d2967f686d, picture insertion: not agreed. Files above about 185 KB exceed the sync operation limit and are not refused; object id reused when the same file is inserted again; no workbook admission check for the added binary. Content checks, piecewise reading, protection, replace: agreed.
- Wider: `XlsxMutation` declares no `sync_bounded` variant, so no size is refused at authoring and `gesture_bytes` counts nothing. This makes the footprint assertion of the over-budget law empty; my earlier agreement to that law is withdrawn on this point.
- To check at hand-over (a2c83bf4ec7dd7a44, rules decided by the coordinator): saving always works; what is written opens again (64 MiB only for embedded binaries); results beyond admission left out and marked; growth refused at edit or paste; no partial file.

## Save rules (a2c83bf4ec7dd7a44), checked against the coordinator's four (static; nothing run)

| Rule | Verdict |
| --- | --- |
| saving an open workbook always works | agreed |
| what is written opens again | not agreed: `XlsxSizes::fits` omits the zip-ratio refusal (compressible pictures above 16 MiB); 64 MiB on binary parts only: agreed |
| added results left out and marked beyond admission | agreed |
| growth refused at edit or paste | open, not implemented |
| no partial file | agreed (no page before the records are written) |

Also open: no notice that results were left out. Small: the writer's file size omits zip headers.
- Ratio fix (a2c83bf4ec7dd7a44): agreed; save rule 2 now holds for the zip ratio on both save paths. Open: growth at edit or paste, left-out notice. For the coordinator: the reader refuses an Excel-made file with several large blank bitmaps as a bomb.
- Ratio removal for XLSX (a2c83bf4ec7dd7a44, coordinator decision): agreed except the memory admission, which classifies XML by name while the decoder also goes by content type (crafted file passes and exhausts memory). Small: sniffers unpack everything; no law drives the controlled decoder's bound.
- Admission by content type (a2c83bf4ec7dd7a44): agreed; ratio removal now agreed as a whole. Not compiled. Open: growth at edit or paste, left-out notice; sniffers unpack the admitted size.

## Growth at the edit, picture transport, omitted-results notice, table fix (static, about 08:20; nothing compiled or run)

Data loss and wrong numbers first. `B` = XLSX base.

| Severity | Finding | Owner |
| --- | --- | --- |
| critical | `admit_authored_edit` only on `B/✏️editor`; Strict and Transitional editors keep the default, so nothing is refused there and a grown workbook does not reopen | a2c83bf4ec7dd7a44 |
| high | `xlsx_growth_bound` is not an upper bound: line inserts with reference-dense formulas (about 3x), table column rename to 255 characters (40-60x), sheet rename with `&` (about 30x) pass without being measured | a2c83bf4ec7dd7a44 |
| high | picture file actions, drop and paste only on the base editor | a13ff30d2967f686d |
| medium | two authors, or undo after others added content, can exceed the admission | a2c83bf4ec7dd7a44 |
| medium | staged picture pieces stay (and are saved) when the insert is refused on replay | a13ff30d2967f686d |
| low | file size estimate `xml/8`; `exportMediaFile`, wgpu and MCP never show `omittedResults` | a2c83bf4ec7dd7a44 |
| low | long alt text can refuse a replace; "remember" + Cancel skips silently; delete inverse of a large picture unverified | a13ff30d2967f686d |

Agreed: kind classification, testkit-only ceiling, missing-piece refusal, forward size of the picture gesture, undo/redo as one step, a53907d145266fcee's `SUM(Sales[a])` fix, `sync_bounded` on all kinds (closes the earlier budget point).

## Second round on P/features-large: export filter, shared admission and bounds, recalculation driver (static, about 08:30; nothing compiled or run)

Paths are below `.../📕️xlsx/.../🧱️base`.

| severity | finding | owner |
|---|---|---|
| high, confirmed by reading | `🚪️io/📤️export/🧵️serializers/🦀️.rs` `unwritten()` drops ORPHANED_MEDIA_TYPE parts without checking references. A deletes a picture while B duplicates the sheet; replay delete then duplicate: `AddSheetParts` relates the copy to the orphaned media, does not restore its type; save removes the part and leaves the relationship (picture lost, Excel repairs). Revert of an insert after a duplicate likewise leaves a relationship to missing media. Fix: skip reached parts in the orphan filter; `AddSheetParts` checks internal targets and restores the type. | a13ff30d2967f686d |
| high, confirmed by reading | `🚪️io/📥️import/🧮️budget/🦀️.rs` `xlsx_growth_bound`: SetCell, SetCells, RemoveCell, InsertCell ignore shared-formula materialization (followers times formula). Typing over the master of a long filled-down formula passes as Bounded and can be unopenable. Fix: add the followers x formula term. | a2c83bf4ec7dd7a44 |
| medium (low reach), confirmed by reading | `🧬️schema/🧬️mutations/🧮️recalculation/🦀️.rs` ~96: a refused calculation becomes `Calculated::default()`, and `authored_results` then "confirms" every dependent with its old value, unmarked. Fix: on None carry only the changed areas. | a42e8b25231351933 |
| low | `unwritten()` compares paths case-sensitively and walks only from the root rels: an opened file with a differently cased target, or an unnamed part with its own rels, loses parts below it on save. | a13ff30d2967f686d |

Agreed: no part reachable by relationships is ever filtered (charts, VML, comments, custom XML, backgrounds, embedded objects); picture replace (insert first, then conditional removal); undo of a picture deletion restores the content type; shared admission in all three editors; cell format and column width bounds; work list, deferral rule, cycle detection and unverified marking.

Residual, by design: merged edits and undo are not admitted; the reserve (4 authors x 960 KiB x 18) is not a proof.

### Follow-up: cell format and layout bounds, shared-formula term (static)

- Shared-formula term (`facts.parted()` on SetCell, InsertCell, SetCells, RemoveCell): agreed, closes the high finding. Cost, low: it is workbook-wide and summed per mutation, so with long filled-down formulas every cell edit is measured (snapshot clone, edit applied twice); narrowing it to writes that hit a shared master avoids that.
- SetCellFormats bound: agreed. New cells are capped at 20,000, copied format values are inside `carried`. The comment "each existing style at most one successor" is inexact for borders (one per edge position), covered by the margin of the other terms.
- SetSheetLayout bound: agreed. Column span splits and row records stay below one record per named line.

### Follow-up: rewritten export filter and recalculation refusal (static, nothing run)

- Export filter and `AddSheetParts` revival: agreed. Closes the high orphaned-media finding and the low case/unnamed-part finding; a marked part that is targeted again is written.
- New, low: `AddSheetParts::forward` refuses any internal relationship whose target is absent, so duplicating a sheet of an opened file with a dangling relationship (for example a drawing image `Target="../NULL"`) is now refused. Fix: the author records which targets were already absent, and only the others are required.
- For decision, low: a deleted sheet's drawing, charts (with cached numbers), comments and pictures stay in the saved file as unreferenced parts. Its cells and tables are gone. Removing them would need sheet deletion to mark them.
- Refused calculation: fix agreed. A forcing input was sent to the author; the law is not written yet.

## Third round: feat-fallback stage (static, nothing run)

Approved to land; live bases match `base.sha256`. Non-blocking, low-medium: `📥️whole-pack.rs` limits decoder allocation to Pack length x `paged_snapshot_expansion` (4), so dense documents can be refused; use `SNAPSHOT_MEMORY_BYTES` for `max_total_alloc`.

## Third round: save scrub (shared strings, pivot caches, titles) and calculation changes (static, nothing run)

Save scrub (`🧽️scrub/🦀️.rs`, both lanes): no ordinary user of a shared string index is missed (only `c t="s"` of worksheet, macrosheet, dialogsheet parts uses the table; rich and phonetic text stay with a used entry; chartsheets, external links, pivot caches and table parts hold their own text). The document keeps everything.

| severity | finding |
|---|---|
| medium, by reading | A slicer or timeline on a remaining sheet connected to a pivot table on a deleted sheet: the pivot cache is dropped although `slicerCache` / `timelineCache` parts name it by id, not by relationship (Excel repairs). Keep caches while the workbook has such parts. |
| low (hardening) | The string scan follows only `sheetData/row/c` directly; wrapped cells (`mc:AlternateContent`) would lose their text on save. Scan all descendants of every XML part for `c t="s"`, and keep all text if a worksheet relationship targets a part that was not scanned. |
| high, by reading | Resizing a dynamic array sends `ReplaceArrayCells` with every cell of the old range (`recalculation/🦀️.rs` ~230, `automatic-spill.rs` ~100). With the 64 MiB array limit this passes the operation size limit (thousands of cells), so the edit of the source data is refused. Carry the range, not the empties. |
| high, suspected | A large spill (`=SEQUENCE(1000000)`) builds all cells on a copy before admission can refuse: likely memory exhaustion. Bound created cells before applying. |
| medium, confirmed | `UNIQUE(A:A,,TRUE)` over clipped columns returns an extra 0: the one trailing blank line occurs "exactly once". |
| medium-low, suspected | One-cell array `{=ABS(A1:A3)}` is evaluated as an ordinary cell (`plain_arguments`): `#VALUE!` or an intersection instead of the first element. |
| low, confirmed | `ROWS`/`COUNTBLANK` over `FILTER(A:A,A:A="")` count one blank line instead of about a million. |

Agreed: column insert skipping rows without cells at or past the column (formatted empty cells count; undo is the inverse diff), UNIQUE order, case, mixed types and -0, SUMPRODUCT clipping, spill self-check, outdated marking of results too large for a gesture, TitlesOfParts, removal of parts only a deleted sheet used. Charts elsewhere keeping cached values of a deleted sheet: agreed, Excel does the same.

Follow-up (static): both save scrub fixes approved (no cache dropped while slicer or timeline caches exist; resumable walk of all descendants, nothing emptied if a sheet target was not read). Not compiled.

## Fourth round: replaced documents, array fixes, circular components (static, nothing run)

| severity | finding | owner |
|---|---|---|
| high, by reading | `🚪️typed-entries-retirement` `replaceUnderTypedEntriesV1`: after the 3 s wait the queue of the same instance stays live. Waiting entries are told as "not written" and then sent into the replaced document (entries without `seen` have no guard; guarded ones pass where the cell looks the same). Fix: hold (mark refused) what is still queued before replacing. | ad263265d60ebfbde |
| low, suspected | `🪪️hub-actor`: entries written into the predecessor after its archive was captured are neither in the successor nor told. | ad263265d60ebfbde |
| low | `UNIQUE(VSTACK(A:A,D1:D2),,TRUE)`: the clipped flag makes the last element, real data, count as the blank tail. | a42e8b25231351933 |
| low, suspected | `settle`: a cycle that `reads_of` does not see while another one is visible is never settled (marked, not wrong). Fall back to `found` after filtering too. | a42e8b25231351933 |

Agreed: anchor-only undo of large arrays (only for arrays this calculator derives; otherwise refused above 1024 or carried whole; volatile arrays give new values, documented), 250,000-cell cap, UNIQUE exactly-once over a column, plain_arguments, Tarjan components and iteration order. Hub-actor successor gets its own queue key, so no entry reaches another document or is written twice there.

feat-fallback: my approval was wrong. The reopen law is red. The reading checked demands against the grant and the data flow, but not the turn protocol that decides whether a step's progress is kept; it took that from the file following the declared-receiver path and compiling. Re-review once the cause is known.

Follow-up: entry hold approved (queued entries are marked refused across the replacement and before telling; typing during it is held). Residual, low, suspected: the one entry in flight stays; a confirmation dialog that survives the replacement and is accepted would still write it into the new content after it was told as not written. Closing the dialog on replacement would settle it. Their 35 tests were not run by me.

## Save scrub in the 09:05 build (read, not run)

All approvals above are by reading, not run. The two red laws (`inline_text_preserves_whitespace…`, `cell_mutations_encode_escaped_text…`) compare shared-string pool entries that no cell references; the scrub blanks them by design. No referenced string is missed as far as the code reads. The reading of the scrub approval did not check existing laws that expect unreferenced entries to survive a save. Proposed: empty only entries the opened file's cells used and no written cell uses. Scrub approval counts once these are green: the two laws, `a_cell_wrapped_in_alternate_content_keeps_its_text`, and a new law that a referenced string survives edit, save and reopen.

## Scrub with the record of named strings (read, not run)

Agreed. Emptying now needs "no written cell uses it" and "some cell named it before", so an error in the record cannot blank used text. By reading, the two old laws pass unchanged (built workbooks name nothing). Low, both only keep old text in the file: `name_strings` shifts by XML child position, which differs from the entry index when the table holds other nodes (whitespace); a diff that only edits a cell's `v` text records nothing. Known: the record is lost on reload. Counts once the save-scrub laws in the table are green.

## aafa010367e528522: codec growth, paste bound, one item per turn (read, not run)

| severity | finding |
|---|---|
| high | The panic stays possible. `ArtifactPack::encode_pack` is still `encode_pack_with(..).expect(..)` (`🚪️io/💾️binary/📸️snapshot/🦀️.rs:43`), called on user snapshots at `🧊️reserved-routes` ~537 and `🗂️natural-file-and-media-artifacts` ~479. Doubling only raises the size at which it happens; file, value, row and allocation limits all still end there. Fix: return the refusal from `encode_pack` (or use `encode_pack_with` at every product caller). |
| medium, suspected | A paste packet is one `DslValue` per byte: 6.3 MiB of wire is about 6.3 million values, several hundred MB in a 512 MiB component, now admitted for every plugin. The old 4,096 check counted after decoding, but then stopped. Carry the packet as one byte value and keep the item bound. |
| low | XML decoder: `.into()` turns the finished child list into `XmlChildren` without a charge and with infallible allocation. |
| low | The live `👷️job/🏛️reserved/🦀️.rs` has CRLF endings, the staged file LF: landing rewrites every line. |
| agreed | Doubling charges every new backing cumulatively, so the charge is at least what the frontier holds (old and new during the move) and linear; a failed grow is an error. One item per turn for chained borrowed projections, bytes still summed. |

The codec charge counts the codec's own allocations, not the snapshot already held, so 512 MiB as a ceiling does not guarantee the component has that much free.

Follow-up (read, not run): paste as one bytes value with the 4,096 cap restored: agreed, closes the paste memory point. Document load and catalogue example refuse instead of panicking: agreed. Still open, high: `encode_pack` keeps its `expect` and is called on user snapshots elsewhere (`🔌️plugin-app-impl` pack query ~951, store initial digest, durable-group stage, member reference). One-item laws are `mounted_xlsx_relationship_publication_reopens` and `mounted_xlsx_calculation_properties_reopen`.

## feat-fallback, second review (read; 7 laws green in fallback-3.log)

Agreed to land. Turn protocol, damaged data (framed refused, raw covered by archive lengths) and the whole-pack path hold. Not blocking: receivers that already exist (raster, cad) also get the extra work unit, the 64-idle refusal and a 64 MiB allocation limit, untested by these laws; decoders ignoring options have no allocation bound past the up-front 4x gate.

## Cost of one typed value: full walks (read, not run)

Full walks on the path of one typed value (read, not run; features-large, paths under xlsx …/🧱️base). Counts per walk are not measured.

Start here: 67 allocations per cell fits about TWO full projections (each cell parsed with namespace_scope vectors and value strings). Put breakpoints on workbook_from_snapshot / worksheet_cells_from_xml (💡️inferences/📘️workbook ~398, ~566) and on note_full_calculation; the backtraces name the caller.

1. Whole recalculation fallback. 🧬️mutations/🧮️recalculation/🦀️.rs ~263-268 (sliced -> note_full_calculation) -> recalculated_whole ~375-401: project_workbook(before) + aligned() clone + project_workbook(after), again if arrays rewrote. EVERY edit when taken. Read the reason (Irregular, Rounds, Resize, Bindings, SharedStrings, Unreadable). Key: none needed, remove the reason.
2. validate_authority. 🧬️schema/🔺️diff/🦀️.rs ~1715 -> 📸️snapshot validate_authority -> workbook_from_snapshot(collect=false): parses every cell. Every apply whose diff is not "modified parts only" (opc change such as calc chain or orphan mark, part inserted/removed, content type) or whose rows accepts() refuses; runs in planning preview, measured admission, commit, undo. Key: validate the changed parts and rows only.
3. inputs_revision. 🧮️recalculation/🫥️outdated/🦀️.rs ~366-400: Stored::of per call, then stored.cells() re-extracts EVERY cell of EVERY area the formula reads. Once per carried dependent formula (🧾️settle ~436; ~140 when replaying on another state). Every edit under an aggregate; SUM over 50k cells = 50k extractions, m aggregates = m times. Key: value digest per row page, folded on XmlChildren lineage as xml_node_digest is, combined per area.
4. evaluated_reads (dynamic formulas, OFFSET/INDIRECT): outdated ~333-360 builds a slice and recalculates for each such formula. Key: keep the reads recorded during the calculation.
5. Slice loading: every cell of every area a dirty formula reads is projected into an XlsxWorkbook, then Calc maps and a "before" copy (dependencies/🍕️slice ~209-, 🍕️sliced/🦀️.rs). Every edit under an aggregate. Key: cache projected rows by row node lineage, or incremental aggregates.
6. table-headers.rs ~101 every_formula: project_workbook; only with tables, a changed header and an index failure.
7. Grid render, not commit: 🖥️local ~177 project_workbook when sliced() returns None and results are missing.
8. Admission: XlsxSizes::of_snapshot, XlsxGrowthFacts::of, content()/workbook_revision are lineage-cached folds (first edit only; verify with one breakpoint). When the bound is exceeded (long shared formulas) it clones and applies everything again: every edit, includes 2.
9. Dependency index build (follow_sheet fresh, every formula parsed): first edit only, unless the snapshot is decoded anew between edits and loses its lineage.

Not found: a per-edit encode_pack or whole-document digest in store or typed-operation publication (searched briefly, not exhaustive). Inverse diffs are per changed node.

## Fifth round on merged P/features-large (read, not run)

| severity | finding | owner | counts when green |
|---|---|---|---|
| high | Grid holds the pick while an entry is written (`🖼️view` ~588: `if (entries.busy || entries.sending) return`). Paste (not in `FOLLOWING_VERBS`, so not gated) and the toolbar commands, which now state no range, act on the PREVIOUS range while the grid shows the new one: type, Enter, click B, Ctrl+V overwrites A. Copy/cut wait for the queue but not for the pick effect (suspected). Fix: publish the pick at once, or make these commands wait until the owed pick is sent. | ad263265d60ebfbde, a13ff30d2967f686d | no law exists |
| medium | Sort and filter read the stored value only (`🗃️data-region/cells.rs` kind: no `v` = blank). Formulas without a stored value (files written without results, derived or unstored results, which laws now allow) sort and filter as blank. Fix: calculate them first, as copy and export do. | a53907d145266fcee | no law exists |
| medium, suspected | Closing a semantic edit with a pending callback: `recover_edit` needs `source.original()` and `custody.access`; an error there returns a failure and leaves the recovery pending, so the close (reload) would not finish. | aafa010367e528522 | a reload-close law (name asked) |
| low, suspected | `still_hold` skips the whole validation when the workbook part changes without checking its defined names. | a53907d145266fcee | dependency laws |
| agreed | Export receipt: posted work is reported instead of "awaiting". SemanticEdit forwards recovery only while closing. | | `turns::a_natural_export_is_counted_cancellable_at_every_boundary_and_keeps_unchanged_parts` |
| agreed | Plain file formulas keep intersection (ranges are arrays only under `with_ranges`); a refused entry replaces only the typed cell or its own array, occupants stay (#SPILL!). Excel "@" behaviour not verified in Excel. | | `a_plain_formula_of_a_file_keeps_its_result`, `every_readable_formula_is_entered_as_an_array_with_its_value_or_its_error` |
| agreed | Changed-only validation (no other invalid state found); parsed-row cache is a pure fold over row nodes, so edit, undo and another workbook cannot give stale rows. | | `never_silently_old` laws, `a_reader_of_an_input_without_a_stored_result_has_no_inputs_revision` |
| agreed | `tableGridAreasV1` itself. | | cell-grid tests "merged areas grow a selection", "the lines of several picks never include the lines between them" |

Follow-up: defined-names point withdrawn (the whole validation does not check them either). Sort/filter confirmed by a53907d145266fcee; fix proposed to the coordinator, not started.

Follow-up (read, not run): reload-close recovery liveness confirmed by aafa010367e528522 (custody and source outlive the recovery; an error only on a broken invariant and then returned). Medium suspicion closed, resting on the assumption that an edit with a pending callback never reports terminal. Law: mounted_array_edit_requests_calculation_and_reopens.

## Ordered command queue (read, not run): not approved

High: confirming "Store invalid entry" never stores. The dialog closes, then dispatches `store-invalid-entry` (`🗨️dialog-origin/🌐️browser` ~24) through `onAction`, which now gates it. The gate waits for the entry in flight, that entry is `asked` and waits for its cell to change, which only this command does: after `GRID_DIALOG_SETTLE_MS` (2 s) it is refused, and the command is dropped as "behind a refused entry". Fix: a command that answers the open confirmation passes the gate (exempt while a queue is `asking`); law that confirms through a dialog.
Low: retyping the same cell after a command was asked replaces the earlier entry with one behind the fence, so the command runs without either value.
Agreed: stamps at keydown, picks sent at once (the held-pick finding is closed), the exempt verbs read no selection among XLSX commands, no deadlock between turns and fences otherwise.

Follow-up (read, not run): the queue is agreed. A dialog answer passes while the queue asks, and a cell retyped behind an asked command keeps the earlier entry. Low, left: if storing a confirmed value takes over 2 s (GRID_DIALOG_SETTLE_MS) or another sheet is shown, the entry is marked refused although it was stored, and commands queued behind it are dropped.

## Early framework stages over live (read, not run)

### P/feat-history-fold step A (aafa010367e528522); bases match live
| severity | finding |
|---|---|
| medium | The status can vanish while the document still cannot be stored: a successful write of an EARLIER archive (in flight, queued or retrying) sets `writeFailure: undefined` (`📁️folder/✍️write` drain); the refusal does not drop or outrank it. It returns only on the next capture. Fix: a success clears `archive-capacity` only if its archive was captured after the refusal. |
| low, suspected | Mapping is by message text. The Rust codec says "archive exceeds its fixed byte authority" (no "document "): a refusal raised in the program would not be mapped and no status appears. Law with a really oversize document, program to status. |
| low | `hub-rejected` / `edit-not-stored` overwrite the code unconditionally; hub-only documents get no status (by design: the hub stores operations); the wgpu notice gives a time without a date; an empty archive raises the same message as an oversize one. |
Agreed: closing still asks (pending edits stay), folder poll does not clear it, native overflow clears only with a complete archive, reload shows what the folder really holds.
Counts when green: `archive-capacity` saved-state laws, the native sync unit laws, mounted `history-growth`; and a new law for the earlier-write race.

### P/feat-fallback-2 (a2c83bf4ec7dd7a44); bases match live
| severity | finding |
|---|---|
| low | The 64-idle refusal is built after the receipt covering, so it carries empty effects although the turn may have posted; cover it too. |
| low, suspected | The law lends one item and checks receipt >= posted and >= reserved rows, not that the receipt fits the grant; only the mounted ladder shows that. |
Agreed: component-wise maximum of returned and posted covers both and the reserved rows, also on failure.
Counts when green: the 8 `whole_pack_reopen` laws including the fault one, and the mounted reopen laws being built.

Follow-up (read, not run): feat-fallback-2 idle refusal now carries the posted effects; still agreed. Counts when the 8 whole_pack_reopen laws and the two mounted shell archive laws are green on a build with that change.

Follow-up (read, not run): step A now agreed. A queued or retried archive carries the refusal count and clears archive-capacity only if captured after the last refusal; the match covers the Rust codec message. Design: all four high points accepted, no switch written. P/feat-history-split (pure split and cut rules) not yet reviewed.

## P/feat-history-split (read, not run; not compiled)

| severity | finding |
|---|---|
| medium | `restricted`: `Load(_) => None` on BOTH sides. A `Load` record carries the previous document so that undoing an import restores it; one issued after the cut (the import is the last thing done) is discarded, and that document is gone. Keep it in the tail when issued after the cut, with its `edits` count reduced by the fold, or move the cut. |
| low | `side` filters edits with a nested scan (quadratic on long histories); resolved conflicts and `composition` are cloned into the tail and may still name folded ids. |
| low | The generated histories use one actor with a rising clock and no import, branch, conflict or edit without a clock; redo inside the tail is not checked. |
Agreed: the order equals the fold's `(physical, logical, actor, id)`; checkpoint, named line, redoable, open conflict, quarantine, unacknowledged, gesture/transaction and later undo/supersede rules hold the cut; dependencies on dropped names are removed.
Counts when its two laws are green plus one with an import after the cut.

## feat-history-split: Load MEDIUM and lows, re-read

AGREED (read, not run). An import after the last folded edit stays in the tail (head naming a folded edit becomes none, `edits` reduced by the cut); an older one is dropped. Counts only when the split laws are green, including `an_import_after_the_cut_keeps_its_way_back`, on a compiled build (none yet).

## feat-fallback-2: whole-pack.rs 11:35 (copy per step, dense-file refusal)

AGREED (read; laws green in laws-fb8.log 8/8 and laws-fb7.log shell archive laws). Hash and decode read the same pages. About 480 MiB of 512 at the very limit. LOW: an uncompressed image made of one separator byte value would be refused; capacity is receipted as retained although the copy is dropped.

## features-large memory admission (a13ff30d2967f686d) and read-back/save shortcuts (a2c83bf4ec7dd7a44, feat-fallback-4)

All by reading; nothing compiled or run by me.

Memory admission: NOT approved.
- MEDIUM, a deletion can be refused. `base/🚪️io/📥️import/🧮️budget` `admit_xlsx_growth_within` refuses on net growth whatever the gesture is. `DeleteLines` writes `#REF!` into referring formulas, clearing a denominator writes `#DIV/0!` results, and writing to a shared-formula master writes the formula into every follower. Input: a workbook at the ceiling (or past it after others' edits) with `=A1+1` in 1,000 rows, delete row 1: the net XML grows, `growth > free` or `!sizes.fits(memory)` refuses, and the message says deleting rows still works. Fix: a gesture whose authored mutations only remove or clear (their recalculation results included) is never refused. Law: that case at free memory 0.
- LOW, the measured path clones (binary parts are copied) and applies before the store applies again; near a full memory it can trap instead of refusing. `UpdateFormulaResults` bounds by the whole XML, so a recalculating edit in a workbook above about 1.7 MiB of XML is always applied twice.
- Note: growing edits are admitted below 392 MiB / 115 = about 3.4 MiB of XML, files open below about 3.9 MiB; the 100,000-cell book (3.16 MiB) has about 0.25 MiB of XML left.
- Holds: undo, redo and history edits do not pass the admission; incoming edits (`ingest_remote`, merge) do not pass it; it runs before the store admits the batch, so a refusal changes nothing (streamed transactions: XLSX emits none).

Read-back and save shortcuts: AGREED.
- Another document is still refused (id, schema, genesis pack digest). Known ids with other content were ignored before too. The archive save writes the same pack and history bytes.
- LOW, damaged operation payloads under known ids are now silent: the merge answers `merged 0, ahead 0`, nothing is saved, and the damaged file stays until the next edit; the next open would refuse it. Before, the parse reported it. Fix: take the shortcut with `ahead 0` only when the history bytes are the ones last written, or save over it.

`whole-pack.rs` counting separators only in UTF-8 text without NUL: AGREED; it removes my uncompressed-image remark.

## Read-back shortcut: fix of the hidden-damage LOW (features-large, 13:14)

AGREED (read, not run). Under known ids each forward payload must equal the encoding of the held operation and each inverse must decode, else `ahead >= 1` and the healthy history is written over. Left: damaged transition records, an inverse damaged but still decodable. Counts when `a_read_back_of_held_events_parses_no_pair_and_heals_damage` is green.

## features-large re-read: deletion admission and `namedStrings` (a13ff30d2967f686d)

AGREED, both (read, not run).
- `xlsx_takes_away`: row and column deletion (with its pivot removals and results), sheet removal and clearing are admitted by kind. My MEDIUM is closed. LOW left: a deletion that parts a large shared formula is admitted unchecked, although it can write the formula into every follower.
- `namedStrings`: indices move with removed and inserted table entries, both apply paths record them, binary, paged and SQLite decoders read the field in the written order. It only widens what a save may blank among strings a cell once named; a string still referenced is kept.

## features-large reactor lazy slots and boxed instance registries (a53907d145266fcee)

AGREED (read, not run). Probes read resident slots only, inserts still build the table, a returned invocation owner keeps its box. The one Box per insert is not receipted; no runtime check observes it, and an insert-only capacity quote could starve a step offered none. Counts when the reactor, job and turn laws are green on a compiled build.

## design-held-import-1223.md (a53907d145266fcee), before code

Change before code (by reading).
- The received genesis pack must be kept (`genesis.pack()` is what every save writes); use `from_verified_pack(Some(S), pack, digest, ..)` as the paged path does. The design's `AdmittedArtifactGenesis::admitted(S, digest)` does not exist.
- The identity stamp changes only the `.spr`. `S == decode(pack)` is not given: opt in per codec, with a law comparing all carried state and the re-encoded pack.
- Replacement loads only, taken after the pages are hashed and before a receiver is born; same size refusals as decoding.
- Retirement: maintenance and close ladders, the app's snapshot retirement demands; finished before a differing load is decoded. Fill the slot only on outbox acceptance; other publication routes retire the hold; release on any other edit or load.

## design-compact-nodes.md (a2c83bf4ec7dd7a44), before code

- Step 1 (exact capacities): agree. Stored bytes and digests content-based: agree.
- Step 2 `One(Arc<XmlNode>)`: change. HIGH: lineage and page values live on the root page, so a one-child list loses them: `OriginMark` reads 0 (any snapshot "holds"), the planned reading is dropped, the dependency index is rebuilt each time. `One` must carry slots across `One`/`Page` changes. Cover `changed_ranges`, `sequence_identity`, `same_pages`, non-recursive digest and retirement, `make_mut` and rebirth receipts.

## Sort and filter of unstored formulas, re-read in features-large (aafa010367e528522)

AGREED (read, not run): absent and `ca`-marked results are calculated, the mutation carries the decision.
- LOW: `calculated_kinds` passes a default environment. Clock and entropy come from the held reading once anything was shown with a clock; the notation does not, so in a German session a formula coercing "1,5" sorts and filters differently from what is shown. Pass the job's host environment (`job.rs` has it).
- LOW: `SortRun::step` calculates per 4,096-row slab; a long dependent chain without stored results is recalculated up to each slab inside one turn each (25 times at 100,000 rows). Calculate once per key and keep it.
Counts when `sorting_and_filtering_formulas_do_not_depend_on_whether_their_results_are_stored` and the unstored-results law are green.

## Folder compare-and-append, features-large (aafa010367e528522), by reading

NOT approved. Nothing compiled or run by me.

1. HIGH (2, confirmation for another archive). `localDocumentArchiveHolds` names no archive and `acknowledgeFolderRead` takes the latest read. A is merging, B is read back, A's `holds()` arrives: the base becomes B, `merged(ahead)` writes A plus own edits on base B, the server accepts, B's edits leave the folder until B is merged; a close or a failed merge in between keeps them out. Before the first confirmation `noteFolderRead` moves the base on every read. Fix: the confirmation carries the digest (or a sequence number) of what was merged. Law: two reads before one confirmation.
2. MEDIUM (4). The native `compact` refuses when the newest record lacks history an earlier one holds (`shortened_document`); the dev server's `compactEventLog` has no such guard, so with finding 1 it can delete the only copy of B. Appended tails are kept.
3. MEDIUM. After a 409 whose merge answers `ahead 0` (the folder already holds our edits, two tabs on a hub), nothing is written: pending edits are never released and `external-divergence` stays, since it clears only on a write or an echo in merge mode.
4. MEDIUM (2, after 8). The queue stops, keeps the write and never takes the stored archive as base, so every later edit meets 409 again; only another folder change heals it. The person reads "The folder changed outside this app", with no way out named; close asks to discard and `beforeunload` warns, discarding loses the edits. Fix: reset the count per new capture, or retry with backoff. A program that never confirms is in this state after one 409.
5. MEDIUM (1, lock). Two waiters on one stale lock: the second renames away the first's fresh lock, two writers, and torn-tail truncation can cut the other's record. A holder asleep for more than 30 s loses its lock and then removes the thief's. No owner token. One machine only: a replicated or synced folder gives no exclusion, a replicated `.lock` blocks, and a future mtime is never stale. A crash blocks writes for 30 s (each attempt fails after 10 s); the dev server blocks its event loop while waiting (`Atomics.wait`).
6. HIGH for a native user, not new (3). `folder_diverged` is cleared only if the watcher finds the held archive back (or none). Otherwise nothing is written until the actor is gone, and every edit since is lost on close. Native needs the same merge-and-retry, or an export of the unsaved archive.
7. LOW (suspected). Native `held` treats a newest record that is a pack/`.spr` put as "none" and overwrites it; the plain-folder endpoint compares and writes without the lock.
8. Raw read (5): agreed. It needs `raw=1` and no client code sends it.

Undo rule (6). Actor ids cannot separate tabs: hub ids are equal for two tabs, and ids of other live tabs are in the device list, so their edits present at load count as own. Harmful: Ctrl+Z silently reverts work from another window (reversible by redo there). Smallest honest solution: (a) an edit ingested from elsewhere after load is never own, whatever its actor (the store knows the origin); (b) hand the earlier ids only when this page is the only one holding a per-document Web Lock. With a second live tab, reload reaches own page only, and says so.

## Folder compare-and-append, re-read in stages/cas (by reading)

Closed: the confirmation names the merged archive and the base never returns to an older read; 409 after many tries is paced, not given up; lock takeover with owner token (one machine, stated); dev compaction keeps uncovered snapshots; a diverged native folder can merge.

Open:
1. MEDIUM, TS. `acknowledgeFolderRead` with `ahead 0` calls `dropSupersededFolderArchive`, which drops `queue.next`. An edit made after the merge and queued before the confirmation arrives is never written; it stays pending until another edit and is lost on close. Drop only a queued write whose `covered` lies within the forestalled edits, or none.
2. MEDIUM, TS. The watcher path in `📁️folder/🟦️.ts` drops the queued write without noting it as forestalled, so a merge with `ahead 0` releases nothing and `external-divergence` stays.
3. MEDIUM, Rust. The first divergence schedules no retry: `diverge_folder` runs inside `persist_write_archive` while `unsaved` is still `None`; `commit_archive` sets it afterwards. Only a further watcher event heals it; without a watcher, never. Schedule in the failure branch of `commit_archive`.
4. MEDIUM, Rust, restored `.unsaved`. Its operations are appended to the folder but not delivered to the program (only foreign ones are), so a whole archive from the program removes them. With no archive in the folder at start `restore_unsaved_record` returns, and the first successful write deletes the record.
LOW: before the first confirmation, or with no base, a handed-out read still moves the base; `retryLater` keeps the old base after the archive was deleted; two native processes share one record file; (suspected) re-appended local operations become one edit each, so undo grouping changes. Still open as stated by the author: the pack/`.spr` newest record reads as none.

## stages/cas, second re-read (by reading)

AGREED: TS 1 and 2, Rust 3, and Rust 4 for a folder without an archive.

NOT approved, HIGH: a restored record beside an existing folder archive. `setup` sets `folder_held_hash` to the folder's archive, then `restore_unsaved_record` only sets `folder_diverged`. The retry probes `Held`, not `Foreign`, and calls `commit_archive`, which `persist_write_archive` refuses because of `folder_diverged`: it loops, never merges, the program never gets the restored edits, and every later edit is appended to the record only. If a watcher event comes, `handle_external_change` takes `Held`, clears the flag and writes the old record over the folder archive on a matching base: edits others stored since the record are erased. Fix: while `folder_diverged`, both `retry_folder_write` and `handle_external_change` merge whatever the probe says (or restore merges itself). Law: record made from archive A, folder now holds A plus another writer's edit, after restart both edits are on disk and in the program, with `watch_external` on and off. The new law uses an archive equal to the record's base, so it cannot see this.


## stages/cas, third re-read (by reading)

AGREED: while diverged, retry and external change merge whatever the probe says; an absent folder takes the unsaved archive. My HIGH is closed. Left open as before: the LOWs (base moving on hand-out before the first confirmation, stale base on retry after deletion, one record file for two native processes, undo grouping of re-appended edits, a pack/`.spr` newest record read as none).

## stages/own-actors (ae4a2f5ebf8f3b0b9), by reading

NOT approved. Nothing compiled or run by me.

1. HIGH. A hub refuses a whole command batch when any envelope's actor differs from the socket's (`🌎️hub/🏗️bootstrap/🔌️document-socket`, `socket subject actor mismatch`). Undo and redo are now authored as the edit's own actor (`commit_transition_as(edit_author)`), so undoing a loaded edit of an earlier id on a hub document is refused and retracted: the undo springs back while `can_undo` stays true, and it is the newest candidate again. Edits queued in the same batch would be refused with it (batch composition not traced). Before this stage such a revert was never authored. Fix: offer as `Loaded` only what the hub will take (the session's actor) on a hub document, or let the hub and the fold accept a revert authored by the session for an earlier id it can attest. Law against the real socket check.
2. HIGH (question 1 and 2). `EditOwnership::carry` returns the created ids and the list, not `arrived`. After a load of the same document in the same instance (undo of a load, restore, import: `🪜️maintenance-ladder`) every entry that had arrived from elsewhere counts as present at load. Input: tab B's id is listed (one device list, or equal hub ids); B's edit arrives in A; A undoes a file load; Ctrl+Z in A reverts B's edit. Fix: carry `arrived` too, and for a replacement of the same document treat every id the displaced log did not hold and this instance did not create as arrived. Law.
3. MEDIUM, not new but against the rule: `kept_document_due` does not ask who made the load record, so Ctrl+Z can restore the document from before another person's load.
4. To settle with the shell stage: it drops the page's current actor from the list. Where an id is stable across reloads (hub ids), exactly the earlier edits of that id are then missing.
5. LOW: a member added after the load is wholly "present at load"; with a non-empty list `edit_origin` searches the log per applied id on every `can_undo` (cost not measured); a requested transaction id (`os.artifact/…`) applied by several replicas is "created" on each.

Answers. (1) `OwnActors` arrives only as a host channel command; no other path into the list found; ids of created edits are random per store, so carrying them cannot claim another document's edits. (2) finding 2. (3) remote edits and transitions are noted as arrived on all ingest paths found (backbone, merge, atomic batch); retraction keeps the marks; compaction keeps ids. (4) undo of a non-tail edit goes through the same conflict path; redo ends after a newer own edit. (5) agreed: the mark lives only in the store; only the revert's author field differs (finding 1). (6) agreed: `can_undo`, the history rows and supersede undo use one predicate (`transition_is_own`), so they do not promise what undo will not do.

## Follow-up (not repaired by stages/own-actors): undo of another person's load

MEDIUM, exists in live. `kept_document_due` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏪️stores/📥️staging/🧵️instance-root/🦀️.rs:33`) takes the newest
load record of the log (`kept_load_header`, `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io/📝️text/📥️kept-document/🦀️.rs:45`) without asking who wrote it, so
Ctrl+Z (and `can_undo`) can restore the document from before another person's load. Not a one-line change: the header carries
no author, and the load record of this page's own load is written into the archive, not through the store, so the ownership of
`stages/own-actors` does not yet mark it as created here.


## stages/own-actors, re-read (by reading)

Closed: every undo and redo is authored by this instance, so the hub's actor check passes; `carry` keeps arrived ids and marks held ids the earlier log lacked. (After undoing a load, edits from before it count as arrived unless created here: safe, less undoable.) The mark survives the `.spr` records.

Open:
1. MEDIUM. The ops text has no field for it: `OpsHeaderLine::Revert`/`Reinstate` carry neither print nor parse `observed` (`🚪️io/📝️text`, files `🗒️text-files-parsed-document-and-ops-log` and `🔁️replay-ops-and-document-parsing`; only `Supersede` does). A take-over revert read back from text is refused by the fold and the undone edit returns. Add the field; law: print, parse, same effective history.
2. Decision, not a defect of the rule as built: the fold's refusal of a foreign revert now yields to any client that sets `observed` to one of the named operations, and the hub checks only the sender's actor. A writer could always overwrite content, but could not withdraw another actor's edit. It stays visible under the sender's actor and is reversible. Accept it knowingly, or have the hub verify that the taken-over actor was issued to the same account.


## stages/delete-document (aafa010367e528522), by reading

Sound: only an app-storage folder, never a hub or file entry; compare under the writer lock; rename to a tombstone before removing; symlinks are not followed; unsaved native records refuse.

To fix before landing:
1. MEDIUM. The request's `documentId` is not tied to the folder. The server reads that id's newest archive, and for an id the log does not hold it is "none", which `if-none-match: *` matches: the whole folder goes, with whatever other documents its log holds. Admission accepts an explicit target folder, so two entries can share one. Refuse when the log holds a put of any other document (and, with `if-none-match`, any archive or pack/`.spr` put at all). Both twins; law.

LOW: `isShared` looks only at open sessions, which the next line refuses anyway, so `shared` never occurs for a closed document; the digest is read at deletion time, not when the person was asked, so changes made while the question stood are deleted; a tab or native process that still holds the document can recreate the folder afterwards (its own edits are kept); `appDocumentFolder` checks the two parent names, not the app's data directory; pack/`.spr` puts read as "none" (as before).


## stages/own-actors, third read

AGREED. The hub now takes a marked revert or reinstate only for operations its own log records under the sender (unknown author refused), which closes the trust point for hub documents; a client under a `hub.v1.` id offers only that id's entries, so it never sends what would be refused; the ops text carries `observed`. Folder and file collaborators can still take over each other's edits with a marked transition; they can already rewrite the whole file.

For the shell stage, now decisive (MEDIUM): its list omits the page's current actor. Under a hub id that stays the same across reloads, those are the only entries the store would offer, so after a reload nothing earlier is undoable on a hub document (today it is). Hand the current id too when it is a hub id.


## stages/delete-document, re-read (by reading)

Closed: only the one named, known, readable document and only known files; decided with the rename under the writer lock; the version is the one seen when asked; the Web Lock, outbox check and native open mark close the "open elsewhere" cases.

1. MEDIUM. The dev server refuses every PUT to a folder in `deletedFolders` until it restarts, also a creation (`if-none-match: *`), and gives its watch a no-op. The folder is named by the document id, so a document with that id added again is never saved (409, `external-divergence`). Clear the entry on a write with no base; the "base without a log" refusal already stops stale pages. Law: delete, add again, save.
2. MEDIUM, a changed behaviour beyond deletion. A folder that held an archive and holds none is never written again, for any folder, also one removed or emptied by another program or a sync tool: TS keeps the base and meets 409 for good, native retries and cannot even keep its `.unsaved` record when `.semio` is gone. The edits are lost on close; before, the folder was made again. Limit the rule to app-storage folders, or give the person "save here again".
3. LOW: the TS `storedDocumentIds` lists archive puts only, so another document held only as pack/`.spr` puts is not seen (the native twin uses its own list; check it counts them); native tombstones are named by pid, so a failed removal blocks the next; native drops `open.lock` just before the rename.



## stages/delete-document, third read

AGREED: a write with no base clears the server's deletion memory; "never remake" applies only to app-storage documents (server, worker, native), so a chosen folder removed elsewhere is written again; all record kinds count; tombstone names are unique. LOW: a watch subscribed between the deletion and the first new write gets no changes until it reconnects.

## stages/delete-document, fourth read ("do not recreate" only after a deletion here)

AGREED (read, not run). The server remembers the deleted folder and the deleted archive and answers `deleted: true`; the worker then keeps the edits and says so; any other disappearance is a plain conflict and the complete archive is written again with a notice; the native side writes it again too. My earlier MEDIUM about folders removed elsewhere is closed. Counts when the route, storage, shell, conflict, compare-and-append and hub durability laws are green and the Rust twin compiles and passes. LOW: the memory is gone after a server restart, so a page still holding a deleted document would write it again (that needs a page the open checks did not see); the native comment above the `Ok(None)` merge arm still says nothing is made again.

## Effect byte fields as octets (features-large) and stages/memory wire effects (21:10)

YES, include (read, not run). Only the guest-internal effect wire changes; host encoders write from the typed `Effect`; nothing persisted holds the value form; `from_value` accepts octets, base64 and arrays. Freeing each effect after decoding loses nothing: the bytes live through the iteration and the fallback decodes them again. LOW: the serde fallback in `decode_wire_effect` rejects the base64 form of byte fields. Counts when `effect-octets` and `wire-effect-round-trip` are green.

## Effect wire, narrowed difference (a53907d145266fcee, 8 files against xlsx-next, 21:30)

YES, include (read, not run). Only `pack`/`spr` of the two document effects cross as octets; the record encoder never chunks them; all decoding goes through `decode_wire_effect`, which takes both forms. This replaces the earlier `Effect` codec change. LOW: `take_document_octets` empties `pack` before checking `spr`. Counts when `wire-effect-round-trip` is green.

## Effect wire octets for every growing byte field (builder 6bc63623, decode 0301383f, law c5637cb7)

YES (read, not run). All `Vec<u8>` fields of `Effect`, the clipboard fragment and the respond outcome are covered or are the stated exceptions; wire member names match the codec names; member order matches field order; absent optional fields take the old path; all-or-nothing on decode. Counts when `wire-effect-round-trip` is green.

## stages/own-actors: paths of a marked Revert (ae4a2f5ebf8f3b0b9)

Confirmed by reading: socket commands, atomic packets and agents all reach `engine.submit` under the socket actor; no other hub route submits client envelopes. No law for the atomic route. Not reviewed: members inheriting the actor list, and `stages/own-actors-gestures`.

## stages/own-actors: members added later

AGREED (read, not run): `member_carry` marks everything a later member holds as arrived once anything has arrived in the parent. Counts when the extended own-actors law is green.

## stages/own-actors: atomic-route law

AGREED (read, not run): `a_history_transition_forging_the_take_over_mark_is_refused_in_an_atomic_batch` covers the missing route (refusal code and unchanged head). Counts when green (job 245).

## Source Apply and shared strings (xlsx-memory), read, not run

Agreed. sha256 prefixes of all 7 files matched.

- A string in use cannot be emptied: the save decides by index from every written cell and verifies every used entry before it replaces the table. Rich text, phonetic text, equal texts, two sheets and strings turned shared are index uses; table headers and pivot caches do not point into the table; an unread sheet or unreadable index keeps the table as held.
- Unchanged Apply: the fix changes no saved content. That Apply drops the kept source bytes, so parts are written anew, was so before.
- Undo, redo, reload: the replaced pack carries its own record; the law covers all three.
- Another person: nothing added by this fix. Not checked: whether the command lane refuses an Apply of source text older than the document.
- Old text that stays (as after a grid delete): cached results of uncalculable formulas, chart caches, items of a pivot cache still used, comments, data validations, defined names, custom properties, thumbnail.

LOW (confirmed by reading): `🧱️base/🧬️schema/📸️snapshot/🧾️sources/🦀️.rs`, `keep_named_strings`, `!foreign.contains(text)`. Input: in the source, change the text of an entry no cell names, or add one without a cell. Result: the saved file holds it empty (the document keeps it). Fix: after a table change take the entries whose text is in `owned`, then add `named_strings` of every part of `after`. Law: an edited unnamed entry is still in the saved file.

LOW: the hook recalculates with the default environment (no host clock or notation), unlike a grid edit.

## Save sequence (archive read once, no wait for the folder), read, not run

Agreed: the delivered file is not older than the revision the round started on.

- MEDIUM (confirmed by reading): `📤️document-transfer-tabs/🔶️scope/🟦️.tsx`, `handOver: (kept) => kept.submit()`. "File saved" no longer means the folder holds the document, and only typed grid entries have a `beforeunload` guard. Input: Save, then reload or quit while the PUT is in flight or retrying. Result: the folder keeps the older state (the download has it). Closing the program inside the app still waits for the read-back. Fix: guard unload while a folder document has a write in flight, queued or failed.
- LOW: six attempts, then the generic `file-save-failed` without reason or retry; each attempt also sends the whole archive to the folder.
- LOW: on the segmented path (XLSX) `sameRevision` is no longer the `beforeDelivery`; `downloadDeclaredMediaFileV1` compares with its own later read, so the file can be newer than the round's revision, never older. The doc comment of `saveRevisionV1` says otherwise.
- LOW, as before: the submit sends no `localDocumentArchiveCapture`, so edits made between read and post can be counted as written until the next automatic write.
- Suspected, as before: the `performShellOwnedTransferV1` call of the input funnel passes no typed-entry gate (the command bar and Ctrl+S do); a command still running as a job is in no file exported before it commits.
- Suspected: only the parent revision is compared, so a member document changed during the export goes unnoticed (the old archive comparison saw it).
