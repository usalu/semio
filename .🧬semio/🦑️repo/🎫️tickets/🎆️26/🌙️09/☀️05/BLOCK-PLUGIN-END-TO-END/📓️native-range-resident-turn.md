# Native range resident turn

The unactivated pool-private `range-turn-resident.rs` owns the original `ExchangeOutcome`, `OriginalSourceBinding`, genuine `OriginalCallerSourceLoan` and a stable optional `RangeEscrow` destination. It follows the existing original task ingress ordering: validate binding, admit the actual source loan, run the escrow move through `with_original_source_effect`, install the candidate into the resident slot before posting the retained-work receipt, and expose it only after receipt success. A denied grant or foreign Source leaves the donor resident; a receipt failure keeps any already-born candidate for cleanup.

Cleanup is explicit and ordered: retire the candidate against the same Source dispatch; return the original remainder to an empty caller-owned slot in a paid step; only then close the actual Source loan. An occupied return slot refuses without releasing the donor or loan. The prior `RangeEscrow::admit` now writes directly into a stable output slot and reports no new retained allocation for the URL moved from the existing donor. The native caller must still account for and prove the transferred donor's existing physical custody; no claim is made that an arbitrary `ExchangeOutcome` supplied to the private constructor is authenticated. The actual `ShardOutcome` admission boundary, cross-turn request ledger, publication handoff, mounted operation/window and Shell actor/document proof are not connected. Existing CurrentByteRange refusal stays active.

`range-turn-resident-tests.rs` uses the real `OriginalJobFixtureCaller` source and retained dispatch to exercise a foreign Source, item/copy/depth denial, stable candidate, occupied return destination, source-loan close and pre-admission cancellation. The language-neutral phase law is `range-resident-law.json`; independent AJV checked its four states in `20270101T074126642Z-38478-sufpg1`. This validates only the law, not native execution or physical heap receipts. The prior range bounds law remains in `📓️native-range-escrow.md`.

No Rust build or test ran: the current capacity sample reports the enforced memory guard critical, with existing managed work waiting. The native tests and compilation, same-turn receipt-failure recovery, cross-turn duplicate prevention, actual source-to-outcome binding and full Shell custody remain unverified. No range service or root lookup was enabled.

## Foreign turn settlement

The pool now decodes and applies a granted foreign turn for its mounted instance, admits its reserved jobs, and queues lifecycle and result acknowledgements and continuations through background settlement. The existing background publication barrier routes outputs to that instance. A neutral FIFO/owner fixture and a focused Rust test were added; AJV and an independent FIFO oracle validated the fixture. The Rust test and syntax check have not run because the managed tool runner waits for host capacity.

This does not attach an original Source: `ShardOutcome::Turn` contains a pack-coded ordinary `TurnResult`; `decode_actor_turn_result` allocates its effects with `serde_json::from_slice`, and no genuine `StepContext` or Source witness accompanies that value. A correct range lane must retain or construct an authenticated original output in the shard executor, carry the operation and generation bound to that original owner into a bounded pool slot, and close it under the same Source across handoff and rejection. Existing `OriginalMesh` is a fixed-output precedent, not evidence that range output is attached. Until that is connected and document/window authority is proven, CurrentByteRange still refuses.

## Shard original checkout and fixed range packet

`OriginalShardEvent` has an unmounted range capture that checks out the same `OriginalActorInput` used by the existing mesh path, keeps the returned `TurnResult` resident, and incrementally copies the range fields and at most 87 URL bytes into a 156-byte fixed packet. Each step checks the Effect and URL allocation identity plus scalar fields; it holds the checkout until an explicit close returns its recorded work and never removes the Effect. A conservative quote reserves packet birth, three bounded copies and close before checkout. No shard outcome, receiver, operation or document authorization is enabled. The physical allocator receipt for this new capture and actor-Source lifecycle tests remain unverified.

