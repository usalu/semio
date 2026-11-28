# Editor robustness fixes F3-F8 (2026-11-28)

Crate root E = `process3d/standards/1/subsets/any/editor`, S = its parent (`any`).

## Changes, laws and results per flag

| Flag | Change | Law (test) | Result |
|---|---|---|---|
| F3 `exportModel` | `S/io/rs`: `export_process3d_model` maps only `step` to the STEP exporter and returns `Err("unknown process export format ...")` for anything else. `E/editor-impl`: `PROCESS3D_EXPORT_FORMATS = [step, obj, stl, glb]`; the `exportModel` bridge arm refuses any other format as `process3d.action.invalid`. | `export_model_refuses_unknown_formats` (`E/tests/unit/command-surface`): the four declared formats decode, `pdf` is refused with `process3d.action.invalid`, and `export_process3d_model(.., "pdf")` and `(.., "")` are `Err`. | passes (editor lib) |
| F4 `setCamera` | The host renderer sends `{position, target, zoom, up?}` under `camera` (`World3dHost/scene-schema buildWorldCameraDispatchArgs`). The command consumes `position`, `target` and optional `fov`. I removed `up` and `zoom` from the manifest declaration (the command ignores them; the decoder tolerates the extra keys the renderer sends, and `camera-gesture.json` still passes `zoom` and `up`). | `set_camera_manifest_declares_only_consumed_fields`, plus the existing `renderer_camera_gesture_republishes_the_pose_without_resetting_the_field_of_view`. | the new law passes (editor lib); the existing gesture test is in `process3d_workpiece_window` and passed in the 20:03 run (re-run was SIGTERM-killed, see below) |
| F5 notices | `E/editor-impl` notices table: `process3d.capability.stock-limit`, `process3d.stock.display-only` and `process3d.import-model` (the coordinator renamed it to `process3d.media.import` and added the grammar assertion) now each have en/de text; the table is `[(&str, LocalizedLabel); 5]`. | `every_user_reachable_fault_code_has_a_localized_notice` (the coordinator extended it with `is_fault_notice_code`). | passes |
| F6 text mutations | `S/io/text/mutations/rs`: `process3d_mutation_from_dsl` now returns `Result<_, TextError>`. The three `.expect("valid ... json")` calls became `embedded_json(..)?` (`TextError::from_value_error` at 1:1); `parse_op` propagates it. | `malformed_embedded_json_in_op_text_is_refused_without_panicking` (`S/io/text/mutations/tests/unit`): a malformed `step_json` and a wrong-shape step are `Err`, checked under `catch_unwind`. | passes (`-p semio-s-artifact-process-process3d-mutations --lib malformed_embedded`, exit 0, 1 passed). The first version failed because its wrong-shape corruption (`\"measure\"` replace) did not change the op line; fixed to replace `measure` and assert the line changed. Full mutations lib: 113 passed, 1 failed (that law, before the fix) |
| F7 required args | `E/editor-impl` `command_from_action`: new helpers `required_text/number/vec3`. Missing or empty `id` (removeStep, removeWorkshopMachine, moveStep, setStepEnabled), `catalogId`/`machineId`, `machine`, `index`, dropStep ids/position, `stepJson`/`step`, patchInspector `target`/`field` plus one value, stepCursor `delta`, worldFaceDragEnd `normal`/`startPoint`/`distance`, importModelFile `name`/`payload`, engagementInput `value`, the sun values, setContributions `json` and setSnapshot `json`/`document` are refused as `process3d.action.invalid`. Optional args are unchanged (setCursor value, addStep ids/measure/position, setStock kind default, setActiveExample, faceExtent). UI callers checked: the artifact and workshop panels send `id`/`catalogId`/`machineId`, the inspection panel sends `target`/`field`/`value` and `id`/`index`, the tree drop sends all four drop args, and the face-drag dispatch in `World3dHost handle-pointer-up` sends all fields. | `missing_required_action_args_are_refused_as_invalid`: 21 refused cases, `setCursor` without a value stays accepted, `setSunAzimuth {value:135}` decodes. | passes; `process3d_panels_workshop` (12 of 13 pass) and the editor lib show no refusal-caused failures (see below) |
| F8 sun sliders | The renderer attaches the slider value as `args.value` (`ShellHelpers/window-panes/window-measures WindowMeasureSlider`, line 31: `{...measure.onChange.args, value}`). The kit's `None` args are therefore correct, and the bridge reads `value` with the F7 required number. No framework change was needed. | `sun_sliders_dispatch_their_setters_leaving_the_value_to_the_renderer` (`plugin/tests/world3d-host-unit`) plus the bridge half in `missing_required_action_args_are_refused_as_invalid` (`setSunAzimuth {value:135.0}` becomes `SetSunAzimuth{135.0}`). | passes (`-p semio-plugin-window-kits-rich --lib -- sun_ projection_`, exit 0, 5 passed) |

## Test runs (all through `repo capacity run` into the shared target dir; every cargo exit status read from `$T/generated/*.done`)

