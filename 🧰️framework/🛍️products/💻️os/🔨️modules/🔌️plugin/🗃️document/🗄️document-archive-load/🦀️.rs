//! 🗄️ Document archive load: the archive load state and phase, the pending archive member, the member identity helpers and the active archive load with its drop guard. See [`super`].

use super::*;

/// 🎟️ The actual caller turn answers the archive history decoder's original work quotes.
pub trait ArchiveWorkTurn:Sync{
    fn work_turn(&self)->Option<semio_framework_value_native_owned::native_decoding::OriginalSourceTurnIdentity>;
    fn admits(&self,observed:u64,additional:u64)->Result<bool,ValueError>;
}
/// 🪪️ The resident archive producer answers each original work quote through the borrowed caller turn.
pub struct ArchiveWorkProducer;
impl semio_framework_value_native_owned::native_decoding::OriginalWorkRecipient for ArchiveWorkProducer{
    type Context<'turn,'source>=&'turn(dyn ArchiveWorkTurn+'turn) where 'source:'turn;
    fn validate_context<'turn,'source>(&self,_:&Self::Context<'turn,'source>)->Result<(),ValueError> where 'source:'turn{Ok(())}
    fn source_turn<'turn,'source>(&self,turn:&Self::Context<'turn,'source>)->Option<semio_framework_value_native_owned::native_decoding::OriginalSourceTurnIdentity> where 'source:'turn{turn.work_turn()}
    fn admits<'reply,'turn,'source>(&mut self,turn:&mut Self::Context<'turn,'source>,quote:semio_framework_value_native_owned::native_decoding::OriginalWorkQuote<'reply>,observed:u64,additional:u64)->semio_framework_value_native_owned::native_decoding::OriginalWorkQuoteComplete<'reply> where 'source:'turn{quote.complete(turn.admits(observed,additional))}
    fn settle_partial<'reply,'turn,'source>(&mut self,_:&mut Self::Context<'turn,'source>,check:semio_framework_value_native_owned::native_decoding::OriginalWorkPartialCheck<'reply>)->semio_framework_value_native_owned::native_decoding::OriginalWorkPartialCheckComplete<'reply> where 'source:'turn{check.complete(Ok(()))}
    fn recover_partial<'reply,'turn,'source>(&mut self,_:&mut Self::Context<'turn,'source>,check:semio_framework_value_native_owned::native_decoding::OriginalWorkPartialCheck<'reply>)->semio_framework_value_native_owned::native_decoding::OriginalWorkPartialCheckComplete<'reply> where 'source:'turn{check.complete(Ok(()))}
}

#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveDocumentArchiveLoadState {
    Pending,
    Running,
    Ready,
    Cancelled,
    Fault,
}

#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveDocumentArchiveLoadPhase {
    DecodeParent,
    MergeParent,
    HydrateParent,
    AwaitingMembers,
    BeginMember,
    FillMember,
    RetireMemberSource,
    AdmitMember,
    SealMembers,
    AwaitReplacement,
    Terminal,
}

const DOCUMENT_ARCHIVE_HISTORY_BYTES: u32 = protocol::DOCUMENT_ARCHIVE_MAXIMUM_BYTES as u32;

/// 📜️ The History read policy of a whole-document archive: one parent SPR within the archive ceiling, one member envelope page directory per record.
const DOCUMENT_ARCHIVE_HISTORY_LIMITS: store::os_store::HistoryReadLimits = store::os_store::HistoryReadLimits {
    file_bytes: DOCUMENT_ARCHIVE_HISTORY_BYTES,
    frame_body_bytes: DOCUMENT_ARCHIVE_HISTORY_BYTES,
    records: (protocol::DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS * 8) as u32,
    maximum_fields: 128,
    maximum_text_bytes: 1_048_576,
    maximum_binary_bytes: DOCUMENT_ARCHIVE_HISTORY_BYTES,
    maximum_json_bytes: 1_048_576,
    maximum_json_allocation_bytes: 8_388_608,
    maximum_json_items: 65_536,
    maximum_json_depth: 64,
};

/// 🧮️ The cumulative native allocation ceiling of one archive parent History decode.
const DOCUMENT_ARCHIVE_HISTORY_ALLOCATION_BYTES: usize = 2 * protocol::DOCUMENT_ARCHIVE_MAXIMUM_BYTES;

/// 📥️ Admits the retained parent History decoder over the whole of an archive's parent SPR bytes.
pub fn document_archive_history_decoder(parent_spr_bytes: usize) -> Result<protocol::RetainedHistoryDecode, ValueError> {
    protocol::RetainedHistoryDecode::new((0, parent_spr_bytes), DOCUMENT_ARCHIVE_HISTORY_LIMITS, true, DOCUMENT_ARCHIVE_HISTORY_ALLOCATION_BYTES)
}

#[doc(hidden)]
pub struct PendingDocumentArchiveMember {
    pub entry: Option<protocol::OwnedDocumentMemberPackEntry>,
    entry_retirement: Option<Box<dyn store::ErasedSnapshotRetirement>>,
    pub pages: Option<store::os_store::owned_schema_decode::OwnedSchemaDecodePages>,
    pub copied: usize,
    pub identity_field: u8,
}

impl PendingDocumentArchiveMember {
    fn empty_ingress() -> OwnedDocumentMemberIngress {
        OwnedDocumentMemberIngress { identity: ManuallyDrop::new(None), request: ManuallyDrop::new(None), identity_field: 0,last_work:0 }
    }

    pub fn new(entry: protocol::OwnedDocumentMemberPackEntry) -> Result<Self, (Fault, protocol::OwnedDocumentMemberPackEntry)> {
        let page_count = entry.envelope_pack.len().div_ceil(store::os_store::owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES);
        let pages = match store::os_store::owned_schema_decode::OwnedSchemaDecodePages::try_with_credits(store::os_store::owned_schema_decode::OwnedSchemaDecodeCredits { maximum_pages: page_count, maximum_bytes: entry.envelope_pack.len() }) {
            Ok(pages) => pages,
            Err(fault) => return Err((document_load_fault(DOCUMENT_LOAD_FAILED_CODE, format!("document archive member page authority was rejected: {fault:?}")), entry)),
        };
        Ok(Self { entry: Some(entry), entry_retirement: None, pages: Some(pages), copied: 0, identity_field: 0 })
    }

    pub fn fill_one_page(&mut self, maximum_bytes: usize) -> Result<bool, Fault> {
        let entry = self.entry.as_ref().ok_or_else(|| document_load_fault(DOCUMENT_LOAD_FAILED_CODE, "document archive member source owner is absent"))?;
        if self.copied == entry.envelope_pack.len() {
            return Ok(true);
        }
        let end = self.copied.saturating_add(store::os_store::owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES).min(entry.envelope_pack.len());
        let length = end - self.copied;
        if length > maximum_bytes {
            return Ok(false);
        }
        let page = store::os_store::owned_schema_decode::OwnedSchemaDecodePage::try_from_slice(&entry.envelope_pack[self.copied..end]).map_err(|_| document_load_fault(DOCUMENT_LOAD_FAILED_CODE, "document archive member page exceeded its fixed extent"))?;
        self.pages.as_mut().ok_or_else(|| document_load_fault(DOCUMENT_LOAD_FAILED_CODE, "document archive member page owner is absent"))?.admit_page(page).map_err(|_| document_load_fault(DOCUMENT_LOAD_FAILED_CODE, "document archive member page was rejected by its exact authority"))?;
        self.copied = end;
        Ok(self.copied == entry.envelope_pack.len())
    }