The neutral `range-source.json` contains an independent Node Buffer reference packet validated by AJV; the Rust test compares all 156 bytes but has not run. Memory admission remained blocked with negative headroom and hard disk pressure.

The guest registry drain marks a current range Published only for the queued, live exact request/instance/epoch and the reactor appends that effect to the turn; the admitted-effect filter passes this variant through. This provides a single guest publication, not authority to serve the document. The existing native mesh sender serializes an original fixed outcome, waits for the matching host receipt, retires the original Effect and only then releases the ordinary turn. An activated range sender must preserve that ordering, match actor, checkout, sequence and actual work, hold rejected owners, and settle the original effect only after a funded accepted handoff. The pool must independently prove live operation, window, document and request ledger before acceptance; current capture is not that proof.

## Shard packet and receipt transport

`ShardOutcome::OriginalRange` (pack tag 9) carries actor, the exact checked-out `RetainedTurnInput`, bounded remaining recipient grant and fuel, deadline, receiving sequence, source spend and a fixed 156-byte request packet. `ShardFrame::RangeReceived` (pack tag 5) returns the actor/input/sequence, recipient spend, work and acceptance. The shard validates the exact checkout, sequence and offered grant before settling the original actor input. An accepted receipt admits controlled retirement of the original Effect in bounded turns; rejection returns the checkout and leaves that Effect in the original result. Packet emission and retirement methods remain unmounted: no native range read is enabled. A reserved local close budget is withheld from the recipient grant for the rejection path.

The neutral `range-handshake.json` describes send, foreign receipt, refusal, acceptance and retirement transitions. AJV validated it and an independent JavaScript transition oracle passed. Authored Rust tests cover the law and pack round trips including truncated outcome bytes, but none ran: the native host reported hard disk pressure and negative memory headroom. The law and source code do not prove physical allocations, scheduler integration, process transport execution or receipt authentication. The renderer pool still must bind the live actor, operation, window and document and implement the cross-turn request ledger and an ordered acceptance receipt before activation. In particular, activating the sender must hold the ordinary result until either accepted Effect retirement or an explicit refusal outcome; no ordinary result may duplicate an accepted range.

## Testkit shard scheduling

An explicit opt-in testkit route invokes range capture at the shard's two original-turn scheduling points. A matching accepted receipt drives controlled source retirement before the ordinary result; a refusal latches this actor event and returns the unchanged Effect to the existing fail-closed route rather than resending it. The receipt handler now verifies an empty actor budget slot before mutating range custody. The route is absent without the testkit feature and disabled by default even when testkit is compiled.

Two integration tests are authored: one drives the real `ShardLoop` with loopback transport, and another drives the real `ShardExecutor` on a worker pool. Both use a scripted mock guest and the independent packet fixture to exercise accepted and refused receipts. Mock guests cannot bind an original clock, so the explicitly enabled testkit route uses zero only for mock instances; non-mock instances still require their source-bound clock. These tests are not proof of the real guest clock, mounted Source authority or document custody.

Two managed scoped `test-rust` attempts were canceled while waiting: both selected stale promoted snapshot `b189944d5f8f` because promotion was in flight; host status also had hard disk pressure and negative memory headroom. No Rust test or native compilation result is claimed. Capacity blocker `g1-m16-1242` records the issue.

## Native pool offer and checkout-bound staging

An opaque runtime offer validates the held original actor checkout against its issued grant and validates the fixed packet bounds, UTF-8 URL and zero padding, returning the unchanged `ShardOutcome` on refusal. An unmounted pool staging constructor also checks the actor-to-instance map and captures the live operation/window witness. The active runtime still refuses all OriginalRange packets; no production range or byte completion is enabled.

The pool now contains a fixed 64-slot registry keyed by activation, instance and request (so another operation cannot reuse the same request ID), with operation and generation retained for liveness. `NativeRangeLease` retains packet and exact background checkout fence together; an empty poll avoids allocating a fence. Dropping a lease or detecting revocation holds the packet as abandoned. The unmounted refusal drain marks progress only after the actual refusal frame is admitted and otherwise returns the packet to its slot. A successful refusal leaves a tombstone until the exact activation-bound operation is no longer live.

