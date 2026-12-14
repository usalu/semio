# Retained Command Host Authority

The production app-owned typed entry is `DispatchCtx::start_typed_command_operation` in `🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs`. Admission first verifies the exact app-owned registered producer, mounted instance, original command identity, operation slot, canonical revision and cancellation lease. The mount then constructs `ArtifactOwnedToolJobContext::new`, adds draft/transient source issuers, presence, original tool-run, provisional values and gesture, and admits the context before creating `ArtifactOwnedToolJobRequest` with an Original source binding and the captured document/revision.

The app-owned registration (`📜️declaration/👷️job/🧾️bounded-proof-and-factory-registry/🦀️.rs`) validates exact keys, schema, execution contract and per-tool publication lanes, but has no per-tool Original host source opt-in. The context currently exposes no host member; its retirement projection writes `original_host: None`. Thus PDF/SVG/PNG app-owned jobs cannot obtain a genuine Original host through this mount today.

A genuine revocable instance scope exists at `host_for_instance(meta.instance_id).retained_original_host()`. The reserved picker mount (`🧵️instance/🖼️render/📥️staging/🏷️reserved-jobs/🦀️.rs`) captures it only after matching the picker loan to the mounted instance, document and revision. The underlying `RetainedOriginalHost` in `🌐host/📦️original-host.rs` is instance-scoped and exposes raw document/link/hash open and upload operations; it does not itself bind authority to an individual typed operation.

Safe wiring therefore belongs at the app-owned factory registration and typed-command mount: declare an explicit per-tool Original source capability, validate it against the exact admitted registration, retain an operation-specific wrapper tied to instance epoch, parent document, canonical revision, original operation and permitted source purpose, and place that typed authority in the admitted context with funded controlled retirement. Capture must occur only after the mount validates the original frontier and before handing ownership to the producer; absent opt-in or mismatched context must refuse. Supplying the broad raw instance host to every job or authorizing by PDF/SVG/PNG name alone would exceed that boundary. Existing registration and host types do not provide this entire binding, so no wiring was added.

## Original Read Protocol Audit

No production framework call to `.original_open_retained` exists outside the host forwarding method; the reserved picker path captures Original host for picker/upload and does not provide an existing read consumer to wire. `RetainedOriginalHost::original_open_retained` accepts document, link and expected hash and returns a `SharedRequestReceiver`. Its funded `take_original(cx)` yields encoded `DocumentOriginalReceipt` bytes; `Pending { owner, verified, total }` or `Opened { owner, length, hash }` first supplies the host owner. Poll/read/close currently accept a raw u64 owner. The Shell effect owner validates the active plugin and instance and checks the document at open, but subsequent host owner IDs are tied to the active source, not a particular typed command operation.

A safe read-only operation wrapper must capture instance, exact document, revision, Original operation/source binding and host scope at the authenticated typed mount; consume the exact open receiver before issuing an opaque owner lease; verify all subsequent reply owners and page offset/length and opened hash; close or cancel and retire its receiver and scope under retained work; and expose no upload operations or caller-chosen owner IDs. Simply wrapping the raw host methods would give unrelated operations access to arbitrary same-instance owner IDs. Current registration has no typed per-tool source opt-in or issuer for this new lease, so this audit did not add an unauthenticated wrapper.

The Layout export already has an `OriginalRound` in `📤️export-tool-job/🧵️retained/📡️package-stream.rs`: it owns the actual receiver and reply, pays their retirement, validates nonzero/consistent owner, opened hash and page extent, and drives the source request sequence. It is application-specific (`PackageAssetPass`) and currently receives broad host/document/owner arguments. A common framework operation owner should extract that funded lifecycle and replace those arguments with the authenticated mount-bound read authority. A close starts cancellation and returns Pending; polling must continue until Closed or terminal failure.

## Terminal Read Failure

The Shell Original broker previously returned terminal `Failure::Unavailable` when its exact underlying request rejected a read, while retaining the active owner. A client seeing terminal failure could stop, leaving the single Original slot stuck. The broker now takes and drops that exact owner on this path, triggering its request cancellation. A language-neutral large-offset fixture and focused Rust regression cover open, a transport-level refusal, owner removal and exact cancel. Registered rustfmt parsed the modified owner successfully. The Rust test has not run because Cargo ingress may reclaim storage, which this task forbids.

The requested common read session was not added. The authority must own the real open receiver before it can bind an owner, retain and pay each receiver retirement between calls, and continue close polling after a pending open; publishing a host-only type or a raw-token interface would not enforce those properties. `OriginalSourceBinding::borrow(cx)` and `matches(cx)` supply the original operation, generation, payload and clock identity, but the actual mount must also authenticate the captured document and registered opt-in. The Shell terminal-read fix above is independent of that unfinished session.

## Rejected Open Completion

