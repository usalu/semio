# EN 1990, second round (25 December)

Result: 453 passed, 5 failed; no incremental red; probe 0 false passes; golden rerun changed nothing. Open: remedy law on road-bridge-compliant (bridgeDeflectionLimit option does not help), retirement grant in replay_preparation_physical, editing-windows law (insertItem factorOverrides), stale high-consequence-office pack (blessed after this run), drag p95 299 ms under load.

| binary | law | first lines of the failure |
|---|---|---|
| integration | `tests_11::every_palette_document_obeys_the_remedy_law` | 1 remedy law findings: road-bridge-compliant: en1990.a2.basis.deflection.deck-D1.sls-D1 remedy 0 on 'bridgeSls[id=sls-D1].bridgeDeflectionLimit': option 0 does not help: UnverifiedBasis u 0.0000 -> Un |
| replay_preparation_physical | `en1990_public_factory_pays_nested_projection_and_semantics` | operation 0, cancellation None, turn 3475: replay demand RetirementDemand { copy_bytes: 13072, capacity_bytes: 0, release_bytes: 0, depth: 1 } exceeds RetainedCloneGrant { maximum_items: 1, maximum_co |
| semio_s_artifact_norm_en1990_editor | `handcrafted_tests::the_editing_windows_commit_through_the_event_sourced_commands_and_the_read_only_ones_do_not` | norm.en1990.play.reliability insertItem factorOverrides |
| semio_s_artifact_norm_en1990_examples | `example_high_consequence_office::snapshot_asset_is_the_pack_print_of_the_dsl_document` | the snapshot asset decodes: "Refusal(TextRefusal(TextError { kind: InvalidValue, message: \"missing field 'dimension-tolerance'\", span: TextSpan { line: 1, column: 1, length: 0 }, expected: None }))" |
| semio_s_artifact_norm_en1990_scene | `live_law::a_drag_preview_stays_within_the_budget_on_a_large_document` | en1990/scene-drag: p95 299.4 ms exceeds 240 ms |

# EN 1990, new state, first frozen run (24 December, 23:43-00:10)

Result: 440 passed, 18 failed, all targets compile. Probe: 0 rows, 0 false passes, 0 unfinished. `whole_number_law` green. SQLite tests green. Built before the second shared batch (kfi NA-DE 1.0); a repeat follows with the session's newer code.

| binary | red laws | note |
|---|---|---|
| lib (5) | `a_met_check_on_an_unverified_row_stays_open`, `every_editable_leaf_changes_a_check_when_perturbed_in_applicable_scope`, `the_catalogue_cites_the_rows_of_the_coded_tables` (missing E90.30 k-n), `the_working_life_range_of_every_category_is_ordered`, `no_design_case_hides_a_default` | |
| examples (2), integration (2) | pack twins and asset laws | committed packs lack `dimension-tolerance` |
| integration (1) | `every_palette_document_obeys_the_remedy_law` | cured by `en1990-remedy-law.patch` in the `final` step |
| editor (2) | `the_reliability_window_names_the_applied_k_fi`, `every_window_with_drawings_stays_below_the_bytes_the_page_holds` | the two `within_window_bytes` lines of the editor are now in frozen |
| scene (5) | `golden_scene_matches_committed_bytes`, `the_beta_k_fi_diagram_moves_its_design_point_with_the_reliability_class` (got [1.0, 1.0, 1.1]), `the_reliability_badge_names_the_applied_k_fi`, `the_edits_of_the_web_page_give_the_listed_rows_and_the_oracle_agrees`, `a_drag_preview_stays_within_the_budget_on_a_large_document` (p95 620 ms, budget 240) | latency under load, repeated quietly at the end |
| physical (1) | `en1990_public_factory_pays_nested_projection_and_semantics` | frozen lacked `node_modules/ajv`; copied now |
