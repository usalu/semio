//! 🧮️ Incremental sorting and reference checks over the original STEP identity rows.
use semio_framework_value::ValueError;
fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetireOwned, RetirementDemand, ValueRefusalKind};
use std::mem::size_of;

pub type IdentityRow = (u64, usize);

pub type PagedIdentityRows = semio_framework_value::PagedList<IdentityRow, { 256 * 1024 * 1024 / 8 }>;

trait IdentityRows {
    fn len(&self) -> usize;
    fn row(&self, index: usize) -> IdentityRow;
    fn swap(&mut self, a: usize, b: usize);
}

impl IdentityRows for [IdentityRow] {
    fn len(&self) -> usize { <[IdentityRow]>::len(self) }
    fn row(&self, index: usize) -> IdentityRow { self[index] }
    fn swap(&mut self, a: usize, b: usize) { <[IdentityRow]>::swap(self, a, b) }
}

impl IdentityRows for PagedIdentityRows {
    fn len(&self) -> usize { PagedIdentityRows::len(self) }
    fn row(&self, index: usize) -> IdentityRow { *self.get(index).expect("occupied STEP identity row") }
    fn swap(&mut self, a: usize, b: usize) {
        let left = self.row(a);
        let right = self.row(b);
        *self.get_mut(a).expect("occupied STEP identity row") = right;
        *self.get_mut(b).expect("occupied STEP identity row") = left;
    }
}


#[derive(Clone, Copy, RetireOwned)]
enum Resume {
    Heap(usize),
    Extract(usize),
}

#[derive(Clone, Copy, Default, RetireOwned)]
enum Phase {
    #[default]
    Start,
    Sift { root: usize, end: usize, resume: Resume },
    Heap(usize),
    Extract(usize),
    Duplicate(usize),
    Reference { index: usize, low: usize, high: usize },
    Complete,
}

impl From<Resume> for Phase {
    fn from(resume: Resume) -> Self {
        match resume {
            Resume::Heap(root) => Self::Heap(root),
            Resume::Extract(end) => Self::Extract(end),
        }
    }
}

/// 🔎️ Retains one heap edge or binary search position between original decoder turns.
#[derive(Default, RetireOwned)]
pub struct IdentityFrontier(Phase);

impl IdentityFrontier {
    pub fn complete(&self) -> bool { matches!(self.0, Phase::Complete) }

    pub fn sorted(&self, total: usize) -> usize {
        match self.0 {
            Phase::Extract(end) | Phase::Sift { resume: Resume::Extract(end), .. } => total.saturating_sub(end + 1),
            Phase::Duplicate(_) | Phase::Reference { .. } | Phase::Complete => total,
            _ => 0,
        }
    }

    fn next_reference(index: usize, ids: usize) -> Phase {
        Phase::Reference { index, low: 0, high: ids }
    }