This conservative tombstone policy can exhaust all 64 slots within one long operation: blocker `g1-m16-1243`. Safe reclamation during a live stream requires a proven ordered original Source or guest-registry replay witness. Slot admission and its Source-funded physical copy/Arc receipt are not connected, and the parked source is not accepted by the active scheduler. A language-neutral fixture passed AJV and an independent uniqueness oracle; authored Rust slot, liveness and fixed-packet tests remain unrun. A managed pool test was canceled because promotion remained in flight and selected the older `b189944d5f8f` snapshot while machine admission was blocked.

## Exact Source return and replay watermark

The scheduler allows one issued original actor input at a time and advances its epoch on each return. Within an original shard event, one range checkout is held at a time and its receiving sequence advances after the exact receipt and source retirement. The pool ledger now keys bounded per-actor watermarks by instance activation and original actor Source operation/generation, uses the issued Source epoch and shard sequence to reject concurrent or replayed offers, and keeps each refused offer in `AwaitingReturn` after its refusal frame is admitted. Sending a frame alone does not advance the watermark.

After the real `ShardOutcome::Turn`, the pool captures the previously issued Source, lets `complete_actor` validate and settle that exact receipt, and only then marks matching `AwaitingReturn` slots Returned and advances that Source epoch. It refuses to advance if another slot in that exact epoch is not yet awaiting return. An 80-epoch neutral fixture passed AJV and an independent replay/foreign-return simulation; authored Rust tests also cover multiple sequential ranges within one epoch.

Actual returned packet cleanup remains test-only: dropping the fixed offer and its revocable witness still needs a source-funded bounded retirement/physical receipt. Therefore live production slots are not reclaimed by this change, the 64-slot blocker `g1-m16-1243` remains open, the production sender remains disabled, and no completion is claimed. Rust compilation and tests remain unrun under the existing host capacity and stale promotion conditions.

## Host-funded returned-slot retirement

The pool now has an unmounted one-slot retirement seam using the established owner-less `OriginalRetirementPump`. The caller supplies its host grant, fuel, deadline and clock; the effect charges a bounded 64-slot scan and the selected fixed slot before dropping it, then returns the pump's observed work and retained progress. It does not assert that a copied packet is the guest Source.

A returned packet is retired only under the operation-custody mutex while the exact activation still holds the original window and document Arc aliases and owner Weak. That anchor prevents the packet's alias drops from being the final backing allocation releases; a missing anchor retains the packet, while scanning can still find a later anchored slot. An authored real-pump generic slot test covers zero-item and zero-copy denial, paid release, no heap activity and 80 successive Source epochs; a custody test covers revocation with a retained anchor and activation retirement without one. The language-neutral grant fixture passed AJV and an independent grant oracle.

The seam is not mounted into maintenance and does not establish a paid admission or a cancelled-activation Arc retirement path. Its exact physical packet/window behavior and Rust tests have not run. The managed scoped test waited under hard disk pressure and negative memory headroom and was canceled; blocker `g1-m16-1243` remains open until the host grant route, retirement receipt and missing-anchor cleanup are verified and integrated. Production range sender and successful byte completion remain disabled.

## Positive lease readiness after actor Source return

Positive-dispatched range slots and refusal slots now have distinct lifecycle states. A positive slot is not Shell-leasable until the exact scheduler-validated original actor turn return transitions it to PositiveReady; a foreign return leaves it parked. The lease verifies its exact slot ticket and current operation witness in `actor_returned()`. Dropping an accepted lease returns it for funded retirement rather than issuing a contradictory negative receipt. Refusal slots retain their separate refusal/return path.