    /// 📏️ The source bytes still owned: payload truncation, then their whole physical backing.
    pub fn source_retirement_demands(&self) -> RetirementDemand {
        self.entry.as_ref().map_or_else(RetirementDemand::default, |entry| plugin_bytes_retirement_demand(&entry.envelope_pack))
    }

    pub fn retire_source_step(&mut self, grant: RetainedCloneGrant) -> RetainedCloneStep {
        let empty = RetainedCloneProgress::default();
        let Some(entry) = self.entry.as_mut() else { return RetainedCloneStep::Complete(empty) };
        match plugin_bytes_close(&mut entry.envelope_pack, grant) {
            Some(progress) => RetainedCloneStep::Progress(progress),
            None => RetainedCloneStep::Complete(empty),
        }
    }
    pub fn take_ingress(&mut self, handle: ArtifactEnvelopeDecodeOperationHandle, actor: ActorId) -> Result<OwnedDocumentMemberIngress, (Fault, OwnedDocumentMemberIngress)> {
        let mut entry = self.entry.take().ok_or_else(|| (document_load_fault(DOCUMENT_LOAD_FAILED_CODE, "document archive member identity owner is absent"), Self::empty_ingress()))?;
        if !entry.envelope_pack.is_empty() {
            self.entry = Some(entry);
            return Err((document_load_fault(DOCUMENT_LOAD_FAILED_CODE, "document archive member source bytes remain live before identity transfer"), Self::empty_ingress()));
        }
        let mut pages = self.pages.take().ok_or_else(|| (document_load_fault(DOCUMENT_LOAD_FAILED_CODE, "document archive member page owner is absent"), Self::empty_ingress()))?;
        if let Err(fault) = pages.seal() {
            self.entry = Some(entry);
            self.pages = Some(pages);
            return Err((document_load_fault(DOCUMENT_LOAD_FAILED_CODE, format!("document archive member pages could not seal: {fault:?}")), Self::empty_ingress()));
        }
        let reference = ArtifactRef {
            artifact_id: std::mem::take(&mut entry.reference.artifact_id),
            dialect: ArtifactDialect { artifact_kind: std::mem::take(&mut entry.reference.artifact_kind), standard: std::mem::take(&mut entry.reference.standard), subset: std::mem::take(&mut entry.reference.subset) },
        };
        let owner = store::OwnerRef {
            parent: ArtifactRef {
                artifact_id: std::mem::take(&mut entry.owner.parent.artifact_id),
                dialect: ArtifactDialect { artifact_kind: std::mem::take(&mut entry.owner.parent.artifact_kind), standard: std::mem::take(&mut entry.owner.parent.standard), subset: std::mem::take(&mut entry.owner.parent.subset) },
            },
            slot: std::mem::take(&mut entry.owner.slot),
            child_id: std::mem::take(&mut entry.owner.child_id),
        };
        let ordinal = entry.ordinal as usize;
        drop(entry);
        let request = match store::MemberOpenRequest::new(handle.operation, handle.generation, u64::MAX, reference.clone(), Some(owner.clone()), pages, actor).with_replacement(semio_framework_job::ReplacementIdentity::new(handle.operation.0, handle.operation, handle.generation)).admit(1) {
            Ok(request) => request,
            Err(rejected) => {
                let ingress = OwnedDocumentMemberIngress { identity: ManuallyDrop::new(Some((ordinal, reference, owner))), request: ManuallyDrop::new(Some(rejected.request)), identity_field: 0,last_work:0 };
                return Err((document_load_fault(DOCUMENT_LOAD_FAILED_CODE, format!("document archive member request was rejected: {:?}", rejected.diagnostic)), ingress));
            }
        };
        OwnedDocumentMemberIngress::try_new(ordinal, reference, owner, request)
    }

    /// 📏️ Borrows original member and whole page-directory demands before any transfer.
    pub fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(pages)=self.pages.as_ref() {
            return Ok(if let Some(bytes)=pages.close_page_bytes() { RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()} }
                else { RetirementDemand{release_bytes:pages.allocation_byte_demand(),depth:1,..Default::default()} });
        }
        if let Some(owner)=self.entry_retirement.as_ref() {
            let mut demand=store::os_store::snapshot_read::artifact_retirement_box_demands(owner,body)?;
            demand.depth=demand.depth.checked_add(1).ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit,"archive member retirement parent depth overflow"))?;
            return Ok(demand);
        }
        Ok(if self.entry.is_some() { RetirementDemand{capacity_bytes:semio_framework_value::retirement::owned_retirement_birth_bytes::<protocol::OwnedDocumentMemberPackEntry>(),depth:2,..Default::default()} } else { Default::default() })
    }

    /// 🧹️ Pays inline payload work and releases each original physical allocation separately.
    pub fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        use semio_framework_value::RetirementPollExit as Exit;
        let result=(||->Result<RetainedCloneStep,Exit>{
        let grant=effect.grant();
        let empty=RetainedCloneProgress::default();
        if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(empty));}
        let demand=self.retirement_demands(grant.maximum_copy_bytes)?;
        if grant.maximum_items==0||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<demand.depth{return Ok(RetainedCloneStep::Progress(empty));}
        if let Some(pages)=self.pages.as_mut() {
            if let Some(page)=pages.close_take_page(){let bytes=page.len();drop(page);return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..empty}));}
            if !pages.terminal_is_empty(){let result=pages.close_backing_step(grant);Exit::pay(effect,u128::from(pages.last_backing_close_work()))?;return Ok(RetainedCloneStep::Progress(result?.progress()));}
            drop(self.pages.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..empty}));
        }
        let child=RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant};
        if self.entry_retirement.is_some(){let step=Exit::resume(store::os_store::snapshot_read::artifact_retirement_box_close_step(&mut self.entry_retirement,grant.maximum_copy_bytes,effect))?;return Ok(RetainedCloneStep::Progress(step.progress()));}
        match semio_framework_value::retirement::admit_owned_retirement(&mut self.entry,effect).result {
            Ok(Some((owner,progress)))=>{self.entry_retirement=Some(owner);semio_framework_value::retained_clone::admit_retained_clone_progress(child,progress,"original archive member birth")?;Ok(RetainedCloneStep::Progress(progress))}
            Ok(None)=>Ok(RetainedCloneStep::Progress(empty)),
            Err(error)=>Err(error.into())
        }
        })();
        Exit::settle(effect,result)
    }
    pub fn terminal_is_empty(&self) -> bool {
        self.entry.is_none() && self.entry_retirement.is_none() && self.pages.is_none()
    }
}

impl Drop for PendingDocumentArchiveMember {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "recursive document archive member reached Drop before its source and page owners were terminal empty");
    }
}

fn document_archive_member_identity(entry: &protocol::OwnedDocumentMemberPackEntry, field: u8) -> Option<&String> {
    match field {
        0 => Some(&entry.reference.artifact_id),
        1 => Some(&entry.reference.artifact_kind),
        2 => Some(&entry.reference.standard),
        3 => Some(&entry.reference.subset),
        4 => Some(&entry.owner.parent.artifact_id),
        5 => Some(&entry.owner.parent.artifact_kind),
        6 => Some(&entry.owner.parent.standard),
        7 => Some(&entry.owner.parent.subset),
        8 => Some(&entry.owner.slot),
        9 => Some(&entry.owner.child_id),
        _ => None,
    }
}

