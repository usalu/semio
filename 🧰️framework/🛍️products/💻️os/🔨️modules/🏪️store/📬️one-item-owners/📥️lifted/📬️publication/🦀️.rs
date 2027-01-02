//! 📥️ Items of `one_item_publication` that belong to `os-store-one-item-batch` (PLAN-OS-KERNEL-CRATES.md, Appendix C): lifted out of `🏪️store/🎮️one-item/📬️publication/🦀️.rs`.
pub use semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl;
use semio_os_store_one_item_publication::batch_digest::{ArtifactStoreBatchDigest,ArtifactStoreBatchMessage};
use crate::lifted_member_group as member_group;
use semio_os_store_ledger::edit_retirement::ArtifactStoreDecodedEditRetirement;
use semio_framework_value::{ArtifactOwnedValueRetirementFactory, ErasedSnapshotRetirement, SnapshotRetirementFactory};
use semio_framework_value::retained_clone::{RetainedCloneBirthDemand, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_framework_value::ValueError;
use semio_os_spr::HybridLogicalTimestamp;
use semio_os_spr::{Edit, Mutation, MutationMeta};
use std::sync::Arc;
use semio_framework_value_snapshot_read::{SnapshotRead, artifact_retirement_box_close_step, artifact_retirement_box_demands};
use semio_os_store_ledger::lifted_snapshot_read::ArtifactStoreDisplacedOwnerReservation;
use semio_framework_value_snapshot_read::{SnapshotReadRegistryAliasRetirement,snapshot_registry_alias_demands,snapshot_registry_alias_close_step};
use semio_framework_value::retirement::frame::admit_retirement_frame as admit_artifact_retirement;
use semio_os_store_ledger::ArtifactStoreHistoryCommitReservation;
use semio_os_store_one_item_publication::prepared_retirement::ArtifactStorePreparedRetirement;
use semio_os_store_one_item_publication::lifted_prepared_operation_wire::ArtifactPreparedOperationSource;
use semio_os_store_one_item::{ARTIFACT_STORE_ONE_ITEM_MAXIMUM_RETRIES, ArtifactStoreOneItemCheckpoint, ArtifactStoreOneItemFootprint, ArtifactStoreOneItemGrant};
use semio_os_store_command::HistoryLane;
use semio_os_store_one_item::LaneItemReceipt;
/// 🔄 Persistent store-side operation phases. Publication and ACK are distinct turns; close
/// remains observable until the domain owner proves exact terminal emptiness.
use semio_os_store_one_item::ArtifactStoreOneItemPublicationPhase;
use semio_os_store_one_item_publication::ArtifactStoreOneItemLiveAuthority;
use semio_os_store_one_item_publication::ArtifactStoreOneItemPrepared;
use semio_os_store_one_item_publication::ArtifactStoreOneItemPreparationRequest;
use semio_os_store_one_item_publication::ArtifactStoreOneItemPreparation;
use semio_os_store_one_item_publication::ArtifactStoreBatchSource;
pub use semio_os_store_one_item_publication::lifted_publication::{MemberStoreOneItemWire, MemberStoreOneItemWirePreparationFactory, MemberStoreOneItemWireRequest};






/// 🪪 Erased retained publication; only its exact member may advance the typed candidate.
pub trait ErasedMemberStoreOneItemPublication: Send {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
    fn phase(&self) -> ArtifactStoreOneItemPublicationPhase;
    fn progress(&self) -> ArtifactStoreOneItemCheckpoint;
    fn prepared_edit_id(&self) -> Option<&str>;
    fn admit_original_origins(&mut self, origins:&mut Option<std::collections::VecDeque<protocol::MutationOrigin>>, grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>;
    fn prepared_operation_count(&self, inverse: bool) -> Option<usize>;
    fn prepared_operation(&self, inverse: bool, index: usize) -> Option<&dyn std::any::Any>;
    fn prepared_operation_metadata(&self, index: usize) -> Option<&MutationMeta>;
    /// 🪪️ Borrows the same actor selected for the outgoing envelope while the prepared edit is owned.
    fn prepared_operation_envelope_actor(&self, index: usize) -> Option<&str>;
    fn prepared_operation_schema_parts(&self, index: usize) -> Option<(&str, &str)>;
    fn prepared_operation_wire_source(&self, inverse: bool, index: usize) -> Option<ArtifactPreparedOperationSource<'_>>;
    fn next_group_byte_demand(&self) -> usize;
    fn retirement_demands(&self, maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, ValueError>;
    fn fault(&self) -> Option<&str>;
    fn preparation_refusal(&self) -> Option<&ValueError>;
    fn requires_receiving_close(&self)->bool;
    fn receiving_close_demand(&self,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>;
    fn pending_receiving_recovery(&mut self)->Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>>;
    fn close_receiving_native(&mut self,control:&mut NativeRetirementDecodeControl<'_, '_>,body:usize,grant:RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,semio_framework_value::OriginalReceivingPrimary>;
    fn receiving_preparation_refusal(&self) -> Option<&semio_framework_value::OriginalReceivingPrimary>;
    fn retry(&mut self) -> bool;
    fn acknowledge(&mut self) -> bool;
    fn begin_close(&mut self);
    fn close_original_step(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,semio_framework_value::RetirementPollExit>;
    fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit>;
    fn terminal_is_empty(&self) -> bool;
}

pub struct MemberStoreOneItemPublication<P, Mutation> {
    pub member: Option<SnapshotReadRegistryAliasRetirement>,
    pub publication: ArtifactStoreBatchPublication<P, Mutation>,
    pub group_history: Option<ArtifactStoreHistoryCommitReservation>,
    pub group_displaced: Option<ArtifactStoreDisplacedOwnerReservation>,
}

fn prepared_envelope_actor<Op>(edit: &Edit<Op>, index: usize) -> Option<&str> {
    edit.forwards.get(index)?;
    edit.mutation_meta.get(index)?.author_id.as_ref().map(|author| author.0.as_str()).or_else(|| edit.actor.as_deref())
}

impl<P: Send + Sync + 'static, Mutation: semio_os_spr::Mutation<P> + Send + 'static> ErasedMemberStoreOneItemPublication for MemberStoreOneItemPublication<P, Mutation> {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn phase(&self) -> ArtifactStoreOneItemPublicationPhase {
        self.publication.phase()
    }

    fn progress(&self) -> ArtifactStoreOneItemCheckpoint {
        self.publication.progress()
    }

    fn admit_original_origins(&mut self, origins:&mut Option<std::collections::VecDeque<protocol::MutationOrigin>>, grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{self.publication.admit_original_origins(origins,grant)}
    fn prepared_edit_id(&self) -> Option<&str> { self.publication.stage.as_ref()?.edit.as_ref().map(|edit| edit.id.as_str()) }
    fn prepared_operation_count(&self, inverse: bool) -> Option<usize> { self.publication.stage.as_ref()?.edit.as_ref().map(|edit| if inverse { edit.inverse.len() } else { edit.forwards.len() }) }
    fn prepared_operation(&self, inverse: bool, index: usize) -> Option<&dyn std::any::Any> {
        let stage = self.publication.stage.as_ref()?;
        if inverse { stage.edit.as_ref()?.inverse.get(index).map(|mutation| mutation as &dyn std::any::Any) } else { stage.edit.as_ref()?.forwards.get(index).map(|mutation| mutation as &dyn std::any::Any) }
    }
    fn prepared_operation_metadata(&self, index: usize) -> Option<&MutationMeta> { self.publication.stage.as_ref()?.edit.as_ref()?.mutation_meta.get(index) }
    fn prepared_operation_envelope_actor(&self, index: usize) -> Option<&str> {
        prepared_envelope_actor(self.publication.stage.as_ref()?.edit.as_ref()?, index)
    }
    fn prepared_operation_schema_parts(&self, index: usize) -> Option<(&str, &str)> {
        if self.publication.close_started || self.publication.published || self.publication.fault.is_some() { return None; }
        let mutation = self.publication.stage.as_ref()?.edit.as_ref()?.forwards.get(index)?;
        self.publication.source.as_ref()?.operation_schema_parts(mutation)
    }
    fn prepared_operation_wire_source(&self, inverse: bool, index: usize) -> Option<ArtifactPreparedOperationSource<'_>> {
        if self.publication.close_started || self.publication.published || self.publication.fault.is_some() { return None; }
        let stage = self.publication.stage.as_ref()?;
        let mutation = if inverse { stage.edit.as_ref()?.inverse.get(index)? } else { stage.edit.as_ref()?.forwards.get(index)? };
        self.publication.source.as_ref()?.operation_wire_source(mutation)
    }

    fn next_group_byte_demand(&self) -> usize { self.publication.next_group_byte_demand() }
    fn retirement_demands(&self, maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        if self.group_history.is_some() || self.group_displaced.is_some() { return Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() }); }
        if !self.publication.terminal_is_empty() { let mut demand = self.publication.retirement_demands(maximum_copy_bytes)?; demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "member publication retirement depth overflow"))?; return Ok(demand); }
        snapshot_registry_alias_demands(&self.member)
    }

    fn fault(&self) -> Option<&str> { self.publication.fault() }
    fn preparation_refusal(&self) -> Option<&ValueError> { self.publication.preparation_refusal() }
    fn requires_receiving_close(&self)->bool{
        if self.publication.preparation.as_ref().is_some_and(|owner|owner.has_pending_receiving_recovery()){return true}
        self.publication.receiving_fault.is_some()||self.publication.receiving_fault_effect.has_pending_recovery()
    }
    fn receiving_close_demand(&self,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{
        if let Some(demand)=self.publication.receiving_fault_effect.pending_demand(){return Ok(demand)}
        if let Some(owner)=self.publication.preparation.as_ref().filter(|owner|owner.has_pending_receiving_recovery()){
            if let Some(demand)=owner.pending_receiving_demand(){return Ok(demand)}
            return Ok(semio_framework_value::RetirementDemand{copy_bytes:owner.next_close_copy_byte_demand()?,capacity_bytes:owner.next_close_capacity_byte_demand(body)?,release_bytes:owner.next_close_release_byte_demand()?,depth:owner.next_close_depth_demand()?})
        }
        self.publication.receiving_fault_demands(body)
    }
    fn pending_receiving_recovery(&mut self)->Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>>{
        use semio_framework_value::native_decoding::construction::NativeRecoveryLoan;
        if self.publication.receiving_fault_effect.has_pending_recovery(){return self.publication.receiving_fault_effect.pending_recovery().map(NativeRecoveryLoan::retirement)}
        self.publication.preparation.as_mut().and_then(|owner|owner.pending_receiving_recovery())
    }
    fn close_receiving_native(&mut self,control:&mut NativeRetirementDecodeControl<'_, '_>,body:usize,grant:RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,semio_framework_value::OriginalReceivingPrimary>{
        if self.publication.preparation.as_mut().is_some_and(|owner|owner.has_pending_receiving_recovery()){return self.publication.preparation.as_mut().expect("checked original preparation").finish_receiving_recovery(body,control)}
        self.publication.close_receiving_fault_native(control,body,grant)
    }
    fn receiving_preparation_refusal(&self) -> Option<&semio_framework_value::OriginalReceivingPrimary> { self.publication.receiving_preparation_refusal() }

    fn retry(&mut self) -> bool {
        self.publication.retry()
    }

    fn acknowledge(&mut self) -> bool {
        self.publication.acknowledge()
    }

    fn begin_close(&mut self) {
        self.publication.begin_close();
    }

    fn close_original_step(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,semio_framework_value::RetirementPollExit>{let grant=effect.grant();if self.group_history.is_some()||self.group_displaced.is_some()||grant.maximum_items==0{return Ok(RetainedCloneStep::Progress(Default::default()))}if !self.publication.terminal_is_empty(){let d=self.retirement_demands(grant.maximum_copy_bytes)?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Ok(RetainedCloneStep::Progress(Default::default()))}let child=RetainedCloneGrant{maximum_items:1,maximum_depth:grant.maximum_depth-1,..grant};return self.publication.close_original_step(original,&mut effect.nested(child)).map(|s|RetainedCloneStep::Progress(s.progress()))}let d=snapshot_registry_alias_demands(&self.member)?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Ok(RetainedCloneStep::Progress(Default::default()))}original.charge(d.capacity_bytes)?;semio_framework_value::RetirementPollExit::resume(snapshot_registry_alias_close_step(&mut self.member,effect))}
    fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit> {
        use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneStep};
        let grant = effect.grant();
        if self.group_history.is_some() || self.group_displaced.is_some() || grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !self.publication.terminal_is_empty() {
            if grant.maximum_depth < self.retirement_demands(grant.maximum_copy_bytes)?.depth { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "member publication exceeds admitted retirement depth").into()); }
            let child = RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth - 1, ..grant };
            return self.publication.close_step(&mut effect.nested(child)).map(|step| RetainedCloneStep::Progress(step.progress()));
        }
        semio_framework_value::RetirementPollExit::resume(snapshot_registry_alias_close_step(&mut self.member, effect))
    }

    fn terminal_is_empty(&self) -> bool {
        self.member.is_none() && self.publication.terminal_is_empty() && self.group_history.is_none() && self.group_displaced.is_none()
    }
}

