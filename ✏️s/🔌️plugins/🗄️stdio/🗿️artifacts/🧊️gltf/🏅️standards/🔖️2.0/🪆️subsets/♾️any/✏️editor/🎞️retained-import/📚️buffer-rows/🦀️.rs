//! 📚️ Builds the snapshot's buffer directory by moving accepted original body allocations in ordinal order.
use semio_framework_job::{
    OriginalConstructionAdmission, OriginalConstructionDemand, OriginalSourceBinding,
    OriginalTurnFailure, StepContext, admit_original_construction_settled,
};
use semio_framework_value::{
    RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind,
    retirement::controlled::ControlledRetirement,
};
use semio_framework_value_control_contract::allocation::backing::{allocate_exact_vector, exact_vector_bytes};
use std::mem::size_of;

/// 📦️ Retains every accepted buffer, including missing rows, until snapshot handoff or cancellation.
pub(super) struct BufferRows {
    admission: OriginalConstructionAdmission,
    output: ControlledRetirement<Vec<Vec<u8>>>,
    binding: Option<OriginalSourceBinding>,
    count: usize,
    remaining_bytes: usize,
    admitted: bool,
    closing: bool,
}

impl BufferRows {
    pub(super) fn new(count: usize, maximum_bytes: usize) -> Self {
        Self {
            admission: Default::default(),
            output: ControlledRetirement::empty(),
            binding: None,
            count,
            remaining_bytes: maximum_bytes,
            admitted: false,
            closing: false,
        }
    }

    /// 🎟️ Admits exact directory backing before any original body can enter it.
    pub(super) fn prepare(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?;
        if self.closing || self.binding.is_some_and(|binding| !binding.matches(cx)) {
            return Err(ValueError::invariant("glTF buffer directory caller changed").into());
        }
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 {
            return Ok(false);
        }
        if self.binding.is_none() {
            let demand = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Option<OriginalSourceBinding>>(), ..Default::default() };
            if cx.retained_grant().maximum_depth == 0 || !demand.fits(cx.retained_grant()) {
                return Ok(false);
            }
            cx.consume_fuel(1);
            cx.consume_retained(demand)?;
            self.binding = Some(OriginalSourceBinding::borrow(cx));
        }
        if self.admitted {
            return Ok(true);
        }
        let count = self.count;
        let capacity = exact_vector_bytes::<Vec<u8>>(count)?;
        let copy = size_of::<Option<Vec<Vec<u8>>>>();
        let slot = self.output.original_slot_mut()
            .ok_or_else(|| ValueError::invariant("glTF buffer directory is closing"))?;
        self.admitted = admit_original_construction_settled(
            cx, &mut self.admission, slot,
            OriginalConstructionDemand { items: 1, copy_bytes: copy, capacity_bytes: capacity, release_bytes: 0, depth: 1 },
            1,
            |_, actual| {
                if capacity != 0 { *actual = Some(0); }
                let result = allocate_exact_vector(count).map(|rows| {
                    if capacity != 0 { *actual = Some(capacity); }
                    (rows, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: capacity, ..Default::default() })
                });
                RetainedWorkOutcome { result, work: 1 }
            },
        )?;
        Ok(self.admitted)
    }

    /// 🤝️ Moves an already funded body into its exact ordinal without cloning bytes or growing the directory.
    pub(super) fn append(&mut self, ordinal: usize, bytes: &mut Vec<u8>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || !self.admitted || self.binding.is_none_or(|binding| !binding.matches(cx)) {
            return Err(ValueError::invariant("glTF buffer directory is not available").into());
        }
        let rows = self.output.original_mut().ok_or_else(|| ValueError::invariant("glTF buffer directory is absent"))?;
        if ordinal != rows.len() || ordinal >= self.count || rows.len() >= rows.capacity() {
            return Err(ValueError::invariant("glTF buffer ordinal is outside its directory").into());
        }
        let remaining = self.remaining_bytes.checked_sub(bytes.capacity())
            .ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "glTF resolved buffers exceed their resource limit"))?;
        let demand = RetainedCloneProgress {
            copied_items: 1,
            copied_bytes: 2 * size_of::<Vec<u8>>() + 2 * size_of::<usize>(),
            ..Default::default()
        };
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || cx.retained_grant().maximum_depth == 0
            || !demand.fits(cx.retained_grant())
        {
            return Ok(false);
        }
        cx.consume_fuel(1);
        cx.consume_retained(demand)?;
        rows.push(std::mem::take(bytes));
        self.remaining_bytes = remaining;
        Ok(true)
    }

    pub(super) fn remaining_bytes(&self) -> usize { self.remaining_bytes }

    pub(super) fn next_ordinal(&self) -> Option<usize> {
        self.output.original().filter(|rows| self.admitted && !self.closing && rows.len() < self.count).map(Vec::len)
    }

    pub(super) fn output(&self) -> Option<&[Vec<u8>]> {
        self.output.original().filter(|rows| self.admitted && !self.closing && rows.len() == self.count).map(Vec::as_slice)
    }

    /// 🤝️ Lends the exact completed resource directory to the snapshot construction turn.
    pub(super) fn settled_slot(&mut self, cx: &StepContext<'_>) -> Option<&mut Option<Vec<Vec<u8>>>> {
        if self.closing || !self.admitted || self.binding.is_none_or(|binding| !binding.matches(cx)) {
            return None;
        }
        let slot = self.output.original_slot_mut()?;
        if slot.as_ref().is_some_and(|rows| rows.len() != self.count) {
            return None;
        }
        Some(slot)
    }

    pub(super) fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.admission.terminal_is_empty() {
            Ok(self.admission.close_demand())
        } else {
            self.output.selected_demand(body)
        }
    }

    pub(super) fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.binding.is_some_and(|binding| !binding.matches(cx)) {
            return Err(ValueError::invariant("glTF buffer directory retirement caller changed").into());
        }
        self.closing = true;
        if !self.admission.terminal_is_empty() {
            self.admission.close_step(cx)?;
            return Ok(false);
        }
        super::retirement::step(&mut self.output, cx)
    }

    pub(super) fn empty(&self) -> bool {
        self.admission.terminal_is_empty() && self.output.terminal_is_empty()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
