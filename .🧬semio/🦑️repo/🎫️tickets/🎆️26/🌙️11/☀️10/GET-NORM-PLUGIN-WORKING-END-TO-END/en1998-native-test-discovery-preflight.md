# EN 1998 native test discovery preflight — 2026-12-13

Read-only source inspection; no Cargo or heavy command was run. The EN 1998 workspace `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/Cargo.toml` registers the relevant members. Test ownership follows the declared `[lib]` path and `#[path]` mounts, not the fixture directory name.

* `semio-s-artifact-norm-en1998-schema-formulas-worked-examples`: its lib root mounts `case_catalogue::tests` from `🧬️schema/📐️formulas/📇️catalogue/🧪️tests/🔬️unit/🦀️.rs`. The catalogue crate itself does not mount this test file. Filters `buried_pipeline_wave_passage`, `welded_pipe_fault_crossing`, `buried_pipeline_travelling_wave`, `buried_pipeline_fault_model`, `buried_pipeline_limit_state_route`, and `buried_pipeline_fault_design` address C98-53, 54, 55, 57, 58 and 59 respectively. C98-56 is FRP, not a buried-pipeline case.
* `semio-s-artifact-norm-en1998`: crate root lines 135–146 mounts `mutations_unit`, `schema_compliance`, `structures_tests` and `sqlite_snapshot_tests`. Exact tests include `tank_shell_evidence_events_apply_and_reverse_in_order`, `tank_shell_inspector_seeds_and_records_basis_and_course_edits`, `tank_shell_report_distinguishes_coverage_and_failure_modes`, `tank_shell_assessment_sqlite_roundtrip_preserves_nested_sections`, and `frp_retrofit_case_changes_only_its_associated_assessment` (C98-56).
* `semio-s-artifact-norm-en1998-editor`: lib root mounts `panels::catalogue`, whose local `#[cfg(test)]` module contains `buried_pipeline_trace_exposes_addable_screening_orientation_and_alignment_cases`. Hosted AS-20 to AS-19 remains a browser scenario and is not proved by Cargo.

No missing native module ingress was found for these listed tests. This is static discovery, not proof of successful compilation or nonzero execution; use the runner output and counts. A single coordinated post-Play compiler lane can compile and execute the three library suites with:

```text
repo cargo --configuration=prototype --parallelism=1 --store=shared -- test -p semio-s-artifact-norm-en1998 -p semio-s-artifact-norm-en1998-editor -p semio-s-artifact-norm-en1998-schema-formulas-worked-examples --lib
```

This runs all unit tests in those three libraries, avoiding an accidentally over-restrictive shared test-name filter and repeated compilation. Confirm all named tests appear and pass; if a targeted diagnostic is required, rerun the owning package and filter listed above after the same admitted build. Admission and actual compilation remain unverified.

## C98-60 and public route

C98-60 is in the same catalogue test file and the worked-examples crate mounts it. Its filter is `buried_pipeline_system_classification_records_network_reliability_basis`; the entry names EN 1998-4:2006 6.1(2)–(5). Its evaluator is reached through the declared `buried_pipe_system_classification` module. The earlier three-package command includes this fixture.

Production and worked examples share the actual catalogue crate: the schema reexports `semio_s_artifact_norm_en1998_schema_formulas_catalogue` as `case_catalogue`; inferences reexports that same module; the editor catalogue renders `verification_catalogue_table::<En1998Cases>` and `render_catalogue_with_case_browser::<En1998Cases>`, and its properties route uses that same `En1998Cases`. The full seismic check calls `case_catalogue::evaluate_design_case`. The worked-examples test imports the catalogue crate directly, so it tests the shared implementation, not a second production catalogue. These are source-route findings, not a mounted UI or compile result. Re-reading the declarations found no missing ingress for the new fixture or its evaluator.

## Restored above-ground catalogue tests

The catalogue test file had lost the C98-43–50 test bodies. Their eight exact added bodies were recovered from `🧰️scripts/en1998-part4-workflows-source-delta-0846.patch` and `en1998-above-ground-pipeline-workflows-through-0933.patch`; their fixture paths exist and parse as JSON. Its preimage SHA-256 was `4ef712bba0e9acf2fe8b462fee9a0baf7c05f6095f41ad5b0e716aeb94298157`, after exact recovery `e745a29b2af3400dc0ce57059759256d204ba773d4e11c6da4e068c1fcd2f9d3`. Added `QuantityKind` import required by the recovered tests.

No exact retained C98-51/52 test bodies were found in ticket patches. Two new integrated fixture replays were authored using the existing independent SQLite-checked 16- and 15-row fixtures: `above_ground_support_layout_compares_each_documented_component` and `above_ground_pipeline_system_classification_follows_recorded_evidence`. The resulting test-file SHA-256 was `cb0887e6aa6aa6d75475822ba31b4e35140289aa5064887db3f2894918ea5187`. The worked-examples manifest now explicitly declares its existing `serde_json` test use as a dev-dependency. Static checks confirm all C98-43–55 and C98-57–60 literals, fixture existence, JSON parsing and valid TOML; C98-56 association is tested separately in the top-level artifact as documented above. Native execution is still required; none was launched during the Play run.
