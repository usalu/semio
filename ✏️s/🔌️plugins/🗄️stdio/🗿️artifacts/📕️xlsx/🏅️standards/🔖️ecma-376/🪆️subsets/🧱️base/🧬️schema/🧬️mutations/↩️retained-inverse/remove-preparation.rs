//! 🧵 Store-issued numeric removal selection, sparse decision and inverse custody.

use super::{NumericRemoveMutationSource, NumericRemovalDecision, NumericRemovalDecisionSources, NumericRemovalDiffBinding, NumericRemovalInversePreparation, NumericRemovalInverseStep, NumericRemovalSources, StoreNumericRemovalSource, StoreNumericRemovalStep};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{XlsxCellAddress, XlsxCellVacancyAddress};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff, snapshot::{XlsxCellValue, XlsxSnapshot}, vocabulary::revision::RevisionTreeFrame};
use std::mem::size_of;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { SourceBirth, Select, DecisionBirth, Decide, Bind, AwaitDiff, InverseBirth, Invert, Ready, Refused, Closed }

/// 🚦 One paid removal preparation action or required external handoff.
pub enum StoreNumericRemovalPreparationStep {
    Progress(RetainedCloneProgress), NeedWork(RetainedCloneProgress, usize), NeedFrames(RetainedCloneProgress, usize),
    DiffReady(RetainedCloneProgress), Ready(RetainedCloneProgress), Refused(RetainedCloneProgress),
}

/// 🧳 Owns original source selection, sparse publication binding and admitted-diff inverse staging.
pub struct StoreNumericRemovalPreparation<T> {
    mutation: (u64, usize, usize, usize), snapshot: (u64, usize, usize, usize), issuer: OriginalSourceTurnIssuerIdentity, phase: Phase,
    source: Option<StoreNumericRemovalSource>, decision: Option<NumericRemovalDecision>, binding: Option<NumericRemovalDiffBinding>, inverse: Option<NumericRemovalInversePreparation<T>>,
    closing: bool, source_closing: bool, decision_closing: bool, inverse_closing: bool,
}

impl<T> StoreNumericRemovalPreparation<T> {
    /// 📏 Quotes fixed owner admission and its eventual paid return.
    pub fn receive_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 📥 Captures the exact original Store mutation, snapshot and issuing turn.
    pub fn receive<M: NumericRemoveMutationSource>(mutation: RetainedCloneRef<'_, M>, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(fault()); }
        let demand = Self::receive_demand(); if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        let mark = progress(demand); let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(|| fault().with_retained_progress(mark))?;
        *output = Some(Self { mutation: mutation.reference_identity(), snapshot: snapshot.reference_identity(), issuer, phase: Phase::SourceBirth, source: None, decision: None, binding: None, inverse: None, closing: false, source_closing: false, decision_closing: false, inverse_closing: false });
        Ok(RetainedCloneStep::Complete(mark))
    }

    /// 🚦 Reports which port can advance without issuing any borrowed references.
    pub fn selecting(&self) -> bool { !self.closing && matches!(self.phase, Phase::SourceBirth | Phase::Select) }
    /// 🚦 Reports whether sparse decision staging can advance.
    pub fn deciding(&self) -> bool { !self.closing && matches!(self.phase, Phase::DecisionBirth | Phase::Decide | Phase::Bind) }
    /// 🚦 Reports that the caller may transfer the bound sparse decision.
    pub fn diff_ready(&self) -> bool { !self.closing && self.phase == Phase::AwaitDiff }
    /// 🚦 Reports whether admitted-diff inverse staging can advance.
    pub fn inverting(&self) -> bool { !self.closing && matches!(self.phase, Phase::InverseBirth | Phase::Invert) }
    /// 🚦 Reports completion of the typed inverse.
    pub fn inverse_ready(&self) -> bool { !self.closing && self.phase == Phase::Ready }
    /// 🚦 Reports the conservative source refusal.
    pub fn refused(&self) -> bool { !self.closing && self.phase == Phase::Refused }

    /// 📏 Quotes one bounded Store-source birth or source-proof action.
    pub fn selection_demand<M>(&self, maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing { return Err(fault()); }
        let (child, work) = match self.phase { Phase::SourceBirth => (StoreNumericRemovalSource::receive_demand(), 1), Phase::Select => self.source.as_ref().ok_or_else(fault)?.demand::<M>(maximum)?, _ => return Err(fault()) };
        parent_quote(child, work)
    }