fn document_archive_member_identity_mut(entry: &mut protocol::OwnedDocumentMemberPackEntry, field: u8) -> Option<&mut String> {
    match field {
        0 => Some(&mut entry.reference.artifact_id),
        1 => Some(&mut entry.reference.artifact_kind),
        2 => Some(&mut entry.reference.standard),
        3 => Some(&mut entry.reference.subset),
        4 => Some(&mut entry.owner.parent.artifact_id),
        5 => Some(&mut entry.owner.parent.artifact_kind),
        6 => Some(&mut entry.owner.parent.standard),
        7 => Some(&mut entry.owner.parent.subset),
        8 => Some(&mut entry.owner.slot),
        9 => Some(&mut entry.owner.child_id),
        _ => None,
    }
}

#[doc(hidden)]
pub struct ActiveDocumentArchiveLoad<P, Mutation>
where
    P: ::semio_os_kernel::StoreState,
    Mutation: ::semio_os_kernel::StoreMutationFor<P>,
{
    pub operation: u64,
    pub picker_authority: Option<(semio_framework_job::OperationId,u64,[u8;32],semio_framework_job::OriginalSourceBinding)>,
    pub archive: Option<Box<protocol::DocumentArchivePack>>,
    pub paged_parent: Option<super::paged_parent::PagedArchiveParent<P>>,
    archive_retirement: Option<Box<dyn store::ErasedSnapshotRetirement>>,
    pub history: Option<protocol::RetainedHistoryDecode>,
    history_custody: Option<protocol::HistoryLog>,
    pub decoded_history: Option<protocol::HistoryLog>,
    pub member: Option<PendingDocumentArchiveMember>,
    pub rejected_ingress: Option<OwnedDocumentMemberIngress>,
    pub retained: Option<Box<dyn store::ErasedSnapshotRetirement>>,
    pub hydration: Option<store::RetainedPersistedDocumentHydration<P, Mutation>>,
    hydration_sequence: u64,
    pub replacement: Option<ArtifactEnvelopeDecodeOperationHandle>,
    pub committed_frontier: Option<(u64, [u8; 32])>,
    pub mounted_archive: Option<(semio_framework_job::OperationId, u64, [u8; 32], semio_framework_job::OriginalSourceBinding, (u64, u64))>,
    pub genesis_complete: bool,
    pub phase: ActiveDocumentArchiveLoadPhase,
    pub terminal_target: Option<ActiveDocumentArchiveLoadState>,
    close_identity_field: u8,
    last_native_work:u128,
    pub state: ActiveDocumentArchiveLoadState,
    pub completed: u64,
    pub total: u64,
    pub fold: (u64, u64),
    pub stage: u64,
    pub members_done: u64,
    pub replacement_decoded: u64,
    pub decoded: u64,
    pub merge: bool,
    pub ahead: u64,
    pub fault: Vec<u8>,
    pub work: semio_framework_value_native_owned::native_decoding::OriginalWorkAuthority<ArchiveWorkProducer>,
}


/// ⏳️ How long an owner has waited while its witness of progress stayed unchanged; the pure rule behind the whole-document wait ceiling of the maintenance ladder. Without a clock every observation counts as `STALL_WAIT_TICK_US`, so the ceiling always arms.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct StallWait<W> {
    clocked: Option<(u64, W)>,
    ticked: Option<(u64, W)>,
    ticks: u64,
}

/// ⏳️ The wait one observation counts for while no clock is available.
#[doc(hidden)]
pub const STALL_WAIT_TICK_US: u64 = 1_000;

impl<W> Default for StallWait<W> {
    fn default() -> Self {
        Self { clocked: None, ticked: None, ticks: 0 }
    }
}

impl<W: Copy + PartialEq> StallWait<W> {
    pub fn observe(&mut self, now_us: Option<u64>, witness: W) -> u64 {
        fn step<W: Copy + PartialEq>(slot: &mut Option<(u64, W)>, now_us: u64, witness: W) -> u64 {
            match *slot {
                Some((since_us, seen)) if seen == witness => now_us.saturating_sub(since_us),
                _ => {
                    *slot = Some((now_us, witness));
                    0
                }
            }
        }
        match now_us {
            Some(now_us) => step(&mut self.clocked, now_us, witness),
            None => {
                self.ticks = self.ticks.saturating_add(STALL_WAIT_TICK_US);
                step(&mut self.ticked, self.ticks, witness)
            }
        }
    }

    pub fn clear(&mut self) {
        self.clocked = None;
        self.ticked = None;
    }
}

/// 📊️ The operations done of a whole-document load: the settled count plus the fold, the hydration steps taken after the fold (the witness a stalled-load ceiling reads, so a long hydration of an empty history never looks frozen), the replacement stages, the member passes and the records its replacement decoded so far.
pub fn document_archive_load_completed(settled: u64, fold: u64, stage: u64, members_done: u64, decoded: u64, hydration_work: u64) -> u64 {
    settled.saturating_add(fold).saturating_add(hydration_work).saturating_add(stage).saturating_add(members_done).saturating_add(decoded)
}

/// 🛑️ The encoded fault a status carries: only the terminal `Fault` status reports it, so the host receives the roughly 1.6 KB failure once instead of with every poll while a faulted load still retires what it held. Cases: `🧫️fixtures/🛑️fault-once/🔣️.json`.
pub fn reported_fault(state: ActiveDocumentArchiveLoadState, fault: &[u8]) -> Vec<u8> {
    if state == ActiveDocumentArchiveLoadState::Fault { fault.to_vec() } else { Vec::new() }
}

