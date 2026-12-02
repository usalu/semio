//! 📋️ Outcome and journal receipt types: the unbound and bound one item outcomes, the prepared and verified outcomes, the journal receipt, the verified three edits, the journal advance, commit and sink and the durable group root. See [`super`].

use super::*;

#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, PartialEq, ToValue, FromValue, semio_os_dsl::DslArtifact, semio_framework_value_derive::RetireOwned)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[artifact(id = "store.unbound-one-item-outcome")]
pub struct DurableUnboundOneItemOutcomeV1 {
    pub schema: String,
    pub recovery_schema: String,
    pub operation: u64,
    pub base_generation: u64,
    pub base_revision: [u8; 32],
    pub base_applied_edit_count: u64,
    pub next_sequence_number: i32,
    #[dsl(base64)]
    pub next_clock_canonical_json: Vec<u8>,
    pub actor: semio_framework_value::SharedUtf8,
    #[dsl(base64)]
    pub edit_without_group_canonical_json: Vec<u8>,
    #[dsl(base64)]
    pub post_snapshot_pack: Vec<u8>,
}

#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, PartialEq, ToValue, FromValue, semio_os_dsl::DslArtifact)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[artifact(id = "store.bound-one-item-outcome")]
pub struct DurableBoundOneItemOutcomeV1 {
    pub schema: String,
    pub recovery_schema: String,
    pub operation: u64,
    pub base_generation: u64,
    pub base_revision: [u8; 32],
    pub base_applied_edit_count: u64,
    pub next_sequence_number: i32,
    #[dsl(base64)]
    pub next_clock_canonical_json: Vec<u8>,
    pub actor: semio_framework_value::SharedUtf8,
    pub group_id: String,
    #[dsl(base64)]
    pub edit_canonical_json: Vec<u8>,
    #[dsl(base64)]
    pub post_snapshot_pack: Vec<u8>,
    pub edit_digest: [u8; 32],
    pub post_generation: u64,
    pub post_revision: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value_derive::RetireOwned)]
pub struct DurableStorePreparedOutcomeV1 {
    pub recovery_schema: String,
    pub pack: Vec<u8>,
    pub sha256: String,
}

#[derive(semio_framework_value_derive::RetireOwned)]
pub enum DurablePlanningOutputV1 {
    Pack(Vec<u8>),
    Unbound(DurableStorePreparedOutcomeV1),
    Binding { group: Option<String>, pack: Vec<u8>, sha256: String },
    Bound { unbound_sha256: String, recovery_schema: String, recovery_pack: Vec<u8>, recovery_pack_sha256: String },
    BoundPlanning {group:Option<String>,edit:Option<Vec<u8>>,wire_edit:Option<Vec<u8>>,pack:Option<Vec<u8>>},
    Commit {pack:Option<Vec<u8>>,sha256:String,receipt:Option<DurableOwnedGroupJournalReceiptV1>},
}

pub struct DurableStoreVerifiedOutcomeV1<P, Mutation> {
    pub authority: Arc<ArtifactStoreOneItemLiveAuthority>,
    pub edit: Box<Edit<Mutation>>,
    pub post_snapshot: Arc<P>,
}

/// 🧾️ Trusted durable-boundary witness returned only after the decision transaction is synced.
#[derive(Clone, Debug, PartialEq, Eq,semio_framework_value_derive::RetireOwned)]
pub struct DurableOwnedGroupJournalReceiptV1 {
    pub anchor_sha256: String,
    pub decision_sha256: String,
    pub transaction_id: u64,
    pub segment_index: u64,
}

/// 🔎️ Immutable typed edits projected only after Store verifies every bound fixed-three outcome.
pub struct DurableOwnedGroupVerifiedThreeEditsV1<ParentMutation, DrawingMutation, ValueMutation> {
    pub decision_sha256: String,
    pub anchor_sha256: String,
    pub document: semio_framework_artifact_reference::ArtifactRef,
    pub parent: Edit<ParentMutation>,
    pub drawing: Edit<DrawingMutation>,
    pub value: Edit<ValueMutation>,
}

impl<ParentMutation, DrawingMutation, ValueMutation> DurableOwnedGroupVerifiedThreeEditsV1<ParentMutation, DrawingMutation, ValueMutation> {
    pub fn decision_sha256(&self) -> &str {
        &self.decision_sha256
    }

