# 🎯️ FEM Inspection Reference Selects Capped at 24 (2026-12-09)

## Cause

- Both FEM inspection panels (`✏️s/🔌️plugins/🏗️fem/🗿️artifacts/{🧊️3d,◻️2d}/…/📌️panels/🔍️inspection/🦀️.rs`) built every reference field (support node, element start/end/material/section, load node/element/solid/region, solid/region material, combination add/remove term) as a `ui::select` and silently `.take(SELECT_ITEMS_MAX = 24)`'d the options. House has 63 nodes, so 39 were unreachable, with no indicator.
- Why 24 and not more: `SelectProps.items` is `UiFixedList<SelectItem>` and its capacity is the schema budget `fixedListItems = 32` (`🖱️ui/🧬️contract/📏️budget/🧬️schema/🔣️.json`). That list is a bounded, paged, retirement-tracked owner (no heap growth on the wire path): every pass over the boundary (typed wire decoder `🧵️retained/📦️wire/🧾️typed/🟦️.ts` `list(..., maximum = 256)`, `UiList`/`UiMap` `valueMaxItems = 256`, aggregate value budget `valueLivePages * documentNodes(128) * …`, one body <= 128 nodes) is sized from schema constants on both sides of the wasm wire.
- Rejected: a larger `UiFixedList<SelectItem, N>` (the const generic already exists). It would still stop at `valueMaxItems = 256` (hundreds, not thousands), every select in a panel would spend that aggregate budget at once, and it needs a coordinated schema/TS/native-decoder budget change plus a wasm rebuild for no virtualisation. Rejected: a new `SelectProps.window` + view-model request (it would need a new host to guest protocol field, manifest schema, TS renderer and ownership catalogue change for what the existing tree windowing already solves).

## Design

- A reference whose targets fit a select (`<= REFERENCE_SELECT_ITEMS_MAX = UI_FIXED_LIST_ITEMS = 32`) stays a plain `select` (every option, no cap).
- A larger one becomes a windowed picker, reusing the framework's tree windows (the same virtualised, host-streamed mechanism the loads, terms and selection listings use): `reference_picker_item` (new, `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌳️tree/🦀️.rs`, re-exported from `semio_plugin`) is a closed `tree_window_item` row labelled with the field, described with the current choice, whose rows are every valid target. Each row is a `tree_item_with_action` carrying the same `{field, id, value}` argument map the select's change binding would send, so the existing `patch*` commands are unchanged. The current option is marked with a check.
- Cost: a closed picker builds one node and stamps `window.total = N`; opening it materialises only the slice the host asks for, charged to the body-wide node ledger (`TreeWindows`). Fast for thousands of entities, no truncation, no `+N` row.
- Results panels (`📌️panels/📊️results`): the source select is a column control with no tree to host a picker. Its dead constant `RESULT_SOURCE_OPTIONS = 24` is replaced by the wire capacity (`REFERENCE_SELECT_ITEMS_MAX`). More than 32 load cases plus combinations is still truncated there (known limit, follow-up: render the source as a tree-window picker once that panel has a tree body).
- Not touched: the energy model inspection panel has the same `SELECT_ITEMS_MAX = 24` pattern (it already renders a `+N` overflow hint, see `🔋️energy/…/🔍️inspection/🦀️.rs:186`); it can adopt `reference_picker_item` the same way.
- No TS renderer change was needed (tree windows are already rendered and requested by `🌳️Tree`), so no vitest was added.

## Files

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌳️tree/🦀️.rs`: `REFERENCE_SELECT_ITEMS_MAX`, `reference_picker_item`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs`: re-export of both.
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/…/📌️panels/🔍️inspection/🦀️.rs` and `…/◻️2d/…/📌️panels/🔍️inspection/🦀️.rs`: `SELECT_ITEMS_MAX` and `.take` removed, new `reference_row` (select or picker) used by every entity reference; `windows` threaded into the row builders.
- `…/🧊️3d/…/📌️panels/📊️results/🦀️.rs` and `…/◻️2d/…/📌️panels/📊️results/🦀️.rs`: dead constant replaced by the wire capacity.

## Tests

- Framework: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-panel-kit/🦀️.rs` `a_reference_picker_spans_every_option_and_marks_the_current_choice` (200 options: closed spans 200 with no rows, opened at offset 150 materialises n150..n169, only the current is marked).
- 3D: `…/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs` `a_support_node_reference_over_the_select_capacity_reaches_every_node_3d` (bundled House, 63 nodes: picker window total = 63, paging the window reaches every node with its own id as the bound value) and `…_within_the_select_capacity_stays_a_select_3d` (demo: select with every node as an option).
- 2D: same two laws (`…_2d`) over the demo grown to 72 nodes.
- Run (native): `cargo test -p semio-s-artifact-fem-3d-editor --test editor_app -- support_node_reference` (same for the 2d editor package) and the plugin `app-panel-kit` test target.

