//! 📦️ Funded same-leaf spans for retained byte lists.
use super::{Page, PagedList, PagedListError, PagedListRefusalKind};
use semio_framework_value_control_contract::{
    retained_clone_grant_admits, RetainedAllocationEffect, RetainedCloneProgress,
    RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind,
};
use std::mem::size_of;

const MAX_SPAN: usize = 4096;

fn overflow() -> PagedListError {
    PagedListError {
        kind: PagedListRefusalKind::OwnershipLimit,
        reason: "original byte span extent overflow",
    }
}

fn pay(effect: &mut RetainedAllocationEffect<'_>, work: u64) -> Result<(), ValueError> {
    if effect.performed(work)? {
        Ok(())
    } else {
        Err(ValueError::literal(ValueRefusalKind::WorkLimit, "original byte span exceeded Work"))
    }
}

impl<const N: usize> PagedList<u8, N> {
    /// 🔋 Quotes the path to one occupied byte span. The caller budgets any later access to the returned bytes.
    pub fn byte_span_source_work_demand(&self, index: usize, maximum_bytes: usize) -> Result<u64, PagedListError> {
        if index == self.length || maximum_bytes == 0 && index < self.length {
            return Ok(0);
        }
        self.get_source_work_demand(index)
    }

    /// 🫴 Borrows up to one page of original bytes without copying or allocating.
    pub fn byte_span_source_step(
        &self,
        index: usize,
        maximum_bytes: usize,
        maximum_work: u64,
    ) -> RetainedWorkOutcome<Option<&[u8]>, PagedListError> {
        if index == self.length || maximum_bytes == 0 && index < self.length {
            return RetainedWorkOutcome { result: Ok(None), work: 0 };
        }
        self.get_source_leaf_step(index, maximum_work, |items, offset| {
            let tail = items.get(offset..)?;
            let count = maximum_bytes.min(MAX_SPAN).min(self.length - index).min(tail.len());
            (count > 0).then(|| &tail[..count])
        })
    }

    /// 📏️ Quotes the largest bounded prefix in the current reserved leaf, without allocating.
    pub fn reserved_byte_span_quote(
        &self,
        maximum: usize,
    ) -> Result<(usize, RetirementDemand, u64), PagedListError> {
        if maximum == 0 || !self.has_reserved_slot() {
            return Ok((0, RetirementDemand::default(), 0));
        }
        let remaining = self.capacity.checked_sub(self.length).ok_or_else(overflow)?;
        let in_leaf = self.page_items() - self.length % self.page_items();
        let count = maximum.min(MAX_SPAN).min(remaining).min(in_leaf);
        let copy_bytes = count.checked_add(2 * size_of::<usize>()).ok_or_else(overflow)?;
        let work = self.push_reserved_source_work_demand()?
            .checked_add(count as u64).ok_or_else(overflow)?;
        Ok((count, RetirementDemand {
            copy_bytes,
            depth: self.height() + 3,
            ..Default::default()
        }, work))
    }

    /// 🫗️ Copies one borrowed span into its original reserved leaf under the real effect.
    pub fn append_reserved_byte_span_effect(
        &mut self,
        source: &[u8],
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(usize, RetainedCloneProgress)>> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            let (offered, quote, work) = self.reserved_byte_span_quote(source.len())?;
            if offered == 0 {
                return Ok(None);
            }
            let grant = effect.grant();
            let fixed_copy = quote.copy_bytes - offered;
            let path_work = work - offered as u64;
            let available_work = effect.remaining_work_units()?;
            let work_bytes = available_work.saturating_sub(path_work).min(MAX_SPAN as u64) as usize;
            let count = offered
                .min(grant.maximum_items)
                .min(grant.maximum_copy_bytes.saturating_sub(fixed_copy))
                .min(work_bytes);
            let demand = RetirementDemand { copy_bytes: fixed_copy + count, ..quote };
            if count == 0 || !retained_clone_grant_admits(grant, demand) {
                return Ok(None);
            }

            let index = self.length;
            let page_items = self.page_items();
            let page = index / page_items;
            let root_height = self.height();
            pay(effect, 1)?;
            let mut remainder = page;
            let mut page_height = 0;
            while remainder != 0 {
                pay(effect, 1)?;
                remainder >>= 4;
                page_height += 1;
            }
            if page_height > root_height {
                return Err(ValueError::invariant("original byte span exceeds reserved root"));
            }

            let mut link = &mut self.root;
            for height in (0..=root_height).rev() {
                pay(effect, 1)?;
                match link.first_mut() {
                    Some(Page::Branch { children, .. }) => {
                        if height == 0 {
                            return Err(ValueError::invariant("original byte span branch exceeds root"));
                        }
                        link = &mut children[Self::slot(page, height)];
                    }
                    Some(Page::Leaf { items, slots }) => {
                        if items.len() != index % page_items
                            || slots.saturating_sub(items.len()) < count
                            || items.capacity().saturating_sub(items.len()) < count
                        {
                            return Err(ValueError::invariant("original byte span leaf is not reserved"));
                        }
                        pay(effect, 1)?;
                        pay(effect, count as u64)?;
                        items.extend_from_slice(&source[..count]);
                        self.length = index + count;
                        return Ok(Some((count, RetainedCloneProgress {
                            copied_items: count,
                            copied_bytes: demand.copy_bytes,
                            ..Default::default()
                        })));
                    }
                    None => {
                        return Err(ValueError::invariant("original byte span reserved path is absent"));
                    }
                }
            }
            Err(ValueError::invariant("original byte span reserved leaf is absent"))
        })();
        let work = effect.performed_since(boundary).expect("original byte span retains its Work receipt");
        RetainedWorkOutcome { result, work }
    }
}

#[cfg(test)]
#[path = "../🧪️tests/📦span/read.rs"]
mod read_tests;
