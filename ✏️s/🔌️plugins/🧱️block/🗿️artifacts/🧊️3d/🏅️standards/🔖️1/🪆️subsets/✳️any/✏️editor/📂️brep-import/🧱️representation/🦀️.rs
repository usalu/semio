//! 🧱️ Prepares one reversible Block representation from an attached BRep data URL.

use semio_s_plugin_block_exchange::BrepDataUrl;
use semio_plugin::original_media::with_picker_original_effect;
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext, close_original_effect_step};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::RetainedCloneClose;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_plugin_block::BlockRepresentation;
use std::mem::{ManuallyDrop, size_of};

const PREFIX: &str = "representation-";

#[derive(Default)]
pub(super) struct BrepRepresentation {
    row: usize,
    greatest_suffix: u64,
    id: ManuallyDrop<Option<String>>,
    name: ManuallyDrop<Option<String>>,
    authored: bool,
    close: RetainedCloneClose,
}

impl BrepRepresentation {
    pub(super) fn step(
        &mut self, snapshot: &Block3dSnapshot, label: &str, data: &mut BrepDataUrl,
        output: &mut Option<Block3dMutation>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if self.authored || output.is_some() {
            return Err(ValueError::invariant("BRep representation mutation was already transferred").into());
        }
        if cx.should_yield() || cx.is_cancelled() || data.url().is_none() { return Ok(false); }
        cx.set_stage("brep-representation");
        with_picker_original_effect(cx, |effect| {
            if let Some(row) = snapshot.representations.get(self.row) {
                let copy_bytes = size_of::<usize>() + size_of::<u64>();
                let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
                if !effect.funds(demand, 1)? || effect.remaining_work_units()? < 32 || !effect.performed(32)? {
                    return Ok(Default::default());
                }
                if let Some(digits) = row.id.strip_prefix(PREFIX).filter(|digits| digits.len() <= 20) {
                    if let Ok(value) = digits.parse::<u64>() { self.greatest_suffix = self.greatest_suffix.max(value); }
                }
                self.row += 1;
                return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() });
            }
            if self.id.is_none() {
                let suffix = self.greatest_suffix.checked_add(1)
                    .ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "Block representation IDs are exhausted"))?;
                let mut digits = [0; 20];
                let length = decimal(suffix, &mut digits);
                let text = std::str::from_utf8(&digits[20-length..]).expect("decimal digits are ASCII");
                return capture_text(&mut self.id, PREFIX, text, effect);
            }
            if self.name.is_none() {
                return capture_text(&mut self.name, "", label, effect);
            }
            let copy_bytes = size_of::<Option<Block3dMutation>>() + 3 * size_of::<Option<String>>() + size_of::<bool>();
            let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
            if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(Default::default()); }
            let representation = BlockRepresentation {
                id: self.id.take().expect("BRep representation ID is funded"),
                name: self.name.take().expect("BRep representation name is funded"),
                mesh_url: data.take_url(),
                tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new(),
            };
            *output = Some(semio_s_artifact_block_3d_mut_representations::create_representation::create_representation(representation));
            self.authored = true;
            Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() })
        })?;
        Ok(self.authored)
    }

    pub(super) fn terminal_is_empty(&self) -> bool { self.id.is_none() && self.name.is_none() && self.close.is_empty() }

    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.close.next_owner_demands::<String>(self.id.is_some() || self.name.is_some(), &None, body)
    }

    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        close_original_effect_step(cx, demand, |effect| {
            if !self.close.is_empty() { return self.close.step_granted(body, effect); }
            let slot = if self.id.is_some() { &mut self.id } else { &mut self.name };
            let turn = self.close.begin_granted(slot, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome {
                result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
                work: turn.work,
            })
        })
    }
}

fn capture_text(
    target: &mut Option<String>, prefix: &str, value: &str, effect: &mut RetainedAllocationEffect<'_>,
) -> Result<RetainedCloneProgress, ValueError> {
    let length = prefix.len().checked_add(value.len()).ok_or_else(|| ValueError::invariant("BRep representation text extent overflowed"))?;
    let copy_bytes = length + size_of::<Option<String>>();
    let demand = RetirementDemand { copy_bytes, capacity_bytes: length, depth: 1, ..Default::default() };
    let work = (length as u64).max(1);
    if !effect.funds(demand, 1)? || effect.remaining_work_units()? < work || !effect.performed(work)? {
        return Ok(Default::default());
    }
    let mut text = String::new();
    *effect.actual() = Some(0);
    text.try_reserve_exact(length).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "BRep representation text allocation failed"))?;
    let actual = text.capacity();
    *effect.actual() = Some(actual);
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
    if actual > effect.grant().maximum_capacity_bytes {
        *target = Some(text);
        return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "BRep representation text exceeded its grant").with_retained_progress(progress));
    }
    text.push_str(prefix);
    text.push_str(value);
    *target = Some(text);
    Ok(progress)
}

fn decimal(mut value: u64, output: &mut [u8; 20]) -> usize {
    let mut start = output.len();
    loop {
        start -= 1;
        output[start] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 { return output.len() - start; }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