The sole transition into PositiveAwaitingReturn is test-only. No production code can mark a positive receipt, because the pool still lacks a genuine original actor retained-recipient physical admission and its conserved positive receipt; a host-owned retirement pump is not substituted for that Source. Production sender and successful byte completion remain disabled. The neutral positive state fixture passed AJV and an independent state oracle; an authored Rust test checks parked, foreign, returned and leased states. The scoped managed Rust test was canceled when the tool selected older promoted snapshot `1496266c6713` while promotion was running; no native compilation or Rust test result is claimed.

## Originating issued recipient borrow

An unmounted shard-local `OriginRangeRecipient` now borrows the actual `IssuedShardTurn` envelope recipient while also borrowing the original actor event's still-resident range Effect. Before issuing or reborrowing, it checks the exact actor-issued Source, held guest checkout, receiving sequence and Effect identity. Its readable remaining grant and fuel are capped to the sent range packet's original recipient loan, including the reserved refusal-close budget. It provides no method to invent recipient spending or positive acceptance. The actor batch exposes a read-only outstanding-envelope query so an actual previously issued recipient is reborrowed rather than issued twice.

The authored Rust test drives a real `OriginalActorInput` and `IssuedShardTurn`, checks foreign checkout/sequence refusal before issuance, issues and reborrows the exact recipient, checks the bounded loan, and returns the conserved actor receipt. The neutral `range-recipient.json` identity law passed AJV and an independent identity oracle. The Rust test did not run: the managed runner selected older snapshot `1496266c6713` during in-flight promotion, so it was canceled. No native compile or physical Source receipt is claimed.

This seam is intentionally unmounted. Mounting it requires `receive_original_event` to settle the already-issued envelope rather than issuing it again, and a real original-recipient physical admission to record the actual receiver work once. Cross-process pool receipt authentication, source retirement and actor return remain separate required gates before positive lease activation.

## Final settlement after early recipient borrow

The shard's final original-event settlement now uses an outstanding issued envelope if one already exists, issuing it only when absent. It validates the exact original receipt and lets `IssuedRetainedBatch::settle_envelope` retain the single conservation authority: already recorded recipient progress and work cannot be omitted, and the same envelope cannot settle twice. This removes the prior double-issue failure after `OriginRangeRecipient` borrows the actual batch. The recipient seam remains unmounted and no positive acceptance or synthetic Source spending was added.

The neutral `range-settlement.json` law passed AJV and an independent conservation oracle. Authored Rust tests exercise unissued settlement, early issued recipient work, a missing-progress refusal, exact settlement and duplicate refusal, and the earlier originating range borrow now uses the same settlement path. The managed scoped test was canceled because promotion was in flight and it selected older snapshot `1496266c6713`. Native compilation, Rust tests, physical recipient admission and positive lease activation remain unverified.

## Actual issued-recipient local copy

The originating shard can now create a bounded, Source-bound local destination through the real `IssuedShardTurn` recipient, verify and copy the original range Effect in at-most-64-byte segments, and record actual local birth, copy and close progress in that issued batch. Reborrowing subtracts the batch's active receipt from the original offered loan; a changed Effect that no longer matches the prepared packet refuses rather than producing a mixed copy. A typed local receipt distinguishes completed copies from cleanup and cannot itself authorize pool acceptance.

The explicitly enabled testkit-only shard sender now exercises this path, folds the exact one-use local receipt into the fixed packet's reported Source spending and then follows the existing shard receipt/actor-return flow. No production sender or positive byte admission is enabled. The sender preserves local copy/receipt owners on an error, but source-receipt metadata movement, failure recovery and destination transport still require physical native validation; the local buffer is not the renderer's buffer.

The neutral `range-recipient-copy.json` fixture passed AJV and an independent Node Buffer chunk/work oracle. Authored Rust tests use the real `OriginalActorInput` and issued batch, reborrow the recipient, compare against the independent fixed wire, check local heap observations and settle the actual aggregate receipt. The real-shard test was submitted and canceled while queued under hard disk pressure and negative memory headroom; Rust compilation and runtime behavior are not verified.

## Owned native frame handoff