impl<P, Mutation> ActiveDocumentArchiveLoad<P, Mutation>
where
    P: ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + ::semio_os_kernel::StoreState,
    Mutation: ::semio_os_kernel::StoreMutationFor<P>,
{
    pub fn new(operation: u64, archive: protocol::DocumentArchivePack, history: protocol::RetainedHistoryDecode) -> Self {
        let total = archive.members.len() as u64 + 1;
        Self {
            operation,
            picker_authority: None,
            archive: Some(Box::new(archive)),
            paged_parent: None,
            archive_retirement: None,
            history: Some(history),
            history_custody: None,
            decoded_history: None,
            member: None,
            rejected_ingress: None,
            retained: None,
            hydration: None,
            hydration_sequence: 0,
            replacement: None,
            committed_frontier: None,
            mounted_archive: None,
            genesis_complete: false,
            phase: ActiveDocumentArchiveLoadPhase::DecodeParent,
            terminal_target: None,
            close_identity_field: 0,
            last_native_work:0,
            state: ActiveDocumentArchiveLoadState::Pending,
            completed: 0,
            total,
            fold: (0, 0),
            stage: 0,
            members_done: 0,
            replacement_decoded: 0,
            decoded: 0,
            merge: false,
            ahead: 0,
            fault: Vec::new(),
            work: semio_framework_value_native_owned::native_decoding::OriginalWorkAuthority::new(ArchiveWorkProducer),
        }
    }

    pub fn new_paged(
        operation: u64,
        pages: protocol::channel::archive_ingress::VerifiedDocumentArchiveParent,
        members: Vec<protocol::OwnedDocumentMemberPackEntry>,
        history: protocol::RetainedHistoryDecode,
    ) -> Self {
        let archive = protocol::DocumentArchivePack { members, ..Default::default() };
        let mut load = Self::new(operation, archive, history);
        let (pages, identity) = pages.into_folder_parts();
        load.paged_parent = Some(super::paged_parent::PagedArchiveParent::new(pages, identity));
        load
    }

    /// 📄️ Retains the command's original parent pages for the ordinary Pack hydration lane.
    pub fn from_command_parent(
        operation: u64,
        pages: protocol::channel::archive_ingress::DocumentArchiveParentPages,
        archive: protocol::DocumentArchivePack,
        history: protocol::RetainedHistoryDecode,
    ) -> Self {
        let mut load = Self::new(operation, archive, history);
        load.paged_parent = Some(super::paged_parent::PagedArchiveParent::from_command(pages));
        load
    }

    pub fn status(&self) -> protocol::DocumentArchiveLoadStatus {
        self.status_with_decoded(0)
    }

    /// 🧪️ Whether the paged load retains an admitted, unfinished typed decoder.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub fn paged_receiver_is_active(&self) -> bool {
        self.paged_parent.as_ref().is_some_and(|parent| parent.receiver_is_active())
    }

    /// 📈️ Keeps the highest decode count its replacement reported, so the replacement's retirement never lowers the load's progress.
    pub fn note_replacement_decoded(&mut self, decoded: u64) {
        self.replacement_decoded = self.replacement_decoded.max(decoded);
    }

    /// 📊️ The status with the records the awaited replacement decoded so far (`live_decoded`) counted as discovered and done at once: the long phase after the fold moves neither a stage nor a member, and this is the count that still moves.
    pub fn status_with_decoded(&self, live_decoded: u64) -> protocol::DocumentArchiveLoadStatus {
        let decoded = live_decoded.max(self.replacement_decoded);
        let state = self.wire_state();
        protocol::DocumentArchiveLoadStatus { operation: self.operation, state, completed: document_archive_load_completed(self.completed, self.fold.0, self.stage, self.members_done, decoded, self.hydration_sequence), total: self.total.saturating_add(self.fold.1).saturating_add(decoded).saturating_add(self.hydration_sequence), ahead: self.ahead, fault: reported_fault(self.state, &self.fault) }
    }

    /// 📊️ Borrows the wire state without cloning terminal fault bytes.
    pub fn wire_state(&self) -> protocol::DocumentArchiveLoadState {
        match self.state {
            ActiveDocumentArchiveLoadState::Pending => protocol::DocumentArchiveLoadState::Pending,
            ActiveDocumentArchiveLoadState::Running => protocol::DocumentArchiveLoadState::Running,
            ActiveDocumentArchiveLoadState::Ready => protocol::DocumentArchiveLoadState::Ready,
            ActiveDocumentArchiveLoadState::Cancelled => protocol::DocumentArchiveLoadState::Cancelled,
            ActiveDocumentArchiveLoadState::Fault => protocol::DocumentArchiveLoadState::Fault,
        }
    }

    /// 📈️ Reads completed work without copying a diagnostic payload.
    pub fn completed_units(&self) -> u64 { document_archive_load_completed(self.completed, self.fold.0, self.stage, self.members_done, self.replacement_decoded, self.hydration_sequence) }

    /// ⏱️ Advances the stall witness for original work inside one reported hydration unit.
    pub fn note_hydration_work(&mut self) {
        self.hydration_sequence = self.hydration_sequence.saturating_add(1);
    }

    /// 📈️ Tracks the completion of owned hydration work between host status polls.
    pub fn hydration_sequence(&self) -> u64 { self.hydration_sequence }

    pub fn terminal(&self) -> bool {
        matches!(self.state, ActiveDocumentArchiveLoadState::Ready | ActiveDocumentArchiveLoadState::Cancelled | ActiveDocumentArchiveLoadState::Fault)
    }

    /// ⏳️ Whether the document is still being loaded: not once the load ended, not while a cancelled, faulted or
    /// committed load only retires what it held — the document is then already the one it will stay — and never for a
    /// read-back merge, which replaces nothing.
    pub fn loading(&self) -> bool {
        !self.merge && !self.terminal() && self.terminal_target.is_none()
    }

    /// 🫙️ Every original input owner is returned; only the encoded fault diagnostic the terminal Fault status carries may remain.
    pub fn inputs_are_empty(&self) -> bool {
        self.archive.is_none() && self.paged_parent.is_none() && self.archive_retirement.is_none() && self.history.is_none() && self.history_custody.is_none() && self.decoded_history.is_none() && self.member.is_none() && self.rejected_ingress.is_none() && self.retained.is_none() && self.hydration.is_none() && self.replacement.is_none() && !self.work.has_live_actions()
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.inputs_are_empty() && self.fault.capacity() == 0
    }

    /// 📏️ Quotes the fault bytes still resident when an unacknowledged terminal archive closes.
    pub fn terminal_removal_demands(&self) -> RetirementDemand {
        let release_bytes = self.fault.capacity();
        RetirementDemand {
            copy_bytes: if release_bytes == 0 { 0 } else { 2 * std::mem::size_of::<Vec<u8>>() },
            release_bytes,
            depth: 1,
            ..Default::default()
        }
    }

    pub fn request_terminal(&mut self, target: ActiveDocumentArchiveLoadState) {
        if self.terminal_target.is_none() {
            self.terminal_target = Some(target);
        }
    }

    /// 🔀️ Whether a read-back merge decoded its log and waits for the host's poll turn to merge it.
    pub fn awaits_merge(&self) -> bool {
        self.phase == ActiveDocumentArchiveLoadPhase::MergeParent && self.terminal_target.is_none()
    }

    pub fn request_fault(&mut self, fault: &Fault) {
        if self.terminal_target.is_none() {
            self.fault = semio_framework_diagnostic::encode_fault_bytes(fault);
            self.terminal_target = Some(ActiveDocumentArchiveLoadState::Fault);
        }
    }
    /// 📏️ Quotes complete original child currency before history or archive ownership moves.
    pub fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let parent=|mut demand:RetirementDemand|->Result<RetirementDemand,ValueError>{demand.depth=demand.depth.checked_add(1).ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit,"archive retirement parent depth overflow"))?;Ok(demand)};
        if self.replacement.is_some(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"archive replacement awaits its original operation recipient"));}
        if let Some(owner)=self.retained.as_ref(){return parent(store::os_store::snapshot_read::artifact_retirement_box_demands(owner,body)?);}
        if let Some(owner)=self.archive_retirement.as_ref(){return parent(store::os_store::snapshot_read::artifact_retirement_box_demands(owner,body)?);}
        if let Some(hydration)=self.hydration.as_ref(){
            if let Some(demand) = hydration.original_failure_retirement_demands()? { return Ok(demand); }
            if store::ErasedSnapshotRetirement::terminal_is_empty(hydration){return Ok(RetirementDemand{depth:1,..Default::default()});}
            return parent(RetirementDemand{copy_bytes:store::ErasedSnapshotRetirement::next_copy_byte_demand(hydration)?,capacity_bytes:store::ErasedSnapshotRetirement::next_capacity_byte_demand(hydration,body)?,release_bytes:store::ErasedSnapshotRetirement::next_release_byte_demand(hydration)?,depth:store::ErasedSnapshotRetirement::next_depth_demand(hydration)?});
        }
        if let Some(ingress)=self.rejected_ingress.as_ref(){return if ingress.terminal_is_empty(){Ok(RetirementDemand{depth:1,..Default::default()})}else{parent(ingress.retirement_demands(body)?)};}
        if let Some(member)=self.member.as_ref(){return if member.terminal_is_empty(){Ok(RetirementDemand{depth:1,..Default::default()})}else{parent(member.retirement_demands(body)?)};}
        if let Some(history)=self.history.as_ref(){return parent(history.demands(body)?);}
        if let Some(parent)=self.paged_parent.as_ref(){
            if let Some(demand)=parent.pending_demand(){return Ok(demand)}
            if parent.has_receiver(){return parent.receiver_close_demand(body);}
            if parent.pages.is_some(){
                return Ok(RetirementDemand { capacity_bytes: semio_framework_value::retirement::owned_retirement_birth_bytes::<protocol::channel::archive_ingress::DocumentArchiveParentPages>(), depth: 2, ..Default::default() });
            }
            return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<super::paged_parent::PagedArchiveParent<P>>(), depth: 1, ..Default::default() });
        }
        if self.history_custody.is_some()||self.decoded_history.is_some(){return Ok(RetirementDemand{capacity_bytes:semio_framework_value::retirement::owned_retirement_birth_bytes::<protocol::HistoryLog>(),depth:2,..Default::default()});}
        if self.archive.is_some(){return Ok(RetirementDemand{capacity_bytes:semio_framework_value::retirement::owned_retirement_birth_bytes::<Box<protocol::DocumentArchivePack>>(),depth:2,..Default::default()});}
        Ok(Default::default())
    }

    /// 🎟️ Retains all original history and physical archive backing until full admission succeeds.
    pub fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,work_turn:&dyn ArchiveWorkTurn) -> semio_framework_value::OriginalRetirementPoll {
        use semio_framework_value::RetirementPollExit as Exit;
        self.last_native_work=0;
        let result=(||->Result<RetainedCloneStep,Exit>{
        let grant=effect.grant();
        let body=grant.maximum_copy_bytes;
        let empty=RetainedCloneProgress::default();
        if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(empty));}
        let demand=self.retirement_demands(body)?;
        if grant.maximum_items==0||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<demand.depth{return Ok(RetainedCloneStep::Progress(empty));}
        let child=RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant};
        if self.retained.is_some(){let step=Exit::resume(store::os_store::snapshot_read::artifact_retirement_box_close_step(&mut self.retained,grant.maximum_copy_bytes,effect))?;return Ok(RetainedCloneStep::Progress(step.progress()));}
        if self.archive_retirement.is_some(){let step=Exit::resume(store::os_store::snapshot_read::artifact_retirement_box_close_step(&mut self.archive_retirement,grant.maximum_copy_bytes,effect))?;return Ok(RetainedCloneStep::Progress(step.progress()));}
        if let Some(hydration)=self.hydration.as_mut(){
            if store::ErasedSnapshotRetirement::terminal_is_empty(hydration){drop(self.hydration.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..empty}));}
            let step=Exit::resume(store::ErasedSnapshotRetirement::close_step(hydration,grant.maximum_copy_bytes,effect))?;
            semio_framework_value::retained_clone::admit_retained_clone_close(child,step,store::ErasedSnapshotRetirement::terminal_is_empty(hydration),"original archive hydration")?;
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if let Some(ingress)=self.rejected_ingress.as_mut(){
            if ingress.terminal_is_empty(){drop(self.rejected_ingress.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..empty}));}
            let result=ingress.close_step(child);Exit::pay(effect,u128::from(ingress.last_turn_work()))?;let step=result.map_err(semio_framework_value::OriginalRetirementFailure::from)?;semio_framework_value::retained_clone::admit_retained_clone_close(child,step,ingress.terminal_is_empty(),"original archive ingress")?;
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if let Some(member)=self.member.as_mut(){
            if member.terminal_is_empty(){drop(self.member.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..empty}));}
            let step=Exit::resume(member.close_step(effect))?;semio_framework_value::retained_clone::admit_retained_clone_close(child,step,member.terminal_is_empty(),"original archive pending member")?;
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if let Some(history)=self.history.as_mut(){
            if history.terminal_is_empty(){drop(self.history.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..empty}));}
            let source: &dyn protocol::RetainedWireByteSource = match self.paged_parent.as_ref() {
                Some(parent) => parent.spr().ok_or_else(|| ValueError::invariant("archive history lost its paged SPR"))?,
                None => &self.archive.as_ref().ok_or_else(|| ValueError::invariant("archive history lost its original SPR"))?.parent_spr,
            };
            let turn=match self.work.with_loan(&mut (work_turn as &dyn ArchiveWorkTurn),|loan|history.close_step(source,&protocol::RetainedHistoryUninterrupted,child,loan)){Ok(turn)=>turn,Err(error)=>semio_framework_value::RetainedWorkOutcome{work:0,result:Err(semio_framework_value::OriginalRetirementFailure::from_work_refusal(error))}};Exit::pay(effect,turn.work)?;self.last_native_work=history.last_turn_native_work();let step=turn.result?;
            semio_framework_value::retained_clone::admit_retained_clone_close(child,step,history.terminal_is_empty(),"original archive history decoder")?;
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if let Some(parent)=self.paged_parent.as_mut(){
            if parent.has_receiver(){
                let step=Exit::resume(parent.close_receiver(effect))?;
                return Ok(RetainedCloneStep::Progress(step.progress()));
            }
            if parent.pages.is_some(){
                return match semio_framework_value::retirement::admit_owned_retirement(&mut parent.pages,effect).result {
                    Ok(Some((owner,progress)))=>{self.retained=Some(owner);Ok(RetainedCloneStep::Progress(progress))},
                    Ok(None)=>Ok(RetainedCloneStep::Progress(empty)),
                    Err(error)=>Err(error.into())
                };
            }
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(empty)); }
            self.paged_parent.take();
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..empty }));
        }
        if self.history_custody.is_none(){self.history_custody=self.decoded_history.take();}
        if self.history_custody.is_some(){
            return match semio_framework_value::retirement::admit_owned_retirement(&mut self.history_custody,effect).result {
                Ok(Some((owner,progress)))=>{self.retained=Some(owner);semio_framework_value::retained_clone::admit_retained_clone_progress(child,progress,"original archive history birth")?;Ok(RetainedCloneStep::Progress(progress))}
                Ok(None)=>Ok(RetainedCloneStep::Progress(empty)),
                Err(error)=>Err(error.into())
            };
        }
        if self.archive.is_some(){
            return match semio_framework_value::retirement::admit_owned_retirement(&mut self.archive,effect).result {
                Ok(Some((owner,progress)))=>{self.archive_retirement=Some(owner);semio_framework_value::retained_clone::admit_retained_clone_progress(child,progress,"original physical archive birth")?;Ok(RetainedCloneStep::Progress(progress))}
                Ok(None)=>Ok(RetainedCloneStep::Progress(empty)),
                Err(error)=>Err(error.into())
            };
        }
        Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"archive close lost its quoted original frontier").into())
        })();
        Exit::settle(effect,result)
    }

    /// 🧮️ Borrows actual native decoder work independently of delegated reported work.
    pub fn last_turn_native_work(&self)->u128{self.last_native_work}

}