impl<P, Mutation> Drop for MemberStoreOneItemPublication<P, Mutation> {
    fn drop(&mut self) {
        assert!(
            std::thread::panicking() || (self.member.is_none() && self.publication.terminal_is_empty() && self.group_history.is_none() && self.group_displaced.is_none()),
            "member publication reached Drop before exact member, reservation, and candidate retirement"
        );
    }
}

/// 🚫 Exact owners returned when the app has no retained factory, preflight rejects, or the
/// store's live base authority no longer matches. The whole admitted gesture comes back in the
/// order it was offered, so the caller can retry or retire it without reconstructing anything.
#[derive(Debug)]
pub struct ArtifactStoreBatchAdmissionRejected<Mutation> {
    pub reason: String,
    pub mutations: Vec<Mutation>,
}

impl<Mutation> ArtifactStoreBatchAdmissionRejected<Mutation> {
    pub fn into_owners(self) -> (String, Vec<Mutation>) {
        (self.reason, self.mutations)
    }
}

/// 🔗️ Store-owned identity of the last accepted immutable candidate in one batch.
#[derive(Default)]
pub struct ArtifactStoreAcceptedLineage { last: Option<usize>, count: usize, finalized: bool }

impl ArtifactStoreAcceptedLineage {
    /// 🪞️ Accepts one successor only while the exact predecessor and its original read remain held.
    pub fn accept<P>(&mut self, base: Option<&P>, previous: Option<&Arc<P>>, next: &Arc<P>, folded: usize) -> bool {
        if self.finalized || self.count != folded || self.last != previous.map(|root| Arc::as_ptr(root) as usize) || matches!((base, previous), (Some(base), Some(root)) if !std::ptr::eq(base, root.as_ref())) { return false; }
        let Some(count) = self.count.checked_add(1) else { return false; };
        self.last = Some(Arc::as_ptr(next) as usize);
        self.count = count;
        true
    }

    /// 🔒️ Requires the final candidate to be the last successor this batch accepted.
    pub fn matches<P>(&self, post: Option<&Arc<P>>, count: usize) -> bool {
        self.count == count && self.last.is_some() && self.last == post.map(|root| Arc::as_ptr(root) as usize)
    }

    /// 🔐️ Finalizes the exact accepted root once before cursor preparation.
    pub fn finalize<P>(&mut self, post: Option<&Arc<P>>, count: usize) -> bool {
        if self.finalized || !self.matches(post, count) { return false; }
        self.finalized = true;
        true
    }

    /// ✅️ Checks the finalized root immediately before publication preflight.
    pub fn finalized<P>(&self, post: Option<&Arc<P>>, count: usize) -> bool { self.finalized && self.matches(post, count) }
}

/// 🧾️ One gesture's staged edit. Every admitted mutation is folded into these exact owners against
/// the running post root, so the whole gesture commits as ONE `Edit` in ONE history ledger slot and
/// is ONE undo step. It carries its own retirement authority: a cancelled batch retires the staged
/// forwards, inverses, metadata and post root one owner per bounded turn.
pub struct ArtifactStoreBatchStage<P, Mutation> {
    pub accepted_lineage: ArtifactStoreAcceptedLineage,
    pub diagnostics: semio_os_store_one_item_publication::diagnostics::ArtifactStoreDiagnosticStage,
    pub diagnostic_row: usize,
    pub handoff_ids: [Option<semio_framework_value::paged::PagedUtf8<{usize::MAX}>>; 2],
    pub handoff_cursors: [Option<semio_framework_value::paged::PagedUtf8AppendCursor>; 2],
    pub unit_flags: Vec<(usize, bool)>,
    pub folding: Option<Box<ArtifactStorePreparedRetirement<P, Mutation>>>,
    pub fold_phase: u8,
    pub digest_owner: Option<Box<dyn ArtifactStoreBatchDigest<Mutation>>>,
    pub digest_complete: bool,
    pub commit_metadata:Option<member_group::BatchCommitMetadata>,
    pub displaced_report:Option<semio_os_store_ledger::ArtifactStorePendingReportRetirement>,
    pub message_owner: Option<Box<dyn ArtifactStoreBatchMessage<Mutation>>>,
    pub message: Option<semio_os_store_one_item_publication::batch_digest::OriginalCausalMessageBytes>,
    pub message_complete: bool,
    pub observed_position: Option<usize>,
    pub observed_source: Option<semio_os_vcs::ArtifactHistoryKey>,
    pub observed_complete: bool,
    pub seed_owner: Option<protocol::causal::original_seeds::OriginalMutationDagSeeds>,
    pub seed_pending: Option<protocol::MutationId>,
    pub seed_retiring: Option<semio_framework_value::retirement::controlled::ControlledRetirement<String>>,
    pub seed_index: usize,
    pub edit: Option<Box<Edit<Mutation>>>,
    pub pending_edit: Option<Edit<Mutation>>,
    pub post: Option<Arc<P>>,
    /// 🍂️ The intermediate post roots later folds replaced, never published, each held until the reads lent from it have returned.
    pub superseded: Vec<Arc<P>>,
    pub superseded_scan: usize,
    pub superseded_pending: bool,
    pub superseded_final: Option<usize>,
    pub next_clock: HybridLogicalTimestamp,
    pub local_actor: Option<semio_framework_value::paged::PagedUtf8<{usize::MAX}>>,
    pub applied_edit_id: String,
    pub tail_edit_id: String,
    pub digest: [u8; 32],
    pub folded: usize,
    pub completed_items: u32,
    pub completed_bytes: u64,
    pub mutation_retirement: Option<Arc<dyn ArtifactOwnedValueRetirementFactory<Mutation>>>,
    pub snapshot_retirement: Option<Arc<dyn SnapshotRetirementFactory<P>>>,
    pub retiring: Option<Box<dyn ErasedSnapshotRetirement>>,
    pub factory_close: [Option<semio_framework_value::FactoryAuthority>; 2],
}

impl<P, Mutation> ArtifactStoreBatchStage<P, Mutation> {
    pub fn checkpoint(&self) -> ArtifactStoreOneItemCheckpoint {
        ArtifactStoreOneItemCheckpoint { cursor: self.folded as u32, completed_items: self.completed_items, completed_bytes: self.completed_bytes, digest: self.digest }
    }

