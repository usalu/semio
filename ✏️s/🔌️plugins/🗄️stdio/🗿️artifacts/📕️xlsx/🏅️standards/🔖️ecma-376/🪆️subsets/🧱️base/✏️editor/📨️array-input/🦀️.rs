//! 📨 Original typed fields for the retained array creation command.
use super::XlsxEditorCommand;
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{OriginalSourceBinding, OriginalTurnFailure, StepContext, receive_original_retained_work};
use std::mem::{size_of, take};

#[path = "🔎️validation/🦀️.rs"]
mod validation;
#[path = "🧮️formula/🦀️.rs"]
pub mod formula;
#[path = "♻️lifecycle/🦀️.rs"]
pub mod lifecycle;
pub use validation::{ArrayFieldStatus, ArrayFieldValidation};

#[derive(semio_framework_value::RetireOwned)]
#[value(crate = "::semio_framework_value")]
pub struct ArrayCommandFields {
    sheet_name: String,
    range: String,
    value: String,
}

impl ArrayCommandFields {
    pub fn sheet_name(&self) -> &str { &self.sheet_name }
    pub fn range(&self) -> &str { &self.range }
    pub fn value(&self) -> &str { &self.value }

    /// 📏 Quotes clearing the three source headers and filling the original destination.
    pub fn receive_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 3 * size_of::<String>() + size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 📥 Transfers the original strings under the command construction's physical source.
    pub fn receive(
        command: &mut XlsxEditorCommand,
        output: &mut Option<Self>,
        source: OriginalSourceBinding,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !source.matches(cx) || output.is_some() {
            return Err(ValueError::invariant("array command fields require the original source and an empty destination").into());
        }
        let XlsxEditorCommand::CreateArrayFormula { sheet_name, range, value } = command else {
            return Err(ValueError::invariant("array field handoff requires the original creation command").into());
        };
        paid_input_step(cx, Self::receive_demand(), 1, || {
            *output = Some(Self { sheet_name: take(sheet_name), range: take(range), value: take(value) });
        })
    }
}

impl ArrayCommandFields {
    /// 📏 Quotes the largest fixed metadata update of one validation step.
    pub fn validation_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<ArrayFieldValidation>(), depth: 1, ..Default::default() }
    }

    /// 🔎 Validates one original input unit and leaves the expression in its original string.
    pub fn validate(
        &self, cursor: &mut ArrayFieldValidation, source: OriginalSourceBinding, cx: &mut StepContext<'_>,
    ) -> Result<ArrayFieldStatus, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let current = cursor.status(&self.range, &self.value);
        if !source.matches(cx) || current == ArrayFieldStatus::ChangedSource {
            return Err(ValueError::invariant("array validation requires its original command fields").into());
        }
        if current != ArrayFieldStatus::Pending { return Ok(current); }
        paid_input_step(cx, Self::validation_demand(), 1, || {
            cursor.advance(&self.range, &self.value, 1);
        })?;
        Ok(cursor.status(&self.range, &self.value))
    }
}

pub(crate) fn paid_input_step(
    cx: &mut StepContext<'_>, demand: RetirementDemand, work: u64, advance: impl FnOnce(),
) -> Result<bool, OriginalTurnFailure> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < work || !cx.retained_work_can_enter(demand) {
        return Ok(false);
    }
    let grant = cx.retained_grant();
    let mut advanced = false;
    let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| -> Result<RetainedCloneStep, ValueError> {
        if effect.maximum_work_units() < work || !effect.performed(work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        advance();
        advanced = true;
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    })? else { return Ok(false); };
    receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed })?;
    Ok(advanced)
}
