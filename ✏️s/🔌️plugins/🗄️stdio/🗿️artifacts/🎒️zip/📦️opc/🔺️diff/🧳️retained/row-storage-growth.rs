//! 📚 Holds exact replacement row storage until a private candidate can settle or reverse.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, native_decoding::allocate_empty_vec, retained_clone::retained_clone_grant_admits};
use std::mem::{ManuallyDrop, size_of};

pub trait GrowthBacking<Row> {
    fn rows(&self) -> &[Row];
    fn replace(&mut self, index: usize, row: Row) -> Result<Row, Row>;
    fn exchange(&mut self, replacement: &mut Vec<Row>);
}

impl<Row> GrowthBacking<Row> for Vec<Row> {
    fn rows(&self) -> &[Row] { self }
    fn replace(&mut self, index: usize, row: Row) -> Result<Row, Row> {
        let Some(slot) = self.get_mut(index) else { return Err(row); };
        Ok(std::mem::replace(slot, row))
    }
    fn exchange(&mut self, replacement: &mut Vec<Row>) { std::mem::swap(self, replacement); }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Disposition { Active, Returning, Discarding }

pub struct PaidRowGrowth<Row> {
    original_backing: usize,
    backing: usize,
    length: usize,
    moved: usize,
    disposition: Disposition,
    next: ManuallyDrop<Option<Vec<Row>>>,
    old: ManuallyDrop<Option<Vec<Row>>>,
}

impl<Row> PaidRowGrowth<Row> {
    pub fn new(rows: &[Row]) -> Self {
        let backing = rows.as_ptr() as usize;
        Self { original_backing: backing, backing, length: rows.len(), moved: 0, disposition: Disposition::Active, next: ManuallyDrop::new(None), old: ManuallyDrop::new(None) }
    }

    pub fn installed(&self) -> bool { self.old.is_some() }

    pub fn matches(&self, rows: &[Row]) -> bool {
        rows.len() == self.length && rows.as_ptr() as usize == self.backing
    }

    pub fn verifies_install(&self, original: usize, length: usize, rows: &Vec<Row>) -> bool {
        self.verifies_backing_install(original, length, rows, rows.capacity())
    }

    pub fn verifies_backing_install(&self, original: usize, length: usize, rows: &[Row], capacity: usize) -> bool {
        self.disposition == Disposition::Active && self.original_backing == original && self.length == length
            && self.moved == length && self.matches(rows) && capacity > length
            && self.old.as_ref().is_some_and(|old| old.as_ptr() as usize == original && old.len() == length)
    }

    pub fn quote(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if self.disposition != Disposition::Active { return Err(changed()); }
        if self.installed() { return Ok((RetirementDemand::default(), 0)); }
        let demand = if self.next.is_none() {
            let count = self.length.checked_add(1).ok_or_else(changed)?;
            RetirementDemand { capacity_bytes: storage_bytes::<Row>(count)?, ..fixed(size_of::<Option<Vec<Row>>>()) }
        } else if self.moved < self.length {
            fixed(2 * size_of::<Row>() + 2 * size_of::<usize>())
        } else {
            fixed(2 * size_of::<Vec<Row>>() + 2 * size_of::<Option<Vec<Row>>>() + size_of::<usize>())
        };
        Ok((demand, 1))
    }

