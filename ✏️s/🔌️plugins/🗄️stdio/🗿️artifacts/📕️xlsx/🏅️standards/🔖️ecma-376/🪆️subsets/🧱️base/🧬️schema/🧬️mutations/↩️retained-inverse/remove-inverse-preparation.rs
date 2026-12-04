//! ↩️ Paid orchestration of the authenticated numeric removal inverse.

use super::{NumericRemoveMutationSource, NumericRemoveProof, NumericRemovalDiffBinding, NumericRemovalInverseDraft, NumericRemovalRevision, NumericRemovalRevisionStep, NumericRemovalSources};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{XlsxCellAddress, XlsxCellVacancyAddress};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxCellValue, vocabulary::revision::RevisionTreeFrame};
use std::mem::size_of;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Revision, Hash, Draft, Build, Ready, Closed }

/// 🚦 One inverse preparation turn, including externally funded revision-frame requirements.
pub enum NumericRemovalInverseStep { Progress(RetainedCloneProgress), NeedFrames(RetainedCloneProgress, usize), NeedWork(RetainedCloneProgress, usize), Ready(RetainedCloneProgress) }

/// 🧮 Owns the source-bound post-removal revision and paid typed inverse draft.
pub struct NumericRemovalInversePreparation<T> {
    sources: [(u64, usize, usize, usize); 5], issuer: OriginalSourceTurnIssuerIdentity, phase: Phase, closing: bool,
    revision: Option<NumericRemovalRevision>, draft: Option<NumericRemovalInverseDraft<T>>,
}

