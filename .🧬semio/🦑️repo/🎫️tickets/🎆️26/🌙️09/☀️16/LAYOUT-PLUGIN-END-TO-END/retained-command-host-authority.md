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

At that point the retirement step and external close-effect handoff remained unimplemented; subsequent progress is recorded below. A correct step must retain the actual continuation events from `run_turn_once`, return the full `ExchangeOutcome` to the shell, scope each returned Original request and avoid treating outer transport success as an ACK. Native destroy still removes the instance route and deactivates the actor first, so this is not an end-to-end close solution. Registered rustfmt parsed edited Rust, but its check reports existing formatting differences; tests and Cargo compilation were not run.


### Native retirement submission progress

The kernel pool now has a one-turn retirement request and outcome carrying the full exchange output. It captures the actual lifecycle receipts, retains continuation events, tracks the Original requests emitted during retirement and accepts completions only for outstanding requests. Terminal proof requires the matching Retired receipt, its acknowledgement and a later idle turn without another receipt. Repeated Retired receipts during staged release do not produce repeated acknowledgements.

The synchronous `KernelClient::begin_retire_app_step` reserves a bounded submission owner before transferring the optional completion body. Registry contention, capacity exhaustion or an existing submission returns the unmodified donor. An abandoned submission remains owned and can be reacquired by instance with no new completion. The response slot retains output if the handle is dropped. Existing physical destroy remains unchanged and is not authorized by this groundwork; the Shell still needs to drive each output and exact completion through the protocol.

Registered rustfmt parsed the edited kernel core, client and retirement step, but check mode returned formatting differences. No Rust type check, queue cancellation fixture, live actor close or Shell integration was run. The retirement handler retains an inflight clone and holds exceptional output on admission failure; funding and recovery for those paths still require audit before integration.

A focused source fixture now checks retention of a delivered response across a dropped retirement handle and its eventual release after reacquisition. It has not been compiled or run and does not cover pre-admission refusal or live queue cancellation.


### Ordinary Original receiver cancellation

During an authenticated Original retirement turn, a pending Open/Poll/Read receiver can now be detached only from its issued request and registry epoch, exact shared reply cell and matching still-live wake. Its sender is disconnected while the matching wake owner remains held; accumulated prologue bytes transfer to controlled retirement. The existing outbound queue is untouched, preserving the original Open before a subsequently issued Abandon. Abandon receivers cannot use this cancellation lane; remote cleanup still requires the exact broker Reconciled receipt.

A source fixture covers a foreign wake refusal, partial retirement, late completion rejection, refusal to cancel Abandon, and queued Open-before-Abandon ordering. Registered rustfmt parsed the edited guest modules with formatting differences. The fixture and Rust compilation were not run; end-to-end close still depends on the broker and transport supplying the terminal receipt. The host primitive accepts an erased Waker, while the actual session passes its retained ToolRun port; the callback and accounting boundary warrants compile and runtime audit.


### Native retirement output custody

Retirement now returns either an admitted turn or a separately typed refused output through the same retained response slot. Refusal latches the lifecycle against further guest execution; the output stays owned by the exact handle and its effects are not authorized for host dispatch. Original request reservations are first checked against a bounded copy, so zero, duplicate and capacity refusal leave the original outstanding set unchanged. Dropped handles retain the typed refused output for reacquisition. The turn borrows its original input event and retains it by move if the turn faults, avoiding an extra body clone. Physical destroy remains unchanged.

Source fixtures cover atomic request reservation and reacquisition of a refused output. Registered rustfmt parsed the edited files but reported formatting differences. No Rust type check, fixture execution, actor run or Shell handoff was performed. The ownership and retirement of a caller-claimed refused output remains the future host caller’s responsibility and must be audited before wiring.


### Next native caller and signed-browser milestones

