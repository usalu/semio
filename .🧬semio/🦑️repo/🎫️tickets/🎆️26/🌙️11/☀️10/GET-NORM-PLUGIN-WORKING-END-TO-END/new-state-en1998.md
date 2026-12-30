# EN 1998, second round (25 December)

Result: 602 passed, 6 failed; no incremental red; probe 0 false passes. Released from this run: the three digests (compliant_de_multipart, noncompliant_de_office, full_showcase) and the scene golden, in the live and the frozen tree; full scenes of noncompliant_de_office and full_showcase are in /private/tmp/claude-501/s/630522798485/scratchpad/golden-1998/new/full-scenes. All six rows below are the stale pack of seismic-rc-frame (missing field nonstructural-gamma-a, blessed after this run) and the goldens released above.

| binary | law | first lines of the failure |
|---|---|---|
| integration | `tests_11::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | seismic-rc-frame: the pack does not decode: Refusal(TextRefusal(TextError { kind: InvalidValue, message: "missing field 'nonstructural-gamma-a'", span: TextSpan { line: 1, column: 1, length: 0 }, expe |
| semio_s_artifact_norm_en1998_examples | `example::committed_pack_twin_matches_the_code_built_snapshot` | decode committed pack twin: "Refusal(TextRefusal(TextError { kind: InvalidValue, message: \"missing field 'nonstructural-gamma-a'\", span: TextSpan { line: 1, column: 1, length: 0 }, expected: None }) |
| semio_s_artifact_norm_en1998_examples | `example::snapshot_asset_is_the_pack_print_of_the_dsl_document` | the snapshot asset decodes: "Refusal(TextRefusal(TextError { kind: InvalidValue, message: \"missing field 'nonstructural-gamma-a'\", span: TextSpan { line: 1, column: 1, length: 0 }, expected: None }) |
| semio_s_artifact_norm_en1998_examples | `pack_twins::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | 2 twin findings: seismic-rc-frame: the pack does not decode: Refusal(TextRefusal(TextError { kind: InvalidValue, message: "missing field 'nonstructural-gamma-a'", span: TextSpan { line: 1, column: 1,  |
| semio_s_artifact_norm_en1998_scene | `unit::golden_digests_match_the_committed_files` | assertion `left == right` failed: golden /Users/ueli/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/📦️packages/🦀️rust/../../🧪️tests/🧫️fixtures/noncomplia |
| semio_s_artifact_norm_en1998_scene | `unit::golden_scene_matches_committed_bytes` | assertion `left == right` failed: golden /Users/ueli/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/📦️packages/🦀️rust/../../🧪️tests/🧫️fixtures/🏛️scene/🔣️ |

# EN 1998, new state, frozen run (25 December, 00:50-01:52)

Result: 591 passed, 14 failed. Two plain compile errors fixed first, in the live and the frozen tree: missing `serde_json` dev-dependency of the worked-examples formulas package, and an ambiguous float type in `fold(0.0_f64, ..)` of the part evaluators. Probe: 0 rows, 0 false passes, 0 unfinished documents. Incremental laws green (ordered fold, retained session after random edits, declared reads, drag handles).

Golden differences (5 scene fixtures, nothing renewed): `/private/tmp/claude-501/s/630522798485/scratchpad/golden-1998/old` against `.../new`.

| binary | law | first lines of the failure |
|---|---|---|
| integration | `tests_11::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | seismic-rc-frame: the pack does not decode: Refusal(TextRefusal(TextError { kind: InvalidValue, message: "missing field 'nonstructural-gamma-a'", span: TextSpan { line: 1, column: 1, length: 0 }, expe |
| semio_s_artifact_norm_en1998 | `schema_compliance::diaphragm_shear_and_chord_fail_with_thickness_strength_opening_and_chord_remedies_that_fix_them` | assertion `left == right` failed left: UnverifiedBasis |
| semio_s_artifact_norm_en1998 | `schema_compliance::every_sei_id_is_traced_and_the_overview_standing_aggregates_the_building_checks` | en1998 spec trace has 2 defects: SEI-42: no example document or design case emits a check id matching `.modalMass` |
| semio_s_artifact_norm_en1998 | `schema_compliance::the_full_showcase_alone_reaches_every_check_fragment_of_the_trace_but_the_zone_exemption` | en1998 showcase: unreached without a reason [".modalMass"]; allowed but reached []; reason too short [] |
| semio_s_artifact_norm_en1998 | `structures_tests::tank_shell_report_distinguishes_coverage_and_failure_modes` | assertion `left == right` failed left: UnverifiedBasis |
| semio_s_artifact_norm_en1998 | `structures_tests::the_new_checks_are_traced_in_the_spec_table` | en1998 spec trace has 2 defects: SEI-42: no example document or design case emits a check id matching `.modalMass` |
| semio_s_artifact_norm_en1998 | `structures_tests::thickening_the_failing_shell_courses_as_the_remedies_say_makes_every_shell_row_pass` | assertion `left == right` failed: plastic left: UnverifiedBasis |
| semio_s_artifact_norm_en1998 | `schema_compliance::every_editable_leaf_perturbation_changes_report` | assertion `left == right` failed: exactly the fields declared as shown only change no report in any base left: ["accelerograms[].label", "bearings[].device", "diaphragms[].material", "joints[].xM", "j |
| semio_s_artifact_norm_en1998_examples | `example::committed_pack_twin_matches_the_code_built_snapshot` | decode committed pack twin: "Refusal(TextRefusal(TextError { kind: InvalidValue, message: \"missing field 'nonstructural-gamma-a'\", span: TextSpan { line: 1, column: 1, length: 0 }, expected: None }) |
| semio_s_artifact_norm_en1998_examples | `example::snapshot_asset_is_the_pack_print_of_the_dsl_document` | the snapshot asset decodes: "Refusal(TextRefusal(TextError { kind: InvalidValue, message: \"missing field 'nonstructural-gamma-a'\", span: TextSpan { line: 1, column: 1, length: 0 }, expected: None }) |
| semio_s_artifact_norm_en1998_examples | `pack_twins::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | 2 twin findings: seismic-rc-frame: the pack does not decode: Refusal(TextRefusal(TextError { kind: InvalidValue, message: "missing field 'nonstructural-gamma-a'", span: TextSpan { line: 1, column: 1,  |
| semio_s_artifact_norm_en1998_scene | `unit::golden_digests_match_the_committed_files` | assertion `left == right` failed: golden /Users/ueli/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/📦️packages/🦀️rust/../../🧪️tests/🧫️fixtures/compliant_ |
| semio_s_artifact_norm_en1998_scene | `unit::golden_scene_matches_committed_bytes` | assertion `left == right` failed: golden /Users/ueli/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/📦️packages/🦀️rust/../../🧪️tests/🧫️fixtures/🏛️scene/🔣️ |
| semio_s_artifact_norm_en1998_schema_formulas_worked_examples | `case_catalogue::tests::welded_pipe_fault_crossing_reviews_combined_deformation_and_local_instability` | unexpected fixture state |
