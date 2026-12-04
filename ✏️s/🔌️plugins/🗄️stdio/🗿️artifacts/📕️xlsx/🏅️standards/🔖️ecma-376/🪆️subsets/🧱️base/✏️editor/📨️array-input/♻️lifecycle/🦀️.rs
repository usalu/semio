//! 📚 Owns array input from typed receipt through formula handoff and original retirement.
use super::{ArrayCommandFields, ArrayFieldStatus, ArrayFieldValidation, OriginalSourceBinding, OriginalTurnFailure, RetirementDemand, StepContext, ValueError, formula::ArrayFormulaTransfer, paid_input_step};
use crate::XlsxEditorCommand;
use semio_framework_value::{ErasedSnapshotRetirement, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll};
use semio_os_kernel::os_store::snapshot_read::{artifact_retirement_admit_owned, artifact_retirement_box_close_step, artifact_retirement_box_demands, artifact_retirement_owned_birth_demands};
use semio_plugin::retained_command::__job::{InteractiveJobCloseStep, close_original_source_effect_step};
use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
use std::mem::size_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrayInputStatus {
    Pending,
    Ready((u32, u32, u32, u32)),
    InvalidRange,
    InvalidFormula,
}

#[derive(Default, semio_framework_value::RetireOwned)]
#[value(crate = "::semio_framework_value")]
struct InputOwners {
    fields: Option<ArrayCommandFields>,
    formula: Option<ArrayFormulaTransfer>,
}

pub struct RetainedArrayInput {
    binding: OriginalSourceBinding,
    owners: Option<InputOwners>,
    validation: Option<ArrayFieldValidation>,
    retired: Option<Box<dyn ErasedSnapshotRetirement>>,
    sealed: bool,
}

impl RetainedArrayInput {
    /// 🎟️ Starts empty inside an existing retained work allocation.
    pub fn new(binding: OriginalSourceBinding) -> Self {
        Self { binding, owners: Some(InputOwners::default()), validation: None, retired: None, sealed: false }
    }

    /// 📥 Takes the actual array command while leaving its action discriminator in place.
    pub fn receive(
        &mut self, command: &mut SnapshotEditingCommand<XlsxEditorCommand>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.check_work(cx)?;
        let SnapshotEditingCommand::Native(command) = command else {
            return Err(ValueError::invariant("array input requires the original native command").into());
        };
        let owners = self.owners.as_mut().expect("unsealed array input");
        ArrayCommandFields::receive(command, &mut owners.fields, self.binding, cx)
    }

    /// 📏 Quotes entry for one input unit. A formula step sizes its actual copy to the issued fuel and bytes.
    pub fn work_demand(&self, copy_bytes: usize) -> Result<RetirementDemand, ValueError> {
        let owners = self.owners.as_ref().filter(|_| !self.sealed)
            .ok_or_else(|| ValueError::invariant("array input is closing"))?;
        if let Some(formula) = owners.formula.as_ref() {
            return Ok(formula.copy_demand(copy_bytes, 1).0);
        }
        let fields = owners.fields.as_ref().ok_or_else(|| ValueError::invariant("array input has no original command fields"))?;
        Ok(match self.validation.as_ref() {
            None => Self::validation_birth(),
            Some(cursor) => match cursor.status(fields.range(), fields.value()) {
                ArrayFieldStatus::Pending => ArrayCommandFields::validation_demand(),
                ArrayFieldStatus::Ready(_) => ArrayFormulaTransfer::begin_demand(),
                _ => RetirementDemand::default(),
            },
        })
    }

