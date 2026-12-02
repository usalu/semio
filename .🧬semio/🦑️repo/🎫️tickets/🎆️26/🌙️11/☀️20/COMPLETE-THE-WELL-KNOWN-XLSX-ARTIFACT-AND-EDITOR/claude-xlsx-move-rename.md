# XLSX edit rules: moveSnapshotValue / renameSnapshotKey

## Design
- `MoveValue` on a `<sheet>` child of `<sheets>` in `xl/workbook.xml` raises the new mutation `move-sheet` (`MoveSheet { name, index }`, own leaf `🧬️mutations/↕️move-sheet`, binary tag 16, inverse = move back).
  The plan (`canonical_edit::move_sheet_plan`) reorders `<sheet>` in workbook.xml, keeps `sheetId`/`r:id`, rels and content types untouched (they are keyed by id/path, not order),
  re-points `definedName@localSheetId` and `workbookView@activeTab`/`firstSheet` to the sheet's new position. Formula references use sheet names and so stay correct.
  A move to the same position yields no mutation (no-op).
- Everything else gets a specific localized refusal (en+de, `xlsx_edit_fault_notices`) instead of `unsupported-path`:
  `shared-string-unmovable`, `cell-unmovable`, `workbook-node-unmovable`, `sheet-move-target`, `package-entry-unmovable` (OPC relationships/content types), `part-unmovable`,
  `key-unrenamable` (every `RenameKey`: tree keys are fixed by the format; a sheet name is an attribute VALUE, renamed through `setSnapshotValue` -> `rename-sheet`).
- `move-sheet` is registered in the mutation enum, KINDS, text grammar, graphql/proto/ts schema, oracle dispatch (grid), feature table, third-party pairs and artifact definition; strict/transitional subsets mirror it.

## Files
- `.../🧱️base/🧬️schema/🧬️mutations/↕️move-sheet/` (leaf, schema), `🧭️canonical-edit/🦀️.rs` (`move_sheet_plan`), `🧭️edit-rules/🦀️.rs` (+ `🧪️tests/🦀️.rs`), `🧬️mutations/🦀️.rs`, `🧪️tests/🔬️unit/🦀️.rs` (law + openpyxl oracle test).
- Language-agnostic: `🧪️tests/🧫️fixtures/↕️sheet-reorder/` (5 cases, openpyxl `move_sheet`, `🔣️.json` expectations read back by openpyxl), `↕️move-sheet-applied/` (grid pair), `🔭️third-party-pairs/🔣️.json`, `🔀️mutate-xlsx-ecma-376/🥒️.feature`, oracle table `🔮️oracles/🔣️.json`.
- Generator: `claude-xlsx-move-oracle.py` (`.venv/bin/python -I`). Gate scripts: `claude-move-rename-gate.sh`, `claude-move-rename-cargo.sh`.

## Test runs
- Repo gate `repo run @semio-tech/stdio-xlsx-rs:test`: attempt 1 compiled and ran but aborted in source admission (`process.source.boundary-exceeded` / `read-bytes-exceeded`, caused by concurrent edits of other agents), exit 145; attempts 2-3 ended after "Planning 1 targets / 1 stale" with exit 1 without running (host saturated, other agents' gates were SIGKILLed the same way).
- Direct cargo in a private target dir was SIGTERMed (143) three times mid-dependency-compile by the host. See the result section below for the last attempt.
- Coordinator note on `snapshot_edit_fault` E0425: the item exists and is re-exported (`contract/✏️editing/📨️action-bridge`, pub use); no further change needed on my side.

## Result
- All four direct-cargo attempts exited 143 (SIGTERM from the host) during dependency compilation, before reaching the xlsx crates; no compile error was reported in any log (`🗑️generated/move-rename/cargo*.log`, `test-attempt*.log`).
- Therefore the new tests (`moving_a_sheet_entry_reorders…`, `every_move_but_a_sheet_reorder_is_refused…`, `renaming_a_key_is_refused…`, `every_refusal_this_vocabulary_raises_has_a_notice_in_both_languages`, `move_sheet_apply_inverse_and_refusals`, `moving_a_sheet_matches_the_openpyxl_oracle_through_save_and_undo`) are written but NOT yet confirmed green. Exit codes: repo gate 145 / 1 / 1 (infrastructure), cargo 143 x4.
- Next step for whoever owns a quiet gate slot: `repo run @semio-tech/stdio-xlsx-rs:test --lang=en --output=stream` with `SEMIO_XLSX_MOVE_SAVE_DIR` set, then check the saved workbooks with openpyxl (`.venv/bin/python -I`, `load_workbook(...).sheetnames`).
