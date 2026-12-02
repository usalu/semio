# XLSX history reload fidelity (2026-11-30)

Check: `persistence:mutation-rows-survive-reload` in `e2e-history.ts` (8 mutation rows before reload, 9 after, some rows "raw").

## Finding: no product defect; the check compared two different documents states

Instrumented the check (full seq:label dump before and after, `hist-en9.log`):

- Live (before): mutation rows seq 3, 4, 5, 11, 12, 14, 20, 22 = 8.
- Reloaded: 9 mutation rows + the "History edited" transition row.
- The ninth row is the `A1 = -1` edit that `e2e-history.ts` makes in the `archive` section AFTER the `rowsBeforeArchive` snapshot, on the same (kept) document. The reloaded document correctly contains it; the snapshot did not. Every earlier row maps one-to-one (same order, same labels, same count), the transition row is present once (a history edit is a supersede transition, not a new edit, so no replacement edit row exists).

## "Raw" rows are identical live and after reload

`Set Cell set-cell address=7b22...` rows exist live too (seq 12, 14, 20) and after reload (5, 6, 7). They are edits that are not applied at the time (undone by checkpoint checkout / alternative switch). `history_row` (`🧵️instance/👷️jobs/📥️staging/📨️dispatch/🦀️.rs`) reads mutation rows only through `applied_edit_mutations`, so an unapplied edit has no mutation children, and the panel (`⏪️time-travel/🪟️panel/🛬️lifted/🎮️command/🦀️.rs`) then shows the edit's printed op lines (`print_op`) as the row description. The row label itself is localized ("Set Cell" / German label) in both cases; only the description is the unlocalized printed op. Same projection live and reloaded (backfill builds the same `CommandView` from the persisted edits), so fidelity holds.
Open design point, not changed: the description for unapplied rows should show localized leaf labels instead of `print_op` text (needs a locale-aware preview, `CommandView::op_lines` is `Vec<String>`); touches the wasm.

## Changes

- `e2e-history.ts`: after the `-1` edit the ledger snapshot is retaken (`rowsBeforeArchive`); new check `persistence:mutation-rows-identical-to-live` compares the ordered full labels of live vs reloaded mutation rows (so a lost grouping, extra or unlocalized row fails in both locales); the existing count check stays.
- No product code changed, no wasm rebuild.

## Regression coverage

- Browser: the two checks above (en, de).
- Native: the existing `a_history_edit_is_its_own_row_locally_remotely_and_after_reload` (`🧪️tests/🧪️time-travel-part-1/🪞️replicas-and-history-edit-rows/🦀️.rs`) and `assert_documents_reload_identically` already pin the backfill; no new native test added since nothing in the product changed (not run here).

## Results

`e2e-history.ts en`: exit 0 (all checks, `🗑️generated/hist-en10.log`). `de`: exit 0 (`🗑️generated/hist-de10.log`).
