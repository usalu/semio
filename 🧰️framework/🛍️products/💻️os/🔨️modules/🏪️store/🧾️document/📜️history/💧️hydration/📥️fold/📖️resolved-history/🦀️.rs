//! 📖️ Reads the applied edit frontier of a decoded persisted document under its original Source.

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

use super::{fold_receiving_quote, fold_step_quote, fold_quote_verdict, FoldJob, FoldQuoteVerdict, OriginalReceivingPrimary};
use semio_framework_dsl_record::receiving::OwnedSlot;
use semio_framework_job::{
    close_original_effect_step, OriginalNativeReceivingOutcome, OriginalNativeRetirement,
    OriginalSourceBinding, OriginalTurnFailure, OriginalTurnPrimary, StepContext,
};
use semio_framework_value::{
    RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep,
    RetainedWorkOutcome, RetainedWorkPoll, ValueError,
};
use semio_framework_value_native_owned::native_decoding::{
    NativeConstructionStepFailure, NativeConstructionStepOutcome, NativeDecodeControl,
};
use semio_os_spr::{history::RetainedHistoryFold, HistoryLog, HistoryShape, ProtocolError};
use std::{mem::size_of_val, sync::Arc};

/// 📚️ Folds one immutable document log without hydrating its application snapshot.
#[derive(Default)]
pub struct OriginalDocumentHistoryFold {
    source: Option<(OriginalSourceBinding, usize)>,
    job: Option<FoldJob>,
    output: OwnedSlot<RetainedHistoryFold>,
    rejection: OwnedSlot<ProtocolError>,
    applied_transferred: bool,
}

impl OriginalDocumentHistoryFold {
    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.source.is_some_and(|(source, _)| !source.matches(cx)) {
            return Err(ValueError::invariant("document history fold changed its original Source").into());
        }
        Ok(())
    }

    /// 📥️ Advances the original fold, including the paid output or rejection handoff.
    pub fn advance(&mut self, history: &Arc<HistoryLog>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        let history_identity = Arc::as_ptr(history) as usize;
        if self.source.is_some_and(|(_, original)| original != history_identity) {
            return Err(ValueError::invariant("document history fold changed its retained History").into());
        }
        if self.output.value.is_some() || self.rejection.value.is_some() {
            return Ok(true);
        }
        if let Some(job) = self.job.as_mut() {
            let Some((body, items, grant, work)) = fold_step_quote(cx, job)? else { return Ok(false) };
            receive(cx, (grant, work), |native| {
                if job.original_rejection_ready() {
                    finish(job.take_original_rejection(&mut self.rejection.value, native))
                } else if job.original_output_ready() {
                    finish(job.take_original_output(&mut self.output.value, native))
                } else {
                    finish(job.step_original(native, body, items))
                }
            })?;
        } else {
            let mut runner = Some(|control| {
                let source = Arc::clone(history);
                async move { source.fold_controlled(HistoryShape::Document, &control).await }
            });
            let demand = FoldJob::original_birth_demand(runner.as_ref().unwrap())?;
            let Some(quote) = fold_receiving_quote(cx, demand, 1, 1, 1)? else { return Ok(false) };
            let source = OriginalSourceBinding::borrow(cx);
            let result = receive(cx, quote, |native| finish(FoldJob::admit_original(&mut runner, &mut self.job, native)));
            if self.job.is_some() {
                self.source = Some((source, history_identity));
            }
            result?;
        }
        Ok(self.output.value.is_some() || self.rejection.value.is_some())
    }

    /// 🔍️ Borrows the exact applied edit IDs from the settled output on the same Source.
    pub fn applied(&self, cx: &StepContext<'_>) -> Result<Option<&[String]>, OriginalTurnFailure> {
        self.validate(cx)?;
        Ok(self.output.value.as_ref().filter(|_| !self.applied_transferred).map(|(fold, ..)| fold.applied.as_slice()))
    }

    /// 📤️ Transfers applied IDs once without copying their retained strings or backing.
    pub fn take_applied(&mut self, cx: &mut StepContext<'_>, output: &mut Option<Vec<String>>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.applied_transferred || output.is_some() {
            return Err(ValueError::invariant("document history requires one empty applied edit recipient").into());
        }
        let Some((fold, ..)) = self.output.value.as_mut() else { return Ok(false) };
        let copied_bytes = size_of_val(&fold.applied) + size_of_val(output) + size_of_val(&self.applied_transferred);
        let demand = semio_framework_value::RetirementDemand { copy_bytes: copied_bytes, depth: 1, ..Default::default() };
        if cx.should_yield() || cx.is_cancelled() || !cx.admit_work_step(demand)? {
            return Ok(false);
        }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        *output = Some(std::mem::take(&mut fold.applied));
        self.applied_transferred = true;
        Ok(true)
    }

    /// 🚧️ Signals a transferred protocol refusal, whose owner remains live until paid close.
    pub fn rejected(&self, cx: &StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        Ok(self.rejection.value.is_some())
    }

    fn close_job(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let grant = cx.retained_grant();
        let remaining_work = cx.fuel_remaining();
        let handoff_bytes = size_of_val(&self.job);
        let job = self.job.as_mut().unwrap();
        if job.original_rejection_ready() {
            let turn = cx.with_native_retirement(|native| Ok(job.take_original_rejection_retiring(
                &mut self.rejection.value, native, grant, remaining_work,
            )))?;
            let result = turn.result.map_err(|error| {
                let progress = error.retained_progress();
                (progress, OriginalTurnPrimary::Receiving(error).into())
            });
            settle_close(cx, turn.work, result)?;
        } else if job.terminal_is_empty() {
            let need = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: handoff_bytes, maximum_depth: 1, ..Default::default() };
            let (issued, issued_fuel) = cx.original_turn_ceiling();
            let (ceiling, ceiling_fuel) = if issued.maximum_depth == 0 { (grant, remaining_work) } else { (issued, issued_fuel) };
            match fold_quote_verdict(need, 1, 1, 1, grant, remaining_work, ceiling, ceiling_fuel) {
                FoldQuoteVerdict::Funded => {
                    self.job.take();
                    cx.consume_fuel(1);
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: handoff_bytes, ..Default::default() })?;
                }
                FoldQuoteVerdict::Wait => {}
                FoldQuoteVerdict::Unfundable(axis) => return Err(axis.error().into()),
            }
        } else {
            let demand = job.next_original_close_demand(grant.maximum_copy_bytes)?;
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
                return Ok(());
            }
            let Some((poll, performed)) = cx.with_original_effect(grant, |cx, effect| {
                cx.with_native_retirement(|native| Ok(job.close_original(native, grant.maximum_copy_bytes, effect)))
            })? else { return Ok(()) };
            let RetainedWorkOutcome { work, result } = match poll? {
                RetainedWorkPoll::Complete(turn) => turn,
                RetainedWorkPoll::Pending { work } => RetainedWorkOutcome { work, result: Ok(RetainedCloneStep::Progress(Default::default())) },
            };
            let result = result.map(|step| step.progress()).map_err(|error| (error.retained_progress(), error.into()));
            settle_close(cx, work.max(performed), result)?;
        }
        Ok(())
    }
}