    pub fn anchor_sha256(&self) -> &str {
        &self.anchor_sha256
    }

    pub fn document(&self) -> &semio_framework_artifact_reference::ArtifactRef {
        &self.document
    }

    pub fn parent(&self) -> &Edit<ParentMutation> {
        &self.parent
    }

    pub fn drawing(&self) -> &Edit<DrawingMutation> {
        &self.drawing
    }

    pub fn value(&self) -> &Edit<ValueMutation> {
        &self.value
    }
}

/// 🧭️ One retained journal turn. `Rejected` proves that no mailbox/WAL transfer began,
/// while `Absent` proves an accepted cancellation left no durable record. An error remains an
/// uncertain external state and must be resolved by the same retained owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DurableOwnedGroupJournalAdvanceV1 {
    Pending,
    Absent,
    Rejected(String),
    Committed(DurableOwnedGroupJournalReceiptV1),
}

/// 🧯️ Retained, cancellable owner for one durable decision attempt and its recovery resolution.
pub trait DurableOwnedGroupJournalCommitV1: semio_framework_value::ErasedSnapshotRetirement {
    fn advance(&mut self, grant: semio_os_store_one_item::ArtifactStoreOneItemGrant) -> Result<DurableOwnedGroupJournalAdvanceV1, String>;
    /// 👁️ Borrows the stable original proof that this attempt has no durable event.
    fn absence_confirmed(&self) -> bool { false }
    /// 📏️ Selects a pre-submission cancellation proof only when the original attempt never entered the mailbox.
    fn pre_submission_absence_demand(&self) -> Option<semio_framework_value::RetirementDemand> { None }
    /// 🛑️ Records the selected original pre-submission absence under its paid effect.
    fn confirm_pre_submission_absence(&mut self, _effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"journal has no paid pre-submission absence action")) }
    /// 📏️ Selects a resolved original actor receipt without copying or moving it.
    fn committed_receipt_demand(&self) -> Option<semio_framework_value::RetirementDemand> { None }
    /// 👁️ Borrows the same resolved actor receipt while the journal owns it.
    fn committed_receipt(&self) -> Option<&DurableOwnedGroupJournalReceiptV1> { None }
    /// 🧾️ Moves the original resolved receipt into a resident output under the selected effect.
    fn take_committed_receipt_into(&mut self, _output: &mut Option<DurableOwnedGroupJournalReceiptV1>, _effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"journal has no funded original receipt transfer")) }
    fn cancel(&mut self);
    /// 📏️ Quotes the selected cancellation physical currencies.
    fn cancel_demand(&self) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"journal cancellation has no funded physical quote")) }
    /// 🎟️ Quotes the selected original cancellation action.
    fn cancel_work(&self) -> Result<u64, semio_framework_value::ValueError> { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"journal cancellation has no funded Work quote")) }
    /// 🛑️ Performs the actual cancellation under the caller's Work and physical receipt.
    fn cancel_retained(&mut self, _effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"journal cancellation has no funded original action")) }
    fn begin_close(&mut self);
    /// 📏️ Selects the original close-start action without changing its owner.
    fn begin_close_demand(&self) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"journal close start has no funded physical quote")) }
    /// ⏱️ Selects the Work needed by the original close-start action.
    fn begin_close_work(&self) -> Result<u64, semio_framework_value::ValueError> { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"journal close start has no funded Work quote")) }
    /// 🚪️ Starts close only after the exact original effect admits its mutation.
    fn begin_close_retained(&mut self, _effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"journal close start has no funded original action")) }
    fn retirement_demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError>;
    /// 📌️ Declares one paid transport alias return against the sink that still holds its backing.
    fn transport_retirement_demand(&self) -> Option<semio_framework_value::RetirementDemand> { None }
    /// 📬️ Returns one copied alias while the exact sink pin stays borrowed through the effect.
    fn retire_transport(&mut self, _pin: &dyn std::any::Any, _effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "journal transport has no funded return"))
    }
}

