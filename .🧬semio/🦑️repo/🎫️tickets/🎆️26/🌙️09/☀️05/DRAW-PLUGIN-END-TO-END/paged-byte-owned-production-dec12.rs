//! 📖️ Reads an exclusive byte source and restores its original radix pages.

use super::{FANOUT, Page, PagedList};
use semio_framework_value_control_contract::{
    RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind,
};
use std::mem::{ManuallyDrop, size_of, take};

const STACK: usize = usize::BITS as usize / 4 + 2;
const INDEX: usize = size_of::<usize>();
const LINK: usize = size_of::<Vec<Page<u8>>>();

struct Frame {
    parent: Vec<Page<u8>>,
    slot: usize,
}

#[derive(Clone, Copy)]
enum Action {
    Open,
    Descend,
    Skip,
    Read(usize),
    Rejoin,
    Restore,
    Seal,
    Complete,
}

impl Action {
    fn demand(self, count: usize) -> RetirementDemand {
        let copy_bytes = match self {
            Self::Open => 2 * LINK,
            Self::Descend | Self::Rejoin => 2 * LINK + 2 * size_of::<Option<Frame>>() + 2 * INDEX,
            Self::Skip => INDEX,
            Self::Read(_) => 2 * INDEX + count,
            Self::Restore => 2 * LINK + size_of::<bool>(),
            Self::Seal => size_of::<bool>(),
            Self::Complete => return RetirementDemand::default(),
        };
        RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
    }
}

/// 🪢️ Holds the exact source exclusively while its radix path is detached.
pub struct PagedByteOwnedCursor<const N: usize> {
    owner: ManuallyDrop<Option<PagedList<u8, N>>>,
    current: ManuallyDrop<Vec<Page<u8>>>,
    frames: ManuallyDrop<[Option<Frame>; STACK]>,
    depth: usize,
    index: usize,
    read: usize,
    closing: bool,
    ready: bool,
}