impl OriginalNativeRetirement for OriginalDocumentHistoryFold {
    fn close_on_source(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        cx.with_original_retirement(|cx| {
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 {
                return Ok(self.terminal_is_empty());
            }
            let body = cx.retained_grant().maximum_copy_bytes;
            if self.job.is_some() {
                self.close_job(cx)?;
            } else if !self.output.terminal_is_empty() {
                close_original_effect_step(cx, self.output.close_demands(body)?, |effect| {
                    self.output.close_step(effect).map(RetainedCloneStep::Progress)
                })?;
            } else if !self.rejection.terminal_is_empty() {
                close_original_effect_step(cx, self.rejection.close_demands(body)?, |effect| {
                    self.rejection.close_step(effect).map(RetainedCloneStep::Progress)
                })?;
            }
            Ok(self.terminal_is_empty())
        })
    }

    fn terminal_is_empty(&self) -> bool {
        self.job.is_none() && self.output.terminal_is_empty() && self.rejection.terminal_is_empty()
    }
}

fn finish<T>(turn: NativeConstructionStepOutcome<T, OriginalReceivingPrimary>) -> Result<(), OriginalTurnFailure> {
    let primary = turn.result.and_then(Result::err);
    if primary.is_some() || turn.receipt_refusal.is_some() {
        return Err(NativeConstructionStepFailure { primary, receipt_refusal: turn.receipt_refusal, progress: turn.progress }.into());
    }
    Ok(())
}

fn receive(
    cx: &mut StepContext<'_>,
    quote: (RetainedCloneGrant, u64),
    step: impl FnOnce(&mut NativeDecodeControl<'_>) -> Result<(), OriginalTurnFailure>,
) -> Result<(), OriginalTurnFailure> {
    let mut scope: Option<OriginalNativeReceivingOutcome> = None;
    let mut child = Ok(());
    let admission = cx.with_native_receiving_exact(&mut scope, quote, |native, _| {
        child = step(native);
        Ok(())
    });
    let settlement = if scope.is_some() { cx.settle_receiving_scope() } else { Ok(()) };
    let result = admission.and_then(|admitted| match scope {
        Some(scope) if scope.source_refusal.is_some() || scope.call.is_err() => Err(OriginalTurnPrimary::NativeSource(scope).into()),
        None if admitted => Err(ValueError::invariant("history fold receiving scope vanished").into()),
        _ => Ok(()),
    }).and(child);
    match (result, settlement) {
        (Err(mut cause), receipt) => {
            if let Err(error) = receipt { cause.receipt_refusal.get_or_insert(error); }
            Err(cause)
        }
        (Ok(()), receipt) => receipt.map_err(Into::into),
    }
}

fn settle_close(
    cx: &mut StepContext<'_>,
    work: u128,
    result: Result<RetainedCloneProgress, (RetainedCloneProgress, OriginalTurnFailure)>,
) -> Result<(), OriginalTurnFailure> {
    let progress = match &result { Ok(progress) | Err((progress, _)) => *progress };
    cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
    let receipt = cx.consume_retained(progress);
    match result {
        Ok(_) => receipt.map_err(Into::into),
        Err((_, mut cause)) => {
            cause.effects = progress;
            cause.receipt_refusal = receipt.err();
            Err(cause)
        }
    }
}