impl<P, Mutation> Drop for ActiveDocumentArchiveLoad<P, Mutation>
where
    P: ::semio_os_kernel::StoreState,
    Mutation: ::semio_os_kernel::StoreMutationFor<P>,
{
    fn drop(&mut self) {
        assert!(
            std::thread::panicking()
                || (self.archive.is_none() && self.paged_parent.is_none()
                    && self.archive_retirement.is_none()
                    && self.history.is_none()
                    && self.history_custody.is_none()
                    && self.decoded_history.is_none()
                    && self.member.is_none()
                    && self.rejected_ingress.is_none()
                    && self.retained.is_none()
                    && self.hydration.is_none()
                    && self.replacement.is_none()
                    && self.fault.capacity() == 0),
            "recursive document archive operation reached Drop before its retained input owner was terminal empty",
        );
    }
}

/// 🧭️ Retains the exact borrowed archive and its bounded validation frontier before registry transfer.
#[derive(Clone,Copy,Default,semio_framework_value::RetireOwned)]
pub struct OriginalDocumentArchiveAdmission{source:Option<(u64,u64,usize)>,donor:usize,operation:u64,members:usize,phase:u8,row:usize,search:usize,field:usize,offset:usize,payload:usize,ready:bool}
impl OriginalDocumentArchiveAdmission{
 pub const fn empty()->Self{Self{source:None,donor:0,operation:0,members:0,phase:0,row:0,search:0,field:0,offset:0,payload:0,ready:false}}
 pub fn completed(&self)->bool{self.phase==6}
 pub fn validate_step(&mut self,operation:u64,archive:&mut protocol::DocumentArchivePack,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  let donor = std::ptr::from_mut(archive).addr();
  self.validate_donor(operation, donor, (archive.parent_pack.len(), archive.parent_spr.len()), &mut archive.members, cx)
 }