    pub fn retirement_demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, ValueError>
    where P: Send + Sync + 'static, Mutation: Send + 'static,
    {
        use semio_framework_value::RetirementDemand;
        let nested = |mut demand: RetirementDemand| -> Result<RetirementDemand, ValueError> { demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "batch stage depth overflow"))?; Ok(demand) };
        if self.holds_store_custody(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"original batch metadata and causal custody require the original Store batch abort port"));}
        if !self.diagnostics.terminal_is_empty() { return nested(self.diagnostics.close_demands(body)?); }
        if let Some(owner)=self.displaced_report.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of_val(&self.displaced_report),depth:1,..Default::default()})}else{nested(owner.next_demand(body)?)};}
        if let Some(owner) = self.retiring.as_ref() { return nested(artifact_retirement_box_demands(owner, body)?); }
        if let Some(owner) = self.handoff_cursors.iter().find_map(Option::as_ref) { if !owner.close_started(){return Ok(RetirementDemand{copy_bytes:2*size_of::<bool>(),depth:1,..Default::default()})}if owner.terminal_is_empty(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<semio_framework_value::paged::PagedUtf8AppendCursor>>(),depth:1,..Default::default()})}return nested(owner.next_demand(body)?); }
        if self.handoff_ids.iter().any(Option::is_some) { return Ok(RetirementDemand { copy_bytes: size_of_val(&self.handoff_ids), capacity_bytes: semio_framework_value::retirement::owned_retirement_birth_bytes::<(Option<semio_framework_value::paged::PagedUtf8<{usize::MAX}>>, Option<semio_framework_value::paged::PagedUtf8<{usize::MAX}>>)>(), depth: 2, ..Default::default() }); }
        if let Some(owner) = self.retiring.as_ref() { return nested(artifact_retirement_box_demands(owner, body)?); }
        if self.message_owner.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Box<dyn ArtifactStoreBatchMessage<Mutation>>>(),depth:1,..Default::default()});}
        if self.message.is_some(){return Ok(RetirementDemand{capacity_bytes:semio_framework_value::retirement::owned_retirement_birth_bytes::<semio_os_store_one_item_publication::batch_digest::OriginalCausalMessageBytes>(),depth:2,..Default::default()});}
        if self.digest_owner.is_some() { return Ok(RetirementDemand { copy_bytes: size_of::<Box<dyn ArtifactStoreBatchDigest<Mutation>>>(), depth: 1, ..Default::default() }); }
        if self.folding.is_some() { return Ok(RetirementDemand { copy_bytes: size_of::<Box<ArtifactStorePreparedRetirement<P, Mutation>>>(), depth: 1, ..Default::default() }); }
        if self.edit.is_some() { return Ok(RetirementDemand { copy_bytes:size_of::<Edit<Mutation>>(), release_bytes: size_of::<Edit<Mutation>>(), depth: 1, ..Default::default() }); }
        if self.pending_edit.is_some() { return Ok(RetirementDemand { capacity_bytes: size_of::<ArtifactStoreDecodedEditRetirement<Mutation>>(), depth: 2, ..Default::default() }); }
        if self.unit_flags.capacity() != 0 { return Ok(RetirementDemand { release_bytes: self.unit_flags.capacity().checked_mul(size_of::<(usize, bool)>()).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "batch flags layout overflow"))?, depth: 1, ..Default::default() }); }
        if !self.superseded.is_empty() { return Ok(semio_framework_value::factory::ArcRootRetirement::<P>::admission_demand()); }
        if self.superseded.capacity() != 0 { return Ok(RetirementDemand { release_bytes: self.superseded.capacity().checked_mul(size_of::<Arc<P>>()).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "batch superseded roots layout overflow"))?, depth: 1, ..Default::default() }); }
        if self.post.is_some() { if self.snapshot_retirement.is_none() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "batch stage lacks original snapshot factory")); } return Ok(semio_framework_value::factory::ArcRootRetirement::<P>::original_admission_demands(&self.post)); }
        if let Some(value) = [&self.applied_edit_id, &self.tail_edit_id].into_iter().find(|value| value.capacity() != 0) { return Ok(RetirementDemand { release_bytes: value.capacity(), depth: 1, ..Default::default() }); }
        if self.local_actor.is_some() { return Ok(RetirementDemand { capacity_bytes: semio_framework_value::retirement::owned_retirement_birth_bytes::<semio_framework_value::paged::PagedUtf8<{usize::MAX}>>(), depth: 2, ..Default::default() }); }
        if self.mutation_retirement.is_some() || self.snapshot_retirement.is_some() { return Ok(RetirementDemand { copy_bytes: size_of::<Arc<dyn semio_framework_value::FactoryRetirement>>(), depth: 1, ..Default::default() }); }
        if let Some(factory) = self.factory_close.iter().find_map(Option::as_ref) { return nested(factory.demands(body)?); }
        Ok(Default::default())
    }
    /// 🎟️ Quotes the selected stage retirement action without replacing any resident owner.
    pub fn next_close_work(&self, body: usize) -> Result<u64, ValueError>
    where P: Send + Sync + 'static, Mutation: Send + 'static,
    {
        use semio_framework_value::ErasedSnapshotRetirement as _;
        let unsupported=|message| ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,message);
        if self.holds_store_custody(){return Err(unsupported("batch stage retains original Store custody"))}
        self.retirement_demands(body)?;
        if !self.diagnostics.terminal_is_empty(){return Err(unsupported("diagnostic stage has no selected child Work quote"))}
        if let Some(owner)=self.displaced_report.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{Err(unsupported("pending report has no selected child Work quote"))}}
        if let Some(owner)=self.retiring.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body).map(|work|work.max(1))}}
        if let Some(owner)=self.handoff_cursors.iter().find_map(Option::as_ref){return if !owner.close_started()||owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body).map(|work|work.max(1))}}
        if self.handoff_ids.iter().any(Option::is_some){return Err(unsupported("handoff pair moves before its child admission records Work"))}
        if self.message_owner.is_some()||self.digest_owner.is_some(){return Err(unsupported("batch producer begin_close has no selected Work quote"))}
        if self.message.is_some()||self.folding.is_some()||self.edit.is_some()||self.pending_edit.is_some()||self.unit_flags.capacity()!=0||self.superseded.capacity()!=0||self.post.is_some()||self.applied_edit_id.capacity()!=0||self.tail_edit_id.capacity()!=0||self.local_actor.is_some()||self.mutation_retirement.is_some()||self.snapshot_retirement.is_some(){return Ok(1)}
        if let Some(factory)=self.factory_close.iter().find_map(Option::as_ref){return if factory.terminal_is_empty(){Ok(1)}else{factory.next_computational_work(body)}}
        Ok(0)
    }
    pub fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit>
    where P: Send + Sync + 'static, Mutation: Send + 'static,
    {
        use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneStep, RetainedCloneProgress};
        let grant = effect.grant();
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let demand = self.retirement_demands(grant.maximum_copy_bytes)?;
        if grant.maximum_depth < demand.depth { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "batch stage exceeds admitted depth").into()); }
        if demand.copy_bytes > grant.maximum_copy_bytes || demand.capacity_bytes > grant.maximum_capacity_bytes || demand.release_bytes > grant.maximum_release_bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let child = RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth - 1, ..grant };
        macro_rules! paid_inline { () => { if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); } }; }
        if !self.diagnostics.terminal_is_empty() { self.diagnostics.begin_close(); return self.diagnostics.close_step(&mut effect.nested(child)).map(|step| RetainedCloneStep::Progress(step.progress())).map_err(Into::into); }
        if let Some(owner)=self.displaced_report.as_mut(){if !owner.terminal_is_empty(){return semio_framework_value::RetirementPollExit::resume(owner.close_step(effect.grant().maximum_copy_bytes, &mut effect.nested(child))).map(|step|RetainedCloneStep::Progress(step.progress()))}paid_inline!();self.displaced_report=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
        if self.retiring.is_some() { return semio_framework_value::RetirementPollExit::resume(artifact_retirement_box_close_step(&mut self.retiring, effect.grant().maximum_copy_bytes, &mut effect.nested(child))).map(|step| RetainedCloneStep::Progress(step.progress())); }
        if let Some(slot) = self.handoff_cursors.iter_mut().find(|slot| slot.is_some()) { let Some(owner)=slot.as_mut() else { return Err(semio_framework_value::ValueError::invariant("handoff cursor slot is absent").into()); }; if !owner.close_started(){paid_inline!();owner.begin_close();return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}if owner.terminal_is_empty(){paid_inline!();*slot=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}let step=semio_framework_value::RetirementPollExit::resume(owner.close_step(effect.grant().maximum_copy_bytes, &mut effect.nested(child)))?;return Ok(RetainedCloneStep::Progress(step.progress())); }
        if self.handoff_ids.iter().any(Option::is_some) { let [a,b]=std::mem::take(&mut self.handoff_ids); let mut pair=Some((a,b)); let turn=semio_framework_value::retirement::admit_owned_retirement(&mut pair,&mut effect.nested(child)); if let Some((a,b))=pair { self.handoff_ids=[a,b]; } return match turn.result?{ Some((owner,receipt))=>{self.retiring=Some(owner);Ok(RetainedCloneStep::Progress(receipt))}, None=>Ok(RetainedCloneStep::Progress(Default::default())) }; }
        if self.retiring.is_some() { return semio_framework_value::RetirementPollExit::resume(artifact_retirement_box_close_step(&mut self.retiring, effect.grant().maximum_copy_bytes, &mut effect.nested(child))).map(|step| RetainedCloneStep::Progress(step.progress())); }
        if self.message_owner.is_some(){paid_inline!();let mut original=self.message_owner.take().unwrap();original.begin_close();self.retiring=Some(original);return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
        if self.message.is_some(){let turn=semio_framework_value::retirement::admit_owned_retirement(&mut self.message,&mut effect.nested(child));return match turn.result?{Some((owner,p))=>{self.retiring=Some(owner);Ok(RetainedCloneStep::Progress(p))},None=>Ok(RetainedCloneStep::Progress(Default::default()))};}
        if self.digest_owner.is_some(){paid_inline!();let mut original=self.digest_owner.take().unwrap();original.begin_close();self.retiring=Some(original);return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
        if self.folding.is_some() { paid_inline!(); let original=self.folding.take().unwrap(); self.retiring = Some(original); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })); }
        if self.edit.is_some() {
            paid_inline!();
            let original = self.edit.take().expect("observed original staged edit");
            self.pending_edit = Some(*original);
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes:demand.copy_bytes,released_bytes: demand.release_bytes, ..Default::default() }));
        }
        if self.pending_edit.is_some() {
            paid_inline!();
            let edit=self.pending_edit.take().unwrap();
            let factory = self.mutation_retirement.as_ref().ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "batch stage lacks original mutation factory"));
            let factory = match factory { Ok(factory) => factory, Err(error) => { self.pending_edit = Some(edit); return Err(error.into()); } };
            return match admit_artifact_retirement(edit, child, |edit| ArtifactStoreDecodedEditRetirement::new(edit, factory.clone())) {
                Ok((owner, progress)) => { self.retiring = Some(owner); Ok(RetainedCloneStep::Progress(progress)) },
                Err((error, original)) => { self.pending_edit = Some(original); Err(error.into()) },
            };
        }
        if self.unit_flags.capacity() != 0 { paid_inline!(); self.unit_flags = Vec::new(); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..Default::default() })); }
        if let Some(root) = self.superseded.pop() {
            let (mut root, mut issuer) = (Some(root), self.snapshot_retirement.clone());
            let turn = semio_framework_value::factory::ArcRootRetirement::admit_snapshot(&mut root, &mut issuer, &mut self.retiring, &mut effect.nested(child));
            self.superseded.extend(root);
            return Ok(RetainedCloneStep::Progress(semio_framework_value::RetirementPollExit::resume(turn)?.progress()));
        }
        if self.superseded.capacity() != 0 { paid_inline!(); self.superseded = Vec::new(); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..Default::default() })); }
        if self.post.is_some() {
            let step = semio_framework_value::RetirementPollExit::resume(semio_framework_value::factory::ArcRootRetirement::admit_snapshot(&mut self.post, &mut self.snapshot_retirement, &mut self.retiring, &mut effect.nested(child)))?;
            let progress = step.progress();
            if !progress.fits(child) || progress.retained_capacity_bytes != demand.capacity_bytes { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "batch stage constructor changed its receipt").into()); }
            return Ok(RetainedCloneStep::Progress(progress));
        }
        if let Some(value) = [&mut self.applied_edit_id, &mut self.tail_edit_id].into_iter().find(|value| value.capacity() != 0) { paid_inline!(); *value = String::new(); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..Default::default() })); }
        if self.local_actor.is_some(){let turn=semio_framework_value::retirement::admit_owned_retirement(&mut self.local_actor,&mut effect.nested(child));return match turn.result?{Some((owner,receipt))=>{self.retiring=Some(owner);Ok(RetainedCloneStep::Progress(receipt))},None=>Ok(RetainedCloneStep::Progress(Default::default()))};}
        if self.mutation_retirement.is_some() { paid_inline!(); let factory=self.mutation_retirement.take().unwrap(); let factory: Arc<dyn semio_framework_value::FactoryRetirement> = factory; self.factory_close[0] = Some(semio_framework_value::FactoryAuthority::new(factory)); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })); }
        if self.snapshot_retirement.is_some() { paid_inline!(); let factory=self.snapshot_retirement.take().unwrap(); let factory: Arc<dyn semio_framework_value::FactoryRetirement> = factory; self.factory_close[1] = Some(semio_framework_value::FactoryAuthority::new(factory)); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })); }
        if let Some(slot) = self.factory_close.iter_mut().find(|slot| slot.is_some()) { let Some(factory)=slot.as_mut() else { return Err(semio_framework_value::ValueError::invariant("original factory close slot is absent").into()); }; if factory.terminal_is_empty(){paid_inline!();*slot=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}));} let step = semio_framework_value::RetirementPollExit::resume(factory.step(effect.grant().maximum_copy_bytes, &mut effect.nested(child)))?; let step = semio_framework_value::retained_clone::admit_retained_clone_close(child, step, factory.terminal_is_empty(), "batch stage factory")?; if factory.terminal_is_empty() { *slot = None; } return Ok(if self.terminal_is_empty() { RetainedCloneStep::Complete(step.progress()) } else { RetainedCloneStep::Progress(step.progress()) }); }
        Ok(RetainedCloneStep::Complete(Default::default()))
    }
    /// 🏛️ Whether this stage still holds commit metadata or a causal seed suffix that only its issuing Store can return (`ArtifactStore::prepare_apply_batch_close`); the generic teardown refuses it until then.
    pub fn holds_store_custody(&self) -> bool { self.commit_metadata.is_some()||self.seed_owner.is_some()||self.seed_pending.is_some()||self.seed_retiring.is_some() }
    pub fn terminal_is_empty(&self) -> bool {
        self.diagnostics.terminal_is_empty() && self.handoff_ids.iter().all(Option::is_none) && self.handoff_cursors.iter().all(Option::is_none) && self.digest_owner.is_none() && self.message_owner.is_none() && self.message.is_none() && self.commit_metadata.is_none() && self.displaced_report.is_none() && self.seed_owner.is_none() && self.seed_pending.is_none() && self.seed_retiring.is_none() && self.folding.is_none() && self.edit.is_none() && self.pending_edit.is_none() && self.retiring.is_none() && self.superseded.capacity() == 0 && self.post.is_none() && self.unit_flags.capacity() == 0 && self.applied_edit_id.capacity() == 0 && self.tail_edit_id.capacity() == 0 && self.local_actor.is_none() && self.mutation_retirement.is_none() && self.snapshot_retirement.is_none() && self.factory_close.iter().all(Option::is_none)
    }
}

