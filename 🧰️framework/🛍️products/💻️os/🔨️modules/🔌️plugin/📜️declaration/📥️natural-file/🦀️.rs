//! 📥️ The framework-owned bounded natural-file importer every editor declaring a natural file codec inherits.
use semio_plugin_decl_app::tool_contract::ArtifactToolCompletion;
use semio_plugin_decl_app::tool_contract::ArtifactToolCompletionRejection;
use semio_plugin_decl_app::tool_contract::ArtifactReservedToolInput;
use semio_plugin_decl_app::tool_contract::ArtifactReservedToolJobRequest;
use semio_framework_value::DslValue;
use semio_framework::Fault;
use semio_framework::FaultCode;
use semio_framework::FaultOrigin;
use semio_framework::Media;
use semio_framework::MediaError;
use semio_framework::MediaPayload;
use semio_framework::Severity;
use semio_framework_value::RetirementDemand;
use semio_framework_value::ValueError;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_framework_value::retained_clone::RetainedCloneProgress;
use semio_framework_value::retained_clone::RetainedCloneStep;
use semio_plugin_decl_app::NaturalFileDecodeCursor;
use semio_plugin_decl_app::NaturalFileDecodeOwner;
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_plugin_decl_media::original_media::natural_source::{NaturalFileNoticeSlot, NaturalFilePagedSource};
use semio_plugin_decl_app::{NaturalFileDecodeFailure, NaturalFileDecodeProgress, NaturalFileNotice};
use semio_plugin_decl_app::NaturalFileDecodeStep;
use semio_plugin_decl_app::document_reference_load_emit;
use semio_plugin_decl_app::natural_file_input_bytes;
use semio_plugin_decl_app::natural_file_retirement::{admit, close_decoder, decoded, decoder_demands, invariant, settled};
use semio_plugin_decl_app::app_emission::EphemeralEmit;
use semio_plugin_decl_app::tool_contract::ArtifactReservedJob;
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use semio_plugin_decl_emission::ArtifactMutationOutcome;
use semio_plugin_decl_emission::Emit;
use semio_framework::kernel::UiDirtyScope;
use crate::ArtifactEditor;
use crate::EditorApp;
use semio_framework_value::{ErasedSnapshotRetirement,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome};
use semio_framework_value::retirement::record_retirement_work;
use semio_framework_value::close_factory_ticket;
use semio_os_kernel::os_store::serialization::{ArtifactStoreSnapshot, OriginalSnapshotPackExport};
use semio_os_kernel::os_vcs::io::binary::genesis::AdmittedArtifactGenesis;
use std::mem::size_of;

fn natural_failure_detail<'a>(error: &'a MediaError, notice: &NaturalFileNotice) -> std::borrow::Cow<'a, str> {
    match error {
        MediaError::Payload(_, detail) if detail.starts_with("file-import.") && notice.code == *detail => std::borrow::Cow::Borrowed(detail),
        _ => std::borrow::Cow::Owned(error.to_string()),
    }
}

#[cfg(test)]
mod natural_failure_tests {
    use super::*;

