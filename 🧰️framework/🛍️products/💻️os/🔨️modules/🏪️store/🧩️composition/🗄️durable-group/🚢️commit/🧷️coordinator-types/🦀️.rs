//! 🧷️ Coordinator types: the retained three Store commit, its Map operation, host and owners, and the exact receipt handoff. See [`super`].

use super::*;

/// 🔐️ Exact original journal receipt paired with its unforgeable coordinator handoff identity.
#[must_use = "the original receipt handoff must remain resident until acknowledgement or funded retirement"]
pub struct DurableOwnedGroupJournalReceiptHandoffV1 {
    pub(super) receipt: DurableOwnedGroupJournalReceiptV1,
    pub(super) identity: u64,
}

impl DurableOwnedGroupJournalReceiptHandoffV1 {
    /// 👁️ Borrows the original receipt without splitting its ownership capability.
    pub fn receipt(&self) -> &DurableOwnedGroupJournalReceiptV1 { &self.receipt }
}

/// ♻️ Retains the exact rejected receipt while its original text owners are returned.
pub(super) struct InvalidJournalReceiptRetirementV1 {
    pub(super) receipt: Option<DurableOwnedGroupJournalReceiptV1>,
}

impl Drop for InvalidJournalReceiptRetirementV1 {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.receipt.is_none(), "invalid journal receipt requires funded retirement"); }
}

/// 🧷️ Store-owned fixed-three coordinator retaining all candidates through journal resolution.
pub struct DurableOwnedThreeStoreCommitV1<ParentP: Send + Sync + 'static, ParentMutation, DrawingP: Send + Sync + 'static, DrawingMutation, ValueP: Send + Sync + 'static, ValueMutation> {
    pub(super) parent: Option<DurableStoreBoundOutcomeV1<ParentP, ParentMutation>>,
    pub(super) drawing: Option<DurableStoreBoundOutcomeV1<DrawingP, DrawingMutation>>,
    pub value: Option<DurableStoreBoundOutcomeV1<ValueP, ValueMutation>>,
    pub(super) decision: Option<Box<DurableOwnedThreeMemberDecisionV1>>,
    pub(super) decision_retirement:Option<semio_framework_value::retirement::controlled::ControlledRetirement<Box<DurableOwnedThreeMemberDecisionV1>>>,
    pub(super) output_retirement:Option<semio_framework_value::retirement::controlled::ControlledRetirement<DurablePlanningOutputV1>>,
    pub decision_pack: Option<Vec<u8>>,
    pub(super) decision_sha256: String,
    pub(super) visibility_owner: Option<semio_os_vcs::ArtifactGroupVisibilityOwner>,
    pub(super) visibility: Option<Arc<semio_os_vcs::ArtifactGroupVisibility>>,
    pub(super) journal: Option<Box<dyn DurableOwnedGroupJournalCommitV1>>,
    pub(super) journal_birth_effect: semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::ValueError>,
    pub(super) journal_birth_demand: Option<semio_framework_value::RetirementDemand>,
    pub(super) journal_birth_work: Option<u64>,
    pub(super) lease_publication_settling: bool,
    pub(super) abort_transition_settling: bool,
    pub(super) abort_transition_started: bool,
    pub(super) journal_receipt_started: bool,
    pub(super) journal_absence_started: bool,
    pub(super) journal_commit_started: bool,
    pub(super) journal_commit_settling: bool,
    pub(super) invalid_receipt_retirement: Option<InvalidJournalReceiptRetirementV1>,
    pub(super) journal_receipt_invalid: bool,
    pub(super) invalid_receipt_turn_started: bool,
    pub(super) journal_birth_failure: Option<semio_framework_value::native_decoding::NativeReceivingEffectFailure<semio_framework_value::ValueError>>,
    pub(super) journal_birth_refused: bool,
    pub(super) receipt: Option<DurableOwnedGroupJournalReceiptV1>,
    pub(super) receipt_handoff: Option<u64>,
    pub phase: DurableOwnedThreeStoreCommitPhaseV1,
    pub(super) recovery_committed: bool,
    pub cancel_requested: bool,
    pub(super) cancel_forwarded: bool,
    pub(super) journal_close_started: bool,
}

/// 🗺️ Retained Map publication owner. The three Stores, coordinator, and exclusive journal sink
/// cross the request boundary together and can leave it only through one terminal handoff.
pub(super) struct DurableOwnedMapCommitOperationV1<ParentP: Send + Sync + 'static, ParentMutation, DrawingP: Send + Sync + 'static, DrawingMutation, ValueP: Send + Sync + 'static, ValueMutation>
where
    ParentP: DurableStoreSnapshot,
    ParentMutation: DurableStoreMutation<ParentP>,
    DrawingP: DurableStoreSnapshot,
    DrawingMutation: DurableStoreMutation<DrawingP>,
    ValueP: DurableStoreSnapshot,
    ValueMutation: DurableStoreMutation<ValueP>,
{
    pub parent: std::mem::ManuallyDrop<Option<ArtifactStore<ParentP, ParentMutation>>>,
    pub drawing: std::mem::ManuallyDrop<Option<ArtifactStore<DrawingP, DrawingMutation>>>,
    pub value: std::mem::ManuallyDrop<Option<ArtifactStore<ValueP, ValueMutation>>>,
    pub(super) coordinator: std::mem::ManuallyDrop<Option<DurableOwnedThreeStoreCommitV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>>>,
    pub sink: std::mem::ManuallyDrop<Option<Box<dyn DurableOwnedGroupJournalSinkV1>>>,
}