The Shell broker now captures an opaque read-owner witness directly from its actual active read and queued Pending, Opened or Page receipt. A completion rejected because the document session, instance, controller or plugin is missing or mismatched, or because host completion returns an error, abandons only the still-current owner matching that witness. Dropping that request requests cancellation; a stale witness cannot cancel a later request. Upload completions carry no read witness. The matching test uses a neutral fixture and exercises rejected open, exact cancellation, a later open, stale witness refusal and foreign binding refusal. Registered rustfmt parsed all three changed Rust sources; Cargo tests were not run because their ingress may reclaim storage. A successful host-completion return does not expose a delivery acknowledgment here, so undelivered replies reported as success remain outside this fix.

## Completion Acceptance Boundary

`RequestRegistry::resolve_original(id, &mut result) -> bool` is the actual cell-acceptance point: true moves the exact response into a matching shared receiver or pending future; false leaves its original body untouched when the id is unknown, the slot is no longer receivable, partial input is present or the receiver refuses it. `RetainedResponse::step` in `⚛️reactor/🔄️turn/📥️receiving/🦀️.rs` calls this later in a funded deferred turn, discards the bool, and retires a refused body. The earlier Shell `complete_host_request` return is ingress acceptance, not this later delivery result.

A safe protocol must carry a bounded correlated acknowledgment, e.g. `OriginalCompletionAck { instance_epoch, request_id, outcome: Accepted | Rejected }`, from the real `resolve_original` return through reactor exchange output and its host ABI to Shell. It must be emitted once under the original turn accounting, survive yielding and response retirement, and bind to the same instance epoch and request identity; false should mean Rejected rather than falsely asserting the reason was stale. Shell retains the opaque queued read-owner witness until this acknowledgment, abandons it only on an exact Rejected or a terminal failure, and releases it on Accepted. Epoch change/cancellation must settle outstanding witnesses and prevent an older acknowledgment from affecting a newer read. Changing only the receiver or treating a successful ingress call as acceptance cannot supply this result. The currently exposed ABI has no such correlated acknowledgment, so no partial producer change was made.

## Parked Original Completion Acknowledgment

The request registry now records whether a parked request came from an actual Original read effect. Reactor response handling applies the acknowledgment only to that trusted live classification, leaving unrelated completions unblocked when max-effects is zero. Before accepting a marked result, the reactor admits a bounded effect slot, checks the actual reserved capacity against its grant, and performs the registry transfer and `HostRequestCompletionAck` insertion in the same original-source effect. The registry returns its waker without firing; the reactor wakes it only after inserting the acknowledgment. Rejected marked requests retain a false acknowledgment until output capacity permits it; request id zero is suppressed.

The actor unit test covers real Original effect classification, ordinary and unknown request classification, refusal without consuming the donor, and accepted receiver handoff. The reactor stale-input fixture covers that unknown requests do not create an acknowledgment. Registered rustfmt parsed the modified Rust sources; Cargo tests were not run because ingress may reclaim storage. A request already removed from the registry loses its classification, so the unknown Original case remains unresolved and needs an Original-only bounded tombstone or a trusted tagged completion ingress.

## Retirement and Trusted Ingress Follow-up

`SharedRequestReceiver::take_original_for_retirement` now requires an active authenticated Original retirement turn, validates the borrowed source, and uses the retirement deadline rule with the same funded transfer as normal take. A neutral late-deadline fixture and focused test were added; registered rustfmt parsed both Rust files, while Cargo tests remain unrun.

A bounded removed-request tombstone could classify late replies but has no demonstrated retirement anchor tied to exact Shell cancellation: actor instance cleanup and Shell unmount occur at different boundaries. Retaining sent tombstones indefinitely can exhaust capacity; clearing them on actor teardown can lose the late rejection. A distinct trusted Original completion event is the clean alternative. Its native path runs through ProgramBridge, KernelClient, host event encoding, WIT and the reactor staged decoder. The browser path additionally builds paged prologue events in `createExtensionCompletion`, passes them through the shard-client envelope, and turns returned effects into the host response. A Rust-only tag would silently become generic Completed in that path. No incomplete event schema or codec change was made.


### Typed Original scheduler wake audit

The mounted typed command census (`🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs`, `has_runnable_tool_operation`) uses `MountedTypedCommandFullOperationStage::owes_guest_step` (`🧩️composition/📬️publication/⏳️ack-wait/🦀️.rs`), which marks every stage runnable except an already presented AwaitingAck page. `plugin-app-impl`, `poll-kernel-turn`, and `more-work-sources-and-tracing` propagate this census into reactor MoreWork. Waiting on an Original reply is therefore not independently parked: the guest remains runnable and may poll continuously.

`ToolRunJobPort::request_waker` (`📜️declaration/⏯️tool-run/🦀️.rs`) is a real existing wake for the resident ToolRun driver, whose `stepping` condition checks that exact port (`⏯️tool-run/🔁️refold-finalize-and-entry/🦀️.rs`). This port is not shown to be the mounted typed command owner; creating an unrelated one cannot wake that owner. A clean typed-command solution needs a funded operation-owned wake state, passed through its command context, a lost-wake-safe receiver registration and wait handshake, and census gating against that state. It must retire with the operation. Completion ingress must schedule the reactor turn. No implementation or execution was performed in this audit.

