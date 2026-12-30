# EN 1992, second round (25 December)

Third round (named crates): 471 passed, 4 failed; all incremental laws green (the red of round two is fixed); golden step changed nothing; probe not run.

| binary | law | first lines of the failure |
|---|---|---|
| semio_s_artifact_norm_en1992 | `catalogue_examples::independent_python_oracle_matches_the_rust_catalogue` | V-05.util: rust 0.20875352964905203 python 0.2012835472578763 tol 0.000001 |
| semio_s_artifact_norm_en1992_editor | `live_acceptance::every_editor_action_is_reachable_by_touch_a_list_a_long_press_menu_and_nudge_buttons_in_both_languages` | default document: no nudge button changes grip 'beam-B1/bot/diameter' from its rest value |
| semio_s_artifact_norm_en1992_editor | `live_acceptance::every_grip_of_every_entity_kind_is_keyboard_operable_and_has_an_accessible_name_in_both_languages` | default document: grip 'beam-B1/bot/diameter' of beam-B1:bar-bot-0: no arrow key changes the bound field from its rest value (step 0.001) |
| semio_s_artifact_norm_en1992_scene | `live_law::a_drag_preview_stays_within_the_budget_on_a_large_document` | en1992/scene-drag: p95 553.9 ms exceeds 240 ms |

# EN 1992, second round test run (25 December, 03:52)

523 passed, 8 failed. Red incremental law: `live_law::incremental_equals_full_on_random_edit_sequences` of the scene, step 12; the incremental scene lacks the labels `col-C1:bond-label-vert` and `col-C1:bond-label-vert-top` that the full projection has.

