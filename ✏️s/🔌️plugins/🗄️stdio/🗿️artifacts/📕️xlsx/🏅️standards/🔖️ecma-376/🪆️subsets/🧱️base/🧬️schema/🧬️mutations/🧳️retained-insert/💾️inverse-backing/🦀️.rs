//! 💾️ Typed, independently funded inverse row storage.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};
use std::mem::{size_of, take};

/// 📦️ Original staged inverse fields and separately funded result backing.
pub struct ScalarInverseParts<T> {
    pub part_path: Option<String>,
    pub node_path: Vec<usize>,
    pub namespace: Option<String>,
    pub local_name: Option<String>,
    pub revision: Option<String>,
    pub rows: Vec<T>,
}

/// 📦️ Owns the independently funded empty inverse row allocation.
pub struct ScalarInverseBacking<T> { rows: Vec<T>, closing: bool, failed: bool }

impl<T> Default for ScalarInverseBacking<T> { fn default() -> Self { Self { rows: Vec::new(), closing: false, failed: false } } }

impl<T> ScalarInverseBacking<T> {
    /// 📏️ Quotes the single inverse row allocation.
    pub fn next_demand(&self) -> Option<RetirementDemand> {
        (size_of::<T>() != 0 && !self.closing && !self.failed && self.rows.capacity() == 0).then_some(RetirementDemand { copy_bytes: size_of::<Vec<T>>() + size_of::<bool>(), capacity_bytes: size_of::<T>(), depth: 1, ..Default::default() })
    }
    /// 💾️ Admits the actual inverse row buffer and reports its retained capacity.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if size_of::<T>() == 0 || self.closing || self.failed { return Err(ValueError::invariant("scalar inverse backing requires a live nonzero-sized owner")); }
        let Some(demand) = self.next_demand() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        if effect.actual().is_some() { return Err(ValueError::invariant("scalar inverse backing marker is occupied")); }
        let grant = effect.grant();
        if !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar inverse backing exceeded Work")); }
        *effect.actual() = Some(0);
        let result = self.rows.try_reserve_exact(1);
        let actual = self.rows.capacity() * size_of::<T>();
        *effect.actual() = Some(actual);
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
        if result.is_err() || actual < demand.capacity_bytes || actual > grant.maximum_capacity_bytes { self.failed = true; return Err(ValueError::invariant("scalar inverse backing allocation failed").with_retained_progress(receipt)); }
        Ok(RetainedCloneStep::Complete(receipt))
    }
    /// 📏️ Quotes the fixed transfer of the empty inverse vector header.
    pub fn transfer_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * size_of::<Vec<T>>() + size_of::<bool>(), depth: 1, ..Default::default() } }
    /// 📤️ Transfers only empty paid backing, leaving staged inverse fields untouched.
    pub fn transfer(&mut self, parts: &mut ScalarInverseParts<T>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if size_of::<T>() == 0 || self.closing || self.failed || self.rows.capacity() == 0 || parts.rows.capacity() != 0 { return Err(ValueError::invariant("scalar inverse backing is not ready to transfer")); }
        let demand = Self::transfer_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar inverse backing transfer exceeded Work")); }
        parts.rows = take(&mut self.rows); self.closing = true;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 📉️ Quotes release of the original empty backing.
    pub fn close_demand(&self) -> RetirementDemand {
        if size_of::<T>() == 0 || (self.closing && self.rows.capacity() == 0) { return RetirementDemand::default(); }
        RetirementDemand { copy_bytes: size_of::<Vec<T>>() + size_of::<bool>(), release_bytes: self.rows.capacity() * size_of::<T>(), depth: 1, ..Default::default() }
    }
    /// ♻️ Returns the held empty allocation without touching any mutation input.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let demand = self.close_demand();
        if size_of::<T>() == 0 || (self.closing && demand.release_bytes == 0) { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("scalar inverse backing close exceeded Work")); }
        drop(take(&mut self.rows)); self.closing = true;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }))
    }
}
impl<T> Drop for ScalarInverseBacking<T> { fn drop(&mut self) { assert!(std::thread::panicking() || size_of::<T>() == 0 || self.rows.capacity() == 0, "scalar inverse backing requires paid retirement or transfer"); } }

/// 📉️ Quotes the return of a transferred but still empty inverse row allocation.
pub fn scalar_inverse_parts_close_demand<T>(parts: &ScalarInverseParts<T>) -> Result<RetirementDemand, ValueError> {
    if !parts.rows.is_empty() { return Err(ValueError::invariant("scalar inverse parts contain a constructed row")); }
    let release_bytes = parts.rows.capacity() * size_of::<T>();
    Ok(if release_bytes == 0 { RetirementDemand::default() } else { RetirementDemand { copy_bytes: size_of::<Vec<T>>(), release_bytes, depth: 1, ..Default::default() } })
}
/// ♻️ Releases only transferred empty backing, preserving staged inverse fields.
pub fn close_scalar_inverse_parts<T>(parts: &mut ScalarInverseParts<T>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    let demand = scalar_inverse_parts_close_demand(parts)?;
    if demand.release_bytes == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
    if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
    if !effect.performed(1)? { return Err(ValueError::invariant("scalar staged inverse backing close exceeded Work")); }
    drop(take(&mut parts.rows));
    Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }))
}
