//! 📥️ Items of `initialization_replay` that belong to `os-store-initialization-runtime` (PLAN-OS-KERNEL-CRATES.md, Appendix C): lifted out of `🏪️store/🏗️initialization/🔁️replay/🦀️.rs`.
use semio_framework_value::ArtifactOwnedValueRetirementFactory;
use crate::lifted_store::ArtifactStoreInitializationRuntime;
use semio_os_store_ledger::CursorRevisionAccumulator;
use semio_os_spr::{Edit, Mutation, OpBinary};
use semio_framework_value::factory::ArcRootRetirement as ReturnedSnapshotReadRetirement;
use semio_os_store_replay::fold_operation;
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};
use std::sync::Arc;
use semio_framework_value::RetainedCloneStep;
use semio_os_spr::ColdMutation;
/// ▶️ What folding one forward of an applied edit onto the initialization runtime's current projection produced.
pub enum ArtifactStoreInitializationNext<P> {
    /// 🏁️ The edit has no forward at that index.
    Exhausted,
    /// 🪙️ The operation's encoded bytes exceed the copy bytes the caller granted; nothing changed.
    Unfunded,
    /// ⏭️ The forward folded with keep-and-record semantics: `next` is the projection it produced (`None` when it folded as a
    /// no-op — withdrawn, faulted or refused) and `copy_bytes` the operation's encoded size.
    Folded { next: Option<P>, copy_bytes: usize },
}

