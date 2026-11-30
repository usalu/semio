# 🧪 Model Workspace Test Cycle 72

- started: 11-29 11:29, ended: 11-29 13:23, bless: 0
- exit: 101
- ok binaries: 512, failed binaries: 2, failed tests: 4

## Compile errors
```
135444-     Running unittests 🦀️.rs (/Users/ueli/Documents/semio/.cache/b/r/m/u/l/p99b4ba/prototype/build/semio-s-artifact-bim-model-ifc/77fc5e8d2f08d114/out/semio_s_artifact_bim_model_ifc-77fc5e8d2f08d114)
135445-
135446-running 0 tests
135447-
135448-test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
135449-
--
138467-     Running unittests 🦀️.rs (/Users/ueli/Documents/semio/.cache/b/r/m/u/l/p99b4ba/prototype/build/semio-s-artifact-bim-model-values/5c3d65bbb5260b1c/out/semio_s_artifact_bim_model_values-5c3d65bbb5260b1c)
138468-
138469-running 0 tests
138470-
138471-test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
138472-
--
140373:error: 2 targets failed:
140374-    `-p semio-s-artifact-bim-model-gestures-tests --lib`
140375-    `-p semio-s-artifact-bim-model-v1 --lib`
140376-[repository:command] still running after 6831 s
140377-[repo cargo] units: 1454 in total, 88 local hits, 59 fetched from the fleet (0 served from the lane seed), 1307 compiled here, 0 offloaded to other machines, 11 build scripts served
140378-[script] {"owner":"repository:build","command":"cargo:build-entry","stage":"running","activity":{"resource":"cargo:workspace-selection","mode":"shared","elapsedMs":0}}
140379-repository:command failed with exit code 101
```

## Infrastructure
```
3709:warning: a `-j` argument was passed to Cargo but Cargo is also configured with an external jobserver in its environment, ignoring the `-j` parameter
34426:[admission] unit semio_framework_replication_format is held back: it needs about 1536 MB, the host has 5326 MB available with a margin of 2458 MB (warden level calm); waited 0 s / Einheit semio_framework_replication_format wird zurüc
34428:[admission] unit semio_framework_replication_presence is held back: it needs about 1536 MB, the host has 5326 MB available with a margin of 2458 MB (warden level calm); waited 0 s / Einheit semio_framework_replication_presence wird zu
106422:[admission] unit semio_s_artifact_stdio_svg_diff is held back: it needs about 588 MB, the host has 4411 MB available with a margin of 2458 MB (warden level calm); waited 0 s / Einheit semio_s_artifact_stdio_svg_diff wird zurückgehal
106425:[admission] unit semio_s_artifact_stdio_gltf_model_snapshot is held back: it needs about 1587 MB, the host has 4411 MB available with a margin of 2458 MB (warden level calm); waited 6 s / Einheit semio_s_artifact_stdio_gltf_model_sna
106431:[admission] unit semio_s_artifact_stdio_ifc_2x3_base is held back: it needs about 865 MB, the host has 4564 MB available with a margin of 2458 MB (warden level calm); waited 10 s / Einheit semio_s_artifact_stdio_ifc_2x3_base wird zur
106432:[admission] unit semio_s_artifact_stdio_csv_snapshot is held back: it needs about 633 MB, the host has 4564 MB available with a margin of 2458 MB (warden level calm); waited 3 s / Einheit semio_s_artifact_stdio_csv_snapshot wird zur�
106498:[admission] unit semio_s_artifact_stdio_pdf_tables is held back: it needs about 256 MB, the host has 4564 MB available with a margin of 2458 MB (warden level calm); waited 0 s / Einheit semio_s_artifact_stdio_pdf_tables wird zurückg
112932:[unit-cache] Unit semio_s_artifact_bim_model_diff needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
112934:[unit-cache] Unit semio_s_artifact_bim_model_diff compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
112936:[unit-cache] Unit semio_s_artifact_bim_model_diff needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
112938:[unit-cache] Unit semio_s_artifact_bim_model_diff compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
116624:[unit-cache] Unit semio_s_artifact_bim_model_ramp_runs needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
116626:[unit-cache] Unit semio_s_artifact_bim_model_ramp_runs compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
116829:[unit-cache] Unit semio_s_artifact_bim_model_ramp_runs needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
116831:[unit-cache] Unit semio_s_artifact_bim_model_ramp_runs compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
119160:[unit-cache] Unit semio_s_artifact_bim_model_wall_layout needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
119162:[unit-cache] Unit semio_s_artifact_bim_model_wall_layout compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
122136:[unit-cache] Unit semio_s_artifact_bim_model_quantities needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
122138:[unit-cache] Unit semio_s_artifact_bim_model_quantities compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
122143:[unit-cache] Unit semio_s_artifact_bim_model_quantities needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
122145:[unit-cache] Unit semio_s_artifact_bim_model_quantities compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
122230:[unit-cache] Unit semio_s_artifact_bim_model_plan_linework needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
122232:[unit-cache] Unit semio_s_artifact_bim_model_plan_linework compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
122246:[unit-cache] Unit semio_s_artifact_bim_model_plan_linework needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
122248:[unit-cache] Unit semio_s_artifact_bim_model_plan_linework compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
123324:[unit-cache] Unit semio_s_artifact_bim_model_wall_geometry needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
123326:[unit-cache] Unit semio_s_artifact_bim_model_wall_geometry compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
123331:[unit-cache] Unit semio_s_artifact_bim_model_wall_geometry needs more memory than this machine carries and no larger machine claimed it within 20 s (queue-timeout unclaimed): it compiles here alone under the memory warden.
123333:[unit-cache] Unit semio_s_artifact_bim_model_wall_geometry compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
```

## Failures
### gestures-tests
- `bim-gesture-app` at 🧪️tests/🧰️fixture/🦀️.rs:279:256: :: settle the typed operation: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copied_b
- `mirror::editor::bim::gestures::app_tests::a_wall_is_typed_through_the_entry_field_of_the_mounted_window_and_escape_empties_the_field` at 🧷️app/🦀️.rs:25:10: :: the mounted gesture law holds: Any { .. }
### v1
- `bim-plan-window-isolation` at 🧪️tests/🧰️fixture/🦀️.rs:279:256: :: settle the typed operation: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copied_b
- `mirror::editor::bim::unit_tests::two_plan_windows_keep_their_own_storey_and_camera_and_the_document_stays_untouched` at 🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:422:10: :: window isolation law: Any { .. }
- `mirror::editor::bim::unit_tests::quick::history_edits_end_to_end` at semio-plugin-testing-acceptance-0.1.0/../../🎛️acceptance-policy-pump-and-drive/🦀️.rs:124:9: :: original acceptance driver failed before app close: : PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress {
- `mirror::editor::bim::unit_tests::quick::conflict_history_edits_end_to_end` at semio-plugin-testing-acceptance-0.1.0/../../🎛️acceptance-policy-pump-and-drive/🦀️.rs:124:9: :: original acceptance driver failed before app close: : PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress {
