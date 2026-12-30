//! 🔭️ Staged slice of the `maintenance-ladder` band of the mounted artifact instance: its `instance-docs` members (WP6 step S0 of the instance family).
//!
//! 🪜️ The live-maintenance rotation of one hosted app: priority and pressure units first, then a fair fixed round robin
//! in which an empty stage never consumes the call. Every unit quotes its next demand on all axes and spends the caller's
//! unchanged grant on exactly one owner; the same module drives the envelope-ingress, store-replacement and archive-load
//! frontiers for both the live rotation and the close ladder.
use semio_plugin_document_media::{STORE_REPLACEMENT_STAGES, ArchiveCopyRoot, ArchiveLoadIntent, ActiveArtifactStoreReplacementState, ActiveDocumentArchiveLoad, ActiveDocumentArchiveLoadPhase, ActiveDocumentArchiveLoadState, ArtifactEnvelopeDecodeOperationPoll, ArtifactStoreReplacementRefusal, PendingDocumentArchiveMember};
use semio_plugin_decl_app::{ArtifactApp, DOCUMENT_LOAD_FAILED_CODE, DOCUMENT_LOAD_HISTORY_INVALID_CODE, document_load_fault};
use store::os_store::store_schema::ArtifactEnvelope;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use semio_framework_value::ByteReadSource as _;
use semio_framework_artifact_reference::ArtifactRef;
use semio_plugin_instance_children::children_components::ChildComposition;
use semio_plugin_decl_emission::Emit;
use crate::EnvelopeJobs;
use semio_framework::{Fault, FaultFrom};
use std::future::Future;
use semio_plugin_instance_stores::stores_components::InstanceStores;
use store::{MemberFactory, Mutation, ReferenceSpaceMember};
use protocol::OpText;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_ownership::bounded_ownership::{PluginLifecycleStep, plugin_retirement_fault};
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_ui_contract::*;
use semio_framework_value::{RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};

/// 🚦️ The actual caller turn answers the parent history decoder's yield and cancellation checkpoints.
struct StepTurn<'a,'b>{actual:std::sync::Mutex<&'a mut semio_framework_job::StepContext<'b>>,closing:bool}

impl protocol::RetainedHistoryTurn for StepTurn<'_, '_> {
    fn should_yield(&self)->bool{self.actual.try_lock().map_or(true,|cx|if self.closing{cx.retirement_should_yield()}else{cx.should_yield()})}
    fn is_cancelled(&self)->bool{self.actual.try_lock().map_or(true,|cx|cx.is_cancelled())}
}
impl semio_plugin_document_media::ArchiveWorkTurn for StepTurn<'_,'_>{
    fn work_turn(&self)->Option<semio_framework_value_native_owned::native_decoding::OriginalSourceTurnIdentity>{self.actual.try_lock().ok().and_then(|cx|cx.original_source_turn_identity())}
    fn admits(&self,observed:u64,additional:u64)->Result<bool,ValueError>{
        let cx=self.actual.try_lock().map_err(|_|ValueError::invariant("original archive caller is already borrowed"))?;
        let paused=if self.closing{cx.retirement_should_yield()}else{cx.should_yield()};
        Ok(!paused&&(self.closing||!cx.is_cancelled())&&observed.checked_add(additional).is_some_and(|work|work<=cx.fuel_remaining()))
    }
}

/// 🧾️ Retains a producer's original failure beside any independent caller receiving refusal.
fn archive_retirement_failure(error:semio_framework_value::OriginalRetirementFailure,receiving:Option<semio_framework_job::OriginalTurnFailure>,progress:RetainedCloneProgress)->semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure{
 use semio_plugin_ownership::bounded_ownership::{PluginLifecycleFailure,PluginLifecyclePrimary};
 let primary=match receiving{
  None=>PluginLifecyclePrimary::Retirement(error),
  Some(receiving)=>{
   let semio_framework_job::OriginalTurnFailure{effects,primary,receipt_refusal,context_refusal,work_refusal}=receiving;
   let semio_framework_job::OriginalTurnPrimary::Value(receiving_primary)=primary else{unreachable!("native work reconciliation authors value refusals")};
   PluginLifecyclePrimary::RetirementReceiving(semio_framework_job::OriginalRetirementReceivingPrimary{retirement:error,receiving_primary,receiving_effects:effects,receiving_receipt_refusal:receipt_refusal,receiving_context_refusal:context_refusal,receiving_work_refusal:work_refusal})
  }
 };
 PluginLifecycleFailure{effects:progress,primary,receipt_refusal:None,context_refusal:None,work_refusal:None}
}
/// ⏱️ The shortest time one ladder call keeps taking hydration steps; a longer turn scales it.
pub const HYDRATION_BATCH_SLICE_US: u64 = 8_000;

/// 🚜️ Whether a ladder call takes another hydration step: a step is far cheaper than the guest turns around one call, so steps run until the turn
/// yields or is cancelled, the grant ends or the pass slice is spent. Without a clock a call takes one step.
pub fn hydration_batch_open(stop: bool, items_left: usize, elapsed_us: Option<u64>, slice_us: u64) -> bool {
    !stop && items_left > 0 && elapsed_us.is_some_and(|elapsed| elapsed < slice_us)
}

/// 📇️ Checks the history head against the saved history bytes and decodes its snapshot, one step each. An absent or stale
/// head, and one whose snapshot does not decode, loads by replay.
fn verified_history_head<P: ArtifactPack>(paged: Option<&dyn protocol::RetainedWireByteSource>, whole: Option<&[u8]>) -> Option<store::HydrationHead<P>> {
    let paged = paged.and_then(|source| (0..source.original_source_identity().extent).map(|index| source.byte_at(index)).collect::<Option<Vec<u8>>>());
    let head = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::current_history_head(paged.as_deref().or(whole)?))?;
    let snapshot = P::decode_pack(&head.state.snapshot).ok()?;
    Some(store::HydrationHead { state: head.state, edits: head.edits, snapshot: Some(snapshot) })
}

/// 📇️ Hands a fresh envelope hydration the head's position and keeps the snapshot for the store replacement that replays.
/// A head the hydration does not take is dropped, so the replacement replays too.
fn offer_history_head<P, M>(hydration: Option<&mut store::RetainedPersistedDocumentHydration<P, M>>, head: &mut Option<store::HydrationHead<P>>)
where
    P: ArtifactPack + store::os_store::serialization::ArtifactStoreSnapshot + store::StoreState,
    M: store::StoreMutationFor<P> + protocol::OpBinaryReceiving,
{
    let taken = hydration.zip(head.as_ref()).is_some_and(|(hydration, head)| hydration.open_from_head(store::HydrationHead { state: head.state.clone(), edits: head.edits, snapshot: None }));
    if !taken {
        *head = None;
    }
}

fn receive_archive<T>(cx:&mut semio_framework_job::StepContext<'_>,grant:RetainedCloneGrant,fuel:u64,turn:semio_framework_value::RetainedWorkOutcome<T,semio_framework_value::OriginalRetirementFailure>,progress:RetainedCloneProgress,observed:u128)->Result<T,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
 use semio_framework_job_native_decode::{OriginalNativeDecodeSource,OriginalNativeDecodeIssued};
 let outcome=OriginalNativeDecodeSource::receive_observed_work(cx,grant,fuel,OriginalNativeDecodeIssued{value:turn.result,grant,progress,work:u64::try_from(turn.work).unwrap_or(u64::MAX)},u64::try_from(observed).unwrap_or(u64::MAX)); match (outcome.value,outcome.receiving_refusal) {
  (Ok(value),None)=>Ok(value),
  (Ok(_),Some(failure))=>{let mut failure:semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure=failure.into();failure.effects=progress;Err(failure)},
  (Err(error),receiving)=>Err(archive_retirement_failure(error,receiving,progress)),
 }
}

#[doc(hidden)]
pub fn item() -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, ..Default::default() }
}

#[doc(hidden)]
pub fn item_demand() -> RetirementDemand {
    RetirementDemand { depth: 1, ..Default::default() }
}

fn nonzero(demand: RetirementDemand) -> RetirementDemand {
    if demand == RetirementDemand::default() { item_demand() } else { demand }
}

#[doc(hidden)]
pub fn idle() -> PluginLifecycleStep {
    PluginLifecycleStep::Progress(RetainedCloneProgress::default())
}

#[doc(hidden)]
pub fn progressed(step: RetainedCloneStep) -> PluginLifecycleStep {
    PluginLifecycleStep::Progress(step.progress())
}

#[doc(hidden)]
pub fn removed(progress: RetainedCloneProgress) -> PluginLifecycleStep {
    PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: progress.copied_items.max(1), ..progress })
}

/// 🎟️ Whether this turn can still pay for the parent's owner catalog. A large archive spends most of a turn before it is due, and the
/// catalog refuses a short grant for good instead of waiting, so the load has to go on in the next turn.
fn store_owners_are_funded<A: ArtifactApp>(grant: RetainedCloneGrant) -> Result<bool, ValueError> {
    Ok(semio_framework_value::retained_clone::retained_clone_grant_admits(grant, A::document_store_owners_source_demands()?))
}

/// 🧯️ Turns a refused owner-catalog admission into its fault, keeping the receipt the refused build actually spent.
fn owners_admission_fault<P, Mutation>(refusal: store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<P, Mutation>) -> Fault
where
    P: store::StoreState,
    Mutation: store::StoreMutationFor<P>,
{
    let store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError { error, owners, progress } = refusal;
    std::mem::forget(owners);
    plugin_retirement_fault(error).with_retained_progress(progress)
}