/// 🎟️ Closes the retained journal body and its original Box allocation in separate admitted turns.
pub fn close_journal_owner(owner: &mut Option<Box<dyn DurableOwnedGroupJournalCommitV1>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::retained_clone::RetainedCloneStep, semio_framework_value::ValueError> {
    use semio_framework_value::retained_clone::RetainedCloneStep;
    let grant = effect.grant();
    if owner.is_none() { return Ok(RetainedCloneStep::Complete(Default::default())); }
    let demand = semio_framework_value::factory_ticket_demands(owner.as_ref().unwrap(), grant.maximum_copy_bytes)?;
    if grant.maximum_items == 0 || grant.maximum_depth < demand.depth || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes { return Ok(RetainedCloneStep::Progress(Default::default())); }
    semio_os_store_read::settle_close_poll(semio_framework_value::close_factory_ticket(owner, grant.maximum_copy_bytes, effect))
}

/// 🗄️ Kernel-owned journal port implemented by a storage owner with an exclusive writer permit.
/// Construction is an infallible, non-I/O owner transfer; every fallible or externally visible
/// journal action begins in the returned retained operation's first `advance` turn.
pub trait DurableOwnedGroupJournalSinkV1: Send {
    /// 📏️ Selects one close action against the actual borrowed transport and mount authority.
    fn close_demand(&self, _pin: &dyn std::any::Any) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"journal sink has no funded close")) }
    /// ⏱️ Quotes the selected concrete sink close action.
    fn close_work(&self, _pin: &dyn std::any::Any) -> Result<u64, semio_framework_value::ValueError> { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"journal sink has no funded close Work")) }
    /// ♻️ Returns one exact sink subowner under its original effect.
    fn close_retained(&mut self, _pin: &dyn std::any::Any, _effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> { Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"journal sink has no funded close action")) }
    /// 🪹️ Proves that no original sink subowner remains before its Box can return.
    fn close_is_empty(&self) -> bool { false }
    /// 📏️ Quotes the concrete retained journal birth before its original inputs move.
    fn birth_demand(&self, _decision_sha256: &str) -> Result<DurableJournalBirthDemandV1, semio_framework_value::ValueError> {
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"journal sink has no funded birth"))
    }
    /// 🎟️ Quotes the selected original construction Work.
    fn birth_work(&self) -> Result<u64, semio_framework_value::ValueError> {
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"journal sink has no funded birth Work"))
    }
    /// 🧳️ Installs the actual born owner before any original post can refuse the action.
    fn begin_commit_retained(&mut self, _decision_pack: &mut Option<Vec<u8>>, _decision_sha256: &str, _output: &mut Option<Box<dyn DurableOwnedGroupJournalCommitV1>>, _effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"journal sink has no retained funded birth"))
    }
    fn begin_commit(&mut self, decision_pack: Vec<u8>, decision_sha256: String) -> Box<dyn DurableOwnedGroupJournalCommitV1>;
    /// 🪪️ Borrows the actual transport backing for the corresponding journal's retirement turn.
    fn transport_pin(&self) -> Option<&dyn std::any::Any> { None }
}

/// 📏️ Selects either one original sink subowner or the exact terminal Box allocation.
pub fn journal_sink_close_demand(owner: &Option<Box<dyn DurableOwnedGroupJournalSinkV1>>, pin: &dyn std::any::Any) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
    let Some(sink) = owner.as_ref() else { return Ok(Default::default()); };
    if sink.close_is_empty() { return Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of_val(owner), release_bytes: std::mem::size_of_val(sink.as_ref()), depth: 1, ..Default::default() }); }
    sink.close_demand(pin)
}

/// ⏱️ Selects the actual Work of the next sink close or terminal Box return.
pub fn journal_sink_close_work(owner: &Option<Box<dyn DurableOwnedGroupJournalSinkV1>>, pin: &dyn std::any::Any) -> Result<u64, semio_framework_value::ValueError> {
    let Some(sink) = owner.as_ref() else { return Ok(0); };
    if sink.close_is_empty() { return Ok(1); }
    sink.close_work(pin)
}

/// 🧳️ Retires one exact sink owner while the caller retains its original transport pin.
pub fn close_journal_sink_owner(owner: &mut Option<Box<dyn DurableOwnedGroupJournalSinkV1>>, pin: &dyn std::any::Any, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
    use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep};
    let Some(sink) = owner.as_ref() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
    let terminal = sink.close_is_empty();
    let demand = journal_sink_close_demand(owner, pin)?;
    let work = journal_sink_close_work(owner, pin)?;
    if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(RetainedCloneStep::Progress(Default::default())); }
    if !terminal { return owner.as_mut().expect("selected sink remains resident").close_retained(pin, effect).map(RetainedCloneStep::Progress); }
    if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
    drop(owner.take());
    Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }))
}

