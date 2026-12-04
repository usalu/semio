//! 🧳 Store preparation for a vacant numeric SpreadsheetML cell.

use semio_framework_replication_mutation::Mutation;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff, snapshot::XlsxSnapshot};
use semio_s_artifact_stdio_xlsx_base_retained_insert::{ScalarInverseParts, ScalarInverseRevision, ScalarNumericInverseSources, ScalarNumericMutationSource, ScalarNumericPreparation};
use semio_framework_replication_retained::retained::{Done as RetainedDone, Flight as RetainedFlight, Reply as RetainedReply, RetainedMutationCloseContext, RetainedMutationDecision, RetainedMutationPreparation, conclude as retained_conclude, polled as retained_polled};
use semio_framework_value::{OriginalRetirementCloseLoan, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, RetirementPollExit, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_retained_inverse::ScalarInverseCustody;
use std::mem::{ManuallyDrop, size_of};

type Source<'a> = RetainedCloneRef<'a, XlsxSnapshot>;
type Draft<'a, M> = RetainedCloneRef<'a, M>;
type Patch<'a> = RetainedCloneRef<'a, XlsxDiff>;
type Close<'a, M> = RetainedMutationCloseContext<'a, M>;
#[derive(Clone, Copy)]
enum CloseStep { Inverse, BeginSource, Source, Done }

/// ↩️ Constructs the typed inverse for the canonical insertion in the originating vocabulary.
pub trait NumericInsertionInverse: Mutation<XlsxSnapshot, Diff = XlsxDiff> + ScalarNumericMutationSource + Send + Sync + Sized + 'static {
    fn numeric_inverse_frame_demand() -> RetirementDemand;

    fn frame_numeric_insertion_inverse(
        revision: &ScalarInverseRevision, sources: &ScalarNumericInverseSources<'_, '_, '_>,
        parts: &mut ScalarInverseParts<Self>, output: &mut Option<Vec<Self>>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError>;
}

/// 🧮 Owns the exact numeric diff and its inverse until Store takes each output or retires it.
pub struct RetainedNumericInsert<M: NumericInsertionInverse> {
    source: Option<ScalarNumericPreparation>,
    diff: ManuallyDrop<Option<XlsxDiff>>,
    inverse: ScalarInverseCustody<M>,
    flight: RetainedFlight,
    closing: bool,
}

impl<M: NumericInsertionInverse> RetainedNumericInsert<M> {
    fn decision(&self, draft: Draft<'_, M>, source: Source<'_>) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing { return Err(fault()); }
        match &self.source {
            Some(owner) => owner.next_demand(draft, source, &self.diff),
            None => Ok((ScalarNumericPreparation::receive_demand(), 1)),
        }
    }

    fn inverse_quote(&self, draft: Draft<'_, M>) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing || self.diff.is_some() || self.source.is_none() { return Err(fault()); }
        self.inverse.drive.demand(draft, M::numeric_inverse_frame_demand())
    }

    fn close_step(&self) -> CloseStep {
        if !self.inverse.terminal_is_empty() { return CloseStep::Inverse; }
        if let Some(owner) = self.source.as_ref().filter(|owner| !owner.terminal_is_empty()) {
            return if owner.close_started() { CloseStep::Source } else { CloseStep::BeginSource };
        }
        CloseStep::Done
    }

    fn close_quote(&self, context: Close<'_, M>, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.closing { return Err(fault()); }
        Ok(match self.close_step() {
            CloseStep::Inverse => self.inverse.close_quote(context.mutations, body)?,
            CloseStep::BeginSource => (ScalarNumericPreparation::begin_close_demand(), 1),
            CloseStep::Source => self.source.as_ref().ok_or_else(fault)?.close_demand(&self.diff, body)?,
            CloseStep::Done => (RetirementDemand::default(), 0),
        })
    }

    fn source_closing(&self) -> Option<&ScalarNumericPreparation> {
        if !self.closing || !matches!(self.close_step(), CloseStep::Source) { return None; }
        self.source.as_ref()
    }
}

impl<M: NumericInsertionInverse> RetainedMutationPreparation<XlsxSnapshot, M> for RetainedNumericInsert<M> {
    fn new() -> Self {
        Self {
            source: None, diff: ManuallyDrop::new(None), inverse: Default::default(),
            flight: Default::default(), closing: false,
        }
    }

    fn birth_work() -> Result<u64, ValueError> { Ok(1) }