impl<P> ArtifactStoreInitializationRuntime<P> {
    /// 🧳️ Transfers the semantic producer's original shared result without allocating another snapshot.
    pub fn adopt_native_next_demand()->RetirementDemand where P:Send+Sync+'static {
        let admission=ReturnedSnapshotReadRetirement::<P>::admission_demand();
        RetirementDemand{copy_bytes:admission.copy_bytes+2*std::mem::size_of::<Option<Arc<P>>>(),depth:admission.depth+1,..admission}
    }
    /// 🎟️ Moves the current projection into a returned-read retirement frame inside the caller's effect; an unfunded or pending effect leaves the resident current untouched.
    fn retire_current(&mut self,factory:&Arc<dyn ArtifactOwnedValueRetirementFactory<P>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError> where P:Send+Sync+'static {
        let mut alias=Some(Arc::clone(factory));let mut output=None;
        let poll=ReturnedSnapshotReadRetirement::admit_original(&mut self.current,&mut alias,&mut output,effect);
        drop(alias);
        let turn=match poll{semio_framework_value::RetainedWorkPoll::Pending{..}=>return Ok(None),semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn};
        let receipt=turn.result.map_err(|failure|failure.into_value_error())?.progress();
        Ok(output.map(|owner|{*self.close_active=Some(owner);receipt}))
    }
    /// 🎟️ Keeps both actual roots unchanged when the original replacement frame is unfunded. A displaced projection nothing
    /// else holds was never published, so it leaves in one piece like the apply that cloned it; walking each through the
    /// stepped retirement made a replay cost its mutations times its document. A shared one keeps its retirement frame.
    pub fn adopt_native_next<M:Mutation<P>>(&mut self,next:&mut Option<Arc<P>>,factory:&Arc<dyn ArtifactOwnedValueRetirementFactory<P>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError> where P:Send+Sync+'static {
        let demand=Self::adopt_native_next_demand();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(),demand){return Ok(Default::default());}
        if self.close_phase!=0||self.close_active.is_some()||self.current.is_none()||next.is_none(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"native initialization adoption requires its settled original roots"));}
        if self.current.as_ref().is_some_and(|current|Arc::strong_count(current)==1){
            if !effect.performed(1)?{return Ok(Default::default());}
            if let Some(projection)=std::mem::replace(&mut *self.current,next.take()).and_then(Arc::into_inner){<M::Diff as semio_os_spr::MutationDiff<P>>::retire_projection(projection);}
            return Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()});
        }
        match self.retire_current(factory,effect)?{
            Some(mut receipt)=>{*self.current=next.take();receipt.copied_bytes+=demand.copy_bytes;Ok(receipt)}
            None=>Ok(Default::default()),
        }
    }
    /// 👁️ Quotes the original current lease without cloning the snapshot or replacing its registry.
    pub fn native_snapshot_read_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<semio_framework_value_snapshot_read::SnapshotRead<P>>() + std::mem::size_of::<semio_framework_value_snapshot_read::SnapshotReadLeaseSlot>(), depth: 1, ..Default::default() }
    }
    /// 🧷️ Admits the current projection through the exact runtime registry later transferred to the Store.
    pub fn admit_native_snapshot_read(&self, generation: u64, grant: RetainedCloneGrant) -> Result<Option<(semio_framework_value_snapshot_read::SnapshotRead<P>, RetainedCloneProgress)>, ValueError>
    where P: Send + Sync + 'static,
    {
        let demand=Self::native_snapshot_read_demand();if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(None);}
        let revision=self.revision.revision(self.current_checkpoint_id.as_deref());
        self.read_registry.try_publish_authority(generation,revision).map_err(|refusal|{let error=refusal.into_value_error();if error.kind==ValueRefusalKind::OwnershipLimit{ValueError::literal(ValueRefusalKind::WorkLimit,"initialization read registry authority is busy")}else{error}})?;
        let current=self.current.as_ref().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"initialization original current absent"))?;
        let lease=self.read_registry.try_issue_original(Arc::clone(current)).map_err(|(refusal,_)|{let error=refusal.into_value_error();if error.kind==ValueRefusalKind::OwnershipLimit{ValueError::literal(ValueRefusalKind::WorkLimit,"initialization original read registry is full")}else{error}})?;
        Ok(Some((semio_framework_value_snapshot_read::SnapshotRead::new_captured(Arc::clone(current),lease,generation,revision),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))
    }
    /// 📏️ Quotes the actual returned current owner before native replay proceeds to another input.
    pub fn native_read_retirement_demands(&self, body:usize)->Result<RetirementDemand,ValueError>
    where P:Send+Sync+'static,
    {
        if let Some(active)=self.close_active.as_ref(){return semio_framework_value_snapshot_read::artifact_retirement_box_demands(active,body);}
        if self.read_registry.closed()||!self.read_registry.has_returned(){return Ok(Default::default());}
        self.read_registry.returned_admission_demands::<P>(|_|RetirementDemand { depth: 1, ..ReturnedSnapshotReadRetirement::<P>::admission_demand() }).map_err(semio_framework_value_snapshot_read::SnapshotReadLeaseRefusal::into_value_error)
    }
    /// ♻️ Returns one exact original read under the installed genesis issuer.
    pub fn settle_native_read_step(&mut self,factory:&Arc<dyn ArtifactOwnedValueRetirementFactory<P>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>
    where P:Send+Sync+'static,
    {semio_framework_value_snapshot_read::settle_close_poll(semio_framework_value_snapshot_read::advance_returned_snapshot_read(&self.read_registry,&mut self.close_active,factory,effect))}
    pub(super) fn read_retirement_demands(&self,body:usize)->Result<RetirementDemand,ValueError>
    where P:Send+Sync+'static,
    {
        if self.read_registry.closed(){return Ok(RetirementDemand{depth:1,..Default::default()});}
        if self.read_registry.has_returned(){return self.native_read_retirement_demands(body);}
        let backing=self.read_registry.empty_backing_demands()?;if backing.release_bytes!=0{return Ok(backing);}
        self.read_registry.custody_demands()
    }
    pub(super) fn close_reads(&mut self,factory:&Arc<dyn ArtifactOwnedValueRetirementFactory<P>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>
    where P:Send+Sync+'static,
    {
        if self.read_registry.closed(){self.close_phase=11;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}));}
        if self.read_registry.has_returned(){return self.settle_native_read_step(factory,effect);}
        if self.read_registry.occupied_count()!=0{return Ok(RetainedCloneStep::Progress(Default::default()));}
        if self.read_registry.empty_backing_demands()?.release_bytes!=0{return self.read_registry.close_empty_backing_step(effect).result;}
        semio_framework_value_snapshot_read::settle_close_poll(self.read_registry.close_custody_step(effect))
    }
    /// ▶️ Folds forward `index` of the applied `edit` onto the shared current projection through its effective input
    /// (supersessions, [`admit_replacement`](super::admit_replacement) and keep-and-record [`fold_operation`](super::fold_operation)),
    /// handing the produced projection to the caller instead of mutating a uniquely owned workspace: the genesis alias is never
    /// cloned, the one `diff` and `apply` of the operation is the whole traversal of the turn. Refuses an operation whose encoding
    /// fails or exceeds `maximum_bytes`; answers [`ArtifactStoreInitializationNext::Unfunded`] when it exceeds `granted_copy_bytes`.
    pub fn fold_reference_next_forward<M>(&mut self, edit: &Edit<M>, index: usize, schema: &str, maximum_bytes: usize, granted_copy_bytes: usize) -> Result<ArtifactStoreInitializationNext<P>, &'static str>
    where
    P: Clone,
        M: Mutation<P> + ColdMutation<P> + OpBinary,
    {
        let Some(effective) = self.effective_forward(edit, index, schema) else { return Ok(ArtifactStoreInitializationNext::Exhausted) };
        let operation = effective.operation();
        let copy_bytes = match operation.map(OpBinary::encode_op) {
            None => 0,
            Some(Ok(encoded)) if encoded.len() <= maximum_bytes => encoded.len(),
            Some(_) => return Err("artifact store initialization forward encoding exceeds its page"),
        };
        if copy_bytes > granted_copy_bytes {
            return Ok(ArtifactStoreInitializationNext::Unfunded);
        }
        if let Some(original) = edit.forwards.get(index).filter(|op| op.may_emit_foreign_steps()) {
            let digest = CursorRevisionAccumulator::hash_record(b"edit-id", &[edit.id.as_bytes()]);
            let source = self.current.as_deref().ok_or("artifact store initialization lost its current projection")?;
            let presence = <M as ColdMutation<P>>::foreign_step_source(original,source,0).map_err(|_| "artifact store original foreign source refused")?.is_some();
            self.revision.unit_flags.insert((digest, index), presence);
        }
        let next = match operation {
            None => None,
            Some(operation) => fold_operation::<P, M>(self.current.as_deref().ok_or("artifact store initialization lost its current projection")?, operation, index as u32).0,
        };
        Ok(ArtifactStoreInitializationNext::Folded { next, copy_bytes })
    }

    /// 📏️ Quotes [`Self::adopt_next_funded`]: the returned-read frame that retires the displaced projection and the shared
    /// backing of its successor.
    pub fn adopt_next_demand() -> RetirementDemand
    where
        P: Send + Sync + 'static,
    {
        let admission = ReturnedSnapshotReadRetirement::<P>::admission_demand();
        RetirementDemand { capacity_bytes: admission.capacity_bytes + semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<P>(), depth: admission.depth + 1, ..admission }
    }

    /// 🎟️ Makes `next` the current projection under one funded turn: the displaced projection moves into a returned-read
    /// retirement frame that [`Self::settle_current_retirement_step`] drains, and `next` takes its shared backing. Refusal
    /// hands `next` back and leaves the runtime unchanged.
    pub fn adopt_next_funded(&mut self, next: P, factory: &Arc<dyn ArtifactOwnedValueRetirementFactory<P>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, (ValueError, P)>
    where
        P: Send + Sync + 'static,
    {
        let demand = Self::adopt_next_demand();
        let grant = effect.grant();
        if self.close_phase != 0 || self.close_active.is_some() || self.current.is_none() {
            return Err((ValueError::literal(ValueRefusalKind::InvariantViolated, "initialization adoption requires a settled open current projection"), next));
        }
        if grant.maximum_items == 0 || grant.maximum_depth < demand.depth || grant.maximum_capacity_bytes < demand.capacity_bytes {
            return Err((ValueError::literal(ValueRefusalKind::OwnershipLimit, "initialization adoption exceeds its admitted grant"), next));
        }
        match self.retire_current(factory, effect) {
            Ok(Some(mut receipt)) => {
                *self.current = Some(Arc::new(next));
                receipt.retained_capacity_bytes += semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<P>();
                Ok(receipt)
            }
            Ok(None) => Err((ValueError::literal(ValueRefusalKind::OwnershipLimit, "initialization adoption was not funded by its effect"), next)),
            Err(error) => Err((error, next)),
        }
    }
}
