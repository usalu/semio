//! 💾️ Separately admitted empty backing for staged worksheet cell diffs.

use super::{ScalarDiffInputs, xlsx_model::diff::XlsxXmlPartModification};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};
use semio_s_artifact_stdio_xml::schema::diff::{XmlChildAdded, XmlChildModified};
use std::mem::{size_of, take};

#[derive(Clone, Copy)]
enum Slot { Leaf, Inner, Outer, Parts }

/// 📦️ Holds paid empty vectors until their transfer or separately funded retirement.
pub struct WorksheetDiffBacking<L> {
    leaf: Vec<L>,
    inner: Vec<XmlChildModified>,
    outer: Vec<XmlChildModified>,
    parts: Vec<XlsxXmlPartModification>,
    closing: bool,
    failed: bool,
}

impl<L> Default for WorksheetDiffBacking<L> {
    fn default() -> Self { Self { leaf: Vec::new(), inner: Vec::new(), outer: Vec::new(), parts: Vec::new(), closing: false, failed: false } }
}

/// ✍️ Empty backing for an authenticated authored insertion.
pub type ScalarDiffBacking = WorksheetDiffBacking<XmlChildAdded>;

impl<L> WorksheetDiffBacking<L> {
    /// 📏️ Quotes the next empty vector allocation, without touching an authored source.
    pub fn next_demand(&self) -> Option<RetirementDemand> {
        if self.closing || self.failed { return None; }
        let capacity_bytes = match self.next_slot()? {
            Slot::Leaf => size_of::<L>(),
            Slot::Inner | Slot::Outer => size_of::<XmlChildModified>(),
            Slot::Parts => size_of::<XlsxXmlPartModification>(),
        };
        Some(RetirementDemand { copy_bytes: size_of::<Vec<L>>() + size_of::<bool>(), capacity_bytes, depth: 1, ..Default::default() })
    }

    /// 💾️ Funds one actual allocation and publishes its capacity receipt.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.closing || self.failed { return Err(ValueError::invariant("worksheet diff backing requires a live owner")); }
        let Some(demand) = self.next_demand() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        if effect.actual().is_some() { return Err(ValueError::invariant("worksheet diff backing marker is occupied")); }
        let grant = effect.grant();
        if !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar diff backing exceeded Work")); }
        let result = match self.next_slot().expect("quoted scalar backing slot") {
            Slot::Leaf => allocate(&mut self.leaf, effect),
            Slot::Inner => allocate(&mut self.inner, effect),
            Slot::Outer => allocate(&mut self.outer, effect),
            Slot::Parts => allocate(&mut self.parts, effect),
        };
        let mut receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        match result { Ok(actual) => receipt.retained_capacity_bytes = actual, Err(error) => { self.failed = true; return Err(error.with_retained_progress(receipt)); } }
        if receipt.retained_capacity_bytes < demand.capacity_bytes || receipt.retained_capacity_bytes > grant.maximum_capacity_bytes {
            self.failed = true;
            return Err(ValueError::invariant("scalar diff backing differed from its grant").with_retained_progress(receipt));
        }
        Ok(if self.next_slot().is_none() { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
    }

    /// 📏️ Quotes the fixed transfer of four empty vector headers.
    pub fn transfer_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 8 * size_of::<Vec<L>>() + size_of::<bool>(), depth: 1, ..Default::default() } }

    /// 📤️ Transfers only empty paid buffers, preserving the original staged path and node.
    pub fn transfer_buffers(&mut self, leaf: &mut Vec<L>, inner: &mut Vec<XmlChildModified>, outer: &mut Vec<XmlChildModified>, parts: &mut Vec<XlsxXmlPartModification>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.closing || self.failed || self.next_slot().is_some() || leaf.capacity() != 0 || inner.capacity() != 0 || outer.capacity() != 0 || parts.capacity() != 0 { return Err(ValueError::invariant("worksheet diff backing is not ready to transfer")); }
        let demand = Self::transfer_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("worksheet diff backing transfer exceeded Work")); }
        *leaf = take(&mut self.leaf);
        *inner = take(&mut self.inner);
        *outer = take(&mut self.outer);
        *parts = take(&mut self.parts);
        self.closing = true;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// 📉️ Quotes release of one privately held empty allocation.
    pub fn close_demand(&self) -> RetirementDemand {
        let release_bytes = self.last_slot().map_or(0, |slot| match slot {
            Slot::Leaf => self.leaf.capacity() * size_of::<L>(),
            Slot::Inner => self.inner.capacity() * size_of::<XmlChildModified>(),
            Slot::Outer => self.outer.capacity() * size_of::<XmlChildModified>(),
            Slot::Parts => self.parts.capacity() * size_of::<XlsxXmlPartModification>(),
        });
        if self.closing && release_bytes == 0 { return RetirementDemand::default(); }
        RetirementDemand { copy_bytes: size_of::<Vec<L>>() + size_of::<bool>(), release_bytes, depth: 1, ..Default::default() }
    }

    /// ♻️ Releases at most one exact empty buffer and forbids further staging.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let demand = self.close_demand();
        if self.closing && demand.release_bytes == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar diff backing close exceeded Work")); }
        self.closing = true;
        match self.last_slot() { Some(Slot::Leaf) => drop(take(&mut self.leaf)), Some(Slot::Inner) => drop(take(&mut self.inner)), Some(Slot::Outer) => drop(take(&mut self.outer)), Some(Slot::Parts) => drop(take(&mut self.parts)), None => () }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() };
        Ok(if self.last_slot().is_none() { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
    }

    /// ✅️ Reports that no vector backing remains in this owner.
    pub fn is_empty(&self) -> bool { self.last_slot().is_none() }
    fn next_slot(&self) -> Option<Slot> { self.slots().into_iter().find_map(|(slot, present)| (!present).then_some(slot)) }
    fn last_slot(&self) -> Option<Slot> { self.slots().into_iter().rev().find_map(|(slot, present)| present.then_some(slot)) }
    fn slots(&self) -> [(Slot, bool); 4] { [(Slot::Leaf, self.leaf.capacity() > 0), (Slot::Inner, self.inner.capacity() > 0), (Slot::Outer, self.outer.capacity() > 0), (Slot::Parts, self.parts.capacity() > 0)] }
}

