# Generation2d Test Failures 1219

Baseline: `cargo test --workspace --no-fail-fast` in the generation2d workspace gave 305 passed, 49 failed.
Reference for every migration: the generation3d workspace.

## Root causes and fixes

| Group | Root cause | Fix |
| --- | --- | --- |
| Ordered-map "must be explicitly retired" in mutation tests (delete/create generation) | Tests dropped `Generation2dMutation` and inverse steps without retirement | Applied the generation3d `Retired` guard pattern to the four mutation tests |
| Same panic in `generation2d_retire_mutation_cold` | The apply bridge only retired widgets, leaking the `OrderedMap` of `CreateGeneration` and the `DslValue` of `ChangeGenerationValue` | `generation2d_retire_mutation_cold` delegates to `Generation2dMutation::retire_cold`, which now covers `CreateWidget`, `ReplaceWidget`, `CreateGeneration` and `ChangeGenerationValue` |
| Same panic in the generations window tests | `handle_generation` cloned the generation state plus the selected values and dropped them unretired; the unused `preview_values` field returned a clone | State is retired with `GenerationPlayState::retire_decoded`, the unused `preview_values` field is removed |
| Retirement tests: "retirement field requires its original producer invocation" | The testkit retirement driver predated `StepSession` / `refreshed_turn` | Testkit driver replaced by the generation3d driver (names converted) |
| Document-retirement byte assertion off by 264 | The oracle `Arc` route also frees its allocation and `ArcLeaseRetirement` | Assertion follows the 3D law (owned + shared allocation + lease retirement) |
| "registered fixture did not reach its exact terminal-empty witness" (FinalBackings quote 1955120 bytes against a 1 MiB grant) | The legacy 2D host envelope decode authorities held an inline `Generation2dMutationSession` (about 30 KB per slot times 64 fixed registry slots) | Host migrated to the generation3d typed owned envelope: `Generation2dMutationDecodeAuthority` and `Generation2dPackSnapshotAuthority` now use the typed Pack receiver (`OpBinaryReceiving`); legacy session, retained-mutation-owner(+accept), envelope-decode-authorities and pack-snapshot-and-mutation-decode-authorities are deleted |
| `every_fourteen_variant_decodes_through_retained_structural_grants` | `encode_op` emits a full Pack file; the legacy session expected the legacy op frame | Test replaced by the generation3d round trip (`decode_op` plus text/binary equivalence); renamed `every_variant_decodes_through_retained_structural_grants`; fixture value `[1.0, ...]` became `[1, ...]` because Pack canonicalises integral floats |
| `retained_pack_outer_cancellation_preserves_subexact_source...` | Law of the deleted legacy session; no 3D counterpart | Removed with the session |
| Disconnect mutation fixture tests | Three fixture synapses were parallel edges, so re-connecting hit the parallel-edge no-op | Distinct `toPort` values in the before/after snapshots |
| `scene_nodes_become_a_drawing...` | Text node lacked a supported family | Added `"family":"Anta"` |
| Provisional wire law | Encoder emits floats; serde `Value` distinguishes `3.0` from `3` | Seven expected numbers in `cases.json` became floats |
| preview-eval fixture | After an abort the cancellation drains first (`cancellationGate.whileDraining: "wait"`) | Row renamed `an-abort-holds-the-run-until-its-cancellation-drains`, expected hop `wait` |
| flow-source digest and scene tests | `SnapshotRead::new` replaced by `new_captured` | Tests use `new_captured` |
| `render_paints_the_selection_it_is_handed` | Test decoded the scene spine only, the selection rides a lane carrier | Uses `decode_fixture_scene_with_lanes` |
| `history_edit_inputs_resolve` / `history_edits_end_to_end` ("0 committed cases") | Fixture root was one directory too shallow | Fixture root `../../..` |
| `the_bundled_example` demo-session test | Fixture path relative to the wrong manifest dir | Path now relative to the editor package |
| svg selector law | The test projection used the retired `v1|...` wire; the wire is now canonical JSON | Projection replaced by canonical JSON |

## Verification status
Verified by running: the `semio-s-artifact-procedural-2d-host` package (4 of 4 pass, including the migrated envelope, `every_variant_decodes_through_retained_structural_grants` and the retirement laws).

Edited but NOT yet verified by a test run, because the host's memory queue (`repo capacity`) never admitted another job (over an hour of waiting) and a full `--workspace` build at `-j3` exceeded the 9830 MB cargo cap and was killed:
- the generations window and registered-fixture tests in `editor-routes_2` (ordered-map retirement in `handle_generation`, the FinalBackings quote after the envelope migration, the `history_edit_acceptance_law!` fixture root)
- mutation tests (`Retired` guard, disconnect fixture, provisional `cases.json`), preview-eval fixture, io scene family, flow-source `new_captured`, flow window lane decode, svg selector JSON projection, demo-session fixture path

Not diagnosed: `the_bundled_example_is_a_one_page_pdf_1_4` ("the document evaluates to no drawing": the default demo snapshot evaluates, but `output_drawing_handles` finds no `draw.drawing` output; needs a run printing the eval JSON), and `retained_provisional_scene_laws::original_procedural_scene_keeps_actual_read` (probably fixed by `new_captured`, unverified).

Run commands: `repo capacity run --memory=2300 --cpu=2 -- cargo test -j1 --offline --workspace --no-fail-fast` (the 2816 MB request exceeded what the host could provide).

## Note on generation3d
The generation3d demo-session test has the same bad fixture path as the 2D one; left untouched (out of scope).

## Stale replica files restored from HEAD
None.