 /// 🧾 Validates the original archive metadata without coalescing either owned page stream.
 pub fn validate_paged_step(
  &mut self, operation: u64,
  pages: &mut protocol::channel::archive_ingress::DocumentArchiveParentPages,
  archive: &mut protocol::DocumentArchivePack,
  cx: &mut semio_framework_job::StepContext<'_>,
 ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
  if !archive.parent_spr.is_empty() || (!pages.pack.is_empty() && !archive.parent_pack.is_empty()) {
   return Err(archive_admission_fault("paged archive wrote two original parent backings").into());
  }
  let donor = std::ptr::from_mut(pages).addr();
  let pack_len = pages.pack.len().max(archive.parent_pack.len());
  self.validate_donor(operation, donor, (pack_len, pages.spr.len()), &mut archive.members, cx)
 }

 fn validate_donor(
  &mut self, operation: u64, donor: usize, (pack_len, spr_len): (usize, usize),
  members: &mut [protocol::OwnedDocumentMemberPackEntry],
  cx: &mut semio_framework_job::StepContext<'_>,
 ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
  let identity = (cx.operation().0, cx.generation().0, cx.original_source_parent()?.source_identity()?);
  if self.source.is_some_and(|source|source!=identity)||self.source.is_some()&&(self.operation!=operation||self.donor!=donor||self.phase!=6&&self.members!=members.len()){return Err(archive_admission_fault("archive admission requires its unchanged Source and donor").into())}
  if self.phase==6{return if pack_len == 0&&spr_len == 0&&members.is_empty(){Ok(true)}else{Err(archive_admission_fault("transferred archive donor must remain empty").into())}}if cx.is_cancelled(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled,"archive admission observed cancellation").into())}
  if !archive_admission_charge(cx,std::mem::size_of::<Self>())?{return Ok(false)}
  if self.source.is_none(){if members.len()>protocol::DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS{return Err(document_load_fault(semio_plugin_decl_app::DOCUMENT_LOAD_TOO_MANY_MEMBERS_CODE,"archive member count exceeds its declared bound").with_param("count",members.len().to_string()).with_param("maximum",protocol::DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS.to_string()).into())}if spr_len == 0{return Err(document_load_fault(semio_plugin_decl_app::DOCUMENT_LOAD_INCOMPLETE_CODE,"archive parent pair must hold its content and its history").into())}self.source=Some(identity);self.donor=donor;self.operation=operation;self.members=members.len();self.payload=pack_len.checked_add(spr_len).ok_or_else(||archive_admission_fault("archive byte count overflow"))?;self.phase=1;return Ok(false)}
  match self.phase{
   1=>{if self.row<self.members{let(ordinal,bytes)=(members[self.row].ordinal,members[self.row].envelope_pack.len());if bytes>store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES{return Err(document_load_fault(semio_plugin_decl_app::DOCUMENT_LOAD_MEMBER_TOO_LARGE_CODE,"archive member envelope exceeds the store's member envelope bound").with_param("ordinal",(u64::from(ordinal)+1).to_string()).with_param("bytes",bytes.to_string()).with_param("maximum",store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_BYTES.to_string()).into())}self.payload=self.payload.checked_add(members[self.row].envelope_pack.len()).ok_or_else(||archive_admission_fault("archive byte count overflow"))?;self.row+=1;}else{if self.payload>protocol::DOCUMENT_ARCHIVE_MAXIMUM_BYTES{return Err(document_load_fault(semio_plugin_decl_app::DOCUMENT_LOAD_TOO_LARGE_CODE,"archive exceeds its declared byte bound").with_param("bytes",self.payload.to_string()).with_param("maximum",protocol::DOCUMENT_ARCHIVE_MAXIMUM_BYTES.to_string()).into())}self.row=0;self.search=0;self.phase=2;}},
   2=>{if self.row==self.members{self.row=0;self.field=0;self.offset=0;self.phase=3;}else if self.search==self.members{return Err(document_load_fault(semio_plugin_decl_app::DOCUMENT_LOAD_MEMBER_INVALID_CODE,"archive member ordinals must be unique and contiguous").with_param("ordinal",(self.row+1).to_string()).into())}else if members[self.search].ordinal as usize==self.row{let bytes=std::mem::size_of::<protocol::OwnedDocumentMemberPackEntry>()*2;if !archive_admission_charge(cx,bytes)?{return Ok(false)}members.swap(self.row,self.search);self.row+=1;self.search=self.row;}else{self.search+=1;}},
   3=>{if self.row==self.members{self.row=0;self.phase=4;}else{let entry=&members[self.row];if entry.envelope_pack.is_empty(){return Err(document_load_fault(semio_plugin_decl_app::DOCUMENT_LOAD_MEMBER_INVALID_CODE,"archive member envelope must be present").with_param("ordinal",(self.row+1).to_string()).into())}let fields=[entry.reference.artifact_id.as_str(),entry.reference.artifact_kind.as_str(),entry.reference.standard.as_str(),entry.reference.subset.as_str(),entry.owner.parent.artifact_id.as_str(),entry.owner.parent.artifact_kind.as_str(),entry.owner.parent.standard.as_str(),entry.owner.parent.subset.as_str(),entry.owner.slot.as_str(),entry.owner.child_id.as_str()];let field=fields[self.field];if field.is_empty()||field.len()>store::MEMBER_OPEN_IDENTITY_BYTES{return Err(document_load_fault(semio_plugin_decl_app::DOCUMENT_LOAD_MEMBER_INVALID_CODE,"archive member identity exceeds its declared bounds").with_param("ordinal",(self.row+1).to_string()).into())}while self.offset<field.len()&&!cx.should_yield(){let character=field[self.offset..].chars().next().ok_or_else(||archive_admission_fault("archive member identity lost its character frontier"))?;cx.consume_fuel(1);if character.is_control(){return Err(archive_admission_fault("archive member identity contains a control character").into())}self.offset+=character.len_utf8();}if self.offset==field.len(){self.offset=0;self.field+=1;if self.field==fields.len(){self.field=0;self.row+=1;}}}},
   4=>{if self.row<self.members/2{if !archive_admission_charge(cx,std::mem::size_of::<protocol::OwnedDocumentMemberPackEntry>()*2)?{return Ok(false)}members.swap(self.row,self.members-1-self.row);self.row+=1;}else{self.phase=5;self.ready=true;}},
   5=>return Ok(self.ready),
   _=>return Err(archive_admission_fault("archive admission frontier is invalid").into())
  }Ok(false)
 }
 /// 🧺️ Transfers the validated command parent and membership roster only after history and placement are funded.
 pub fn transfer_command_step<P, Mutation>(
  &mut self, operation: u64,
  pages: &mut protocol::channel::archive_ingress::DocumentArchiveParentPages,
  archive: &mut protocol::DocumentArchivePack,
  history: impl FnOnce(usize) -> Result<protocol::RetainedHistoryDecode, semio_framework_job::OriginalTurnFailure>,
  cx: &mut semio_framework_job::StepContext<'_>,
  charge: impl FnOnce(&mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure>,
  receive: impl FnOnce(ActiveDocumentArchiveLoad<P, Mutation>),
 ) -> Result<bool, semio_framework_job::OriginalTurnFailure>
 where
  P: ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + ::semio_os_kernel::StoreState,
  Mutation: ::semio_os_kernel::StoreMutationFor<P>,
 {
  self.transfer_step(cx, |cx| {
   let history = history(pages.spr.len())?;
   charge(cx)?;
   receive(ActiveDocumentArchiveLoad::from_command_parent(operation, std::mem::take(pages), std::mem::take(archive), history));
   Ok(())
  })
 }
 pub fn transfer_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>,transfer:impl FnOnce(&mut semio_framework_job::StepContext<'_>)->Result<(),semio_framework_job::OriginalTurnFailure>)->Result<bool,semio_framework_job::OriginalTurnFailure>{if self.phase!=5||!self.ready{return Err(archive_admission_fault("archive transfer requires completed validation").into())}if !archive_admission_charge(cx,std::mem::size_of::<Self>())?{return Ok(false)}transfer(cx)?;self.phase=6;self.ready=false;Ok(true)}
}
fn archive_admission_charge(cx:&mut semio_framework_job::StepContext<'_>,bytes:usize)->Result<bool,semio_framework_job::OriginalTurnFailure>{let grant=cx.retained_grant();if cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);Ok(true)}
fn archive_admission_fault(message:&'static str)->ValueError{ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,message)}

#[cfg(test)]
mod original_archive_admission_laws{
 use super::*;use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};use semio_framework_value::{RetainedCloneGrant,ValueRefusalKind};fn clock()->Option<u64>{Some(1000)}
 #[test]
 fn borrowed_archive_keeps_its_actual_donor_on_denial_foreign_source_cancel_and_failed_transfer(){
  let grant=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:65536,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(9801),Generation(1),grant,clock,1000000,1000000);let mut donor=protocol::DocumentArchivePack{parent_pack:vec![1],parent_spr:vec![2],members:Vec::new()};let mut cursor=OriginalDocumentArchiveAdmission::empty();
  let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant};assert!(!caller.turn(denied,|cx|cursor.validate_step(17,&mut donor,cx)).unwrap());assert!(cursor.source.is_none());assert_eq!(caller.receipt(),Default::default());
  let mut ready=false;for _ in 0..32{ready=caller.turn(grant,|cx|cursor.validate_step(17,&mut donor,cx)).unwrap();if ready{break}}assert!(ready);assert_eq!(donor.parent_pack,[1]);assert_eq!(donor.parent_spr,[2]);
  let mut foreign=OriginalJobFixtureCaller::admit(OperationId(9801),Generation(1),grant,clock,1000000,1000000);assert!(foreign.turn(grant,|cx|cursor.validate_step(17,&mut donor,cx)).is_err());assert_eq!(foreign.receipt(),Default::default());foreign.fund_closure(65536,0);foreign.retire(grant);
  assert!(caller.turn(grant,|cx|cursor.transfer_step(cx,|_|Err(ValueError::literal(ValueRefusalKind::WorkLimit,"retained recipient refused").into()))).is_err());assert!(!cursor.completed());assert_eq!(donor.parent_pack,[1]);assert_eq!(donor.parent_spr,[2]);
  caller.cancel().cancel_now();assert!(caller.turn(grant,|cx|cursor.validate_step(17,&mut donor,cx)).is_err());assert!(!cursor.completed());assert_eq!(donor.parent_pack,[1]);caller.fund_closure(65536,0);caller.retire(grant);
 }
 #[test]
 fn actual_source_validation_matches_the_portable_ordinal_corpus_without_payload_allocation(){
  let law:serde_json::Value=serde_json::from_str(include_str!("admission.json")).unwrap();let grant=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:65536,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
  for row in law["cases"].as_array().unwrap(){
   let reference=||protocol::DocumentArchiveArtifactRef{artifact_id:"id".into(),artifact_kind:"kind".into(),standard:"standard".into(),subset:"subset".into()};
   let members=row["ordinals"].as_array().unwrap().iter().map(|value|protocol::OwnedDocumentMemberPackEntry{ordinal:value.as_u64().unwrap()as u32,reference:reference(),owner:protocol::DocumentArchiveOwnerRef{parent:reference(),slot:"slot".into(),child_id:"child".into()},envelope_pack:vec![3]}).collect();
   let mut donor=protocol::DocumentArchivePack{parent_pack:vec![1],parent_spr:vec![2],members};let mut cursor=OriginalDocumentArchiveAdmission::empty();let mut caller=OriginalJobFixtureCaller::admit(OperationId(9802),Generation(1),grant,clock,1000000,1000000);let mut accepted=false;let mut refused=false;
   for _ in 0..4096{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(grant,|cx|cursor.validate_step(18,&mut donor,cx)));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));match result{Ok(true)=>{accepted=true;break},Ok(false)=>{},Err(_)=>{refused=true;break}}}
   assert_eq!(accepted,row["accepted"].as_bool().unwrap());if accepted{assert_eq!(donor.members.iter().map(|member|u64::from(member.ordinal)).collect::<Vec<_>>(),row["expected"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()).collect::<Vec<_>>());}else{assert!(refused)}assert_eq!(donor.parent_pack,[1]);assert_eq!(donor.parent_spr,[2]);caller.fund_closure(65536,0);caller.retire(grant);
  }
 }


 #[test]
 fn paged_source_matches_the_portable_ordinal_corpus_without_payload_allocation(){
  let law:serde_json::Value=serde_json::from_str(include_str!("admission.json")).unwrap();let grant=RetainedCloneGrant{maximum_items:10000,maximum_copy_bytes:65536,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
  for row in law["cases"].as_array().unwrap(){
   let reference=||protocol::DocumentArchiveArtifactRef{artifact_id:"id".into(),artifact_kind:"kind".into(),standard:"standard".into(),subset:"subset".into()};
   let members=row["ordinals"].as_array().unwrap().iter().map(|value|protocol::OwnedDocumentMemberPackEntry{ordinal:value.as_u64().unwrap()as u32,reference:reference(),owner:protocol::DocumentArchiveOwnerRef{parent:reference(),slot:"slot".into(),child_id:"child".into()},envelope_pack:vec![3]}).collect();
   let mut archive=protocol::DocumentArchivePack{members,..Default::default()};let mut pages=protocol::channel::archive_ingress::DocumentArchiveParentPages{pack:semio_framework_value::paged::PagedBytes::try_from_slice(&[1]).unwrap(),spr:semio_framework_value::paged::PagedBytes::try_from_slice(&[2]).unwrap()};
   let mut cursor=OriginalDocumentArchiveAdmission::empty();let mut caller=OriginalJobFixtureCaller::admit(OperationId(9803),Generation(1),grant,clock,1000000,1000000);let mut accepted=false;let mut refused=false;
   for _ in 0..4096{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(grant,|cx|cursor.validate_paged_step(19,&mut pages,&mut archive,cx)));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));match result{Ok(true)=>{accepted=true;break},Ok(false)=>{},Err(_)=>{refused=true;break}}}
   assert_eq!(accepted,row["accepted"].as_bool().unwrap());if accepted{assert_eq!(archive.members.iter().map(|member|u64::from(member.ordinal)).collect::<Vec<_>>(),row["expected"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()).collect::<Vec<_>>());}else{assert!(refused)}assert_eq!((pages.pack.len(),pages.spr.len()),(1,1));caller.fund_closure(65536,0);caller.retire(grant);
  }
 }

 #[test]
 fn archive_history_extent_matches_the_portable_transport_bound(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("admission.json")).unwrap();
    let law=&fixture["history"];
    let limit=law["archiveLimit"].as_u64().unwrap() as u32;
    let limits=DOCUMENT_ARCHIVE_HISTORY_LIMITS;
    assert_eq!(limits.file_bytes,limit);
    assert_eq!(limits.frame_body_bytes,limit);
    assert_eq!(limits.maximum_binary_bytes,limit);
    assert_eq!(DOCUMENT_ARCHIVE_HISTORY_ALLOCATION_BYTES,law["historyAllocationLimit"].as_u64().unwrap() as usize);
    assert_eq!(semio_framework_trace::GUEST_HOST_ANSWER_CEILING_BYTES,law["transportLimit"].as_u64().unwrap() as usize);
    for row in law["cases"].as_array().unwrap(){
        let bytes=|key:&str|row[key].as_u64().unwrap() as u32;
        let accepted=bytes("archiveBytes")<=limits.file_bytes
            &&bytes("frameBodyBytes")<=limits.frame_body_bytes
            &&bytes("binaryBytes")<=limits.maximum_binary_bytes;
        assert_eq!(accepted,row["accepted"].as_bool().unwrap(),"{}",row["name"]);
    }
 }
}