/// 📬️ Retained batched publication authority: ONE user gesture, N admitted mutations, ONE staged
/// `Edit`, ONE history ledger slot, ONE undo step. Each turn folds at most one mutation — the
/// single-mutation case is simply the N = 1 batch. It never calls `apply_one`, `apply_command`,
/// `replay_mutations`, `pump`, or `flush_outbound`.
pub struct ArtifactStoreBatchPublication<P, Mutation> {
    pub original_registry: std::mem::ManuallyDrop<Option<semio_framework_value_snapshot_read::SnapshotReadRegistryHandle>>,
    /// ♻️ Holds a returned read during preparation or the registry alias during terminal close.
    pub registry_retirement: Option<Box<dyn ErasedSnapshotRetirement>>,
    pub caller_generation: Option<semio_framework_job::Generation>,
    pub caller_binding: Option<[u8; 32]>,
    pub original_origins: std::mem::ManuallyDrop<Option<std::collections::VecDeque<protocol::MutationOrigin>>>,
    pub origins_retirement:semio_framework_value::retained_clone::RetainedCloneClose,
    pub operation: semio_framework_job::OperationId,
    pub expected_generation: u64,
    pub expected_revision: [u8; 32],
    pub lane: HistoryLane,
    pub footprint: ArtifactStoreOneItemFootprint,
    pub source_census_completed: u32,
    pub source_census_finished: bool,
    pub admitted_items: usize,
    pub authority: Option<Arc<ArtifactStoreOneItemLiveAuthority>>,
    pub authority_retirement: Option<Box<dyn ErasedSnapshotRetirement>>,
    pub source: Option<Box<dyn ArtifactStoreBatchSource<P, Mutation>>>,
    pub preparation: Option<Box<dyn ArtifactStoreOneItemPreparation<P, Mutation>>>,
    pub item_closing: bool,
    pub stage: Option<Box<ArtifactStoreBatchStage<P, Mutation>>>,
    pub group_preparation: Option<member_group::MemberGroupPreparation>,
    pub retained_checkpoint: ArtifactStoreOneItemCheckpoint,
    pub receipt: Option<LaneItemReceipt>,
    pub attempts: u8,
    pub published: bool,
    pub cancel_requested: bool,
    pub close_started: bool,
    pub fault: Option<ValueError>,
    pub receiving_fault: std::mem::ManuallyDrop<Option<semio_framework_value::OriginalReceivingPrimary>>,
    pub receiving_fault_close: semio_framework_value::retained_clone::RetainedCloneClose,
    pub receiving_fault_effect: semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
    pub refused_base: Option<SnapshotRead<P>>,
    pub refused_authority: Option<Arc<ArtifactStoreOneItemLiveAuthority>>,
    pub refused_issuers: [Option<semio_framework_value::FactoryAuthority>; 2],
    pub phase: ArtifactStoreOneItemPublicationPhase,
    pub verb: Option<String>,
    pub transaction: std::mem::ManuallyDrop<Option<protocol::TransactionRef>>,
    pub transaction_close: Option<semio_framework_value::retirement::controlled::ControlledRetirement<protocol::TransactionRef>>,
    pub lane_insert: Option<protocol::HistoryFoldIndexInsert<String, HistoryLane>>,
    pub lane_close: Option<semio_framework_value::retirement::controlled::ControlledRetirement<String>>,
    pub lane_ready: bool,
    pub outbound: bool,
    pub announce_from: usize,
    pub announce_items: usize,
    pub transaction_open: bool,
    pub turn_work:u64,
}

fn admit_caller_generation(operation: semio_framework_job::OperationId, caller: &mut Option<semio_framework_job::Generation>, captured_binding: &mut Option<[u8; 32]>, open: bool, requested: semio_framework_job::OperationId, generation: semio_framework_job::Generation, binding: Option<[u8; 32]>, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
    if !open || operation != requested { return Err(ValueError::invariant("publication caller identity is not admissible")); }
    if let Some(current) = caller { return if *current == generation && *captured_binding == binding { Ok(Some(Default::default())) } else { Err(ValueError::invariant("publication caller identity changed")) }; }
    let demand = semio_framework_value::RetirementDemand { copy_bytes: size_of::<Option<semio_framework_job::Generation>>() + size_of::<Option<[u8; 32]>>(), depth: 1, ..Default::default() };
    if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Ok(None); }
    *caller = Some(generation);
    *captured_binding = binding;
    Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
}

impl<P, Mutation> ArtifactStoreBatchPublication<P, Mutation> {
    /// 🪪️ Admits the exact original caller generation before preparation begins.
    pub fn admit_caller_generation(&mut self, operation: semio_framework_job::OperationId, generation: semio_framework_job::Generation, binding: Option<[u8; 32]>, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let open = !self.published && !self.close_started && self.preparation.is_none() && self.stage.is_none() && self.phase == ArtifactStoreOneItemPublicationPhase::Preparing;
        admit_caller_generation(self.operation, &mut self.caller_generation, &mut self.caller_binding, open, operation, generation, binding, grant)
    }

