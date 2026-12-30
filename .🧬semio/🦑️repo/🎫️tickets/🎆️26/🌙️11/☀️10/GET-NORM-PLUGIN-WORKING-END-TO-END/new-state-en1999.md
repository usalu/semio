# EN 1999, second round (25 December)

Result: 458 passed, 5 failed; no incremental red; probe 0 false passes. The scene golden of this build is released to the live and frozen tree; the noncompliant-multi-fail pack is blessed by a later queue item. The editor needed one borrow in handcrafted (`classify_tube(&section, ..)`) to compile.

| binary | law | first lines of the failure |
|---|---|---|
| integration | `tests_11::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | noncompliant-multi-fail: the pack does not decode: Refusal(TextRefusal(TextError { kind: InvalidValue, message: "expected Enum, found Float(0.025)", span: TextSpan { line: 1, column: 1, length: 0 }, e |
| semio_s_artifact_norm_en1999 | `checks_compliance::facet_and_asset_parity::bundled_example_assets_match_regenerated_dsl_and_pack` | assertion `left == right` failed: pack drift for 🏚️noncompliant-multi-fail: regenerate 🖼️assets/🏚️noncompliant-multi-fail/🎒️.pack.semio left: [137, 83, 69, 77, 13, 10, 26, 10, 19, 0, 0, 0, 110, 111, 1 |
| semio_s_artifact_norm_en1999 | `checks_compliance::table_rows::each_check_cites_the_table_rows_it_rests_on` | en1999.1-2.fire.fire-1 cites {}, not all of ["class-limit"] |
| semio_s_artifact_norm_en1999_scene | `unit::golden_scene_matches_committed_bytes` | assertion `left == right` failed: golden scene changed; rerun with SEMIO_UPDATE_GOLDEN=1 after reviewing the diff left: "{\"annotations\":[{\"data\":{\"anchor\":{\"x\":2.5,\"y\":0.0,\"z\":0.22},\"id\" |
| semio_s_artifact_norm_en1999_scene | `live_law::a_drag_preview_stays_within_the_budget_on_a_large_document` | en1999/scene-drag: p95 274.5 ms exceeds 240 ms |

# EN 1999, new state, frozen run (25 December, 02:02-02:25)

Result: 479 passed, 15 failed, no plain compile errors. Probe: 0 false passes, 0 unfinished documents. No incremental-law red. The golden scene would change (1 file, not renewed): `/private/tmp/claude-501/s/630522798485/scratchpad/golden-1999`.

| binary | law | first lines of the failure |
|---|---|---|
| integration | `tests_11::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | noncompliant-multi-fail: the pack does not decode: Refusal(TextRefusal(TextError { kind: InvalidValue, message: "expected Enum, found Float(0.025)", span: TextSpan { line: 1, column: 1, length: 0 }, e |
| integration | `tests_11::every_palette_document_obeys_the_remedy_law` | 9 remedy law findings: noncompliant-multi-fail: en1999.8.6.haz.weld-thin remedy 0 on 'connections[id=weld-thin].bolts.plateThickness': the check vanished after applying option 0 |
| semio_s_artifact_norm_en1999 | `checks_compliance::facet_and_asset_parity::bundled_example_assets_match_regenerated_dsl_and_pack` | assertion `left == right` failed: pack drift for 🏚️noncompliant-multi-fail: regenerate 🖼️assets/🏚️noncompliant-multi-fail/🎒️.pack.semio left: [137, 83, 69, 77, 13, 10, 26, 10, 19, 0, 0, 0, 110, 111, 1 |
| semio_s_artifact_norm_en1999 | `checks_compliance::compliance_gates::python_oracle_matches_rust_utilizations_within_half_percent` | compliant check en1999.6.2.5.m.purlin-1: python=0.42888895985121994 rust=0.44520249596670647 rel=0.03664295744807886 |
| semio_s_artifact_norm_en1999 | `checks_compliance::resistance_worked_examples::e2_08c_the_bolt_checks_read_e2_from_the_edge_distance_and_p2_from_the_gauge` | bolt does not depend on the spacing p2 |
| semio_s_artifact_norm_en1999 | `checks_compliance::safe_side::joints_carry_what_the_closed_forms_say` | M_z over the gauge of 4 × 2 bolts: 8847.32142857143 instead of 8437.5 |
| semio_s_artifact_norm_en1999 | `checks_compliance::safe_side::the_weld_metal_follows_the_parent_alloy` | a weld |
| semio_s_artifact_norm_en1999 | `checks_compliance::table_rows::each_check_cites_the_table_rows_it_rests_on` | en1999.1-2.fire.field.fire-hot cites {}, not all of ["class-limit"] |
| semio_s_artifact_norm_en1999 | `checks_compliance::table_rows::a_joint_check_cites_exactly_its_own_rows` | assertion `left == right` failed: en1999.8.5.pin.bend.support-weld left: {"ndp.en1999.pin.bending-factor", "ndp.en1999.pin.outer-plate-share", "ndp.en1999.pin.yield-ratio"} |
| semio_s_artifact_norm_en1999 | `checks_compliance::leaf_influence_and_material_laws::every_editable_leaf_influences_a_check` | editable leaves must influence a check (no ratio gate): ["sections[0].elements[0].weldPosition", "sections[0].elements[2].thickness"] |
| semio_s_artifact_norm_en1999_scene | `unit::golden_scene_matches_committed_bytes` | assertion `left == right` failed: golden scene changed; rerun with SEMIO_UPDATE_GOLDEN=1 after reviewing the diff left: "{\"annotations\":[{\"data\":{\"anchor\":{\"x\":2.5,\"y\":0.0,\"z\":0.22},\"id\" |
| semio_s_artifact_norm_en1999_scene | `unit::haz_bands_cover_exactly_the_reduced_strips_of_the_welded_plates` | assertion `left == right` failed: two sides of two flanges and the web root left: 13 |
| semio_s_artifact_norm_en1999_scene | `web_edits::the_edits_of_the_web_page_give_the_neutral_numbers` | "open" en1999.1-2.fire.theta-cr.fire-1: 0.4845 instead of 0.4828 "open" en1999.6.2.5.m.purlin-1: 0.4452 instead of 0.4289 |
| semio_s_artifact_norm_en1999_scene | `live_law::a_drag_preview_stays_within_the_budget_on_a_large_document` | en1999/scene-drag: p95 685.5 ms exceeds 240 ms |
| semio_s_artifact_norm_en1999_scene_visual_laws | `visual_pass::the_welded_member_diagram_multiplies_the_haz_factor_with_the_reduction_factor` | haz-buckling:purlin-1: κ rises to 1 |
