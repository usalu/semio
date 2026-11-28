# Fix round: editor panels, windows and UI trees

No Rust build was run (brief). All fixes are from reading code, oracles and `model-test52.log`. Verification is the next coordinator cycle.

Root `E` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`.

## bim: properties data panel
- Test: `📌️panels/🔍️properties/🏷️data/🧪️tests/🔬️unit` `a_missing_required_property_is_a_finding_row_and_a_template_with_defaults_can_be_applied`.
- Cause: the test fixture states `FireRating` on type `wt-300`; every demo wall (including `w-east`) has that type, so `w-east` correctly inherits `EI60` and has no finding. The panel and the inference are right; the test setup contradicted its sibling test.
- Fix: `model(typed: bool)`; the missing-required test builds the model without the type value. Assertions unchanged.
- Touched (updated): `E/📌️panels/🔍️properties/🏷️data/🧪️tests/🔬️unit/🦀️.rs`.

## coordination (six lines)
- `issues_are_listed_by_status...` and `an_issue_without_a_viewpoint...`: the `Closed` section was built closed (`default_open` only for Open/InProgress), so its issues never rendered. Rule in the file doc: a list of at most `OPEN_LIMIT` rows opens on first paint. Fix: a status section opens when it is Open/InProgress or has `<= OPEN_LIMIT` issues.
- `a_clash_row_opens_the_four_actions_on_its_pair`: clash rows were built closed (`false, 4`), so the four actions never rendered although 4 <= `OPEN_LIMIT`. Fix: `true`.
- Touched (updated): `E/📌️panels/🤝️coordination/🦀️.rs`.
- `every_category_of_a_code_has_a_label_in_both_languages`: diagnostic categories derive from code slugs; eight categories had no `diag_cat_*` label (classification, column, component, energy, family, inference, mep, property), `category_label` fell through to the slug. Fix: eight label rows (EN/DE) and eight match arms.
- Touched (updated): `E/🗣️terminology/🔍️review-and-schedule-labels/🦀️.rs`, `E/📌️panels/🚨️diagnostics/🦀️.rs`.
- `only_the_views_of_the_building_count...` (framework panic `UI value arena requires its actual registered Source ... UnsupportedOwner`): not a framework bug. The test built a `views_row` tree node without holding `FixtureUiArena`, and dropped the node unretired. Fix: admit the arena first and retire the built row through `project_and_retire_fixture_tree`.
- Touched (updated): `E/📌️panels/🌳️outliner/🖼️views/🧪️tests/🔬️unit/🦀️.rs`.
- `the_outliner_shows_the_views_in_both_languages` and the outliner lines: see next section (same cause).

## dispatch-context
- Outliner (`the_tree_nests...`, `the_labels_follow_the_locale`, `a_movable_row...`, `a_huge_group...`, `...views_in_both_languages`):
  - Cause (verified from the projected tree in the log): one windowed section held the model tree and about 40 `Add ...` rows (44 roster rows). `TreeWindows::slice` grants the first-paint viewport budget (`TREE_WINDOW_DEFAULT_ROWS` = 48) to the section before its rows are built, so the 44 roster rows took 44 and the nested containers got 4: Plot and House opened, Ground (total 1) and Views (total 1) were open with zero children, hence no walls, no `Plans`, and `0 of 600 rows were built` (the requested group was never reached). The same starvation hits a real host with a measured viewport.
  - Fix: the outliner now renders two windowed sections: the model tree (`bim-outliner.model`, window path unchanged) first, then the add rows (`bim-outliner.add-rows`, no heading). The tree takes the budget it needs first; add rows get the remainder and scroll through the host window like any other. `every_kind_of_view_can_be_added...` needs the tail rows on first paint, so the component test's `text()` helper models a host that measured a tall viewport (`tree_viewport_rows: Some(96)`); assertions unchanged.
  - Touched (updated): `E/📌️panels/🌳️outliner/🦀️.rs`, `E/📌️panels/🌳️outliner/🧪️tests/🔬️unit/🦀️.rs`.
- `[DEBUG] refresh_turn n=...` print: no source in the tree prints it any more (grep over `🧰️framework` and `✏️s` finds none; the log is stale). Remaining `[DEBUG]` prints in the framework belong to the framework-retirement group (`🧰️framework/🔨️modules/🧵️job/⏱️context/🎟️source`, `🌱️value/♻️retirement`, `📬️outcome/🪙️budget`); not touched.
- Schedule window `the_finish_schedule_shows_the_surface_and_the_material_name...`: the surface column heading read `Oberflächenart`, the test (and finish vocabulary: side of a component) wants `Bauteilseite`. Fix: `sf_surface` is now `"Component side", "Bauteilseite"`.
- Touched (updated): `E/🗣️terminology/⚠️fault-and-utility-labels/🦀️.rs`.

## v1
- `⌨️completeness/🦀️.rs:232`: property row ids are render ordinals now (`bim-properties.property.0.input`, matching `occurrence.rs` and the bounded-id doc in the panel), the test still expected `...property.Pset.Load.input`. Fix: expectation. Touched: `E/🧪️tests/⌨️completeness/🦀️.rs`.
- `🧪️tests/🔬️unit:173` (`every_command()`): the command table has 115 tools, `every_command()` covered 77. Added the 38 missing ones with real payloads (14 `Arm*`, 9 `Gesture*`, CreateView, EditFamily, EditSchedule, ExportScheduleCsv, ExportSheets, PlaceComponent, OpenFamily, SearchFamilies, SetOverride, StoreyUp/Down, ViewClash, RaiseIssue, CaptureViewpoint, RestoreViewpoint) plus the imports; the round-trip test now covers them too. The existing `SetView` row now uses the real parameter (`view`/`v-plan-st-first`).
- `:355` (window isolation): `SetView { field: "storey" }` is refused (`bim.view.field-unknown`): the plan window's view parameter is `view` (an authored plan view). Test now sets `view = v-plan-st-first`; the assertions are unchanged.
- `:403` (`the_schedule_lists_the_walls...`): the demo has no schedules and a schedule window without a selected schedule shows the schedule directory (columns Name/Category/Rows/Actions). Test now creates the wall schedule through `createEntity` and selects it with `setView schedule` in a schedule window.
- Touched (updated): `E/🧪️tests/🔬️unit/🦀️.rs`.

## utilities-tests
- `...unit` `every_utility_has_an_english_and_a_german_label_and_the_hotkeys...` (`:38 :: support`): hotkey grammar gained `alt+` (support, loads, beam-arc, column-tilt, curtain-cell); test allowed only `shift+`. Fix: test accepts `shift+`/`alt+` + one lower-case letter (test renamed `..._a_letter_or_shift_or_alt_and_a_letter`), doc of `keybindings()` updated.
- `the_windows_accept_their_tools_and_the_schedule_none` (`:24 :: the plan accepts every tool`, 47 vs 48): the viewport tool is `SHEET_ONLY` by design. Test expects `UTILITIES.len()` minus the sheet-only tools and asserts the sheet has its own tools plus shared ones.
- Touched (updated): `E/🪛️utilities/🧪️tests/🔬️unit/🦀️.rs`, `E/🪛️utilities/🦀️.rs` (doc only).
- `🎭️modes/✏️edit/🪟️windows/🧬️family/✏️edit` `removing_a_parameter_a_formula_uses_is_applied_as_a_mutation_the_leaf_refuses`: UNRESOLVED. Read end to end: `family::edit::apply` emits `RemoveFamilyParameter { family: fam-table, name: width }`; the leaf diff (`🧬️schema/🧬️mutations/🔠️remove-family-parameter/🔺️diff`) refuses with `TargetReferenced` when `family_rules::parameter_user` finds another formula/solid using the name; the fixture has `fam-table.leg_x = "width - leg_inset - leg_section"` and solids using `width`; `apply_model_mutation` turns Error-level messages into `Err`. On paper the test passes, yet the log shows `is_err()` false. I found no code defect without running it; needs a debug run (print `parameter_user(...)` and the outcome messages in `remove_family_parameter::diff::diff`). No edits made.

## gestures-tests
- `chrome::tests::each_window_kind_gets_its_own_measures_with_stable_ids`: the 3D window gained `energy`, `energy-mode` and `show-all` measures (between `section-offset` and `analyse`); the test list predates them. Fix: expectation. Touched: `E/🎛️chrome/🧪️tests/🔬️unit/🦀️.rs`.
- Stack overflow in `bim-gesture-app` (ten mounted-app gesture tests in `E/🧵️gestures/🧪️tests/🧷️app/🦀️.rs`): the log aborts before naming the test. I found no unbounded recursion on the mounted-gesture path by reading; the thread ran with 8 MiB in a debug build, while the command table grew 77 -> 115 tools and `app_commands!`/label/manifest frames at opt-level 0 grew with it. The repo's precedent for such debug-frame costs is a bigger stack (16 MiB for the sqlite and viewer tests, 16 MiB wasm shadow stack). Mitigation applied: default stack of `on_a_big_stack` is 32 MiB (still overridable with `BIM_STACK_MB`); it is virtual memory, committed lazily. If the next cycle still aborts, the cause is real recursion: run with `BIM_STACK_MB=256` and read the repeating frame, and the leftover `debug_stack_probe` test (phases 1-5 build the definition and registry on a small stack) in the same file pinpoints the app construction frames. `debug_stack_probe` is a no-op in a normal run (phase 99); left in place.
- Touched (updated): `E/🧵️gestures/🧪️tests/🧷️app/🦀️.rs`.

## Files
- Created: none. Removed: none.
- Updated: see the touched lists above (12 files).

## Bless list
- None from this group.

## Not resolved
- `removing_a_parameter_a_formula_uses_is_applied_as_a_mutation_the_leaf_refuses` (cause unknown, see above).
- The stack overflow is mitigated, not proven; see above.
- Residual risk without a compiler: the outliner `render` rewrite (closure shared by two `window_section` calls via `&build`) and the 38 new `every_command()` rows (struct field lists were read from their definitions).
