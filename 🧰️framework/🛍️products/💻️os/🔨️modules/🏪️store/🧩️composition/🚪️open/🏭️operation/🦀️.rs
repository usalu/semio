//! 🏭️ Closed request-owned member opening: one typed decoder, one verified history, one store handoff.

#[path="🫴️record/🦀️.rs"]
pub mod original_record;
pub use original_record::OriginalRecordMemberSnapshotOpen;

#[path = "📥️lifted/🚪️open/🦀️.rs"]
pub mod lifted_member_open;
#[path = "🌱️local-genesis/🦀️.rs"]
pub mod local_genesis;
#[path = "🪢️local-stage/🦀️.rs"]
pub mod local_stage;
pub use local_stage::{LocalMemberGenesisProducer, LocalMemberGenesisStage, NoLocalMemberPreparation, RetainedLocalMemberGenesis, StartLocalMember, StartLocalMemberDemand};
use semio_framework_os_store_member_open::history::dictionary::{MemberHistoryDictionaryLimits, MemberHistoryDictionaryStep};
use semio_os_store_space_member::factory::{MemberFactorySelection, MemberFactorySelectionStep, SelectedMemberHistoryDictionary, SelectedMemberHistoryInput, SelectedVerifiedMemberHistory};
use semio_framework_os_store_member_open::history::{MemberHistoryInputStep, MemberHistoryVerification};
use semio_framework_value::ErasedSnapshotRetirement;
use semio_framework_os_store_member_open::source_admission::{MemberOpenSourceAdmission, diagnostic_error as member_admission_diagnostic};
use semio_framework_os_store_member_open::{MemberOpenAdmissionError, MemberOpenDiagnostic, MemberOpenOperation, MemberOpenPhase, MemberOpenProgress, MemberOpenRequest, MemberOpenStep};
use semio_framework_value::{ValueError, ValueRefusalKind, RetirementDemand};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, admit_retained_clone_close};
use semio_os_spr::format::retained::RetainedSprLimits;
use pack::snapshot::ArtifactPack;

pub use semio_framework_os_store_member_open::decoder::{MemberSnapshotDecoder, ArtifactPackSnapshotDecoder};
use semio_os_store_engine::lifted_store::ArtifactStore;
use semio_os_store_space_member::lifted_store::MemberFactory;
use semio_os_store_engine_owners::member_producer::MemberStoreProducer;
use semio_framework_value::{FromValue, ToValue};
use semio_os_spr::{ColdMutation, Mutation};
use semio_os_pack::{OpBinary, OpText};
use semio_framework_job::{StepContext, OriginalTurnFailure, OriginalCallerSourceParent, OriginalCallerSourceLoan};
use std::{marker::PhantomData, mem::ManuallyDrop};

/// 🪙️ Runs one close closure in an effect that carries the resident Source's own turn when the context has one, which an in-flight schema matcher inside a cancelled open requires to close.
fn with_close_effect<R>(cx:&mut StepContext<'_>,grant:RetainedCloneGrant,run:impl FnOnce(&mut StepContext<'_>,&mut semio_framework_value::RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,ValueError>{
    if cx.original_source_turn_identity().is_some(){cx.with_original_source_effect(grant,run)}else{cx.with_original_effect(grant,run)}
}


use semio_framework_os_store_member_open::receiving::MemberHistoryReceiving;
pub use semio_os_store_engine_owners::lifted_operation::{MemberSnapshotOpenOperation, MemberSnapshotOpenProgress, MemberSnapshotOpenStep};
pub use semio_os_store_space_member::lifted_operation::{UnsupportedMemberFactoryOpen, UnsupportedMemberSnapshotOpen};

/// 📥️ Funds one exact original contiguous input allocation before installing its retained owner.
pub fn admit_member_input_buffer(source: &mut Option<Vec<u8>>, capacity: usize, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
    if source.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "member input buffer already retained")); }
    if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_capacity_bytes < capacity { return Ok(None); }
    std::alloc::Layout::array::<u8>(capacity).map_err(|_| ValueError::literal(ValueRefusalKind::OwnershipLimit, "member input buffer extent overflow"))?;
    let mut buffer = Vec::new();
    buffer.try_reserve_exact(capacity).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "member input buffer allocation refused"))?;
    let progress = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: buffer.capacity(), ..Default::default() };
    *source = Some(buffer);
    semio_framework_value::retained_clone::admit_retained_clone_progress(grant, progress, "original member input buffer birth")?;
    Ok(Some(progress))
}















#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Snapshot,
    CaptureGenesis,
    History,
    Select,
    Selected,
    Dictionary,
    AdmitHistory,
    DecodeHistory,
    BeginHydration,
    Hydrate,
    RetireInput,
    Ready,
    Rejected,
}

pub struct InitialMemberStoreOpen<F, P, M, C>
where
    F: MemberFactory + 'static,
    C: MemberStoreProducer<P,M>,
    P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_framework_schema_composition::ArtifactCompositionFields + semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P>,
{
    pub producer:C,
    pub source_loan: ManuallyDrop<Option<OriginalCallerSourceLoan>>,
    snapshot_open: ManuallyDrop<Option<C::SnapshotOpen>>,
    pub snapshot: ManuallyDrop<Option<P>>,
    local_genesis: ManuallyDrop<Option<semio_os_vcs::io::binary::genesis::AdmittedArtifactGenesis<P>>>,
    genesis_request: ManuallyDrop<Option<MemberOpenRequest>>,
    pub genesis_pack: ManuallyDrop<Option<Vec<u8>>>,
    genesis_hasher: semio_framework_hash::Hasher,
    pub history: ManuallyDrop<Option<MemberHistoryVerification>>,
    pub selection: ManuallyDrop<Option<MemberFactorySelection<F>>>,
    /// 👉️ The selected history input awaiting its dictionary owner: kept across steps when the step budget
    /// is spent between selection and dictionary admission, instead of failing the open as stale.
    pub selected: ManuallyDrop<Option<SelectedMemberHistoryInput<F>>>,
    rejected_history_input: ManuallyDrop<Option<semio_framework_os_store_member_open::history::VerifiedMemberHistoryInput>>,
    pub dictionary: ManuallyDrop<Option<SelectedMemberHistoryDictionary<F>>>,
    pub witness: ManuallyDrop<Option<SelectedVerifiedMemberHistory<F>>>,
    history_page: Option<Box<[u8; semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES]>>,
    history_receiving: ManuallyDrop<Option<MemberHistoryReceiving>>,
    decoded_history: ManuallyDrop<Option<semio_os_spr::HistoryLog>>,
    hydration: ManuallyDrop<Option<semio_os_store_document::persisted_document_hydration::RetainedPersistedDocumentHydration<P, M>>>,
    pub owners: ManuallyDrop<Option<semio_os_store_engine_owners::DocumentStoreOwners<P, M>>>,
    constructor_error: ManuallyDrop<Option<ValueError>>,
    pub member: ManuallyDrop<Option<Box<ArtifactStore<P, M>>>>,
    pub active: ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,
    pub replacement: Option<semio_framework_job::ReplacementIdentity>,
    pub expires_at_us: u64,
    pub phase: Phase,
    input_buffer_progress: RetainedCloneProgress,
    pub diagnostic: Option<MemberOpenDiagnostic>,
}

/// 📇️ The head the member's saved history carries, checked against the history bytes, with its snapshot decoded: the
/// member then opens from the snapshot and replays only the edits after it. An absent or stale head, and one whose snapshot
/// does not decode, loads by replay.
fn verified_member_head<P: ArtifactPack>(source: &dyn protocol::codec::RetainedWireByteSource, end: usize) -> Option<semio_os_store_document::persisted_document_hydration::HydrationHead<P>> {
    let bytes = (0..end).map(|index| source.byte_at(index)).collect::<Option<Vec<u8>>>()?;
    let head = semio_framework_async::poll::resolve_ready(semio_os_store_text_io::text_format::current_history_head(&bytes))?;
    let snapshot = P::decode_pack(&head.state.snapshot).ok()?;
    Some(semio_os_store_document::persisted_document_hydration::HydrationHead { state: head.state, edits: head.edits, snapshot: Some(snapshot) })
}