impl<const N: usize> PagedByteOwnedCursor<N> {
    /// 📏️ Quotes the original list transfer and fixed inline cursor state.
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Self>() + 2 * size_of::<PagedList<u8, N>>(),
            depth: 1, ..Default::default() }
    }

    /// 🌱️ Admits the exact list, leaving empty storage in its enclosing owner.
    pub fn begin(source: &mut PagedList<u8, N>, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<(Option<Self>, RetainedCloneProgress), ValueError>
    {
        let demand = Self::birth_demand();
        if !admit(effect, demand, 1)? {
            return Ok((None, Default::default()));
        }
        let owner = take(source);
        let ready = owner.is_empty();
        let cursor = Self {
            owner: ManuallyDrop::new(Some(owner)),
            current: ManuallyDrop::new(Vec::new()),
            frames: ManuallyDrop::new(std::array::from_fn(|_| None)),
            depth: 0, index: 0, read: 0, closing: false, ready,
        };
        Ok((Some(cursor), progress(demand)))
    }

    fn action(&self) -> Result<Action, ValueError> {
        if self.ready {
            return Ok(Action::Complete);
        }
        let owner = self.owner.as_ref().ok_or_else(invariant)?;
        if self.closing || self.read == owner.len() {
            return Ok(if self.depth != 0 { Action::Rejoin }
                else if !self.current.is_empty() { Action::Restore }
                else { Action::Seal });
        }
        if self.current.is_empty() {
            return if owner.root.is_empty() { Err(invariant()) } else { Ok(Action::Open) };
        }
        if self.current.len() != 1 {
            return Err(invariant());
        }
        match &self.current[0] {
            Page::Branch { children, .. } if self.index < FANOUT => {
                if children[self.index].is_empty() {
                    Ok(Action::Skip)
                } else if self.depth < STACK {
                    Ok(Action::Descend)
                } else {
                    Err(invariant())
                }
            }
            Page::Leaf { items, .. } if self.index < items.len() =>
                Ok(Action::Read((items.len() - self.index).min(owner.len() - self.read))),
            _ if self.depth != 0 => Ok(Action::Rejoin),
            _ => Err(invariant()),
        }
    }

    /// 📐️ Quotes the next structural transition or a one-byte read.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        let action = self.action()?;
        Ok(action.demand(usize::from(matches!(action, Action::Read(_)))))
    }

    /// ▶️ Pays one structural transition or a contiguous run in a single payload page.
    pub fn step(&mut self, target: &mut [u8], effect: &mut RetainedAllocationEffect<'_>)
        -> Result<(RetainedCloneProgress, usize), ValueError>
    {
        let action = self.action()?;
        let (count, work) = match action {
            Action::Complete => return Ok((Default::default(), 0)),
            Action::Read(available) => {
                let copy = effect.grant().maximum_copy_bytes.saturating_sub(2 * INDEX);
                let work = usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX);
                let count = available.min(copy).min(work).min(target.len());
                if count == 0 {
                    return Ok((Default::default(), 0));
                }
                (count, u64::try_from(count).map_err(|_| invariant())?)
            }
            _ => (0, 1),
        };
        let demand = action.demand(count);
        if !admit(effect, demand, work)? {
            return Ok((Default::default(), 0));
        }

        match action {
            Action::Open => {
                *self.current = take(&mut self.owner.as_mut().expect("held source").root);
            }
            Action::Descend => {
                let Page::Branch { children, .. } = &mut self.current[0] else { unreachable!() };
                let child = take(&mut children[self.index]);
                let parent = std::mem::replace(&mut *self.current, child);
                self.frames[self.depth] = Some(Frame { parent, slot: self.index });
                self.depth += 1;
                self.index = 0;
            }
            Action::Skip => self.index += 1,
            Action::Read(_) => {
                let Page::Leaf { items, .. } = &self.current[0] else { unreachable!() };
                target[..count].copy_from_slice(&items[self.index..self.index + count]);
                self.index += count;
                self.read += count;
            }
            Action::Rejoin => {
                self.depth -= 1;
                let Frame { mut parent, slot } = self.frames[self.depth].take().expect("active frame");
                let Page::Branch { children, .. } = &mut parent[0] else { unreachable!() };
                assert!(children[slot].is_empty());
                children[slot] = take(&mut *self.current);
                *self.current = parent;
                self.index = slot + 1;
            }
            Action::Restore => {
                let owner = self.owner.as_mut().expect("held source");
                assert!(owner.root.is_empty());
                owner.root = take(&mut *self.current);
                self.ready = true;
            }
            Action::Seal => self.ready = true,
            Action::Complete => unreachable!(),
        }
        Ok((progress(demand), count))
    }

    /// 🛑️ Stops further reads and selects paid restoration.
    pub fn cancel(&mut self) {
        self.closing = true;
    }

    /// ✅️ The original source is fully reassembled and ready to return.
    pub fn ready(&self) -> bool {
        self.ready
    }

    /// 📏️ Quotes the transfer back into the original empty owner.
    pub fn take_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Option<PagedList<u8, N>>>(),
            depth: 1, ..Default::default() }
    }

    /// 📤️ Restores the exact original list into empty storage under the supplied effect.
    pub fn return_into(&mut self, destination: &mut PagedList<u8, N>, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<(bool, RetainedCloneProgress), ValueError>
    {
        if !self.ready {
            return Ok((false, Default::default()));
        }
        if self.owner.is_none() || !destination.terminal_is_empty() {
            return Err(invariant());
        }
        let demand = Self::take_demand();
        if !admit(effect, demand, 1)? {
            return Ok((false, Default::default()));
        }
        *destination = self.owner.take().expect("reassembled source");
        Ok((true, progress(demand)))
    }
}

fn invariant() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvariantViolated, "paged byte cursor invalid custody")
}

fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}

fn admit(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    let grant = effect.grant();
    if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes
        || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < work {
        return Ok(false);
    }
    if !effect.performed(work)? {
        return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "paged byte cursor exceeded Work"));
    }
    Ok(true)
}

impl<const N: usize> Drop for PagedByteOwnedCursor<N> {
    fn drop(&mut self) {
        let empty = self.owner.is_none() && self.current.capacity() == 0
            && self.frames.iter().all(Option::is_none);
        assert!(std::thread::panicking() || empty, "paged byte cursor requires funded source restoration and return");
        if empty {
            unsafe {
                ManuallyDrop::drop(&mut self.owner);
                ManuallyDrop::drop(&mut self.current);
                ManuallyDrop::drop(&mut self.frames);
            }
        }
    }
}