The native thread transport now exposes an owned-frame send on the shard transport wrapper. It moves the same Vec into the existing thread channel and returns it on refusal; unsupported transports refuse without cloning. The explicitly enabled testkit range sender uses this seam and keeps the original event, packet, encoded frame and local copy receipt on failure. Failure recovery remains unimplemented.

The receiver still decodes the frame and drops its allocation before pushing the decoded outcome into an unbounded queue. Encoding, channel metadata, decoding and queue admission have no proven Source funding or renderer receipt. Consequently the frame move does not establish renderer custody or positive admission, and the production sender remains disabled. The final actor mailbox also requires its own reservation and receipt boundary.

A neutral fixture passed AJV and an independent Node Buffer oracle (run 20270101T093652441Z-40266-zk986a). An authored Rust test checks allocation identity across a real native thread channel and on refusal; it has not been verified. Current capacity reports hard disk pressure and negative memory headroom; no native runtime success is claimed.

## Bounded executor raw-frame experiment

The test-only executor can opt into a single retained original-range frame slot below the decoded outcome sink. It moves the received Vec into the slot, refuses a second owner without modifying it, blocks subsequent drive admission while the slot is occupied, and requests a further drive on take. The real worker executor range fixture now exercises that interception and decodes the retained frame; a separate test checks the slot capacity and allocation identity. This is an experimental unmounted boundary, not a production receiver, allocation receipt, or positive admission. The receiver still decodes once to identify the frame, and the transport/channel and later renderer ownership remain unfunded. Dropping or canceling the borrowed owner without the eventual protocol is not established as a safe final receipt.

The scoped Rust tests were submitted as run 20270101T094310549Z-48787-a1xoxz; the build ingress reported an already running promotion and selected snapshot 28a85851e8ae, so even an eventual pass must be checked against its actual source revision. The queued run was canceled after it selected that stale promoted snapshot; a formatting parser check also queued under negative memory headroom and was canceled. Current-tree compilation and physical renderer admission are not yet established.

## Borrowed renderer frame view

`ShardExecutor::claim_native_range_frame` issues a non-clone exclusive `NativeRangeFrameLease` retaining the executor Arc while the original Vec stays in its bounded slot. `inspect` gives the renderer a closure-scoped borrowed wire and fixed source suffix, together with the decoded actor and sequence, without copying the wire. Explicit return or dropping the lease releases the claim and leaves the frame in place. A second claim and test-only take both refuse while the lease is live. The actual capture remains test-only, and production cannot admit a frame through this seam.

The held executor is not a proof of the particular actor checkout after cancellation or shutdown, the decoded actor/sequence are not authenticated receipt authority, and there is no production consume/retirement operation. The fixed source view uses the source suffix of a locally decoded frame and does not authenticate the transport. Successful renderer admission still needs the originating Source, checkout and receipt contract. The native worker test and slot test were extended for exclusive claim, borrowed pointer, return and original allocation identity; tests and current-tree compilation remain unverified under host pressure.

## Testkit acknowledgement and current checkout

The explicit executor `testkit` feature enables the original sender and raw single-slot capture without changing production defaults. A lease can inspect the same allocation, check the exact pending actor/input/sequence and current pointer-stamped Effect, and test-apply a fixed canonical 148-byte receipt to the real pending shard event under the same executor state lock. Foreign, malformed, busy and repeated receipts refuse while retaining the frame; a successful test apply records its accepted/refused disposition and keeps the raw frame until explicit test removal. The decoded input is rechecked against the original issued batch, and the source bytes are compared with the held Effect capture. This experimental API does not prove a funded renderer receipt or authorize production activation.

Neutral-fixture tests were extended for actual actor receipt application, exact allocation identity, duplicate and foreign receipt refusal, source mismatch and bounded heap observation. Managed run 20270101T095941117Z-68429-g0j3ry was canceled when the build requested 709 missing registry crates; current-tree Rust compilation and runtime behavior remain unverified. The test-only receipt does not yet represent paid raw-frame retirement or a production transport acknowledgement.