impl<F, P, M, C> InitialMemberStoreOpen<F, P, M, C>
where
    F: MemberFactory + 'static,
    C: MemberStoreProducer<P,M>,
    P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_framework_schema_composition::ArtifactCompositionFields + semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P>,
{
    fn history_page_due(&self) -> bool { self.history_page.is_some() }
    pub fn payload_terminal_is_empty(&self)->bool{self.ownership_is_empty()&&!self.history_page_due()}
    pub fn validate_source_context(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{Ok(self.source_loan.as_ref().ok_or_else(||member_admission_diagnostic(MemberOpenDiagnostic::Stale))?.validate_context(cx)?)}
    pub fn take_source_before_shell_return(&mut self,cx:&StepContext<'_>)->Result<OriginalCallerSourceLoan,OriginalTurnFailure>{if !self.payload_terminal_is_empty(){return Err(member_admission_diagnostic(MemberOpenDiagnostic::Stale).into())}self.source_loan.as_ref().ok_or_else(||member_admission_diagnostic(MemberOpenDiagnostic::Stale))?.validate_context(cx)?;Ok(self.source_loan.take().unwrap())}

    fn ownership_is_empty(&self) -> bool {
        self.snapshot_open.is_none()
            && self.snapshot.is_none()
            && self.local_genesis.is_none()
            && self.genesis_request.is_none()
            && self.genesis_pack.is_none()
            && self.history.is_none()
            && self.selection.is_none()
            && self.selected.is_none()
            && self.rejected_history_input.is_none()
            && self.dictionary.is_none()
            && self.witness.is_none()
            && self.history_receiving.is_none()
            && self.decoded_history.is_none()
            && self.hydration.is_none()
            && self.owners.is_none()
            && self.constructor_error.is_none()
            && self.member.is_none()
            && self.active.is_none()
    }
}

impl<F, P, M, C> InitialMemberStoreOpen<F, P, M, C>
where
    F: MemberFactory + 'static,
    C: MemberStoreProducer<P,M>,
    P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_framework_schema_composition::ArtifactCompositionFields + semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P>,
{
    fn close_owned_field(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let grant = effect.grant();
        let empty = RetainedCloneProgress::default();
        if self.ownership_is_empty() && !self.history_page_due() { return Ok(RetainedCloneStep::Complete(empty)); }
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(empty)); }
        let demand = self.retirement_demands(grant.maximum_copy_bytes)?;
        if grant.maximum_depth < demand.depth { return Err(ValueError::literal(ValueRefusalKind::DepthLimit, "initial member close exceeds admitted depth")); }
        self.phase = Phase::Rejected;
        self.diagnostic.get_or_insert(MemberOpenDiagnostic::Cancelled);
        if self.active.is_some() { return semio_os_store_read::settle_close_poll(semio_os_store_read::artifact_retirement_box_close_step(&mut self.active,effect.grant().maximum_copy_bytes,effect)); }
        if self.constructor_error.is_some() { return semio_os_store_read::artifact_retirement_admit_owned(&mut self.constructor_error, &mut self.active, effect).result; }
        if self.genesis_request.is_some() { return semio_os_store_read::settle_close_poll(semio_os_store_read::retirement_owner_close(&mut self.genesis_request, effect)); }
        if self.genesis_pack.is_some() { return semio_os_store_read::artifact_retirement_admit_owned(&mut self.genesis_pack, &mut self.active, effect).result; }
        if self.hydration.is_some() { return semio_os_store_read::settle_close_poll(semio_os_store_read::retirement_owner_close(&mut self.hydration, effect)); }
        if let Some(member) = self.member.as_mut() {
            if semio_os_store_space_member::lifted_store::SpaceMember::close_owned_terminal_is_empty(member.as_ref()) {
                let extent = size_of_val(member.as_ref());
                if grant.maximum_release_bytes < extent { return Ok(RetainedCloneStep::Progress(empty)); }
                self.member.take();
                return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: extent, ..empty }));
            }
            let child = RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth - 1, ..grant };
            let step = semio_os_store_read::settle_close_poll(semio_os_store_space_member::lifted_store::SpaceMember::close_owned_step(member.as_mut(), &mut effect.nested(child)))?;
            admit_retained_clone_close(child, step, semio_os_store_space_member::lifted_store::SpaceMember::close_owned_terminal_is_empty(member.as_ref()), "initial member Store child")?;
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if self.decoded_history.is_some() { return semio_os_store_read::artifact_retirement_admit_owned(&mut self.decoded_history, &mut self.active, effect).result; }
        macro_rules! close_field {
            ($field:ident) => {
                if self.$field.is_some() { return semio_os_store_read::settle_close_poll(semio_os_store_read::retirement_owner_close(&mut self.$field, effect)); }
            };
        }
        close_field!(witness);
        close_field!(dictionary);
        close_field!(selected);
        close_field!(rejected_history_input);
        close_field!(selection);
        close_field!(history);
        close_field!(snapshot_open);
        if self.local_genesis.is_some() {
            let owners = self.owners.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "local member genesis lost its original catalog"))?;
            let child = RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth - 1, ..grant };
            let genesis = self.local_genesis.take().expect("observed original local genesis");
            return match owners.retire_genesis_owned(genesis, child) {
                Ok((owner, progress)) => { *self.active = Some(owner); Ok(RetainedCloneStep::Progress(progress)) },
                Err((error, genesis)) => { *self.local_genesis = Some(genesis); Err(error) },
            };
        }
        if self.snapshot.is_some() {
            let factory = &self.owners.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "member open lost original snapshot factory"))?.initial_snapshot_retirement;
            let birth = factory.retirement_birth_bytes(self.snapshot.as_ref().expect("observed original snapshot remains retained"));
            if grant.maximum_capacity_bytes < birth { return Ok(RetainedCloneStep::Progress(empty)); }
            let child = RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth - 1, ..grant };
            let owners = self.owners.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "member open lost original snapshot factory"))?;
            let turn = match owners.retire_initial_snapshot_owned(&mut self.snapshot, &mut effect.nested(child)) {
                semio_framework_value::RetainedWorkPoll::Pending { .. } => return Ok(RetainedCloneStep::Progress(empty)),
                semio_framework_value::RetainedWorkPoll::Complete(turn) => turn,
            };
            let (owner, progress) = turn.result.map_err(semio_framework_value::OriginalRetirementFailure::into_value_error)?;
            *self.active = Some(owner);
            semio_framework_value::retained_clone::admit_retained_clone_progress(child, progress, "member initial snapshot birth")?;
            if progress.retained_capacity_bytes != birth { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "member snapshot birth differs from its exact quote")); }
            return Ok(RetainedCloneStep::Progress(progress));
        }
        if let Some(owners) = self.owners.as_mut() {
            let child = RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth - 1, ..grant };
            let step = owners.close_uninstalled_owners_step(&mut effect.nested(child))?;
            let terminal = owners.uninstalled_owners_terminal_is_empty();
            admit_retained_clone_close(child, step, terminal, "member original catalog")?;
            if terminal { self.owners.take(); }
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if self.history_page.is_some() {
            let extent = semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES;
            if grant.maximum_release_bytes < extent { return Ok(RetainedCloneStep::Progress(empty)); }
            self.history_page = None;
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, released_bytes: extent, ..empty }));
        }
        Ok(RetainedCloneStep::Complete(empty))
    }

    pub fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(receiving)=self.history_receiving.as_ref(){return receiving.demands(body)}
        if let Some(active) = self.active.as_ref() { return semio_os_store_read::artifact_retirement_box_demands(active, body); }
        if self.constructor_error.is_some() { return semio_os_store_read::artifact_retirement_owned_birth_demands(&self.constructor_error); }
        if self.genesis_request.is_some() { return semio_os_store_read::retirement_owner_demands(&self.genesis_request, body); }
        if self.genesis_pack.is_some() { return semio_os_store_read::artifact_retirement_owned_birth_demands(&self.genesis_pack); }
        if let Some(hydration) = self.hydration.as_ref() {
            if let Some(demand) = hydration.original_failure_retirement_demands()? { return Ok(demand); }
            return semio_os_store_read::retirement_owner_demands(&self.hydration, body);
        }
        if let Some(member) = self.member.as_ref() {
            if semio_os_store_space_member::lifted_store::SpaceMember::close_owned_terminal_is_empty(member.as_ref()) { return Ok(RetirementDemand { release_bytes: size_of_val(member.as_ref()), depth: 1, ..Default::default() }); }
            let mut demand = semio_os_store_space_member::lifted_store::SpaceMember::close_owned_demands(member.as_ref(), body)?;
            demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(ValueRefusalKind::DepthLimit, "member Store depth overflow"))?;
            return Ok(demand);
        }
        if self.decoded_history.is_some() { return semio_os_store_read::artifact_retirement_owned_birth_demands(&self.decoded_history); }
        macro_rules! child { ($field:ident) => { if self.$field.is_some() { return semio_os_store_read::retirement_owner_demands(&self.$field, body); } }; }
        child!(witness); child!(dictionary); child!(selected); child!(rejected_history_input); child!(selection); child!(history); child!(snapshot_open);
        if self.local_genesis.is_some() { return Ok(RetirementDemand { capacity_bytes: size_of::<semio_os_store_read::ArtifactGenesisRetirement<P>>(), depth: 2, ..Default::default() }); }
        if let Some(snapshot) = self.snapshot.as_ref() {
            let owners = self.owners.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "member open lost original snapshot factory"))?;
            return owners.initial_snapshot_retirement_demand(snapshot);
        }
        if let Some(owners) = self.owners.as_ref() {
            let mut demand = owners.uninstalled_owners_demands(body)?;
            demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(ValueRefusalKind::DepthLimit, "member catalog depth overflow"))?;
            return Ok(demand);
        }
        if self.history_page.is_some() { return Ok(RetirementDemand { release_bytes: semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES, depth: 1, ..Default::default() }); }
        Ok(RetirementDemand{depth:usize::from(self.source_loan.is_some()),..Default::default()})
    }

    pub fn begin_birth_demand(request: &MemberOpenRequest,producer:&C) -> Result<semio_framework_value::retained_clone::RetainedCloneBirthDemand, MemberOpenDiagnostic> {
        let source = producer.member_store_owners_birth_demand().map_err(|_| MemberOpenDiagnostic::Capacity)?;
        let capacity_bytes = C::SnapshotOpen::begin_birth_bytes(request)?.checked_add(semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES).and_then(|bytes| bytes.checked_add(source.capacity_bytes)).ok_or(MemberOpenDiagnostic::Capacity)?;
        Ok(semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes, depth: source.depth.max(1) })
    }

    /// 🎟️ Quotes the concrete initial owner, original page initialization and selected snapshot constructor before ingress.
    pub fn begin_copy_byte_demand(request:&MemberOpenRequest,producer:&C)->Result<usize,MemberOpenDiagnostic>{C::SnapshotOpen::begin_copy_byte_demand(request)?.checked_add(producer.member_store_owners_copy_byte_demand().map_err(|_|MemberOpenDiagnostic::Capacity)?).and_then(|bytes|bytes.checked_add(2*size_of::<Self>())).and_then(|bytes|bytes.checked_add(semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES)).ok_or(MemberOpenDiagnostic::Capacity)}

    pub fn begin(admission:&mut MemberOpenSourceAdmission,cx:&mut StepContext<'_>,grant:RetainedCloneGrant,producer:C)->Result<(Self,RetainedCloneProgress),OriginalTurnFailure>{
        let request=admission.request.as_ref().ok_or_else(||member_admission_diagnostic(MemberOpenDiagnostic::Stale))?;
        request.check_step_authority(cx).map_err(member_admission_diagnostic)?;
        admission.source_loan.as_ref().ok_or_else(||member_admission_diagnostic(MemberOpenDiagnostic::Stale))?.validate_context(cx)?;
        let replacement=request.replacement();let expires_at_us=request.expires_at_us();
        let required=Self::begin_birth_demand(request,&producer).map_err(member_admission_diagnostic)?;
        if cx.should_yield()||grant.maximum_items==0||grant.maximum_depth<required.depth||grant.maximum_capacity_bytes<required.capacity_bytes{return Err(member_admission_diagnostic(MemberOpenDiagnostic::Capacity).into())}
        let snapshot_birth=C::SnapshotOpen::begin_birth_bytes(request).map_err(member_admission_diagnostic)?;
        let snapshot_copy=C::SnapshotOpen::begin_copy_byte_demand(request).map_err(member_admission_diagnostic)?;
        let constructor_copy=Self::begin_copy_byte_demand(request,&producer).map_err(member_admission_diagnostic)?;
        let source_copy=producer.member_store_owners_copy_byte_demand()?;
        let fixed_copy=constructor_copy.checked_sub(source_copy).ok_or_else(||member_admission_diagnostic(MemberOpenDiagnostic::Capacity))?;
        if grant.maximum_copy_bytes<constructor_copy{return Err(member_admission_diagnostic(MemberOpenDiagnostic::Capacity).into())}
        let source_capacity=producer.member_store_owners_birth_demand()?.capacity_bytes;
        let source_grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes:grant.maximum_copy_bytes-fixed_copy, maximum_capacity_bytes: source_capacity, ..grant };
        let (owners, mut diagnostic, constructor_error, source_progress) = match producer.member_store_owners(source_grant) {
            Ok((owners, progress)) => {
                let diagnostic = if progress.fits(source_grant) && progress.retained_capacity_bytes == source_capacity { None } else { Some(MemberOpenDiagnostic::Capacity) };
                (Some(owners), diagnostic, None, progress)
            }
            Err(refused) => (refused.owners, Some(MemberOpenDiagnostic::Capacity), Some(refused.error), refused.progress),
        };
        let request=admission.request.take().unwrap();
        let source_loan=admission.source_loan.take().unwrap();
        let snapshot_copy_paid=usize::from(diagnostic.is_none())*snapshot_copy;
        let (snapshot_open, genesis_request) = if diagnostic.is_none() {
            match C::SnapshotOpen::begin(request) {
                Ok(snapshot_open) => (Some(snapshot_open), None),
                Err(rejected) => { diagnostic = Some(rejected.diagnostic); (None, Some(rejected.request)) }
            }
        } else { (None, Some(request)) };
        let progress=RetainedCloneProgress{copied_items:1,copied_bytes:source_progress.copied_bytes+fixed_copy-snapshot_copy+snapshot_copy_paid,retained_capacity_bytes:source_progress.retained_capacity_bytes+usize::from(snapshot_open.is_some())*snapshot_birth+semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES,..source_progress};
        Ok((Self {
            producer,
            source_loan: ManuallyDrop::new(Some(source_loan)),
            snapshot_open: ManuallyDrop::new(snapshot_open),
            snapshot: ManuallyDrop::new(None),
            local_genesis: ManuallyDrop::new(None),
            genesis_request: ManuallyDrop::new(genesis_request),
            genesis_pack: ManuallyDrop::new(None),
            genesis_hasher: semio_framework_hash::Hasher::new(),
            history: ManuallyDrop::new(None),
            selection: ManuallyDrop::new(None),
            selected: ManuallyDrop::new(None),
            rejected_history_input: ManuallyDrop::new(None),
            dictionary: ManuallyDrop::new(None),
            witness: ManuallyDrop::new(None),
            history_page: Some(Box::new([0; semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES])),
            history_receiving: ManuallyDrop::new(None),
            decoded_history: ManuallyDrop::new(None),
            hydration: ManuallyDrop::new(None),
            owners: ManuallyDrop::new(owners),
            constructor_error: ManuallyDrop::new(constructor_error),
            member: ManuallyDrop::new(None),
            active: ManuallyDrop::new(None),
            replacement,
            expires_at_us,
            phase: if diagnostic.is_some() { Phase::Rejected } else { Phase::Snapshot },
            input_buffer_progress: Default::default(),
            diagnostic,
        },progress))
    }

    /// 📏️ Quotes the shared owner catalog and history page without a snapshot decoder.
    pub fn begin_local_birth_demand(producer: &C) -> Result<semio_framework_value::retained_clone::RetainedCloneBirthDemand, MemberOpenDiagnostic> {
        let source = producer.member_store_owners_birth_demand().map_err(|_| MemberOpenDiagnostic::Capacity)?;
        let capacity_bytes = source.capacity_bytes.checked_add(semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES).ok_or(MemberOpenDiagnostic::Capacity)?;
        Ok(semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes, depth: source.depth.max(1) })
    }

    /// 🎟️ Quotes the local opener header and original shared catalog construction.
    pub fn begin_local_copy_byte_demand(producer: &C) -> Result<usize, MemberOpenDiagnostic> {
        producer.member_store_owners_copy_byte_demand().map_err(|_| MemberOpenDiagnostic::Capacity)?.checked_add(2 * size_of::<Self>()).and_then(|bytes| bytes.checked_add(semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES)).ok_or(MemberOpenDiagnostic::Capacity)
    }

    /// 🧱️ Quotes the concrete local opener and its enclosing roster variant.
    pub fn start_local_demands<O>(producer: &C) -> Result<RetirementDemand, MemberOpenDiagnostic> {
        let capacity = Self::begin_local_birth_demand(producer)?;
        let copy = Self::begin_local_copy_byte_demand(producer)?;
        let copy_bytes = copy.checked_add(2 * size_of::<Option<O>>()).ok_or(MemberOpenDiagnostic::Capacity)?;
        let capacity_bytes = capacity.capacity_bytes.checked_add(size_of::<Self>()).ok_or(MemberOpenDiagnostic::Capacity)?;
        let depth = capacity.depth.checked_add(1).ok_or(MemberOpenDiagnostic::Capacity)?;
        Ok(RetirementDemand { copy_bytes, capacity_bytes, depth, ..Default::default() })
    }

    /// 📥️ Admits a local genesis into its declaring roster's normal typed open operation.
    pub fn start_local<O>(
        admission: &mut crate::local_genesis::MemberGenesisSourceAdmission<P>,
        opened: &mut Option<O>,
        cx: &mut StepContext<'_>,
        parent: &OriginalCallerSourceParent,
        producer: C,
        lift: impl FnOnce(Box<Self>) -> O,
    ) -> Result<bool, OriginalTurnFailure>
    where P: semio_framework_value::retirement::RetireOwned + Sync {
        if opened.is_some() { return Err(member_admission_diagnostic(MemberOpenDiagnostic::Stale).into()); }
        let dialect = &admission.request().ok_or_else(|| member_admission_diagnostic(MemberOpenDiagnostic::Stale))?.admitted_expected().map_err(member_admission_diagnostic)?.dialect;
        if !F::OPEN_DECLARATIONS.iter().any(|entry| (entry.kind, entry.standard, entry.subset, entry.schema) == (dialect.artifact_kind.as_str(), dialect.standard.as_str(), dialect.subset.as_str(), admission.schema())) {
            return Err(member_admission_diagnostic(MemberOpenDiagnostic::Identity).into());
        }
        if !admission.admit_source(parent, cx)? || cx.should_yield() { return Ok(false); }
        let demand = Self::start_local_demands::<O>(&producer).map_err(member_admission_diagnostic)?;
        let outer_copy = 2 * size_of::<Option<O>>();
        let grant = cx.retained_grant();
        if cx.fuel_remaining() < (demand.copy_bytes as u64).saturating_add(1) || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Ok(false); }
        let (open, mut receipt) = Self::begin_local(admission, cx, RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - outer_copy, maximum_capacity_bytes: grant.maximum_capacity_bytes - size_of::<Self>(), maximum_depth: grant.maximum_depth - 1, ..grant }, producer)?;
        receipt.copied_bytes += outer_copy;
        receipt.retained_capacity_bytes += size_of::<Self>();
        *opened = Some(lift(Box::new(open)));
        semio_framework_os_store_member_open::receive_member_close(cx, Ok(RetainedCloneStep::Progress(receipt)))?;
        Ok(true)
    }

    /// 🌱️ Transfers a producer-sealed local genesis into the ordinary member history and Store pipeline.
    pub fn begin_local(admission: &mut crate::local_genesis::MemberGenesisSourceAdmission<P>, cx: &mut StepContext<'_>, grant: RetainedCloneGrant, producer: C) -> Result<(Self, RetainedCloneProgress), OriginalTurnFailure>
    where P: semio_framework_value::retirement::RetireOwned + Sync {
        admission.validate(cx)?;
        let request = admission.request().ok_or_else(|| member_admission_diagnostic(MemberOpenDiagnostic::Stale))?;
        let replacement = request.replacement();
        let expires_at_us = request.expires_at_us();
        let limits = Self::history_verification_limits().map_err(member_admission_diagnostic)?;
        let required = Self::begin_local_birth_demand(&producer).map_err(member_admission_diagnostic)?;
        let copy = Self::begin_local_copy_byte_demand(&producer).map_err(member_admission_diagnostic)?;
        if cx.should_yield() || grant.maximum_items == 0 || grant.maximum_depth < required.depth || grant.maximum_capacity_bytes < required.capacity_bytes || grant.maximum_copy_bytes < copy { return Err(member_admission_diagnostic(MemberOpenDiagnostic::Capacity).into()); }
        let source_copy = producer.member_store_owners_copy_byte_demand()?;
        let fixed_copy = copy.checked_sub(source_copy).ok_or_else(|| member_admission_diagnostic(MemberOpenDiagnostic::Capacity))?;
        let source_capacity = producer.member_store_owners_birth_demand()?.capacity_bytes;
        let source_grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: grant.maximum_copy_bytes - fixed_copy, maximum_capacity_bytes: source_capacity, ..grant };
        let (owners, mut diagnostic, constructor_error, source_progress) = match producer.member_store_owners(source_grant) {
            Ok((owners, progress)) => { let diagnostic = if progress.fits(source_grant) && progress.retained_capacity_bytes == source_capacity { None } else { Some(MemberOpenDiagnostic::Capacity) }; (Some(owners), diagnostic, None, progress) },
            Err(refused) => (refused.owners, Some(MemberOpenDiagnostic::Capacity), Some(refused.error), refused.progress),
        };
        let (request, source_loan, local_genesis) = if diagnostic.is_none() {
            let (request, loan, genesis) = admission.take(cx).expect("validated local admission remains exact in this synchronous constructor");
            (request, loan, Some(genesis))
        } else {
            let (request, loan) = admission.take_rejected_request(cx).expect("validated local admission retains its request and loan during constructor refusal");
            (request, loan, None)
        };
        let (history, genesis_request) = if diagnostic.is_none() {
            match if request.strict_history { MemberHistoryVerification::strict(request, limits) } else { MemberHistoryVerification::new(request, limits) } {
                Ok(history) => (Some(history), None),
                Err(rejected) => { diagnostic = Some(rejected.diagnostic); (None, Some(rejected.request)) },
            }
        } else { (None, Some(request)) };
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: source_progress.copied_bytes + fixed_copy, retained_capacity_bytes: source_progress.retained_capacity_bytes + semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES, ..source_progress };
        Ok((Self {
            producer, source_loan: ManuallyDrop::new(Some(source_loan)), snapshot_open: ManuallyDrop::new(None), snapshot: ManuallyDrop::new(None), local_genesis: ManuallyDrop::new(local_genesis), genesis_request: ManuallyDrop::new(genesis_request), genesis_pack: ManuallyDrop::new(None), genesis_hasher: semio_framework_hash::Hasher::new(), history: ManuallyDrop::new(history), selection: ManuallyDrop::new(None), selected: ManuallyDrop::new(None), rejected_history_input: ManuallyDrop::new(None), dictionary: ManuallyDrop::new(None), witness: ManuallyDrop::new(None), history_page: Some(Box::new([0; semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES])), history_receiving: ManuallyDrop::new(None), decoded_history: ManuallyDrop::new(None), hydration: ManuallyDrop::new(None), owners: ManuallyDrop::new(owners), constructor_error: ManuallyDrop::new(constructor_error), member: ManuallyDrop::new(None), active: ManuallyDrop::new(None), replacement, expires_at_us, phase: if diagnostic.is_some() { Phase::Rejected } else { Phase::History }, input_buffer_progress: Default::default(), diagnostic,
        }, progress))
    }

    pub fn reject(&mut self, diagnostic: MemberOpenDiagnostic) -> MemberOpenStep<Box<ArtifactStore<P, M>>> {
        self.diagnostic.get_or_insert(diagnostic);
        self.phase = Phase::Rejected;
        MemberOpenStep::Rejected(self.diagnostic.unwrap())
    }

    fn check_witness(&mut self, cx: &StepContext<'_>) -> Result<(), MemberOpenDiagnostic> {
        self.witness.as_mut().ok_or(MemberOpenDiagnostic::Stale)?.check_step_authority(cx)
    }

    pub fn check_authority(&self, cx: &StepContext<'_>) -> Result<(), MemberOpenDiagnostic> {
        if cx.replacement_is_stale(self.replacement) {
            return Err(MemberOpenDiagnostic::Stale);
        }
        if cx.is_cancelled() {
            return Err(MemberOpenDiagnostic::Cancelled);
        }
        if cx.now_us().is_none_or(|now| now >= self.expires_at_us) {
            return Err(MemberOpenDiagnostic::Expired);
        }
        Ok(())
    }

    fn replay_progress(&self) -> MemberOpenProgress {
        let total = self.decoded_history.as_ref().map_or(1, |history| history.edits.len() + history.transitions.len() + history.conflicts.len() + 1);
        MemberOpenProgress { phase: MemberOpenPhase::Replay, completed: 0, total: total as u64 }
    }

    fn drive_active_hydration_retirement(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<bool, MemberOpenDiagnostic> {
        if self.active.is_none() { return Ok(false); }
        if cx.should_yield() { return Ok(true); }
        let child = RetainedCloneGrant { maximum_items: grant.maximum_items.min(1), ..grant };
        let Some((step, performed)) = with_close_effect(cx, child, |_, effect| semio_os_store_read::settle_close_poll(semio_os_store_read::artifact_retirement_box_close_step(&mut self.active,effect.grant().maximum_copy_bytes,effect))).map_err(|_| MemberOpenDiagnostic::Initialization)? else { return Ok(true) };
        let step = step.map_err(|_| MemberOpenDiagnostic::Initialization)?;
        let progress = match step { RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress) => progress };
        semio_framework_os_store_member_open::record_member_step_performed(cx, progress, performed)?;
        Ok(true)
    }

    /// 🚀️ Admits the selected history input into its dictionary owner; a spent step budget or deadline
    /// keeps the selected input retained for the next step rather than rejecting the open.
    fn begin_selected_dictionary(&mut self, cx: &mut StepContext<'_>) -> MemberOpenStep<Box<ArtifactStore<P, M>>> {
        let Some(selected) = self.selected.as_mut() else { return self.reject(MemberOpenDiagnostic::Stale) };
        let original=selected.history_limits();
        let limits=MemberHistoryDictionaryLimits{dictionary_entries:(original.records as usize).min(MemberHistoryDictionaryLimits::default().dictionary_entries),dictionary_bytes:u64::from(original.maximum_text_bytes),records:u64::from(original.records)};
        match selected.begin_dictionary(limits, cx) {
            Ok(Some(dictionary)) => {
                let selected = self.selected.take().expect("selected member history input remains retained");
                debug_assert!(selected.terminal_is_empty());
                drop(selected);
                *self.dictionary = Some(dictionary);
                self.phase = Phase::Dictionary;
                MemberOpenStep::Pending(MemberOpenProgress { phase: MemberOpenPhase::History, completed: 0, total: 1 })
            }
            Ok(None) => MemberOpenStep::Pending(MemberOpenProgress { phase: MemberOpenPhase::History, completed: 0, total: 1 }),
            Err(diagnostic) => {
                self.reject(diagnostic)
            }
        }
    }

    fn history_verification_limits()->Result<RetainedSprLimits,MemberOpenDiagnostic>{
        if F::OPEN_DECLARATIONS.is_empty(){return Err(MemberOpenDiagnostic::Identity)}
        F::OPEN_DECLARATIONS.iter().try_fold(RetainedSprLimits{file_bytes:0,frame_body_bytes:0,records:0},|envelope,declaration|{let original=declaration.history_limits;original.validate().map_err(|_|MemberOpenDiagnostic::Capacity)?;Ok(RetainedSprLimits{file_bytes:envelope.file_bytes.max(u64::from(original.file_bytes)),frame_body_bytes:envelope.frame_body_bytes.max(u64::from(original.frame_body_bytes)),records:envelope.records.max(u64::from(original.records))})})
    }

    fn step_original_history(&mut self,cx:&mut StepContext<'_>,grant:RetainedCloneGrant)->Result<MemberOpenStep<Box<ArtifactStore<P,M>>>,OriginalTurnFailure>{
        if let Err(diagnostic)=self.check_witness(cx){return Ok(self.reject(diagnostic))}
        let grant=semio_framework_os_store_member_open::member_step_grant(cx,grant);
        cx.set_stage("member-open.history.decode");
        if cx.should_yield(){return Ok(MemberOpenStep::Pending(self.replay_progress()))}
        if self.history_receiving.is_none(){
            let witness=self.witness.as_ref().unwrap();let end=usize::try_from(witness.verified_end()).map_err(|_|member_admission_diagnostic(MemberOpenDiagnostic::Capacity))?;
            *self.history_receiving=Some(MemberHistoryReceiving::new((0,end),witness.history_limits(),witness.maximum_history_allocation_bytes()));
            self.phase=Phase::DecodeHistory;
        }
        let source=self.witness.as_mut().unwrap().original_history_source(cx).map_err(member_admission_diagnostic)?;
        let step=self.history_receiving.as_mut().unwrap().step(&source,cx,grant,&mut self.decoded_history)?;
        match step{
            semio_os_spr::history::RetainedHistorySourceStep::Fault=>Ok(self.reject(MemberOpenDiagnostic::Replay)),
            semio_os_spr::history::RetainedHistorySourceStep::Ready if self.history_receiving.as_ref().unwrap().terminal_is_empty()=>{self.history_receiving.take();self.phase=Phase::BeginHydration;Ok(MemberOpenStep::Pending(self.replay_progress()))},
            _=>Ok(MemberOpenStep::Pending(self.replay_progress())),
        }
    }

    fn step_original_snapshot(&mut self,cx:&mut StepContext<'_>,grant:RetainedCloneGrant)->Result<MemberOpenStep<Box<ArtifactStore<P,M>>>,OriginalTurnFailure>{
        let grant=semio_framework_os_store_member_open::member_step_grant(cx,grant);
        let Some(depth)=grant.maximum_depth.checked_sub(1)else{return Ok(MemberOpenStep::Pending(self.replay_progress()))};let child=RetainedCloneGrant{maximum_depth:depth,..grant};
        Ok(match self.snapshot_open.as_mut().ok_or_else(||member_admission_diagnostic(MemberOpenDiagnostic::Stale))?.step(cx,child)?{
            MemberSnapshotOpenStep::Pending(progress)=>{if !progress.retained_progress.fits(child){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original snapshot receipt exceeded selected child grant").with_retained_progress(progress.retained_progress).into())}MemberOpenStep::Pending(progress.opening)},
            MemberSnapshotOpenStep::Rejected(diagnostic)=>self.reject(diagnostic),
            MemberSnapshotOpenStep::Ready=>match self.snapshot_open.as_mut().unwrap().take_ready(cx)?{
                Some((snapshot,request))=>{if self.snapshot_open.as_ref().unwrap().terminal_is_empty(){self.snapshot_open.take();}*self.snapshot=Some(snapshot);*self.genesis_request=Some(request);self.phase=Phase::CaptureGenesis;MemberOpenStep::Pending(MemberOpenProgress{phase:MemberOpenPhase::History,completed:0,total:1})},
                None=>MemberOpenStep::Pending(MemberOpenProgress{phase:MemberOpenPhase::Snapshot,completed:0,total:1}),
            },
        })
    }

    pub fn step_store(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<MemberOpenStep<Box<ArtifactStore<P, M>>>, OriginalTurnFailure> {
        self.source_loan.as_ref().ok_or_else(|| member_admission_diagnostic(MemberOpenDiagnostic::Stale))?.validate_context(cx)?;
        if matches!(self.phase, Phase::AdmitHistory | Phase::DecodeHistory) { return self.step_original_history(cx, grant); }
        if self.phase == Phase::Snapshot && self.owners.as_ref().is_some_and(|owners| owners.constructor_is_complete()) {
            cx.set_stage("member-open.snapshot.decode");
            return self.step_original_snapshot(cx, grant);
        }
        let label = match self.phase {
            Phase::History => "member-open.history.verify",
            Phase::Select => "member-open.history.select",
            Phase::Selected | Phase::Dictionary => "member-open.history.dictionary",
            _ => cx.stage(),
        };
        if cx.stage() != label { cx.set_stage(label); }
        Ok(self.step_store_inner(cx, grant))
    }

    fn step_store_inner(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> MemberOpenStep<Box<ArtifactStore<P, M>>> {
        let grant = semio_framework_os_store_member_open::member_step_grant(cx, grant);
        self.input_buffer_progress = Default::default();
        if let Some(diagnostic) = self.diagnostic {
            return MemberOpenStep::Rejected(diagnostic);
        }
        if let Some(owners) = self.owners.as_mut() {
            if !owners.constructor_is_complete() {
                cx.set_stage("member-open.catalog-constructor");
                if cx.should_yield() { return MemberOpenStep::Pending(self.replay_progress()); }
                let demand = match owners.constructor_demands(grant.maximum_copy_bytes) { Ok(demand) => demand, Err(error) => { *self.constructor_error=Some(error); return self.reject(MemberOpenDiagnostic::Capacity); } };
                if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth { return MemberOpenStep::Pending(self.replay_progress()); }
                let progress = match (match cx.with_original_effect(grant, |_, effect| owners.admit_constructor(effect)) { Ok(Some((result, performed))) => { cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX)); result } Ok(None) => Ok(RetainedCloneProgress::default()), Err(error) => Err((error, RetainedCloneProgress::default())) }) { Ok(progress) => progress, Err((error,progress)) => { *self.constructor_error=Some(error); self.input_buffer_progress=progress; if let Err(diagnostic)=semio_framework_os_store_member_open::record_member_step(cx,progress){return self.reject(diagnostic)} return self.reject(MemberOpenDiagnostic::Capacity); } };
                self.input_buffer_progress=progress;
                if let Err(diagnostic) = semio_framework_os_store_member_open::record_member_step(cx, progress) { return self.reject(diagnostic); }
                return MemberOpenStep::Pending(self.replay_progress());
            }
        }
        match self.drive_active_hydration_retirement(cx, grant) {
            Ok(true) => {
                cx.set_stage("member-open.history.retire");
                return MemberOpenStep::Pending(self.replay_progress());
            }
            Ok(false) => {}
            Err(diagnostic) => return self.reject(diagnostic),
        }
        match self.phase {
            Phase::Snapshot => unreachable!("original Snapshot refusal is forwarded before other Member work"),
            Phase::CaptureGenesis => {
                if cx.stage()!="member-open.snapshot.capture-genesis" { cx.set_stage("member-open.snapshot.capture-genesis"); }
                let request = self.genesis_request.as_mut().expect("genesis copy retains the admitted request");
                let frame = match request.step_input(cx) {
                    semio_framework_os_store_member_open::MemberOpenInputStep::Framed(frame) => frame,
                    semio_framework_os_store_member_open::MemberOpenInputStep::Pending(progress) => return MemberOpenStep::Pending(progress),
                    semio_framework_os_store_member_open::MemberOpenInputStep::Rejected(diagnostic) => return self.reject(diagnostic),
                };
                let total = frame.snapshot_range().1;
                if self.genesis_pack.is_none() {
                    match admit_member_input_buffer(&mut self.genesis_pack, total, grant) {
                        Ok(Some(progress)) => { self.input_buffer_progress = progress; if let Err(diagnostic) = semio_framework_os_store_member_open::record_member_step(cx, progress) { return self.reject(diagnostic); } }
                        Ok(None) => {}
                        Err(_) => return self.reject(MemberOpenDiagnostic::Capacity),
                    }
                    return MemberOpenStep::Pending(MemberOpenProgress { phase: MemberOpenPhase::Snapshot, completed: 0, total: total as u64 });
                }
                let offset = self.genesis_pack.as_ref().expect("genesis copy retains bytes").len();
                if offset < total {
                    if grant.maximum_items == 0 || grant.maximum_depth == 0 { return MemberOpenStep::Pending(self.replay_progress()); }
                    let maximum = (total-offset).min(semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES).min(grant.maximum_copy_bytes / 2).min((cx.fuel_remaining().min(semio_os_store_owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES as u64 * 2) / 2) as usize);
                    if maximum == 0 { return MemberOpenStep::Pending(self.replay_progress()); }
                    let copied = match request.copy_snapshot_chunk(offset, &mut self.history_page.as_deref_mut().expect("live member history page")[..maximum], cx) { Ok(copied) if copied != 0 => copied, Ok(_) => return MemberOpenStep::Pending(self.replay_progress()), Err(error) => return self.reject(error) };
                    self.genesis_hasher.update(&self.history_page.as_deref().expect("live member history page")[..copied]);
                    self.genesis_pack.as_mut().expect("genesis copy retains bytes").extend_from_slice(&self.history_page.as_deref().expect("live member history page")[..copied]);
                    self.input_buffer_progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copied * 2, ..Default::default() };
                    if let Err(diagnostic) = semio_framework_os_store_member_open::record_member_step(cx, self.input_buffer_progress) { return self.reject(diagnostic); }
                    return MemberOpenStep::Pending(MemberOpenProgress { phase: MemberOpenPhase::Snapshot, completed: (offset+copied) as u64, total: total as u64 });
                }
                let request = self.genesis_request.take().expect("genesis copy retains request authority");
                let limits=match Self::history_verification_limits(){Ok(limits)=>limits,Err(diagnostic)=>{*self.genesis_request=Some(request);return self.reject(diagnostic)}};
                match MemberHistoryVerification::new(request, limits) {
                    Ok(history) => *self.history = Some(history),
                    Err(rejected) => { *self.genesis_request = Some(rejected.request); return self.reject(rejected.diagnostic); },
                }
                self.phase = Phase::History;
                cx.consume_fuel(1);
                MemberOpenStep::Pending(MemberOpenProgress { phase: MemberOpenPhase::History, completed: 0, total: 1 })
            }
            Phase::History => match self.history.as_mut().unwrap().step(cx) {
                MemberHistoryInputStep::Pending(progress) => MemberOpenStep::Pending(progress),
                MemberHistoryInputStep::Rejected(diagnostic) => self.reject(diagnostic),
                MemberHistoryInputStep::Ready => match self.history.as_mut().unwrap().take_ready(cx) {
                    Ok(Some(input)) => match MemberFactorySelection::<F>::begin(input, cx) {
                        Ok(selection) => {
                            self.history.take();
                            *self.selection = Some(selection);
                            self.phase = Phase::Select;
                            MemberOpenStep::Pending(MemberOpenProgress { phase: MemberOpenPhase::Validate, completed: 0, total: F::OPEN_DECLARATIONS.len() as u64 })
                        }
                        Err(rejected) => {
                            self.history.take();
                            *self.rejected_history_input = Some(rejected.input);
                            self.reject(rejected.diagnostic)
                        }
                    },
                    Ok(None) => MemberOpenStep::Pending(MemberOpenProgress { phase: MemberOpenPhase::History, completed: 0, total: 1 }),
                    Err(diagnostic) => self.reject(diagnostic),
                },
            },
            Phase::Select => match self.selection.as_mut().unwrap().step(cx) {
                MemberFactorySelectionStep::Pending(progress) => MemberOpenStep::Pending(progress),
                MemberFactorySelectionStep::Rejected(diagnostic) => self.reject(diagnostic),
                MemberFactorySelectionStep::Ready => match self.selection.as_mut().unwrap().take_ready(cx) {
                    Ok(Some(selected)) => {
                        self.selection.take();
                        *self.selected = Some(selected);
                        self.phase = Phase::Selected;
                        self.begin_selected_dictionary(cx)
                    }
                    Ok(None) => MemberOpenStep::Pending(MemberOpenProgress { phase: MemberOpenPhase::Validate, completed: 0, total: 1 }),
                    Err(diagnostic) => self.reject(diagnostic),
                },
            },
            Phase::Selected => self.begin_selected_dictionary(cx),
            Phase::Dictionary => match self.dictionary.as_mut().unwrap().step(cx) {
                MemberHistoryDictionaryStep::Pending(progress) => MemberOpenStep::Pending(progress),
                MemberHistoryDictionaryStep::Rejected(diagnostic) => self.reject(diagnostic),
                MemberHistoryDictionaryStep::Ready => match self.dictionary.as_mut().unwrap().take_ready(cx) {
                    Ok(Some(witness)) => {
                        self.dictionary.take();
                        *self.witness = Some(witness);
                        self.phase = Phase::AdmitHistory;
                        MemberOpenStep::Pending(MemberOpenProgress { phase: MemberOpenPhase::Replay, completed: 0, total: 1 })
                    }
                    Ok(None) => MemberOpenStep::Pending(MemberOpenProgress { phase: MemberOpenPhase::History, completed: 0, total: 1 }),
                    Err(diagnostic) => self.reject(diagnostic),
                },
            },
            Phase::AdmitHistory | Phase::DecodeHistory => unreachable!("original History phase is received before other Member work"),
            Phase::BeginHydration => {
                if let Err(diagnostic) = self.check_witness(cx) {
                    return self.reject(diagnostic);
                }
                cx.set_stage("member-open.history.begin-hydration");
                if cx.should_yield() {
                    return MemberOpenStep::Pending(self.replay_progress());
                }
                let local_birth = if self.local_genesis.is_some() {
                    let metadata = match self.witness.as_mut().unwrap().initial_identity_allocation_bytes(cx) { Ok(bytes) => bytes, Err(diagnostic) => return self.reject(diagnostic) };
                    let mut demand = semio_os_store_document::persisted_document_hydration::RetainedPersistedDocumentHydration::<P, M>::admitted_genesis_birth_demand();
                    demand.copy_bytes = match demand.copy_bytes.checked_add(metadata) { Some(bytes) => bytes, None => return self.reject(MemberOpenDiagnostic::Capacity) };
                    demand.capacity_bytes = match demand.capacity_bytes.checked_add(metadata) { Some(bytes) => bytes, None => return self.reject(MemberOpenDiagnostic::Capacity) };
                    Some(demand)
                } else { None };
                if let Some(demand) = local_birth {
                    if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || cx.fuel_remaining() < (demand.copy_bytes as u64).saturating_add(1) { return MemberOpenStep::Pending(self.replay_progress()); }
                    let history = self.decoded_history.as_ref().expect("decoded local history remains retained");
                    if !history.edits.is_empty() || !history.transitions.is_empty() || !history.conflicts.is_empty() || history.viewer_line.is_some() || history.viewer_checkpoint.is_some() { return self.reject(MemberOpenDiagnostic::Identity); }
                }
                let (expected, owner, schema, actor) = match self.witness.as_mut().unwrap().clone_initial_identity(cx) {
                    Ok(identity) => identity,
                    Err(diagnostic) => return self.reject(diagnostic),
                };
                if self.local_genesis.is_none() && self.snapshot.is_none() { return self.reject(MemberOpenDiagnostic::Stale); }
                let archived_parent_id = match self.witness.as_mut().unwrap().take_archived_parent_id(cx) { Ok(parent) => parent, Err(diagnostic) => return self.reject(diagnostic) };
                let history = self.decoded_history.take().expect("decoded history remains retained");
                let identity = semio_os_store_document::persisted_document_hydration::PersistedDocumentHydrationIdentity { id: expected.artifact_id, dialect: Some(expected.dialect) };
                let owners = self.owners.take().expect("original admitted member owner catalog remains retained");
                let target = semio_os_store_document::persisted_document_hydration::PersistedDocumentHydrationTarget::Store { generation: 0 };
                let hydration = if let Some(genesis) = self.local_genesis.take() {
                    semio_os_store_document::persisted_document_hydration::RetainedPersistedDocumentHydration::from_admitted_genesis(genesis, history, identity, owner, schema.to_string(), owners, cx.operation(), cx.generation(), self.expires_at_us, target, actor)
                } else {
                    let snapshot = self.snapshot.take().expect("decoded initial snapshot remains retained");
                    semio_os_store_document::persisted_document_hydration::RetainedPersistedDocumentHydration::from_decoded_pack(snapshot, self.genesis_pack.take().expect("admitted genesis Pack remains retained"), *self.genesis_hasher.finalize().as_bytes(), history, identity, owner, schema.to_string(), owners, cx.operation(), cx.generation(), self.expires_at_us, target, actor)
                };
                let mut hydration = hydration.with_archived_parent_id(archived_parent_id);
                let end = usize::try_from(self.witness.as_ref().unwrap().verified_end()).ok();
                if let Some(head) = end.and_then(|end| self.witness.as_mut().unwrap().original_history_source(cx).ok().and_then(|source| verified_member_head::<P>(&source, end))) {
                    hydration.open_from_head(head);
                }
                *self.hydration = Some(hydration);
                if let Some(demand) = local_birth {
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() };
                    if let Err(diagnostic) = semio_framework_os_store_member_open::record_member_step(cx, progress) { return self.reject(diagnostic); }
                } else { cx.consume_fuel(1); }
                self.phase = Phase::Hydrate;
                MemberOpenStep::Pending(self.replay_progress())
            }
            Phase::Hydrate => {
                use semio_os_store_document::persisted_document_hydration::Phase as Hydration;
                let hydration = self.hydration.as_mut().expect("member persisted hydration remains retained");
                let phase = hydration.phase;
                let stage = if hydration.active.is_some() {
                    "member-open.history.retire-active"
                } else {
                    match phase {
                        Hydration::ScanPack => "member-open.history.scan-pack",
                        Hydration::DecodePack => "member-open.history.decode-pack",
                        Hydration::Begin => "member-open.history.begin",
                        Hydration::Fold => "member-open.history.fold",
                        Hydration::AdmitInitializationCatalog => "member-open.history.admit-catalog",
                        Hydration::BindGenesis => "member-open.history.bind-genesis",
                        Hydration::AdmitEnvelope => "member-open.history.admit-envelope",
                        Hydration::BuildAppliedCursor => "member-open.history.build-applied-cursor",
                        Hydration::BuildRedoCursor => "member-open.history.build-redo-cursor",
                        Hydration::BeginEdit => "member-open.history.begin-edit",
                        Hydration::DecodeForward => "member-open.history.decode-forward",
                        Hydration::DecodeInverse => "member-open.history.decode-inverse",
                        Hydration::DecodeMetadata => "member-open.history.decode-metadata",
                        Hydration::FinishEdit => "member-open.history.finish-edit",
                        Hydration::HydrateChanges => "member-open.history.hydrate-changes",
                        Hydration::HydrateCheckpoints => "member-open.history.hydrate-checkpoints",
                        Hydration::HydrateAlternatives => "member-open.history.hydrate-alternatives",
                        Hydration::HydratePins => "member-open.history.hydrate-pins",
                        Hydration::PrepareReplay => "member-open.history.prepare-replay",
                        Hydration::ReplayCursor => "member-open.history.replay-cursor",
                        Hydration::AdoptInverse => "member-open.history.adopt-inverse",
                        Hydration::AdoptMessages => "member-open.history.adopt-messages",
                        Hydration::SettleReplay => "member-open.history.settle-replay",
                        Hydration::BeginTargets => "member-open.history.begin-targets",
                        Hydration::DecodeTarget => "member-open.history.decode-target",
                        Hydration::TargetInputs => "member-open.history.target-inputs",
                        Hydration::SeedHead => "member-open.history.seed-head",
                        Hydration::SeedApplied => "member-open.history.seed-applied",
                        Hydration::SeedRedo => "member-open.history.seed-redo",
                        Hydration::RetireHistory => "member-open.history.retire-history",
                        Hydration::RetirePack => "member-open.history.retire-pack",
                        Hydration::CloseEnvelopeRuntime => "member-open.history.close-envelope-runtime",
                        Hydration::CloseEnvelopeOwners => "member-open.history.close-envelope-owners",
                        Hydration::Finish => "member-open.history.finish",
                        Hydration::Rejected => "member-open.history.rejected",
                    }
                };
                cx.set_stage(stage);
                #[cfg(not(target_arch = "wasm32"))]
                let had_failure = hydration.original_failure.is_some() || hydration.original_context_failure.is_some();
                let step = hydration.step_store(cx, grant);
                #[cfg(not(target_arch = "wasm32"))]
                if !had_failure {
                    if let Some(failure) = hydration.original_failure.as_ref().or(hydration.original_context_failure.as_ref()) {
                        let message = failure.primary.message();
                        let end = message.char_indices().nth(512).map_or(message.len(), |(index, _)| index);
                        eprintln!("member hydration original failure at {phase:?}: {}", &message[..end]);
                    }
                }
                match step {
                    semio_os_store_document::persisted_document_hydration::PersistedDocumentStoreHydrationStep::Pending(progress) => MemberOpenStep::Pending(MemberOpenProgress { phase: MemberOpenPhase::Replay, completed: progress.completed, total: progress.total }),
                    semio_os_store_document::persisted_document_hydration::PersistedDocumentStoreHydrationStep::Rejected(diagnostic) => self.reject(diagnostic),
                    semio_os_store_document::persisted_document_hydration::PersistedDocumentStoreHydrationStep::Ready(member) => {
                        let hydration = self.hydration.take().expect("terminal member persisted hydration remains present");
                        assert!(hydration.terminal_is_empty());
                        drop(hydration);
                        *self.member = Some(member);
                        self.phase = Phase::RetireInput;
                        MemberOpenStep::Pending(MemberOpenProgress { phase: MemberOpenPhase::Retire, completed: 0, total: 1 })
                    }
                }
            }
            Phase::RetireInput => {
                if let Err(diagnostic) = self.check_authority(cx) { return self.reject(diagnostic); }
                cx.set_stage("member-open.retire-input");
                if cx.should_yield() { return MemberOpenStep::Pending(self.replay_progress()); }
                let child = RetainedCloneGrant { maximum_items: grant.maximum_items.min(1), ..grant };
                let (step, performed) = match cx.with_original_effect(child, |_, effect| semio_os_store_read::settle_close_poll(semio_os_store_read::retirement_owner_close(&mut self.witness, effect))) {
                    Ok(Some((Ok(step), performed))) => (step, performed),
                    Ok(Some((Err(_), _))) | Err(_) => return self.reject(MemberOpenDiagnostic::Initialization),
                    Ok(None) => return MemberOpenStep::Pending(self.replay_progress()),
                };
                let progress = match step { RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress) => progress };
                if let Err(diagnostic) = semio_framework_os_store_member_open::record_member_step_performed(cx, progress, performed) { return self.reject(diagnostic); }
                if self.witness.is_none() {
                    self.phase = Phase::Ready;
                    MemberOpenStep::Ready(self.member.take().expect("initialized member handoff remains exact"))
                } else {
                    MemberOpenStep::Pending(MemberOpenProgress { phase: MemberOpenPhase::Retire, completed: 0, total: 1 })
                }
            }
            Phase::Ready => MemberOpenStep::Rejected(MemberOpenDiagnostic::Stale),
            Phase::Rejected => MemberOpenStep::Rejected(self.diagnostic.unwrap_or(MemberOpenDiagnostic::Stale)),
        }
    }
}

