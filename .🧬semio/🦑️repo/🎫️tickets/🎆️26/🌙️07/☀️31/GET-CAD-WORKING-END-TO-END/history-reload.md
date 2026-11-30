# History reload / acceptance suite on cad

## Ran
Only `cargo test -p semio-s-artifact-cad-cad --test cad_pane_smoke documents_reload_identically` (lane A, after long lock waits). One run (reload1) reproduced the failure on the current tree; later runs were blocked or cancelled by the HOLD. Nothing else verified after my edits.

## 1. documents_reload_identically / conflict_history_edits_end_to_end (OPEN, root cause not found)
Reproduced: create-node (fixture appends-node-3) archive load fails at DecodeForward "Replay: truncated at offset 37".
Findings so far: the failure is in the native receiving of the history op (hydration `📥️mutation/🦀️.rs` step_native_mutation), i.e. encoder (`prepared_operation_wire_source` -> Pack{tag, body, spec}) and receiver disagree for CreateNode. Hand-written protocol `🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio` declares `create-node: field node bytes; field index varint optional`. Prime suspect: CreateNode's `#[dsl(block)] node` and `index: Option<u32>` with `skip_serializing_if` (same shape as create-drawing). The tagged encode_op/decode_op round trip tests pass, only the Pack-source/native-receiving path is affected. I added a temporary [DEBUG] hex dump of the op bytes in the hydration step to confirm; the run could not finish (lock contention, then HOLD). Debug print is REMOVED. Next step: re-run with a hex dump of the stored op bytes, compare with the .semio record order.

## 2. unknown action key 'translateSelection' / 'setContributions' (FIXED in harness, not re-run)
Product is right: cad declares these as commands (`app_command` / `.command`), registry.get only holds actions; dispatch goes through handle_command (sourcing does the same with dispatch_fixture_command; flow/trinity seeds are declared actions).
- Framework harness `acceptance_verb` now routes an id that is a declared app command (not an action) through `dispatch_fixture_command` with an App address (app id from the app's instance_id). Compiles (reload1 build succeeded).
- cad pane-smoke test `koordinator_plain_contributions_reach_the_host_lane` now dispatches setContributions as a command.

## 3. "original report requires its installed semantic and retirement issuers" (OPEN)
Raised in store history-preview `step_derived_report_replay_in_order` when `owners.replay_preparation_factory`, `initial_snapshot_retirement_factory` or `mutation_retirement_factory` is None, i.e. the store replaying the report never had `install_document_store_owners_exact` run with those issuers. Not yet determined whether it is the parent store or a SemioMembers child store; not reproduced yet. cad's own store-preparation module supplies only one-item owners.

## Files changed
- 🧰️framework/.../🧪️tests/🧪️history-edit-acceptance/🎛️acceptance-policy-pump-and-drive/🦀️.rs (command routing in acceptance_verb)
- ✏️s/🔌️plugins/📐️cad/.../✏️editor/🧪️tests/🔬️unit/🪧️pane-smoke/🦀️.rs
- 🧰️framework/.../🏪️store/🧾️document/📜️history/💧️hydration/📥️mutation/🦀️.rs: debug added and reverted (net no change).
## Notes
Other agents' in-flight edits (cad-commands import_admission, cad-editor semio_framework_trace) broke two of my builds temporarily. Interactions side: none.


## Update after HOLD lifted (root causes found by reading; verification pending)

### Item 1 root cause (codec mismatch)
`CadMutation` declared `original_pack_value_operation_receiving!` (hydration decoder expects a Pack document / ToValue tree) while its persisted bytes are the tagged record frame (`format | tag | record body`, written by `prepared_operation_wire_source`, identical to `OpBinary::encode_op` = `encode_tagged_op`). The receiver therefore parsed record bytes as a Pack document and ran out at offset 37. Sibling pairings: fem uses pack-value OpBinary + pack-value receiving; gis/layout use tagged_value_binary + tagged_key receiving; norm uses decoded receiving over its own OpBinary.
Fix: `dsl::original_decoded_operation_receiving!(CadMutation)` (receiver runs the authored `OpBinary::decode_op`, the exact inverse of the writer; no wire change, no fixture change, no DslReceiving derives needed - the tagged-record receiver would have needed DslReceiving on 21 leaves, CadNode, ArtifactRef which has no receiving impl).
Test added (smallest owning crate, no editor link): `persisted_parent_operation_bytes_are_accepted_by_the_original_native_receiver` in cad io binary mutations unit tests (mounted in cad-mutations test target `cad_mutation_laws`), round-trips CreateNode with/without index and CreateShapeModel through `check_receiving_round_trip`. Run queued via rust-native.sh; result recorded below when it finishes.

### Item 3 root cause
`ArtifactEditor::build_document_store_owners` defaults to `bounded_artifact_store_owners`, which installs no replay-preparation / initial-snapshot / mutation retirement issuers; history Report replay (`step_derived_report_replay_in_order`) refuses with unsupportedOwner. Trinity overrides it with `cold_replay_document_store_owners`. Fix: CadPlayApp now overrides `document_store_owners_source_demands` and `build_document_store_owners` with the cold-replay catalog (`✏️editor/🪟️editor-and-interaction-scope/🦀️.rs`). Not compiled or run yet (needs editor build).

### Files changed (this update)
- cad schema mutations `🦀️.rs` (receiving macro swap)
- cad io binary mutations `🧪️tests/🔬️unit/🦀️.rs` (new test)
- cad editor `🪟️editor-and-interaction-scope/🦀️.rs` (cold replay owners)

### Status at hand-off
Nothing verified: the narrow codec test (`cargo test -p semio-s-artifact-cad-cad-mutations --test cad_mutation_laws persisted_parent`) is still queued behind other agents' heavy jobs in admit.sh; its output lands in `🗑️generated/hist-codec1.log` (a background process of mine, PID via `pgrep -f cad_mutation_laws`, left running on purpose). Item 3 fix additionally needs an editor build + `cad_pane_smoke` run (history_edits_end_to_end, documents_reload_identically, conflict_history_edits_end_to_end, child_history_edits_end_to_end).

### Result of the narrow codec run
`cargo test -p semio-s-artifact-cad-cad-mutations --test cad_mutation_laws persisted_parent` PASSED (1 passed, 0 failed). Not run against the pre-fix code, so it shows the new receiver accepts the persisted bytes, not that it failed before.

### Editor-level run: not done
Test targets were consolidated: `cad_pane_smoke` no longer exists; the acceptance macros (support harness) are mounted in the editor targets (`cad_editor_history` etc. of package semio-s-artifact-cad-cad-editor). The retry `rust-native.sh test -p semio-s-artifact-cad-cad-editor --test cad_editor_history context::` was refused: /Users/ueli/t/cad-HOLD exists again. To run once the HOLD lifts: that command (covers history_edits_end_to_end, documents_reload_identically, conflict_history_edits_end_to_end, child_history_edits_end_to_end, which also verify the cold-replay owners fix and the command-dispatch harness fix). The 🗑️generated folder had been removed; I recreated it.