/// 🧺️ Builds the app's exact owner catalog and hands a rejected envelope to its original retirement; the answer carries both receipts.
pub fn retire_document_archive_envelope<A: ArtifactApp>(envelope: ArtifactEnvelope<A::Snapshot, A::Mutation>, grant: RetainedCloneGrant) -> Result<(Box<dyn store::ErasedSnapshotRetirement>, RetainedCloneProgress), Fault> {
    let (owners, built) = match A::build_document_store_owners(grant) {
        Some(Ok(built)) => built,
        Some(Err(refusal)) => {
            std::mem::forget(envelope);
            return Err(owners_admission_fault(refusal));
        }
        None => {
            std::mem::forget(envelope);
            return Err(document_load_fault(DOCUMENT_LOAD_FAILED_CODE, "document archive hydration lost its exact owner catalog while retiring a rejected envelope"));
        }
    };
    let remaining = RetainedCloneGrant {
        maximum_items: grant.maximum_items.saturating_sub(built.copied_items),
        maximum_copy_bytes: grant.maximum_copy_bytes.saturating_sub(built.copied_bytes),
        maximum_capacity_bytes: grant.maximum_capacity_bytes.saturating_sub(built.retained_capacity_bytes),
        maximum_release_bytes: grant.maximum_release_bytes.saturating_sub(built.released_bytes),
        maximum_depth: grant.maximum_depth,
    };
    match owners.retire_envelope_uninstalled(envelope, remaining) {
        Ok((retirement, progress)) => Ok((retirement, built.checked_add(progress).map_err(plugin_retirement_fault)?)),
        Err((error, owners, envelope)) => {
            std::mem::forget((owners, envelope));
            Err(plugin_retirement_fault(error).with_retained_progress(built))
        }
    }
}

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static> EnvelopeJobs<A, M> {
    pub fn document_archive_load_demands(&self, active: &ActiveDocumentArchiveLoad<A::Snapshot, A::Mutation>, closing: bool, body: usize) -> Result<RetirementDemand, ValueError> {
        let item = item_demand();
        if closing && active.terminal() && active.inputs_are_empty() {
            return Ok(active.terminal_removal_demands());
        }
        if active.terminal_target.is_some() || (closing && !active.terminal()) {
            return Ok(if active.replacement.is_some() || active.inputs_are_empty() { item } else { nonzero(active.retirement_demands(body)?) });
        }
        if active.state == ActiveDocumentArchiveLoadState::Pending {
            return Ok(item);
        }
        Ok(match active.phase {
            ActiveDocumentArchiveLoadPhase::DecodeParent => {
                let quote = active.history.as_ref().map_or_else(|| Ok(RetirementDemand::default()), |history| history.demands(body))?;
                RetirementDemand { copy_bytes: quote.copy_bytes.max(1), capacity_bytes: quote.capacity_bytes, release_bytes: quote.release_bytes, depth: quote.depth.max(item.depth) }
            }
            ActiveDocumentArchiveLoadPhase::DecodeHead => item,
            ActiveDocumentArchiveLoadPhase::MergeParent | ActiveDocumentArchiveLoadPhase::Terminal => RetirementDemand::default(),
            ActiveDocumentArchiveLoadPhase::HydrateParent => {
                if active.hydration.is_none() {
                    let source = A::document_store_owners_source_demands()?;
                    RetirementDemand { depth: source.depth.max(item.depth), ..source }
                } else {
                    RetirementDemand { capacity_bytes: store::os_store::snapshot_read::retire_document_envelope_birth_bytes::<A::Snapshot, A::Mutation>() + size_of::<store::os_store::document_store_owners::DocumentStoreOwners<A::Snapshot, A::Mutation>>(), depth: 4, ..Default::default() }
                }
            }
            ActiveDocumentArchiveLoadPhase::FillMember => {
                let length = active.member.as_ref().and_then(|member| member.entry.as_ref().map(|entry| entry.envelope_pack.len().saturating_sub(member.copied).min(store::os_store::owned_schema_decode::OWNED_SCHEMA_DECODE_PAGE_BYTES))).unwrap_or(0);
                RetirementDemand { copy_bytes: length, capacity_bytes: length, ..item }
            }
            ActiveDocumentArchiveLoadPhase::RetireMemberSource => active.member.as_ref().map_or(item, |member| nonzero(member.source_retirement_demands())),
            ActiveDocumentArchiveLoadPhase::AwaitingMembers if active.mounted_archive.is_some() => RetirementDemand { copy_bytes: size_of_val(&active.mounted_archive), ..item },
            ActiveDocumentArchiveLoadPhase::AwaitingMembers | ActiveDocumentArchiveLoadPhase::BeginMember | ActiveDocumentArchiveLoadPhase::AdmitMember | ActiveDocumentArchiveLoadPhase::SealMembers => item,
            ActiveDocumentArchiveLoadPhase::AwaitReplacement => RetirementDemand { copy_bytes: size_of::<Option<(u64, [u8; 32])>>(), ..item },
        })
    }

    pub(crate) fn drive_document_archive_terminal(&mut self, active: &mut ActiveDocumentArchiveLoad<A::Snapshot, A::Mutation>, grant: RetainedCloneGrant, cx:&mut semio_framework_job::StepContext<'_>) -> Result<PluginLifecycleStep, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        let target = active.terminal_target.ok_or_else(|| document_load_fault(DOCUMENT_LOAD_FAILED_CODE, "recursive document archive terminal cleanup has no target"))?;
        if let Some(parent)=active.paged_parent.as_mut().filter(|parent|parent.pending_demand().is_some()){
            return Ok(PluginLifecycleStep::Progress(parent.recover_pending(cx)?));
        }
        if let Some(handle) = active.replacement {
            if let Some(replacement) = self.store_replacement_jobs.get(handle.operation.0) {
                active.note_replacement_decoded(replacement.decoded);
                    active.note_replacement_work(replacement.member_work);
                if target != ActiveDocumentArchiveLoadState::Ready {
                    self.cancel_artifact_store_replacement(handle)?;
                }
                let poll = self.poll_artifact_store_replacement(handle);
                if matches!(poll, ArtifactEnvelopeDecodeOperationPoll::Ready | ArtifactEnvelopeDecodeOperationPoll::Cancelled | ArtifactEnvelopeDecodeOperationPoll::Fault) && self.acknowledge_artifact_store_replacement(handle)? {
                    active.replacement = None;
                    return Ok(PluginLifecycleStep::Progress(item()));
                }
                return Ok(idle());
            }
            active.replacement = None;
            if target == ActiveDocumentArchiveLoadState::Ready {
                return Err(document_load_fault(DOCUMENT_LOAD_FAILED_CODE, "ready recursive document archive lost its replacement acknowledgement authority").into());
            }
        }
        if active.inputs_are_empty() {
            if grant.maximum_items == 0 {
                return Ok(idle());
            }
            active.state = target;
            active.phase = ActiveDocumentArchiveLoadPhase::Terminal;
            return Ok(removed(RetainedCloneProgress::default()));
        }
        if let Some(hydration) = active.hydration.as_mut().filter(|owner| {
            active.retained.is_none() && (owner.has_original_failure_to_retire())
        }) {
            let before = cx.retained_progress();
            hydration.retire_original_failure_step(&mut active.retained, cx, grant)?;
            let progress = semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before, cx.retained_progress())?;
            return Ok(PluginLifecycleStep::Progress(progress));
        }
        if let Some(hydration)=active.hydration.as_mut().filter(|hydration|active.retained.is_none() && hydration.requires_original_close()){
            let before=cx.retained_progress();
            hydration.close_original_step(cx)?;
            let after=cx.retained_progress();
            return Ok(if after==before{idle()}else{PluginLifecycleStep::Progress(RetainedCloneProgress{copied_items:after.copied_items-before.copied_items,copied_bytes:after.copied_bytes-before.copied_bytes,retained_capacity_bytes:after.retained_capacity_bytes-before.retained_capacity_bytes,released_bytes:after.released_bytes-before.released_bytes})});
        }
        let fuel=cx.fuel_remaining();
        let Some((poll,_))=cx.with_original_effect(grant,|cx,effect|{let actual=StepTurn{actual:std::sync::Mutex::new(&mut *cx),closing:true};active.close_step(effect,&actual)})? else{return Ok(idle())};
        let turn=match poll{semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn,semio_framework_value::RetainedWorkPoll::Pending{work}=>semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work}};        let progress=match &turn.result {Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};
        let observed=u128::from(active.last_turn_native_work());
        match receive_archive(cx,grant,fuel,turn,progress,observed)? {
            RetainedCloneStep::Complete(progress) => {
                if !active.inputs_are_empty() {
                    return Err(document_load_fault(DOCUMENT_LOAD_FAILED_CODE, "recursive document archive cleanup returned Complete with a live owner").into());
                }
                active.state = target;
                active.phase = ActiveDocumentArchiveLoadPhase::Terminal;
                Ok(removed(progress))
            }
            step => Ok(progressed(step)),
        }
    }

    /// 🔎️ Borrows only the strict inspection receipt matching this live parent instance and document.
    pub fn strict_archive_witness<'a>(&'a self,stores:&'a InstanceStores<A>,children:&'a ChildComposition<M>,document:&str,operation:u64)->Option<&'a crate::envelope_jobs::StrictArchiveWitness>{
        let witness=self.strict_archive_witness.as_ref()?;let envelope=stores.store.envelope();
        if !witness.matches(self.inspection_epoch,children.document_incarnation,stores.store.generation_now(),stores.store.content_revision_now(),children.child_content_generation,envelope.id==document&&envelope.owner.is_none()&&witness.operation==operation){return None}Some(witness)
    }

    /// 🧵️ One granted unit of a whole-document archive load: decode, hydrate, admit every member, seal and await the replacement.
    ///
    /// The archive owns the candidate's member handoff until it begins and seals the roster.
    /// The ordinary replacement lane can still drive a cancelled candidate through retirement.
    pub fn advance_document_archive_load(&mut self, stores: &mut InstanceStores<A>, child_composition: &mut ChildComposition<M>, active: &mut ActiveDocumentArchiveLoad<A::Snapshot, A::Mutation>, grant: RetainedCloneGrant,cx:&mut semio_framework_job::StepContext<'_>) -> Result<PluginLifecycleStep,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        let empty = RetainedCloneProgress::default();
        let item = item();
        let missing = |message: &'static str| document_load_fault(DOCUMENT_LOAD_FAILED_CODE, message);
        if active.terminal_target.is_some() {
            return self.drive_document_archive_terminal(active, grant,cx);
        }
        if active.replacement.is_none() && active.picker_authority.is_some_and(|(_,_,revision,_)|revision!=stores.store.content_revision_now()) {
            return Err(missing("mounted picker archive source revision changed during admission").into());
        }
        if active.replacement.is_none() && active.paged_parent.as_ref().is_some_and(|parent| !parent.is_command_backing() && !parent.folder_witness_matches((child_composition.document_incarnation, stores.store.generation_now()))) {
            return Err(missing("paged folder archive target changed during admission").into());
        }
        if active.replacement.is_none() && active.copy_root.as_ref().is_some_and(|root| !root.matches_destination(&stores.store.envelope().id, stores.store.generation_now())) {
            return Err(missing("archive copy target changed during admission").into());
        }
        if active.state == ActiveDocumentArchiveLoadState::Pending {
            active.state = ActiveDocumentArchiveLoadState::Running;
            return Ok(PluginLifecycleStep::Progress(item));
        }
        match active.phase {
            ActiveDocumentArchiveLoadPhase::DecodeParent => {
                let archive = active.archive.as_ref().ok_or_else(|| missing("recursive document archive parent input owner is absent"))?;
                let decoder = active.history.as_mut().ok_or_else(|| missing("recursive document archive parent history decoder is absent"))?;
                let fuel=cx.fuel_remaining();
                let actual=StepTurn{actual:std::sync::Mutex::new(&mut *cx),closing:false};
                let source: &dyn protocol::RetainedWireByteSource = match active.paged_parent.as_ref() {
                    Some(parent) => parent.spr().ok_or_else(|| missing("document archive has lost its original paged SPR"))?,
                    None => &archive.parent_spr,
                };
                let turn=match active.work.with_loan(&mut (&actual as &dyn semio_plugin_document_media::ArchiveWorkTurn),|loan|decoder.step(source,&actual,grant,&mut active.decoded_history,loan)){Ok(turn)=>turn,Err(error)=>semio_framework_value::RetainedWorkOutcome{work:0,result:Err(semio_framework_value::OriginalRetirementFailure::from_work_refusal(error))}};drop(actual);
                let progress=decoder.take_receipt().map_or_else(||match &turn.result {Err(error)=>error.retained_progress(),_=>Default::default()},|(_,progress)|progress);
                let observed=u128::from(decoder.last_turn_native_work());
                let step=receive_archive(cx,grant,fuel,turn,progress,observed)?;
                match step {
                    protocol::RetainedHistorySourceStep::Fault => Err(document_load_fault(DOCUMENT_LOAD_HISTORY_INVALID_CODE, format!("document archive parent SPR was rejected: {:?}", decoder.fault())).with_retained_progress(progress).into()),
                    protocol::RetainedHistorySourceStep::Ready => {
                        if active.decoded_history.is_none() {
                            return Err((missing("ready recursive document archive history retained no decoded owner")).into());
                        }
                        let decoder = active.history.take().ok_or_else(|| missing("ready recursive document archive history decoder changed before terminal transfer"))?;
                        if !decoder.terminal_is_empty() {
                            active.history = Some(decoder);
                            return Err((missing("ready recursive document archive history decoder retained an untransferred owner")).into());
                        }
                        drop(decoder);
                        active.phase = if active.is_merge() { ActiveDocumentArchiveLoadPhase::MergeParent } else { ActiveDocumentArchiveLoadPhase::DecodeHead };
                        Ok(PluginLifecycleStep::Progress(progress))
                    }
                    protocol::RetainedHistorySourceStep::Closed => Err((missing("recursive document archive history decoder closed before its log was ready")).into()),
                    protocol::RetainedHistorySourceStep::Progress | protocol::RetainedHistorySourceStep::Blocked => {
                        let discovered = if active.is_merge() { 0 } else { progress.copied_items as u64 };
                        active.decoded = active.decoded.saturating_add(progress.copied_items as u64);
                        active.completed = active.completed.saturating_add(discovered);
                        active.total = active.total.saturating_add(discovered);
                        Ok(PluginLifecycleStep::Progress(progress))
                    }
                }
            }
            ActiveDocumentArchiveLoadPhase::DecodeHead => {
                if cx.should_yield() || grant.maximum_items == 0 {
                    return Ok(PluginLifecycleStep::Progress(empty));
                }
                if active.intent == ArchiveLoadIntent::Copy {
                    let history = active.decoded_history.as_mut().ok_or_else(|| missing("copy source history is absent"))?;
                    let target = stores.store.envelope();
                    let dialect = A::DIALECT;
                    let valid_source = history.composition.as_ref().is_some_and(|composition| {
                        composition.owner.is_none() && composition.dialect.as_ref().is_some_and(|(kind, standard, subset)| {
                            kind == dialect.artifact_kind && standard == dialect.standard.0 && subset == dialect.subset.0
                        })
                    });
                    if !valid_source || target.owner.is_some() || history.schema != A::DOCUMENT_SCHEMA {
                        return Err(missing("archive copy requires a root with the program's document schema and dialect").into());
                    }
                    let destination = target.id.as_str();
                    let root = ArchiveCopyRoot::new(&history.doc_id, destination, stores.store.generation_now()).ok_or_else(|| missing("archive copy requires distinct bounded document identities"))?;
                    let progress = RetainedCloneProgress {
                        copied_items: 1,
                        copied_bytes: std::mem::size_of::<ArchiveCopyRoot>() + destination.len(),
                        retained_capacity_bytes: destination.len(),
                        released_bytes: history.doc_id.capacity(),
                    };
                    if grant.maximum_copy_bytes < progress.copied_bytes || grant.maximum_capacity_bytes < progress.retained_capacity_bytes || grant.maximum_release_bytes < progress.released_bytes {
                        return Ok(PluginLifecycleStep::Progress(empty));
                    }
                    cx.consume_retained(progress)?;
                    cx.consume_fuel(1);
                    history.doc_id = destination.to_owned();
                    active.copy_root = Some(root);
                    active.phase = ActiveDocumentArchiveLoadPhase::HydrateParent;
                    return Ok(PluginLifecycleStep::Progress(progress));
                }
                active.head = verified_history_head::<A::Snapshot>(active.paged_parent.as_ref().and_then(|parent| parent.spr()), active.archive.as_ref().map(|archive| archive.parent_spr.as_slice()));
                active.phase = ActiveDocumentArchiveLoadPhase::HydrateParent;
                let step = RetainedCloneProgress { copied_items: 1, ..empty };
                cx.consume_retained(step)?;
                cx.consume_fuel(1);
                Ok(PluginLifecycleStep::Progress(step))
            }
            ActiveDocumentArchiveLoadPhase::MergeParent => Ok(PluginLifecycleStep::Progress(empty)),
            ActiveDocumentArchiveLoadPhase::HydrateParent => {
                if let Some(parent) = active.paged_parent.as_mut() {
                    if active.hydration.is_none() {
                        let command_backing = parent.is_command_backing();
                        if !parent.receiver_ready() {
                            let inline=if command_backing{Some(&active.archive.as_ref().ok_or_else(||missing("paged archive parent input owner is absent"))?.parent_pack)}else{None};
                            let progress = parent.advance(inline,cx)?;
                            if parent.advanced() { active.note_hydration_work(); }
                            return Ok(PluginLifecycleStep::Progress(progress));
                        }
                        let history = active.decoded_history.as_ref().ok_or_else(|| missing("paged archive parent history was not decoded"))?;
                        let current = stores.store.envelope();
                        if history.schema != A::DOCUMENT_SCHEMA || (!command_backing && !parent.folder_document_matches(&history.doc_id)) {
                            return Err(missing("paged folder archive history changed its document or schema").into());
                        }
                        if !store_owners_are_funded::<A>(grant)? { return Ok(PluginLifecycleStep::Progress(empty)); }
                        let (owners, built) = A::persisted_document_store_owners(grant).ok_or_else(|| missing("paged archive requires the app's exact Store owner catalog"))?.map_err(owners_admission_fault)?;
                        let mut initial = None;
                        let moved = if parent.has_receiver() {
                            let moved = parent.take_initial(&mut initial, grant)?;
                            if initial.is_none() { return Ok(PluginLifecycleStep::Progress(built)); }
                            moved
                        } else {
                            RetainedCloneProgress::default()
                        };
                        let pages = parent.pages.as_mut().ok_or_else(|| missing("verified Pack owner is absent"))?;
                        let pack: semio_os_kernel::os_vcs::io::binary::genesis::ArtifactGenesisPack = if command_backing && active.archive.as_ref().is_some_and(|archive|!archive.parent_pack.is_empty()) {
                            let archive = active.archive.as_mut().ok_or_else(|| missing("paged archive parent input owner is absent"))?;
                            std::mem::take(&mut archive.parent_pack).into()
                        } else {
                            std::mem::take(&mut pages.pack).into()
                        };
                        let history = active.decoded_history.take().expect("checked original paged archive History");
                        let expected = store::PersistedDocumentHydrationIdentity { id: history.doc_id.clone(), dialect: Some(A::DIALECT.into()) };
                        let owner = current.owner.clone();
                        let actor = stores.store.local_actor_id().clone();
                        let schema = A::DOCUMENT_SCHEMA.to_string();
                        let target = store::PersistedDocumentHydrationTarget::Envelope;
                        active.hydration = Some(store::RetainedPersistedDocumentHydration::from_verified_pack(
                            initial, pack, parent.digest(), history, expected, owner, schema, owners,
                            cx.operation(), cx.generation(), u64::MAX, target, actor,
                        ));
                        offer_history_head(active.hydration.as_mut(), &mut active.head);
                        return Ok(PluginLifecycleStep::Progress(built.checked_add(moved).map_err(plugin_retirement_fault)?));
                    }
                    if parent.has_receiver() {
                        let Some((closed, work)) = cx.with_original_effect(grant, |_, effect| parent.close_receiver(effect))? else {
                            return Ok(PluginLifecycleStep::Progress(empty));
                        };
                        cx.consume_work(work);
                        return match closed {
                            semio_framework_value::RetainedWorkPoll::Pending { .. } => Ok(PluginLifecycleStep::Progress(empty)),
                            semio_framework_value::RetainedWorkPoll::Complete(turn) => {
                                let progress = turn.result.map_err(|error| archive_retirement_failure(error, None, empty))?.progress();
                                cx.consume_retained(progress)?;
                                Ok(PluginLifecycleStep::Progress(progress))
                            }
                        };
                    }
                }
                if active.hydration.is_none() {
                    if !store_owners_are_funded::<A>(grant)? { return Ok(PluginLifecycleStep::Progress(empty)); }
                    let (owners, built) = A::persisted_document_store_owners(grant).ok_or_else(|| missing("document archive parent requires the app's exact document owner catalog"))?.map_err(owners_admission_fault)?;
                    let archive = active.archive.as_mut().ok_or_else(|| missing("recursive document archive parent input owner is absent"))?;
                    let pack = std::mem::take(&mut archive.parent_pack);
                    let history = active.decoded_history.take().ok_or_else(|| missing("recursive document archive decoded history owner is absent"))?;
                    let expected = ArtifactRef { artifact_id: history.doc_id.clone(), dialect: A::DIALECT.into() };
                    let owner = stores.store.envelope().owner.clone();
                    active.hydration = Some(store::RetainedPersistedDocumentHydration::from_pack(
                        pack,
                        history,
                        {let declared=expected;store::PersistedDocumentHydrationIdentity{id:declared.artifact_id,dialect:Some(declared.dialect)}},
                        owner,
                        A::DOCUMENT_SCHEMA.to_string(),
                        owners,
                        cx.operation(),
                        cx.generation(),
                        u64::MAX,
                        store::PersistedDocumentHydrationTarget::Envelope,
                        stores.store.local_actor_id().clone(),
                    ));
                    offer_history_head(active.hydration.as_mut(), &mut active.head);
                    return Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: built.copied_items.max(1), ..built }));
                }
                let before=cx.retained_progress();
                let started=cx.now_us();
                let slice=semio_framework_trace::scaled_step_budget_us(HYDRATION_BATCH_SLICE_US,cx.deadline_us().saturating_sub(started.unwrap_or_default()));
                let (envelope, spent, item) = loop {
                    let owner=active.hydration.as_mut().ok_or_else(||semio_framework_value::ValueError::invariant("recursive document parent hydration is not retained"))?;
                    owner.operation=cx.operation();
                    owner.generation=cx.generation();
                    let phase=owner.phase;
                    let work_before=cx.original_work_units_spent();
                    let mark=owner.progress_mark();
                    let unit_before=cx.retained_progress();
                    let left=semio_plugin_reactor_app::remaining_plugin_turn_grant(grant,semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,unit_before)?);
                    let step=owner.step(cx,left);
                    let spent=semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,cx.retained_progress())?;
                    let item=RetainedCloneProgress{copied_items:spent.copied_items.max(1),..spent};
                    match step {
                        store::PersistedDocumentHydrationStep::Pending(progress) => {
                            active.fold = (progress.completed, active.fold.1.max(progress.total));
                            if semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(unit_before,cx.retained_progress())? == empty && work_before == cx.original_work_units_spent() && phase == owner.phase {
                                return Ok(PluginLifecycleStep::Progress(if spent == empty { empty } else { item }));
                            }
                            let carried=semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(unit_before,cx.retained_progress())?;
                            let moved=owner.progress_mark()!=mark||carried.copied_bytes!=0||carried.retained_capacity_bytes!=0||carried.released_bytes!=0;
                            let awaits_new_turn=owner.awaits_new_turn();
                            if cx.now_us().is_some_and(|now|active.idle.observe(owner.progress_mark(),now)) {
                                return Err(document_load_fault(DOCUMENT_LOAD_FAILED_CODE, format!("document archive parent hydration stood still for 30 s in {:?} while its turns spent fuel: {}", owner.phase, owner.diagnostic())).with_retained_progress(spent).into());
                            }
                            if moved { active.note_hydration_work(); }
                            if awaits_new_turn {
                                return Ok(PluginLifecycleStep::Progress(if spent == empty { empty } else { item }));
                            }
                            if hydration_batch_open(cx.should_yield()||cx.is_cancelled(),semio_plugin_reactor_app::remaining_plugin_turn_grant(grant,spent).maximum_items,started.zip(cx.now_us()).map(|(start,now)|now.saturating_sub(start)),slice) {
                                continue;
                            }
                            return Ok(PluginLifecycleStep::Progress(item));
                        }
                        store::PersistedDocumentHydrationStep::Rejected(diagnostic) => {
                            let cause=owner.original_failure.as_ref().or(owner.original_context_failure.as_ref());
                            let message=match cause{
                                Some(failure)=>format!("document archive parent Pack and SPR hydration was rejected at {phase:?}: {diagnostic:?}: {}",failure.primary.message()),
                                None=>format!("document archive parent Pack and SPR hydration was rejected at {phase:?}: {diagnostic:?}"),
                            };
                            return Err(document_load_fault(DOCUMENT_LOAD_HISTORY_INVALID_CODE,message).with_retained_progress(spent).into());
                        }
                        store::PersistedDocumentHydrationStep::Ready(store::PersistedDocumentHydrationOutput::Envelope(envelope)) => break (envelope, spent, item),
                        store::PersistedDocumentHydrationStep::Ready(store::PersistedDocumentHydrationOutput::Store(_)) => {
                            return Err((missing("document archive parent hydration returned a store outside its requested envelope boundary")).into());
                        }
                    }
                };
                let hydration = active.hydration.take().ok_or_else(|| plugin_sdk_fault("ready recursive document parent hydration owner changed before handoff"))?;
                if !store::ErasedSnapshotRetirement::terminal_is_empty(&hydration) {
                    active.hydration = Some(hydration);
                    let (retained, retired) = retire_document_archive_envelope::<A>(envelope, grant)?;
                    active.retained = Some(retained);
                    return Err((plugin_sdk_fault("ready recursive document parent hydration retained nonterminal ownership").with_retained_progress(spent.checked_add(retired).map_err(plugin_retirement_fault)?)).into());
                }
                drop(hydration);
                match self.begin_persisted_document_store_replacement(stores, child_composition, envelope, active.head.take(), cx) {
                    Ok(handle) => {
                        active.replacement = Some(handle);
                        let hydration_total = std::mem::take(&mut active.fold).1;
                        active.completed = active.completed.saturating_add(hydration_total).saturating_add(1);
                        active.total = active.total.saturating_add(hydration_total).saturating_add(STORE_REPLACEMENT_STAGES).saturating_add(2 * active.archive.as_ref().map_or(0, |archive| archive.members.len() as u64));
                        active.phase = ActiveDocumentArchiveLoadPhase::AwaitingMembers;
                        Ok(PluginLifecycleStep::Progress(item))
                    }
                    Err((fault, envelope)) => {
                        let (retained, retired) = retire_document_archive_envelope::<A>(envelope, grant)?;
                        active.retained = Some(retained);
                        Err((fault.with_retained_progress(spent.checked_add(retired).map_err(plugin_retirement_fault)?)).into())
                    }
                }
            }
            ActiveDocumentArchiveLoadPhase::AwaitingMembers => {
                let handle = active.replacement.ok_or_else(|| missing("recursive document archive replacement handle is absent"))?;
                if let Some(authority) = active.mounted_archive {
                    let replacement = self.store_replacement_jobs.get_mut(handle.operation.0).ok_or_else(|| missing("mounted archive replacement disappeared before arming"))?;
                    if replacement.operation != handle.operation || replacement.generation != handle.generation { return Err(missing("mounted archive replacement changed before arming").into()); }
                    if replacement.mounted_archive.is_none() {
                        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of_val(&active.mounted_archive), ..Default::default() };
                        if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(PluginLifecycleStep::Progress(empty)); }
                        cx.consume_retained(progress)?;
                        cx.consume_fuel(1);
                        replacement.mounted_archive = Some(authority);
                        return Ok(PluginLifecycleStep::Progress(progress));
                    }
                    if replacement.mounted_archive != Some(authority) { return Err(missing("mounted archive replacement authority changed").into()); }
                }
                let replacement = self.store_replacement_jobs.get(handle.operation.0);
                if let Some(replacement) = replacement {
                    active.fold = replacement.fold_progress;
                    active.stage = active.stage.max(replacement.state.stage());
                    active.members_done = active.members_done.max(replacement.member_progress());
                    active.note_replacement_decoded(replacement.decoded);
                    active.note_replacement_work(replacement.member_work);
                    if replacement.refusal.is_some() {
                        active.phase = ActiveDocumentArchiveLoadPhase::AwaitReplacement;
                        return Ok(PluginLifecycleStep::Progress(item));
                    }
                }
                match replacement.map(|replacement| replacement.state) {
                    Some(ActiveArtifactStoreReplacementState::AwaitingMembers) => {
                        if !active.genesis_complete {
                            self.complete_document_archive_genesis(active, handle)?;
                            active.genesis_complete = true;
                        }
                        let expected = active.archive.as_ref().ok_or_else(|| missing("recursive document archive member roster owner is absent"))?.members.len();
                        if self.try_begin_owned_document_members(handle, expected, u64::MAX)? {
                            active.phase = ActiveDocumentArchiveLoadPhase::BeginMember;
                            Ok(PluginLifecycleStep::Progress(item))
                        } else {
                            Ok(PluginLifecycleStep::Progress(empty))
                        }
                    }
                    Some(ActiveArtifactStoreReplacementState::Complete) | None => Err((missing("document archive parent initialization failed before retained member admission")).into()),
                    Some(ActiveArtifactStoreReplacementState::Initializing) => Ok(PluginLifecycleStep::Progress(empty)),
                    Some(_) => {
                        if active.archive.as_ref().map_or(0, |archive| archive.members.len()) != 0 {
                            return Err((missing("document archive replacement sealed its member roster before the archived members were admitted")).into());
                        }
                        active.genesis_complete = true;
                        active.phase = ActiveDocumentArchiveLoadPhase::AwaitReplacement;
                        Ok(PluginLifecycleStep::Progress(item))
                    }
                }
            }
            ActiveDocumentArchiveLoadPhase::BeginMember => {
                let archive = active.archive.as_mut().ok_or_else(|| missing("recursive document archive member roster owner is absent"))?;
                let Some(entry) = archive.members.pop() else {
                    active.phase = ActiveDocumentArchiveLoadPhase::SealMembers;
                    return Ok(PluginLifecycleStep::Progress(item));
                };
                match PendingDocumentArchiveMember::new(entry) {
                    Ok(member) => {
                        active.member = Some(member);
                        active.phase = ActiveDocumentArchiveLoadPhase::FillMember;
                    }
                    Err((fault, entry)) => {
                        archive.members.push(entry);
                        return Err((fault).into());
                    }
                }
                Ok(PluginLifecycleStep::Progress(item))
            }
            ActiveDocumentArchiveLoadPhase::FillMember => {
                let member = active.member.as_mut().ok_or_else(|| missing("recursive document archive active member owner is absent"))?;
                let before = member.copied;
                let filled = member.fill_one_page(grant.maximum_copy_bytes.min(grant.maximum_capacity_bytes))?;
                let bytes = member.copied - before;
                if filled {
                    active.phase = ActiveDocumentArchiveLoadPhase::RetireMemberSource;
                }
                Ok(PluginLifecycleStep::Progress(if filled || bytes != 0 { RetainedCloneProgress { copied_bytes: bytes, retained_capacity_bytes: bytes, ..item } } else { empty }))
            }
            ActiveDocumentArchiveLoadPhase::RetireMemberSource => {
                let member = active.member.as_mut().ok_or_else(|| missing("recursive document archive active member owner is absent"))?;
                match member.retire_source_step(grant) {
                    RetainedCloneStep::Complete(_) => {
                        active.phase = ActiveDocumentArchiveLoadPhase::AdmitMember;
                        Ok(PluginLifecycleStep::Progress(item))
                    }
                    RetainedCloneStep::Progress(progress) => Ok(PluginLifecycleStep::Progress(progress)),
                }
            }
            ActiveDocumentArchiveLoadPhase::AdmitMember => {
                let handle = active.replacement.ok_or_else(|| missing("recursive document archive replacement handle is absent"))?;
                let member = active.member.as_mut().ok_or_else(|| missing("recursive document archive active member owner is absent"))?;
                let parent = &member.entry.as_ref().ok_or_else(|| missing("recursive archive member entry is absent"))?.owner.parent;
                let copy_parent = active.copy_root.as_ref().and_then(|root| root.destination_for(&parent.artifact_id));
                if let Some(destination) = copy_parent {
                    let dialect = A::DIALECT;
                    if parent.artifact_kind != dialect.artifact_kind || parent.standard != dialect.standard.0 || parent.subset != dialect.subset.0 {
                        return Err(missing("owned archive member names a different source root dialect").into());
                    }
                    let bytes = 2 * destination.len();
                    if cx.should_yield() || grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_capacity_bytes < bytes {
                        return Ok(PluginLifecycleStep::Progress(empty));
                    }
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: bytes, ..empty })?;
                    cx.consume_fuel(1);
                }
                let ingress = match if active.intent == ArchiveLoadIntent::Inspect { member.take_inspection_ingress(handle, stores.store.local_actor_id().clone()) } else { member.take_ingress(handle, stores.store.local_actor_id().clone(), copy_parent) } {
                    Ok(ingress) => ingress,
                    Err((fault, ingress)) => {
                        if !ingress.terminal_is_empty() {
                            active.rejected_ingress = Some(ingress);
                        }
                        return Err((fault).into());
                    }
                };
                if let Err((fault, ingress)) = self.admit_owned_document_member(handle, ingress) {
                    active.rejected_ingress = Some(ingress);
                    return Err((fault).into());
                }
                let member = active.member.take().ok_or_else(|| missing("recursive document archive transferred member owner changed before exact removal"))?;
                if !member.terminal_is_empty() {
                    active.member = Some(member);
                    return Err((missing("recursive document archive admitted member retained a local owner")).into());
                }
                drop(member);
                active.completed = active.completed.saturating_add(1);
                active.phase = ActiveDocumentArchiveLoadPhase::BeginMember;
                Ok(PluginLifecycleStep::Progress(item))
            }
            ActiveDocumentArchiveLoadPhase::SealMembers => {
                let handle = active.replacement.ok_or_else(|| missing("recursive document archive replacement handle is absent"))?;
                self.seal_owned_document_members(handle)?;
                active.phase = ActiveDocumentArchiveLoadPhase::AwaitReplacement;
                Ok(PluginLifecycleStep::Progress(item))
            }
            ActiveDocumentArchiveLoadPhase::AwaitReplacement => {
                let handle = active.replacement.ok_or_else(|| missing("recursive document archive replacement handle is absent"))?;
                if let Some(replacement) = self.store_replacement_jobs.get(handle.operation.0) {
                    active.stage = active.stage.max(replacement.state.stage());
                    active.members_done = active.members_done.max(replacement.member_progress());
                    active.note_replacement_decoded(replacement.decoded);
                    active.note_replacement_work(replacement.member_work);
                }
                let target = match self.poll_artifact_store_replacement(handle) {
                    ArtifactEnvelopeDecodeOperationPoll::Pending | ArtifactEnvelopeDecodeOperationPoll::Progress => {
                        
                        let refused = self.store_replacement_jobs.get(handle.operation.0).and_then(|replacement| replacement.refusal).and_then(ArtifactStoreReplacementRefusal::load_fault);
                        if let Some(fault) = refused { active.request_fault(&fault); }
                        return Ok(PluginLifecycleStep::Progress(empty));
                    }
                    ArtifactEnvelopeDecodeOperationPoll::Ready => ActiveDocumentArchiveLoadState::Ready,
                    ArtifactEnvelopeDecodeOperationPoll::Cancelled => ActiveDocumentArchiveLoadState::Cancelled,
                    ArtifactEnvelopeDecodeOperationPoll::Fault => ActiveDocumentArchiveLoadState::Fault,
                };
                let frontier = if target == ActiveDocumentArchiveLoadState::Ready {
                    let copy_bytes = size_of::<Option<(u64, [u8; 32])>>() + if active.mounted_archive.is_some(){size_of::<Option<u64>>()}else{0} + if active.intent==ArchiveLoadIntent::Inspect {size_of::<Option<crate::envelope_jobs::StrictArchiveWitness>>()}else{0};
                    let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
                    if !cx.retained_work_can_enter(demand) { return Ok(PluginLifecycleStep::Progress(empty)); }
                    Some(self.artifact_store_replacement_frontier(handle).ok_or_else(|| missing("ready archive replacement lost its committed frontier"))?)
                } else { None };
                let incarnation=if target==ActiveDocumentArchiveLoadState::Ready {active.mounted_archive.and_then(|authority|self.artifact_store_archive_replacement_incarnation(handle,authority))}else{None};
                let missing_incarnation=target==ActiveDocumentArchiveLoadState::Ready&&active.mounted_archive.is_some()&&incarnation.is_none();
                let target=if missing_incarnation{ActiveDocumentArchiveLoadState::Fault}else{target};
                let refusal = if missing_incarnation{Some(missing("mounted archive replacement lost its incarnation receipt"))}else{self.artifact_store_replacement_refusal(handle)};
                if !self.acknowledge_artifact_store_replacement(handle)? {
                    return Ok(PluginLifecycleStep::Progress(empty));
                }
                let mut progress = item;
                if let Some(frontier) = frontier {
                    active.committed_frontier = Some(frontier);
                    active.committed_incarnation=incarnation;
                    progress.copied_bytes = size_of::<Option<(u64, [u8; 32])>>() + if active.mounted_archive.is_some(){size_of::<Option<u64>>()}else{0} + if active.intent==ArchiveLoadIntent::Inspect {size_of::<Option<crate::envelope_jobs::StrictArchiveWitness>>()}else{0};
                    if crate::envelope_jobs::StrictArchiveWitness::may_issue(active.intent==ArchiveLoadIntent::Inspect,target==ActiveDocumentArchiveLoadState::Ready,active.inspection_epoch,self.inspection_epoch,frontier,(stores.store.generation_now(),stores.store.content_revision_now())) {self.strict_archive_witness=Some(crate::envelope_jobs::StrictArchiveWitness{operation:active.operation,epoch:active.inspection_epoch,incarnation:child_composition.document_incarnation,generation:frontier.0,revision:frontier.1,children:child_composition.child_content_generation});}
                    cx.consume_retained(progress)?;
                }
                active.replacement = None;
                if target == ActiveDocumentArchiveLoadState::Fault {
                    active.fault = semio_framework_diagnostic::encode_fault_bytes(&refusal.unwrap_or_else(|| missing("document archive replacement failed closure, authority, or retained publication validation before it recorded a leg")));
                }
                active.request_terminal(target);
                Ok(PluginLifecycleStep::Progress(progress))
            }
            ActiveDocumentArchiveLoadPhase::Terminal => Ok(PluginLifecycleStep::Complete(empty)),
        }
    }
}