The immediate native document-role caller is Shell `📥️staging/🔀️actions/📨️command-dispatch/📨️dispatch-app-switch/🦀️.rs::run_session_app_switch`: it creates a successor, seals documents, then calls `program.destroy_app(previous.instance_id)` before replacing `docs.session`. Native `ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs::destroy_app` immediately forgets the ephemeral snapshot and document-pack authority and calls `KernelClient::destroy_app`. Pool `🏊️kernel-pool/🧩️app-lifecycle-and-realm-close/🦀️.rs::destroy_app_step` removes the instance route and deactivates the actor before later unregister and cleanup steps. `begin_retire_app_step` currently has no caller. Separately, Shell hot reload calls physical destroy and extension unregistration uses `begin_retire_extension_instance` → `begin_destroy_app`. OS host realm close is a separate progress route, not proof that each guest reached Retired.

The smallest first native integration is a Shell-owned exact outgoing-session retirement continuation at the role-switch seam, keeping the previous plugin, controller, instance, document binding, broker and ProgramBridge alive while it repeatedly submits the bounded typed step. ProgramBridge must expose the retained submission handle; Shell must handle each admitted Original abandon/ACK effect against the retained binding and return only its exact encoded completion, then wait for the matched Retired receipt and final idle. Refused output is quarantined and retired, never dispatched. Only after proof can physical destroy run and forget the associated authorities. Current `run_original_completion` in `📥️staging/🔀️actions/🎬️shell-actions/🔄️backbone-and-check-in/🦀️.rs` requires the current `docs.session` and active binding, so a replaced session rejects the old completion; a distinct retained closing scope or delaying publication is necessary. A global physical destroy gate also needs coverage for hot reload, extension removal and cascading actors.

The signed browser route is Store worker `🏪️store/👷️worker/🧷️actor-reservation/♻️guest-retirement/🟦️.ts::retireGuest`, not the native ProgramBridge. It retains child, lifetime, document binding identity and generation, routes `document-original-abandon` through `📖️original-read/🟦️.ts`, sends dedicated completions, requires matched Accepted/Retired, and continues empty turns until idle after the Retired ACK. Its collector rejects ordinary Original effects during retirement and catches failures as unconfirmed; its close path first awaits `documentBinding.port.retire()`. The guest ordinary-receiver cancellation must be built into the signed guest, and tests must establish that an already queued Open reaches the broker before Abandon or that an equivalent ordered absence proof applies. Verify that port retirement does not remove authority needed by cleanup. The browser broker has separate active/retired/settled owner states and a monotonic request frontier; its `openReq > previous` absence branch requires this ordered-delivery proof.

Scope estimate, not a calendar commitment: (1) one bounded ProgramBridge/Shell transport slice plus guest/broker fixture; (2) one exact proof gate at physical destroy and audit of hot reload/extensions/cascades; (3) one signed-browser lifecycle and queued-open fixture with built guest; (4) actual signed Layout open/export/cancel and physical-close verification. These depend on successful type checks and repair of the missing dependency/build admission. Signed artifacts, live actor execution, and end-to-end close have not been verified.


### Native ProgramBridge retirement crossing

Native ProgramBridge now exposes an owned retirement-step future backed by the existing bounded KernelClient submission. It carries the originating plugin ID and instance ID with the admitted or refused result. A pre-admission refusal returns the original completion donor; dropping a pending future leaves the kernel submission and response retained for exact-instance reacquisition. The bridge does not forget snapshot or document-pack authorities when beginning retirement.

This is a transport boundary only: Shell role switch, hot reload and extension removal do not yet call it. Shell still needs a bounded closing-session owner, a retained exact document binding, paid ownership and handling of admitted/refused outputs, external broker completion and explicit terminal proof before invoking physical destroy. Registered rustfmt parsed the edited bridge files but check mode reported formatting differences. The bridge was not type-checked or exercised, and no teardown ordering was changed.


### Shell broker receipt boundary

The closing Original broker now borrows its offered effect, leaving unsupported work with the caller. A single-slot ShellOriginalRetirementExchange captures the exact ShellSyncOwner and retains the returned receipt until transferred; it refuses another offer while that receipt is present. The existing native Shell Abandon funnel uses this boundary. The source fixture covers occupied-slot refusal, retained unsupported input and foreign binding. Physical destroy and role-switch ordering have not been changed.

A real role-switch mount still needs a Shell-lifetime closing-session owner for the ProgramBridge future, captured binding, entire turn outcome and exact completion donor, plus its own cancellation and terminal retirement. The current active-session completion funnel cannot substitute for that owner. Registered rustfmt parsed the edited Shell files but reported formatting differences; no type check, fixture execution or live broker test ran.