    #[test]
    fn preserves_only_the_matching_reserved_notice() {
        let tagged = MediaError::Payload("artifact:native".into(), "file-import.ifc4x3.invalid-utf8".into());
        let notice = NaturalFileNotice::refusal(&tagged);
        assert_eq!(natural_failure_detail(&tagged, &notice), "file-import.ifc4x3.invalid-utf8");
        let ordinary = MediaError::Payload("artifact:native".into(), "not valid".into());
        assert_eq!(natural_failure_detail(&ordinary, &NaturalFileNotice::refusal(&ordinary)), ordinary.to_string());
        let other = NaturalFileNotice::new("file-import.other", Severity::Error);
        assert_eq!(natural_failure_detail(&tagged, &other), tagged.to_string());
    }
}
/// 🧩️ What a decoder of this job ends in: the document of an opened file, or the mutations of a file action.
enum Decoded<S, M> {
    Snapshot(S),
    Mutations(Vec<M>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NaturalFileImportStage {
    Account,
    Decode,
    Encode,
    Publish,
    AdoptGenesis,
}

/// 📂️ Reserved natural-file import owner. It accounts every source byte before the temporary
/// synchronous small-input codec bridge, refuses that bridge when the input cannot fit one scheduler
/// grant, checkpoints before publication, and retains every input/output owner until close. Source-byte
/// admission is not a parser work or expansion bound; scalable formats supply a controlled decoder.
pub(crate) struct NaturalFileImportJob<E: ArtifactEditor> {
    pub port: String,
    media: Option<Media>,
    decoder: Option<NaturalFileDecodeOwner<E::Snapshot>>,
    action: bool,
    action_args: Option<Vec<u8>>,
    action_decoder: Option<NaturalFileDecodeOwner<Vec<E::Mutation>>>,
    completion: Option<ArtifactToolCompletion<EditorApp<E>>>,
    emit: Option<(ArtifactMutationOutcome<E::Mutation, E::ConfigMutation, E::DraftMutation>, EphemeralEmit<EditorApp<E>>)>,
    pending_completion_rejection: Option<ArtifactToolCompletionRejection<EditorApp<E>>>,
    retirement: Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>,
    pending_snapshot: Option<E::Snapshot>,
    pack_export: Option<Box<OriginalSnapshotPackExport>>,
    pending_genesis: Option<AdmittedArtifactGenesis<E::Snapshot>>,
    publication_work: u64,
    pending_bytes: Option<Vec<u8>>,
    pending_paged: Option<NaturalFilePagedSource>,
    pending_media_value: Option<(String, DslValue)>,
    pending_media_text: Option<(String, String)>,
    pending_port: Option<String>,
    pub contract: semio_framework::ToolExecutionContract,
    byte_cursor: usize,
    byte_length: usize,
    decode_progress: NaturalFileDecodeProgress,
    stage: NaturalFileImportStage,
    completed: bool,
    state: [u8; 17],
    fault: semio_plugin_decl_app::tool_contract::BoundedFaultText,
    notice: Option<NaturalFileNoticeSlot>,
    pending: Option<semio_plugin_decl_app::tool_contract::ReservedOutcomeKind>,
    outcomes: semio_plugin_decl_app::tool_contract::ReservedJobOutcomes,
    pub closing: bool,
}

impl<E: ArtifactEditor> NaturalFileImportJob<E> {
    pub fn new(request: ArtifactReservedToolJobRequest<EditorApp<E>>) -> Result<Self, Fault> {
        let ArtifactReservedToolJobRequest { retained: _, contract, input, completion, .. } = request;
        let contract = semio_plugin_decl_app::tool_contract::natural_decode_contract(contract);
        let Some(ArtifactReservedToolInput::Media { port, mut media }) = input else { unreachable!("natural-file import builder admits only media") };
        let codec = E::natural_file_codec().ok_or_else(|| plugin_sdk_fault("natural-file import lost its codec declaration"))?;
        let byte_length = natural_file_input_bytes(&port, codec, &media).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("media.natural-import"), error.to_string()))?.len();
        if byte_length > contract.max_raw_wire_bytes {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("media.natural-import-raw-limit"), format!("natural-file input contains {byte_length} bytes; maximum is {}", contract.max_raw_wire_bytes)));
        }
        let bytes = match &mut media.payload {
            MediaPayload::Intrinsic { value: DslValue::Bytes(bytes), .. } => std::mem::take(bytes),
            _ => unreachable!("natural-file input bytes were validated above"),
        };
        let decoder = E::build_natural_file_decode_owner(bytes, contract).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("media.natural-import"), error.to_string()))?;
        let stage = if matches!(decoder, NaturalFileDecodeOwner::Controlled(_)) { NaturalFileImportStage::Decode } else { NaturalFileImportStage::Account };
        Ok(Self {
            port,
            media: Some(media),
            decoder: Some(decoder),
            action: false,
            action_args: None,
            action_decoder: None,
            completion: Some(completion),
            emit: None,
            pending_completion_rejection: None,
            retirement: None,
            pending_bytes: None,
            pending_paged: None,
            pending_media_value: None,
            pending_snapshot: None,
            pack_export: None,
            pending_genesis: None,
            publication_work: 0,
            pending_media_text: None,
            pending_port: None,
            contract,
            byte_cursor: 0,
            byte_length,
            decode_progress: NaturalFileDecodeProgress::default(),
            stage,
            completed: false,
            state: [0; 17],
            fault: semio_plugin_decl_app::tool_contract::BoundedFaultText::new(),
            notice: None,
            pending: None,
            outcomes: semio_plugin_decl_app::tool_contract::ReservedJobOutcomes::new(),
            closing: false,
        })
    }

    fn fail(&mut self, detail: &str) {
        self.refuse(detail, NaturalFileNotice::of(detail));
    }

    fn refuse(&mut self, detail: &str, mut notice: NaturalFileNotice) {
        notice.severity = notice.severity.max(Severity::Error);
        self.state_notice(&notice);
        self.fault.set(detail);
        self.pending = Some(semio_plugin_decl_app::tool_contract::ReservedOutcomeKind::Fault);
    }

    fn state_notice(&self, notice: &NaturalFileNotice) {
        if let Some(slot) = self.notice.as_ref() {
            notice.state(slot);
        }
    }

    fn take_decoder_notice(&mut self) -> Option<NaturalFileNotice> {
        match (self.action_decoder.as_mut(), self.decoder.as_mut()) {
            (Some(NaturalFileDecodeOwner::Controlled(cursor)), _) => cursor.take_notice(),
            (None, Some(NaturalFileDecodeOwner::Controlled(cursor))) => cursor.take_notice(),
            _ => None,
        }
    }

    fn checkpoint(&mut self) {
        self.state[0] = self.stage as u8;
        self.state[1..9].copy_from_slice(&(self.byte_cursor as u64).to_le_bytes());
        self.state[9..17].copy_from_slice(&(self.byte_length as u64).to_le_bytes());
        let decode_work = if self.action || matches!(self.decoder, Some(NaturalFileDecodeOwner::Controlled(_))) {
            self.decode_progress.completed_work_units
        } else {
            self.byte_cursor as u64
        };
        let applied_progress = decode_work.saturating_add(self.publication_work);
        self.pending = Some(semio_plugin_decl_app::tool_contract::ReservedOutcomeKind::Checkpoint { applied_progress });
    }


    fn note_publication_work(
        &mut self, previous_stage: NaturalFileImportStage, fuel_before: u64, cx: &semio_framework_job::StepContext<'_>,
    ) {
        let previous_work = self.publication_work;
        let spent = fuel_before.saturating_sub(cx.fuel_remaining());
        self.publication_work = previous_work.saturating_add(spent);
        if publication_checkpoint_due(previous_work, self.publication_work,
            self.contract.max_work_units_per_step.saturating_mul(PUBLICATION_STEPS_PER_CHECKPOINT), previous_stage != self.stage) {
            self.checkpoint();
        }
    }

    fn advance_pack_export(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let snapshot = self.pending_snapshot.as_ref().ok_or_else(|| invariant("natural-file Pack export lost its snapshot"))?;
        let source = || snapshot.native_pack_source().ok_or_else(|| invariant("natural-file Pack source changed"));
        let epoch = cx.generation().0;
        if self.pack_export.is_none() {
            OriginalSnapshotPackExport::admit(source()?, epoch, self.contract.max_output_bytes, cx, &mut self.pack_export)?;
            return Ok(false);
        }
        let export = self.pack_export.as_mut().expect("native Pack exporter was admitted");
        if export.ready() { return Ok(true); }
        let deadline = cx.now_us().map_or(cx.deadline_us(), |now| {
            cx.deadline_us().min(now.saturating_add(u64::from(self.contract.max_step_micros) / 2))
        });
        let fuel = cx.fuel_remaining();
        cx.with_original_work_loan(fuel, deadline, |turn| {
            for _ in 0..PACK_EXPORT_ACTIONS_PER_STEP {
                let before = turn.retained_progress();
                if export.advance(source()?, epoch, turn)? || turn.should_yield() || turn.retained_progress() == before { break; }
            }
            Ok(false)
        })
    }

    fn adopt_genesis(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let export = self.pack_export.as_mut().ok_or_else(|| invariant("natural-file genesis lost its original exporter"))?;
        export.take_genesis(&mut self.pending_snapshot, cx.generation().0, &mut self.pending_genesis, cx)
    }

    fn close_pack_export(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::InteractiveJobCloseStep as Step;

        let export = self.pack_export.as_mut().expect("native Pack exporter remains owned");
        if !export.terminal_is_empty() {
            let before = cx.retained_progress();
            export.close(cx)?;
            let progress = semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before, cx.retained_progress())?;
            return Ok(Step::Pending { progress });
        }
        let demand = OriginalSnapshotPackExport::boxed_release_demands();
        let step = semio_framework_job::close_original_retained_step(cx, demand, |_| {
            self.pack_export = None;
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() };
            RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(progress)), work: 1 }
        })?;
        Ok(match step { Step::Complete { progress } => Step::Pending { progress }, step => step })
    }

    fn decode_synchronous(&self) -> Result<E::Snapshot, MediaError> {
        let Some(NaturalFileDecodeOwner::Synchronous(bytes)) = self.decoder.as_ref() else {
            return Err(MediaError::Payload(self.port.clone(), "natural-file synchronous decoder lost its byte owner".into()));
        };
        E::decode_natural_file(bytes)
    }

    fn admit_controlled_progress(&mut self, progress: NaturalFileDecodeProgress, complete: bool, context: &semio_framework_job::StepContext<'_>) -> Result<(), Fault> {
        let previous = self.decode_progress;
        if progress.consumed_input_bytes < previous.consumed_input_bytes
            || progress.decoded_items < previous.decoded_items
            || progress.owned_output_bytes < previous.owned_output_bytes
            || progress.completed_work_units < previous.completed_work_units
        {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("media.natural-import-progress"), "natural-file decoder progress moved backwards"));
        }
        if progress.consumed_input_bytes > self.byte_length {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("media.natural-import-input-limit"), "natural-file decoder exceeded its admitted input owner"));
        }
        if progress.decoded_items > self.contract.max_decoded_items {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("media.natural-import-decoded-limit"), format!("natural-file decoder produced {} items; maximum is {}", progress.decoded_items, self.contract.max_decoded_items)));
        }
        if progress.owned_output_bytes > self.contract.max_output_bytes {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("media.natural-import-owned-limit"), format!("natural-file decoder retained {} output bytes; maximum is {}", progress.owned_output_bytes, self.contract.max_output_bytes)));
        }
        if complete && progress.consumed_input_bytes != self.byte_length {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("media.natural-import-incomplete"), "natural-file decoder completed before consuming its admitted input"));
        }
        if !complete && progress == previous && !context.should_yield() && !context.is_cancelled() {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("media.natural-import-stalled"), "natural-file decoder returned successful zero progress with an available grant"));
        }
        self.decode_progress = progress;
        self.byte_cursor = progress.consumed_input_bytes;
        Ok(())
    }
}