#[cfg(test)]
mod archive_retirement_cause_tests {
 use super::*;
 use semio_framework_value::{OriginalRetirementFailure,ValueRefusalKind};
 use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
 use semio_plugin_ownership::bounded_ownership::PluginLifecyclePrimary;
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256}}
 #[test]fn original_archive_failures_preserve_every_cause_and_retire_through_the_caller(){
  let child=ValueError::new(ValueRefusalKind::InvalidValue,"archive child owns its prose");let child_ptr=child.message.as_ptr();let work=ValueError::new(ValueRefusalKind::WorkLimit,"archive work owns its prose");let work_ptr=work.message.as_ptr();let mut outer:semio_framework_job::OriginalTurnFailure=ValueError::literal(ValueRefusalKind::InvariantViolated,"outer quote").into();outer.receipt_refusal=Some(ValueError::literal(ValueRefusalKind::OwnershipLimit,"receipt"));outer.context_refusal=Some(ValueError::literal(ValueRefusalKind::DepthLimit,"context"));outer.work_refusal=Some(ValueError::literal(ValueRefusalKind::WorkLimit,"outer work"));outer.effects=RetainedCloneProgress{copied_items:1,copied_bytes:5,..Default::default()};
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(1771),Generation(1),grant(),||Some(1),u64::MAX,100_000);let mut failure=None;let mut probe=None;
  caller.turn(grant(),|cx|cx.with_original_work_loan(4096,cx.deadline_us(),|cx|{let (bytes,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||Vec::<u8>::with_capacity(73));assert_eq!(heap.requested_bytes,73);let progress=RetainedCloneProgress{copied_items:1,retained_capacity_bytes:heap.requested_bytes,..Default::default()};cx.consume_retained(progress)?;cx.consume_fuel(1);let (out,fold)=semio_framework_trace::observe_heap_allocations_on_this_thread(||archive_retirement_failure(OriginalRetirementFailure::from_primary_and_work(child,work),Some(outer),progress));assert_eq!((fold.requested_bytes,fold.released_bytes),(0,0));failure=Some(out);probe=Some(bytes);Ok(())})).unwrap();
  let owned=failure.as_ref().unwrap();assert_eq!(owned.effects.retained_capacity_bytes,73);match &owned.primary{PluginLifecyclePrimary::RetirementReceiving(value)=>{assert_eq!(value.retirement.primary().unwrap().message.as_ptr(),child_ptr);assert_eq!(value.retirement.work_refusal().unwrap().message.as_ptr(),work_ptr);assert_eq!(value.receiving_primary.message,"outer quote");assert!(value.receiving_receipt_refusal.is_some());assert!(value.receiving_context_refusal.is_some());assert!(value.receiving_work_refusal.is_some());assert_eq!(value.receiving_effects.copied_bytes,5);},_=>panic!("original combined owner required")};
  let mut owner=None;caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{let ((turn,heap),_)=cx.with_original_effect(grant(),|_,effect|semio_framework_trace::observe_heap_allocations_on_this_thread(||semio_framework_value::retirement::admit_owned_retirement(&mut failure,effect)))?.expect("funded fixture turn");let (value,progress)=turn.result.unwrap().expect("admitted retirement owner");assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));cx.consume_retained(progress)?;cx.consume_fuel(u64::try_from(turn.work).unwrap());owner=Some(value);Ok(())})).unwrap();
  for _ in 0..100_000{if owner.is_none(){break}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{let ((poll,heap),_)=cx.with_original_effect(grant(),|_,effect|semio_framework_trace::observe_heap_allocations_on_this_thread(||store::os_store::snapshot_read::artifact_retirement_box_close_step(&mut owner,grant().maximum_copy_bytes,effect)))?.expect("funded fixture turn");let turn=match poll{semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn,semio_framework_value::RetainedWorkPoll::Pending{..}=>panic!("fixture retirement turn stayed pending")};let progress=turn.result.as_ref().map(|step|step.progress()).unwrap_or_else(|error|error.retained_progress());assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));cx.consume_retained(progress)?;cx.consume_fuel(u64::try_from(turn.work).unwrap());turn.result?;Ok(())})).unwrap();}assert!(owner.is_none());
  caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{let (_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(probe.take().unwrap()));assert_eq!(heap.released_bytes,73);cx.consume_retained(RetainedCloneProgress{copied_items:1,released_bytes:heap.released_bytes,..Default::default()})?;cx.consume_fuel(1);Ok(())})).unwrap();caller.retire(grant());
  let work_only=archive_retirement_failure(OriginalRetirementFailure::from_work_refusal(ValueError::literal(ValueRefusalKind::WorkLimit,"work only")),None,Default::default());assert!(matches!(work_only.primary,PluginLifecyclePrimary::Retirement(_)));
 }
}

#[cfg(test)]
mod hydration_batch_tests {
    #[test]
    fn a_ladder_call_batches_steps_as_the_shared_cases_say() {
        let cases: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/hydration-batch.json")).expect("corpus");
        for case in cases.as_array().expect("cases") {
            let open = super::hydration_batch_open(case["stop"].as_bool().expect("stop"), case["items"].as_u64().expect("items") as usize, case["elapsed"].as_u64(), case["slice"].as_u64().expect("slice"));
            assert_eq!(open, case["open"].as_bool().expect("open"), "{}", case["id"]);
        }
    }
}