    /// 🛟️ Reports a preparation whose original receiving frame must recover before any close step.
    pub fn pending_preparation_recovery(&self)->bool{self.preparation.as_ref().is_some_and(|owner|owner.has_pending_receiving_recovery())}
    /// 📏️ Quotes the pending preparation recovery from its retained frame, or from its next close demand.
    pub fn preparation_recovery_demand(&self,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{
        let owner=self.preparation.as_ref().filter(|owner|owner.has_pending_receiving_recovery()).ok_or_else(||ValueError::invariant("publication preparation has no pending receiving recovery"))?;
        if let Some(demand)=owner.pending_receiving_demand(){return Ok(demand)}
        Ok(semio_framework_value::RetirementDemand{copy_bytes:owner.next_close_copy_byte_demand()?,capacity_bytes:owner.next_close_capacity_byte_demand(body)?,release_bytes:owner.next_close_release_byte_demand()?,depth:owner.next_close_depth_demand()?})
    }
    /// 🧷️ Settles the pending preparation receiving frame through the original decoder before the owner closes.
    pub fn recover_preparation_native(&mut self,control:&mut NativeRetirementDecodeControl<'_, '_>,body:usize)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,semio_framework_value::OriginalReceivingPrimary>{
        match self.preparation.as_mut().filter(|owner|owner.has_pending_receiving_recovery()){
            Some(owner)=>owner.finish_receiving_recovery(body,control),
            None=>semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::invariant("publication preparation has no pending receiving recovery").into()),work:0},
        }
    }
    /// 🧾️ Pays and settles the actual failure owner through the same original decoder.
    pub fn close_receiving_fault_native(&mut self,control:&mut NativeRetirementDecodeControl<'_, '_>,body:usize,grant:RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,semio_framework_value::OriginalReceivingPrimary>{
        if self.receiving_fault_effect.phase()!=semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty{return control.finish_retirement_receiving(&mut self.receiving_fault_effect)}
        let demand=match self.receiving_fault_demands(body){Ok(demand)=>demand,Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}};
        let work=match self.receiving_fault_work(body){Ok(work)=>work,Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}};
        let fault=&mut self.receiving_fault;let close=&mut self.receiving_fault_close;
        let poll=control.receive_effect(demand,work,&mut self.receiving_fault_effect,|_,effect|{
            let mut effect=effect.nested(grant);
            if close.is_empty(){let turn=close.begin_granted(fault,&mut effect);semio_framework_value::RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into),work:turn.work}}
            else{match close.step_granted(effect.grant().maximum_copy_bytes, &mut effect){semio_framework_value::RetainedWorkPoll::Pending{work}=>semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work},semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn}}
        });
        match poll{
            Err(error)=>semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0},
            Ok(semio_framework_value::native_decoding::NativeReceivingEffectPoll::Pending{work})=>semio_framework_value::RetainedWorkOutcome{result:Ok(Default::default()),work},
            Ok(semio_framework_value::native_decoding::NativeReceivingEffectPoll::Complete(turn))=>semio_framework_value::RetainedWorkOutcome{result:turn.result.map(|step|step.progress()).map_err(|failure|{let mut receiving=failure.receiving;receiving.retirement_failure=failure.child;receiving.work_refusal=failure.work_refusal;receiving}),work:turn.work},
        }
    }
    /// ♻️ Quotes the owned original receiving failure without flattening its causes.
    pub fn receiving_fault_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{
        self.receiving_fault_close.next_owner_demands::<semio_framework_value::OriginalReceivingPrimary>(self.receiving_fault.is_some(),&None,body)
    }
    /// ⛽️ Selects the exact next original failure-retirement work.
    pub fn receiving_fault_work(&self,body:usize)->Result<u64,ValueError>{
        self.receiving_fault_close.next_owner_work::<semio_framework_value::OriginalReceivingPrimary>(self.receiving_fault.is_some(),&None,body)
    }
    /// 🧳️ Retires only this actual failure with the caller's grant, work and allocation marker.
    pub fn close_receiving_fault(&mut self,body:usize,maximum_work_units:u64,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{
        use semio_framework_value::{RetainedWorkOutcome,RetainedWorkPoll::Complete};
        let work=match self.receiving_fault_work(body){Ok(work)=>work,Err(error)=>return Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})};
        if work==0||work>maximum_work_units{return Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}
        if self.receiving_fault_close.is_empty(){let turn=self.receiving_fault_close.begin_granted(&mut self.receiving_fault,effect);return Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into),work:turn.work})}
        self.receiving_fault_close.step_granted(effect.grant().maximum_copy_bytes, effect)
    }

    /// ⛽️ Actual work of the latest original publication call; the next call clears it even when denied.
    pub fn last_turn_work(&self)->u64{self.turn_work}
    /// 🧷️ The same original decoder cleanup loan reaches wire preparation before every outer owner retires.
    pub fn close_original_step(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,semio_framework_value::RetirementPollExit>where P:Send+Sync+'static,Mutation:Send+'static{
     if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}if !self.close_started{return self.close_step(effect)}let grant=effect.grant();if self.group_preparation.is_some()||grant.maximum_items==0{return Ok(RetainedCloneStep::Progress(Default::default()))}let d=self.retirement_demands(grant.maximum_copy_bytes)?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Ok(RetainedCloneStep::Progress(Default::default()))}
     if self.original_origins.is_none()&&self.origins_retirement.is_empty()&&self.transaction_close.is_none()&&self.transaction.is_none()&&self.lane_close.is_none()&&self.lane_insert.is_none(){if let Some(owner)=self.preparation.as_mut(){if !owner.terminal_is_empty(){let child=RetainedCloneGrant{maximum_items:1,maximum_depth:grant.maximum_depth-1,..grant};let s=semio_framework_value::RetirementPollExit::resume(owner.close_original_step(original,&mut effect.nested(child)))?;let s=semio_framework_value::retained_clone::admit_retained_clone_close(child,s,owner.terminal_is_empty(),"original publication preparation")?;return Ok(RetainedCloneStep::Progress(s.progress()))}}}
     original.charge(d.capacity_bytes)?;self.close_step(effect)
    }
    /// 🧬️ Captures one original provenance row per mutation before any semantic candidate is admitted.
    pub fn admit_original_origins(&mut self,origins:&mut Option<std::collections::VecDeque<protocol::MutationOrigin>>,grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{
        let invalid=||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original publication provenance must precede semantic preparation and match every admitted mutation");
        if self.original_origins.is_some()||!self.origins_retirement.is_empty()||self.preparation.is_some()||self.stage.is_some()||self.close_started||self.published||origins.as_ref().is_none_or(|rows|rows.len()!=self.admitted_items){return Err(invalid())}
        let demand=semio_framework_value::RetirementDemand{copy_bytes:2*size_of::<Option<std::collections::VecDeque<protocol::MutationOrigin>>>(),depth:1,..Default::default()};
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(RetainedCloneStep::Progress(Default::default()))}
        *self.original_origins=origins.take();Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
    }

    /// 🎟️ Current private group copy or allocation demand, never accumulated credit.
    pub fn next_group_byte_demand(&self) -> usize { self.group_preparation.as_ref().map_or(1, |group| group.next_byte_demand()) }

    /// 📏️ Names every physical and logical close axis before transferring the next owner.
    pub fn retirement_demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, ValueError>
    where P: Send + Sync + 'static, Mutation: Send + 'static,
    {
        use semio_framework_value::RetirementDemand;
        let nested = |mut demand: RetirementDemand| -> Result<RetirementDemand, ValueError> { demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "publication depth overflow"))?; Ok(demand) };
        if self.original_origins.is_some()||!self.origins_retirement.is_empty(){return self.origins_retirement.next_owner_demands::<std::collections::VecDeque<protocol::MutationOrigin>>(self.original_origins.is_some(),&None,body)}
        if let Some(owner)=self.transaction_close.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<protocol::TransactionRef>>>(),depth:1,..Default::default()})}else{owner.next_demand(body)};}
        if self.transaction.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<protocol::TransactionRef>>()+size_of::<semio_framework_value::retirement::controlled::ControlledRetirement<protocol::TransactionRef>>(),depth:1,..Default::default()});}
        if let Some(owner)=self.lane_close.as_ref(){return if owner.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<String>>>(),depth:1,..Default::default()})}else{owner.next_demand(body)};}
        if self.lane_insert.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<protocol::HistoryFoldIndexInsert<String,HistoryLane>>()+size_of::<Option<protocol::HistoryFoldIndexInsert<String,HistoryLane>>>()+size_of::<semio_framework_value::retirement::controlled::ControlledRetirement<String>>(),depth:1,..Default::default()});}
        if let Some(group) = self.group_preparation.as_ref() { return group.retirement_demands(); }
        if let Some(owner) = self.preparation.as_ref() {
            return if owner.terminal_is_empty() { Ok(RetirementDemand { release_bytes: size_of_val(owner.as_ref()), depth: 1, ..Default::default() }) } else { nested(RetirementDemand { copy_bytes: owner.next_close_copy_byte_demand()?, capacity_bytes: owner.next_close_capacity_byte_demand(body)?, release_bytes: owner.next_close_release_byte_demand()?, depth: owner.next_close_depth_demand()? }) };
        }
        if let Some(source) = self.source.as_ref() { return if source.terminal_is_empty() { Ok(RetirementDemand { release_bytes: size_of_val(source.as_ref()), depth: 1, ..Default::default() }) } else { nested(source.retirement_demands(body)?) }; }
        if let Some(stage) = self.stage.as_ref() { return if stage.terminal_is_empty() { Ok(RetirementDemand { release_bytes: size_of::<ArtifactStoreBatchStage<P, Mutation>>(), depth: 1, ..Default::default() }) } else { nested(stage.retirement_demands(body)?) }; }
        if let Some(verb) = self.verb.as_ref() { return Ok(RetirementDemand { release_bytes: verb.capacity(), depth: 1, ..Default::default() }); }
        if self.receipt.is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
        if let Some(owner) = self.authority_retirement.as_ref() { return nested(artifact_retirement_box_demands(owner, body)?); }
        if self.refused_base.is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
        if let Some(authority) = self.refused_authority.as_ref() { let birth = authority.retirement_birth_demand(); return nested(RetirementDemand { capacity_bytes: birth.capacity_bytes, depth: birth.depth, ..Default::default() }); }
        if let Some(issuer) = self.refused_issuers.iter().find_map(Option::as_ref) { return nested(issuer.demands(body)?); }
        if let Some(authority) = self.authority.as_ref() { let birth = authority.retirement_birth_demand(); return nested(RetirementDemand { capacity_bytes: birth.capacity_bytes, depth: birth.depth, ..Default::default() }); }
        if self.receiving_fault.is_some()||!self.receiving_fault_close.is_empty(){return self.receiving_fault_demands(body);}
        if let Some(fault) = self.fault.as_ref() { let release_bytes=match &fault.message{std::borrow::Cow::Borrowed(_)=>0,std::borrow::Cow::Owned(text)=>text.capacity()};return Ok(RetirementDemand { release_bytes, depth: 1, ..Default::default() }); }
        if let Some(owner)=self.registry_retirement.as_ref(){return artifact_retirement_box_demands(owner,body);}
        if self.original_registry.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<SnapshotReadRegistryAliasRetirement>()+size_of::<Option<semio_framework_value_snapshot_read::snapshot_read_registry_handle::SnapshotReadRegistryHandle>>()+size_of::<Option<Box<dyn ErasedSnapshotRetirement>>>(),capacity_bytes:size_of::<SnapshotReadRegistryAliasRetirement>(),depth:1,..Default::default()});}
        Ok(RetirementDemand { copy_bytes: if self.terminal_is_empty() { 0 } else { size_of::<Option<semio_framework_job::Generation>>() + size_of::<Option<[u8; 32]>>() }, depth: usize::from(!self.terminal_is_empty()), ..Default::default() })
    }

    /// 🎟️ Quotes the exact selected publication retirement action.
    pub fn next_close_work(&self, body: usize) -> Result<u64, ValueError>
    where P: Send + Sync + 'static, Mutation: Send + 'static,
    {
        let unsupported=|message|ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,message);
        if self.terminal_is_empty(){return Ok(0)}
        if !self.close_started {return if self.preparation.is_some(){Err(unsupported("preparation close initiation has no selected Work quote"))}else{Ok(1)}}
        if self.group_preparation.is_some(){return Err(unsupported("group preparation requires its original Store abort port"))}
        if self.original_origins.is_some()||!self.origins_retirement.is_empty(){return self.origins_retirement.next_owner_work::<std::collections::VecDeque<protocol::MutationOrigin>>(self.original_origins.is_some(),&None,body)}
        if let Some(owner)=self.transaction_close.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body)}}
        if self.transaction.is_some(){return Ok(1)}
        if let Some(owner)=self.lane_close.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body)}}
        if let Some(owner)=self.lane_insert.as_ref(){return if owner.original().is_some(){Ok(1)}else{Err(unsupported("lane insertion has no original owner to return"))}}
        if let Some(owner)=self.preparation.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_close_work(body)}}
        if let Some(owner)=self.source.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_close_work(body)}}
        if let Some(owner)=self.stage.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_close_work(body)}}
        if self.verb.is_some()||self.receipt.is_some(){return Ok(1)}
        if let Some(owner)=self.authority_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body)}}
        if self.refused_base.is_some(){return Err(unsupported("snapshot registry return has no selected Work quote"))}
        if self.refused_authority.is_some(){return Ok(1)}
        if let Some(owner)=self.refused_issuers.iter().find_map(Option::as_ref){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body)}}
        if self.authority.is_some(){return Ok(1)}
        if self.receiving_fault.is_some()||!self.receiving_fault_close.is_empty(){return self.receiving_fault_work(body)}
        if self.fault.is_some(){return Ok(1)}
        if let Some(owner)=self.registry_retirement.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_computational_work(body)}}
        if self.original_registry.is_some(){return Ok(1)}
        Ok(1)
    }

    pub fn operation(&self) -> semio_framework_job::OperationId {
        self.operation
    }

    /// 📩️ Borrows the immutable accepted receipt without advancing or acknowledging its original publication.
    /// 🏛️ Whether the staged batch still holds Store-issued commit metadata or causal custody, which only the issuing Store's abort port returns before generic close.
    pub fn holds_store_custody(&self) -> bool { self.stage.as_ref().is_some_and(|stage| stage.holds_store_custody()) }
    pub fn accepted_receipt(&self)->Option<LaneItemReceipt>{if self.phase==ArtifactStoreOneItemPublicationPhase::AwaitingAck{self.receipt.as_ref().copied()}else{None}}

    pub fn phase(&self) -> ArtifactStoreOneItemPublicationPhase {
        self.phase
    }

    /// 🏷️ The id of the action or command this gesture publishes for, stamped on the gesture's new edit (an amend keeps
    /// the verb of the edit it extends). See [`semio_os_spr::command::Edit::verb`].
    pub fn set_verb(&mut self, verb: Option<String>) {
        self.verb = verb.filter(|value| !value.is_empty());
    }

    /// 🧾️ The committed tool transaction this gesture publishes for, stamped on every staged operation.
    pub fn transaction(&self) -> Option<&protocol::TransactionRef> {
        self.transaction.as_ref()
    }

    /// 🫙️ Keeps this gesture's tool transaction open after its operations land: they join the transaction's open edit (the
    /// first streamed gesture opens it) and nothing is announced until a closing gesture or `CommitTransaction` commits
    /// it. A closing gesture (the default) that carries the open transaction's ref appends to its edit and commits it.
    pub fn set_transaction_open(&mut self, open: bool) {
        self.transaction_open = open;
    }

    /// 🔢️ How many mutations this gesture admitted, and how many of them are already staged.
    pub fn admitted_items(&self) -> usize {
        self.admitted_items
    }

    pub fn staged_items(&self) -> usize {
        self.stage.as_ref().map_or(0, |stage| stage.folded)
    }

    /// 🎁️ Hands the staged gesture edit back as ONE sealed candidate so a group-atomic decision can
    /// linearize several stores' candidates before any of them becomes visible. Only the commit turn
    /// may call it, and the publication then owns nothing but its receipt lane.
    pub fn take_staged_prepared(&mut self, grant: RetainedCloneGrant, receiving: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<(Option<ArtifactStoreOneItemPrepared<P, Mutation>>,RetainedCloneProgress),ValueError> {
        let blocked=||Ok((None,RetainedCloneProgress::default()));
        if self.phase != ArtifactStoreOneItemPublicationPhase::Publishing || self.stage.as_ref().is_none_or(|stage| stage.post.is_none()) { return blocked(); }
        let stage=self.stage.as_mut().unwrap();
        for index in 0..2 {
            if stage.handoff_ids[index].is_none() {
                let copy=size_of::<semio_framework_value::paged::PagedUtf8<{usize::MAX}>>()+size_of::<semio_framework_value::paged::PagedUtf8AppendCursor>();
                if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copy{return blocked();}
                stage.handoff_ids[index]=Some(Default::default());stage.handoff_cursors[index]=Some(Default::default());
                return Ok((None,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}));
            }
            if !stage.handoff_cursors[index].as_ref().is_some_and(|cursor|cursor.complete) {
                let source=if index==0{stage.applied_edit_id.as_str()}else{stage.tail_edit_id.as_str()};
                let cursor=stage.handoff_cursors[index].as_mut().unwrap();let output=stage.handoff_ids[index].as_mut().unwrap();
                let demand=cursor.next_advance_demand(source,output,grant.maximum_copy_bytes)?;
                if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return blocked();}
                receiving.charge(demand.capacity_bytes)?;
                let progress=cursor.advance(source,output,grant.maximum_copy_bytes,grant).result?.progress();
                return Ok((None,progress));
            }
        }
        let copy=size_of::<ArtifactStoreOneItemPrepared<P,Mutation>>()+size_of::<Arc<ArtifactStoreOneItemLiveAuthority>>();
        let message=if stage.diagnostics.row_count()!=0{size_of::<semio_os_spr::command::MutationMessagePublication>()}else{0};
        if grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copy+message||stage.local_actor.is_none()||self.authority.is_none()||stage.diagnostics.row_count()!=0&&!stage.diagnostics.joined_transfer_ready(){return blocked();}
        let messages=if stage.diagnostics.row_count()!=0{Some(stage.diagnostics.take_joined(RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-copy,..grant}).ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"joined original diagnostics refused admitted handoff"))?)}else{None};
        let actor=stage.local_actor.take().unwrap();
        let [applied,tail]=std::mem::take(&mut stage.handoff_ids);
        let mut prepared=self.authority.as_ref().unwrap().seal_prepared_owned(stage.edit.take().unwrap(),stage.post.take().unwrap(),stage.digest,[actor,applied.unwrap(),tail.unwrap()]);
        let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};
        if let Some((owner,receipt))=messages{prepared.record_outcome_messages(owner);progress.copied_bytes+=receipt.copied_bytes;progress.retained_capacity_bytes+=receipt.retained_capacity_bytes;progress.released_bytes+=receipt.released_bytes;}
        self.retained_checkpoint=stage.checkpoint();
        Ok((Some(prepared),progress))
    }

    pub fn take_stage(&mut self) -> Option<Box<ArtifactStoreBatchStage<P, Mutation>>> {
        let stage = self.stage.take()?;
        self.retained_checkpoint = stage.checkpoint();
        Some(stage)
    }

    /// 📍️ Gesture-wide progress survives folding, publication, acknowledgement, and owner retirement.
    pub fn progress(&self) -> ArtifactStoreOneItemCheckpoint {
        if self.close_started {
            return self.retained_checkpoint;
        }
        let staged = self.stage.as_ref().map_or(self.retained_checkpoint, |stage| stage.checkpoint());
        let item = if self.item_closing { ArtifactStoreOneItemCheckpoint::default() } else { self.preparation.as_ref().map_or_else(ArtifactStoreOneItemCheckpoint::default, |owner| owner.checkpoint()) };
        ArtifactStoreOneItemCheckpoint {
            cursor: staged.cursor,
            completed_items: staged.completed_items.saturating_add(item.completed_items).saturating_add(self.source_census_completed).saturating_add(self.group_preparation.as_ref().map_or(0, |group| group.completed_items())),
            completed_bytes: staged.completed_bytes.saturating_add(item.completed_bytes),
            digest: if item.digest == [0; 32] { staged.digest } else { item.digest },
        }
    }

    pub fn fault(&self) -> Option<&str> { self.receiving_fault.as_ref().map(|fault|fault.message()).or_else(||self.fault.as_ref().map(|fault|fault.message.as_ref())) }

    /// 🚫️ Borrows the one original refusal and its actual consumed physical currencies.
    pub fn preparation_refusal(&self) -> Option<&ValueError> { self.receiving_preparation_refusal().and_then(|failure|failure.refusal()).or(self.fault.as_ref()) }

    /// 🧮️ Borrows the receipt of the whole original action that refused preparation.
    pub fn preparation_refusal_progress(&self)->Option<RetainedCloneProgress>{
        self.receiving_preparation_refusal().map(|failure|failure.retained_progress()).or_else(||self.fault.as_ref().map(ValueError::retained_progress))
    }

    /// 🧳️ Borrows every cause carried by the original receiving refusal.
    pub fn receiving_preparation_refusal(&self) -> Option<&semio_framework_value::OriginalReceivingPrimary> { self.receiving_fault.as_ref() }

    pub fn retry(&mut self) -> bool {
        if self.phase != ArtifactStoreOneItemPublicationPhase::AwaitingAck || self.attempts >= ARTIFACT_STORE_ONE_ITEM_MAXIMUM_RETRIES {
            return false;
        }
        self.attempts += 1;
        true
    }

    /// 📏️ Quotes the next indivisible digest or message step under a page of `body` bytes, so the caller's receiving share can be raised to cover it.
    pub fn receiving_floor(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, ValueError>
    where
        Mutation: 'static,
    {
        let Some(stage) = self.stage.as_ref() else { return Ok(Default::default()) };
        match (stage.digest_owner.as_ref(), stage.message_owner.as_ref()) {
            (Some(digest), _) => digest.next_digest_demand(),
            (None, Some(message)) if message.ready() || message.terminal_is_empty() => Ok(Default::default()),
            (None, Some(message)) if stage.message.is_some() => message.next_demand(body),
            (None, Some(message)) => message.next_message_demand(body),
            (None, None) => Ok(Default::default()),
        }
    }

    /// 📊️ Bytes of saving done out of four equal passes over `payload` encoded operation bytes: fold, canonical count, canonical hash and causal message.
    pub fn saving_progress(&self, payload: u64, operations: u64) -> (u64, u64)
    where
        Mutation: 'static,
    {
        let total = payload.saturating_mul(4);
        let Some(stage) = self.stage.as_ref() else {
            let done = matches!(self.phase, ArtifactStoreOneItemPublicationPhase::AwaitingAck | ArtifactStoreOneItemPublicationPhase::Closing | ArtifactStoreOneItemPublicationPhase::Complete);
            return (if done { total } else { 0 }, total);
        };
        let seal = if stage.digest_complete { SavingSeal::Sealed } else { stage.digest_owner.as_ref().and_then(|owner| owner.canonical_progress()).map_or(SavingSeal::Pending, |(length, hashed)| SavingSeal::Running { length, hashed }) };
        let written = if stage.message_complete || stage.message.is_some() { payload } else { stage.message_owner.as_ref().map_or(0, |owner| owner.written()) };
        (saving_bytes(payload, operations, stage.folded as u64, seal, written), total)
    }

    /// ⛽️ Quotes the work the next digest or message step needs at once under `grant`; zero while neither runs.
    pub fn receiving_work(&self, body: usize, grant: RetainedCloneGrant) -> Result<u64, ValueError>
    where
        Mutation: 'static,
    {
        let Some(stage) = self.stage.as_ref() else { return Ok(0) };
        if let Some(digest) = stage.digest_owner.as_ref() { return digest.next_digest_work_demand(digest.digest_window(grant)); }
        let floor = self.receiving_floor(body)?;
        Ok(floor.step_work())
    }

    /// 🩺️ Describes what the staged edit still owes before it can commit.
    pub fn commit_wait(&self, grant: RetainedCloneGrant) -> String
    where
        Mutation: 'static,
    {
        self.stage.as_ref().map_or_else(|| "no stage".to_owned(), |stage| {
            let digest = stage.digest_owner.as_ref().map(|owner| {
                let (wide, narrow) = (owner.digest_window(grant), owner.digest_window(RetainedCloneGrant::default()));
                (owner.ready(), owner.terminal_is_empty(), owner.witness(), owner.next_digest_demand(), owner.next_digest_work_demand(wide), owner.next_digest_work_demand(narrow))
            });
            let body = grant.maximum_copy_bytes;
            let message = stage.message_owner.as_ref().map(|owner| (owner.ready(), owner.terminal_is_empty(), owner.next_message_demand(body), owner.next_demand(body)));
            let metadata = stage.commit_metadata.as_ref().map(|metadata| (metadata.phase, metadata.ordinal, metadata.demand));
            let seeds = (stage.seed_owner.is_some(), stage.seed_pending.is_some(), stage.seed_index);
            format!("phase {:?}, digest {digest:?} complete {}, diagnostics rows {} joined {} empty {}, folded {}, outbound {}, observed {}, message {message:?} staged {} complete {}, seeds {seeds:?}, metadata {metadata:?}, lane {}", self.phase, stage.digest_complete, stage.diagnostics.row_count(), stage.diagnostics.joined(), stage.diagnostics.terminal_is_empty(), stage.folded, self.outbound, stage.observed_complete, stage.message.is_some(), stage.message_complete, self.lane_insert.is_some())
        })
    }

    /// 🩺️ Names the digest step that waits: its witness and its next demand.
    pub fn digest_wait(&self) -> Option<([u64; 3], Result<semio_framework_value::RetirementDemand, ValueError>)>
    where
        Mutation: 'static,
    {
        self.stage.as_ref().and_then(|stage| stage.digest_owner.as_ref()).map(|owner| (owner.witness(), owner.next_digest_demand()))
    }

    /// 🧾️ Prices only the original checkpoint and close-state coordination after retained intent exists.
    pub fn acknowledgement_demands(&self)->semio_framework_value::RetirementDemand{semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<ArtifactStoreOneItemCheckpoint>()+2*std::mem::size_of::<ArtifactStoreOneItemPublicationPhase>()+3*std::mem::size_of::<bool>(),depth:1,..Default::default()}}

    /// 🎟️ The caller posts this exact receipt before relinquishing the original publication source.
    pub fn acknowledge_granted(&mut self,grant:RetainedCloneGrant)->Option<RetainedCloneProgress>{let d=self.acknowledgement_demands();if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d)||!self.acknowledge(){return None}Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})}

    pub fn acknowledge(&mut self) -> bool {
        if self.phase != ArtifactStoreOneItemPublicationPhase::AwaitingAck || self.outbound {
            return false;
        }
        self.phase = ArtifactStoreOneItemPublicationPhase::Closing;
        self.begin_close();
        true
    }

    /// 🛑️ Abandons this publication with the cause that ends it; an earlier retained cause stays the primary one.
    pub fn abandon(&mut self, cause: ValueError) {
        if self.fault.is_none() { self.fault = Some(cause); }
        self.begin_close();
    }

    pub fn begin_close(&mut self) {
        if self.close_started {
            return;
        }
        self.retained_checkpoint = self.progress();
        self.close_started = true;
        self.phase = if self.phase == ArtifactStoreOneItemPublicationPhase::Complete { ArtifactStoreOneItemPublicationPhase::Complete } else { ArtifactStoreOneItemPublicationPhase::Closing };
        if let Some(owner) = self.preparation.as_mut() {
            if !self.published {
                self.cancel_requested = true;
                owner.cancel();
            }
            owner.begin_close();
        }
    }

    pub fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit>
    where P: Send + Sync + 'static, Mutation: Send + 'static,
    {
        use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneStep, RetainedCloneProgress};
        let grant = effect.grant();
        if self.terminal_is_empty() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if !self.close_started {
            if grant.maximum_items==0||grant.maximum_depth==0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if self.preparation.is_some() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"preparation close initiation has no selected Work quote").into()); }
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.begin_close();
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}));
        }
        if self.group_preparation.is_some() || grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let demand = self.retirement_demands(grant.maximum_copy_bytes)?;
        if grant.maximum_depth < demand.depth { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "publication exceeds admitted depth").into()); }
        if demand.copy_bytes > grant.maximum_copy_bytes || demand.capacity_bytes > grant.maximum_capacity_bytes || demand.release_bytes > grant.maximum_release_bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
        macro_rules! paid_inline { () => { if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); } }; }
        if self.original_origins.is_some()||!self.origins_retirement.is_empty(){let step=if !self.origins_retirement.is_empty(){semio_framework_value::RetirementPollExit::resume(self.origins_retirement.select(grant.maximum_copy_bytes)?.step(&mut effect.nested(grant)))?}else{self.origins_retirement.begin_granted(&mut self.original_origins,&mut effect.nested(grant)).result?.unwrap_or(RetainedCloneStep::Complete(Default::default()))};return Ok(RetainedCloneStep::Progress(step.progress()))}
        if let Some(owner)=self.transaction_close.as_mut(){if !owner.terminal_is_empty(){return semio_framework_value::RetirementPollExit::resume(owner.step(effect.grant().maximum_copy_bytes, &mut effect.nested(grant))).map(|step|RetainedCloneStep::Progress(step.progress()));}paid_inline!();self.transaction_close=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
        if self.transaction.is_some(){paid_inline!();let original=self.transaction.take().unwrap();self.transaction_close=Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(original).map_err(|(error,_)|error)?);return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
        if let Some(owner)=self.lane_close.as_mut(){if !owner.terminal_is_empty(){return semio_framework_value::RetirementPollExit::resume(owner.step(effect.grant().maximum_copy_bytes, &mut effect.nested(grant))).map(|step|RetainedCloneStep::Progress(step.progress()));}paid_inline!();self.lane_close=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
        if let Some(owner)=self.lane_insert.as_mut(){if owner.original().is_none(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"lane insertion has no original owner to return").into());}paid_inline!();let Some(((key,_lane),_))=owner.return_original_controlled(grant)else{return Ok(RetainedCloneStep::Progress(Default::default()));};self.lane_close=Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(key).map_err(|(error,_)|error)?);self.lane_insert=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
        let child = RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth - 1, ..grant };
        if let Some(owner) = self.preparation.as_mut() {
            if !owner.terminal_is_empty() {
                let step = semio_framework_value::RetirementPollExit::resume(owner.close_step(&mut effect.nested(child)))?;
                let step = semio_framework_value::retained_clone::admit_retained_clone_close(child, step, owner.terminal_is_empty(), "publication preparation")?;
                return Ok(RetainedCloneStep::Progress(step.progress()));
            }
            paid_inline!();
            self.preparation = None;
            self.item_closing = false;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..Default::default() }));
        }
        if let Some(source) = self.source.as_mut() {
            if !source.terminal_is_empty() { let step = semio_framework_value::RetirementPollExit::resume(source.close_step(&mut effect.nested(child)))?; let step = semio_framework_value::retained_clone::admit_retained_clone_close(child, step, source.terminal_is_empty(), "publication source")?; return Ok(RetainedCloneStep::Progress(step.progress())); }
            paid_inline!();
            self.source = None;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..Default::default() }));
        }
        if let Some(stage) = self.stage.as_mut() {
            if !stage.terminal_is_empty() { let step = stage.close_step(&mut effect.nested(child))?; let step = semio_framework_value::retained_clone::admit_retained_clone_close(child, step, stage.terminal_is_empty(), "publication stage")?; return Ok(RetainedCloneStep::Progress(step.progress())); }
            paid_inline!();
            self.stage = None;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..Default::default() }));
        }
        if self.verb.is_some() { paid_inline!();self.verb.take(); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..Default::default() })); }
        if self.receipt.is_some() { paid_inline!();self.receipt.take(); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() })); }
        if self.authority_retirement.is_some() { return semio_framework_value::RetirementPollExit::resume(artifact_retirement_box_close_step(&mut self.authority_retirement, effect.grant().maximum_copy_bytes, &mut effect.nested(child))).map(|step| RetainedCloneStep::Progress(step.progress())); }
        if let Some(original) = self.refused_base.take() {
            return match original.try_return_to_registry_witness() { Ok(witness) => { drop(witness); Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() })) }, Err(original) => { self.refused_base = Some(original); Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "refused original preparation read registry is busy").into()) } };
        }
        if self.refused_authority.is_some() {
            paid_inline!();
            let authority=self.refused_authority.take().unwrap();
            return match authority.retire(child) { Ok((owner, progress)) => { self.authority_retirement = Some(owner); Ok(RetainedCloneStep::Progress(progress)) }, Err((error, original)) => { self.refused_authority = Some(original); Err(error.into()) } };
        }
        if let Some(slot) = self.refused_issuers.iter_mut().find(|slot| slot.is_some()) {
            let issuer = slot.as_mut().expect("refused request retains its installed issuer");
            if issuer.terminal_is_empty(){paid_inline!();*slot=None;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}));}
            let step = semio_framework_value::RetirementPollExit::resume(issuer.step(effect.grant().maximum_copy_bytes, &mut effect.nested(child)))?;
            let step = semio_framework_value::retained_clone::admit_retained_clone_close(child, step, issuer.terminal_is_empty(), "refused original preparation issuer")?;
            if issuer.terminal_is_empty() { *slot = None; }
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if self.authority.is_some() {
            paid_inline!();
            let authority=self.authority.take().unwrap();
            return match authority.retire(child) { Ok((owner, progress)) => { self.authority_retirement = Some(owner); Ok(RetainedCloneStep::Progress(progress)) }, Err((error, original)) => { self.authority = Some(original); Err(error.into()) } };
        }
        if self.receiving_fault.is_some() || !self.receiving_fault_close.is_empty() {
            if self.receiving_fault_effect.phase() != semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty
                || self.receiving_fault.as_ref().is_some_and(|fault| !semio_framework_value::retirement::RetireOwned::retirement_ready(fault))
            {
                return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "original receiving failure requires its funded close loan").into());
            }
            let work = effect.remaining_work_units()?;
            return semio_framework_value::RetirementPollExit::resume(self.close_receiving_fault(grant.maximum_copy_bytes, work, effect))
                .map(|step| RetainedCloneStep::Progress(step.progress()));
        }
        if self.fault.is_some() { paid_inline!();self.fault.take(); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..Default::default() })); }
        if self.registry_retirement.is_some(){return semio_framework_value::RetirementPollExit::resume(artifact_retirement_box_close_step(&mut self.registry_retirement,effect.grant().maximum_copy_bytes,&mut effect.nested(grant))).map(|step|RetainedCloneStep::Progress(step.progress()));}
        if self.original_registry.is_some(){paid_inline!();let original=self.original_registry.take().unwrap();return match admit_artifact_retirement(original,grant,SnapshotReadRegistryAliasRetirement::new){Ok((owner,mut progress))=>{progress.copied_bytes=demand.copy_bytes;self.registry_retirement=Some(owner);Ok(RetainedCloneStep::Progress(progress))},Err((error,original))=>{*self.original_registry=Some(original);Err(error.into())}};}

        paid_inline!();
        self.caller_generation = None;
        self.caller_binding = None;
        self.phase = ArtifactStoreOneItemPublicationPhase::Complete;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.phase == ArtifactStoreOneItemPublicationPhase::Complete
            && self.preparation.is_none()
            && self.source.is_none()
            && self.stage.is_none()
            && self.group_preparation.is_none()
            && self.authority.is_none()
            && self.authority_retirement.is_none()
            && self.receipt.is_none()
            && self.refused_base.is_none()
            && self.refused_authority.is_none()
            && self.refused_issuers.iter().all(Option::is_none)
            && self.fault.is_none()
            && self.receiving_fault.is_none()
            && self.receiving_fault_close.is_empty()
            && self.receiving_fault_effect.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty
            && self.verb.is_none()
            && self.transaction.is_none()
            && self.transaction_close.is_none()
            && self.original_origins.is_none()
            && self.origins_retirement.is_empty()
            && self.lane_insert.is_none()
            && self.lane_close.is_none()
            && self.original_registry.is_none()
            && self.registry_retirement.is_none()
    }

    /// 🔬️ The first owner `close_step` would try to retire, in its exact drain order, plus whether
    /// `begin_close` has run. `close_step` answers only `Pending`/`Blocked`/`Complete`, so a
    /// publication that will not reach terminal emptiness under repeated one-item grants cannot say
    /// WHICH of its seven owners refuses. This names it.
    pub fn closing_owner_witness(&self) -> &'static str {
        if !self.close_started {
            return "close-not-started";
        }
        if self.preparation.is_some() {
            "preparation"
        } else if self.source.is_some() {
            "source"
        } else if let Some(stage)=self.stage.as_ref() {
            if stage.holds_store_custody(){"stage-custody"}else if !stage.diagnostics.terminal_is_empty(){"stage-diagnostics"}else if stage.displaced_report.is_some(){"stage-report"}else if stage.retiring.is_some(){"stage-retiring"}else if stage.handoff_cursors.iter().any(Option::is_some){"stage-handoff-cursor"}else if stage.handoff_ids.iter().any(Option::is_some){"stage-handoff-id"}else if stage.message_owner.is_some(){"stage-message-owner"}else if stage.message.is_some(){"stage-message"}else if stage.digest_owner.is_some(){"stage-digest"}else if stage.folding.is_some(){"stage-folding"}else if stage.edit.is_some(){"stage-edit"}else if stage.pending_edit.is_some(){"stage-pending-edit"}else if stage.unit_flags.capacity()!=0{"stage-flags"}else if stage.post.is_some(){"stage-post"}else if stage.applied_edit_id.capacity()!=0||stage.tail_edit_id.capacity()!=0{"stage-ids"}else if stage.local_actor.is_some(){"stage-actor"}else if stage.mutation_retirement.is_some()||stage.snapshot_retirement.is_some(){"stage-factory"}else if stage.factory_close.iter().any(Option::is_some){"stage-factory-close"}else{"stage-empty"}
        } else if self.verb.is_some() {
            "verb"
        } else if self.receipt.is_some() {
            "receipt"
        } else if self.authority_retirement.is_some() {
            "authority-retirement"
        } else if self.refused_base.is_some() {
            "refused-base"
        } else if self.refused_authority.is_some() {
            "refused-authority"
        } else if self.refused_issuers.iter().any(Option::is_some) {
            "refused-issuer"
        } else if self.authority.is_some() {
            "authority"
        } else if self.fault.is_some() {
            "fault"
        } else {
            "none"
        }
    }
}

