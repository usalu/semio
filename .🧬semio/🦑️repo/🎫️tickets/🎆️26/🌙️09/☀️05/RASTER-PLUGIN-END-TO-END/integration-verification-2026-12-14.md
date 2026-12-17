# Raster Plugin Integration Verification (2026-12-14)

Status: INCOMPLETE. The Rust image volume (`.cache/b/r/m`) is at 96 percent (about 1.5 GiB free of 31 GiB) because of other agents' builds, so cargo refuses or fails to create output directories. No test of this ticket has produced a real verdict except those listed as passed.

## Compile fixes made
- E0061: `settle_framework_reserved_admission` has two callers on the 4-argument instance function; both now use the 3-argument law wrapper `semio_plugin::artifact_app_laws::settle_framework_reserved_admission` (Raster layer-and-camera-laws line 145, Hub space unit tests line 78). A repo-wide grep found no other direct callers.
- `plugin/⚖️authoring-law/🦀️.rs`: `install_unscheduled_catalog` takes a `Result`; the document catalog result is passed through instead of unwrapped early.
- tests-16 part-3: imported `TEST_RETAINED_COMMAND_REFUSAL`; added `#![recursion_limit = "256"]` to the tests-16 crate root (async layout depth overflow).
- Job crate `serde_json` dev-dependency was already present on the live tree.

## Results per item
1. E0061 Raster layer tests: source fixed, `two_raster_clients_*` NOT yet compiled or run (build blocked on disk).
2. `png_decode_static_policy_refuses_animation_where_the_png_crate_reports_frames`: earlier "failure" was `repo test-rust` refusing (command.cargo-native-only), not a test failure. Coordinator reports the pixels crate passed in the native run.
3. Job construction tests: coordinator reports 35 pass and 1 fail (`deadline_interrupted_construction_resumes_the_original_candidate`, regression from the re-entry change, handed to another agent).
4. `a_silent_keyed_worker_beyond_one_unit_grant_completes_across_turns_within_every_grant`: tests-16 did not compile (missing constant, recursion limit; both fixed). Re-build (`integ-build-6.log`) queued/running; NOT yet run.
5. Perf test `retained_progress_steps_cost_a_bounded_number_of_original_turns`: tests-05-4 compiled with exit 0; the test itself has NOT been run, so no measured `RETAINED_PROGRESS_TURNS` value and the 20-turn bound is not tightened. APNG retained-job and Raster refusal tests: not run.

## Pending
`integ-build6.sh` (retained-command plus tests-16 `--no-run`) and `integ-build7.sh` (raster-editor-layer-tests `--no-run`, after raster-native-test-6.log EXIT) are queued; then run tests by exact name with `repo cargo ... -- test -p X <name>`.
