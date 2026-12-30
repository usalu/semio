# EN 1996, second round (25 December)

Result: 550 passed, 1 failed (drag preview budget under load, to repeat on a quiet machine); no incremental red.

| binary | law | first lines of the failure |
|---|---|---|
| semio_s_artifact_norm_en1996_scene | `live_law::a_drag_preview_stays_within_the_budget_on_a_large_document` | en1996/scene-drag: p95 949.2 ms exceeds 240 ms |

# EN 1996, new state, frozen run (25 December, 01:38-01:59)

Result: 525 passed, 21 failed, no plain compile errors. Probe: 0 false passes, 0 unfinished documents. No incremental-law red. The golden scene is held back until the session has compared it.

| binary | law | first lines of the failure |
|---|---|---|
| integration | `tests_11::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | assertion `left == right` failed: loadbearing-wall: the pack is stale against its DSL left: En1996Snapshot { annex: De, masonry_class: Class1, design_situation: Persistent, storeys: 2, walls: [Masonry |
| integration | `tests_11::regen_dsl_and_pack_assets_match_the_codecs_or_bless` | /Users/ueli/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../../🖼️assets/🧱️loadbearing-wall/🧱️loadbearing-wall/🎒️.pack.semio is st |
| semio_s_artifact_norm_en1996 | `checks_compliance::gate_blocking_fails_clear_via_remedy_bounds` | en1996.6.1.3.concentrated.wall-weak.uls-bad.beam-A needs applicable scalar remedies |
| semio_s_artifact_norm_en1996 | `checks_compliance::rows_that_need_a_load_are_open_without_load_cases_and_the_others_stay` | assertion `left == right` failed: en1996.m-82.lc-min.wall-members.simplified-shear left: Some((UnverifiedBasis, 0, "loadCases is empty: the load of this check is unknown, so it is not verified.")) |
| semio_s_artifact_norm_en1996_checks | `compliance_tests::gate_blocking_fails_clear_via_remedy_bounds` | en1996.6.1.3.concentrated.wall-weak.uls-bad.beam-A needs applicable scalar remedies |
| semio_s_artifact_norm_en1996_checks | `compliance_tests::rows_that_need_a_load_are_open_without_load_cases_and_the_others_stay` | assertion `left == right` failed: en1996.m-82.lc-min.wall-members.simplified-shear left: Some((UnverifiedBasis, 0, "loadCases is empty: the load of this check is unknown, so it is not verified.")) |
| semio_s_artifact_norm_en1996_editor | `live_acceptance::every_handle_binding_of_the_default_document_resolves_to_a_typed_kind` | handle 'wall-concentrated:gauge-f-b' writes 'walls[id=wall-concentrated].fBPa' which resolves to no typed kind: Some("operation 0 refused: mutation.invariant: fBPa must be a finite value greater than  |
| semio_s_artifact_norm_en1996_examples | `example::snapshot_asset_is_the_pack_print_of_the_dsl_document` | assertion failed: decode_en1996_pack(&bytes).expect("the snapshot asset decodes") == document |
| semio_s_artifact_norm_en1996_examples | `example::strength_rows_are_complete_and_wait_only_for_confirmed_norm_values` | en1996.6.1.2.compression.wall-north.ulsinz: 0.08228969658299906 instead of 0.315973512592629 |
| semio_s_artifact_norm_en1996_examples | `pack_twins::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | 2 twin findings: loadbearing-wall: the pack is stale against its DSL |
| semio_s_artifact_norm_en1996_examples | `example_multi_fail::noncompliant_example_dsl_asset_parses_and_fails` | fail en1996.1-2.fire.load.wall-weak missing remedies |
| semio_s_artifact_norm_en1996_inferences | `compliance_report_tests::compression_emits_phi_stations_at_the_bottom_mid_and_top_sections_and_flexure_a_height_profile` | assertion failed: (quarter - mid * 4.0 * 0.2 * 0.8).abs() < 1e-9 |
| semio_s_artifact_norm_en1996_scene | `unit::golden_scene_matches_committed_bytes` | assertion `left == right` failed: golden scene changed; rerun with SEMIO_UPDATE_GOLDEN=1 after reviewing the diff left: "{\"annotations\":[{\"data\":{\"anchor\":{\"x\":0.0,\"y\":0.0,\"z\":0.0},\"id\": |
| semio_s_artifact_norm_en1996_scene | `unit::the_bracing_diagram_distributes_the_storey_shear_by_stiffness` | accidental torsion adds to the design envelope: [34859.04819642316, 5140.951803576842] |
| semio_s_artifact_norm_en1996_scene | `unit::the_concentrated_load_terms_follow_eq_6_9_and_6_10` | assertion failed: (profile::bearing_terms(wall, &load).2 - 1.0).abs() < 1e-12 |
| semio_s_artifact_norm_en1996_scene | `unit::the_independent_oracle_agrees` | python oracle failed: {"ok": false, "checks": 398, "failures": ["fk:wall-openings: fk-m25 is not a power law", "fk:wall-openings: fk-m50 is not a power law", "fk:wall-openings: fk-m100 is not a power  |
| semio_s_artifact_norm_en1996_scene | `unit::the_numbers_of_the_scene_have_the_decimal_sign_of_their_language` | { "text: German [\"6.8\"] in \"Bemessungsfall EN 1996-1-1 3.4, 6.8: 3,00 x 0,30 x 2,50 m (angenommen, nicht eingegeben: Länge, Breite, Höhe), Ausnutzung 0,97\", English [] in \"Design case EN 1996-1-1 |
| semio_s_artifact_norm_en1996_scene | `live_law::a_drag_preview_stays_within_the_budget_on_a_large_document` | en1996/scene-drag: p95 497.9 ms exceeds 240 ms |
| semio_s_artifact_norm_en1996_scene | `web_page_law::the_edits_of_the_web_page_change_the_listed_parts_and_no_other` | the listed parts are not the drawn ones: edit	part	change	utilisation	style |
| semio_s_artifact_norm_en1996_schema | `checks::catalogue_tests::the_member_cases_follow_the_masonry_class` | assertion failed: capacity(MasonryClass::Class1, "M-44", "m-rd") > capacity(MasonryClass::Class3, "M-44", "m-rd") |
| semio_s_artifact_norm_en1996_schema | `checks::catalogue_tests::failing_outcomes_carry_a_remedy_that_flips_them` | M-20/v-rd: remedy t_m=3 leaves utilisation 1.171875 |

Afterwards: the loadbearing-wall pack and its `.spr.semio` are rewritten in the live and frozen tree. The scene golden is not renewed; the would-be file is `/private/tmp/claude-501/s/630522798485/scratchpad/golden-1996/scene-held-back.json`.
