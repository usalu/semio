# Scoped ACK Paid Admission

The ra1 native codec and ra2 worker codec are dormant. The existing selector in reactor/turn/event-dispatch selects a Shell Message after paying one retained item; dispatch then calls plugin_acknowledge_typed_operation_result and discards its boolean. An observed request must reserve the outcome payload and the SendMessage slot before that irreversible call; simply charging payload bytes to the selector leaves allocation or publication failure after the ACK. The current selector cannot reserve the actual effects vector because poll-kernel-turn passes it only into dispatch.

A safe integration needs a preselection owner passed to dispatch: validate the exact Shell receiver and token, reserve the actual effect slot and exact outcome payload under retained item, copy, capacity and depth grants; only after those reservations succeed take the event, await the ACK, fill the preallocated payload from the returned boolean, and publish to that same Shell. Yield or allocation refusal must leave the event and ACK untouched. Verify whether later effect reconciliation can discard or refuse that reserved effect; if so a retained publication receipt and replay/retirement protocol is also required. Ordinary ACKs must remain silent.

The existing test-native-ack-outcome-ra1.ts independently checked staged native source shape and the wire vector successfully. It does not execute Rust or prove paid reservation or effect delivery. No native dispatch code was enabled or staged because the ownership and post-ACK failure semantics above are not yet proved. Rust compiler capacity remains unsuitable for a native build.

At audit time the repository capacity status also reported a host GC reclaim process running under the disk warden. It was not started or changed by this audit.

## Isolated Reservation Owner

The dormant ra1 stage now includes an exact-request admission function and owned pre-dispatch reservation parameterized by a caller-provided permit. Admission validates source and token before requesting the exact outcome-byte reservation. No permit means no reservation and an admission error is returned. Settlement constructs fixed-size outcome bytes; a refused or failed publish returns the pending owner, while acceptance consumes it. Native unit cases cover invalid source, absent and failed reservations, exact token, two failed publication attempts and final acceptance with identical bytes.

The independent existing Bun source/wire-vector fixture still passes. The real Rust unit test fixture was submitted through repo tools, but the capacity gate could not admit its 3.5 GiB minimum; the waiting job was cancelled. No claim is made that the new Rust code compiled. The transport must supply an actually paid exclusive permit and retain this owner for retry; no production integration or default activation was performed.

## Real Effect Slot Admission

The dormant ra1 stage also provides EffectAckReservation: it accepts an exclusive mutable borrow of the actual effects Vec and a caller-paid empty payload Vec, validates the exact Shell token, and refuses while returning the payload if the effect slot or payload capacity is missing. While the borrow exists no other operation can use the slot; settlement fills the preallocated payload and moves the constructed effect into that slot. The caller must actually account for and reserve both buffers, use an allocation-free effect constructor, retain a refused outcome for retry and prove downstream publication; the reactor selector has not been wired.

The standalone Rust fixture with the actual staged source compiled successfully with repo capacity run at 768 MB. Executing the generated binary at 256 MB twice encountered the Rust-image 0 B free hard gate and was cancelled. No test-execution result is claimed.

## Guarded Selector and Dispatch Stage

The focused native harness compiled and its three actual-source unit tests passed under a light Bun launch. The separate ra3 stage wires the ra1 codec and reservation primitive into the actual selector, poll callsite and Shell dispatch. Its explicit activation constant is false. When enabled in a future tested integration, an exact matching request preflights the retained grant, reserves the effects Vec slot and payload, records capacity and copied bytes before taking the event, then uses the actual ACK boolean to fill the reserved Shell effect.

The current candidate is not ready to activate. It needs a full reactor compile and allocator/failure accounting tests, and must prove outcome ownership survives post-turn preparation or publication refusal; reserving a Vec slot alone does not establish that. The coordinator snapshot and all captured subsequent heads matched the exact two live stage bases; evidence is in generated/ra3-peer.zip.

## Effect Return and Replay

The actual publish_turn_result hands UI patches back on prepare failure but drops other result.effects. The staged ACK effect therefore has no delivery receipt. Further, fallible reactor phases occur after ACK dispatch and before publish_turn_result, so handling only the latter's error branch cannot ensure custody.

The dormant ra1 stage now has a generic EffectReplay owner. It loans one already-paid effect only into a pre-reserved slot, reclaims exactly one matching original on refusal, refuses zero or ambiguous matches without mutation, and consumes the loan only on confirmed publication. The actual Rust fixture compiled and passed all four tests, including no spare slot, duplicate identity, refusal, retry and acceptance. This primitive is not wired to reactor lifetime: a real integration still requires a pinned persistent owner, a trusted effect identity and cleanup across every earlier failure, plus a paid retry source. The ra3 activation remains false.

## Actor-Owned Earliest Failure Guard

The separate ra4 stage, still explicitly disabled, adds a fixed replay slot to the pinned ReactorTurnState. The exact observed request is not selected when the slot is occupied. Dispatch acquires the empty slot before awaiting the ACK and writes its exact token and returned boolean immediately on success, before constructing the output effect or entering any subsequent fallible phase. Actor terminal emptiness includes the occupied slot. This isolates the earliest post-ACK custody guard, but deliberately does not clear or replay it yet; enabling it would strand the slot. The stage also inherits ra3's unverified allocation accounting.

A source-order witness passes on the exact staged files; it is not a reactor execution test. The three stage bases match the coordinator snapshot and 21,207 captured subsequent journal events, with evidence in generated/ra4-peer.zip. Full Rust compilation, async borrow legality, error-after-ACK semantics, paid replay and shutdown remain to be tested.

## Real Framework Typecheck

The separate pre-ACK construction-admission source /Volumes/draw-verify-1212/ack/payload.rs passed real rustc 1.99 nightly no-codegen type analysis using matching p43afb framework job and value metadata, without API mocks. Its SHA-256 was d409bdcd7582664c67bf602cb6dd92f2765e906489d2fb1bd8fbbbabb4483152 before and after the check. This verifies types only; behavior and reactor integration are separate.

## Settled Admission Typecheck

The durable ack-settled/payload.rs passed real rustc 1.99 nightly no-codegen type analysis using cached matching framework job and value metadata. Its SHA-256 a2daddf9aef47f1101ef7247cb86b4977b229a016d42226968649d0c4744a00f remained identical before and after the check. This covers that isolated file, not reactor integration or behavior.
