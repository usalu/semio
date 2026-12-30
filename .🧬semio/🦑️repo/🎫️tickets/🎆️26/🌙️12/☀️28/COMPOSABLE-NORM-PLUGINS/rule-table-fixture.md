# Norm rule-table fixture

The full test run `20261229T154205969Z-82764-ce58r5` exposed a stale VDI rule-table example: `change-curve-points` now uses imperative address handling and has no `SetFieldRule` entry. The current taxonomy fixture already represents its edits as an empty list. The six other examples resolved, including both EN1997 multi-path cases.

Replaced that example with the current VDI `change-record-extensions` table rule and checked its ID and index selectors. The Rust implementation and Cargo inputs are unchanged.

Focused Bun run `20261229T154431304Z-87278-eqffer`: 3 passed, 0 failed, 27 assertions, including the SQLite uniqueness comparison. The full suite was not rerun.
