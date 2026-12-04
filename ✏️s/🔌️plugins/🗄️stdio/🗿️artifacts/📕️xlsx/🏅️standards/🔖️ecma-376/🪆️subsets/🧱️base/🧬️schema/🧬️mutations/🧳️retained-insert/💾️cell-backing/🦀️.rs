//! 💾️ Separately admitted empty XML backing for an authored numeric cell.

use super::ScalarNumericCellParts;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
use std::mem::{size_of, take};

#[derive(Clone, Copy)]
enum Slot { Attrs, CellChildren, ValueChildren }

/// 📦️ Holds paid empty XML vectors until transfer or separately funded retirement.
pub struct ScalarNumericCellBacking {
    attributes: usize,
    attrs: Vec<XmlAttr>,
    cell_children: Vec<XmlNode>,
    value_children: Vec<XmlNode>,
    closing: bool,
    failed: bool,
}

impl Default for ScalarNumericCellBacking {
    fn default() -> Self { Self::new(false) }
}

impl ScalarNumericCellBacking {
    /// 📥 Selects backing for the reference attribute and optional direct-value type.
    pub fn new(typed: bool) -> Self {
        Self { attributes: 1 + usize::from(typed), attrs: Vec::new(), cell_children: Vec::new(), value_children: Vec::new(), closing: false, failed: false }
    }

    /// 📏️ Quotes the next empty vector allocation.
    pub fn next_demand(&self) -> Option<RetirementDemand> {
        if self.closing || self.failed { return None; }
        let capacity_bytes = match self.next_slot()? { Slot::Attrs => self.attributes * size_of::<XmlAttr>(), Slot::CellChildren | Slot::ValueChildren => size_of::<XmlNode>() };
        Some(RetirementDemand { copy_bytes: size_of::<Vec<XmlNode>>() + size_of::<bool>(), capacity_bytes, depth: 1, ..Default::default() })
    }

    /// 💾️ Funds one actual allocation and publishes its capacity receipt.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.closing || self.failed { return Err(ValueError::invariant("scalar cell backing requires a live owner")); }
        let Some(demand) = self.next_demand() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        if effect.actual().is_some() { return Err(ValueError::invariant("scalar cell backing marker is occupied")); }
        let grant = effect.grant();
        if !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar cell backing exceeded Work")); }
        let result = match self.next_slot().expect("quoted scalar cell backing") { Slot::Attrs => allocate(&mut self.attrs, self.attributes, effect), Slot::CellChildren => allocate(&mut self.cell_children, 1, effect), Slot::ValueChildren => allocate(&mut self.value_children, 1, effect) };
        let mut receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        match result { Ok(actual) => receipt.retained_capacity_bytes = actual, Err(error) => { self.failed = true; return Err(error.with_retained_progress(receipt)); } }
        if receipt.retained_capacity_bytes < demand.capacity_bytes || receipt.retained_capacity_bytes > grant.maximum_capacity_bytes { self.failed = true; return Err(ValueError::invariant("scalar cell backing differed from its grant").with_retained_progress(receipt)); }
        Ok(if self.next_slot().is_none() { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
    }

    /// 📏️ Quotes the fixed transfer of three empty vector headers.
    pub fn transfer_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 6 * size_of::<Vec<XmlNode>>() + size_of::<bool>(), depth: 1, ..Default::default() } }
    /// 📤️ Transfers only empty paid buffers, preserving all staged original fields.
    pub fn transfer(&mut self, parts: &mut ScalarNumericCellParts, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.closing || self.failed || self.next_slot().is_some() || parts.cell_attrs.capacity() != 0 || parts.cell_children.capacity() != 0 || parts.value_children.capacity() != 0 { return Err(ValueError::invariant("scalar cell backing is not ready to transfer")); }
        let demand = Self::transfer_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar cell backing transfer exceeded Work")); }
        parts.cell_attrs = take(&mut self.attrs); parts.cell_children = take(&mut self.cell_children); parts.value_children = take(&mut self.value_children); self.closing = true;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// 📉️ Quotes release of one privately held empty allocation.
    pub fn close_demand(&self) -> RetirementDemand {
        let release_bytes = self.last_slot().map_or(0, |slot| match slot { Slot::Attrs => self.attrs.capacity() * size_of::<XmlAttr>(), Slot::CellChildren => self.cell_children.capacity() * size_of::<XmlNode>(), Slot::ValueChildren => self.value_children.capacity() * size_of::<XmlNode>() });
        if self.closing && release_bytes == 0 { return RetirementDemand::default(); }
        RetirementDemand { copy_bytes: size_of::<Vec<XmlNode>>() + size_of::<bool>(), release_bytes, depth: 1, ..Default::default() }
    }
    /// ♻️ Releases at most one exact empty buffer and forbids further staging.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let demand = self.close_demand();
        if self.closing && demand.release_bytes == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar cell backing close exceeded Work")); }
        self.closing = true;
        match self.last_slot() { Some(Slot::Attrs) => drop(take(&mut self.attrs)), Some(Slot::CellChildren) => drop(take(&mut self.cell_children)), Some(Slot::ValueChildren) => drop(take(&mut self.value_children)), None => () }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() };
        Ok(if self.is_empty() { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
    }
    /// ✅️ Reports that no vector backing remains in this owner.
    pub fn is_empty(&self) -> bool { self.last_slot().is_none() }
    fn next_slot(&self) -> Option<Slot> { self.slots().into_iter().find_map(|(slot, present)| (!present).then_some(slot)) }
    fn last_slot(&self) -> Option<Slot> { self.slots().into_iter().rev().find_map(|(slot, present)| present.then_some(slot)) }
    fn slots(&self) -> [(Slot, bool); 3] { [(Slot::Attrs, self.attrs.capacity() > 0), (Slot::CellChildren, self.cell_children.capacity() > 0), (Slot::ValueChildren, self.value_children.capacity() > 0)] }
}