## Testkit acknowledged-frame transfer

`NativeRangeFrameLease::take_test_acknowledged` moves the original Vec only when the exact claimed slot records a positive test acknowledgement. It clears and disarms that claim while holding the slot lock, then schedules the source continuation. Unapplied or refused acknowledgements return the same lease without changing the slot; the generic test take remains unchanged. The worker fixture now checks both dispositions and the transferred allocation pointer. The method is testkit-only and does not establish a funded production transfer.

The added tests remain unexecuted: the earlier managed Rust run required 709 missing dependencies and was canceled, and the current host sample reports negative memory headroom.

## Shared native range test fixture

The executor testkit exports `NativeRangeTestFixture`, reexported by the host facade only under `native-range-testkit`. It scripts a real mock guest actor, uses the existing test-side KernelLedgers to issue its event and continuation grants, and returns the actual executor, outcome sink, actor and borrowed frame input. Its neutral fixture uses a canonical 64-hex `semio-blob:` URL with a 1024-byte declaration and the range 123..127. This test-side issuer is not a production Kernel or proof of its scheduler checkout. Capture and test receipt remain disabled in production.

The Node Buffer oracle independently reproduced the 156-byte source fixture and checked URL/range identity (run 20270101T101529868Z-88150-bmayl0). TOML parsing and referenced local paths passed a lightweight check. An authored Rust test drives the actor through the positive test acknowledgement and terminal outcome; it has not been compiled or run under current host pressure.

## Source-funded fixed range wire preparation

The originating `IssuedShardTurn` recipient can prepare an inline 359-byte range wire under a quoted fixed owner and encoding charge. The wire is initially unreadable; its exact actual recipient progress must be folded once into the still-matching actor input, Effect stamp and packet before its bytes can be borrowed. A per-capture reservation also refuses duplicate preparations; a failed charge retains the owner and reservation for future cleanup. Foreign packet identity and repeated fold refuse. The encoder has a language-neutral wire fixture generated by an independent Node Buffer implementation (run 20270101T102114755Z-95385-hg5urc); the authored Rust test compares that fixture with both the fixed encoder and existing pack encoder, and exercises the real recipient and ledger.

This owner is not mounted in the sender. Its movement into a renderer slot, cancellation, refusal, eventual physical retirement, and receipt still require a separately paid exact handoff. The current test sender still uses an unproven Vec transport. No production capability was activated. The new Rust tests have not been compiled or run under the prior missing-dependency and current capacity constraints.

## Fixed owner move reservation

`OriginRangeRecipient::reserve_wire_move` borrows the actual issued recipient and pins the same committed fixed wire while checking a one-owner-copy demand against remaining Source authority. It rechecks the original root, guest input, sequence, Effect stamp, source bytes and projected receipt. An uncommitted/no-credit wire refuses without moving or spending it. Dropping the reservation only ends the borrows. The authored test checks the no-credit refusal, fixed owner identity, quoted demand and zero observed heap allocation.

This is a local reservation, not a cross-thread transport or an allocation receipt. A pre-admitted host slot, accounted physical move and header update, cancellation/refusal handling and controlled retirement are still required before sender activation. Rust compilation and execution remain unverified.

## Inert fixed shard slot

`ShardLoop` now owns a pre-admitted inline fixed-wire slot. The Source-funded wire preparation can write directly into it; incomplete/uncommitted owners count as occupied and cannot be inspected. A committed wire may be borrowed only after the actual pending actor, issued input, sequence and pointer-stamped Effect still match. The read-only APIs distinguish occupied from resumable: the shard is resumable only when the slot is empty. The sender and slot placement are not mounted; production remains disabled.

The Source test was adapted to exercise direct slot construction, inaccessible precommit data and the exact fixed owner. It remains uncompiled and does not prove host acceptance, paid post-receipt retirement, refusal cleanup or the lifecycle of the slot. After an accepted host receipt, the previous guest checkout has been returned; retiring the fixed owner needs a fresh actual actor Source checkout and an upfront budget reservation for the wire and retirement receipt. That in-place step must finish before the executor moves the ShardLoop. No fabricated receipt or uncharged owner drop was added.