#[cfg(test)]
mod progress_laws {
    use super::document_archive_load_completed;

    /// 📊️ LAW: every part of the load adds to `completed` and none can lower it, so one load's progress only moves forward.
    #[test]
    fn completed_adds_fold_stage_and_member_passes_and_never_decreases() {
        assert_eq!(document_archive_load_completed(1, 127, 0, 0, 0, 0), 128);
        let walk = [(1, 127, 3, 0, 0, 0), (1, 127, 4, 2, 0, 0), (1, 127, 4, 5, 9, 0), (1, 127, 4, 5, 90_000, 7), (1, 127, 8, 8, 90_000, 7)].map(|(a, b, c, d, e, f)| document_archive_load_completed(a, b, c, d, e, f));
        assert!(walk.windows(2).all(|pair| pair[0] <= pair[1]), "{walk:?}");
        assert_eq!(document_archive_load_completed(u64::MAX, 1, 1, 1, 1, 1), u64::MAX);
    }

    /// 📊️ LAW: hydration steps after the fold (admission, cursors, retirement) move `completed` and `total` together while the fold counter is frozen, so a status poll never reads a slow hydration as a stall.
    #[test]
    fn hydration_steps_advance_completed_while_the_fold_counter_is_frozen() {
        let steps = (0..40).map(|work| document_archive_load_completed(0, 1, 0, 0, 0, work)).collect::<Vec<_>>();
        assert!(steps.windows(2).all(|pair| pair[0] < pair[1]), "{steps:?}");
    }
}