/// 📏️ The complete physical extent of one journal birth, supplied from the concrete owner layouts.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct DurableJournalBirthDemandV1 {
    pub header_copy_bytes:usize,
    pub digest_bytes:usize,
    pub journal_box_bytes:usize,
    pub cancellation_bytes:usize,
    pub depth:usize,
}

impl DurableJournalBirthDemandV1 {
    /// 🧮️ Combines exact copy and retained-capacity extents without truncation.
    pub fn physical(self)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        let overflow=||semio_framework_value::ValueError::invariant("durable journal birth extent overflow");
        let copy_bytes=self.header_copy_bytes.checked_add(self.digest_bytes).ok_or_else(overflow)?;
        let capacity_bytes=self.journal_box_bytes.checked_add(self.cancellation_bytes).and_then(|bytes|bytes.checked_add(self.digest_bytes)).ok_or_else(overflow)?;
        Ok(semio_framework_value::RetirementDemand{copy_bytes,capacity_bytes,depth:self.depth,..Default::default()})
    }
    /// 🎟️ Checks physical admission only; the original construction and Work loans still fund the birth.
    pub fn admits(self,grant:semio_framework_value::RetainedCloneGrant)->Result<bool,semio_framework_value::ValueError>{
        Ok(semio_framework_value::retained_clone::retained_clone_grant_admits(grant,self.physical()?))
    }
}

#[cfg(test)]
mod journal_birth_demand_law {
    use super::*;
    #[test]
    fn exact_birth_axes_and_overflow(){
        let row:serde_json::Value=serde_json::from_str(include_str!("🔣️journal-birth.json")).unwrap();
        let n=|key:&str|row[key].as_u64().unwrap() as usize;
        let demand=DurableJournalBirthDemandV1{header_copy_bytes:n("headerCopyBytes"),digest_bytes:n("digestBytes"),journal_box_bytes:n("journalBoxBytes"),cancellation_bytes:n("cancellationBytes"),depth:n("depth")};
        let physical=demand.physical().unwrap();
        assert_eq!((physical.copy_bytes,physical.capacity_bytes,physical.depth),(n("copyBytes"),n("capacityBytes"),n("depth")));
        let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:88,maximum_capacity_bytes:192,maximum_release_bytes:0,maximum_depth:2};
        assert!(demand.admits(grant).unwrap());
        assert!(!demand.admits(semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:87,..grant}).unwrap());
        assert!(!demand.admits(semio_framework_value::RetainedCloneGrant{maximum_capacity_bytes:191,..grant}).unwrap());
        assert!(!demand.admits(semio_framework_value::RetainedCloneGrant{maximum_depth:1,..grant}).unwrap());
        assert!(!demand.admits(semio_framework_value::RetainedCloneGrant{maximum_items:0,..grant}).unwrap());
        assert!(DurableJournalBirthDemandV1{digest_bytes:usize::MAX,..demand}.physical().is_err());
    }
}

pub struct ArtifactStoreDurableGroupRootV1<P: Send + Sync + 'static, Mutation> {
        pub diagnostics: semio_os_store_one_item_publication::diagnostics::ArtifactStoreDiagnosticStage,
pub visibility: Arc<semio_os_vcs::ArtifactGroupVisibility>,
    pub current: Option<Arc<P>>,
    pub generation: u64,
    pub content_revision: [u8; 32],
    pub applied_edit_ids: semio_os_vcs::HistoryPageStack<String>,
    pub redo_edit_ids: semio_os_vcs::HistoryPageStack<String>,
    pub last_projection_cause: Option<semio_os_store_space_schema::ArtifactProjectionCause>,
    pub edit_sequence: i32,
    pub clock: HybridLogicalTimestamp,
    pub revision_accumulator: Option<CursorRevisionAccumulator>,
    pub tail_undo_cache: Option<(String, Arc<P>)>,
    pub authority: Option<Arc<ArtifactStoreOneItemLiveAuthority>>,
        pub mutation_retirement: Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<Mutation>>,
pub displaced_reservation: Option<semio_os_store_read::ArtifactStoreDisplacedOwnerReservation>,
    pub retirement: Option<Box<StagedRootRetirement<P, Mutation>>>,
    pub adopted: bool,
}
