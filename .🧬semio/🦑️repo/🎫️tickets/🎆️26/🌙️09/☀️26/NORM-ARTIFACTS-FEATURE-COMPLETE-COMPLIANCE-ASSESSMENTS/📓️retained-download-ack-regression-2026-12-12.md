# Mounted download acknowledgment regression

2026-12-12. Draft only; no shared Rust or app source was changed, and no native build was started.

## Exact boundary

The host enters `plugin_acknowledge_typed_operation_result` in `runtime/🧰️ops/🧾️typed-operations/🦀️.rs`, which obtains exclusive mutable instance access and calls `VcsArtifactApp::acknowledge_typed_operation_result` in `plugin/🧵️instance/🪢️members/📥️staging/🧾️typed-operation-results/🦀️.rs:6`. The latter validates token and capacities, then calls `operation.acknowledge_result_page` before moving the successful `ArtifactToolCompletionValue::Download` to `media.segmented_downloads` and pushing the completion. The last three actions must not happen for a stale selected download. The full operation already owns `source_identity`, `canonical_revision: [u8; 32]`, and `artifact_generation`, in `plugin/🧵️retained-command/🔄️full-operation/🦀️.rs`. `ArtifactDownloadOutput` in `plugin/📜️declaration/🎞️media/🦀️.rs` has no such proof or currentness policy; its optional encoding is not one.

The existing mounted publication gate calls `typed_operation_document_is_fresh` before publication units. The intended failing interleaving is strictly later: take the resulting real Download page, close the page to obtain its exact token, make and await a genuine committed document edit on the same actor, then submit that token. Neither the IFC worker pre-handoff check nor a test that changes the revision before presentation proves this gap. Check all 32 bytes and generation, not merely the 64-bit revision prefix.

## Executable fixture splice and assertions

Use `plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-2/🦀️.rs` as owner: its delayed-result fixture at lines 231–280 already obtains a real runtime instance and calls `page.close(mounted_policy.close)` followed by `plugin_acknowledge_typed_operation_result`. It currently exercises `TypedOperationResultLane::Child`; substitute a dedicated current-sensitive real Download command built from the existing paid `DownloadWork` in `plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-4/🎞️host-events-media-cancel-and-download-seam/🦀️.rs`. Its existing worker test stops at job completion, so it cannot itself observe host transfer. The app-level positive fixture `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️context/🏗️raw-app-fixture/🦀️.rs:452–481` demonstrates the other half: real `advance_typed_operation_publication`, `take_fixture_result_page`, and exact ACK; its generic `host_turn` immediately ACKs and therefore must be split or augmented to defer one Download page for this test.

Run two independently initialized cases through the same mounted action and same paid output, with original request/grant unchanged:

1. Hold a presented Download token; record the mounted full revision and generation; ACK without an edit. Assert exact token accepted once, exact original bytes available from segmented host custody, one completion, duplicate ACK rejected, and paid owners eventually retire.
2. Hold the equivalent Download token; commit and await an ordinary real artifact mutation, prove the live full revision changed before ACK while retaining the same selected operation, then ACK. Assert no segmented host download, no successful completion for that operation, a bounded stale terminal/refusal, and eventual paid retirement of page, publication and output. Also prove a separate unrelated operation completes. A distinct case replacing the generation is valuable but is not a substitute for this controlled content revision edit.

The current state machine lacks an explicit per-tool currentness marker and this test fixture lacks a mounted Download factory coupled to the real editable app. The test cannot yet be written as a compiling executable by merely swapping `Child` for `Download`: the existing part-2 fixture produces Child, and `DownloadWork` in part 4 is a job-only fixture. A test-only adapter must register that work as a real mounted action with the selected freshness contract and provide the normal committed mutation; no mock predicate, fabricated page or test-only direct store overwrite meets this test. Once that adapter and the selected policy exist, the above delayed-ACK splice runs the production owner. No claim is made that this draft has compiled or failed red.

## Repair gates

Route a stale ACK to a bounded deferred stale/controlled-close transition, not just `Ok(false)` forever and not an immediate unfunded drop. Do not treat metadata presentation as transferred download bytes; test both published result ownership and post-ACK segmented custody. Preserve existing behavior for explicitly historical snapshot exports unless a wider rule is proved. A synchronous check and transfer under the same mutable instance lock is a promising boundary, but only after demonstrating all relevant document commits and authority replacement use that serialization; generation, source revocation and cancellation each need their own witness. The normal host automatic-media acknowledgment path must reach the same enforcement. No change to existing policy, quota, or writer has been applied by this preparation.

