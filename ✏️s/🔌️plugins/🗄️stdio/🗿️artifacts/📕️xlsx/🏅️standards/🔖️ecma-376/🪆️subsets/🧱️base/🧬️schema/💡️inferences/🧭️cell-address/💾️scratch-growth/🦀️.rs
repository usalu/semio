//! 📚 Resumable replacement of worksheet lookup scratch storage.
use std::mem::{size_of, take};
use semio_framework_value::{RetainedCloneProgress, ValueError};

pub struct ScratchGrowth<T> {
    identity: (usize, usize, usize),
    target: usize,
    next: Vec<T>,
    failed: bool,
}

/// 🚦 Preserves the original refusal and any admitted replacement owner.
#[derive(Debug)]
pub enum ScratchGrowthFailure {
    Invalid(&'static str),
    Work(semio_framework_value::ValueError),
    Allocation(std::collections::TryReserveError),
    AllocationRetained { error: std::collections::TryReserveError, actual: usize, copied_bytes: usize },
    AllocationExtent { actual: usize, copied_bytes: usize },
}

/// 🚦 Keeps source validation and native backing failures distinct.
#[derive(Debug)]
pub enum WorksheetScratchFailure { Source(ValueError), Growth(ScratchGrowthFailure) }

/// 🚦 Infers the next operation from the actual retained owners.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorksheetScratchPhase { Allocate, Copy, Install, CancelReplacement, RetireOriginal, RetireSelection }

impl WorksheetScratchFailure {
    /// 🧾 Converts a refusal while retaining the actual failed allocation progress.
    pub fn into_value_and_progress(self) -> (ValueError, RetainedCloneProgress) {
        let empty = RetainedCloneProgress::default();
        match self {
            Self::Source(error) | Self::Growth(ScratchGrowthFailure::Work(error)) => (error, empty),
            Self::Growth(ScratchGrowthFailure::Invalid(reason)) => (ValueError::invariant(reason), empty),
            Self::Growth(ScratchGrowthFailure::Allocation(_)) => (ValueError::invariant("worksheet scratch allocation failed"), empty),
            Self::Growth(ScratchGrowthFailure::AllocationRetained { actual, copied_bytes, .. } | ScratchGrowthFailure::AllocationExtent { actual, copied_bytes }) =>
                (ValueError::invariant("worksheet scratch retained an invalid allocation"), RetainedCloneProgress { copied_items: 1, copied_bytes, retained_capacity_bytes: actual, ..Default::default() }),
        }
    }
}

impl<T: Copy + Default> ScratchGrowth<T> {
    /// 📏 Quotes the replacement allocation and destination header before a turn.
    pub fn allocation_demand(buffer: &Vec<T>, target: usize) -> Result<semio_framework_value::RetirementDemand, ScratchGrowthFailure> {
        if target <= buffer.capacity() || size_of::<T>() == 0 { return Err(ScratchGrowthFailure::Invalid("scratch allocation target is invalid")); }
        let capacity_bytes = target.checked_mul(size_of::<T>()).ok_or(ScratchGrowthFailure::Invalid("scratch allocation extent overflow"))?;
        let copy_bytes = size_of::<Self>().checked_add(size_of::<Option<Self>>()).ok_or(ScratchGrowthFailure::Invalid("scratch allocation header overflow"))?;
        Ok(semio_framework_value::RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() })
    }

    /// 📏 Quotes one initialized destination item and its Vec length write.
    pub fn advance_demand(&self, buffer: &Vec<T>) -> Result<semio_framework_value::RetirementDemand, ScratchGrowthFailure> {
        if self.failed { return Err(ScratchGrowthFailure::Invalid("scratch allocation needs cancellation")); }
        if Self::identity(buffer) != self.identity { return Err(ScratchGrowthFailure::Invalid("scratch source identity changed")); }
        if self.next.len() == self.target { return Ok(Default::default()); }
        if self.next.len() >= self.next.capacity() { return Err(ScratchGrowthFailure::Invalid("scratch replacement has insufficient capacity")); }
        let copy_bytes = size_of::<T>().checked_add(size_of::<usize>()).ok_or(ScratchGrowthFailure::Invalid("scratch copy extent overflow"))?;
        Ok(semio_framework_value::RetirementDemand { copy_bytes, depth: 1, ..Default::default() })
    }

