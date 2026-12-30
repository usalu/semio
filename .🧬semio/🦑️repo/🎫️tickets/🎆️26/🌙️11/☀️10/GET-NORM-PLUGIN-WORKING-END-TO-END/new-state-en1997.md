# EN 1997, second round (25 December)

Third round (named crates): 530 passed, 1 failed; no incremental red; golden step changed nothing.

| binary | law | first lines of the failure |
|---|---|---|
| semio_s_artifact_norm_en1997_scene | `live_law::a_drag_preview_stays_within_the_budget_on_a_large_document` | en1997/scene-drag: p50 328.4 ms exceeds 240 ms |

# EN 1997, second round (25 December)

Result: 543 passed, 3 failed; no incremental red; probe 0 false passes; golden rerun changed nothing. Open: change-groundwater-level declares `rejected` but no vector reaches it; row en1997.dew-01.q.water-sand-well is missing; drag p50 385 ms under load.

| binary | law | first lines of the failure |
|---|---|---|
| mutation_vectors | `committed_vectors_hold` | change-groundwater-level: the descriptor declares {"applied", "no-op", "rejected"}, production dispatch reaches {"applied", "no-op"} from the committed vectors |
| semio_s_artifact_norm_en1997 | `checks_compliance::a_value_in_place_of_an_entry_is_open_and_names_the_field` | no row en1997.dew-01.q.water-sand-well |
| semio_s_artifact_norm_en1997_scene | `live_law::a_drag_preview_stays_within_the_budget_on_a_large_document` | en1997/scene-drag: p50 384.5 ms exceeds 240 ms |

# EN 1997, new state, frozen run (25 December, 00:20-01:02)

Result: 528 passed, 15 failed, all targets compile (no plain compile errors). Probe: 0 false passes, 0 unfinished; 27 rows with a computed value below 0, all UnverifiedBasis (slope-02/03/04 with negative or huge ground values; details in ~/norm-proof/probes/run-1997.txt). Incremental laws green.

Golden differences (8 files: scene fixture, packs and DSL of demo, compliant, ground-showcase, noncompliant and others; nothing renewed): `/private/tmp/claude-501/s/630522798485/scratchpad/golden-1997/old` against `.../new`. The committed mutation vectors are stale too (`committed_vectors_hold`: produced diff is not the committed diff).

Drag preview p50 313 ms (budget 240) was measured under load; repeated quietly at the end.

| binary | law | first lines of the failure |
|---|---|---|
| integration | `tests_11::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | demo: the pack does not decode: Refusal(TextRefusal(TextError { kind: InvalidValue, message: "expected Float, found List([Record(RecordValue { fields: RecordFields { entries: [(0, Text(\"lc-bsP\")), ( |
| integration | `tests_11::every_palette_document_round_trips_byte_identically_through_the_dsl_codec` | assertion `left == right` failed: demo: print(decode(asset)) is not byte-identical to the asset left: "semio norm.en1997.dsl v1\nstructure-id=geo-demo-compliant geotechnical-category=2 design-situatio |
| mutation_vectors | `committed_vectors_hold` | /Users/ueli/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/../../../../🧪️tests/🧫️fixtures/🧬️mutations/⚓️change-anchor-spac |
| semio_s_artifact_norm_en1997 | `checks_compliance::an_entered_circle_never_verifies_a_slope_without_a_searched_one_and_its_failure_stays` | assertion `left == right` failed left: 0.9224005863753233 |
| semio_s_artifact_norm_en1997 | `checks_compliance::a_value_in_place_of_an_entry_is_open_and_names_the_field` | en1997.rw-04.k0.wall-W1: LocalizedCopy { en: "k0 = 0.5000. Not entered: slope of the ground behind the wall, field backfillSlopeDeg. Calculated with 0°, level ground; favourable, own assumption withou |
| semio_s_artifact_norm_en1997 | `checks_compliance::every_document_choice_reaches_its_own_branch` | cannot access index 0 of JSON array of length 0 |
| semio_s_artifact_norm_en1997 | `checks_compliance::every_optional_ground_field_is_asked_for_while_it_is_empty` | crestLoad: Fail LocalizedCopy { en: "FoS=0.84 (GEO-3 per EN 1997-1 §2.4.7.3.4 / DIN 1054 NA; slices by depth, governing layer layer-sand, L=14.0 m, GWL=4.0 m, γ_φ=1.25). Governing water table: horizon |
| semio_s_artifact_norm_en1997 | `checks_compliance::the_extruded_body_has_a_search_of_its_own` | SlipBody { plane: 0.8854626664235149, gain: 0.0, extruded: 0.8854626664235149, volume: 0.9491716317328821, circle: [16.67247687452851, 7.522922650356115, 4.522922650356115], water: Horizontal } agains |
| semio_s_artifact_norm_en1997 | `model_regen_assets::regen_dsl_and_pack_assets_match_the_codecs_or_bless` | /Users/ueli/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/📦️packages/🦀️rust/../../🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🎬️demo/🗣️.dsl.semio is stale (5039 bytes, expected 5430); regenerate  |
| semio_s_artifact_norm_en1997 | `checks_compliance::perturb_every_editable_leaf_changes_some_check` | editable leaves that did not change any check: ["anchors[0].inclinationDeg", "anchors[0].spacing", "anchors[0].tendon", "embeddedWalls[0].passiveMobilisation", "footings[0].baseInterfaceFrictionDeg",  |
| semio_s_artifact_norm_en1997_checks | `spec_trace_tests::every_spec_id_is_traced_to_a_check_of_a_typed_entity_or_a_design_case_entry_that_produces_checks` | en1997 spec trace has 1 defects: GEO-F01: no example document or design case emits a check id matching `en1997.6.5.bearing.below.` |
| semio_s_artifact_norm_en1997_examples | `pack_twins::every_pack_and_json_twin_equals_the_dsl_document_of_its_example` | 6 twin findings: demo: the pack does not decode: Refusal(TextRefusal(TextError { kind: InvalidValue, message: "expected Float, found List([Record(RecordValue { fields: RecordFields { entries: [(0, Tex |
| semio_s_artifact_norm_en1997_scene | `unit::golden_scene_matches_committed_bytes` | assertion `left == right` failed: golden /Users/ueli/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🎬️scene/📦️packages/🦀️rust/../../🧪️tests/🧫️fixtures/🏛️scene/🔣️ |
| semio_s_artifact_norm_en1997_scene | `web_edits::the_edits_of_the_web_page_give_these_numbers` | opened: en1997.11.bishop.slope-S1 0.9263232083298559 |
| semio_s_artifact_norm_en1997_scene | `live_law::a_drag_preview_stays_within_the_budget_on_a_large_document` | en1997/scene-drag: p50 313.2 ms exceeds 240 ms |

## Earlier note

# EN 1997: reds of the new state

Shared base, crate semio-s-plugin-norm-app-surface-panels (en1997-signature-window-refusal-shared.patch):

```
thread 'handcrafted_signature::sections::tests::a_disclosure_that_does_not_fit_keeps_its_first_rows_and_says_so' (494113682) panicked at 📇️registry/🧬️contract/🖥️app-surface/🧾️panels/📦️packages/🦀️rust/../../🖐️handcrafted-signature/📜️sections/🧪️tests/🦀️.rs:48:121:
window: PluginAssemblyError { code: "ui.fixed-capacity", message: "norm UI admission failed / Zulassung der Norm-Oberfläche fehlgeschlagen", original: None }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
