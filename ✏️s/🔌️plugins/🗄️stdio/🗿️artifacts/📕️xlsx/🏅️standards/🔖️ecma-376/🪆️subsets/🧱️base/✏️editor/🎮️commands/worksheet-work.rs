//! 📋️ Prepares the worksheet and formula through the real array command's original source.
use crate::{
    XlsxEditorCommand,
    array_input::formula::ArrayFormulaTransfer,
    array_preview::{ArrayVacancyScan, NumericPreview, array_preview_birth_demand, receive_array_preview},
    lookup::{
        discovery::{WorksheetDiscoveryStep, WorksheetDiscoveryWork},
        ingress::{ArrayWorksheetIngress, ArrayWorksheetIngressStep, WorksheetLookupOwners},
    },
    retained_source::{
        OriginalWorksheetRead, anchor_original::OriginalAnchorStaging,
        insertion_revision::{InsertionRevisionTarget, InsertionRevisionParts, InsertionRevisionHandback, birth::InsertionFutureBirth, restore_insertion_handback},
        session::{WorksheetRevisionSession, WorksheetRevisionSessionPhase},
    },
};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_os_kernel::os_store::snapshot_read::{artifact_retirement_admit_owned, artifact_retirement_box_close_step, artifact_retirement_box_demands, artifact_retirement_owned_birth_demands};
use semio_plugin::retained_command::{ArtifactCommandSnapshotRead, __job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext, close_original_source_effect_step}};
use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::recalculation::ArrayCreationPreview;
use std::{mem::size_of, sync::{Arc, Mutex}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::RevisionPollTurn;

type RevisionResult = Result<(), &'static str>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArrayWorksheetStep {
    Waiting,
    InputProgress,
    WorksheetProgress,
    PreparationProgress,
    InvalidRange,
    InvalidFormula,
    Refused(&'static str),
    PreviewReady,
}

#[derive(Default)]
pub struct ArrayWorksheetWork {
    ingress: ArrayWorksheetIngress,
    owners: WorksheetLookupOwners,
    discovery: WorksheetDiscoveryWork,
    revision: Option<WorksheetRevisionSession>,
    revision_result: Option<RevisionResult>,
    formula: Option<String>,
    formula_close: Option<Box<dyn ErasedSnapshotRetirement>>,
}

enum Phase {
    Input,
    Discover,
    BeginRevision,
    Revision,
    RetireRevision,
    Acknowledge,
    ClearRevision,
    Formula,
    Preview,
    Ready,
    Refused(&'static str),
}

impl ArrayWorksheetWork {
    /// 📥 Admits the actual owned command from the host's original input slot.
    pub fn receive(
        &mut self, command: &mut SnapshotEditingCommand<XlsxEditorCommand>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.ingress.receive(command, cx)
    }

    /// 📏 Quotes work using the exact resident owner states.
    pub fn demand(&self, copy_bytes: usize) -> Result<RetirementDemand, ValueError> {
        use Phase as P;
        Ok(match self.phase() {
            P::Input => self.ingress.demand(&self.owners, copy_bytes)?,
            P::Discover => self.discovery.demand(&self.ingress, &self.owners)?,
            P::BeginRevision => WorksheetRevisionSession::birth_demand(),
            P::Revision => self.revision.as_ref().expect("active worksheet revision")
                .demand(&self.owners.cursor, &self.owners.read)?.0,
            P::RetireRevision => WorksheetRevisionSession::retirement_demand(),
            P::Acknowledge => WorksheetDiscoveryWork::revision_acknowledgement_demand(),
            P::ClearRevision => Self::revision_result_demand(),
            P::Formula => ArrayFormulaTransfer::take_demand(),
            P::Preview => array_preview_birth_demand(),
            P::Ready | P::Refused(_) => RetirementDemand::default(),
        })
    }

    /// 🌱 Advances one paid input, worksheet, revision, or preview handoff.
    pub fn advance(
        &mut self, source: &ArtifactCommandSnapshotRead<'_, XlsxSnapshot>, snapshot: &Arc<XlsxSnapshot>,
        preview: &mut Option<ArrayCreationPreview>, cx: &mut StepContext<'_>,
    ) -> Result<ArrayWorksheetStep, OriginalTurnFailure> {
        use ArrayWorksheetStep as S;
        use Phase as P;
        if self.original_read().is_some_and(|read|
            !read.matches_turn(cx) || !read.matches(source.operation.generation, source.operation.canonical_base_revision, snapshot)
        ) {
            return Err(ValueError::invariant("array worksheet work requires its initiating current Store read").into());
        }
        let before = cx.retained_progress();
        let phase = self.phase();
        match phase {
            P::Input => return Ok(match self.ingress.advance(source, snapshot, &mut self.owners, cx)? {
                ArrayWorksheetIngressStep::Waiting => S::Waiting,
                ArrayWorksheetIngressStep::InvalidRange => S::InvalidRange,
                ArrayWorksheetIngressStep::InvalidFormula => S::InvalidFormula,
                ArrayWorksheetIngressStep::Progress | ArrayWorksheetIngressStep::Ready => S::InputProgress,
            }),
            P::Discover => match self.discovery.advance(&self.ingress, &mut self.owners, snapshot, cx)? {
                WorksheetDiscoveryStep::Refused(reason) => return Ok(S::Refused(reason)),
                WorksheetDiscoveryStep::Traversal => return Ok(S::WorksheetProgress),
                _ => {}
            },
            P::BeginRevision => {
                let read = self.owners.read.as_ref().ok_or_else(missing_read)?;
                WorksheetRevisionSession::receive(read, &mut self.revision, cx)?;
            }
            P::Revision => {
                let revision = self.revision.as_mut().expect("active worksheet revision");
                let (_, retirement) = revision.demand(&self.owners.cursor, &self.owners.read)?;
                let mut advance = |cx: &mut StepContext<'_>| revision.advance(
                    &mut self.owners.cursor, &mut self.owners.read, &mut self.revision_result,
                    source.operation.generation, source.operation.canonical_base_revision, snapshot, cx,
                );
                if retirement { cx.with_original_retirement(advance)?; } else { advance(cx)?; }
            }
            P::RetireRevision => {
                cx.with_original_retirement(|cx| WorksheetRevisionSession::retire(
                    &mut self.revision, &self.owners.cursor, &self.owners.read, cx,
                ))?;
            }
            P::Acknowledge => {
                self.discovery.acknowledge_revision(&self.ingress, &self.owners, snapshot, cx)?;
            }
            P::ClearRevision => {
                crate::array_input::paid_input_step(cx, Self::revision_result_demand(), 1, || self.revision_result = None)?;
            }
            P::Formula => { self.ingress.take_formula(&mut self.formula, cx)?; }
            P::Preview => {
                let read = self.owners.read.as_ref().ok_or_else(missing_read)?;
                let bounds = self.ingress.input().and_then(|input| input.ready_bounds())
                    .ok_or_else(|| ValueError::invariant("array preview requires validated original bounds"))?;
                let authority = self.discovery.preview_input(read, cx)?;
                if receive_array_preview(
                    read, source.operation.generation, source.operation.canonical_base_revision,
                    snapshot, authority, bounds, &mut self.formula, preview, cx,
                )? {
                    return Ok(S::PreviewReady);
                }
            }
            P::Ready => return Ok(S::PreviewReady),
            P::Refused(reason) => return Ok(S::Refused(reason)),
        }
        Ok(if cx.retained_progress() == before { S::Waiting } else { S::PreparationProgress })
    }

    /// 🔀 Moves the delivered preview into vacancy work under the worksheet command's exact read.
    pub fn advance_numeric_preview(
        &self, source: &ArtifactCommandSnapshotRead<'_, XlsxSnapshot>, snapshot: &Arc<XlsxSnapshot>,
        preview: &mut Option<ArrayCreationPreview>, numeric: &mut Option<NumericPreview>,
        scan: &mut ArrayVacancyScan, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !matches!(self.phase(), Phase::Ready) {
            return Err(ValueError::invariant("array worksheet has not delivered its original preview").into());
        }
        let read = self.original_read().ok_or_else(missing_read)?;
        let generation = source.operation.generation;
        let revision = source.operation.canonical_base_revision;
        if let Some(numeric) = numeric.as_mut() {
            scan.advance(numeric, read, generation, revision, snapshot, cx)
        } else {
            NumericPreview::receive(read, generation, revision, snapshot, preview, numeric, cx)?;
            Ok(false)
        }
    }

    /// 📤 Transfers the staged node and the command's exact read into the revision future.
    pub fn advance_insertion_birth(
        &mut self, birth: &mut InsertionFutureBirth, target: &mut Option<InsertionRevisionTarget>,
        staging: &mut OriginalAnchorStaging, control: &mut Option<Arc<Mutex<RevisionPollTurn>>>,
        source: &ArtifactCommandSnapshotRead<'_, XlsxSnapshot>, snapshot: &Arc<XlsxSnapshot>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !matches!(self.phase(), Phase::Ready) {
            return Err(ValueError::invariant("insertion revision requires the original completed worksheet command").into());
        }
        staging.advance_revision_birth(
            birth, target, &mut self.owners.read, control,
            source.operation.generation, source.operation.canonical_base_revision, snapshot, cx,
        )
    }

    /// ♻️ Returns the exact issued read and staged node to their original command owners.
    pub fn restore_insertion_handback(
        &mut self, handback: &mut Option<InsertionRevisionParts>, staging: &mut OriginalAnchorStaging,
        output: InsertionRevisionHandback<'_>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !matches!(self.phase(), Phase::Ready) {
            return Err(ValueError::invariant("insertion handback requires the original completed worksheet command").into());
        }
        restore_insertion_handback(handback, staging, &mut self.owners.read, output, cx)
    }

    /// 🔗 Borrows the exact issued read while the preview owns its address and formula.
    pub fn original_read(&self) -> Option<&OriginalWorksheetRead> { self.owners.read.as_ref().filter(|read| read.has_read()) }

    /// 📉 Quotes retirement with only the resident work frame and its original lease.
    pub fn close_demand(&self, copy_bytes: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(revision) = self.revision.as_ref() {
            return if self.revision_finished() {
                Ok(WorksheetRevisionSession::retirement_demand())
            } else {
                revision.close_demand(&self.owners.cursor, &self.owners.read)
            };
        }
        if self.revision_result.is_some() { return Ok(Self::revision_result_demand()); }
        if let Some(close) = self.formula_close.as_ref() { return artifact_retirement_box_demands(close, copy_bytes); }
        if self.formula.is_some() { return artifact_retirement_owned_birth_demands(&self.formula); }
        if !self.discovery.terminal_is_empty() { return self.discovery.close_demand(&self.ingress, &self.owners, copy_bytes); }
        self.ingress.close_demand(&self.owners, copy_bytes)
    }

    /// ♻ Handles cancelled source work after the preview owner has been retired by the parent.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let before = cx.retained_progress();
        let reserved_before = cx.reserved_return_progress();
        if self.revision_finished() {
            WorksheetRevisionSession::retire(&mut self.revision, &self.owners.cursor, &self.owners.read, cx)?;
        } else if let Some(revision) = self.revision.as_mut() {
            revision.close_step(&mut self.owners.cursor, &mut self.owners.read, &mut self.revision_result, cx)?;
        } else if self.revision_result.is_some() || self.formula.is_some() || self.formula_close.is_some() {
            self.close_transfers(cx)?;
        } else if !self.discovery.terminal_is_empty() {
            self.discovery.close_step(&self.ingress, &self.owners, cx)?;
        } else {
            self.ingress.close_step(&mut self.owners, cx)?;
        }
        let progress = cx.fresh_retained_progress_since(before, reserved_before)?;
        Ok(if self.terminal_is_empty() {
            InteractiveJobCloseStep::Complete { progress }
        } else {
            InteractiveJobCloseStep::Pending { progress }
        })
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.revision.is_none() && self.revision_result.is_none()
            && self.formula.is_none() && self.formula_close.is_none()
            && self.discovery.terminal_is_empty() && self.ingress.terminal_is_empty(&self.owners)
    }

    fn phase(&self) -> Phase {
        use Phase as P;
        if self.revision.is_some() { return if self.revision_finished() { P::RetireRevision } else { P::Revision }; }
        if let Some(result) = self.revision_result {
            return match result {
                Err(reason) => P::Refused(reason),
                Ok(()) if self.discovery.revision_pending() => P::Acknowledge,
                Ok(()) => P::ClearRevision,
            };
        }
        if self.owners.cursor.is_none() { return P::Input; }
        if self.discovery.revision_pending() { return P::BeginRevision; }
        if !self.discovery.address_ready() { return P::Discover; }
        if !self.discovery.address_resident() { return P::Ready; }
        if self.formula.is_none() { P::Formula } else { P::Preview }
    }

    fn revision_finished(&self) -> bool {
        self.revision.as_ref().is_some_and(|session|
            session.phase(&self.owners.cursor, &self.owners.read) == WorksheetRevisionSessionPhase::Complete
        )
    }

    fn revision_result_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<RevisionResult>>(), depth: 1, ..Default::default() }
    }

    fn close_transfers(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let read = self.owners.read.as_ref().ok_or_else(missing_read)?;
        if !cx.original_retirement_active() || !read.matches_turn(cx) {
            return Err(ValueError::invariant("worksheet transfer close requires original retirement").into());
        }
        let copy = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(copy)?;
        close_original_source_effect_step(cx, demand, |effect| {
            if self.revision_result.is_some() {
                let result = effect.performed(1).map(|admitted| {
                    let progress = if admitted {
                        self.revision_result = None;
                        RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
                    } else { Default::default() };
                    RetainedCloneStep::Progress(progress)
                }).map_err(Into::into);
                return RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() });
            }
            if self.formula_close.is_some() {
                return artifact_retirement_box_close_step(&mut self.formula_close, copy, effect);
            }
            let turn = artifact_retirement_admit_owned(&mut self.formula, &mut self.formula_close, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(Into::into), work: turn.work })
        })
    }
}

impl Drop for ArrayWorksheetWork {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "array worksheet work requires original retirement");
    }
}

fn missing_read() -> ValueError { ValueError::invariant("array worksheet work needs the original Store read") }