    /// 📏 Quotes copying one existing item while preserving the original logical length.
    pub fn advance_existing_demand(&self, buffer: &Vec<T>) -> Result<semio_framework_value::RetirementDemand, ScratchGrowthFailure> {
        if self.failed || Self::identity(buffer) != self.identity || self.next.len() > buffer.len() { return Err(ScratchGrowthFailure::Invalid("scratch source identity changed")); }
        if self.next.len() == buffer.len() { return Ok(Default::default()); }
        if self.next.len() >= self.next.capacity() { return Err(ScratchGrowthFailure::Invalid("scratch replacement has insufficient capacity")); }
        let copy_bytes = size_of::<T>().checked_add(size_of::<usize>()).ok_or(ScratchGrowthFailure::Invalid("scratch copy extent overflow"))?;
        Ok(semio_framework_value::RetirementDemand { copy_bytes, depth: 1, ..Default::default() })
    }

    /// ⏭ Copies at most one original item without initializing unused capacity.
    pub fn advance_existing_funded(&mut self, buffer: &Vec<T>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneStep, ScratchGrowthFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome};
        let boundary = effect.performed_boundary();
        let result = (|| {
            let demand = self.advance_existing_demand(buffer)?;
            if demand.depth == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let grant = effect.grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < demand.copy_bytes || effect.remaining_work_units().map_err(ScratchGrowthFailure::Work)? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1).map_err(ScratchGrowthFailure::Work)? { return Err(ScratchGrowthFailure::Invalid("scratch copy exceeded Work")); }
            self.next.push(buffer[self.next.len()]);
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            Ok(if self.next.len() == buffer.len() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
        })();
        let work = effect.performed_since(boundary).expect("scratch copy keeps its original Work receipt");
        RetainedWorkOutcome { result, work }
    }

    /// 📏 Quotes swapping a replacement that contains exactly the original items.
    pub fn finish_existing_demand(&self, buffer: &Vec<T>, old: &Option<Vec<T>>) -> Result<semio_framework_value::RetirementDemand, ScratchGrowthFailure> {
        if self.failed || old.is_some() || Self::identity(buffer) != self.identity || self.next.len() != buffer.len() { return Err(ScratchGrowthFailure::Invalid("scratch swap ownership is unavailable")); }
        let copy_bytes = size_of::<Vec<T>>().checked_mul(2).and_then(|n| n.checked_add(size_of::<Option<Vec<T>>>())).ok_or(ScratchGrowthFailure::Invalid("scratch swap header overflow"))?;
        Ok(semio_framework_value::RetirementDemand { copy_bytes, depth: 1, ..Default::default() })
    }

    /// 📤 Transfers both backings without changing the source vector's logical length.
    pub fn finish_existing_funded(&mut self, buffer: &mut Vec<T>, old: &mut Option<Vec<T>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneStep, ScratchGrowthFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome};
        let boundary = effect.performed_boundary();
        let result = (|| {
            let demand = self.finish_existing_demand(buffer, old)?;
            let grant = effect.grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < demand.copy_bytes || effect.remaining_work_units().map_err(ScratchGrowthFailure::Work)? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1).map_err(ScratchGrowthFailure::Work)? { return Err(ScratchGrowthFailure::Invalid("scratch swap exceeded Work")); }
            *old = Some(std::mem::replace(buffer, take(&mut self.next)));
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        let work = effect.performed_since(boundary).expect("scratch swap keeps its original Work receipt");
        RetainedWorkOutcome { result, work }
    }

    /// 📏 Quotes release of the replacement backing without touching the original.
    pub fn cancel_demand(&self) -> semio_framework_value::RetirementDemand {
        let release_bytes = self.retained_bytes();
        if release_bytes == 0 { return Default::default(); }
        semio_framework_value::RetirementDemand { copy_bytes: size_of::<Vec<T>>(), release_bytes, depth: 1, ..Default::default() }
    }

    /// 📏 Quotes the header transfers for a fully initialized replacement.
    pub fn finish_demand(&self, buffer: &Vec<T>, old: &Option<Vec<T>>) -> Result<semio_framework_value::RetirementDemand, ScratchGrowthFailure> {
        if self.failed || old.is_some() || Self::identity(buffer) != self.identity || self.next.len() != self.target { return Err(ScratchGrowthFailure::Invalid("scratch swap ownership is unavailable")); }
        let copy_bytes = size_of::<Vec<T>>().checked_mul(2).and_then(|n| n.checked_add(size_of::<Option<Vec<T>>>())).ok_or(ScratchGrowthFailure::Invalid("scratch swap header overflow"))?;
        Ok(semio_framework_value::RetirementDemand { copy_bytes, depth: 1, ..Default::default() })
    }

    /// 📏 Quotes the old backing and occupied owner header before release.
    pub fn retire_original_demand(old: &Option<Vec<T>>) -> Result<semio_framework_value::RetirementDemand, ScratchGrowthFailure> {
        let Some(original) = old.as_ref() else { return Ok(Default::default()); };
        let release_bytes = original.capacity().checked_mul(size_of::<T>()).ok_or(ScratchGrowthFailure::Invalid("scratch original extent overflow"))?;
        Ok(semio_framework_value::RetirementDemand { copy_bytes: size_of::<Option<Vec<T>>>(), release_bytes, depth: 1, ..Default::default() })
    }

    /// 📦 Attempts one separately admitted replacement allocation without moving the original.
    pub fn allocate_funded(buffer: &Vec<T>, target: usize, output: &mut Option<Self>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneStep, ScratchGrowthFailure> {
        Self::allocate_funded_using(buffer, target, output, effect, |next, count| next.try_reserve_exact(count))
    }

    pub fn allocate_funded_using<F>(buffer: &Vec<T>, target: usize, output: &mut Option<Self>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, allocate: F) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneStep, ScratchGrowthFailure>
    where F: FnOnce(&mut Vec<T>, usize) -> Result<(), std::collections::TryReserveError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome};
        let boundary = effect.performed_boundary();
        let result = (|| {
            if output.is_some() || effect.actual().is_some() { return Err(ScratchGrowthFailure::Invalid("scratch allocation recipient is occupied")); }
            let demand = Self::allocation_demand(buffer, target)?;
            let requested = demand.capacity_bytes;
            let copy = demand.copy_bytes;
            let grant = effect.grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || grant.maximum_capacity_bytes < requested || effect.remaining_work_units().map_err(ScratchGrowthFailure::Work)? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1).map_err(ScratchGrowthFailure::Work)? { return Err(ScratchGrowthFailure::Invalid("scratch allocation exceeded Work")); }
            let mut next = Vec::new();
            *effect.actual() = Some(0);
            let allocation = allocate(&mut next, target);
            let actual = next.capacity().checked_mul(size_of::<T>()).ok_or(ScratchGrowthFailure::Invalid("scratch actual allocation extent overflow"))?;
            *effect.actual() = Some(actual);
            if let Err(error) = allocation {
                if actual == 0 { return Err(ScratchGrowthFailure::Allocation(error)); }
                *output = Some(Self { identity: Self::identity(buffer), target, next, failed: true });
                return Err(ScratchGrowthFailure::AllocationRetained { error, actual, copied_bytes: copy });
            }
            let enough = next.is_empty() && next.capacity() >= target && actual <= grant.maximum_capacity_bytes;
            *output = Some(Self { identity: Self::identity(buffer), target, next, failed: !enough });
            if !enough { return Err(ScratchGrowthFailure::AllocationExtent { actual, copied_bytes: copy }); }
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: actual, ..Default::default() }))
        })();
        let work = effect.performed_since(boundary).expect("scratch allocation keeps its original Work receipt");
        RetainedWorkOutcome { result, work }
    }

    /// ⏭ Copies or initializes one admitted element without growing either backing.
    pub fn advance_funded(&mut self, buffer: &Vec<T>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneStep, ScratchGrowthFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome};
        let boundary = effect.performed_boundary();
        let result = (|| {
            let demand = self.advance_demand(buffer)?;
            if demand.depth == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let copy = demand.copy_bytes;
            let grant = effect.grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || effect.remaining_work_units().map_err(ScratchGrowthFailure::Work)? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1).map_err(ScratchGrowthFailure::Work)? { return Err(ScratchGrowthFailure::Invalid("scratch copy exceeded Work")); }
            let index = self.next.len();
            self.next.push(buffer.get(index).copied().unwrap_or_default());
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() };
            Ok(if self.next.len() == self.target { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
        })();
        let work = effect.performed_since(boundary).expect("scratch copy keeps its original Work receipt");
        RetainedWorkOutcome { result, work }
    }

    /// ♻ Releases only replacement backing while the original buffer remains resident.
    pub fn cancel_funded(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneStep, ScratchGrowthFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome};
        let boundary = effect.performed_boundary();
        let result = (|| {
            let demand = self.cancel_demand();
            if demand.depth == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let released = demand.release_bytes;
            let copy = demand.copy_bytes;
            let grant = effect.grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || grant.maximum_release_bytes < released || effect.remaining_work_units().map_err(ScratchGrowthFailure::Work)? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1).map_err(ScratchGrowthFailure::Work)? { return Err(ScratchGrowthFailure::Invalid("scratch cancellation exceeded Work")); }
            self.next = Vec::new();
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, released_bytes: released, ..Default::default() }))
        })();
        let work = effect.performed_since(boundary).expect("scratch cancellation keeps its original Work receipt");
        RetainedWorkOutcome { result, work }
    }

    /// 📤 Transfers both original headers without freeing either allocation.
    pub fn finish_funded(&mut self, buffer: &mut Vec<T>, old: &mut Option<Vec<T>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneStep, ScratchGrowthFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome};
        let boundary = effect.performed_boundary();
        let result = (|| {
            let copy = self.finish_demand(buffer, old)?.copy_bytes;
            let grant = effect.grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || effect.remaining_work_units().map_err(ScratchGrowthFailure::Work)? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1).map_err(ScratchGrowthFailure::Work)? { return Err(ScratchGrowthFailure::Invalid("scratch swap exceeded Work")); }
            *old = Some(std::mem::replace(buffer, take(&mut self.next)));
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
        })();
        let work = effect.performed_since(boundary).expect("scratch swap keeps its original Work receipt");
        RetainedWorkOutcome { result, work }
    }

    /// ♻ Releases the separately retained original backing after its release is admitted.
    pub fn retire_original_funded(old: &mut Option<Vec<T>>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneStep, ScratchGrowthFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome};
        let boundary = effect.performed_boundary();
        let result = (|| {
            let demand = Self::retire_original_demand(old)?;
            if demand.depth == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let released = demand.release_bytes;
            let copy = demand.copy_bytes;
            let grant = effect.grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || grant.maximum_release_bytes < released || effect.remaining_work_units().map_err(ScratchGrowthFailure::Work)? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1).map_err(ScratchGrowthFailure::Work)? { return Err(ScratchGrowthFailure::Invalid("scratch original retirement exceeded Work")); }
            *old = None;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, released_bytes: released, ..Default::default() }))
        })();
        let work = effect.performed_since(boundary).expect("scratch original retirement keeps its original Work receipt");
        RetainedWorkOutcome { result, work }
    }

    /// 🚦 Reports retained backing that may only be cancelled after an allocation refusal.
    pub fn is_cancel_only(&self) -> bool { self.failed }

    pub fn initialized(&self) -> usize { self.next.len() }

    fn identity(buffer: &Vec<T>) -> (usize, usize, usize) {
        (buffer.as_ptr() as usize, buffer.len(), buffer.capacity())
    }

    /// 📦 Reserves replacement backing while leaving the original buffer intact.
    pub fn allocate(buffer: &Vec<T>, target: usize) -> Result<Self, std::collections::TryReserveError> {
        debug_assert!(target > buffer.capacity());
        let mut next = Vec::new();
        next.try_reserve_exact(target)?;
        Ok(Self { identity: Self::identity(buffer), target, next, failed: false })
    }

    pub fn retained_bytes(&self) -> usize { self.next.capacity() * size_of::<T>() }

    /// ⏭ Initializes only a bounded prefix, copying original elements before zero defaults.
    pub fn advance(&mut self, buffer: &Vec<T>, maximum_items: usize) -> Option<usize> {
        if Self::identity(buffer) != self.identity { return None; }
        let start = self.next.len();
        let count = maximum_items.min(self.target - start);
        if count == 0 { return Some(0); }
        let end = start + count;
        let old_end = end.min(buffer.len());
        if start < old_end { self.next.extend_from_slice(&buffer[start..old_end]); }
        self.next.resize(end, T::default());
        Some(count)
    }

    /// 📤 Transfers initialized backing only after every destination item is ready.
    pub fn finish(&mut self, buffer: &mut Vec<T>) -> bool {
        if Self::identity(buffer) != self.identity || self.next.len() != self.target { return false; }
        *buffer = take(&mut self.next);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn growth_retains_input_through_every_copy_cut() {
        let case: Vec<_> = include_str!("🧪️cases.tsv").trim_end().split('\t').collect();
        let parse = |text: &str| text.split(',').map(|value| value.parse::<u16>().unwrap()).collect::<Vec<_>>();
        let source = parse(case[0]);
        let target = case[1].parse::<usize>().unwrap();
        let expected = parse(case[2]);
        assert_eq!(expected.len(), target);
        for stop in 0..=expected.len() {
            let mut original = source.clone();
            let pointer = original.as_ptr();
            let mut growth = ScratchGrowth::allocate(&original, target).unwrap();
            assert!(growth.retained_bytes() >= size_of_val(expected.as_slice()));
            assert_eq!(growth.advance(&source, 1), None);
            for _ in 0..stop {
                assert_eq!(growth.advance(&original, 0), Some(0));
                assert_eq!(growth.advance(&original, 1), Some(1));
                assert_eq!(original.as_ptr(), pointer);
                assert_eq!(original, source);
            }
            assert_eq!(growth.finish(&mut original), stop == expected.len());
            if stop == expected.len() { assert_eq!(original, expected); }
            else { assert_eq!(original.as_ptr(), pointer); }
        }
    }
}

#[path = "native-validation.rs"]
pub mod native_validation;
