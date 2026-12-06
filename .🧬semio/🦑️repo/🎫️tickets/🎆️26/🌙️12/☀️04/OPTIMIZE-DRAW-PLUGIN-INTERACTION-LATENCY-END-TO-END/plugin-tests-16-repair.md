# plugin-tests-16 repair

Crate `semio-plugin-tests-16` (98 compile errors at start; 30 after the first pass, all in a foreign crate that was fixed by its owner meanwhile). The sdk-crossing log named in the brief did not exist; errors came from a fresh run.

## Root causes and fixes
1. Retained work API moved to effect/poll form (`RetainedAllocationEffect`, `RetainedWorkPoll`, factory reply). Fixed in:
   - `close-turn-wire-input-and-no-state-disposers`: `close_root` uses `factory_retire_snapshot` + `testing::fx/settled`.
   - `snapshot-retirement-gesture-and-agent-transaction`: `TestSnapshotRetirement` now owns a `ControlledRetirement`; lying factory built on `factory_retire_framed`.
   - `continuation-publication...`: `NativeResultWire::close` copied from part-2 (`testing::fx`).
   - receipt test (`composition/emission/preparation/receipt/tests`) and `mounted-owned-child`: `prepare_child_one` / `close_child_one` replaced by effect-based `prepare_child_one(effect)` / `close_child_original(effect)`.
   - `test_original_pending_child_group_closure`: dropped its unused `close` parameter (source).
2. Test bodies lost their native-page receive step: restored `receive_native_result_pages`; removed the dead `issued`/`holding`/`admitted` branches (item-1 fixture: widest 1, crossings == pages). Last test given its original-caller wrapper and `cx`.
3. `handle_action` now takes `&mut` args/meta, identity and `cx`, returns `Option`: replaced with `artifact_app_laws::dispatch_fixture_action` (composed checkpoint, reserved undo).
4. `fixture_step` needs a job return origin: local `job_step`/`close_job_origin` helpers (same protocol as part-4).
5. Private/cfg(test) API: `ContractComposedApp` fields made `pub` (as `ContractApp`); `stamp_and_cache_interaction_ui` (cfg(test)) replaced by `OriginalRenderInteractionStamp` via a macro, new dev-dependency `semio-plugin-instance-jobs`; `PeerPresenceRoot` `.len` field / `.iter()`; `ArtifactFixedRegistry::get`; `PluginLifecycleFailure.primary` for fault codes; `absorb_created_children` replaced by `register_child`; `ReferenceSpaceMember` import; `PagedBytes::to_vec_owner`; tests-16 `semio-framework-value` gets feature `testkit`.
6. Removed mount (not deleted file): `include!("../child-read-capture")` in part-3 root. It tests `ChildContentView::capture_read` / `store::ArtifactChildRead`, which exist only in unmounted files (never compiled; added together with the test on 2026-10-04). Needs the feature mounted first.

## Status
Run 4 died after admission with the build-tool error "Export named 'snapshotRequirePackedManifestV1' not found" (not the code); per the coordinator no rerun until that is fixed. Rerun: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test -p semio-plugin-tests-16` from the repo root.
Until then: compile result and test outcomes, including `a_batching_turn_grant_drives_a_typed_operation_in_far_fewer_host_crossings_than_a_one_item_grant` (calls `test_typed_operation_batches_worker_steps_into_few_crossings`), are not yet known. Runtime risks: effect with zero-item/zero-depth grants in the receipt test; lying-factory framing accounting.
The generated folder was emptied externally once, losing run 3 output.