impl<E: ArtifactEditor> semio_framework_job::InteractiveJob for NaturalFileImportJob<E> {
    fn step<'a>(&'a mut self, cx: &mut semio_framework_job::StepContext<'_>, _: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framework_job::InteractiveJobStep<'a> {
        semio_framework_job::InteractiveJobStep::from_callback(self.step_original(cx))
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a semio_framework_job::JobOutcomeDescriptor) -> Result<semio_framework_job::JobOutcomeView<'a>, ValueError> {
        self.outcomes.borrow_outcome(descriptor)
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_job::InteractiveJobCloseStep as Step;
        self.closing=true;
        if self.pack_export.is_some() { return self.close_pack_export(cx); }
        let original_decoder_close = match (self.action_decoder.as_mut(), self.decoder.as_mut()) {
            (Some(NaturalFileDecodeOwner::Controlled(owner)), _) if owner.original_close_demand().is_some() => Some(owner.close_original_step(cx)?),
            (_, Some(NaturalFileDecodeOwner::Controlled(owner))) if owner.original_close_demand().is_some() => Some(owner.close_original_step(cx)?),
            _ => None,
        };
        if let Some(step) = original_decoder_close {
            return Ok(match step { Step::Complete { progress } => Step::Pending { progress }, step => step });
        }
        let demand=self.close_owned_demands(cx.retained_grant().maximum_copy_bytes)?;
        let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|{self.pending=None;self.close_owned_turn(effect)})?;
        Ok(match step{Step::Pending{progress}|Step::Complete{progress}=>if self.terminal_is_empty(){Step::Complete{progress}}else{Step::Pending{progress}},Step::Blocked=>Step::Blocked})
    }
    fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_owned_demands(0)?.copy_bytes)}
    fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.close_owned_demands(body)?.capacity_bytes)}
    fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_owned_demands(0)?.release_bytes)}
    fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(self.close_owned_demands(0)?.depth)}
    fn terminal_is_empty(&self)->bool{self.closing&&self.port.capacity()==0&&self.media.is_none()&&self.decoder.is_none()&&self.action_decoder.is_none()&&self.pending_snapshot.is_none()&&self.pack_export.is_none()&&self.pending_genesis.is_none()&&self.completion.is_none()&&self.emit.is_none()&&self.pending_completion_rejection.is_none()&&self.retirement.is_none()&&self.pending_bytes.is_none()&&self.pending_paged.is_none()&&self.pending_media_value.is_none()&&self.pending_media_text.is_none()&&self.pending_port.is_none()&&self.action_args.is_none()&&self.notice.is_none()&&self.outcomes.terminal_is_empty()}
}

