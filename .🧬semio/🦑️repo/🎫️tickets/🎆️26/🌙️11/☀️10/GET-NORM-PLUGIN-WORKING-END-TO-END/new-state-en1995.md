# EN 1995, second round (25 December)

Result: 518 passed, 4 failed; no incremental red; probe 0 false passes; golden rerun changed nothing. Three rows are the stale pack of overloaded-footbridge (blessed after this run through the examples pack test), one is the drag budget under load.

| binary | law | first lines of the failure |
|---|---|---|
| integration | `tests_11::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | overloaded-footbridge: the pack does not decode: Refusal(TextRefusal(TextError { kind: InvalidValue, message: "expected Float, found List([Record(RecordValue { fields: RecordFields { entries: [(0, Tex |
| semio_s_artifact_norm_en1995_examples | `example::snapshot_asset_is_the_pack_print_of_the_dsl_document` | the snapshot asset decodes: "Refusal(TextRefusal(TextError { kind: InvalidValue, message: \"expected Float, found List([Record(RecordValue { fields: RecordFields { entries: [(0, Text(\\\"g\\\")), (1,  |
| semio_s_artifact_norm_en1995_examples | `pack_twins::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | 8 twin findings: overloaded-footbridge: the pack does not decode: Refusal(TextRefusal(TextError { kind: InvalidValue, message: "expected Float, found List([Record(RecordValue { fields: RecordFields {  |
| semio_s_artifact_norm_en1995_scene | `live_law::a_drag_preview_stays_within_the_budget_on_a_large_document` | en1995/scene-drag: p95 264.5 ms exceeds 240 ms |

# EN 1995, new state, frozen run (24 December, 23:23-23:50)

Result: 514 passed, 7 failed, 72 test binaries, all targets compile. Probe: 0 rows, 0 false passes, 0 unfinished documents (multi-fail-timber, glulam-floor-beam, overloaded-footbridge, glulam-footbridge).

## Reds

| # | binary | law | finding |
|---|--------|-----|---------|
| 1 | examples | `example::snapshot_asset_is_the_pack_print_of_the_dsl_document` | pack does not decode: `expected Float, found List(..)`: committed packs are older than the snapshot schema |
| 2 | examples | `pack_twins::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | 8 twin findings, same cause |
| 3 | editor integration | `tests_11::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | same cause (overloaded-footbridge) |
| 4 | lib | `sqlite_snapshot_tests::sqlite_snapshot_en1995_complete_independent_native_semantic_limits` | `preflight copied limits Binary`, `max_columns: 72` |
| 5 | checks | `compliance_tests::holes_that_leave_no_net_section_fail_and_are_not_calculated` | `en1995.t-18.input.holes`: left `(1, Fail, 1.0)`, right `(1, Fail, 0.0)` |
| 6 | scene | `web_page::the_edits_of_the_web_page_give_the_listed_rows_and_the_oracle_agrees` | listed rows are not the calculated ones (table in the test output: the committed list is behind the checks) |
| 7 | scene | `live_law::a_drag_preview_stays_within_the_budget_on_a_large_document` | scene-drag p95 280 ms, budget 240 ms (p50 172 ms); measured while other builds ran, to be repeated alone |

No golden file would change under `SEMIO_UPDATE_GOLDEN=1`. Packs and the web page list are not renewed by me.

## Not yet checked

`whole_number_law` (set-field): this build is older than the integer patch in frozen; it runs with the editor rebuild of EN 1995.