A disconnected Original receiver alone does not establish that the Shell owner closed: dropping a registry sender ends the receiver independently of Shell source reconciliation.


### Typed Original wake custody and parking

The typed pending command retains a separately admitted `DocumentOriginalReadWake`, returns it through its existing retained-close cursor on cancellation, and transfers the same owner to the mounted operation. The admitted Original context receives an alias of that owner; mounted retirement closes it after worker retirement. The typed selector and runnable census park only the exact waiting worker after producer, outcome, receipt and resume custody settle. Cancellation and terminal work remain runnable. Reactor `drive_turn_executors` drains the request registry after typed continuation on the same turn.

The language-neutral scheduler cases in `📖️original-read-park.json` cover waiting, readiness, cancellation, unsettled worker custody and other stages. An independent Node oracle accepted all five. Registered rustfmt parsed the modified Rust; its check reports existing formatting differences. Cargo and an actual end-to-end wake/cancellation test were not run.


### Dedicated Original completion guest ingress

`DocumentOriginalCompleted` now reaches the retained response owner through the WIT lift and bridge and carries its provenance until admission. The dedicated event can accept only a live registry slot issued for an Original effect; acceptance and that marker check share the registry lock. A generic completion cannot resolve an Original slot. Unknown, stale, duplicate or wrong-kind dedicated requests produce a negative acknowledgment under the existing paid output budget, while zero request IDs produce none. Unrelated registry occupancy is not released.

The retained-response fixture covers zero output capacity, stale negative acknowledgment and source retirement. The registry unit test covers live acceptance, duplicate, unknown and ordinary request preservation. Registered rustfmt parsed the edited source but its check reports existing formatting differences. Cargo and integrated guest/host transport tests remain unrun.


### Symmetric completion kind guard

Registry acceptance now compares the stored Original marker with the requested completion kind while holding the same registry write lock. Generic acceptance cannot consume an Original reply and dedicated acceptance cannot consume an unrelated reply. The existing retained-receiver fixture checks donor and pending receiver preservation after a mismatched generic acceptance, followed by dedicated acceptance; the reciprocal generic-slot rejection remains covered. The separate wake fixture already uses dedicated acceptance. Registered rustfmt parsed the edits and reported existing formatting differences; tests were not run.


### Disconnected open reconciliation custody

The Original open receiver now holds an opaque identity minted at the real request admission, bound to the registry allocation and instance epoch. The retained host validates that scope before issuing a dedicated abandon request. The session captures the identity on initial-open disconnect, retires the prior receiver, and repeats reconciliation through Pending, a broker failure, or a disconnected abandon reply. Only an exact `Reconciled` receipt retires the proof; a different open identifier is rejected. A source-level test covers exact and foreign receipts, a foreign registry, and a revoked scope.

A material unresolved teardown boundary remains: `RequestRegistry::begin_cancel_instance` revokes the Original epoch before `cancel_instance_step` drops senders. Thus the demonstrated disconnect path cannot issue a new abandon and remains fail-closed. Completion requires an exact broker cleanup receipt before scope revocation, or a separately authorized teardown reconciliation lane; sender loss alone is not evidence. The test and transport path were not executed. Registered rustfmt parsed edited Rust but its check reports existing formatting differences.


### Cleanup-only epoch and close ordering

Instance close moves the exact Original epoch to a separate closing slot. Regular retained issuance is refused; only abandon with an opaque open identity from that registry epoch may be issued. The epoch is sealed before the request sweep and remains reserved until sweeping ends, preventing replacement of the same instance while teardown is incomplete. Reactor close waits for the captured app lease to report retirement before the request sweep. Dedicated Original completions can resolve against the exact active closing key, while generic completions remain live-only. The session captures its issued open identity before processing its first response and uses that identity to reconcile both known and unknown owners on close.

Source tests exercise scoped cleanup against ordinary issuance, foreign scope and post-sweep refusal; a reactor fixture checks that the request cursor cannot advance before the app retirement witness. Registered rustfmt parsed edited Rust, with existing formatting differences. Cargo, live actor close, and broker/transport integration were not executed and remain necessary.


### Native lifecycle retention groundwork

The native kernel pool now reserves a bounded per-instance lifecycle record for the exact `InstanceOpen` request and records the guest Captured, Accepted and Retired receipts at the turn-result boundary using the shared lifecycle matchers. A fixture checks mismatched and out-of-order receipts. The existing physical destroy path releases this record as it finishes; it is not yet gated by an acknowledged Retired receipt.

The requested `KernelClient::retire_app_step` and external close-effect handoff remain unimplemented. A correct step must retain the actual continuation events from `run_turn_once`, return the full `ExchangeOutcome` to the shell, scope each returned Original request and avoid treating outer transport success as an ACK. Native destroy still removes the instance route and deactivates the actor first, so this is not an end-to-end close solution. Registered rustfmt parsed edited Rust, but its check reports existing formatting differences; tests and Cargo compilation were not run.