    pub fn advance(&mut self, rows: &mut impl GrowthBacking<Row>, placeholder: impl FnOnce() -> Row, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if !self.matches(rows.rows()) { return Err(changed()); }
        let (demand, work) = self.quote()?;
        if work == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if !paid(effect, demand, work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if self.next.is_none() {
            let count = self.length.checked_add(1).ok_or_else(changed)?;
            let next = allocate_empty_vec(count, effect.actual()).map_err(|error| error.with_retained_progress(progress(demand, 0)))?;
            *self.next = Some(next);
            return Ok(RetainedCloneStep::Progress(progress(demand, demand.capacity_bytes)));
        }
        let next = self.next.as_mut().expect("paid row storage");
        if self.moved < self.length {
            assert!(next.len() < next.capacity());
            let row = rows.replace(self.moved, placeholder()).map_err(|_| changed().with_retained_progress(progress(demand, 0)))?;
            next.push(row);
            self.moved += 1;
            return Ok(RetainedCloneStep::Progress(progress(demand, 0)));
        }
        let mut replacement = self.next.take().expect("fully staged row storage");
        rows.exchange(&mut replacement);
        *self.old = Some(replacement);
        self.backing = rows.rows().as_ptr() as usize;
        Ok(RetainedCloneStep::Complete(progress(demand, 0)))
    }

    pub fn discard_quote(&self, row_release: impl FnOnce(&Row) -> Result<usize, ValueError>) -> Result<(RetirementDemand, u64), ValueError> {
        self.discard_nested_quote(|row| row_release(row).map(row_retirement::<Row>))
    }

    pub fn discard_nested_quote(&self, row_release: impl FnOnce(&Row) -> Result<RetirementDemand, ValueError>) -> Result<(RetirementDemand, u64), ValueError> {
        let Some(rows) = self.next.as_ref().or(self.old.as_ref()) else { return Ok((RetirementDemand::default(), 0)); };
        let mut demand = if let Some(row) = rows.last() {
            row_release(row)?
        } else {
            RetirementDemand { release_bytes: storage_bytes::<Row>(rows.capacity())?, ..fixed(size_of::<Option<Vec<Row>>>()) }
        };
        demand.copy_bytes += size_of::<Disposition>();
        Ok((demand, 1))
    }

    pub fn discard(&mut self, row_release: impl FnOnce(&Row) -> Result<usize, ValueError>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.discard_nested(|row| row_release(row).map(row_retirement::<Row>), |_| true, effect)
    }

    pub fn discard_nested(
        &mut self, row_release: impl FnOnce(&Row) -> Result<RetirementDemand, ValueError>,
        release_child: impl FnOnce(&mut Row) -> bool, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        let (demand, work) = self.discard_nested_quote(row_release)?;
        if work == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if !paid(effect, demand, work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        self.disposition = Disposition::Discarding;
        let slot = if self.next.is_some() { &mut self.next } else { &mut self.old };
        let rows = slot.as_mut().expect("quoted detached row storage");
        if let Some(row) = rows.last_mut() {
            if release_child(row) { drop(rows.pop()); }
        } else { drop(slot.take()); }
        Ok(RetainedCloneStep::Progress(progress(demand, 0)))
    }

    pub fn reverse_quote(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if self.disposition == Disposition::Discarding { return Err(changed()); }
        let mut demand = if self.installed() {
            fixed(2 * size_of::<Vec<Row>>() + 2 * size_of::<Option<Vec<Row>>>() + size_of::<usize>())
        } else if self.moved != 0 {
            fixed(2 * size_of::<Row>() + 2 * size_of::<usize>())
        } else if let Some(next) = self.next.as_ref() {
            RetirementDemand { release_bytes: storage_bytes::<Row>(next.capacity())?, ..fixed(size_of::<Option<Vec<Row>>>()) }
        } else {
            return Ok((RetirementDemand::default(), 0));
        };
        demand.copy_bytes += size_of::<Disposition>();
        Ok((demand, 1))
    }

    pub fn reverse(&mut self, rows: &mut impl GrowthBacking<Row>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if !self.matches(rows.rows()) { return Err(changed()); }
        let (demand, work) = self.reverse_quote()?;
        if work == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
        if !paid(effect, demand, work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        self.disposition = Disposition::Returning;
        if let Some(mut old) = self.old.take() {
            rows.exchange(&mut old);
            *self.next = Some(old);
            self.backing = rows.rows().as_ptr() as usize;
        } else if self.moved != 0 {
            let index = self.moved - 1;
            let next = self.next.as_mut().expect("partly staged row storage");
            let row = next.pop().expect("staged row");
            match rows.replace(index, row) {
                Ok(placeholder) => {
                    drop(placeholder);
                    self.moved = index;
                }
                Err(row) => {
                    next.push(row);
                    return Err(changed().with_retained_progress(progress(demand, 0)));
                }
            }
        } else {
            drop(self.next.take());
        }
        Ok(RetainedCloneStep::Progress(progress(demand, 0)))
    }
}

impl<Row> Drop for PaidRowGrowth<Row> {
    fn drop(&mut self) {
        let empty = self.next.is_none() && self.old.is_none();
        assert!(std::thread::panicking() || empty, "replacement rows require paid disposal or reversal");
        if empty { unsafe { ManuallyDrop::drop(&mut self.next); ManuallyDrop::drop(&mut self.old); } }
    }
}

fn row_retirement<Row>(release_bytes: usize) -> RetirementDemand {
    RetirementDemand { release_bytes, ..fixed(2 * size_of::<Row>() + size_of::<usize>()) }
}

fn storage_bytes<Row>(capacity: usize) -> Result<usize, ValueError> { capacity.checked_mul(size_of::<Row>()).ok_or_else(changed) }

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }

fn paid(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work && effect.performed(work)?)
}

fn progress(demand: RetirementDemand, retained_capacity_bytes: usize) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes, released_bytes: demand.release_bytes }
}

fn changed() -> ValueError { ValueError::invariant("private OPC row storage identity changed") }