## In-place fixed-wire close frontier

The unmounted fixed-slot path now reserves both close-cursor placement and final wire removal before lending the remaining range policy to a host. `drive_fixed_native_range_close` uses the actual instance clock and retained actor batch; it advances two separate fresh actor checkouts against the already-issued recipient. The first retains the fixed wire and actual debit in the slot's close cursor; the second removes the wire and records its debit before returning `Retired { actor }`. Accepted capture remains for its ordinary Effect close; refused capture is retired while the original Effect remains. An empty or short loan, absent clock and foreign actor preserve the owner. Failed recipient or guest receipt stays occupied with cursor/receipt state and is reported as an error. Cancellation/shutdown recovery and a production receiver witness remain open.

The actor receipt transition for the exact fixed wire is available only under `testkit`; its boolean failure after a matched checkout can represent retained refused progress and must not be interpreted as zero work. A production positive receipt requires a posted Source-bound witness. The semantic disposition fixture passed its independent Ajv and JavaScript reference check (20270101T111000548Z-54088-nb7wdh). Rust tests are authored for accepted/refused dispositions, empty credit, absent clock, foreign actor, duplicate application and injected bad guest return, but remain uncompiled and unrun. The fixed sender is still unmounted and default-disabled.

## Direct captured-source fixed wire

The Source side now has an unmounted direct route: the exact captured range can transition to Sent with a finite observed clock, then the actual issued recipient writes its borrowed fields directly into the fixed slot without a `ShardOutcome` or Vec. The slot stays unreadable until the exact Effect, input, sequence and actor are rechecked and the issued-recipient progress is folded once. The existing packet encoder and the direct writer share the same fixed field encoding. An authored native test covers both receipt dispositions, unchanged source bytes, exact checkout, no heap observation and the two-step fixed close.

There is no sender scheduling or production activation in this slice. No-credit or failed preparation must keep the actor and slot parked; cancellation/refusal recovery, paid renderer receipt binding and actual mounted executor tests remain required. The Rust suite has not been compiled or run.


## Testkit direct fixed producer selection

The explicit `ShardLoop::enable_test_original_fixed_range` route now connects the original actor capture to the resident Source-funded fixed wire without constructing a packet or Vec. The ordinary testkit transport selector is separate; default production routing stays disabled. Missing clock, insufficient funds, and a resident or closing fixed owner retain the existing capture and do not create an alternate frame. The existing direct-wire fixture now also checks the preparation state before capture and after the slot is reserved.

The mock clock must be bound to the actual live original Source loan before this route can publish; the selector does not synthesize time. The existing executor fixture has not yet been connected to that binding and a fixed-slot wake. An empty-slot insufficient-credit park also has no demonstrated fresh-credit wake. The modified Rust code and fixture were not compiled or run in this step; the existing shared managed Rust run was left unduplicated.


## Unpublished fixed producer refusal

The testkit producer no longer parks indefinitely before publication when its clock, capture grant, phase grant or direct-wire credit is unavailable. It returns an unreserved capture under the same Source with its actual captured work and reserved close charged, retains the original Effect, and uses the existing normal event continuation with range retry suppressed for that event. A reserved or committed fixed owner refuses this local path, so it remains on the receipt and retirement route. This is a local refusal, not an accepted or fabricated renderer receipt. An unexpected inability to return the actual loan still fails closed with the capture held.

The neutral `fixed-unpublished.json` describes no-capture, ready and sent-unpublished cases. Independent Ajv validation and case-law check passed in managed run `20270101T112610049Z-71673-b6rs8e`; the Rust state and reserved-owner assertions are authored but not compiled or run. Production sender remains disabled. The prior note about an empty-slot insufficient-credit park is superseded by this refusal path.