impl<E: ArtifactEditor> NaturalFileImportJob<E> {
    fn step_original<'a>(&'a mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        use semio_plugin_decl_app::tool_contract::ReservedOutcomeKind;
        if cx.is_cancelled() {
            return semio_framework_job::JobOutcomeBorrow::admit_cancelled(cx).map_err(semio_framework_job::OriginalTurnFailure::from);
        }
        if self.outcomes.is_delivered() {
            self.outcomes.retire(cx)?;
            return Ok(None);
        }
        if let Some(kind) = self.pending {
            let source: &[u8] = if kind == ReservedOutcomeKind::Fault { self.fault.as_bytes() } else { &self.state };
            let outcome = self.outcomes.advance(kind, source, cx)?;
            if outcome.is_some() {
                self.pending = None;
            }
            return Ok(outcome);
        }
        if cx.should_yield() {
            return semio_framework_job::JobOutcomeBorrow::admit_yield(cx).map_err(semio_framework_job::OriginalTurnFailure::from);
        }
        if self.pending_completion_rejection.is_some() {
            self.fail("natural-file import completion remains rejected");
            return Ok(None);
        }
        match self.stage {
            NaturalFileImportStage::Account => {
                cx.set_stage("natural-file-import-account");
                let units = self.byte_length.saturating_sub(self.byte_cursor).min(self.contract.max_work_units_per_step as usize).min(usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX));
                self.byte_cursor = self.byte_cursor.saturating_add(units);
                cx.consume_fuel(units as u64);
                if self.byte_cursor >= self.byte_length {
                    self.stage = NaturalFileImportStage::Decode;
                }
                self.checkpoint();
            }
            NaturalFileImportStage::Decode => {
                cx.set_stage("natural-file-import-decode");
                if self.action || matches!(self.decoder, Some(NaturalFileDecodeOwner::Controlled(_))) {
                    let step = match (self.action_decoder.as_mut(), self.decoder.as_mut()) {
                        (Some(NaturalFileDecodeOwner::Controlled(cursor)), _) => decoded(cursor.advance_funded(cx), Decoded::Mutations),
                        (None, Some(NaturalFileDecodeOwner::Controlled(cursor))) => decoded(cursor.advance_funded(cx), Decoded::Snapshot),
                        _ => return Err(invariant("natural-file import lost its controlled decoder").into()),
                    };
                    match step {
                        Ok(NaturalFileDecodeStep::Yield) => return semio_framework_job::JobOutcomeBorrow::admit_yield(cx).map_err(semio_framework_job::OriginalTurnFailure::from),
                        Ok(NaturalFileDecodeStep::Progress(progress)) => {
                            let previous_work = self.decode_progress.completed_work_units;
                            match self.admit_controlled_progress(progress, false, cx) {
                                Ok(()) if publication_checkpoint_due(previous_work, progress.completed_work_units,
                                    self.contract.max_work_units_per_step.saturating_mul(PUBLICATION_STEPS_PER_CHECKPOINT), false) => self.checkpoint(),
                                Ok(()) => {}
                                Err(error) => self.fail(&error.message),
                            }
                        }
                        Ok(NaturalFileDecodeStep::Complete { snapshot: Decoded::Mutations(mutations), progress }) => {
                            let notice = self.take_decoder_notice();
                            if mutations.is_empty() {
                                self.refuse("the file holds nothing this action can import", notice.clone().unwrap_or_else(|| NaturalFileNotice::new("file-import.nothing", Severity::Error)));
                            }
                            self.emit = Some((Ok(Emit { artifact_mutations: mutations, ui_scope: UiDirtyScope::Full, ..Default::default() }), EphemeralEmit::default()));
                            if self.pending.is_none() {
                                match self.admit_controlled_progress(progress, true, cx) {
                                    Ok(()) => {
                                        if let Some(notice) = notice.as_ref() {
                                            self.state_notice(notice);
                                        }
                                        self.stage = NaturalFileImportStage::Publish;
                                        self.checkpoint();
                                    }
                                    Err(error) => self.fail(&error.message),
                                }
                            }
                        }
                        Ok(NaturalFileDecodeStep::Complete { snapshot: Decoded::Snapshot(snapshot), progress }) => {
                            self.pending_snapshot = Some(snapshot);
                            let notice = self.take_decoder_notice();
                            match self.admit_controlled_progress(progress, true, cx) {
                                Ok(()) => {
                                    if let Some(notice) = notice.as_ref() {
                                        self.state_notice(notice);
                                    }
                                    self.stage = NaturalFileImportStage::Encode;
                                    self.checkpoint();
                                }
                                Err(error) => self.fail(&error.message),
                            }
                        }
                        Err(NaturalFileDecodeFailure::Format(error)) => {
                            let notice = self.take_decoder_notice().unwrap_or_else(|| NaturalFileNotice::refusal(&error));
                            self.refuse(&natural_failure_detail(&error, &notice), notice);
                        }
                        Err(NaturalFileDecodeFailure::Original(failure)) => return Err(failure),
                    }
                    return Ok(None);
                }
                let units = self.byte_length.max(1);
                if units > self.contract.max_work_units_per_step as usize {
                    self.fail("natural-file codec requires a controlled decoder for this input size");
                    return Ok(None);
                }
                if units > usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX) {
                    return semio_framework_job::JobOutcomeBorrow::admit_yield(cx).map_err(semio_framework_job::OriginalTurnFailure::from);
                }
                match self.decode_synchronous() {
                    Ok(snapshot) => {
                        self.pending_snapshot = Some(snapshot);
                        self.stage = NaturalFileImportStage::Encode;
                    }
                    Err(error) => {
                        cx.consume_fuel(units as u64);
                        self.refuse(&error.to_string(), NaturalFileNotice::refusal(&error));
                        return Ok(None);
                    }
                }
                cx.consume_fuel(units as u64);
                self.checkpoint();
            }
            NaturalFileImportStage::Encode => {
                cx.set_stage("natural-file-import-encode");
                let snapshot = self.pending_snapshot.as_ref().ok_or_else(|| invariant("natural-file import lost its decoded snapshot"))?;
                if snapshot.native_pack_source().is_some() {
                    let before = cx.fuel_remaining();
                    if self.advance_pack_export(cx)? { self.stage = NaturalFileImportStage::AdoptGenesis; }
                    self.note_publication_work(NaturalFileImportStage::Encode, before, cx);
                    return Ok(None);
                }
                self.emit = Some((document_reference_load_emit(snapshot, E::DOCUMENT_SCHEMA)
                    .map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("media.natural-import"), error.to_string())), EphemeralEmit::default()));
                cx.consume_fuel(1);
                self.stage = NaturalFileImportStage::Publish;
                self.checkpoint();
            }
            NaturalFileImportStage::AdoptGenesis => {
                cx.set_stage("natural-file-import-adopt-genesis");
                let before = cx.fuel_remaining();
                if self.adopt_genesis(cx)? { self.stage = NaturalFileImportStage::Publish; }
                self.note_publication_work(NaturalFileImportStage::AdoptGenesis, before, cx);
            }
            NaturalFileImportStage::Publish => {
                cx.set_stage("natural-file-import-publish");
                if !self.completed && self.pending_genesis.is_some() {
                    let completion = self.completion.as_ref().ok_or_else(|| invariant("natural-file import lost its genesis receiver"))?;
                    if !completion.has_mounted_consumer() {
                        self.fail("natural-file import completion consumer is absent");
                        return Ok(None);
                    }
                    if !completion.complete_genesis_original(&mut self.pending_genesis, &mut self.completed, cx)? { return Ok(None); }
                }
                if !self.completed {
                    if self.emit.is_none() {
                        self.fail("natural-file import lost its decoded publication");
                        return Ok(None);
                    }
                    let Some(completion) = self.completion.as_ref() else {
                        self.fail("natural-file import lost its completion authority");
                        return Ok(None);
                    };
                    if !completion.has_mounted_consumer() {
                        self.fail("natural-file import completion consumer is absent");
                        return Ok(None);
                    }
                    if self.action {
                        if !completion.complete_emit_original(&mut self.emit, &mut self.completed, cx)? { return Ok(None); }
                    } else {
                        let (emit, ephemeral) = self.emit.take().expect("checked natural-file emission");
                        if let Err(rejected) = completion.complete(emit, ephemeral) {
                            let message = rejected.fault.message.clone();
                            self.pending_completion_rejection = Some(rejected);
                            self.fail(&message);
                            return Ok(None);
                        }
                        self.completed = true;
                    }
                }
                return Ok(semio_framework_job::JobOutcomeBorrow::admit_complete(cx, None, None)?);
            }
        }
        Ok(None)
    }
}