impl<P, Mutation: 'static> ArtifactStoreBatchPublication<P, Mutation> {
    /// 🔭️ Names the commit-preflight digest step this publication is waiting on, when one is in flight.
    pub fn digest_witness(&self)->Option<[u64;3]>{self.stage.as_ref()?.digest_owner.as_ref().map(|owner|owner.witness())}
}

impl<P, Mutation> Drop for ArtifactStoreBatchPublication<P, Mutation> {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || (self.terminal_is_empty()), "batched artifact-store publication reached Drop without its exact terminal-empty witness");
        if self.terminal_is_empty(){unsafe{std::mem::ManuallyDrop::drop(&mut self.original_registry);std::mem::ManuallyDrop::drop(&mut self.transaction);std::mem::ManuallyDrop::drop(&mut self.receiving_fault);}}
    }
}

impl<P: Send + Sync + 'static, Mutation: Send + 'static> ErasedSnapshotRetirement for ArtifactStoreBatchPublication<P, Mutation> {
    fn native_header_release(&self)->Option<semio_framework_value::RetirementHeaderRelease>{self.terminal_is_empty().then(||unsafe{semio_framework_value::RetirementHeaderRelease::native(self,0,0)})}
    fn close_original_step(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,_body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{let result=ArtifactStoreBatchPublication::close_original_step(self,original,effect);semio_framework_value::RetirementPollExit::settle(effect,result)}
    fn next_computational_work(&self, body: usize) -> Result<u64, ValueError> { self.next_close_work(body) }
    fn next_demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { self.retirement_demands(body) }
    fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.retirement_demands(0)?.copy_bytes) }
    fn next_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.retirement_demands(body)?.capacity_bytes) }
    fn next_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.retirement_demands(0)?.release_bytes) }
    fn next_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.retirement_demands(0)?.depth) }
    fn close_step(&mut self, _body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { let result = ArtifactStoreBatchPublication::close_step(self, effect); semio_framework_value::RetirementPollExit::settle(effect, result) }
    fn terminal_is_empty(&self) -> bool { ArtifactStoreBatchPublication::terminal_is_empty(self) }
}