impl<T> NumericRemovalInversePreparation<T> {
    /// 📏 Quotes fixed owner birth and its exact source identities.
    pub fn receive_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 📥 Captures original sources and the issuing Store turn before any inverse work.
    pub fn receive<M>(sources: NumericRemovalSources<'_, '_, '_, '_, M>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(fault()); }
        let demand = Self::receive_demand();
        if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        let mark = progress(demand);
        let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(|| fault().with_retained_progress(mark))?;
        *output = Some(Self { sources: identities(&sources), issuer, phase: Phase::Revision, closing: false, revision: None, draft: None });
        Ok(RetainedCloneStep::Complete(mark))
    }

    /// 📏 Quotes one native revision, draft birth or typed inverse staging action.
    pub fn demand<M>(&self, sources: NumericRemovalSources<'_, '_, '_, '_, M>, maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.sources != identities(&sources) { return Err(fault()); }
        self.quote_address(sources.address.get(), maximum)
    }

    /// 📏 Quotes a child action from the original borrowed cell address.
    pub fn quote_address(&self, address: &XlsxCellAddress, maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing { return Err(fault()); }
        let (mut child, work) = match self.phase {
            Phase::Revision => (NumericRemovalRevision::receive_demand(), 20),
            Phase::Hash => NumericRemovalRevision::advance_demand(maximum)?,
            Phase::Draft => (NumericRemovalInverseDraft::<T>::receive_demand(), 5),
            Phase::Build => self.draft.as_ref().ok_or_else(fault)?.quote_address(address)?,
            Phase::Ready | Phase::Closed => return Err(fault()),
        };
        child.copy_bytes = child.copy_bytes.checked_add(size_of::<Phase>()).ok_or_else(fault)?;
        Ok((child, work.checked_add(1).ok_or_else(fault)?))
    }

    /// ⏭ Advances one child and moves only a fully staged canonical inverse to the caller.
    pub fn advance<M: NumericRemoveMutationSource>(&mut self, proof: &NumericRemoveProof, binding: &NumericRemovalDiffBinding, sources: NumericRemovalSources<'_, '_, '_, '_, M>, frames: &mut [RevisionTreeFrame], maximum: usize, output: &mut Option<Vec<T>>, effect: &mut RetainedAllocationEffect<'_>, construct: impl FnOnce(XlsxCellVacancyAddress, XlsxCellValue) -> T) -> RetainedWorkOutcome<NumericRemovalInverseStep> {
        run(effect, |effect| {
            let (demand, work) = self.demand(sources, maximum)?;
            if !admits(effect, demand, work)? || !effect.performed(1)? { return Ok(NumericRemovalInverseStep::Progress(Default::default())); }
            let base = progress(fixed(size_of::<Phase>()));
            if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault().with_retained_progress(base)); }
            let prior = self.phase;
            let child = (|| -> Result<NumericRemovalInverseStep, ValueError> { Ok(match prior {
                Phase::Revision => {
                    let mark = NumericRemovalRevision::receive(proof, binding, sources, &mut self.revision, effect).result?;
                    if let Some(mark) = mark { self.phase = Phase::Hash; NumericRemovalInverseStep::Progress(mark) } else { NumericRemovalInverseStep::Progress(Default::default()) }
                }
                Phase::Hash => match self.revision.as_mut().ok_or_else(fault)?.advance(sources, frames, maximum, effect).result? {
                    NumericRemovalRevisionStep::Progress(mark) => NumericRemovalInverseStep::Progress(mark),
                    NumericRemovalRevisionStep::NeedFrames(mark, n) => NumericRemovalInverseStep::NeedFrames(mark, n),
                    NumericRemovalRevisionStep::NeedBudget(mark, n) => NumericRemovalInverseStep::NeedWork(mark, n),
                    NumericRemovalRevisionStep::Ready(mark) => { self.phase = Phase::Draft; NumericRemovalInverseStep::Progress(mark) }
                },
                Phase::Draft => {
                    let mark = NumericRemovalInverseDraft::receive(self.revision.as_ref().ok_or_else(fault)?, sources, &mut self.draft, effect).result?;
                    if let Some(mark) = mark { self.phase = Phase::Build; NumericRemovalInverseStep::Progress(mark) } else { NumericRemovalInverseStep::Progress(Default::default()) }
                }
                Phase::Build => {
                    let step = self.draft.as_mut().ok_or_else(fault)?.advance(self.revision.as_ref().ok_or_else(fault)?, sources, output, effect, construct).result?;
                    if self.draft.as_ref().ok_or_else(fault)?.ready() { self.phase = Phase::Ready; NumericRemovalInverseStep::Ready(step.progress()) } else { NumericRemovalInverseStep::Progress(step.progress()) }
                }
                Phase::Ready | Phase::Closed => return Err(fault()),
            }) })().map_err(|error| { let total = base.saturating_add(error.retained_progress()); error.with_retained_progress(total) })?;
            Ok(match child {
                NumericRemovalInverseStep::Progress(mark) => NumericRemovalInverseStep::Progress(base.checked_add(mark)?),
                NumericRemovalInverseStep::NeedFrames(mark, n) => NumericRemovalInverseStep::NeedFrames(base.checked_add(mark)?, n),
                NumericRemovalInverseStep::NeedWork(mark, n) => NumericRemovalInverseStep::NeedWork(base.checked_add(mark)?, n),
                NumericRemovalInverseStep::Ready(mark) => NumericRemovalInverseStep::Ready(base.checked_add(mark)?),
            })
        })
    }

    /// 🛑 Seals the inverse against further construction before paid cancellation.
    pub fn begin_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.closing { return Err(fault()); }
        let demand = fixed(size_of::<bool>());
        if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault().with_retained_progress(progress(demand))); }
        self.closing = true; Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    /// 📏 Quotes the current child close or final metadata retirement.
    pub fn close_demand(&self) -> RetirementDemand {
        if let Some(draft) = self.draft.as_ref() { return if !draft.close_started() { fixed(size_of::<bool>()) } else if draft.terminal_is_empty() { NumericRemovalInverseDraft::<T>::receive_demand() } else { draft.close_demand() }; }
        if self.revision.is_some() { return NumericRemovalRevision::receive_demand(); }
        fixed(size_of::<Self>())
    }

    /// ♻ Returns one child allocation or metadata under the exact original issuer.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        run(effect, |effect| {
            if !self.closing { return Err(fault()); }
            if self.phase == Phase::Closed { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let demand = self.close_demand();
            if !admits(effect, demand, 1)? { return Ok(pending()); }
            if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
            if let Some(draft) = self.draft.as_mut() {
                if !draft.close_started() { return draft.begin_close(effect).map(|step| RetainedCloneStep::Progress(step.progress())); }
                if !draft.terminal_is_empty() { return draft.close(effect).map(|step| RetainedCloneStep::Progress(step.progress())); }
                return NumericRemovalInverseDraft::retire(&mut self.draft, effect).map(|step| RetainedCloneStep::Progress(step.progress()));
            }
            if self.revision.is_some() { return Ok(RetainedCloneStep::Progress(NumericRemovalRevision::retire(&mut self.revision, effect).result?.unwrap_or_default())); }
            if !effect.performed(1)? { return Err(fault()); }
            self.phase = Phase::Closed; Ok(RetainedCloneStep::Complete(progress(demand)))
        })
    }

    /// ✅ Reports that all resident inverse children have been paid back.
    pub fn terminal_is_empty(&self) -> bool { self.phase == Phase::Closed }

    /// ♻ Returns the empty preparation under its original Store issuer.
    pub fn retire(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(owner) = output.as_ref() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        let demand = Self::receive_demand();
        if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        if !owner.terminal_is_empty() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(owner.issuer) { return Err(fault().with_retained_progress(progress(demand))); }
        *output = None; Ok(RetainedCloneStep::Complete(progress(demand)))
    }
}
impl<T> Drop for NumericRemovalInversePreparation<T> { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "numeric removal inverse preparation requires paid retirement"); } }
fn identities<M>(sources: &NumericRemovalSources<'_, '_, '_, '_, M>) -> [(u64, usize, usize, usize); 5] { [sources.mutation.reference_identity(), sources.address.reference_identity(), sources.root.reference_identity(), sources.node.reference_identity(), sources.diff.reference_identity()] }
fn run<T>(effect: &mut RetainedAllocationEffect<'_>, f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<T, ValueError>) -> RetainedWorkOutcome<T> { let before = effect.performed_work(); let result = f(effect); RetainedWorkOutcome { result, work: effect.performed_work() - before } }
fn admits(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> { Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work) }
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
fn fault() -> ValueError { ValueError::invariant("numeric removal inverse preparation changed its source or issuer") }
