//! 📨 Staged owner for the actual typed XLSX array-create command.
use std::mem::size_of;
use semio_framework_job::{close_original_retained_step, close_original_source_effect_step, InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
use store::os_store::snapshot_read::{artifact_retirement_admit_owned, artifact_retirement_box_close_step, artifact_retirement_box_demands, artifact_retirement_owned_birth_demands};
use super::XlsxEditorCommand;
use super::array_field_cursor::{ArrayFieldsCursor, Failure, Grant, ValidatedArrayFields};

type Command = SnapshotEditingCommand<XlsxEditorCommand>;
fn demand(copy: usize) -> RetirementDemand { RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() } }
fn grant(quote: Grant) -> RetirementDemand { RetirementDemand { copy_bytes: quote.copy, capacity_bytes: quote.capacity, release_bytes: quote.release, depth: 1 } }
fn may_step(cx: &StepContext<'_>, quote: RetirementDemand, work: usize) -> bool {
    !cx.is_cancelled() && !cx.should_yield() && cx.fuel_remaining() >= work as u64 && cx.retained_work_can_enter(quote)
}
fn settle(cx: &mut StepContext<'_>, progress: RetainedCloneProgress) -> Result<(), OriginalTurnFailure> {
    if let Err(receipt) = cx.consume_retained(progress) {
        let error = ValueError::literal(ValueRefusalKind::InvariantViolated, "xlsx input effects exceeded their grant").with_retained_progress(progress);
        let mut failure = OriginalTurnFailure::from(error); failure.receipt_refusal = Some(receipt); return Err(failure);
    }
    Ok(())
}
/// 🚦 An authored refusal preserves the cold range-before-formula precedence.
pub enum InputTurn { Waiting, Advanced, InvalidRange, InvalidFormula, Validated }
/// 🧳 Retains each original string until transferred or framework-retired.
#[derive(Default)]
pub struct TypedArrayInput {
    sheet: Option<String>, range: Option<String>, value: Option<String>, cursor: ArrayFieldsCursor,
    receiving: bool, ready: bool, done: bool, sealed: bool, binding: Option<OriginalSourceBinding>, text: Option<String>, active: Option<Box<dyn ErasedSnapshotRetirement>>,
}
impl TypedArrayInput {
    /// 📏 Quotes movement of all three original String headers and owner slots.
    pub fn receive_demand() -> RetirementDemand { demand(6 * size_of::<String>() + 3 * size_of::<Option<String>>() + size_of::<bool>() + size_of::<Option<OriginalSourceBinding>>()) }
    /// 📥 Implements the typed receive_original_command transfer without copying input bodies.
    pub fn receive_original_command(&mut self, command: &mut Command, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "xlsx input receiving cancelled").into()); }
        if self.receiving {
            if self.binding.is_none_or(|binding| !binding.matches(cx)) { return Err(ValueError::invariant("xlsx typed input source changed").into()); }
            return Ok(true);
        }
        if self.sealed || self.sheet.is_some() || self.range.is_some() || self.value.is_some() { return Err(ValueError::invariant("xlsx typed input destination is occupied").into()); }
        let Command::Native(XlsxEditorCommand::CreateArrayFormula { sheet_name, range, value }) = command else { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "xlsx input is not array creation").into()) };
        let quote = Self::receive_demand(); if !may_step(cx, quote, 1) { return Ok(false); }
        settle(cx, RetainedCloneProgress { copied_items: 1, copied_bytes: quote.copy_bytes, ..Default::default() })?; cx.consume_fuel(1);
        self.sheet = Some(std::mem::take(sheet_name)); self.range = Some(std::mem::take(range)); self.value = Some(std::mem::take(value)); self.receiving = true; self.binding = Some(OriginalSourceBinding::borrow(cx));
        Ok(true)
    }
    /// 📏 Quotes one cursor step or the final sheet/formula owner transfer.
    pub fn work_demand(&self) -> Result<RetirementDemand, ValueError> {
        if !self.receiving || self.sealed || self.done { return Err(ValueError::invariant("xlsx typed input is unavailable")); }
        let value = self.value.as_deref().ok_or_else(|| ValueError::invariant("xlsx original formula owner missing"))?;
        let mut quote = if self.ready { grant(ArrayFieldsCursor::take_prefix_demand()) } else { grant(self.cursor.demand(value)) };
        quote.copy_bytes = quote.copy_bytes.checked_add(2 * size_of::<bool>()).ok_or_else(|| ValueError::invariant("xlsx input quote overflow"))?;
        Ok(quote)
    }
    /// ⏭ Validates at most one cursor unit and charges actual retained capacity on every outcome.
    pub fn step(&mut self, output: &mut Option<ValidatedArrayFields>, cx: &mut StepContext<'_>) -> Result<InputTurn, OriginalTurnFailure> {
        if output.is_some() { return Err(ValueError::invariant("xlsx validated input destination occupied").into()); }
        if self.binding.is_none_or(|binding| !binding.matches(cx)) { return Err(ValueError::invariant("xlsx typed input source changed").into()); }
        let quote = self.work_demand()?; if !may_step(cx, quote, 1) { return Ok(InputTurn::Waiting); }
        if self.ready {
            let limit = ArrayFieldsCursor::take_prefix_demand();
            let fields = self.cursor.take_prefix(&mut self.sheet, limit).ok_or_else(|| ValueError::invariant("xlsx funded input transfer did not progress"))?;
            *output = Some(fields); self.ready = false; self.done = true;
            settle(cx, RetainedCloneProgress { copied_items: 1, copied_bytes: quote.copy_bytes, ..Default::default() })?; cx.consume_fuel(1);
            return Ok(InputTurn::Validated);
        }
        let range = self.range.as_deref().ok_or_else(|| ValueError::invariant("xlsx original range owner missing"))?;
        let value = self.value.as_deref().ok_or_else(|| ValueError::invariant("xlsx original formula owner missing"))?;
        let limit = self.cursor.demand(value); let before = self.cursor.retained_formula_capacity();
        let result = self.cursor.step(range, value, limit); let after = self.cursor.retained_formula_capacity();
        let retained = after.checked_sub(before).ok_or_else(|| ValueError::invariant("xlsx validation released an unquoted formula owner"))?;
        let changed = !matches!(result, Err(Failure::ChangedSource | Failure::Closing));
        let effects = if changed { RetainedCloneProgress { copied_items: 1, copied_bytes: quote.copy_bytes, retained_capacity_bytes: retained, ..Default::default() } } else { RetainedCloneProgress::default() };
        if changed { cx.consume_fuel(1); }
        match result {
            Ok(ready) => { self.ready = ready; settle(cx, effects)?; Ok(InputTurn::Advanced) }
            Err(Failure::InvalidRange) => { settle(cx, effects)?; Ok(InputTurn::InvalidRange) }
            Err(Failure::InvalidFormula) => { settle(cx, effects)?; Ok(InputTurn::InvalidFormula) }
            Err(other) => {
                let kind = match other { Failure::Allocation => ValueRefusalKind::AllocationFailed, Failure::CapacityExceeded => ValueRefusalKind::InvariantViolated, Failure::ChangedSource | Failure::Closing => ValueRefusalKind::InvariantViolated, _ => unreachable!() };
                Err(OriginalTurnFailure::debit_original(ValueError::literal(kind, "xlsx retained input validation refused").with_retained_progress(effects), cx))
            }
        }
    }
    /// 📏 Quotes retirement of the exact next owner, including a retained failed allocation.
    pub fn close_demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if !self.sealed { return Ok(demand(size_of::<ArrayFieldsCursor>() + size_of::<bool>())); }
        if let Some(active) = &self.active { return artifact_retirement_box_demands(active, copy); }
        if self.text.is_some() { return artifact_retirement_owned_birth_demands(&self.text); }
        if self.cursor.retains_formula() { return Ok(grant(ArrayFieldsCursor::retirement_transfer_demand())); }
        for owner in [&self.range, &self.value, &self.sheet] { if owner.is_some() { return artifact_retirement_owned_birth_demands(owner); } }
        if self.binding.is_some() { return Ok(demand(size_of::<Option<OriginalSourceBinding>>())); }
        Ok(RetirementDemand::default())
    }
    /// ♻ Closes the cursor and all three original fields through original-source retirement.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.binding.is_some_and(|binding| !binding.matches(cx)) { return Err(ValueError::invariant("xlsx typed input close source changed").into()); }
        let quote = self.close_demand(cx.retained_grant().maximum_copy_bytes)?;
        if !self.sealed {
            return close_original_retained_step(cx, quote, |_| {
                self.cursor.begin_close(); self.sealed = true;
                RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: quote.copy_bytes, ..Default::default() })), work: 1 }
            });
        }
        if self.active.is_some() || self.text.is_some() || self.range.is_some() || self.value.is_some() || self.sheet.is_some() {
            if self.active.is_none() && self.text.is_none() && self.cursor.retains_formula() { return self.transfer_formula(cx, quote); }
            return close_original_source_effect_step(cx, quote, |effect| {
                if self.active.is_some() { return artifact_retirement_box_close_step(&mut self.active, effect.grant().maximum_copy_bytes, effect); }
                let owner = if self.text.is_some() { &mut self.text } else if self.range.is_some() { &mut self.range } else if self.value.is_some() { &mut self.value } else { &mut self.sheet };
                let turn = artifact_retirement_admit_owned(owner, &mut self.active, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(Into::into), work: turn.work })
            });
        }
        if self.cursor.retains_formula() { return self.transfer_formula(cx, quote); }
        if self.binding.is_some() {
            return close_original_retained_step(cx, quote, |_| {
                self.binding = None;
                RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: quote.copy_bytes, ..Default::default() })), work: 1 }
            });
        }
        Ok(InteractiveJobCloseStep::Complete { progress: Default::default() })
    }
    fn transfer_formula(&mut self, cx: &mut StepContext<'_>, quote: RetirementDemand) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        close_original_retained_step(cx, quote, |_| {
            let transferred = self.cursor.take_retirement_formula(&mut self.text, ArrayFieldsCursor::retirement_transfer_demand());
            let result = if transferred { Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: quote.copy_bytes, ..Default::default() })) } else { Err(ValueError::invariant("xlsx formula retirement transfer refused")) };
            RetainedWorkOutcome { result, work: 1 }
        })
    }
    /// ✅ Reports that no original or cursor-owned allocation remains.
    pub fn terminal_is_empty(&self) -> bool { self.sealed && self.sheet.is_none() && self.range.is_none() && self.value.is_none() && self.text.is_none() && self.active.is_none() && self.binding.is_none() && self.cursor.retirement_is_empty() }
}
