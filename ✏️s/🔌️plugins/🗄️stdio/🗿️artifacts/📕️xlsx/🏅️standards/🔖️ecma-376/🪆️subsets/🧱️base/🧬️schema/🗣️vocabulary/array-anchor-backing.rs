//! 📦 Independently admitted empty storage for an uncached array anchor.
use super::array_anchor::ArrayAnchorParts;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
use std::mem::{size_of, take};

#[derive(Clone, Copy)]
enum Slot { CellAttrs, FormulaAttrs, FormulaChildren, CellChildren }

/// 📚 Retains each funded vector until the anchor takes it or the original caller retires it.
#[derive(Default)]
pub struct ArrayAnchorBacking {
    cell_attrs: Vec<XmlAttr>,
    formula_attrs: Vec<XmlAttr>,
    formula_children: Vec<XmlNode>,
    cell_children: Vec<XmlNode>,
    row: bool,
    closing: bool,
    failed: bool,
}

impl ArrayAnchorBacking {
    pub(super) fn for_row() -> Self {
        let mut backing = Self::default();
        backing.row = true;
        backing
    }
    /// 📏 Quotes precisely one empty vector allocation.
    pub fn next_demand(&self) -> Option<RetirementDemand> {
        if self.closing || self.failed { return None; }
        let capacity_bytes = match self.next_slot()? {
            Slot::CellAttrs => size_of::<XmlAttr>(),
            Slot::FormulaAttrs => 2 * size_of::<XmlAttr>(),
            Slot::FormulaChildren | Slot::CellChildren => size_of::<XmlNode>(),
        };
        Some(RetirementDemand {
            copy_bytes: size_of::<Vec<XmlAttr>>() + size_of::<bool>(), capacity_bytes, depth: 1, ..Default::default()
        })
    }

    /// 💾 Admits one empty buffer and records its actual capacity.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.closing || self.failed { return Err(ValueError::invariant("array XML backing requires a live owner")); }
        let Some(demand) = self.next_demand() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        if effect.actual().is_some() { return Err(ValueError::invariant("array XML backing allocation marker is occupied")); }
        let grant = effect.grant();
        if !retained_clone_grant_admits(grant, demand) || !effect.performed(1)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        let result = match self.next_slot().expect("quoted array XML slot") {
            Slot::CellAttrs => allocate(&mut self.cell_attrs, 1, effect),
            Slot::FormulaAttrs => allocate(&mut self.formula_attrs, 2, effect),
            Slot::FormulaChildren => allocate(&mut self.formula_children, 1, effect),
            Slot::CellChildren => allocate(&mut self.cell_children, 1, effect),
        };
        let mut receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        match result {
            Ok(actual) => receipt.retained_capacity_bytes = actual,
            Err(error) => {
                self.failed = true;
                return Err(error.with_retained_progress(receipt));
            }
        }
        if receipt.retained_capacity_bytes < demand.capacity_bytes || receipt.retained_capacity_bytes > grant.maximum_capacity_bytes {
            self.failed = true;
            return Err(ValueError::invariant("array XML backing differed from its grant").with_retained_progress(receipt));
        }
        Ok(if self.next_slot().is_none() { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
    }

    pub(super) fn ready(&self) -> bool { !self.closing && !self.failed && self.next_slot().is_none() }

    pub(super) fn is_empty(&self) -> bool { self.last_slot().is_none() }

    /// 🫴 Quotes transfer of all four fixed headers without copying any reserved backing.
    pub fn transfer_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 8 * size_of::<Vec<XmlAttr>>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// 📤 Hands the exact empty buffers to the matching anchor input without replacing live storage.
    pub fn transfer(&mut self, parts: &mut ArrayAnchorParts, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.row || !self.ready() ||
            parts.cell_attrs.capacity() != 0 || parts.formula_attrs.capacity() != 0 ||
            parts.formula_children.capacity() != 0 || parts.cell_children.capacity() != 0
        {
            return Err(ValueError::invariant("array XML backing is not ready to transfer"));
        }
        let demand = Self::transfer_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        self.move_into(parts);
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    pub(super) fn move_into(&mut self, parts: &mut ArrayAnchorParts) {
        parts.cell_attrs = take(&mut self.cell_attrs);
        parts.formula_attrs = take(&mut self.formula_attrs);
        parts.formula_children = take(&mut self.formula_children);
        parts.cell_children = take(&mut self.cell_children);
        self.closing = true;
    }

    pub(super) fn move_into_row(&mut self) -> (Vec<XmlAttr>, Vec<XmlNode>) {
        self.closing = true;
        (take(&mut self.cell_attrs), take(&mut self.cell_children))
    }

    /// 📉 Quotes release of the newest held empty vector.
    pub fn close_demand(&self) -> RetirementDemand {
        let release_bytes = self.last_slot().map_or(0, |slot| match slot {
            Slot::CellAttrs => self.cell_attrs.capacity() * size_of::<XmlAttr>(),
            Slot::FormulaAttrs => self.formula_attrs.capacity() * size_of::<XmlAttr>(),
            Slot::FormulaChildren => self.formula_children.capacity() * size_of::<XmlNode>(),
            Slot::CellChildren => self.cell_children.capacity() * size_of::<XmlNode>(),
        });
        if self.closing && release_bytes == 0 { return RetirementDemand::default(); }
        RetirementDemand { copy_bytes: size_of::<Vec<XmlAttr>>() + size_of::<bool>(), release_bytes, depth: 1, ..Default::default() }
    }

    /// ♻️ Releases at most one exact empty buffer and seals further allocation.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let demand = self.close_demand();
        if self.closing && demand.release_bytes == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        self.closing = true;
        match self.last_slot() {
            Some(Slot::CellAttrs) => drop(take(&mut self.cell_attrs)),
            Some(Slot::FormulaAttrs) => drop(take(&mut self.formula_attrs)),
            Some(Slot::FormulaChildren) => drop(take(&mut self.formula_children)),
            Some(Slot::CellChildren) => drop(take(&mut self.cell_children)),
            None => (),
        }
        let receipt = RetainedCloneProgress {
            copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default()
        };
        Ok(if self.last_slot().is_none() { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
    }

    fn next_slot(&self) -> Option<Slot> {
        self.slots().into_iter().find_map(|(slot, present)| {
            (!present && (!self.row || matches!(slot, Slot::CellAttrs | Slot::CellChildren))).then_some(slot)
        })
    }

    fn last_slot(&self) -> Option<Slot> {
        self.slots().into_iter().rev().find_map(|(slot, present)| present.then_some(slot))
    }

    fn slots(&self) -> [(Slot, bool); 4] {
        [(Slot::CellAttrs, self.cell_attrs.capacity() > 0),
         (Slot::FormulaAttrs, self.formula_attrs.capacity() > 0),
         (Slot::FormulaChildren, self.formula_children.capacity() > 0),
         (Slot::CellChildren, self.cell_children.capacity() > 0)]
    }
}

impl Drop for ArrayAnchorBacking {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.last_slot().is_none(), "array XML backing requires paid retirement or transfer");
    }
}

fn allocate<T>(output: &mut Vec<T>, count: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<usize, ValueError> {
    *effect.actual() = Some(0);
    output.try_reserve_exact(count).map_err(|_| ValueError::invariant("array XML backing allocation failed"))?;
    let actual = output.capacity() * size_of::<T>();
    *effect.actual() = Some(actual);
    Ok(actual)
}