### Shell closing-session scaffold

SyncState now has one native closing-session slot initialized empty by Shell. Reservation checks the current ShellSyncOwner and program identity. Its one-turn driver keeps the ProgramBridge future inside the slot across an interrupted await and restores a completion donor if kernel submission refuses admission. The complete result stays in the slot; only admitted effects can be routed one at a time through the captured broker exchange, with a matching response staged as the next donor after broker request reservation. A turn is cleared only once its output and broker response are empty, and terminal state is latched only from the typed kernel Retired result. Refused/faulted output remains owned. A drop guard rejects abandonment of an active crossing or unretired started session.

This is unmounted groundwork: role switch and physical destroy still do not call it. Full result custody, staged-response failure and cancellation, existing queued completions, worker wake, owner shutdown, typed refusal retirement and exact terminal proof require integration tests and compile audit before mounting. In particular, ProgramBridge cloning and receipt-encoding allocation are not shown to be funded here. Registered rustfmt parsed the edited sources and check mode reported formatting differences; neither Rust type checking nor tests ran.


### Role selection and bounded continuation progress

The closing reservation now retains the chosen successor app ID with the exact outgoing binding. Before a guest turn starts, an unoccupied or empty unstarted reservation for the same binding may be replaced; an active crossing or owned donor prevents replacement. The bounded advance method performs only one crossing, broker effect, response staging or result transition per call. It refuses an output containing unsupported effects or multiple Abandons before invoking the broker, because this continuation has only one completion-donor slot. A source fixture covers this batch admission rule.

The existing native role-switch entry was left unchanged: mounting the new path before its frame scheduling, queued-old-completion fencing, successor custody and terminal publication are implemented would interrupt a functioning switch or strand the closing guest. The current physical destroy therefore remains ungated and must not be described as fixed. No guest close was armed by this work. Registered rustfmt parsed the scaffold with formatting differences; the fixture and type check were not run.


### Frame continuation and successor custody

The closing slot now retains the successor creation future before polling it and owns the returned successor instance until exact old-guest terminal proof permits transfer. A matching queued outgoing completion fences the first close; a late matching completion after close begins produces a retained fault rather than passing it through the active-session completion path. The native frame settle drain now advances one closing transition when an explicitly started closing owner exists, holding ordinary deferred work while that owner is active. A fault or terminal result stops that frame lane without discarding the owner. The synchronous settle chain and frame refresh paths avoid their normal refresh during the close branch.

This frame branch is not armed by the role-switch entry, and physical destroy remains unchanged. Direct pointer/input paths and already detached refreshes still need an admission fence; terminal publication, cancellation/retirement of a retained successor, scheduling while waiting for Store, and end-to-end close tests are also missing. The live switch therefore retains its previous behavior. Registered rustfmt parsed the edited sources with formatting differences; no type check, fixture or live execution ran.


### Terminal publication and direct input fences

The native action dispatcher refuses new direct actions after a closing crossing starts, and direct/owed refresh paths preserve the owed scope while the closing owner is active. The successor backbone-bind future is retained in the closing slot with a generation minted by SyncState; its effects or fault remain owned across cancellation. The unmounted publication method requires the exact Retired proof and successful successor binding with no outstanding bind effects, rechecks the old document and session identity, and updates the channel instance/generation and session together before requesting old physical destroy. Nonempty bind effects remain quarantined, not dropped.

These methods are not connected to the existing role-switch entry. A complete admission fence must still cover already detached refreshes, the currently executing deferred-action batch, queued old completions, and all non-action direct input paths. Bind-effect routing, cancellation and retirement of the successor, and successful live frame/terminal publication tests remain required. Registered rustfmt parsed edited sources but check mode reported formatting differences; no type check or integration test ran. Allocation funding and the empty binding-effects vector’s retirement need audit.


The retained frame continuation now begins the successor backbone bind after the old terminal receipt and can retire one canonical acknowledgement targeted to the same backbone. Mutation and other effects are held for a future donor-preserving publication route; the frame stops on that refusal. The unmounted publication method requires the bound successor and empty remaining effect list, then updates channel instance/generation together with the session before scheduling old destruction. The live switch is still unchanged. No type check, fixture or live test was run.

