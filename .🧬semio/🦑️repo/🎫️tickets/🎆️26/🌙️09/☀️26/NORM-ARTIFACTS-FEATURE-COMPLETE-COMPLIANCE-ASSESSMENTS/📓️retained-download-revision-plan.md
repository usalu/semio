# Retained download revision regression plan

2026-12-12. Preparation only: no active Rust source was modified and no native build was started.

## Source authority

The worker receives the original snapshot read, canonical revision and generation. The mounted operation receives the same canonical revision and generation in the original admission turn (typed-command staging, lines 240–278). The ISO IFC worker validates the original read before producing the download. The generic worker subsequently hands the result to completion on a later turn; its check is not an atomic publication permit.

The mounted publisher independently checks the *full* canonical revision and generation against the live store on each publication unit, using `typed_operation_document_is_fresh` before advancing (`typed-operation-unit/🦀️.rs:153–167`). Therefore a change before this check is already rejected as `interactive-job.stale`. The open interval is after presenting a download result page: `typed-operation-results/🦀️.rs:6–39` checks the token, takes the publication and inserts it into segmented downloads without a second revision check. The runtime ACK enters `with_instances_mut` (`runtime/🧰️ops/🧾️typed-operations/🦀️.rs:658–663`), so the check and insertion can be in the same exclusive instance access; confirm that all relevant store writers are also serialized through that owner before relying on this as an atomic boundary. Cancellation and source replacement require separate proof, not an inference from revision equality.

## Test first

Extend the real retained download seam in `plugin-runtime-plugin-builder-contract-part-4/🎞️host-events-media-cancel-and-download-seam/🦀️.rs`, and the mounted runtime result ACK fixture in `plugin-runtime-plugin-builder-contract-part-2/🦀️.rs`. Drive the actual work, page presentation and app ACK, not a pure duplicate of the predicate. Add a language-neutral case file beside the maintained test fixture with these expected outcomes:

| Change point | Original authority | Expected selected download |
| --- | --- | --- |
| None | Same generation and full revision | Exact original bytes transferred once |
| After work yields, before completion | Changed revision or generation | No transferred bytes; controlled stale terminal |
| After completion, before mounted publication | Changed revision or generation | Existing mounted stale path, no bytes |
| After page presented, before exact ACK | Changed one revision byte, then separately generation | No bytes; controlled stale terminal and complete retirement |
| After page presented | Wrong token, foreign receiver or duplicate ACK | No transfer; no unrelated operation affected |
| Any pre-transfer point | Cancel, revoked source, or replacement actor | No transfer; owned chunks retire within grants |
| After accepted exact ACK | Later document mutation | Already-transferred bytes remain valid |

Retain the existing busy, cancellation and successful-download witnesses, zero-funding then funded close, input/output accounting, original action grant and stable action ID. Add an unselected unrelated operation witness to establish selective coverage. Do not silently change every historical snapshot export to require currentness without proving that this is already the contract; the mounted publisher presently checks all publication types, while the ACK issue concerns only successful download pages.

## Candidate repair and open constraint

At the exact download ACK, compare the captured mounted authority with current store authority before acknowledging or taking any output. Reuse the existing freshness predicate and original ownership lifecycle. A bare `Ok(false)` would leave a stale announced page awaiting ACK indefinitely; a synchronous immediate drop would bypass paid retirement. The actual change must route stale pages to the existing funded stale/cancellation terminal path, with a bounded deferred transition if ACK has no `StepContext`, and settle the host protocol without returning success or transferring bytes. Demonstrate how the result-page owner and published chunks are retired, and validate both normal and automatic media ACK paths. Do not widen the tool grant or add an unfunded allocation.

The source proves exclusive mutable access at the runtime ACK boundary, but does not yet prove that every store writer shares it, nor that cancelling an already presented page safely retracts it under the current state machine. Those are implementation gates, not assumed guarantees. Keep the existing worker check as early refusal; do not describe it as sufficient synchronization.

## Evidence

Read-only runs `20261212T153335419Z-29613-99w790`, `20261212T153343564Z-30224-qhkuzc`, `20261212T153356318Z-31137-3qdwa1`, and `20261212T153404655Z-31770-c8191p`. The fixture plan remains pending the parent-authorized Rust cut and a managed native test slot.