Read-only source evidence: repo runs `20261212T182036011Z-62754-inkuee`, `20261212T182048593Z-64937-u1rlem`, `20261212T182053639Z-65889-ku10ae`, and `20261212T182105954Z-68183-4jonpd`. See `📓️retained-download-revision-plan.md` for the earlier freshness and retirement analysis.

## Test-only source preparation

`20261212T182254058Z-86502-x77dth` checked the current five published prototype source lists and found neither the part-2 fixture nor the part-4 download seam, as positive or expected-absence rows. `20261212T182411695Z-99994-1w38zt` similarly found none of the three inspected foundation fixture owners. The native test agent confirmed no concurrent ownership of the plugin contract test target.

In `20261212T182531820Z-13887-29qixw`, the existing `DownloadWork` was moved without changing its methods from the body of the part-4 job-only test to its included module scope, together with the imports it previously used locally. This is a preparatory refactor to reuse the real paid output and close owner in a mounted fixture; it does not yet register a factory, build a mounted command, present a page, or test ACK. Preimage SHA-256 `4cfb5eaa81bba13ea33b0d922efe1dcdf9e31720851a7fed2ecef6b1c3cb5b02`, postimage `c1eaf0b272f3a4e778a3f8ace8cd4f2ca6e218051c5f6c39c9af57fb9727c137`. No native compile or test has been run.

The editable test app delegates registration and construction to `test_restart_register` and `test_restart_build` in the foundation `🧰️test-app-command-owner/🦀️.rs`, so a real test must add a separate action/factory mode and construct the selected paid output through that owner rather than replace all existing fixture jobs or fabricate the result-page state. The remaining factory/producer/positive-ACK integration is not complete.

The preparation above was reverted in `20261212T182734902Z-35054-toz4eh` after confirming the dedicated mounted producer requires the original output queue and funded page allocation, push, seal and metadata. The test file exactly matches its original SHA `4cfb5eaa81bba13ea33b0d922efe1dcdf9e31720851a7fed2ecef6b1c3cb5b02`. `GeometryIfcWork` and `admit_retained_tool_producer` are the actual reference for those interfaces. No test-only Rust changes remain, and the mounted regression is pending.

## Dedicated paid work: wiring draft

The fixture bytes are `ack-fixture\n`, filename `fixture.txt`, MIME `text/plain`: the adjacent language-neutral `retained-download-paid-fixture.json` and `retained-download-paid-fixture-oracle.py` independently checked the byte lengths and exact hex with SQLite in `20261212T182829840Z-44634-y2gqd1`. This confirms 12 payload bytes and 21 metadata bytes, not a native runtime receipt.

Use a new test-only `TestApp<false, TEST_APP_TOOLS_DOWNLOAD>` mode so the existing `ApplyCountFromTask` command/action can be reused without changing its normal variants, registrations, or other modes. Its separate HostOnly factory owns `ArtifactRetainedCommandPayload<TestApp<false, TEST_APP_TOOLS_DOWNLOAD>>`, advertises exactly that selected tool ID and registers only in that mode. `test_restart_build` selects `semio_plugin_retained_command::producer::admit_retained_tool_producer` with `TestDownloadWork::new()` and existing command-ID mapping. The real producer supplies the original `ArtifactOutputChunks`; do not construct a fresh queue or prebuild bytes outside the funded turn. Registry, action identity, `OpBinary::TOOL_JOB_IDS`, owned factory proof and descriptor lane must all agree. Confirm the test app type-specific command mapping and use real original `snapshot_read` before implementing. The existing original `DownloadWork` allocates its output before the worker and is unsuitable for this mounted producer.

The owner is `ControlledRetirement<Owners>` with `Owners { chunks: Option<ArtifactOutputChunks>, page: Option<Vec<u8>>, filename: String, mime: String }`, `position`, `sealed`, and `closing`; derive `RetireOwned` exactly as the production ISO work does. One possible sequence, expressed as Rust pseudocode using the existing API names (the surrounding trait glue and imports must still be written and compiled):