/// 🔏️ How far the canonical seal of a staged edit has come.
#[derive(Clone, Copy)]
enum SavingSeal {
    Pending,
    Running { length: u64, hashed: u64 },
    Sealed,
}

/// 🧮️ Saved bytes of `4 * payload`: the fold counts operations, the unmeasured canonical count pass approaches its quarter without reaching it, the hash and message passes are exact fractions.
fn saving_bytes(payload: u64, operations: u64, folded: u64, seal: SavingSeal, written: u64) -> u64 {
    let part = |done: u64, of: u64| if of == 0 { 0 } else { (u128::from(payload) * u128::from(done.min(of)) / u128::from(of)) as u64 };
    let sealed = match seal {
        SavingSeal::Pending => 0,
        SavingSeal::Running { length, hashed: 0 } => part(length, length.saturating_add(payload)),
        SavingSeal::Running { length, hashed } => payload.saturating_add(part(hashed, length)),
        SavingSeal::Sealed => payload.saturating_mul(2),
    };
    part(folded, operations).saturating_add(sealed).saturating_add(written.min(payload)).min(payload.saturating_mul(4))
}

#[cfg(test)]
mod stage_work_tests {
    use super::*;
    use semio_framework_value::{NativeEncodeControl, RetainedCloneGrant, ValueError};
    use semio_framework_value::native_encoding::{OriginalWorkAuthority, OriginalWorkRecipient, OriginalWorkQuote, OriginalWorkQuoteComplete, OriginalWorkPartialCheck, OriginalWorkPartialCheckComplete, OriginalSourceTurnIdentity};
    #[test]
    fn prepared_actor_matches_causal_wire_owner() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("actor-cases.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let meta = MutationMeta { mutation_id: None, dependencies: Vec::new(), base_version: 0, author_id: row["author"].as_str().map(|s| semio_os_spr::ActorId(s.into())), timestamp: HybridLogicalTimestamp::new(1, 0), undo_policy: protocol::UndoPolicy::ExactBaseOnly, payload_hash: None, semantic_kind: None, label: None, group_id: None, origin: Default::default(), transaction: None };
            let edit = Edit { id: String::new(), actor: row["actor"].as_str().map(Into::into), line: None, forwards: vec![()], inverse: Vec::<()>::new().into(), mutation_meta: if row["metadata"] == false { Vec::new() } else { vec![meta] }, verb: None, sequence_number: 0, started_at: String::new(), finished_at: None };
            assert_eq!(prepared_envelope_actor(&edit, row["index"].as_u64().unwrap() as usize), row["expected"].as_str());
        }
    }

    struct BoundedWork;
    impl OriginalWorkRecipient for BoundedWork {
        type Context<'turn,'source> = u64 where 'source:'turn;
        fn validate_context<'turn,'source>(&self, _: &u64) -> Result<(), ValueError> where 'source:'turn { Ok(()) }
        fn source_turn<'turn,'source>(&self, _: &u64) -> Option<OriginalSourceTurnIdentity> where 'source:'turn { None }
        fn admits<'reply,'turn,'source>(&mut self, limit: &mut u64, quote: OriginalWorkQuote<'reply>, observed: u64, additional: u64) -> OriginalWorkQuoteComplete<'reply> where 'source:'turn { quote.complete(Ok(observed.checked_add(additional).is_some_and(|total| total <= *limit))) }
        fn settle_partial<'reply,'turn,'source>(&mut self, _: &mut u64, check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source:'turn { check.complete(Ok(())) }
        fn recover_partial<'reply,'turn,'source>(&mut self, _: &mut u64, check: OriginalWorkPartialCheck<'reply>) -> OriginalWorkPartialCheckComplete<'reply> where 'source:'turn { check.complete(Ok(())) }
    }
    #[test]
    fn saving_progress_follows_the_shared_cases_and_never_retreats() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("saving-cases.json")).unwrap();
        let mut last = 0;
        for row in rows.as_array().unwrap() {
            let number = |key: &str| row[key].as_u64().unwrap();
            let seal = match row["seal"].as_str().unwrap() { "pending" => SavingSeal::Pending, "sealed" => SavingSeal::Sealed, _ => SavingSeal::Running { length: number("length"), hashed: number("hashed") } };
            let done = saving_bytes(number("payload"), number("operations"), number("folded"), seal, number("written"));
            assert_eq!(done, number("done"), "{row}");
            assert!(done >= last, "{row}");
            last = done;
        }
    }

    #[test]
    fn original_stage_flag_backing_needs_one_funded_work_turn() {
        let mut stage=ArtifactStoreBatchStage::<(),()> {
            accepted_lineage: Default::default(),
            diagnostics: Default::default(), diagnostic_row: 0, handoff_ids: Default::default(), handoff_cursors: Default::default(), unit_flags: Vec::with_capacity(2), folding: None, fold_phase: 0, superseded: Vec::new(), superseded_scan: 0, superseded_pending: false, superseded_final: None, digest_owner: None, digest_complete: false, commit_metadata: None, displaced_report: None, message_owner: None, message: None, message_complete: false, observed_position: None, observed_source: None, observed_complete: false, seed_owner: None, seed_pending: None, seed_retiring: None, seed_index: 0, edit: None, pending_edit: None, post: None, next_clock: protocol::HybridLogicalTimestamp { actor: 0, physical_ms: 0, logical: 0 }, local_actor: None, applied_edit_id: String::new(), tail_edit_id: String::new(), digest: [0; 32], folded: 0, completed_items: 0, completed_bytes: 0, mutation_retirement: None, snapshot_retirement: None, retiring: None, factory_close: Default::default(),
        };
        let extent=stage.unit_flags.capacity()*size_of::<(usize,bool)>();
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:extent,maximum_depth:8};
        assert_eq!(stage.next_close_work(grant.maximum_copy_bytes).unwrap(),1);
        let mut observer=|_|true;
        let mut native=NativeEncodeControl::new_retained(&mut observer);
        let mut issuer=OriginalWorkAuthority::new(BoundedWork);
        let mut denied=0;
        let blocked=issuer.with_loan(&mut denied,|loan|native.with_work_recipient(loan,|native|native.with_effect(grant,stage.next_close_work(grant.maximum_copy_bytes).unwrap(),|_,effect|stage.close_step(effect)))).unwrap().unwrap();
        assert!(blocked.is_none());
        assert_eq!(stage.unit_flags.capacity()*size_of::<(usize,bool)>(),extent);
        let mut physically_denied=1;
        let short=RetainedCloneGrant{maximum_release_bytes:extent-1,..grant};
        let stalled=issuer.with_loan(&mut physically_denied,|loan|native.with_work_recipient(loan,|native|native.with_effect(short,stage.next_close_work(short.maximum_copy_bytes).unwrap(),|_,effect|stage.close_step(effect)))).unwrap().unwrap().unwrap();
        let Ok(stalled)=stalled else {panic!("underfunded stage failed instead of deferring")};
        assert_eq!(stalled.progress(),Default::default());
        assert_eq!(stage.unit_flags.capacity()*size_of::<(usize,bool)>(),extent);
        let mut funded=1;
        let result=issuer.with_loan(&mut funded,|loan|native.with_work_recipient(loan,|native|native.with_effect(grant,stage.next_close_work(grant.maximum_copy_bytes).unwrap(),|_,effect|stage.close_step(effect)))).unwrap().unwrap().unwrap();
        let Ok(result)=result else {panic!("funded stage returned a retirement fault")};
        assert_eq!(result.progress().released_bytes,extent);
        assert!(stage.terminal_is_empty());
    }
    #[test]
    fn original_publication_verb_close_requires_selected_work() {
        let mut publication=ArtifactStoreBatchPublication::<(),()> {
            original_registry:std::mem::ManuallyDrop::new(None), registry_retirement:None, caller_generation:None, caller_binding:None, original_origins:std::mem::ManuallyDrop::new(None), origins_retirement:Default::default(), operation:semio_framework_job::OperationId(1), expected_generation:0, expected_revision:[0;32], lane:HistoryLane::Document, footprint:ArtifactStoreOneItemFootprint{work_items:0,retained_bytes:0}, source_census_completed:0, source_census_finished:true, admitted_items:0, authority:None, authority_retirement:None, source:None, preparation:None, item_closing:false, stage:None, group_preparation:None, retained_checkpoint:ArtifactStoreOneItemCheckpoint::default(), receipt:None, attempts:0, published:false, cancel_requested:false, close_started:true, fault:None, receiving_fault:std::mem::ManuallyDrop::new(None), receiving_fault_close:Default::default(), receiving_fault_effect:Default::default(), refused_base:None, refused_authority:None, refused_issuers:Default::default(), phase:ArtifactStoreOneItemPublicationPhase::Closing, verb:Some("verb".into()), transaction:std::mem::ManuallyDrop::new(None), transaction_close:None, lane_insert:None, lane_close:None, lane_ready:false, outbound:false, announce_from:0, announce_items:0, transaction_open:false, turn_work:0,
        };
        let extent=publication.verb.as_ref().unwrap().capacity();
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:extent,maximum_depth:8};
        assert_eq!(publication.next_close_work(grant.maximum_copy_bytes).unwrap(),1);
        let mut observer=|_|true;
        let mut native=NativeEncodeControl::new_retained(&mut observer);
        let mut issuer=OriginalWorkAuthority::new(BoundedWork);
        let mut denied=0;
        let blocked=issuer.with_loan(&mut denied,|loan|native.with_work_recipient(loan,|native|native.with_effect(grant,publication.next_close_work(grant.maximum_copy_bytes).unwrap(),|_,effect|publication.close_step(effect)))).unwrap().unwrap();
        assert!(blocked.is_none());
        assert_eq!(publication.verb.as_deref(),Some("verb"));
        for _ in 0..2 {
            let mut work=1;
            let result=issuer.with_loan(&mut work,|loan|native.with_work_recipient(loan,|native|native.with_effect(grant,publication.next_close_work(grant.maximum_copy_bytes).unwrap(),|_,effect|publication.close_step(effect)))).unwrap().unwrap().unwrap();
            let Ok(result)=result else {panic!("funded publication close failed")};
            assert!(result.progress().fits(grant));
        }
        assert!(publication.terminal_is_empty());
    }

    #[test]
    fn original_caller_generation_is_paid_exact_and_immutable() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️caller-generation.json")).unwrap();
        let operation = semio_framework_job::OperationId(fixture["operation"].as_u64().unwrap());
        let mut caller = None;
        let mut caller_binding = None;
        for case in fixture["cases"].as_array().unwrap() {
            let funded = case["funded"].as_bool().unwrap();
            let grant = RetainedCloneGrant { maximum_items: usize::from(funded), maximum_copy_bytes: if funded { 1024 } else { 0 }, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
            let actual = admit_caller_generation(operation, &mut caller, &mut caller_binding, true, semio_framework_job::OperationId(case["operation"].as_u64().unwrap()), semio_framework_job::Generation(case["generation"].as_u64().unwrap()), None, grant);
            assert_eq!(actual.is_ok_and(|step| step.is_some()), case["accepted"].as_bool().unwrap(), "{}", case["name"]);
        }
        assert_eq!(caller, Some(semio_framework_job::Generation(fixture["generation"].as_u64().unwrap())));
        let mut bound_caller = None; let mut bound_port = None;
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1024, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        let generation = semio_framework_job::Generation(7);
        assert!(admit_caller_generation(operation, &mut bound_caller, &mut bound_port, true, operation, generation, Some([1; 32]), grant).unwrap().is_some());
        assert!(admit_caller_generation(operation, &mut bound_caller, &mut bound_port, true, operation, generation, Some([2; 32]), grant).is_err());
        assert!(admit_caller_generation(operation, &mut None, &mut None, false, operation, semio_framework_job::Generation(7), None, RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1024, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 }).is_err());
    }

}