The current successor ACK validator uses the existing owned backbone decoder, which may allocate and retire an Ack vector; its allocation/work accounting has not been established for this retained path. A bounded borrowed validator or explicit funded decode/retirement is required before activation.


### Successor ACK validation boundary

The closing frame no longer invokes the allocating owned backbone decoder. Any nonempty successor bind effect stays in the closing owner and stops the frame until a funded canonical validator exists. This deliberately does not accept a guessed prefix or classify a merely well-formed record as an ACK.

The source is an ordinal operation: the format byte and varint tag precede a containerless record with an inline symbol table, field IDs, list values and string references. The existing `variants_binary::decode_op` exactness check decodes an owned record and re-encodes it. `🗣️dsl/🫴️receiving/🦀️.rs::OriginalOperationReceiving` can retain decoding and retirement under an original funded turn, while `🎟️native-caller/🦀️.rs::NativeFrameCaller` requires the initiating operation, generation, clock and real policy. The Shell closing slot currently owns none of that initiating authority. A correct continuation must capture that authority from the actual initiating frame or provide a schema-owned incremental borrowed canonical validator with equivalent bounds and independent parity fixtures; it cannot safely fabricate a grant in the frame poll.

The live role switch remains unchanged and this ACK path is not yet complete. No type check, fixture or runtime test ran.

The existing pack `🔎️scalar-witness/🦀️.rs` incrementally compares a known typed scalar record, but does not parse an unknown list of ACK strings. `BackboneMessage` currently derives `DslEnum` only; its paged mutation fields do not have an established owned receiving implementation. The generic retained operation receiver is therefore not a direct drop-in for this variant.


### Borrowed text-list first boundary

Added `🎒️pack/🌱️value/🔎️text-list-witness/🦀️.rs`, mounted beside the scalar witness. It immutably borrows one exact source range and performs at most one byte of list/text work per charged step. It checks the schema-owned list and string tags, minimal varints, symbol-index range, configured item/text limits, incremental UTF-8 and exact end. Its completion is explicitly only local: the enclosing owner must still validate the schema, symbol table, and cross-item interning before treating a whole ACK as canonical.

The neutral `fixture.json` and `tests.rs` compare list slices from the real pack encoder/decoder and cover zero work, truncation, nonminimal varints, invalid symbols, short inline strings, trailing data and invalid UTF-8. These fixture tests were not run. Registered rustfmt parsed source and test with formatting differences. A registered standalone rustc metadata compile of the actual cursor source succeeded using a ticket-local wrapper that quotes the three constants from the live schema; it did not compile or link the full schema/pack crates, and does not establish parity or runtime behavior. The full ACK receiver and Shell integration remain unimplemented.


### Pack witness Cargo verification

The actual `semio-framework-pack-record` library test lane ran in native Cargo lane `p979ff`. The neutral reference parity test and malformed-input test both passed. The first compilation exposed five pre-existing obsolete test calls in `📖️record-decode/🦀️.rs` and `🚪️document-codec/🦀️.rs`; these now use one test-only shared helper, `🧪️tests/♻️retirement-helper.rs`, with the current Original Work receipt and effect-producer protocol. Their exact two sibling tests both passed. One witness-test pattern compile error was corrected. The full ACK receiver, global symbol/interning proof, original funded integration and live Shell route remain unimplemented.


### Borrowed canonical symbol-table boundary

Added `🎒️pack/🌱️value/🔎️text-list-witness/symbols.rs`, re-exported from the existing witness module. Its immutable source and exact-range cursor validates minimal count and length varints, caller-supplied count and byte limits, incremental UTF-8, strict bytewise ordering and uniqueness, and the end of the supplied table. A step reads at most one byte or makes one bounded transition; bytewise comparisons report work even when no input is consumed. The caller must actually fund each reported step. The cursor does not prove that the table contains exactly the symbols required by the enclosing record, that inline strings satisfy cross-record interning, or that a record is an ACK.