## Follow-up: results Source, energy, BIM (2026-12-10)

- `reference_picker_item` now builds the whole picker row itself: `(windows, id, label, current, options, choose)`. Every site below uses it; the FEM inspection call sites were reduced accordingly.
- FEM results panels (2D and 3D, `📌️panels/📊️results/🦀️.rs`): the Source select became `source_row`: a select up to `REFERENCE_SELECT_ITEMS_MAX`, otherwise a one-section tree (hosting the picker inside the column) whose rows activate `setResultDisplay {field: sourceId, value, windowId}`. `render` gained a `windows: &TreeWindows` parameter; both play apps pass `TreeWindows::for_body(view_state, results_panel::BODY_KEY)`. The `.take` cap on `result_sources` is gone. Both panels crates got a `serde_json` dev-dependency for the tests.
- Energy inspection (`🔋️energy/…/📌️panels/🔍️inspection/🦀️.rs`): `SELECT_ITEMS_MAX` removed, every `.take(SELECT_ITEMS_MAX + 1)`/`truncate` on option lists removed, the typed-id fallback replaced by `reference_row` (select or picker); `windows` threaded through the row builders; `thermostat_select` builds the picker with the whole setpoint payload plus `value` (`thermostat_args(.., picked)`). The old test `reference_catalogues_larger_than_twenty_four_offer_admitted_id_inputs` is replaced by `reference_catalogues_beyond_the_select_capacity_are_windowed_pickers_reaching_every_target` (130 constructions) and `a_thermostat_zone_picker_decodes_every_zone_to_its_setpoint_command` (40 zones, every row decoded through the action bridge).
- BIM properties (`🏙️bim/…/📌️panels/🔍️properties/🦀️.rs`): the `SELECT_ITEMS = 31` typed-id fallback is replaced by the same picker (`authored_row` gained `windows`); test `a_storey_reference_beyond_the_select_capacity_is_a_picker_reaching_every_storey` (41 storeys).
- Grep of `✏️s/🔌️plugins` for `.take(`/`*_MAX`/`*SELECT*`/`*OPTION*` caps on option lists: no other option-list cap remains. Remaining `.take(n)` hits are algorithmic previews, text clipping, handles or export limits, not option lists (e.g. FEM `MARKED_IDS_LIMIT` marks highlight ids, bim schedule `.take(6)` limits action buttons).

### Test status

Passed (native):
- Framework `semio-plugin-tests-04` `panel_kit_tests`: 35 of 36, including `a_reference_picker_spans_every_option_and_marks_the_current_choice`. The one failure, `host_requests_beyond_the_ledger_are_clamped_in_request_order` (reserved 51, expected 103), asserts window-ledger arithmetic I did not touch; it fails in a file area a peer is editing and is not caused by this change.
- 3D editor `editor_app -- inspection_panel`: 18 of 18 (full inspection suite incl. the two new laws).
- 2D panels crate `--lib` (results suite incl. the new picker law): 8 of 8.
- 2D editor `editor_app -- support_node_reference`: 2 of 2 (earlier run, before the later peer breakage).

Not re-verified after the last edits, blocked by peers' in-flight breakage (retry loop stopped on request):
- 3D panels crate `--lib` (results suite incl. the new `results_panel_source_picker_reaches_every_source_beyond_the_select_capacity_3d`): the first run failed on my fixture (extra load cases inserted after the block closed); fixed in both tests, rerun blocked by `semio-framework-value-retirement` (`♻️retirement/🦀️.rs:344,353`, lifetime errors, peer edit).
- 2D editor `editor_app -- inspection_panel` full suite: blocked by peer edits in `🏅️standards/…/✏️editor/🧪️tests/⏱️command-cost` (SealedShared API) and later by `value-retirement`.
- Energy panels `--lib` (new energy tests, existing suite): blocked by `semio-s-artifact-energy-model-snapshot` (non-exhaustive `ArtifactCanonicalJsonText::Octets`) and `value-retirement`.
- BIM gestures `--lib -- properties` (new storey picker test): blocked by `Cargo.lock` write lock (os error 1224) and `value-retirement`.
- None of the energy, BIM and the final 3D results edits has compiled yet; the coordinator should rerun `cargo test` on those four targets once the peers' crates build.

Build lanes `C:\t\sc` and `C:\t\sctmp` were deleted; no wasm build was started.