| binary | law | first lines of the failure |
|---|---|---|
| semio_s_artifact_norm_en1992 | `checks_compliance::the_edits_of_the_web_page_give_the_recorded_numbers` | span 6 m to 7.5 m, before: en1992.6.3.interaction.beam-B1 0.5121517617160455 instead of 0.512154253 |
| semio_s_artifact_norm_en1992 | `checks_compliance::every_editable_leaf_influences_a_check_scope_aware` | templates without effect in any example (1): ["members[].bars[].length"] special={"fP01k", "pointForce", "tK", "prestress", "prestressSteelId", "epsUk", "ductility"} |
| semio_s_artifact_norm_en1992 | `catalogue_examples::independent_python_oracle_matches_the_rust_catalogue` | FA-13.v_rd_cp: rust 17234.775890623005 python 22979.70118749734 tol 0.000001 |
| semio_s_artifact_norm_en1992_editor | `live_acceptance::every_editor_action_is_reachable_by_touch_a_list_a_long_press_menu_and_nudge_buttons_in_both_languages` | default document: no nudge button changes grip 'beam-B1/bot/diameter' from its rest value |
| semio_s_artifact_norm_en1992_editor | `live_acceptance::every_grip_of_every_entity_kind_is_keyboard_operable_and_has_an_accessible_name_in_both_languages` | default document: grip 'beam-B1/bot/diameter' of beam-B1:bar-bot-0: no arrow key changes the bound field from its rest value (step 0.001) |
| semio_s_artifact_norm_en1992_scene | `unit::the_golden_scene_matches_the_committed_bytes` | assertion `left == right` failed: golden differs; rerun with SEMIO_UPDATE_GOLDEN=1 to update left: "{\"annotations\":[{\"data\":{\"anchor\":{\"x\":0.0,\"y\":0.0,\"z\":0.0},\"id\":\"global-checks\",\"t |
| semio_s_artifact_norm_en1992_scene | `live_law::incremental_equals_full_on_random_edit_sequences` | assertion `left == right` failed: incremental equals full at step 12 left: StructuralScene { schema: "semio.norm.structural-scene/v1", revision: SceneRevision { document_seq: 0, report_seq: 0 }, bound |
| semio_s_artifact_norm_en1992_scene | `live_law::a_drag_preview_stays_within_the_budget_on_a_large_document` | en1992/scene-drag: p95 1508.2 ms exceeds 240 ms |

# EN 1992, second round (25 December, probe finished 03:49)

No flagged row has status Pass or Warning: the probe found 0 false passes. All 380 flagged rows have status UnverifiedBasis, utilisation 0 and a computed value below 0. No infinite or non-finite utilisation and no utilisation below 0 was found. All documents were finished (0 unfinished, 45 minute budget). The probe records the computed value only, so it does not tell whether that value is a demand or a resistance.

Rows per document: 🏢️rc-building-showcase 365, 🏢compliant-office-frame 10, 🛢️liquid-retaining-fem-anchor 5. 5153 flagged evaluations in all.

| row id prefix | document | rows | evaluations | status | example |
|---|---|---|---|---|---|
| en1992.s-06 | 🏢️rc-building-showcase | 261 | 4569 | UnverifiedBasis | `en1992.s-06.slice_mz_9.case-s-06`: entered `cases.104.numbers.1.value = 4908700` gives u 0, computed -45096.651760885165 |
| en1992.s-11 | 🏢️rc-building-showcase | 26 | 28 | UnverifiedBasis | `en1992.s-11.m_cr.case-s-11`: entered `cases.107.numbers.18.value = -500000` gives u 0, computed -5416.6516203703795 |
| en1992.b-02 | 🏢️rc-building-showcase | 11 | 20 | UnverifiedBasis | `en1992.b-02.lb_rqd.wall-SW1-tens`: entered `members.4.longitudinal.0.diameter = 120` gives u 0, computed -3.879335082277244 |
| en1992.b-01 | 🏢️rc-building-showcase | 11 | 20 | UnverifiedBasis | `en1992.b-01.fbd.wall-SW1-tens`: entered `members.4.longitudinal.0.diameter = 120` gives u 0, computed -3362297400.000001 |
| en1992.br-03 | 🏢️rc-building-showcase | 5 | 11 | UnverifiedBasis | `en1992.br-03.v_rd_max.case-br-03`: entered `cases.70.numbers.0.value = 900000` gives u 0, computed -3189584689208737000 |
| en1992.b-02 | 🏢compliant-office-frame | 5 | 16 | UnverifiedBasis | `en1992.b-02.lb_rqd.slab-S1-bot`: entered `members.2.longitudinal.0.diameter = 120` gives u 0, computed -4.267268590504969 |
| en1992.b-01 | 🏢compliant-office-frame | 5 | 16 | UnverifiedBasis | `en1992.b-01.fbd.slab-S1-bot`: entered `members.2.longitudinal.0.diameter = 120` gives u 0, computed -3056634000 |
| en1992.st-04 | 🏢️rc-building-showcase | 3 | 368 | UnverifiedBasis | `en1992.st-04.force_2.case-st-04`: entered `cases.94.numbers.1.value = 0` gives u 0, computed -70710.67811865476 |
| en1992.pr-05 | 🏢️rc-building-showcase | 3 | 11 | UnverifiedBasis | `en1992.pr-05.relax.case-pr-05`: entered `cases.0.numbers.9.value = -2.5` gives u 0, computed -12406052.02596533 |
| en1992.m-08 | 🛢️liquid-retaining-fem-anchor | 3 | 12 | UnverifiedBasis | `en1992.m-08.eps_ud.b500c`: entered `reinforcementGrades.2.epsUk = -0.075` gives u 0, computed -67.5 |
| en1992.b-07 | 🏢️rc-building-showcase | 3 | 3 | UnverifiedBasis | `en1992.b-07.lpt2.case-b-07`: entered `cases.43.numbers.2.value = -1.1` gives u 0, computed -1.8136363636363635 |
| en1992.ak-01 | 🏢️rc-building-showcase | 3 | 3 | UnverifiedBasis | `en1992.ak-01.m_final.case-ak-01`: entered `cases.101.numbers.3.value = -200000000` gives u 0, computed -159399.4150290162 |
| en1992.aj-02 | 🏢️rc-building-showcase | 3 | 4 | UnverifiedBasis | `en1992.aj-02.phi_m_min.case-aj-02`: entered `cases.98.numbers.9.value = -20` gives u 0, computed -0.18155410312273057 |
| en1992.s-12 | 🏢️rc-building-showcase | 2 | 3 | UnverifiedBasis | `en1992.s-12.ec_eff.case-s-12`: entered `cases.25.numbers.2.value = -2.4` gives u 0, computed -23571428571.428574 |
| en1992.m-12 | 🏢️rc-building-showcase | 2 | 3 | UnverifiedBasis | `en1992.m-12.ec_eff.case-m-12`: entered `cases.24.numbers.2.value = -2.4` gives u 0, computed -23571428571.428574 |
| en1992.dt-09 | 🏢️rc-building-showcase | 2 | 4 | UnverifiedBasis | `en1992.dt-09.scl_max_near.case-dt-09`: entered `cases.52.numbers.3.value = -300` gives u 0, computed -0.18 |
| en1992.dt-02 | 🏢️rc-building-showcase | 2 | 2 | UnverifiedBasis | `en1992.dt-02.f_ed.case-dt-02`: entered `cases.45.numbers.3.value = -2` gives u 0, computed -200000 |
| en1992.a-03 | 🏢️rc-building-showcase | 2 | 2 | UnverifiedBasis | `en1992.a-03.h_i.case-a-03`: entered `cases.58.numbers.3.value = -500000` gives u 0, computed -2041.2414523193154 |
| en1992.v-05 | 🏢️rc-building-showcase | 1 | 1 | UnverifiedBasis | `en1992.v-05.v_rdi.case-v-05`: entered `cases.84.numbers.0.value = 900` gives u 0, computed -66231.88405797076 |
| en1992.t-05 | 🏢️rc-building-showcase | 1 | 1 | UnverifiedBasis | `en1992.t-05.v_f.case-t-05`: entered `cases.100.numbers.7.value = -2000000` gives u 0, computed -5000 |
| en1992.sl-04 | 🏢️rc-building-showcase | 1 | 3 | UnverifiedBasis | `en1992.sl-04.as_min.case-sl-04`: entered `cases.18.numbers.0.value = -40000` gives u 0, computed -0.00004663111111111109 |
| en1992.sl-03 | 🏢️rc-building-showcase | 1 | 2 | UnverifiedBasis | `en1992.sl-03.sigma_s.case-sl-03`: entered `cases.13.numbers.5.value = -200000` gives u 0, computed -1144061731.4157329 |
| en1992.s-34 | 🏢️rc-building-showcase | 1 | 2 | UnverifiedBasis | `en1992.s-34.sigma_s.case-s-34`: entered `cases.17.numbers.5.value = -200000` gives u 0, computed -1144061731.4157329 |
| en1992.s-31 | 🏢️rc-building-showcase | 1 | 2 | UnverifiedBasis | `en1992.s-31.sigma_s.case-s-31`: entered `cases.16.numbers.5.value = -200000` gives u 0, computed -1144061731.4157329 |
| en1992.s-30 | 🏢️rc-building-showcase | 1 | 2 | UnverifiedBasis | `en1992.s-30.sigma_s.case-s-30`: entered `cases.15.numbers.5.value = -200000` gives u 0, computed -1144061731.4157329 |
| en1992.s-24 | 🏢️rc-building-showcase | 1 | 2 | UnverifiedBasis | `en1992.s-24.sigma_s.case-s-24`: entered `cases.14.numbers.5.value = -200000` gives u 0, computed -1144061731.4157329 |
| en1992.r-07 | 🏢️rc-building-showcase | 1 | 2 | UnverifiedBasis | `en1992.r-07.eps_th.case-r-07`: entered `cases.39.numbers.0.value = 0.05` gives u 0, computed -0.17954999999712498 |
| en1992.r-06 | 🏢️rc-building-showcase | 1 | 1 | UnverifiedBasis | `en1992.r-06.eta_fi.case-r-06`: entered `cases.38.numbers.0.value = -1.35` gives u 0, computed -2.0833333333333335 |
| en1992.r-05 | 🏢️rc-building-showcase | 1 | 1 | UnverifiedBasis | `en1992.r-05.lambda_fi.case-r-05`: entered `cases.37.numbers.7.value = 0.05` gives u 0, computed -260.1327871192306 |
| en1992.m-13 | 🏢️rc-building-showcase | 1 | 2 | UnverifiedBasis | `en1992.m-13.eps_th.case-m-13`: entered `cases.35.numbers.0.value = 0.05` gives u 0, computed -0.17954999999712498 |
| en1992.m-07 | 🏢️rc-building-showcase | 1 | 4 | UnverifiedBasis | `en1992.m-07.z.case-m-07`: entered `cases.23.numbers.1.value = 45` gives u 0, computed -0.015 |
| en1992.m-05 | 🏢️rc-building-showcase | 1 | 1 | UnverifiedBasis | `en1992.m-05.alpha_r.case-m-05`: entered `cases.21.numbers.0.value = -2` gives u 0, computed -0.00000008274037093680878 |
| en1992.m-04 | 🏢️rc-building-showcase | 1 | 1 | UnverifiedBasis | `en1992.m-04.fck_t.case-m-04`: entered `cases.20.numbers.1.value = 0.0028` gives u 0, computed -7999999.999322366 |
| en1992.fa-13 | 🏢️rc-building-showcase | 1 | 1 | UnverifiedBasis | `en1992.fa-13.v_rd_cp.case-fa-13`: entered `cases.112.numbers.13.value = -1` gives u 0, computed -146241.92285387937 |
| en1992.fa-12 | 🏢️rc-building-showcase | 1 | 1 | UnverifiedBasis | `en1992.fa-12.delta_n_rd.case-fa-12`: entered `cases.111.numbers.0.value = -0.8` gives u 0, computed -23703.7037037037 |
| en1992.fa-06 | 🏢️rc-building-showcase | 1 | 1 | UnverifiedBasis | `en1992.fa-06.n_rk_cb.case-fa-06`: entered `cases.109.numbers.9.value = -1` gives u 0, computed -42867.45944605575 |
| en1992.f-07 | 🏢️rc-building-showcase | 1 | 5 | UnverifiedBasis | `en1992.f-07.lambda_s.case-f-07`: entered `cases.12.numbers.1.value = -0.8` gives u 0, computed -0.8 |
| en1992.f-02 | 🏢️rc-building-showcase | 1 | 3 | UnverifiedBasis | `en1992.f-02.delta_sigma_s.case-f-02`: entered `cases.7.numbers.7.value = 500000000` gives u 0, computed -509939691.52783835 |
| en1992.dt-13 | 🏢️rc-building-showcase | 1 | 2 | UnverifiedBasis | `en1992.dt-13.corner_tension.case-dt-13`: entered `cases.56.numbers.3.value = -250000000` gives u 0, computed -617283.9506172839 |
| en1992.dt-03 | 🏢️rc-building-showcase | 1 | 2 | UnverifiedBasis | `en1992.dt-03.sl_max.case-dt-03`: entered `cases.46.numbers.0.value = 900000` gives u 0, computed -1389797250199.8853 |
| en1992.br-05 | 🏢️rc-building-showcase | 1 | 1 | UnverifiedBasis | `en1992.br-05.as_min.case-br-05`: entered `cases.72.numbers.0.value = -75000` gives u 0, computed -0.00015480000000000002 |
| en1992.br-04 | 🏢️rc-building-showcase | 1 | 4 | UnverifiedBasis | `en1992.br-04.lambda_s.case-br-04`: entered `cases.71.numbers.3.value = -1` gives u 0, computed -0.8 |
| en1992.b-06 | 🏢️rc-building-showcase | 1 | 2 | UnverifiedBasis | `en1992.b-06.eta2.case-b-06`: entered `cases.42.numbers.2.value = 200000` gives u 0, computed -1998.68 |
| en1992.b-02 | 🛢️liquid-retaining-fem-anchor | 1 | 4 | UnverifiedBasis | `en1992.b-02.lb_rqd.wall-W1-vert`: entered `members.0.longitudinal.0.diameter = 160` gives u 0, computed -3.878267384278769 |
| en1992.b-01 | 🛢️liquid-retaining-fem-anchor | 1 | 4 | UnverifiedBasis | `en1992.b-01.fbd.wall-W1-vert`: entered `members.0.longitudinal.0.diameter = 160` gives u 0, computed -4484297400 |
| en1992.aj-01 | 🏢️rc-building-showcase | 1 | 1 | UnverifiedBasis | `en1992.aj-01.as_surf_min.case-aj-01`: entered `cases.97.numbers.1.value = -300` gives u 0, computed -0.0003 |

## Earlier note

# EN 1992, new state, frozen run (25 December, 00:42-01:17)

Result: 508 passed, 19 failed, all targets compile (no plain compile errors). Incremental laws green. Probe: 0 false passes; 366 rows with a negative computed value (none Pass/Warning); 3 documents unfinished at 900 s because single units run 5-34 s (list in ~/norm-proof/probes/run-1992.txt; hot: fire_field::solve_outline_with, Sec::elastic_forces, Sec::beyond).

Golden difference (nothing renewed): scene fixture, `/private/tmp/claude-501/s/630522798485/scratchpad/golden-1992/old` against `.../new`.

`every_length_from_negative_to_very_large_is_drawn_or_left_out` took 249 s against its own 240 s limit while other builds ran; drag p95 903 ms (budget 240) also under load. Both repeated quietly at the end.

| binary | law | first lines of the failure |
|---|---|---|
| integration | `tests_11::every_palette_document_obeys_the_remedy_law` | 1 remedy law findings: liquid-retaining-fem-anchor: en1992-3.crack.wall-W1 remedy 0 on 'members[id=wall-W1].liquidSigmaS': option 0 does not help: Fail u 1.3875 -> Fail u 1.3875 |
| semio_s_artifact_norm_en1992 | `checks_compliance::a_column_needs_its_whole_steel_for_the_design_compression_and_a_wall_for_its_area` | De: 0.497359197162173 |
| semio_s_artifact_norm_en1992 | `checks_compliance::a_forgotten_entry_leaves_its_checks_open_and_names_the_field` | assertion `left == right` failed: en1992.6.4.punching.slab-no-moments left: 2 |
| semio_s_artifact_norm_en1992 | `catalogue_examples::independent_python_oracle_matches_the_rust_catalogue` | BR-03.fatigue_joint_util: rust 617283.9506172839 python 0.48872739635791834 tol 0.000001 |
| semio_s_artifact_norm_en1992 | `checks_compliance::python_oracle_matches_utilizations_within_half_percent` | compliant check en1992.7.2.sigma-c.beam-B1: python=0.8306099666143798 rust=0.8414071090764274 rel=0.012832245348983395 |
| semio_s_artifact_norm_en1992 | `checks_compliance::the_edits_of_the_web_page_give_the_recorded_numbers` | span 6 m to 7.5 m, before: en1992.7.4.deflection.beam-B1 0.5837848959072596 instead of 0.583041548 |
| semio_s_artifact_norm_en1992 | `checks_compliance::every_editable_leaf_influences_a_check_scope_aware` | templates without effect in any example (2): ["members[].liquidFCtEff", "members[].liquidRhoPEff"] special={"ductility", "prestress", "pointForce", "tK", "epsUk", "fP01k", "prestressSteelId"} |
| semio_s_artifact_norm_en1992 | `checks_compliance::every_example_keeps_the_promise_of_its_name` | [ "torsion-strut-pass: [\"en1992.lq-03.util.case-lq-03\"]", |
| semio_s_artifact_norm_en1992_checks | `catalogue_registry::cases::tests::a_refused_case_has_the_status_and_the_advice_of_its_reason` | PR-07: ["cases[id=case-pr-07]"] |
| semio_s_artifact_norm_en1992_checks | `remedies_tests::a_punching_failure_with_stud_rows_is_repaired_through_the_weakest_stud_diameter` | a weakest stud diameter remedy |
| semio_s_artifact_norm_en1992_checks | `catalogue_registry::cases::tests::every_offered_choice_of_a_design_case_has_its_own_result_or_is_refused` | [ "BR-05.exposure: X0 and XC2 give the same results", |
| semio_s_artifact_norm_en1992_checks | `remedies_tests::a_stud_row_drag_updates_the_punching_outer_perimeter_and_stud_rows_of_the_dragged_slab_only` | assertion `left != right` failed: the stud diameter carries A_sw left: 0.7228867074407364 |
| semio_s_artifact_norm_en1992_editor | `live_acceptance::every_grip_of_every_entity_kind_is_keyboard_operable_and_has_an_accessible_name_in_both_languages` | default document: grip 'beam-B1/bot/diameter' of beam-B1:bar-bot-0: no arrow key changes the bound field from its rest value (step 0.001) |
| semio_s_artifact_norm_en1992_editor | `live_acceptance::every_editor_action_is_reachable_by_touch_a_list_a_long_press_menu_and_nudge_buttons_in_both_languages` | default document: no nudge button changes grip 'beam-B1/bot/diameter' from its rest value |
| semio_s_artifact_norm_en1992_scene | `design_views::the_crack_width_curve_passes_through_the_report_value_and_starts_uncracked` | monotone from the uncracked state |
| semio_s_artifact_norm_en1992_scene | `grade_families::the_steel_law_ends_at_k_f_yd_and_the_ductility_point_follows_the_grade_and_table_c1` | inclined branch ends at k f_yd |
| semio_s_artifact_norm_en1992_scene | `unit::the_golden_scene_matches_the_committed_bytes` | assertion `left == right` failed: golden differs; rerun with SEMIO_UPDATE_GOLDEN=1 to update left: "{\"annotations\":[{\"data\":{\"anchor\":{\"x\":0.0,\"y\":0.0,\"z\":0.0},\"id\":\"global-checks\",\"t |
| semio_s_artifact_norm_en1992_scene | `live_law::a_drag_preview_stays_within_the_budget_on_a_large_document` | en1992/scene-drag: p95 903.3 ms exceeds 240 ms |
| semio_s_artifact_norm_en1992_scene | `unit::every_length_from_negative_to_very_large_is_drawn_or_left_out` | 248.912585209s |