`symbol-fixture.json` supplies independent neutral expected byte cases, including ordering, duplicate, malformed and limit failures. The adjacent test also checks tables emitted by the actual Pack encoder and accepted by the Pack decoder, with zero-work and one-work progression. The focused real Cargo test passed in run `20261213T214521296Z-49514-yia6ow` in lane `p979ff`. The prior list reference and malformed tests passed in runs `20261213T214125695Z-47691-oafzec` and `20261213T214200698Z-47930-ieuc9c`, respectively; the latter also passed the two repaired sibling tests. No third-party Pack encoder was available for independent encoder parity. Full schema binding, symbol-use/interning proof, actual funded integration, and the live Shell ACK route remain outstanding.


### Schema-bound Backbone ACK preflight

Added `🏪️store/🔗️backbone/ack-preflight.rs` and mounted its module in the Backbone owner. Its operation format comes from `semio_os_dsl::variants_binary::OP_BINARY_FORMAT`; its ACK ordinal and field metadata come from the actual derived `BorrowedDslVariants::projected_borrowed_variant_identity` on an empty typed ACK. It checks the generated field is one required text list, incrementally checks the operation prefix and minimal varints, delegates the symbol-table prefix and exact list range to the Pack witnesses, and rejects other operation ordinals, field count/identity changes, malformed/trailing data and transport oversize. Its no-allocation cursor reports one bounded progress step; the future caller must provide actual work funding. The local preflight is **not** a whole-message canonical ACK proof: symbol usage and complete cross-item interning are still unchecked, no values are materialized or acknowledged, and no live frame route calls it.

The symbol witness now supports an explicitly prefix-bounded mode and exposes its parsed count, while its original exact mode still rejects trailing data. The Pack facade re-exports the witness. The new neutral prefix test covers the boundary distinction; the Backbone test uses the real `BackboneMessage::encode_op` writer and checks wrong operation, format, fields, truncation and trailing bytes.

Verification remains blocked: the focused Backbone `test-rust --no-merge` began global `assets-build` due to changed producer digests and was interrupted under the no-heavy-build constraint. The focused Pack prefix test was refused before Cargo launch because the installed repo binary reports capacity-ledger row format 9 newer than it supports (`stale-binary-contract`). Registered rustfmt parsed the changed cursor and Backbone preflight (run `20261213T215018132Z-52284-lvp2ia`), returning formatting differences. Neither new test has passed and neither source change has yet been type-checked through the real crates.


### Pack retry and generated-identity test

The Pack prefix test passed through the registered Rust route in run `20261213T215239295Z-53768-xkekm3` (lane `p979ff`). A second focused test derives a representative enum with the real `DslEnum` macro, checks its borrowed variant ordinal and text-list field against the ordinary generated schema, encodes and decodes that record with the actual Pack owner, and runs both borrowed witnesses over the resulting wire. It passed in run `20261213T215451454Z-54989-spzwbf`. The Pack test manifest gained only a test dependency on the existing derive crate; the normal repo test route refreshed the framework Cargo.lock.

The actual Backbone selector still started global `assets-build` on changed producer digests and was interrupted. The representative test does not compile or execute `ack-preflight.rs` against the real Backbone type, nor establish full canonical interning or actual funded execution. Those remain open.


### Borrowed text and symbol item boundaries

The Pack list witness now exposes `advance_item`, which returns each validated symbol index or exact inline UTF-8 byte range with the completing bounded step. The symbol-table witness likewise exposes each validated ordered symbol index and exact source range only once that item's ordering proof completes. Both operate on the original immutable source without allocating; the caller must fund each step. Existing ordinary progression remains available. These item views let a future proof compare actual symbol usage and inline values, but do not perform that proof or grant ACK authority.

The actual Pack writer fixture covers a short symbol, a unique long inline value and a repeated long symbol. The neutral symbol fixture covers ordered empty, ASCII and multibyte ranges. Both tests passed in real Cargo run `20261213T215851636Z-57650-os9hqe`. The item test and existing list parity test also passed in run `20261213T215736166Z-56835-yfgwv5`. No Shell route was mounted.


### Bounded text-list interning proof and ACK phase