/// 📏️ Quotes the release of one empty buffer in the staged cell parts.
pub fn scalar_numeric_cell_parts_close_demand(parts: &ScalarNumericCellParts) -> Result<RetirementDemand, ValueError> {
    if !parts.cell_attrs.is_empty() || !parts.cell_children.is_empty() || !parts.value_children.is_empty() { return Err(ValueError::invariant("scalar cell parts contain constructed rows")); }
    let release_bytes = if parts.value_children.capacity() > 0 { parts.value_children.capacity() * size_of::<XmlNode>() }
        else if parts.cell_children.capacity() > 0 { parts.cell_children.capacity() * size_of::<XmlNode>() }
        else { parts.cell_attrs.capacity() * size_of::<XmlAttr>() };
    if release_bytes == 0 { return Ok(RetirementDemand::default()); }
    Ok(RetirementDemand { copy_bytes: size_of::<Vec<XmlNode>>(), release_bytes, depth: 1, ..Default::default() })
}

/// ♻️ Releases one staged empty buffer without moving any staged field.
pub fn close_scalar_numeric_cell_parts(parts: &mut ScalarNumericCellParts, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    let demand = scalar_numeric_cell_parts_close_demand(parts)?;
    if demand.release_bytes == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
    if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
    if !effect.performed(1)? { return Err(ValueError::invariant("scalar staged cell backing close exceeded Work")); }
    if parts.value_children.capacity() > 0 { drop(take(&mut parts.value_children)); }
    else if parts.cell_children.capacity() > 0 { drop(take(&mut parts.cell_children)); }
    else { drop(take(&mut parts.cell_attrs)); }
    let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() };
    Ok(if scalar_numeric_cell_parts_close_demand(parts)?.release_bytes == 0 { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
}

impl Drop for ScalarNumericCellBacking { fn drop(&mut self) { assert!(std::thread::panicking() || self.is_empty(), "scalar cell backing requires paid retirement or transfer"); } }
fn allocate<T>(output: &mut Vec<T>, count: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<usize, ValueError> {
    *effect.actual() = Some(0);
    output.try_reserve_exact(count).map_err(|_| ValueError::invariant("scalar cell backing allocation failed"))?;
    let actual = output.capacity() * size_of::<T>(); *effect.actual() = Some(actual); Ok(actual)
}