    /// ⏭ Validates or compacts at most one independently funded input turn.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<ArrayInputStatus, OriginalTurnFailure> {
        self.check_work(cx)?;
        let owners = self.owners.as_mut().expect("unsealed array input");
        if let Some(formula) = owners.formula.as_mut() {
            return Ok(if formula.advance(cx)? { ArrayInputStatus::Ready(formula.bounds()) } else { ArrayInputStatus::Pending });
        }
        let fields = owners.fields.as_mut().ok_or_else(|| ValueError::invariant("array input has no original command fields"))?;
        let Some(cursor) = self.validation.as_mut() else {
            paid_input_step(cx, Self::validation_birth(), 1, || {
                self.validation = Some(ArrayFieldValidation::new(fields.range(), fields.value()));
            })?;
            return Ok(ArrayInputStatus::Pending);
        };
        match cursor.status(fields.range(), fields.value()) {
            ArrayFieldStatus::InvalidRange => return Ok(ArrayInputStatus::InvalidRange),
            ArrayFieldStatus::InvalidFormula => return Ok(ArrayInputStatus::InvalidFormula),
            ArrayFieldStatus::Ready(_) => {
                ArrayFormulaTransfer::begin(fields, cursor, &mut owners.formula, self.binding, cx)?;
            }
            _ => { fields.validate(cursor, self.binding, cx)?; }
        }
        Ok(ArrayInputStatus::Pending)
    }

    /// 📐 Reports bounds only once the original expression's prefix has been compacted.
    pub fn ready_bounds(&self) -> Option<(u32, u32, u32, u32)> {
        let formula = self.owners.as_ref().filter(|_| !self.sealed)?.formula.as_ref()?;
        formula.ready().then(|| formula.bounds())
    }

    /// 📍 Borrows the retained original worksheet name without allocating.
    pub fn sheet_name(&self) -> Option<&str> {
        self.owners.as_ref().filter(|_| !self.sealed)?.fields.as_ref().map(ArrayCommandFields::sheet_name)
    }

    pub(crate) fn sheet_name_for(&self, cx: &StepContext<'_>) -> Option<&str> {
        if !self.binding.matches(cx) || self.ready_bounds().is_none() { return None; }
        self.sheet_name()
    }

    /// 📤 Transfers the compacted expression once to the worksheet preview.
    pub fn take_formula(&mut self, output: &mut Option<String>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check_work(cx)?;
        let owners = self.owners.as_mut().expect("unsealed array input");
        match owners.formula.as_mut() {
            Some(formula) => formula.take(output, cx),
            None => Ok(false),
        }
    }

    /// ♻ Quotes the seal, retained owner admission, or one child retirement.
    pub fn close_demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if !self.sealed {
            return Ok(RetirementDemand { copy_bytes: size_of::<Option<ArrayFieldValidation>>() + size_of::<bool>(), depth: 1, ..Default::default() });
        }
        if let Some(child) = self.retired.as_ref() {
            artifact_retirement_box_demands(child, copy)
        } else {
            artifact_retirement_owned_birth_demands(&self.owners)
        }
    }

    /// 🧹 Seals the input before paying for retirement of every retained field.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.binding.matches(cx) || !cx.original_retirement_active() {
            return Err(ValueError::invariant("array input requires the initiating retirement source").into());
        }
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        close_original_source_effect_step(cx, demand, |effect| {
            if !self.sealed {
                let result = effect.performed(1).map(|admitted| {
                    let progress = if admitted {
                        self.sealed = true;
                        self.validation = None;
                        RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
                    } else { Default::default() };
                    RetainedCloneStep::Progress(progress)
                }).map_err(Into::into);
                return RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() });
            }
            if self.retired.is_some() {
                return artifact_retirement_box_close_step(&mut self.retired, body, effect);
            }
            let turn = artifact_retirement_admit_owned(&mut self.owners, &mut self.retired, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(Into::into), work: turn.work })
        })
    }

    pub fn terminal_is_empty(&self) -> bool { self.sealed && self.owners.is_none() && self.retired.is_none() }

    fn validation_birth() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<ArrayFieldValidation>>(), depth: 1, ..Default::default() }
    }

    fn check_work(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.sealed || !self.binding.matches(cx) {
            return Err(ValueError::invariant("array input is closed or its initiating source changed").into());
        }
        Ok(())
    }
}

impl Drop for RetainedArrayInput {
    fn drop(&mut self) {
        let live = self.owners.as_ref().is_some_and(|owners| owners.fields.is_some() || owners.formula.is_some()) || self.retired.is_some();
        assert!(std::thread::panicking() || !live, "array input released before original retirement");
    }
}