Added `🎒️pack/🌱️value/🔎️text-list-witness/interning.rs`. It replays the validated table and list in bounded nested scans: each short symbol needs at least one reference, each long symbol at least two, no inline long value may equal a symbol, and no two inline long values may match. Byte comparisons read one side per step, make no allocation, and operate on the original immutable exact ranges. This is the complete interning law for a record whose only value is that text list; it is not a general record interning proof. Its worst-case total work is quadratic or greater in the bounded number and lengths of values, but every advance is separately bounded and the caller must reserve the work.

The language-neutral cases exercise unused symbols, a unique long symbol, repeated long symbols, duplicate long inlines, inline/symbol equality and short values, denying work before every resumed step. The actual Pack writer parity covers empty, short, distinct long inline and repeated long symbol values. Both focused tests passed in run `20261213T220227705Z-59519-qk4ia9`; the earlier neutral law also passed in `20261213T220152897Z-59182-o0nfff`.

The schema-bound `🏪️store/🔗️backbone/ack-preflight.rs` now enters this proof after parsing the exact record and cannot report completion before it succeeds. Its fixtures include mutations of real writer output for duplicate inline and unused symbol, plus repeated and distinct long writer values. The actual Backbone test retry progressed beyond assets but its generated `mutation-schema-document-index` producer failed before Cargo because package `ajv` is missing. Therefore the Backbone changes and those fixtures have not been type-checked or run through that owner; rustfmt parsed them in run `20261213T220413233Z-60292-9bwqsr` with formatting differences. The cursor has no actual funded caller, no ACK disposition, and no Shell integration.


### Actual Backbone verification

After generated-source bootstrap was restored, the registered `test-rust --no-merge` route compiled the actual `semio-os-store-backbone` library and both exact ACK preflight tests passed in run `20261213T220818378Z-62812-tt41py`, shared lane `p8c6ab`. The real writer tests cover schema identity and field selection, empty/short/unique-long/repeated-long values, wrong format and operation, wrong fields, all truncation positions, trailing data, duplicate inline long text, unused symbols, and denial before every resumed step. This supersedes the earlier Backbone compile/test blocker. The preflight remains a bounded cursor without an actual paid caller, ACK disposition, or Shell integration.


### Original Work adapter and native switch admission

`🔗️backbone/ack-preflight.rs` now exposes `FundedAckPreflight`. Its admission consumes one unit recorded on the supplied genuine `RetainedAllocationEffect`, binds the original Work issuer, scope and Source identity, and retains the exact immutable input borrow. Each progress call rejects a mismatched effect before any work, returns without state change if the supplied effect has no unit, and records one unit before running one bounded cursor step. The caller still owns the effect's actual issuance and settlement, the source bytes and their relationship to the switch. The actual Backbone fixture uses an `AuthoringWallet` with real Original Work receipts, checks zero-work admission and progression, one-unit debit, exact issuer mismatch with no debit, and completion after repeated short grants. It passed in run `20261213T221810893Z-71222-405882` (the preceding version passed `20261213T221522600Z-69102-k7ts6p`).

The native role request enters through `🖐️pointer/⌨️keyboard-and-palette/🔎️pump-activation/🦀️.rs` (`ShellShortcut::SurfaceRole`) or `🖐️pointer/🖱️pointer-input/🎯️shell-hit/🦀️.rs` (navbar role). Both directly await `switch_to_session_role` in `🔀️actions/📨️command-dispatch/📨️dispatch-app-switch/🦀️.rs`, which resolves the target and invokes `run_session_app_switch`; no initiating typed job, Source identity or Work loan is carried there. `reserve_native_closing_session` has no production callsites. Its existing frame driver is `drain_deferred_actions`, which has no operation `StepContext`; the paid `render_chrome_step(cx)` belongs to frame rendering and does not establish a role-switch source. Thus there is no honest effect to pass into the adapter in that route. A future real role-switch admission must own the request and its Original Work across the closing continuation and exact retained bind effect; using the unrelated frame budget or a new self-funded wallet would not prove the initiating authority. No Shell source was changed, and the existing bind-effect custody remains fail-closed.


### Retained command compile-wave reconciliation

