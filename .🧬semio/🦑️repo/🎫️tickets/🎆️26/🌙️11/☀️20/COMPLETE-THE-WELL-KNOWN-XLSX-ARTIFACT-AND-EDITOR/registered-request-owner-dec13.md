# Registered Request Owner and Reversible Loan

## Concrete custody

The staged ArtifactReservedRequestJob<A, W> in `🗑️generated/reserved-store-read-loan/reserved-work.rs` owns the request in its heap allocation and lends it to W::step_with_snapshot. Keep the request in that slot from the first AdvanceProducer::select through final release: its address is part of the producer and handoff identities. Add ingress slots directly to the paid, final-address W in that job:

```rust
struct IngressSlots<A: ArtifactApp> {
    source: Option<OwnedArgumentSource>,
    packet: Option<ActionPacket>,
    status: Option<ActionPacketStatus>,
    failure: Option<ActionPacketFailure>,
    plan: Option<AdvancePlan<A>>,
    authority: Option<OriginalEffectAuthority<AdvanceProducer<A>>>,
    child: NativeReceivingChild<ValueError>,
    success: AdvanceSuccess,
    handoff: Option<AdvanceHandoff>,
    turn: OriginalSourceTurnIdentity,
    decoder: (NativeAllocationIdentity, u64),
    depth: usize,
}
```

The worker also needs birth, settlement, failure, construction and close owners; this listing is the ingress subset, not a complete implementation. Finish paid construction in the job allocation before capturing identities. No move, swap, replacement, vector growth, or Option::take of slots is allowed while an authority, child, handoff, or other receipt refers to them. Pinning only the request is insufficient: the four Option addresses are independently checked.

## Exact per-turn bind

After the wrapper validates the original Source and decoder, construct a short-lived `AdvanceContext { request, source: &mut self.source, packet: &mut self.packet, status: &mut self.status, failure: &mut self.failure, turn: self.turn, decoder: self.decoder, depth: self.depth }` using disjoint field borrows. Call `cx.original_source_parent()?.validate_borrowed_context(cx)?`, verify the request binding and exact turn and decoder; never derive a new turn or decoder. The context itself is a loan, not stored; rebuilding it produces the same field addresses. The wrapper must lend its actual mutable snapshot guard to the worker. Its earlier staged hook takes `&ArtifactReservedSnapshotGuard`, whereas `advance_worksheet_preparation` needs `&mut ArtifactReservedSnapshotGuard`: change the hook and call site together, without cloning or reconstructing the guard. Guard creation must use existing paid job admission, capturing the request lease, root, source, revision and Store generation, and initializing the epoch check on that same read.

Advance existing plan, birth and child protocols with frozen quotes and recover the same child on pending. Settle the actual child success and transfer the paid AdvanceHandoff; preserve a stored packet failure through its separate failure settlement. For a completed NativeReady handoff, reborrow the same context and call `advance_worksheet_preparation(index, handoff, &mut context, authority, guard, cx)`. Its staged bridge validates the request/source/packet slots, source turn, native decoder, packet source identity, empty status/failure and NativeReady receipt before lending the original read and packet. A pending result leaves every owner in place. ArrayBlocked retains the array owner and must route to the actual materializer; Indexed is not publication. No mutable packet loan may overlap another packet operation.

## Reversible release

On completion, rejection, or cancellation, stop new ingress and preparation. Recover or settle pending original actions and typed results first; preserve the exact authority and child until both are closed. Retire the worksheet index and any array/materialization owner under original funded close. Retire the handoff under its paid protocol before transferring/retiring authority and source/packet payloads. Retire status and failure by their actual typed protocols; never erase an error or drop a resident packet as a shortcut. Only when all receipts and borrowers are gone can the wrapper close the worker, then original request and snapshot read. A denied grant or interrupted close leaves the same phase and address intact for retry. The wrapper currently calls `close_step(cx)` without lending the request; if recovery needs the request, change the close hook to lend the original request and guard, or establish an explicit paid handback before closing. A stored pointer is an identity check only, not permission to dereference it.

## Integration blockers and evidence

- The actual staged bridge is `🗑️generated/worksheet-preparation-grant/success.rs`, using FE's one-lifetime AdvanceContext. The two-lifetime `worksheet-packet-preparation/native-receipt.rs` is a modeled extraction and is not the production preimage.
- The earlier staged guard hook is immutable while the preparation epoch needs a mutable guard. Compose the epoch guard with its constructor and real wrapper before integration.
- Exact Source turn continuity across actor turns is unresolved in `ingress-exact-work-loan-stage.md`; a rebinding token must not silently pass this exact identity check.
- Interrupted construction and cancellation remain unresolved in `ingress-worker-preactivation-stage.md`. The current cancellation path can park a native frame forever. Do not mount fresh paste on this owner until framework recovery and original request lending during close are implemented and tested.
- Worksheet authority acquisition, real array materialization, publication and native close remain open. No native build or executable test was run for this design. Prior fixture tests are modeled and do not establish this integrated owner.

This is an ownership and binding design, not a runnable staged implementation. No production files were modified.
