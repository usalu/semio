//! 🧭️ Detached paid classification decision for the natural-file owner.
//! This is not a complete natural-file decoder: receipt custody and typed receiving must be wired first.
use semio_framework_pack_json_output_receiving::OriginalJsonStagedSource;
use semio_framework_value::{DslValue, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retirement::controlled::ControlledRetirement};
use semio_s_artifact_energy_model_snapshot_bridge::{classification::EnergyJsonFormat, original_classification::EnergyClassificationOutcome};

/// 🧳️ One natural-file owner keeps the staged value and its own classification outcome together.
struct OpenClassificationDecision {
    staged: OriginalJsonStagedSource<DslValue>,
    receipt: ControlledRetirement<EnergyClassificationOutcome>,
    selected: Option<EnergyJsonFormat>,
}

impl OpenClassificationDecision {
    /// 📏️ Quotes the inline decision slot without moving the outcome or the source.
    fn demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Option<EnergyJsonFormat>>(), depth: 1, ..Default::default() }
    }

    /// 🎫️ Selects only the accepted result held by this same owner and the Source that issued its staged value.
    fn select(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        let before = effect.performed_work();
        let receipt = self.receipt.original();
        let selected = &mut self.selected;
        let result = match self.staged.with_original(effect, |_, effect| {
            if selected.is_some() { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let receipt = receipt.ok_or_else(|| ValueError::invariant("Energy Open has no retained classification receipt"))?;
            let format = receipt.format().ok_or_else(|| ValueError::invariant("Energy Open classification receipt has no accepted format"))?;
            let demand = Self::demand();
            if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1)? { return Err(ValueError::invariant("Energy Open decision exceeded its original work")); }
            *selected = Some(*format);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        }) {
            Ok(Some(value)) => value,
            Ok(None) => Err(ValueError::invariant("Energy Open lost its staged Source")),
            Err(error) => Err(error),
        };
        RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(before) }
    }
}