The direct original-emission initializer in `🔌️plugin/🧵️retained-command/🔄️full-operation/📥️emission/🦀️.rs` and direct inline-publication initializer in `🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs` now initialize the wake owner and its retirement cursor as empty. Neither path starts a read worker. The actual typed producer mount already transfers its admitted wake. Nine no-producer initializers across five existing plugin test files were adjusted to match. The retained-command owner check passed in run `20261213T222611854Z-75161-x42t1j`; the Layout wave subsequently compiled past both production initializers.

The next compile failure in `🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs` was a separate pending-hover signature change: the existing owner now requires actual request args and metadata to identify the hover stream. Both callers now pass those values before replacing or retiring same-scope work. The next full Layout wave is pending. The focused owner check's repository storage gate automatically reported reclaiming one stale idle unit-hash lane (116.3 MiB); no explicit cache cleanup was requested.


### Native initiating event source boundary

The existing genuine native issuer is `📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎟️native-caller/🦀️.rs::NativeFrameEventIssuer`, constructed from the launcher declaration by `⌨️native-entrypoint/🎟️launch/🦀️.rs`. Winit calls `observe_event` before queuing normalized input, and later enters `dispatch_step(|cx| host.redraw_on_original_caller(cx))`. The issuer deliberately reuses a live source for continuation notifications, and closes it only after its original loans return. The existing native-caller Rust test demonstrates an `OriginalCallerSourceLoan` admitted through `cx.original_source_parent()`, validated in later turns, and paid retirement.

The input queue contains normalized `DispatchEvent` without that loan or a per-input binding; role shortcut and pointer dispatch eventually reach async Shell methods without `StepContext`. The native event quiescence chain inspects event queues, frame work and runtime mailbox, but does not yet attest that a role-specific closing owner retains the same input Source. Therefore neither the next redraw's frame context nor a newly created wallet can prove role-request authority. A real implementation needs a paid handoff from the actual event/input checkout to an owned role request, continuation census/retirement of that exact loan, and propagation through the runtime mailbox to Shell before mounting the funded ACK adapter. No source was changed at this unproven boundary.

The subsequent Layout wave reported by the owner compiled past the retained command initializers and reserved-route signature fixes and reached the Layout engine/Drawing crates.


### Native event issuer foreign-loan law

The existing native issuer law already covers source retention, no replacement while borrowed and paid return. Added a focused second law in `🎟️native-caller/🧪️tests/🦀️.rs` with expected outcomes in the existing language-neutral native-caller fixture. Two actual event issuers coexist; a loan issued by one prevents its finish, refuses validation under the other issuer, and becomes terminal only through its own paid cleanup. This is an authoritative contract test, not a role-input handoff or a production mount. The registered rustfmt parser accepted the test before the fixture assertions were added (run `20261213T223836348Z-85657-rz110h`, formatting differences). The exact pending real test selector is `semio_renderer_wgpu_host_plumbing::original_native_frame_caller::native_event_loan_rejects_another_live_issuer_and_blocks_its_own_finish`; it was not run while the concurrent native build and storage gate were active.


### Fidelity snapshot supplier custody

The actual fidelity run `20261213T223709416Z-83971-dhui92` reached the SVG/PNG/GIF export tests and four failed during paid job close because their direct `LayoutExportJob::from_admitted` calls moved the only snapshot Arc and supplied no mounted close lease. Production media admission instead transfers `ArtifactSnapshotCloseLease` and keeps its paired original retention; the existing standalone headless harness keeps the exact request snapshot owner alive through job retirement. The four direct fidelity paths now likewise retain their actual request snapshot Arc until the job reaches terminal close, then release that owner. The production strong-owner/lease guard remains intact. These changes are in `📤️export/🧪️tests/🎨️fidelity/🦀️.rs`; the GIF test uses a shared GIF/JPEG helper. The common native rerun is pending, so these failures are not yet claimed fixed by execution.


### Checked-out discrete input source boundary

