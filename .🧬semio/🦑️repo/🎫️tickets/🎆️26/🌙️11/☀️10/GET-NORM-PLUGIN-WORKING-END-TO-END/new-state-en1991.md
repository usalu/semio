# EN 1991, new state, first frozen run (25 December, 00:09-00:45)

Result: 417 passed, 28 failed, all targets compile (no plain compile errors). Probe: 0 false passes, 0 unfinished; 1 row with a computed value below 0 (`en1991.1-4.vortex-shedding.tower`, UnverifiedBasis, `orographyFactor = -1` in bridge-showcase, computed -43.8). SQLite tests green.

Golden differences (nothing renewed): `/private/tmp/claude-501/s/630522798485/scratchpad/golden-1991/old` against `.../new`: the scene fixture, the packs of multi-fail-noncompliant and de-office-compliant, the DSL of bridge-showcase.

Drag preview p95 426 ms (budget 240) was measured under load; repeated quietly at the end.

| binary | law | first lines of the failure |
|---|---|---|
| integration | `tests_11::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | multi-fail-noncompliant: the pack does not decode: Refusal(TextRefusal(TextError { kind: InvalidValue, message: "expected Float, found Enum(1)", span: TextSpan { line: 1, |
| integration | `tests_11::every_palette_document_round_trips_byte_identically_through_the_dsl_codec` | assertion `left == right` failed: bridge-showcase: print(decode(asset)) is not byte-identical to the asset left: "semio norm.en1991.dsl v1\nannex=de snow-zone=\"2\" altit |
| integration | `unit_tests::the_bridge_showcase_asset_decodes_to_the_showcase_fixture_and_evaluates_with_scene_and_diagrams` | assertion `left == right` failed left: En1991Snapshot { annex: De, snow_zone: "2", altitude: 150.0, en_sk: 850.0, north_german_lowland_snow: false, wind_zone: 2, en_vb: 2 |
| semio_s_artifact_norm_en1991 | `inferences_completion::refuses_a_zero_floor_area` | en1991.1-1.floor-force.office-l1 is not part of the valid report |
| semio_s_artifact_norm_en1991 | `inferences_completion::an_assumed_value_of_zero_fails_its_row` | missing check en1991.1-1.imposed.office-l1: ["en1991.integrity.bridgeLanes.width-sum", "en1991.integrity.roofSurfaces.roof-west.face", "en1991.input.floors.office-l1.cate |
| semio_s_artifact_norm_en1991 | `inferences_completion::refuses_a_zero_roof_surface_extent` | en1991.1-4.roof-surface-extent.roof-west is not part of the valid report |
| semio_s_artifact_norm_en1991 | `inferences_compliance_report::crane_hoist_rows_report_the_release_factor_the_test_loads_and_reject_unknown_devices` | assertion failed: (find("en1991.3.hoist-test-static.hoist-1").computed.value - 110_000.0).abs() < 1e-6 |
| semio_s_artifact_norm_en1991 | `inferences_compliance_report::a_number_outside_its_schema_bound_fails_once_under_its_field_name` | assertion `left == right` failed left: [CheckResult { id: "en1991.integrity.bridgeLanes.width-sum", part: "EN 1991 integrity", clause: ClauseId { family: "EN 1991", part: |
| semio_s_artifact_norm_en1991 | `inferences_compliance_report::an_entered_choice_never_hides_the_governing_value` | missing check en1991.4.silo-pressure |
| semio_s_artifact_norm_en1991 | `inferences_compliance_report::regen_dsl_and_pack_assets_match_the_codecs_or_bless` | /Users/ueli/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/⚠️multi-fail-noncompliant/⚠️multi-fail- |
| semio_s_artifact_norm_en1991 | `inferences_compliance_report::an_edit_read_by_another_unit_reaches_its_check` | assertion `left == right` failed left: CheckReport { summary: CheckReportSummary { total: 141, pass: 0, warning: 0, fail: 39, not_applicable: 1, unverified: 89, info: 12, |
| semio_s_artifact_norm_en1991 | `inferences_compliance_report::every_spec_id_is_traced_to_a_check_the_documents_or_design_cases_emit` | en1991 spec trace has 1 defects: E12.05: no example document or design case emits a check id matching `en1991.1-2.local-plume.` |
| semio_s_artifact_norm_en1991 | `inferences_compliance_report::every_example_keeps_the_promise_of_its_name` | assertion `left == right` failed: parametric-fire-pass: ["en1991.input.floors.office-l1.category"] left: false |
| semio_s_artifact_norm_en1991 | `inferences_compliance_report::scope_aware_perturbation_of_editable_leaves` | perturbations that did not change any check (exempt: id/name/title/labelEn/labelDe): bridge: craneRunwayLength |
| semio_s_artifact_norm_en1991 | `inferences_compliance_report::every_stored_document_reads_as_german_with_a_decimal_comma` | [ "en1991.1-6.stage-wind.brief: q_p(T = 4.0 a) / q_p(50 a) = c_prob² = 0.702 (EN 1991-1-4 Eq. 4.2, K = 0.2, n = 0.5). \| q_p(T = 4,0 a) / q_p(50 a) = c_prob² = 0,702 (EN 1 |
| semio_s_artifact_norm_en1991_checks | `catalogue::german_reasons::refusals_beyond_the_demo_cases_say_what_to_correct` | E11.05: Kategorie F: q_k = 0,5 kN/m. |
| semio_s_artifact_norm_en1991_checks | `catalogue::german_reasons::the_steps_of_every_demo_case_use_the_decimal_sign_of_their_language` | steps with the decimal sign of the other language: [ "E11.07 axle: FL2: φ = 1.4, axle load Q_k = 40 kN (Table 6.6) → 56.0 kN. \| FL2: φ = 1,4, Achslast Q_k = 40 kN (Tabell |
| semio_s_artifact_norm_en1991_editor | `incremental::tests::the_ordered_fold_of_units_equals_the_full_evaluation_exactly` | assertion `left == right` failed left: CheckReport { summary: CheckReportSummary { total: 141, pass: 0, warning: 0, fail: 39, not_applicable: 1, unverified: 91, info: 10, |
| semio_s_artifact_norm_en1991_editor | `case_edit_tests::every_offered_choice_of_the_document_reaches_its_own_branch_or_is_refused` | snowZone = 1a is calculated like a value nobody offers snowZone = 2a is calculated like a value nobody offers |
| semio_s_artifact_norm_en1991_editor | `incremental::tests::the_retained_session_equals_the_full_evaluation_after_random_edits` | assertion `left == right` failed left: CheckReport { summary: CheckReportSummary { total: 141, pass: 0, warning: 0, fail: 39, not_applicable: 1, unverified: 91, info: 10, |
| semio_s_artifact_norm_en1991_editor | `case_edit_tests::every_offered_choice_of_every_picker_is_stored_by_its_mutation` | cases[id=case-e14-01].numbers[id=zone].value = 1a: 'cases[id=case-e14-01].numbers[id=zone].value' takes a number, not '1a' cases[id=case-e14-01].numbers[id=zone].value =  |
| semio_s_artifact_norm_en1991_examples | `pack_twins::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | 4 twin findings: multi-fail-noncompliant: the pack does not decode: Refusal(TextRefusal(TextError { kind: InvalidValue, message: "expected Float, found Enum(1)", span: Te |
| semio_s_artifact_norm_en1991_inferences_oracle_wiring | `catalogue_oracle_tests::feature_rows_match_the_reference_values` | E4.03 N_wf_max row 218: 84799.55781500734 vs 77113.14077 |
| semio_s_artifact_norm_en1991_inferences_oracle_wiring | `catalogue_tests::e15_e16_e17_worked_examples` | 20.680460958937637 differs from 21.3625 by more than 0.0001 |
| semio_s_artifact_norm_en1991_inferences_oracle_wiring | `catalogue_tests::lm1_lanes_beyond_three_carry_udl_and_test_loads_follow_practice` | 8621.27171185631 differs from 7398.85 by more than 0.00001 |
| semio_s_artifact_norm_en1991_inferences_oracle_wiring | `catalogue_oracle_tests::python_oracle_agrees_with_the_catalogue` | E4.03 62 p_hf_max: rust 33570.81271099675 oracle 30411.862657189755 |
| semio_s_artifact_norm_en1991_scene | `live_law::a_drag_preview_stays_within_the_budget_on_a_large_document` | en1991/scene-drag: p95 425.6 ms exceeds 240 ms |
| semio_s_artifact_norm_en1991_scene | `unit::golden_scene_matches_committed_bytes` | assertion `left == right` failed: golden /Users/ueli/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/📦️packages/🦀️rust/../.. |
