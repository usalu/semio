# Retained replay source issuer seam

This is a proposed typed seam, not a compiled implementation or an enabled capability. The authoritative lifecycle cases are [replay-source-issuer.cases.json](replay-source-issuer.cases.json), governed by [replay-source-issuer.schema.json](replay-source-issuer.schema.json). The [independent SQLite law](check-replay-source-issuer.ts) validated the schema and all 23 transition cases; those results validate the proposed model, not the current Rust owner.

The comparison currently owns `RetainedOwnedProjection<M>` inside `ArtifactOriginalOperationBytes`; its `borrow()` can supply the authentic `RetainedCloneRef<M>` without copying the mutation. The missing storage is a retained issuer and a publication-source witness: the existing wire has only a stateless `fn(&M) -> Option<ArtifactPreparedOperationSource>`, and the comparison resolves it again at admission and each encode turn. The publication path may choose `ArtifactStoreBatchItemAuthority::operation_wire_source` before falling back to that wire (`🏪️store/🎮️one-item/📬️publication/🦀️.rs:666–668`); `ParentReplayProbe` retains only the global wire, history key/index and typed projection (`🏪️store/⚙️engine/🔭️derived-replay/🔏️replay-probe/🦀️.rs:27–35`). Consequently a separately installed selector is not proof of the codec that actually authored this historical item. Jack's concrete `ColdMutationApplyFactory` does not override the default `operation_wire_source` (`🏪️store/📬️paged-one-item/❄️cold-apply/🦀️.rs:146–196`; trait default in publication lines 486–488), but the complete shared-preparation publication route and every committed item still need a native proof before treating a global wire as authoritative.

The intended interface uses the repository's existing `RetainedCloneRef`, `RetainedAllocationEffect`, `RetainedWorkOutcome`, `ArtifactPreparedOperationSource`, `RetirementDemand`, `OriginalRetirementCloseLoan` and original reply types. `PublicationCodecWitness` below denotes a **new, currently absent Store-issued authority**, not a caller-constructible tag or unchecked pointer. Its validity must bind the actual committed history item and ordinal, source selector/issuer, installed wire and Store generation. The following signatures are design input; Rust compilation and the exact witness representation remain to be established.

```rust
trait ReplaySourceIssuerFactory<M: Sync + 'static>: Send + Sync {
    fn birth_demand(&self) -> Result<RetirementDemand, ValueError>;
    fn birth_work_demand(&self) -> Result<u64, ValueError>;
    fn admit(
        &self,
        witness: &PublicationCodecWitness,
        output: &mut Option<Box<dyn ReplaySourceIssuer<M>>>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>>;
}

trait ReplaySourceIssuer<M: Sync + 'static>: Send {
    fn bind_demand(&self, original: RetainedCloneRef<'_, M>) -> Result<Option<RetirementDemand>, ValueError>;
    fn bind_work_demand(&self, original: RetainedCloneRef<'_, M>) -> Result<u64, ValueError>;
    fn bind(&mut self, original: RetainedCloneRef<'_, M>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>>;
    fn select_demand(&self) -> Result<RetirementDemand, ValueError>;
    fn select_work_demand(&self) -> Result<u64, ValueError>;
    fn select(&mut self, original: RetainedCloneRef<'_, M>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>>;
    fn borrow_demand(&self) -> Result<RetirementDemand, ValueError>;
    fn borrow_work_demand(&self) -> Result<u64, ValueError>;
    fn borrow<'a>(&'a self, original: RetainedCloneRef<'a, M>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(ArtifactPreparedOperationSource<'a>, RetainedCloneProgress)>>;
    fn begin_close_demand(&self) -> Result<RetirementDemand, ValueError>;
    fn begin_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>>;
    fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError>;
    fn close_work_demand(&self, body: usize) -> Result<u64, ValueError>;
    fn requires_original_birth(&self) -> bool;
    fn requires_original_control(&self) -> bool;
    fn close_original_birth_step(&mut self, loan: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll;
    fn close_into<'r>(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError>;
    fn recover_close_into<'r>(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError>;
    fn close_original_into<'r>(&mut self, loan: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError>;
    fn recover_close_original_into<'r>(&mut self, loan: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError>;
    fn terminal_is_empty(&self) -> bool;
}
```

A successful source borrow is tied to both `&self` and the same retained source, so safe Rust cannot retire or replace the issuer during use. The comparator must pay and fold the borrow receipt, then run its existing Pack cursor under the remaining original effect; it must never accept `Encoded` as a bounded issuer. Every quote precedes traversal, every denial leaves its selector uninvoked, and errors retain already-performed receipts. Pending close belongs to the underlying original action: recovery must use the same action, body, original ledger and recipient; descriptor and lease cannot be dropped or replaced while that action is resident. The generic publication case requires a stable, Store-owned codec witness per historical item, or a separately proved and enforced non-overridable Store registration. Missing or changed authority must refuse; the global wire is not a fallback for an unresolved per-item override.

Implementation sequence: first define and fund the Store-owned publication witness/issuer lifetime, including descriptor drift and source-owner replacement tests; then add the retained issuer to the comparison owner and coordinate all birth, same-effect borrow and physical closure receipts; then connect Jack's paid selector to the witnessed canonical tagged Pack registration after pq verifies exact `OpBinary` parity. Only then enable Jack's parent probe and exercise the real guest witness/cancellation/retirement end to end. These changes have not been staged as live source because the authority and storage operation above do not yet exist. The fixed eight-work selector quote and genuine pending original-loan path are still unverified; pq remains frozen and no Cargo was started by this task.

The ordinary parent outbound branch is narrower than the general publication path: `🏪️store/⚙️engine/🧳️bundle/📤️message/🦀️.rs:15–18,62` explicitly installs `encoded_operation_source::<M>` for the outbound causal message, and `.../📬️commit/🦀️.rs:28–31` inserts the same prepared typed edit into reserved history. Thus that branch can derive its authority from an enforced OpBinary-equivalent issuer contract, without pretending its selected codec was the mutable global wire. Mounted member receipts and authored operation rows still select per-item/factory-first codecs; their separate provenance cannot be inferred from that ordinary parent branch. A future unified witness must distinguish these branches rather than silently choose one.