    /// ⏭ Locates and proves the original numeric cell without cloning the Store snapshot.
    pub fn select<M: NumericRemoveMutationSource>(&mut self, mutation: RetainedCloneRef<'_, M>, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, maximum: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<StoreNumericRemovalPreparationStep> {
        run(effect, |effect| {
            self.check(mutation, snapshot, effect)?; let (demand, work) = self.selection_demand::<M>(maximum)?;
            if !admits(effect, demand, work)? || !effect.performed(1)? { return Ok(StoreNumericRemovalPreparationStep::Progress(Default::default())); }
            let base = progress(fixed(size_of::<Phase>()));
            let step = (|| -> Result<StoreNumericRemovalPreparationStep, ValueError> {
                Ok(match self.phase {
                    Phase::SourceBirth => { let step = StoreNumericRemovalSource::receive(mutation, snapshot, &mut self.source, effect)?; if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = Phase::Select; } StoreNumericRemovalPreparationStep::Progress(step.progress()) }
                    Phase::Select => match self.source.as_mut().ok_or_else(fault)?.advance(mutation, snapshot, maximum, effect).result? {
                        StoreNumericRemovalStep::Progress(p) => StoreNumericRemovalPreparationStep::Progress(p), StoreNumericRemovalStep::NeedWork(p,n) => StoreNumericRemovalPreparationStep::NeedWork(p,n),
                        StoreNumericRemovalStep::Ready(p) => { self.phase = Phase::DecisionBirth; StoreNumericRemovalPreparationStep::Progress(p) },
                        StoreNumericRemovalStep::Refused(p) => { self.phase = Phase::Refused; StoreNumericRemovalPreparationStep::Refused(p) }
                    }, _ => return Err(fault())
                })
            })().map_err(|error| combine(error, base))?;
            add_step(step, base)
        })
    }

    /// 📏 Quotes the original address, worksheet and node projections needed by later turns.
    pub fn projection_demand<M>() -> Result<(RetirementDemand, u64), ValueError> { StoreNumericRemovalSource::projection_demand::<M>(true) }

    /// 🌳 Reissues the proven original sources under their exact Store loans.
    pub fn project<'a, 'b, M: NumericRemoveMutationSource>(&self, mutation: RetainedCloneRef<'a, M>, snapshot: RetainedCloneRef<'b, XlsxSnapshot>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(NumericRemovalDecisionSources<'a, 'a, 'b, M>, RetainedCloneProgress)>> {
        if let Err(error) = self.check(mutation, snapshot, effect) { return RetainedWorkOutcome { result: Err(error), work: 0 }; }
        match self.source.as_ref() { Some(source) => source.project(mutation, snapshot, effect), None => RetainedWorkOutcome { result: Err(fault()), work: 0 } }
    }

    /// 📏 Quotes one decision birth, sparse staging or publication-binding transfer.
    pub fn decision_demand<M>(&self, sources: NumericRemovalDecisionSources<'_, '_, '_, M>, maximum: u64) -> Result<(RetirementDemand, u64), ValueError> {
        if self.mutation != sources.mutation.reference_identity() { return Err(fault()); }
        self.decision_quote_address(sources.address.get(), maximum)
    }

    /// 📏 Quotes a decision turn using only the original borrowed address.
    pub fn decision_quote_address(&self, address: &XlsxCellAddress, maximum: u64) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing { return Err(fault()); }
        let (child, work) = match self.phase {
            Phase::DecisionBirth => (NumericRemovalDecision::receive_demand(), NumericRemovalDecision::receive_work()),
            Phase::Decide => self.decision.as_ref().ok_or_else(fault)?.quote_address(address, maximum)?,
            Phase::Bind => (fixed(2 * size_of::<Option<NumericRemovalDiffBinding>>()), 1), _ => return Err(fault()),
        }; parent_quote(child, work)
    }

    /// 🧩 Publishes the exact sparse diff in the caller's resident output slot.
    /// The caller retains responsibility for retiring any output left there on cancellation.
    pub fn decide<M: NumericRemoveMutationSource>(&mut self, sources: NumericRemovalDecisionSources<'_, '_, '_, M>, output: &mut Option<XlsxDiff>, maximum: u64, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<StoreNumericRemovalPreparationStep> {
        run(effect, |effect| {
            let (demand, work) = self.decision_demand(sources, maximum)?;
            if !admits(effect, demand, work)? || !effect.performed(1)? { return Ok(StoreNumericRemovalPreparationStep::Progress(Default::default())); }
            let base = progress(fixed(size_of::<Phase>())); if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault().with_retained_progress(base)); }
            let proof = self.source.as_ref().and_then(StoreNumericRemovalSource::proof).ok_or_else(|| fault().with_retained_progress(base))?;
            let step = (|| -> Result<StoreNumericRemovalPreparationStep, ValueError> {
                Ok(match self.phase {
                    Phase::DecisionBirth => { let step = NumericRemovalDecision::receive(proof, sources, output, &mut self.decision, effect)?; if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = Phase::Decide; } StoreNumericRemovalPreparationStep::Progress(step.progress()) }
                    Phase::Decide => { let child = self.decision.as_mut().ok_or_else(fault)?; let step = child.advance(proof, sources, output, maximum, effect).result?; if child.published(output) { self.phase = Phase::Bind; } StoreNumericRemovalPreparationStep::Progress(step.progress()) }
                    Phase::Bind => { let step = self.decision.as_mut().ok_or_else(fault)?.take_binding(output, &mut self.binding, effect)?; if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = Phase::AwaitDiff; StoreNumericRemovalPreparationStep::DiffReady(step.progress()) } else { StoreNumericRemovalPreparationStep::Progress(step.progress()) } }
                    _ => return Err(fault())
                })
            })().map_err(|error| combine(error, base))?; add_step(step, base)
        })
    }

    /// 📥 Opens the admitted-diff phase after the caller transfers the decision.
    /// The inverse revision checks the exact Store-issued allocation before staging.
    pub fn admit_diff(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.closing || self.phase != Phase::AwaitDiff { return Err(fault()); }
        let demand = fixed(size_of::<Phase>()); if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        let mark = progress(demand); if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault().with_retained_progress(mark)); }
        self.phase = Phase::InverseBirth; Ok(RetainedCloneStep::Complete(mark))
    }

    /// 📏 Quotes one admitted-diff inverse birth, revision or typed staging turn.
    pub fn inverse_demand<M>(&self, sources: NumericRemovalSources<'_, '_, '_, '_, M>, maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.mutation != sources.mutation.reference_identity() { return Err(fault()); }
        self.inverse_quote_address(sources.address.get(), maximum)
    }

    /// 📏 Quotes an inverse turn using only the original borrowed address.
    pub fn inverse_quote_address(&self, address: &XlsxCellAddress, maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing { return Err(fault()); }
        let (child, work) = match self.phase { Phase::InverseBirth => (NumericRemovalInversePreparation::<T>::receive_demand(), 1), Phase::Invert => self.inverse.as_ref().ok_or_else(fault)?.quote_address(address, maximum)?, _ => return Err(fault()) }; parent_quote(child, work)
    }

    /// ↩️ Builds a typed inverse only from the same Store-issued diff and proven numeric vacancy.
    pub fn invert<M: NumericRemoveMutationSource>(&mut self, sources: NumericRemovalSources<'_, '_, '_, '_, M>, frames: &mut [RevisionTreeFrame], maximum: usize, output: &mut Option<Vec<T>>, effect: &mut RetainedAllocationEffect<'_>, construct: impl FnOnce(XlsxCellVacancyAddress, XlsxCellValue) -> T) -> RetainedWorkOutcome<StoreNumericRemovalPreparationStep> {
        run(effect, |effect| {
            let (demand, work) = self.inverse_demand(sources, maximum)?;
            if !admits(effect, demand, work)? || !effect.performed(1)? { return Ok(StoreNumericRemovalPreparationStep::Progress(Default::default())); }
            let base = progress(fixed(size_of::<Phase>())); if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault().with_retained_progress(base)); }
            let proof = self.source.as_ref().and_then(StoreNumericRemovalSource::proof).ok_or_else(|| fault().with_retained_progress(base))?;
            let binding = self.binding.as_ref().ok_or_else(|| fault().with_retained_progress(base))?;
            let step = (|| -> Result<StoreNumericRemovalPreparationStep, ValueError> {
                Ok(match self.phase {
                    Phase::InverseBirth => { let step = NumericRemovalInversePreparation::receive(sources, &mut self.inverse, effect)?; if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = Phase::Invert; } StoreNumericRemovalPreparationStep::Progress(step.progress()) }
                    Phase::Invert => match self.inverse.as_mut().ok_or_else(fault)?.advance(proof, binding, sources, frames, maximum, output, effect, construct).result? {
                        NumericRemovalInverseStep::Progress(p) => StoreNumericRemovalPreparationStep::Progress(p), NumericRemovalInverseStep::NeedWork(p,n) => StoreNumericRemovalPreparationStep::NeedWork(p,n), NumericRemovalInverseStep::NeedFrames(p,n) => StoreNumericRemovalPreparationStep::NeedFrames(p,n),
                        NumericRemovalInverseStep::Ready(p) => { self.phase = Phase::Ready; StoreNumericRemovalPreparationStep::Ready(p) }
                    }, _ => return Err(fault())
                })
            })().map_err(|error| combine(error, base))?; add_step(step, base)
        })
    }

    /// 🛑 Seals all stages before their paid original-issuer close.
    pub fn begin_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.closing { return Err(fault()); } let demand = fixed(size_of::<bool>());
        if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        let mark = progress(demand); if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault().with_retained_progress(mark)); }
        self.closing = true; Ok(RetainedCloneStep::Complete(mark))
    }

    /// 📏 Quotes one child seal, child return or final metadata retirement.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if let Some(inverse) = self.inverse.as_ref() { return Ok(if !self.inverse_closing { fixed(size_of::<bool>() * 2) } else if inverse.terminal_is_empty() { NumericRemovalInversePreparation::<T>::receive_demand() } else { inverse.close_demand() }); }
        if let Some(decision) = self.decision.as_ref() { return Ok(if !self.decision_closing { fixed(size_of::<bool>() * 2) } else if decision.terminal_is_empty() { NumericRemovalDecision::receive_demand() } else { decision.close_demand() }); }
        if self.binding.is_some() { return Ok(NumericRemovalDiffBinding::demand()); }
        if let Some(source) = self.source.as_ref() { return if !self.source_closing { Ok(fixed(size_of::<bool>() * 2)) } else if source.terminal_is_empty() { Ok(StoreNumericRemovalSource::receive_demand()) } else { source.close_demand() }; }
        Ok(fixed(size_of::<Self>()))
    }

    /// ♻ Returns one resident child or allocation; externally transferred outputs remain caller-owned.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        run(effect, |effect| {
            if !self.closing { return Err(fault()); } if self.phase == Phase::Closed { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let demand = self.close_demand()?; if !admits(effect, demand, 1)? { return Ok(pending()); } if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
            if let Some(child) = self.inverse.as_mut() {
                if !self.inverse_closing { let step = child.begin_close(effect)?; let mut mark=step.progress(); if matches!(step, RetainedCloneStep::Complete(_)) { self.inverse_closing=true; mark.copied_bytes+=size_of::<bool>(); } return Ok(RetainedCloneStep::Progress(mark)); }
                if !child.terminal_is_empty() { return child.close(effect).result.map(|step| RetainedCloneStep::Progress(step.progress())); }
                return NumericRemovalInversePreparation::retire(&mut self.inverse, effect).map(|step| RetainedCloneStep::Progress(step.progress()));
            }
            if let Some(child) = self.decision.as_mut() {
                if !self.decision_closing { let step=child.begin_close(effect)?; let mut mark=step.progress(); if matches!(step, RetainedCloneStep::Complete(_)) { self.decision_closing=true; mark.copied_bytes+=size_of::<bool>(); } return Ok(RetainedCloneStep::Progress(mark)); }
                if !child.terminal_is_empty() { return child.close(effect).map(|step| RetainedCloneStep::Progress(step.progress())); }
                return NumericRemovalDecision::retire(&mut self.decision, effect).map(|step| RetainedCloneStep::Progress(step.progress()));
            }
            if self.binding.is_some() { return NumericRemovalDiffBinding::retire(&mut self.binding, effect).map(|step| RetainedCloneStep::Progress(step.progress())); }
            if let Some(child) = self.source.as_mut() {
                if !self.source_closing { let step=child.begin_close(effect)?; let mut mark=step.progress(); if matches!(step, RetainedCloneStep::Complete(_)) { self.source_closing=true; mark.copied_bytes+=size_of::<bool>(); } return Ok(RetainedCloneStep::Progress(mark)); }
                if !child.terminal_is_empty() { return child.close(effect).result.map(|step| RetainedCloneStep::Progress(step.progress())); }
                return StoreNumericRemovalSource::retire(&mut self.source, effect).map(|step| RetainedCloneStep::Progress(step.progress()));
            }
            if !effect.performed(1)? { return Err(fault()); } self.phase = Phase::Closed; Ok(RetainedCloneStep::Complete(progress(demand)))
        })
    }

    /// ✅ Reports that every resident child has been paid back.
    pub fn terminal_is_empty(&self) -> bool { self.phase == Phase::Closed }

    /// ♻ Returns the empty preparation under its original Store issuer.
    pub fn retire(output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(owner) = output.as_ref() else { return Ok(RetainedCloneStep::Complete(Default::default())); }; let demand=Self::receive_demand();
        if !admits(effect,demand,1)? || !effect.performed(1)? { return Ok(pending()); }
        if !owner.terminal_is_empty() || effect.work_source_turn().map(|turn| turn.issuer())!=Some(owner.issuer) { return Err(fault().with_retained_progress(progress(demand))); }
        *output=None; Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    fn check<M>(&self, mutation: RetainedCloneRef<'_, M>, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if self.closing || self.mutation != mutation.reference_identity() || self.snapshot != snapshot.reference_identity() || effect.work_source_turn().map(|turn| turn.issuer())!=Some(self.issuer) { return Err(fault()); } Ok(())
    }
}
impl<T> Drop for StoreNumericRemovalPreparation<T> { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "numeric removal preparation requires paid retirement"); } }
fn parent_quote(mut child: RetirementDemand, work:u64) -> Result<(RetirementDemand,u64),ValueError> { child.copy_bytes=child.copy_bytes.checked_add(size_of::<Phase>()).ok_or_else(fault)?; Ok((child,work.checked_add(1).ok_or_else(fault)?)) }
fn add_step(step:StoreNumericRemovalPreparationStep,mark:RetainedCloneProgress)->Result<StoreNumericRemovalPreparationStep,ValueError>{ Ok(match step { StoreNumericRemovalPreparationStep::Progress(p)=>StoreNumericRemovalPreparationStep::Progress(mark.checked_add(p)?), StoreNumericRemovalPreparationStep::NeedWork(p,n)=>StoreNumericRemovalPreparationStep::NeedWork(mark.checked_add(p)?,n), StoreNumericRemovalPreparationStep::NeedFrames(p,n)=>StoreNumericRemovalPreparationStep::NeedFrames(mark.checked_add(p)?,n), StoreNumericRemovalPreparationStep::DiffReady(p)=>StoreNumericRemovalPreparationStep::DiffReady(mark.checked_add(p)?), StoreNumericRemovalPreparationStep::Ready(p)=>StoreNumericRemovalPreparationStep::Ready(mark.checked_add(p)?), StoreNumericRemovalPreparationStep::Refused(p)=>StoreNumericRemovalPreparationStep::Refused(mark.checked_add(p)?) }) }
fn combine(error:ValueError,mark:RetainedCloneProgress)->ValueError { let total=mark.saturating_add(error.retained_progress()); error.with_retained_progress(total) }
fn run<T>(effect:&mut RetainedAllocationEffect<'_>,f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<T,ValueError>)->RetainedWorkOutcome<T>{let before=effect.performed_work();let result=f(effect);RetainedWorkOutcome{result,work:effect.performed_work()-before}}
fn admits(effect:&RetainedAllocationEffect<'_>,demand:RetirementDemand,work:u64)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),demand)&&effect.remaining_work_units()?>=work)}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn progress(demand:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}}
fn pending()->RetainedCloneStep{RetainedCloneStep::Progress(Default::default())}
fn fault()->ValueError{ValueError::invariant("numeric removal preparation changed its source, handoff or issuer")}
