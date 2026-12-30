# EN 1994, second round (25 December)

Third round (named crates): 556 passed, 4 failed; no incremental red; probe not run. The one changed golden (showcase scene) is released to the live and frozen tree: entity statuses unchanged, only crack and fire ratios in the sixth digit and the introduction utilisation of col-C2 (1.90 to 1.95) and col-C3 (8.05 to 8.31), both fail before and after.

| binary | law | first lines of the failure |
|---|---|---|
| semio_s_artifact_norm_en1994 | `inferences_compliance_report::heavier_section_oneof_remedy_writes_designation` | assertion failed: again.utilization < fail.utilization \|\| again.status != CheckStatus::Fail |
| semio_s_artifact_norm_en1994_editor | `asset_laws::every_palette_document_obeys_the_remedy_law` | 222 remedy law findings: full-showcase: en1994.6.2.2.vpl.girder-G1 remedy 0 on 'beams[id=girder-G1].steel.twM': option 0 does not help: UnverifiedBasis u 0.1739 -> UnverifiedBasis u 0.1739 |
| semio_s_artifact_norm_en1994_editor | `unit_tests::render_right_after_an_edit_shows_updated_checks_without_evaluate` | the checks window shows the edited report: {"accessibility":{},"bindings":[],"children":[{"accessibility":{},"bindings":[],"children":[],"component":{"completed":1.2,"total":1.2,"type":"progress","val |
| semio_s_artifact_norm_en1994_scene_tests | `unit::golden_scenes_match_the_committed_bytes` | assertion `left == right` failed: golden /Users/ueli/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../../🧫️fixt |

# EN 1994, second round (25 December)

Result: 554 passed, 7 failed; no incremental red; probe 0 rows, 0 false passes. The six golden files of this run are copied to the live and the frozen tree; the pack and scene rows below are those files before the copy. Open: the mutation vectors (the inverse of remove-beam does not restore) and the checks window after an edit.

| binary | law | first lines of the failure |
|---|---|---|
| mutation_vectors | `committed_vectors_hold` | the summed inverse diffs must equal the negative of the forward diff, d.inverse(base); sum=Object([("annex", Null), ("structureKind", Null), ("steelFYPa", Null), ("beams", Object([("removed", Array([] |
| semio_s_artifact_norm_en1994_editor | `asset_laws::regen_dsl_and_pack_assets_match_the_codecs_or_bless` | /Users/ueli/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../../🖼️assets/🌉️composite-bridge-girder/🎒️.pack.semio is stale (2500 by |
| semio_s_artifact_norm_en1994_editor | `asset_laws::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | assertion `left == right` failed: composite-bridge-girder: the pack is stale against its DSL left: En1994Snapshot { annex: En, structure_kind: Bridge, steel_f_y_pa: 355000000.0, beams: [CompositeBeam  |
| semio_s_artifact_norm_en1994_editor | `unit_tests::render_right_after_an_edit_shows_updated_checks_without_evaluate` | the checks window shows the edited report: {"accessibility":{},"bindings":[],"children":[{"accessibility":{},"bindings":[],"children":[],"component":{"completed":1.2,"total":1.2,"type":"progress","val |
| semio_s_artifact_norm_en1994_examples | `example::snapshot_asset_is_the_pack_print_of_the_dsl_document` | assertion failed: decode_en1994_pack(&bytes).expect("the snapshot asset decodes") == document |
| semio_s_artifact_norm_en1994_examples | `pack_twins::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | 4 twin findings: composite-bridge-girder: the pack is stale against its DSL |
| semio_s_artifact_norm_en1994_scene_tests | `unit::golden_scenes_match_the_committed_bytes` | assertion `left == right` failed: golden /Users/ueli/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../../🧫️fixt |

# EN 1994, new state, frozen run (25 December, 01:29-01:53)

Result: 541 passed, 19 failed. One plain compile error fixed first, in the live and the frozen tree: missing `use ..CharacteristicAction` in `part_slab` of the checks. Probe: 0 false passes, no unit over 5 s, but the 900 s total budget ended with 3 of its documents unfinished, so the coverage is partial. No incremental-law red. See `/private/tmp/claude-501/s/630522798485/scratchpad/golden-1994` for golden differences when present.

| binary | law | first lines of the failure |
|---|---|---|
| mutation_vectors | `committed_vectors_hold` | /Users/ueli/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/../../../../🧪️tests/🧫️fixtures/🧬️mutations/🏋️change-slab-action |
| semio_s_artifact_norm_en1994 | `inferences_compliance_report::examples_are_complete_and_one_document_keeps_every_stand_in` | assertion `left == right` failed: en1994.9.7.3.mk.slab-S2 1.0073024054982818 left: Fail |
| semio_s_artifact_norm_en1994 | `inferences_compliance_report::committed_documents_keep_the_promise_of_their_name` | 2 pass, 47 fail: [ "slab-punching-pass: [\"en1994.6.7.4.introduction.col-C1\", \"en1994.9.3.sheeting.slab-S1\", \"en1994.9.7.2.mrd.slab-S1\", \"en1994.9.7.3.mk.slab-S1\", \"en1994.9.7.5.vrd.slab-S1\", |
| semio_s_artifact_norm_en1994 | `inferences_compliance_report::third_party_cross_check_tables_agree` | oracle stderr=Traceback (most recent call last): File "/Users/ueli/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🚦️check-outco |
| semio_s_artifact_norm_en1994_checks | `case_catalogue::tests::a_protection_beyond_the_formula_is_refused` | [CheckResult { id: "en1994.c94-12.input.case-heavy", part: "EN 1994-1-2", clause: ClauseId { family: "EN 1994-1-2", part: "4", section: "4.3" }, subject: SubjectRef { entity_id: "case-heavy", path: "c |
| semio_s_artifact_norm_en1994_checks_catalogue | `beam_fire::tests::steel_temperature_follows_the_lumped_capacity_oracle` | 196.41145191141538 vs 195.5715 |
| semio_s_artifact_norm_en1994_checks_catalogue | `beam_fire::tests::reduced_moment_follows_the_stress_block_oracle` | 390959.3973304857 vs 391573.86 |
| semio_s_artifact_norm_en1994_checks_catalogue | `beam_fire::tests::slab_field_matches_the_numpy_replica_of_the_scheme` | 163.31296730050644 vs 162.4878 |
| semio_s_artifact_norm_en1994_editor | `asset_laws::regen_dsl_and_pack_assets_match_the_codecs_or_bless` | /Users/ueli/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/../../../🖼️assets/🌉️composite-bridge-girder/🎒️.pack.semio is stale (2500 by |
| semio_s_artifact_norm_en1994_editor | `asset_laws::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | assertion `left == right` failed: composite-bridge-girder: the pack is stale against its DSL left: En1994Snapshot { annex: En, structure_kind: Bridge, steel_f_y_pa: 355000000.0, beams: [CompositeBeam  |
| semio_s_artifact_norm_en1994_editor | `live_acceptance::every_registered_entity_kind_deletes_a_multi_selection_as_one_atomic_batch_that_undoes_and_redoes` | assertion `left == right` failed: kind 'beam': undoing the one batch restores the document left: Object([("annex", String("En")), ("structureKind", String("building")), ("steelFYPa", Number(Float(3550 |
| semio_s_artifact_norm_en1994_editor | `asset_laws::every_palette_document_obeys_the_remedy_law` | 4 remedy law findings: composite-floor-beam-failing: en1994.6.6.5.5.spacing.beam-B1 remedy 0 on 'studs': option 0 does not help: Fail u 1.7647 -> Fail u 1.7647 |
| semio_s_artifact_norm_en1994_editor | `unit_tests::render_right_after_an_edit_shows_updated_checks_without_evaluate` | the checks window shows the edited report: {"accessibility":{},"bindings":[],"children":[{"accessibility":{},"bindings":[],"children":[],"component":{"completed":1.2,"total":1.2,"type":"progress","val |
| semio_s_artifact_norm_en1994_examples | `example::snapshot_asset_is_the_pack_print_of_the_dsl_document` | assertion failed: decode_en1994_pack(&bytes).expect("the snapshot asset decodes") == document |
| semio_s_artifact_norm_en1994_examples | `pack_twins::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | 4 twin findings: composite-bridge-girder: the pack is stale against its DSL |
| semio_s_artifact_norm_en1994_inferences | `tests::both_sides_of_a_support_need_studs_for_the_bars` | LocalizedCopy { en: "N_c,req(M_Ed) = 0 kN, 26.0 studs per half span, Σ P_Rd = 1388.2 kN (mean P_Rd = 69.4 kN, P_Rd,1 = 81.7, P_Rd,2 = 83.3, k_t/k_l = 0.85). The studs beside a support also carry the s |
| semio_s_artifact_norm_en1994_inferences | `tests::a_stand_in_for_a_missing_entry_leaves_the_row_open_and_names_the_field` | assertion `left == right` failed: en1994.7.4.crack.beam-B1 1.093139358752556 left: Fail |
| semio_s_artifact_norm_en1994_scene_tests | `unit::golden_scenes_match_the_committed_bytes` | assertion `left == right` failed: golden /Users/ueli/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/🧪️tests/🧿️companion/📦️packages/🦀️rust/../../../🧫️fixt |
| semio_s_artifact_norm_en1994_scene_tests | `web_page::the_edits_of_the_web_page_give_the_listed_rows_and_the_oracle_agrees` | assertion `left == right` failed: rows the oracle does not calculate left: ["en1994.1-2.4.2.insulation.beam-B1", "en1994.1-2.4.3.mfi.beam-B1", "en1994.1-2.4.3.theta.beam-B1", "en1994.3.materials.beam- |