    fn advance<R: IdentityRows + ?Sized>(&mut self, ids: &mut R, refs: &[IdentityRow]) -> Option<(usize, ValueError)> {
        self.0 = match self.0 {
            Phase::Start => Phase::Heap(ids.len() / 2),
            Phase::Heap(0) => Phase::Extract(ids.len().saturating_sub(1)),
            Phase::Heap(remaining) => Phase::Sift { root: remaining - 1, end: ids.len(), resume: Resume::Heap(remaining - 1) },
            Phase::Extract(0) => Phase::Duplicate(1),
            Phase::Extract(end) => {
                ids.swap(0, end);
                Phase::Sift { root: 0, end, resume: Resume::Extract(end - 1) }
            },
            Phase::Sift { root, end, resume } => {
                let left = root.saturating_mul(2).saturating_add(1);
                if left >= end {
                    resume.into()
                } else {
                    let child = left + usize::from(left + 1 < end && ids.row(left).0 < ids.row(left + 1).0);
                    if ids.row(root).0 < ids.row(child).0 {
                        ids.swap(root, child);
                        Phase::Sift { root: child, end, resume }
                    } else {
                        resume.into()
                    }
                }
            },
            Phase::Duplicate(index) if index >= ids.len() => Self::next_reference(0, ids.len()),
            Phase::Duplicate(index) => {
                if ids.row(index - 1).0 == ids.row(index).0 {
                    return Some((ids.row(index).1, invalid("STEP instance identifiers must be unique")));
                }
                Phase::Duplicate(index + 1)
            },
            Phase::Reference { index, .. } if index == refs.len() => Phase::Complete,
            Phase::Reference { index, low, high } => {
                let (id, offset) = refs[index];
                if low >= high { return Some((offset, invalid("STEP reference has no instance target"))); }
                let middle = low + (high - low) / 2;
                match ids.row(middle).0.cmp(&id) {
                    std::cmp::Ordering::Less => Phase::Reference { index, low: middle + 1, high },
                    std::cmp::Ordering::Greater => Phase::Reference { index, low, high: middle },
                    std::cmp::Ordering::Equal => Self::next_reference(index + 1, ids.len()),
                }
            },
            Phase::Complete => Phase::Complete,
        };
        None
    }

    pub fn demand(&self) -> (RetirementDemand, u64) {
        let (row_bytes, work) = match self.0 {
            Phase::Sift { .. } => (4 * size_of::<u64>() + 2 * size_of::<IdentityRow>(), 4),
            Phase::Extract(end) if end != 0 => (2 * size_of::<IdentityRow>(), 2),
            Phase::Duplicate(_) => (2 * size_of::<u64>() + size_of::<usize>(), 2),
            Phase::Reference { .. } => (size_of::<IdentityRow>() + size_of::<u64>(), 2),
            _ => (0, 1),
        };
        (RetirementDemand { copy_bytes: size_of::<Phase>() + row_bytes, depth: 2, ..Default::default() }, work)
    }

    /// 🧮️ Quotes the shared heap frontier plus the maximum indexed path taken by this step.
    pub fn paged_demand(&self, ids: &PagedIdentityRows) -> Result<(RetirementDemand, u64), ValueError> {
        let (mut demand, mut work) = self.demand();
        let traversals = match self.0 {
            Phase::Sift { .. } => 8,
            Phase::Extract(end) if end != 0 => 4,
            Phase::Duplicate(index) if index < ids.len() => 3,
            _ => 0,
        };
        if traversals != 0 {
            let last = ids.len().checked_sub(1).ok_or_else(|| invalid("STEP paged identity frontier has no rows"))?;
            demand.depth = demand.depth.max(ids.next_get_depth_demand(last)?);
            work += traversals * ids.get_source_work_demand(last)?;
        }
        Ok((demand, work))
    }

    /// 🧾️ Sorts one original heap edge over bounded paged identity rows.
    pub fn advance_paged(&mut self, ids: &mut PagedIdentityRows, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let (demand, work) = self.paged_demand(ids)?;
        if !effect.funds(demand, work)? { return Ok(None); }
        if !effect.performed(work)? {
            return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "STEP identity frontier exceeded original Work"));
        }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        if let Some((_, error)) = self.advance(ids, &[]) { return Err(error.with_retained_progress(progress)); }
        Ok(Some(progress))
    }

    /// 👣️ Advances one bounded heap edge or reference-search frontier.
    /// 📍️ Identifies the selected original source offset before an adapted slice step.
    pub fn selected_offset(&self,ids:&[IdentityRow],refs:&[IdentityRow])->Option<usize>{match self.0{Phase::Duplicate(index) if index<ids.len()=>Some(ids[index].1),Phase::Reference{index,..} if index<refs.len()=>Some(refs[index].1),_=>None}}
    /// 👣️ Advances one original bounded slice frontier without allocating.
    pub fn advance_slice(&mut self,ids:&mut [IdentityRow],refs:&[IdentityRow])->Option<(usize,ValueError)>{self.advance(ids,refs)}
}