/// 🏠️ Fixed host slot for one retained Map publication. The mounted operation is never exposed
/// to a request owner and cannot be replaced before its exact terminal handoff.
pub struct DurableOwnedMapCommitHostV1<ParentP: Send + Sync + 'static, ParentMutation, DrawingP: Send + Sync + 'static, DrawingMutation, ValueP: Send + Sync + 'static, ValueMutation>
where
    ParentP: DurableStoreSnapshot,
    ParentMutation: DurableStoreMutation<ParentP>,
    DrawingP: DurableStoreSnapshot,
    DrawingMutation: DurableStoreMutation<DrawingP>,
    ValueP: DurableStoreSnapshot,
    ValueMutation: DurableStoreMutation<ValueP>,
{
    pub operation: std::mem::ManuallyDrop<Option<DurableOwnedMapCommitOperationV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>>>,
}

/// 🧳 Exact live owners returned after one retained Map publication reaches terminal emptiness.
pub struct DurableOwnedMapCommitOwnersV1<ParentP: Send + Sync + 'static, ParentMutation, DrawingP: Send + Sync + 'static, DrawingMutation, ValueP: Send + Sync + 'static, ValueMutation>
where
    ParentP: DurableStoreSnapshot,
    ParentMutation: DurableStoreMutation<ParentP>,
    DrawingP: DurableStoreSnapshot,
    DrawingMutation: DurableStoreMutation<DrawingP>,
    ValueP: DurableStoreSnapshot,
    ValueMutation: DurableStoreMutation<ValueP>,
{
    pub parent: ArtifactStore<ParentP, ParentMutation>,
    pub drawing: ArtifactStore<DrawingP, DrawingMutation>,
    pub value: ArtifactStore<ValueP, ValueMutation>,
    pub sink: Box<dyn DurableOwnedGroupJournalSinkV1>,
}

impl<ParentP: Send + Sync + 'static, ParentMutation, DrawingP: Send + Sync + 'static, DrawingMutation, ValueP: Send + Sync + 'static, ValueMutation> DurableOwnedThreeStoreCommitV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation> {
    /// 🧾️ Borrows the journal receipt this commit currently holds.
    pub fn journal_receipt(&self) -> Option<&DurableOwnedGroupJournalReceiptV1> { self.receipt.as_ref() }

    /// 🚀️ Starts the retained commit of three bound members: a locally planned decision carries its exact `decision_pack`, a recovered one carries the journal `receipt` instead.
    pub fn begin(
        parent: DurableStoreBoundOutcomeV1<ParentP, ParentMutation>,
        drawing: DurableStoreBoundOutcomeV1<DrawingP, DrawingMutation>,
        value: DurableStoreBoundOutcomeV1<ValueP, ValueMutation>,
        decision: Box<DurableOwnedThreeMemberDecisionV1>,
        decision_pack: Option<Vec<u8>>,
        receipt: Option<DurableOwnedGroupJournalReceiptV1>,
    ) -> Self {
        let decision_sha256 = decision.decision_sha256.clone();
        let visibility_owner = semio_os_vcs::ArtifactGroupVisibilityOwner::new();
        let visibility = visibility_owner.view();
        let recovery_committed = receipt.is_some();
        Self {
            parent: Some(parent),
            drawing: Some(drawing),
            value: Some(value),
            decision: Some(decision),
            decision_retirement: None,
            output_retirement: None,
            journal_birth_effect: Default::default(),
            journal_birth_demand: None,
            journal_birth_work: None,
            journal_birth_failure: None,
            journal_birth_refused: false,
            lease_publication_settling: false,
            abort_transition_settling: false,
            abort_transition_started: false,
            journal_receipt_started: false,
            journal_absence_started: false,
            journal_commit_started: false,
            journal_commit_settling: false,
            invalid_receipt_retirement: None,
            journal_receipt_invalid: false,
            invalid_receipt_turn_started: false,
            receipt_handoff: None,
            decision_pack,
            decision_sha256,
            visibility_owner: Some(visibility_owner),
            visibility: Some(visibility),
            journal: None,
            receipt,
            phase: DurableOwnedThreeStoreCommitPhaseV1::StagingParent,
            recovery_committed,
            cancel_requested: false,
            cancel_forwarded: false,
            journal_close_started: false,
        }
    }
}