/// 📶 Job steps of byte-level Pack work one progress checkpoint covers; every stage change still publishes at once.
const PUBLICATION_STEPS_PER_CHECKPOINT: u64 = 16;

/// 🔁️ Pack export owner actions one job step may chain; the turn's items, copy, fuel and deadline end it earlier.
const PACK_EXPORT_ACTIONS_PER_STEP: usize = 4_096;

/// 📶 Coalesces byte-level Pack work by the existing contract quantum and publishes stage boundaries immediately.
pub fn publication_checkpoint_due(previous: u64, current: u64, quantum: u64, changed_stage: bool) -> bool {
    let quantum = quantum.max(1);
    changed_stage || current / quantum != previous / quantum
}

impl<E: ArtifactEditor> ArtifactReservedJob for NaturalFileImportJob<E> {}

fn admits_paged_input(port: &str, binary: bool, length: usize, maximum: u32, raw_wire_bytes: usize) -> bool {
    port == semio_plugin_decl_app::NATURAL_FILE_PORT && binary && raw_wire_bytes == 0
        && length != 0 && length <= maximum as usize
}

pub(crate) struct NaturalFileImportWork<E:ArtifactEditor>{job:Option<NaturalFileImportJob<E>>,closing:bool}
impl<E:ArtifactEditor> Default for NaturalFileImportWork<E>{fn default()->Self{Self{job:None,closing:false}}}
impl<E:ArtifactEditor> semio_plugin_decl_app::tool_contract::ArtifactReservedWork<EditorApp<E>> for NaturalFileImportWork<E>{
 fn step<'a>(&'a mut self,request:&'a mut ArtifactReservedToolJobRequest<EditorApp<E>>,cx:&mut semio_framework_job::StepContext<'_>,_:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{semio_framework_job::InteractiveJobStep::from_callback(self.step_request(request,cx))}
 fn borrow_outcome<'a>(&'a self,descriptor:&'a semio_framework_job::JobOutcomeDescriptor)->Result<semio_framework_job::JobOutcomeView<'a>,ValueError>{use semio_framework_job::InteractiveJob;self.job.as_ref().ok_or_else(||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"natural-file work has no outcome owner"))?.borrow_outcome(descriptor)}
 fn begin_close(&mut self){self.closing=true;if let Some(job)=self.job.as_mut(){semio_framework_job::InteractiveJob::begin_close(job)}}
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if let Some(job)=self.job.as_ref(){job.close_owned_demands(body)}else{Ok(Default::default())}}
 fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{use semio_framework_job::InteractiveJob;if let Some(job)=self.job.as_mut(){let step=job.close_step(cx)?;if job.terminal_is_empty(){self.job=None;}return Ok(step)}Ok(semio_framework_job::InteractiveJobCloseStep::Complete{progress:Default::default()})}
 fn terminal_is_empty(&self)->bool{self.job.is_none()}
}
impl<E:ArtifactEditor> NaturalFileImportWork<E>{
 fn step_request<'a>(&'a mut self,request:&mut ArtifactReservedToolJobRequest<EditorApp<E>>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>,semio_framework_job::OriginalTurnFailure>{
  use semio_framework_value::ValueRefusalKind;
        if self.job.is_none() {
            let copied_bytes = size_of::<NaturalFileImportJob<E>>() + size_of::<ArtifactReservedToolInput>()
                + size_of::<ArtifactToolCompletion<EditorApp<E>>>();
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() };
            if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0
                || cx.retained_grant().maximum_depth == 0 || !progress.fits(cx.retained_grant()) {
                return Ok(None);
            }
            let codec = || E::natural_file_codec().ok_or_else(|| ValueError::literal(ValueRefusalKind::UnsupportedOwner,
                "natural-file work lost its declared codec"));
            let invalid = || ValueError::literal(ValueRefusalKind::InvalidValue,
                "natural-file work source does not match its declared format or byte bound");
            let byte_length = match request.input.as_ref() {
                Some(ArtifactReservedToolInput::Media { port, media }) => {
                    let MediaPayload::Intrinsic { schema, value: DslValue::Bytes(input) } = &media.payload else { return Err(invalid().into()); };
                    let codec = codec()?;
                    if port != semio_plugin_decl_app::NATURAL_FILE_PORT || schema != codec.format_kind
                        || input.len() > request.contract.max_raw_wire_bytes { return Err(invalid().into()); }
                    input.len()
                }
                Some(ArtifactReservedToolInput::NaturalPaged { port, source, args, .. }) => {
                    let length = source.original().ok_or_else(invalid)?.len();
                    if !semio_plugin_decl_app::tool_contract::admits_paged_natural_request(
                        &request.tool_id, &request.payload_schema_id, request.contract, request.raw_wire.len(),
                    ) { return Err(invalid().into()); }
                    let admitted = match args {
                        None => admits_paged_input(port, codec()?.binary, length, E::PAGED_NATURAL_SOURCE_MAXIMUM_BYTES, request.raw_wire.len()),
                        Some(_) => length != 0 && E::FILE_ACTIONS.iter().any(|spec| spec.action == port.as_str() && length <= spec.maximum_bytes as usize),
                    };
                    if !admitted {
                        return Err(invalid().into());
                    }
                    length
                }
                _ => return Err(invalid().into()),
            };
            cx.consume_retained(progress)?;
            cx.consume_fuel(1);
            let (port, media, pending_bytes, pending_paged, action_args, notice) = match request.input.take().expect("verified natural source") {
                ArtifactReservedToolInput::Media { port, mut media } => {
                    let MediaPayload::Intrinsic { value: DslValue::Bytes(source), .. } = &mut media.payload else { unreachable!() };
                    let bytes = std::mem::take(source);
                    (port, Some(media), Some(bytes), None, None, None)
                }
                ArtifactReservedToolInput::NaturalPaged { port, source, args, notice } => (port, None, None, Some(source), args, Some(notice)),
                _ => unreachable!("verified natural source purpose"),
            };
            self.job = Some(NaturalFileImportJob {
                port, media, decoder: None, action: action_args.is_some(), action_args, action_decoder: None, completion: Some(request.completion.clone()), emit: None,
                pending_completion_rejection: None, retirement: None, pending_snapshot: None, pack_export: None,
                pending_genesis: None, publication_work: 0, pending_bytes, pending_paged,
                pending_media_value: None, pending_media_text: None, pending_port: None, contract: semio_plugin_decl_app::tool_contract::natural_decode_contract(request.contract),
                byte_cursor: 0, byte_length, decode_progress: Default::default(), stage: NaturalFileImportStage::Decode,
                completed: false, state: [0;17], fault: semio_plugin_decl_app::tool_contract::BoundedFaultText::new(), notice,
                pending: None, outcomes: semio_plugin_decl_app::tool_contract::ReservedJobOutcomes::new(), closing: false,
            });
            return Ok(None);
        }
        let job = self.job.as_mut().unwrap();
        if let Some(bytes) = job.action_args.as_deref() {
            if let Some(admitted) = E::admit_paged_file_action(&job.port, bytes, &request.snapshot, &mut job.pending_paged, &mut job.action_decoder, cx)? {
                if admitted != matches!(job.action_decoder, Some(NaturalFileDecodeOwner::Controlled(_))) || admitted == job.pending_paged.is_some() {
                    return Err(invariant("paged file-action decoder changed original source ownership").into());
                }
                if admitted { job.action_args = None; }
                return Ok(None);
            }
            use semio_plugin_decl_app::{StreamedNaturalAdmission, try_admit_streamed_natural_decode};
            let port = &job.port;
            let build = || {
                let args = if bytes.is_empty() {
                    None
                } else {
                    Some(store::pack_rt::decode_wire_value(bytes)
                        .map_err(|error| (format!("{error:?}"), NaturalFileNotice::new("file-import.arguments", Severity::Error)))?)
                };
                let mut stream = E::file_action_stream(port, args.as_ref(), &request.snapshot)
                    .map_err(|error| (error.to_string(), NaturalFileNotice::refusal(&error)))?;
                if let Some(extent) = request.extent { stream.measured(extent); }
                Ok::<_, (String, NaturalFileNotice)>(stream)
            };
            match try_admit_streamed_natural_decode(&mut job.pending_bytes, &mut job.pending_paged, job.contract, build, &mut job.action_decoder, cx)? {
                StreamedNaturalAdmission::Pending => {}
                StreamedNaturalAdmission::Admitted => job.action_args = None,
                StreamedNaturalAdmission::Refused((detail, notice)) => {
                    job.action_args = None;
                    job.refuse(&detail, notice);
                }
            }
            return Ok(None);
        }
        if !job.action && job.decoder.is_none() {
            if job.pending_paged.is_some() {
                let admitted = E::admit_paged_natural_file_decode_owner(&mut job.pending_paged, job.contract, &mut job.decoder, cx)?;
                if admitted != matches!(job.decoder, Some(NaturalFileDecodeOwner::Controlled(_)))
                    || admitted == job.pending_paged.is_some() || matches!(job.decoder, Some(NaturalFileDecodeOwner::Synchronous(_))) {
                    return Err(invariant("paged natural decoder changed original source ownership").into());
                }
            } else if E::admit_natural_file_decode_owner(&mut job.pending_bytes, job.contract, &mut job.decoder, cx)?
                && matches!(job.decoder, Some(NaturalFileDecodeOwner::Synchronous(_))) {
                job.stage = NaturalFileImportStage::Account;
            }
            return Ok(None);
        }
        job.step_original(cx)
 }
}