```rust
// RECEIVE: original intake is a separate producer callback, not step().
cx.original_source_parent()?;
let intake = RetirementDemand {
    copy_bytes: 2 * size_of::<Option<ArtifactOutputChunks>>(), depth: 1,
    ..Default::default()
};
if owners.chunks.is_none() && cx.retained_work_can_enter(intake) && cx.charge_work_unit() {
    if incoming.is_none() { return Err(ValueError::invariant("missing original queue").into()); }
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: intake.copy_bytes, ..Default::default() })?;
    owners.chunks = incoming.take();
}
// Return whether owners.chunks.is_some(); do not consume the source on denial.

// STEP: before every state below, call cx.original_source_parent() and reject cancellation.
// A missing grant returns Pending/Progress without advancing the state.
// ALLOCATE PAGE:
let d = RetirementDemand { capacity_bytes: ArtifactOutputChunks::CHUNK_BYTES, depth: 1, ..Default::default() };
if cx.retained_work_can_enter(d) && cx.charge_work_unit() {
    let mut page = Vec::new();
    page.try_reserve_exact(ArtifactOutputChunks::CHUNK_BYTES)
        .map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "fixture page allocation"))?;
    let capacity = page.capacity();
    owners.page = Some(page);
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: capacity, ..Default::default() })?;
}
// COPY: quote copy_bytes = 12 and depth = 1, then charge one work unit;
// consume_retained with copied_items = 1 and copied_bytes = 12 before extending
// the existing page from b"ack-fixture\n". Advance position exactly once.
// PUSH: owners.chunks.as_ref().unwrap().push_original(&mut owners.page, None, cx)?;
// Advance only when true. PUSH itself quotes and pays its actual ledger.
// SEAL: owners.chunks.as_ref().unwrap().seal_original(cx)?; advance only when true.
// METADATA: quote capacity_bytes = 21 and copy_bytes = 21 + size_of::<ArtifactDownloadOutput>(),
// depth = 1. After grant and work-unit admission, try_reserve_exact the filename and MIME,
// append the constants, and consume their actual capacities and quoted copy bytes as
// GeometryIfcWork does, including its partial-allocation error progress.
// FINISH only after sealing and metadata admission:
let download = ArtifactDownloadOutput::new(
    mem::take(&mut owners.filename), mem::take(&mut owners.mime), None,
    owners.chunks.take().expect("sealed original queue"),
)?;
return Ok(ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() });
```

`work_demands` must advertise the next phase before `step`: page allocation 4096 capacity; payload copy 12; push `ArtifactOutputChunks::original_push_demands()`; seal `original_seal_demands()`; metadata the expression above. `push_original` demands `size_of::<Vec<u8>>() + 5 * size_of::<usize>() + size_of::<bool>()` copied bytes, one item, depth 1; `seal_original` demands `size_of::<usize>() + size_of::<bool>()`, one item, depth 1. These are architecture-dependent expressions, not fixed 64-bit ABI assumptions. A turn must have at least one item, depth one and sufficient copy/capacity for its *current* demand; each page allocation charges the actual `Vec::capacity()` returned by the allocator, which must fit the original grant. Queue reservation, worker construction and eventual release are separately funded by their existing owners; 4096 is not an entire operation quota or a new grant. On busy queue lock preserve the original page and retry; `push_original` and `seal_original` perform their own charge and must not be double-charged.

`begin_close` sets `closing`; derive all four next-close demands from `owners`, and call `close_original_effect_step(cx, demand, |effect| owners.step(effect.grant().maximum_copy_bytes, effect))`. Retain the queue/page/metadata on every failed or cancelled path until paid close; after `CompleteDownload` moves the original owners, the result owner handles them. Never treat a repeated close as a second release. For the positive mounted fixture: admit the action, advance maintenance and publication with the normal fixture loan, obtain and close the actual Download page, ACK its exact token without changing the generation or full revision, consume the segmented bytes once, and compare them against the JSON fixture; then settle and close all owners. Separate future stale tests must make a real committed revision edit between presentation and ACK.

This is a design, not executable or compiled Rust. It intentionally does not claim that `try_reserve_exact` always yields exactly 4096 capacity, that an existing grant is sufficient, or that actor/store serialization is proven. Exact factory registration, full trait implementation, allocation failure/cancellation tests, mounted API and the original-grant measurement remain to implement and test in a managed native slot. Source references: `plugin/📜️declaration/🎞️media/📤️producer/🦀️.rs`, ISO `📤️export-ifc-geometry/🦀️.rs:65–163`, and `plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🧰️test-app-command-owner/🦀️.rs:314–372`.
