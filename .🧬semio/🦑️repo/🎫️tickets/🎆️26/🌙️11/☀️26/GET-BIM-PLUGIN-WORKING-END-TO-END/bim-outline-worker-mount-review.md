# Worker mount admission review

The active Worker remains unchanged. This review is based on the live source, not a frozen r09 selection or a mounted integration test.

## Existing admission

- The reservation state observeHostWindowRoster method (🧷️actor-reservation/🗃️state/🟦️.ts:217) observes only ID/kind snapshots. It permanently retires a removed or rebound secondary ID and fails closed on history exhaustion. Reappearance cannot renew the ID.
- The action dispatch method (🧷️actor-reservation/🎯️action-dispatch/🟦️.ts:184) waits for the turn lane, then checks secondary exact paint and roster, or accepts a primary revision no greater than the latest surface revision. Neither path captures a serializable pane lifetime.
- The ordinary intent and command paths at lines 259–281 pass only document-owner assertions to guest calls and patch driving. An operation admitted before close is therefore not revoked by a later host roster change. Adding an admission check or clearing a tombstone alone does not close this gap.

## Required authority contract

Bind a Worker authority to one authenticated browser/Worker session. Per window, process immutable events in contiguous sequence, acknowledging the exact last event again on a byte-for-byte identical retry, rejecting a conflict or gap. A committed mount creates a lifetime identified by the full session, window ID, mount sequence, kind and opaque incarnation; close must match that current lifetime and clears its paint and authority. Require a close before a replacement mount. A refused shell close emits no event. A new mount sequence makes a reused token distinct, so old input cannot regain authority. Limit malformed values and sequence overflow; fail closed on session replacement or resource exhaustion. Different window state is independent. Exact duplicate handling and retained closed state must remain bounded by an explicit session lifecycle, rather than a permanent global ID tombstone.

The originally rendered presentation and every input must carry the full mount identity. Record paint against that identity and exact acknowledged revision. Both primary and secondary routes must compare it; current revision counters alone are insufficient. Preserve the existing roster/kind and document/activation checks as separate conditions.

Capture the pane identity and config, preview and document frontiers for the action. The transition ingress and final WindowTransient publication must be serialized by one authoritative mechanism, with the captured tuple revalidated immediately before the guest commits. A host callback before a guest invocation cannot revoke an already executing guest commit. Either the guest must receive and validate the fence at its commit point, or close ACK must wait until all earlier guest commits have settled and reject subsequent stale work before returning. The latter must not deadlock on pending paint, and must define ordering for other windows. A post-commit check cannot undo stale publication.

A close may invalidate browser input immediately after the Shell commits, but the close ACK has meaning only after Worker invalidation is ordered against in-flight publication. Session identity must be bound to the exact Worker instance; replacement must invalidate old requests and pending acknowledgments.

## Verification still required

Use language-neutral transition fixtures with an independent third-party oracle to cover exact retry, conflicting duplicate, gap, close/reopen with same ID and reused opaque token, old paint and queued input, declined close, mismatched kind/session, sequence overflow and unaffected other windows. Exercise delayed guest commit across close and the close ACK boundary in the actual Worker and guest, for both primary and spawned secondary routes. No such tested implementation or mounted proof is claimed here.

The host capacity gate reported negative spare memory while a repo tools exec python command waited; it was cancelled. Blocker g1-m15-717 records this constraint. No test or compiler run was attempted outside the repository ingress.
