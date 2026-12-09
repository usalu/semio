# Navigator worksheet lifecycle

Worksheet add, rename, move and remove are now interactive in the editor navigator. They stay the same app commands, so the command palette path still works. The viewer navigator is unchanged and read-only.

`PW` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin`
`BASE` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base`

## Design

- Each editor row is a pick row with its controls as an open child row, the same mechanism as the stdio contract details tree: bound `ui::input` and `ui::button`, charged to the window ledger with `try_debit_row_chrome`.
- `RowAction` was not usable. All verbs of one row share one `RowTarget` argument map, but move up and move down need different `position` values.
- Rename is an inline input (`commit: blur`, draft target `stdio-input.v1/...`) bound on `Commit` to `rename-worksheet` with `name` = the row. The committed text arrives as `value`.
- Move is up/down buttons bound to `move-worksheet` with `name` and the computed 1-based `position`. Drag and drop was not used: the tree kit only offers `draggable` plus a tree-wide `Drop` action with no per-row position.
- Remove is a button bound to `remove-worksheet`. It is disabled with an accessible reason on the last sheet.
- Add is a final tree row whose button is bound to `add-worksheet` with a generated default name (`Sheet4` or `Tabelle4`, first free `{stem}{n}` from count+1, case-insensitive).
- Labels come from `app_labels!` in English and German.
- `install_sheet_interaction` and the relationship IDs are untouched.

## Changes (file:line)

- `PW/🔁️lifecycle.rs` (new): command ids, `SheetLifecycleLabels`, `plan()` (`RowPlan`: move up and down destinations, remove allowed) and `default_name()`.
- `PW/🦀️.rs:13-14`: registers `pub mod lifecycle`.
- `PW/🪟️windows.rs:34`: `render_navigator` is unchanged in signature and now shares `render_sheets` (no lifecycle).
- `PW/🪟️windows.rs:39`: new `render_editor_navigator(document, windows, controller_id, sheets_label, locale, publication_revision)`.
- `PW/🪟️windows.rs:61-190`: `render_sheets`, `sheet_row`, `sheet_controls`, `rename_input`, `add_row`, and the argument and ledger helpers.
- `PW/📦️packages/🦀️rust/Cargo.toml`: dev-dependency `semio-os-store-one-item`. The crate's lib tests did not compile without it (the `Mutations` derive needed it).
- `BASE/✏️editor/🎮️commands/workbook.rs:29,49`: the `rename-worksheet` argument `newName` is now `value`, the name an input commit sends. The label stays "New name".
- `BASE/✏️editor/🧪️tests/🧫️fixtures/workbook-commands.json`: `newName` renamed to `value` to match.
- `render_navigator` call sites replaced by `render_editor_navigator(..., view_state.locale, window_kit_artifact_publication_revision(doc).ok())`:
  - `BASE/✏️editor/🦀️.rs:454,465`
  - `🔒️strict/✏️editor/🦀️.rs:262,273`
  - `🌉️transitional/✏️editor/🦀️.rs:260,271`
- Viewers: no change.

Other references to the old `newName` argument remain in older ticket scripts (`COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR/e2e-worksheet-windows.ts:170` and `check-workbook-command-wire.py`). They are not updated.

## Tests

- Fixture: `PW/🧪️tests/🧫️fixtures/🔁️lifecycle.json`. It holds five plan cases (row actions, move positions, last-sheet remove disabled, default names in en and de, a taken default name, case-insensitive matching) and two sequences of rename, move, add and remove.
- Rust, in `PW/🧪️tests/🦀️.rs`: `navigator_rows_plan_moves_removal_and_default_names_from_the_fixture`, `navigator_bindings_replay_the_fixture_sequences_in_the_order_calamine_reads` and `lifecycle_labels_exist_in_english_and_german_without_a_default_language`.
- Rust, in `BASE/✏️editor/🧪️tests/🔬️unit/🦀️.rs`: `navigator_lifecycle_fixture_replays_through_the_workbook_commands_in_the_order_calamine_reads` runs the fixture steps through the real `command_from_action`, emit and apply path, then reads the sheet order back with calamine. `editor_navigator_binds_lifecycle_controls_to_app_commands_and_the_viewer_navigator_stays_read_only` renders the navigator and checks the bindings (trigger and `name`/`position` args), disabled remove on the last sheet, the German default name, and that the viewer has none of these bindings.
- Python oracle: `PW/🧪️tests/🐍️lifecycle-oracle.py`. It recomputes the plans from the sheet order and applies each sequence to a real workbook with openpyxl (save and reload each step).

Outputs:

```
.venv/bin/python PW/🧪️tests/🐍️lifecycle-oracle.py
openpyxl oracle: 7 fixture entries agree

check -p semio-s-artifact-stdio-xlsx-worksheet-pin -p semio-s-artifact-stdio-xlsx-base      Finished (no errors)
check -p semio-s-artifact-stdio-xlsx-strict -p semio-s-artifact-stdio-xlsx-transitional    Finished (no errors)

test -p semio-s-artifact-stdio-xlsx-worksheet-pin --lib
test tests::lifecycle_labels_exist_in_english_and_german_without_a_default_language ... ok
test tests::navigator_rows_plan_moves_removal_and_default_names_from_the_fixture ... ok
test tests::navigator_bindings_replay_the_fixture_sequences_in_the_order_calamine_reads ... ok
test tests::each_grid_resolves_its_pin_before_the_shared_navigator ... ok
(plus config and mutation tests)
test result: ok. 6 passed; 0 failed

test -p semio-s-artifact-stdio-xlsx-base --test editor_laws -- lifecycle navigator workbook_commands
test worksheet_navigator_and_grid_are_distinct_registered_windows ... ok
test navigator_lifecycle_fixture_replays_through_the_workbook_commands_in_the_order_calamine_reads ... ok
test editor_navigator_binds_lifecycle_controls_to_app_commands_and_the_viewer_navigator_stays_read_only ... ok
test workbook_commands_replay_and_save_in_the_same_order_read_by_calamine ... ok
test result: ok. 4 passed; 0 failed
```

## Notes

- Another agent's grid unit test (`🪟️main/🧪️tests/🔬️unit/🦀️.rs:192`) still calls the unchanged 4-argument `render_navigator`, so it was not touched.
- No visual run in the app. The input commit mapping to `value` follows the details-tree rename and the table `set-cell` convention, but I did not run the app to confirm it.
- The generated check and test outputs are in `🗑️generated/lifecycle-*.txt`. Delete them when the ticket is done.