#[cfg(test)]
mod stall_wait_laws {
    use super::StallWait;

    /// ⏳️ LAW (vectors `⏳️archive-wait`): a wait ends as expired exactly when its witness stayed unchanged for the ceiling; any witness change or clear restarts it; no clock counts one tick per observation and expires by count.
    #[test]
    fn a_wait_expires_only_while_its_witness_stays_unchanged() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔬️plugin-runtime-runtime-close-budget/🧫️fixtures/⏳️archive-wait/🔣️.json")).unwrap();
        let ceiling = fixture["ceilingUs"].as_u64().unwrap();
        for sequence in fixture["sequences"].as_array().unwrap() {
            let mut wait = StallWait::<u64>::default();
            let mut expired = false;
            for step in sequence["steps"].as_array().unwrap() {
                if step["clear"].as_bool().unwrap_or(false) {
                    wait.clear();
                    continue;
                }
                let mut waited = 0;
                for _ in 0..step["repeat"].as_u64().unwrap_or(1) {
                    waited = wait.observe(step["nowUs"].as_u64(), step["witness"].as_u64().unwrap());
                    expired |= waited >= ceiling;
                }
                assert_eq!(waited, step["waitedUs"].as_u64().unwrap(), "{sequence}");
            }
            assert_eq!(expired, sequence["expires"].as_bool().unwrap(), "{sequence}");
        }
    }
}

#[cfg(test)]
mod fault_once_laws {
    use super::{reported_fault, ActiveDocumentArchiveLoadState as State};

    fn state(name: &str) -> State {
        match name { "Pending" => State::Pending, "Running" => State::Running, "Ready" => State::Ready, "Cancelled" => State::Cancelled, "Fault" => State::Fault, other => panic!("unknown state {other}") }
    }

    /// 🛑️ LAW (vectors `🛑️fault-once`): a status carries the encoded fault only in the terminal `Fault` state, so a faulted load that still retires what it held emits it once, not with every host poll.
    #[test]
    fn the_failure_is_reported_once_with_the_terminal_status_and_never_while_the_load_still_retires() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔬️plugin-runtime-runtime-close-budget/🧫️fixtures/🛑️fault-once/🔣️.json")).unwrap();
        let fault: Vec<u8> = fixture["fault"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
        for (name, reports) in fixture["states"].as_object().unwrap() {
            assert_eq!(reported_fault(state(name), &fault), if reports.as_bool().unwrap() { fault.clone() } else { Vec::new() }, "{name}");
        }
        for row in fixture["polls"].as_array().unwrap() {
            let reported = row["states"].as_array().unwrap().iter().filter(|name| !reported_fault(state(name.as_str().unwrap()), &fault).is_empty()).count();
            assert_eq!(reported as u64, row["reportedPolls"].as_u64().unwrap(), "{}", row["id"]);
        }
    }
}