    fn decision_demand(&self, draft: Draft<'_, M>, source: Source<'_>, _: usize, _: u64) -> Result<RetirementDemand, ValueError> {
        Ok(self.decision(draft, source)?.0)
    }
    fn decision_work_demand(&self, draft: Draft<'_, M>, source: Source<'_>, _: usize, maximum: u64) -> Result<u64, ValueError> {
        let work = self.decision(draft, source)?.1;
        Ok(if work <= maximum { work } else { 0 })
    }
    fn decide_reply<'r>(&mut self, draft: Draft<'_, M>, source: Source<'_>, _: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>, reply: RetainedReply<'r>, recover: bool) -> Result<RetainedDone<'r>, ValueError> {
        if recover { return Err(fault()); }
        let (grant, work) = self.decision(draft, source)?;
        if work > maximum || !admits(effect, grant, work)? { return Ok(reply.complete(Ok(pending()))); }
        let result = if let Some(owner) = self.source.as_mut() {
            owner.advance(draft, source, &mut self.diff, effect).result
        } else {
            ScalarNumericPreparation::receive(draft, source, &mut self.source, effect).map(|step| RetainedCloneStep::Progress(step.progress()))
        };
        Ok(reply.complete(result.map_err(Into::into)))
    }

    fn take_decision(&mut self) -> RetainedMutationDecision<XlsxDiff> {
        assert!(!self.closing && self.source.as_ref().is_some_and(|owner| owner.published(&self.diff)));
        RetainedMutationDecision::Admitted(self.diff.take().expect("published numeric diff"), Vec::new())
    }

    fn inverse_demand(&self, draft: Draft<'_, M>, _: Source<'_>, _: Patch<'_>, _: usize, _: u64) -> Result<RetirementDemand, ValueError> {
        Ok(self.inverse_quote(draft)?.0)
    }
    fn inverse_work_demand(&self, draft: Draft<'_, M>, _: Source<'_>, _: Patch<'_>, _: usize, maximum: u64) -> Result<u64, ValueError> {
        let work = self.inverse_quote(draft)?.1;
        Ok(if work <= maximum { work } else { 0 })
    }
    fn inverse_reply<'r>(&mut self, draft: Draft<'_, M>, source: Source<'_>, diff: Patch<'_>, _: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>, reply: RetainedReply<'r>, recover: bool) -> Result<RetainedDone<'r>, ValueError> {
        if recover { return Err(fault()); }
        let (grant, work) = self.inverse_quote(draft)?;
        if work > maximum || !admits(effect, grant, work)? { return Ok(reply.complete(Ok(pending()))); }
        let rows = &mut self.inverse.rows;
        let result = self.inverse.drive.advance(self.source.as_ref().ok_or_else(fault)?, draft, source, diff, M::numeric_inverse_frame_demand(), effect,
            |revision, inputs, parts, effect| M::frame_numeric_insertion_inverse(revision, inputs, parts, rows, effect),
        ).result;
        Ok(reply.complete(result.map_err(Into::into)))
    }

    fn take_inverse(&mut self) -> Vec<M> {
        assert!(!self.closing && self.inverse.drive.ready());
        self.inverse.rows.take().expect("published numeric inverse")
    }

    fn begin_close(&mut self) { self.closing = true; }
    fn close_started(&self) -> bool { self.closing }
    fn begin_close_demand(&self) -> RetirementDemand {
        if self.closing { RetirementDemand::default() } else { fixed(size_of::<bool>()) }
    }
    fn begin_close_work_demand(&self) -> u64 { u64::from(!self.closing) }
    fn begin_close_paid(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, ValueError> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = self.begin_close_demand();
            if self.closing || !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(Default::default()); }
            self.begin_close();
            Ok(receipt(demand))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn close_demand(&self, context: Close<'_, M>, body: usize) -> Result<RetirementDemand, ValueError> {
        Ok(self.close_quote(context, body)?.0)
    }
    fn close_work_demand(&self, context: Close<'_, M>, body: usize) -> Result<u64, ValueError> {
        Ok(self.close_quote(context, body)?.1)
    }
    fn requires_original_birth(&self) -> bool { self.inverse.requires_original_birth() || self.source_closing().is_some_and(ScalarNumericPreparation::requires_original_birth) }
    fn requires_original_control(&self) -> bool { self.inverse.requires_original_control() || self.source_closing().is_some_and(ScalarNumericPreparation::requires_original_control) }
    fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        if self.inverse.requires_original_birth() {
            self.inverse.close_original_birth_step(original, grant)
        } else if self.requires_original_birth() {
            self.source.as_mut().expect("numeric source selected for original Birth").close_original_birth_step(original, grant)
        } else {
            semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(fault().into()), work: 0 })
        }
    }
    fn close_reply<'r>(&mut self, context: Close<'_, M>, original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: RetainedReply<'r>, recover: bool) -> Result<RetainedDone<'r>, ValueError> {
        if !self.closing { return Err(fault()); }
        let step = self.close_step();
        if matches!(step, CloseStep::Source) {
            return self.source.as_mut().ok_or_else(fault)?.close_into(&mut self.diff, original, body, effect, reply, recover);
        }
        if original.is_some() && !matches!(step, CloseStep::Inverse) { return Err(fault()); }
        let before = effect.performed_work();
        let mut work = 0;
        let result = (|| -> Result<RetainedCloneStep, RetirementPollExit> {
            if matches!(step, CloseStep::Inverse) {
                let progress = retained_polled(&mut self.flight, effect, recover, 1, body, &mut work,
                    |effect| self.inverse.close_step(context.mutations, original, body, effect, recover),
                )??.progress();
                return Ok(if self.terminal_is_empty() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) });
            }
            if recover { return Err(fault().into()); }
            let (demand, needed) = self.close_quote(context, body)?;
            if !admits(effect, demand, needed)? { return Ok(pending()); }
            let progress = match step {
                CloseStep::BeginSource => self.source.as_mut().ok_or_else(fault)?.begin_close(effect)?.progress(),
                CloseStep::Done => return Ok(RetainedCloneStep::Complete(Default::default())),
                CloseStep::Source | CloseStep::Inverse => return Err(fault().into()),
            };
            work = effect.performed_work() - before;
            Ok(RetainedCloneStep::Progress(progress))
        })();
        retained_conclude(effect, before, result, work, |step| step.progress(), reply)
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && matches!(self.close_step(), CloseStep::Done) && self.diff.is_none() && self.flight.idle()
    }
}

fn admits(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work)
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn receipt(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}
fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
impl<M: NumericInsertionInverse> Drop for RetainedNumericInsert<M> {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "numeric Store preparation requires paid retirement");
    }
}

fn fault() -> ValueError { ValueError::invariant("numeric XLSX Store preparation phase or owner changed") }