impl ScalarDiffBacking {
    /// 📤️ Transfers the four funded insertion buffers into the original staged fields.
    pub fn transfer(&mut self, inputs: &mut ScalarDiffInputs, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.transfer_buffers(&mut inputs.added, &mut inputs.inner, &mut inputs.outer, &mut inputs.parts, effect)
    }
}

/// 📏️ Quotes the release of one empty buffer after backing was transferred to staged inputs.
pub fn scalar_diff_inputs_close_demand(inputs: &ScalarDiffInputs) -> Result<RetirementDemand, ValueError> {
    if !inputs.added.is_empty() || !inputs.inner.is_empty() || !inputs.outer.is_empty() || !inputs.parts.is_empty() { return Err(ValueError::invariant("scalar diff inputs contain constructed rows")); }
    let release_bytes = if inputs.parts.capacity() > 0 { inputs.parts.capacity() * size_of::<XlsxXmlPartModification>() }
        else if inputs.outer.capacity() > 0 { inputs.outer.capacity() * size_of::<XmlChildModified>() }
        else if inputs.inner.capacity() > 0 { inputs.inner.capacity() * size_of::<XmlChildModified>() }
        else { inputs.added.capacity() * size_of::<XmlChildAdded>() };
    if release_bytes == 0 { return Ok(RetirementDemand::default()); }
    Ok(RetirementDemand { copy_bytes: size_of::<Vec<XmlChildAdded>>(), release_bytes, depth: 1, ..Default::default() })
}

/// ♻️ Releases one staged empty buffer without moving the path or node.
pub fn close_scalar_diff_inputs(inputs: &mut ScalarDiffInputs, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    let demand = scalar_diff_inputs_close_demand(inputs)?;
    if demand.release_bytes == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
    if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
    if !effect.performed(1)? { return Err(ValueError::invariant("scalar staged backing close exceeded Work")); }
    if inputs.parts.capacity() > 0 { drop(take(&mut inputs.parts)); }
    else if inputs.outer.capacity() > 0 { drop(take(&mut inputs.outer)); }
    else if inputs.inner.capacity() > 0 { drop(take(&mut inputs.inner)); }
    else { drop(take(&mut inputs.added)); }
    let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() };
    Ok(if scalar_diff_inputs_close_demand(inputs)?.release_bytes == 0 { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
}

impl<L> Drop for WorksheetDiffBacking<L> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.is_empty(), "worksheet diff backing requires paid retirement or transfer"); }
}

fn allocate<T>(output: &mut Vec<T>, effect: &mut RetainedAllocationEffect<'_>) -> Result<usize, ValueError> {
    *effect.actual() = Some(0);
    output.try_reserve_exact(1).map_err(|_| ValueError::invariant("worksheet diff backing allocation failed"))?;
    let actual = output.capacity() * size_of::<T>();
    *effect.actual() = Some(actual);
    Ok(actual)
}