Scripts: `$T/editor-robustness-run.sh`, `$T/editor-robustness-retry.sh` (retries when rustc is SIGTERM-killed), `$T/world3d-law-run.sh`.

- Editor crate, final result (`editor-robustness-out-editor-final.txt`, exit 101): lib 41 passed, 4 failed; `process3d_bearbeiten_pane_smoke` 13 passed, 1 failed; `process3d_panels_workshop` 12 passed, 1 failed. All five new or changed laws are in the passing set.
- The earlier "Permission denied (os error 13)" for `process3d_panels_workshop` was a truncated 592-byte garbage file written as the test binary at `build/debug/build/semio-s-artifact-process-process3d-editor/31f93950713984c3/out/process3d_panels_workshop-*` when the nested link was killed under memory pressure (`ld` peaks around 8 GB RSS). I deleted that one unit's out files and fingerprints (not the target dir); it rebuilt and ran, and the error is gone.
- Many runs were killed by SIGTERM at the link stage (`signal: 15`, runs 2-8, with `process3d_panels_workshop`, `process3d_workpiece_window` and the lib test as the victims). Cause: a heavily loaded shared machine; another worker's links run concurrently. It is not a code error.
- One run failed in `semio-plugin-abi` with `E0433 cannot find wasip2` after another worker's 04:40 edit of `plugin/io/rs` (gated `wasip2` on wasm32). The same worker fixed `plugin/schema/pure/rs` at 04:57 and the next run compiled.

## Remaining failures: all outside my changes

| Test | Evidence |
|---|---|
| `contributions_and_examples::a_frozen_scrub_tagged_host_configuration_press_retires_its_dispatch_shell` | Panic at `editor/harness/rs:360:276` with `UnsupportedOwner: host action has no original producer declaration`. It comes from `plugin/instance/command-routes/staging/actions/rs:45`, `drive_original_host_configuration`, entered at `:159-161` when `original_emission.host_active()` is still true for the next, non-`setContributions` action (the history-edit exit). So the emission state is not retired after the frozen press; that is framework instance state. My `command_from_action` is not on that path: the press carries a valid non-empty `json` and the refusal that occurs is `timeTravel.frozen`. The instance staging files changed after 20:00 yesterday (many files under `plugin/instance`). The test was added by the coordinator in the same ticket (`native-rust-editor-tests.md:108`). |
| `history_edits_end_to_end` | `value.refusal: replacement input is not the admitted canonical operation wire` in `acceptance-policy-pump-and-drive/rs:117`, framework store lifecycle. Documented as open in `archive-genesis-and-host-laws.md` and `browser-e2e-v4.md`; it passes alone per `close-birth-ledger.md:24`. No refused action is involved. |
| `pane_smoke::bearbeiten_pane_loads_applies_undoes_and_closes` | `WorkLimit: host lifetime fuel exhausted across fixture turns` at `pane-smoke-law/rs:45:130` while the published example crosses the archive door. A fuel budget, not an argument refusal; documented in `brep-snapshot-size.md:104`. |
| `production_envelope::vcs_artifact_app_production_maintenance_swap_publishes_the_deep_document` | `load did not reach terminal (Pending): Begin` at `production-envelope/rs:148`; the loader never settles. No action bridge is involved; see `debug-residue.md`. |
| `process3d_panels_workshop contributions::shipped_extensions_replay_mixed_capabilities_on_one_workpiece` | `Operation("boolean failed: ambiguous classification: no interior UV sample found for face face-31-0")`, a kernel boolean failure at `workshop/tests/unit/contributions/rs:178`. Every action the test sends has valid required args (`target`/`field`/`value`, `id`, `catalogId`+`machineId`), so the F7 refusals are not involved. The test is listed as stale or open in `native-rust-editor-tests.md:41,56,64`. |

I did not revert the five failing tests with git (forbidden); the attribution rests on the panic paths above and on the five tests failing identically in the 20:03 run, before the `process3d.media.import` rename and the notices-law change.

## Not run

- A full final-state mutations lib run after the law fix (only `malformed_embedded` was re-run: 1 passed; the other 113 passed in the earlier full run).
- `process3d_workpiece_window` in the final runs (its link was SIGTERM-killed repeatedly); it passed in the 20:03 run and nothing it exercises changed except the `setCamera` manifest.
- `semio-plugin-window-kits` (non-rich) lib has 6 unrelated failures (`command_json_bridge_tests`, `merge_ui_values_tests`) in files I did not touch; not investigated.

## Repro

```
T=.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END
repo capacity run --memory=4096 --cpu=2 -- $PWD/$T/editor-robustness-retry.sh -p semio-s-artifact-process-process3d-editor --lib
repo capacity run --memory=4096 --cpu=2 -- $PWD/$T/editor-robustness-retry.sh -p semio-s-artifact-process-process3d-io -p semio-s-artifact-process-process3d-mutations   # io: exit 0 (0 tests); mutations as above
repo capacity run --memory=4096 --cpu=2 -- $PWD/$T/world3d-law-run.sh -p semio-plugin-window-kits-rich --lib -- sun_ projection_
```