impl<E:ArtifactEditor> NaturalFileImportJob<E>{
    fn close_owned_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
        use semio_framework_value::retirement::owned_retirement_birth_bytes;
        if let Some(export) = self.pack_export.as_ref() {
            return if export.terminal_is_empty() { Ok(OriginalSnapshotPackExport::boxed_release_demands()) } else { export.close_demands() };
        }
        if let Some(NaturalFileDecodeOwner::Controlled(owner)) = self.decoder.as_ref() {
            if let Some(demand) = owner.original_close_demand() { return Ok(demand); }
        }
        if let Some(NaturalFileDecodeOwner::Controlled(owner)) = self.action_decoder.as_ref() {
            if let Some(demand) = owner.original_close_demand() { return Ok(demand); }
        }
        if !self.outcomes.terminal_is_empty(){return self.outcomes.close_demands();}
        if let Some(ticket)=self.retirement.as_ref(){return semio_framework_value::factory_ticket_demands(ticket,body);}
        if self.pending_genesis.is_some() { return Ok(RetirementDemand { capacity_bytes: owned_retirement_birth_bytes::<AdmittedArtifactGenesis<E::Snapshot>>(), depth: 1, ..Default::default() }); }
        if self.pending_snapshot.is_some(){return Ok(RetirementDemand{capacity_bytes:owned_retirement_birth_bytes::<E::Snapshot>(),depth:1,..Default::default()});}
        if let Some(source) = self.pending_paged.as_ref() {
            return if source.terminal_is_empty() {
                Ok(RetirementDemand { copy_bytes: size_of::<Option<NaturalFilePagedSource>>(), depth: 1, ..Default::default() })
            } else { source.next_demand(body) };
        }
        if self.pending_bytes.is_some(){return Ok(RetirementDemand{capacity_bytes:owned_retirement_birth_bytes::<Vec<u8>>(),depth:1,..Default::default()});}
        if self.pending_media_value.is_some(){return Ok(RetirementDemand{capacity_bytes:owned_retirement_birth_bytes::<(String,DslValue)>(),depth:1,..Default::default()});}
        if self.pending_media_text.is_some(){return Ok(RetirementDemand{capacity_bytes:owned_retirement_birth_bytes::<(String,String)>(),depth:1,..Default::default()});}
        if self.pending_port.is_some(){return Ok(RetirementDemand{capacity_bytes:owned_retirement_birth_bytes::<String>(),depth:1,..Default::default()});}
        if self.action_args.is_some(){return Ok(RetirementDemand{capacity_bytes:owned_retirement_birth_bytes::<Vec<u8>>(),depth:1,..Default::default()});}
        if let Some(decoder)=self.decoder.as_ref(){return decoder_demands(decoder,body);}
        if let Some(decoder)=self.action_decoder.as_ref(){return decoder_demands(decoder,body);}
        if self.pending_completion_rejection.is_some(){return Ok(RetirementDemand{capacity_bytes:owned_retirement_birth_bytes::<ArtifactToolCompletionRejection<EditorApp<E>>>(),depth:1,..Default::default()});}
        if self.emit.is_some(){return Ok(RetirementDemand{capacity_bytes:owned_retirement_birth_bytes::<(ArtifactMutationOutcome<E::Mutation,E::ConfigMutation,E::DraftMutation>,EphemeralEmit<EditorApp<E>>)>(),depth:1,..Default::default()});}
        if self.media.is_some(){return Ok(RetirementDemand{capacity_bytes:owned_retirement_birth_bytes::<Media>(),depth:1,..Default::default()});}
        if self.port.capacity()!=0{return Ok(RetirementDemand{capacity_bytes:owned_retirement_birth_bytes::<String>(),depth:1,..Default::default()});}
        if self.completion.is_some(){return Ok(RetirementDemand{capacity_bytes:owned_retirement_birth_bytes::<ArtifactToolCompletion<EditorApp<E>>>(),depth:1,..Default::default()});}
        if self.notice.is_some(){return Ok(RetirementDemand{capacity_bytes:owned_retirement_birth_bytes::<NaturalFileNoticeSlot>(),depth:1,..Default::default()});}
        Ok(Default::default())
    }
    fn close_owned_turn(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
        let body=effect.grant().maximum_copy_bytes;
        if !self.outcomes.terminal_is_empty(){let step=self.outcomes.close_step(effect);return settled(step,effect.performed_work())}
        if self.retirement.is_some(){return close_factory_ticket(&mut self.retirement,body,effect)}
        if self.pending_genesis.is_some() { return admit(&mut self.pending_genesis, &mut self.retirement, effect); }
        if self.pending_snapshot.is_some(){return admit(&mut self.pending_snapshot,&mut self.retirement,effect)}
        if let Some(source) = self.pending_paged.as_mut() {
            if !source.terminal_is_empty() { return source.step(body, effect); }
            let bytes = size_of::<Option<NaturalFilePagedSource>>();
            let work = record_retirement_work(effect, 1);
            if work.is_ok() { self.pending_paged.take(); }
            return settled(work.map(|_| RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
                .map_err(|(error, _)| error), effect.performed_work());
        }
        if self.pending_bytes.is_some(){return admit(&mut self.pending_bytes,&mut self.retirement,effect)}
        if self.pending_media_value.is_some(){return admit(&mut self.pending_media_value,&mut self.retirement,effect)}
        if self.pending_media_text.is_some(){return admit(&mut self.pending_media_text,&mut self.retirement,effect)}
        if self.pending_port.is_some(){return admit(&mut self.pending_port,&mut self.retirement,effect)}
        if self.action_args.is_some(){return admit(&mut self.action_args,&mut self.retirement,effect)}
        if self.decoder.is_some(){return close_decoder(&mut self.decoder,&mut self.retirement,effect)}
        if self.action_decoder.is_some(){return close_decoder(&mut self.action_decoder,&mut self.retirement,effect)}
        if self.pending_completion_rejection.is_some(){return admit(&mut self.pending_completion_rejection,&mut self.retirement,effect)}
        if self.emit.is_some(){return admit(&mut self.emit,&mut self.retirement,effect)}
        if self.media.is_some(){return admit(&mut self.media,&mut self.retirement,effect)}
        if self.port.capacity()!=0{let mut original=Some(std::mem::take(&mut self.port));let poll=admit(&mut original,&mut self.retirement,effect);if let Some(original)=original{self.port=original}return poll}
        if self.completion.is_some(){return admit(&mut self.completion,&mut self.retirement,effect)}
        if self.notice.is_some(){return admit(&mut self.notice,&mut self.retirement,effect)}
        settled(Ok(RetainedCloneStep::Complete(Default::default())),0)
    }
}
