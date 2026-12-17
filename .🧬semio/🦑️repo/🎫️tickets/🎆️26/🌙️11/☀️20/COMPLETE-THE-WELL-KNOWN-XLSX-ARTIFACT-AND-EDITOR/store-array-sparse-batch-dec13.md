# Empty destinations and row grouping for sparse XLSX paste

The staged Store path now completes an empty value over a verified missing cell or row without creating XML. It rechecks the exact original worksheet, dense value, vacancy witness and fresh source action. A successful turn acknowledges the selected scanner location and releases the witness. It spends two Work units on those metadata actions and reports no retained allocation. The next destination can proceed on the same scan.

The new batch planner groups destinations by original physical row. It records additions and removals separately and finishes each original row before taking the next one. It collects missing-row outcomes for one final sheetData merge. This keeps original row indices valid while existing row edits run. Empty-only vacant rows contribute zero new children. The planner refuses a changed or replayed target, an early final merge, a foreign site, and inconsistent physical ordering.

## Verification

Run `20261213T133751094Z-31959-4m6ahl` passed four composed tests. The vacancy test exercised both a missing cell and a missing row, including a short grant, a repeated commitment, a subsequent destination and the final scan seal. It verified that the original XML was unchanged. The numeric and Boolean paths and their openpyxl reopen checks still passed. The fixture mounts actual scanning and scalar logic with modeled Store effects.

Run `20261213T133735466Z-31784-vw7myi` passed four batch planning tests. SQLite independently reproduced all five row summaries, including two new rows and an existing row containing replacement, insertion and removal instructions. These tests cover the scheduling metadata. The parent still has to execute the selected row and sheet operations on its private XML.

The separate new-row author stages the qualified row name, explicit row coordinate and exact ordered child backing. Its focused assembly and partial-ownership tests passed with modeled close control. [Row author](🗑️generated/store-array-vacant-row/row.rs)

## Remaining integration

The containing owner must retain authored row and cell insertions while it scans and finish the selected row before moving its original physical indices. The current native vector merge handles insertion, so occupied-cell removal still needs a paid original-child handoff integrated into that same merge. The grouped planner and numeric author are staged in the ticket. The registered Store, cancellation, undo, archive and platform acceptance remain open.

[Batch reproducer](🗑️generated/store-array-sparse-batch/verify.py) · [Vacancy reproducer](🗑️generated/store-array-vacant-route/verify.py)