impl<F, P, M, C> MemberOpenOperation for InitialMemberStoreOpen<F, P, M, C>
where
    F: MemberFactory + 'static,
    C: MemberStoreProducer<P,M>,
    P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_framework_schema_composition::ArtifactCompositionFields + semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P>,
{
    type Member = Box<ArtifactStore<P, M>>;

    fn step(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<MemberOpenStep<Self::Member>,OriginalTurnFailure> {
        self.step_store(cx, grant)
    }

    fn close_step(&mut self,parent:&OriginalCallerSourceParent,cx:&mut StepContext<'_>)->Result<RetainedCloneStep,OriginalTurnFailure>{
        if self.ownership_is_empty()&&!self.history_page_due(){if let Some(loan)=self.source_loan.as_mut(){let step=loan.close_step(parent,cx)?;let progress=step.progress();if loan.terminal_is_empty(){self.source_loan.take();}return Ok(if self.source_loan.is_none(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})}return Ok(RetainedCloneStep::Complete(Default::default()))}
        self.source_loan.as_ref().ok_or_else(||member_admission_diagnostic(MemberOpenDiagnostic::Stale))?.validate_context(cx)?;
        if cx.replacement_is_stale(self.replacement){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original member close changed replacement identity").into())}
        let mut grant=cx.retained_grant();
        if !self.terminal_is_empty()&&grant.maximum_items>0&&grant.maximum_depth<self.next_depth_demand()?{return Err(ValueError::literal(ValueRefusalKind::DepthLimit,"initial member close exceeds original depth").into())}
        if cx.should_yield(){return Ok(RetainedCloneStep::Progress(Default::default()))}
        grant.maximum_copy_bytes=grant.maximum_copy_bytes.min(usize::try_from(cx.fuel_remaining().saturating_sub(1)).unwrap_or(usize::MAX));
        let delta = |end:usize, start:usize| end.checked_sub(start).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "member close receipt moved backwards"));
        if self.active.is_none() {
            if let Some(hydration) = self.hydration.as_mut().filter(|owner| !owner.has_original_failure_to_retire() && owner.requires_construction_close()) {
                self.phase = Phase::Rejected;
                self.diagnostic.get_or_insert(MemberOpenDiagnostic::Cancelled);
                let before = cx.retained_progress();
                hydration.close_construction_step(cx)?;
                let after = cx.retained_progress();
                return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: delta(after.copied_items, before.copied_items)?, copied_bytes: delta(after.copied_bytes, before.copied_bytes)?, retained_capacity_bytes: delta(after.retained_capacity_bytes, before.retained_capacity_bytes)?, released_bytes: delta(after.released_bytes, before.released_bytes)? }));
            }
            if let Some(hydration) = self.hydration.as_mut().filter(|owner| owner.has_original_failure_to_retire()) {
                let before = cx.retained_progress();
                let retired = &mut self.active;
                hydration.retire_original_failure_step(retired, cx, grant)?;
                let after = cx.retained_progress();
                return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items:delta(after.copied_items,before.copied_items)?, copied_bytes:delta(after.copied_bytes,before.copied_bytes)?, retained_capacity_bytes:delta(after.retained_capacity_bytes,before.retained_capacity_bytes)?, released_bytes:delta(after.released_bytes,before.released_bytes)? }));
            }
        }
        if let Some(receiving)=self.history_receiving.as_mut(){
            self.phase=Phase::Rejected;self.diagnostic.get_or_insert(MemberOpenDiagnostic::Cancelled);
            let source=self.witness.as_ref().ok_or_else(||member_admission_diagnostic(MemberOpenDiagnostic::Stale))?.original_history_close_source(cx).map_err(member_admission_diagnostic)?;
            let step=receiving.close_step(&source,cx,grant)?;
            if receiving.terminal_is_empty(){self.history_receiving.take();}
            return Ok(RetainedCloneStep::Progress(step.progress()))
        }
        let Some((result,performed))=with_close_effect(cx,grant,|_,effect|self.close_owned_field(effect).map(|step|match step{RetainedCloneStep::Complete(progress)if !self.ownership_is_empty()||self.source_loan.is_some()=>RetainedCloneStep::Progress(progress),step=>step}))? else{return Ok(RetainedCloneStep::Progress(Default::default()))};
        semio_framework_os_store_member_open::receive_member_close_performed(cx,result,performed)
    }
    fn progress_mark(&self) -> [u64; 10] { self.hydration.as_ref().map_or([0; 10], |hydration| hydration.progress_mark()) }
    fn close_diagnostic(&self) -> &'static str {
        if self.active.is_none() && self.hydration.as_ref().is_some_and(|owner| owner.has_original_failure_to_retire()) { "member-open/hydration-failure" } else if self.history_receiving.is_some() { "member-open/history-receiving" } else if self.active.is_some() { "member-open/active-retirement" } else if self.constructor_error.is_some() { "member-open/constructor-error" } else if self.genesis_request.is_some() { "member-open/genesis-request" } else if self.genesis_pack.is_some() { "member-open/genesis-pack" } else if self.hydration.is_some() { "member-open/hydration" } else if self.member.is_some() { "member-open/member" } else if self.decoded_history.is_some() { "member-open/decoded-history" } else if self.witness.is_some() { "member-open/witness" } else if self.dictionary.is_some() { "member-open/dictionary" } else if self.selected.is_some() { "member-open/selected" } else if self.rejected_history_input.is_some() { "member-open/rejected-history" } else if self.selection.is_some() { "member-open/selection" } else if self.history.is_some() { "member-open/history" } else if let Some(snapshot) = self.snapshot_open.as_ref() { MemberSnapshotOpenOperation::retirement_diagnostic(snapshot) } else if self.local_genesis.is_some() { "member-open/local-genesis" } else if self.snapshot.is_some() { "member-open/snapshot" } else if self.owners.is_some() { "member-open/owners" } else if self.history_page.is_some() { "member-open/history-page" } else { "member-open/source" }
    }
    fn terminal_is_empty(&self) -> bool { self.ownership_is_empty()&&!self.history_page_due()&&self.source_loan.is_none() }
    fn next_open_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.phase == Phase::RetireInput {
            return semio_os_store_read::retirement_owner_demands(&self.witness, body);
        }
        self.retirement_demands(body)
    }
    fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.retirement_demands(0)?.copy_bytes) }
    fn next_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.retirement_demands(body)?.capacity_bytes) }
    fn next_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.retirement_demands(0)?.release_bytes) }
    fn next_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.retirement_demands(0)?.depth) }
    fn terminal_drop_byte_demand(&self) -> Option<usize> { self.terminal_is_empty().then_some(0) }
}

impl<F, P, M, C> Drop for InitialMemberStoreOpen<F, P, M, C>
where
    F: MemberFactory + 'static,
    C: MemberStoreProducer<P,M>,
    P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_framework_schema_composition::ArtifactCompositionFields + semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P>,
{
    /// 💣️ A panic already unwinding through a live open must not become a double panic that aborts the
    /// whole process; the drop bomb still fires for every non-unwinding drop.
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.ownership_is_empty()&&self.source_loan.is_none()&&!self.history_page_due(), "member-open operation dropped before exact member handoff or bounded close");
    }
}