The existing native input path already admits `RuntimeDispatchSource` from the actual original caller before draining a page, then retains that loan in `RuntimeDispatchCursor` through the real runtime mailbox and asynchronous checked-out dispatch. The cursor previously discarded each discrete event's input generation at checkout. It now moves the event and its generation together through a paid `checkout_next(cx)`, keeps the event private beside the same Source loan, and exposes a borrowed Source-validated proof only for the current discrete event. A coalesced pointer move has no discrete proof. Paid close retains the proof on denial and clears it with the event. The real `start_dispatch` uses that checkout and returns its reserved future/interaction on refusal; the asynchronous owner borrows the same event through its accessor. The unpriced event-taking entry was removed.

A neutral fixture `🧪️tests/🧫️fixtures/🧊️wgpu/dispatch-source.json` and Rust law cover zero-grant refusal, input ordering around a coalesced pointer, distinct discrete generations and foreign-Source refusal. The exact selector is `semio_renderer_wgpu_runtime_mailbox_tests::async_boundary_tests::checked_out_discrete_keeps_exact_source_and_generation_across_coalesced_move`; it and the existing ordering/retained-event tests remain unrun pending the coordinated renderer Cargo gate. Registered rustfmt parsed the initial production edits in run `20261213T225637656Z-98009-lfgsge` with formatting differences; later paid-checkout and fixture changes are not type-checked.

The actual role decision still occurs asynchronously inside key/pointer handling, which currently returns only unit/bool and directly invokes the existing switch. An owned role-intent return and a genuine child Source-loan handoff are still required before the new checked-out proof can authorize a role operation. No new role publication path was mounted; the existing behavior was not deliberately disabled.


### Role intent return design

The exact role decision currently occurs inside async Shell input routing: keyboard shortcuts go through `handle_key` → `handle_keyboard_async` → `apply_async_shell_shortcut`; pointer hits go through `handle_pointer_button` → `handle_shell_hit`. Focused keyboard Enter/Space can also reach the hit through `handle_accessibility_event`; explicit accessibility events use that same route. These paths currently return unit/bool and call the old switch directly. A separate target-resolution object immediately consumed by that old switch would not retain input Source and is not sufficient.

A safe next implementation should return a typed role decision from the existing handlers, preserving all non-role and accessibility outcomes, to `dispatch_normalized_event`. `RuntimeDispatchReturn::run` already owns both the exact checked-out interaction and Source-bearing cursor, and its Drop returns both to `RuntimeApply::ResumeDispatch`. It must attach the returned decision to that exact discrete cursor synchronously in the same poll that observes the completed handler, before any subsequent await; cancellation before that point must preserve the prior cursor and not publish a role. In `ResumeDispatch::apply_step`, while interaction and cursor are both still owned and before `start_dispatch` retires the in-flight event, validate the checked-out discrete proof against the actual incoming context, bind the decision to the exact selected app/document/instance and generation, and admit a child `OriginalCallerSourceLoan` from that parent under the paid context. Denial must retain the decision, event, cursor and interaction unchanged; cancellation must return any partially admitted child with its original receipt before the event/page loan closes. Only a successful transfer into the role closing owner may permit the new retirement/publication route. Current `close_returned_interaction_step` and `RuntimeDispatchReturn::Drop` must include that intent/loan in their cancellation custody. This design is not implemented and must not use a redraw-created replacement identity.


### Renderer cursor gate

The coordinated real renderer test run `20261213T230247123Z-2259-rnuvcn` reached the Rust graph but failed before the cursor crate on `🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📍️slot.rs:46`: `OwnedPagedCanonical` has no `closing` field (E0609). This is an upstream peer compile wave, not a cursor test result. The source-owned cursor changes and neutral fixture are not yet type-checked; the role-intent return changes remain held until that gate is green.


### Coordinated cursor retry

After the WebP E0609 was corrected by its owner, the combined Pixels/renderer Rust retry `20261213T230642992Z-6747-dnl1k8` was admitted and is compiling. The checked-out cursor sources are held unchanged while that run is live. The neutral fixture's `include_str!` path resolves to the actual fixture. No cursor test result has yet been reported.

The first Cargo attempt in `20261213T230642992Z-6747-dnl1k8` stopped at `rustc_hash` host compilation because compiler admission timed out after 120 seconds (exit 75), with no renderer diagnostic. The outer session automatically opened child retry `20261213T231740158Z`; the renderer result remains pending. No parallel Cargo run was started.
