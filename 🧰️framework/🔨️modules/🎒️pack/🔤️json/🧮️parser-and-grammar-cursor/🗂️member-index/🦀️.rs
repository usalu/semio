//! 🗂️ Owns the incremental JSON object key index and authored candidate page receipts.

use semio_framework_value::{retirement::RetireOwned, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use semio_framework_value_persistent::list::{PagedList, PagedListReleaseFailure, PagedListReleaseOutcome, PagedListReservationFailure, PagedListReservationOutcome};
use std::mem::size_of;

pub type Candidates<T> = PagedList<T, { usize::MAX }>;


/// 📐️ Quotes the original candidate page lookup without observing its element.
pub fn paid_candidate_demand<T>(owner: &Candidates<T>, index: usize) -> Result<(RetirementDemand, u64), ValueError> {
    let depth = owner.next_get_depth_demand(index).map_err(ValueError::from)?;
    let work = owner.get_source_work_demand(index).map_err(ValueError::from)?;
    Ok((RetirementDemand { depth, ..Default::default() }, work))
}

/// 🎟️ Borrows the original candidate only after its complete source lookup has been funded.
pub fn paid_candidate_lookup<'a, T>(
    owner: &'a Candidates<T>, index: usize, control: &mut NativeDecodeControl<'_>,
    effect: &mut RetainedAllocationEffect<'_>,
) -> semio_framework_value::RetainedWorkOutcome<Option<&'a T>, ValueError> {
    let boundary = effect.performed_boundary();
    let result = (|| {
        let (demand, work) = paid_candidate_demand(owner, index)?;
        if effect.grant().maximum_items == 0 || effect.remaining_work_units()? < work || !effect.funds(demand, work)? { return Ok(None); }
        control.checkpoint()?;
        if !effect.performed(work)? { return Err(ValueError::invariant("JSON candidate lookup exceeded its original work")); }
        let turn = owner.get_source_step(index, work);
        let value = turn.result.map_err(ValueError::from)?;
        if turn.work != u128::from(work) || value.is_none() { return Err(ValueError::invariant("JSON candidate lookup changed its original quote")); }
        Ok(value)
    })();
    match effect.performed_since(boundary) { Ok(work) => semio_framework_value::RetainedWorkOutcome { result, work }, Err(error) => semio_framework_value::RetainedWorkOutcome { result: Err(error), work: 0 } }
}

/// 🪢️ A forwarded decoder uses the caller's quoted effect and other decoders charge their own ledger.
pub fn charge(control: &mut NativeDecodeControl<'_>, bytes: usize) -> Result<(), ValueError> {
    if control.is_forwarded() { Ok(()) } else { control.charge(bytes) }
}

/// 🗃️ Reserves one exact vector under the turn effect.
pub fn allocate_vector<T>(control: &mut NativeDecodeControl<'_>, count: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Vec<T>, ValueError> {
    let bytes = count.checked_mul(size_of::<T>()).filter(|bytes| *bytes <= isize::MAX as usize)
        .ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "JSON collection size overflow"))?;
    let mut output = Vec::new();
    if bytes == 0 { return charge(control, bytes).map(|()| output); }
    if effect.actual().is_some() { return Err(ValueError::invariant("JSON collection allocation attempt is occupied")); }
    let reserved = output.try_reserve_exact(count);
    *effect.actual() = Some(if reserved.is_ok() { output.capacity() * size_of::<T>() } else { 0 });
    reserved.map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "JSON collection allocation failed"))?;
    if let Err(error) = charge(control, bytes) {
        drop(output);
        *effect.actual() = Some(0);
        return Err(error);
    }
    Ok(output)
}

/// 📨 Reserves the original candidate page when a slot is not already resident.
pub fn reserve<T>(owner: &mut Candidates<T>, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>, receipt: &mut RetainedCloneProgress) -> Result<bool, ValueError> {
    if owner.has_reserved_slot() { return Ok(true); }
    charge(control, owner.next_allocation_bytes().map_err(ValueError::from)?)?;
    match owner.reserve_one(effect).result {
        Ok(PagedListReservationOutcome::Ready(progress)) => {
            receipt.retained_capacity_bytes = progress.allocated_bytes;
            receipt.copied_bytes = receipt.copied_bytes.saturating_add(progress.placed_bytes);
        }
        Ok(PagedListReservationOutcome::Denied) => return Err(ValueError::invariant("JSON candidate reservation was denied after admission")),
        Err(PagedListReservationFailure::Work(error)) => return Err(error),
        Err(PagedListReservationFailure::Allocation { error, .. }) => {
            receipt.retained_capacity_bytes = error.allocated_bytes;
            return Err(ValueError::from(error.refusal()));
        }
    }
    Ok(false)
}

/// 📏️ Quotes the next candidate slot or page under the same original effect.
pub fn reserve_demand<T>(owner: &Candidates<T>, demand: &mut RetirementDemand) -> Result<(), ValueError> {
    if owner.has_reserved_slot() {
        demand.depth = demand.depth.max(owner.next_push_depth_demand().map_err(ValueError::from)?);
    } else {
        demand.capacity_bytes = owner.next_allocation_bytes().map_err(ValueError::from)?;
        demand.copy_bytes = demand.copy_bytes.checked_add(owner.next_reserve_copy_byte_demand().map_err(ValueError::from)?)
            .ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "JSON candidate copy demand overflow"))?;
        demand.depth = demand.depth.max(owner.next_reserve_depth_demand().map_err(ValueError::from)?);
    }
    Ok(())
}

/// 📐️ Quotes one released candidate page including its original path depth.
pub fn release_demand<T>(owner: &Candidates<T>, demand: &mut RetirementDemand) -> Result<(), ValueError> {
    demand.copy_bytes = owner.next_release_copy_byte_demand().map_err(ValueError::from)?;
    demand.release_bytes = owner.next_release_allocation_bytes().map_err(ValueError::from)?;
    demand.depth = demand.depth.max(owner.next_release_depth_demand().map_err(ValueError::from)?);
    Ok(())
}

/// ♻️ Returns one empty page using the quoted retirement effect.
pub fn release<T>(owner: &mut Candidates<T>, effect: &mut RetainedAllocationEffect<'_>, receipt: &mut RetainedCloneProgress) -> Result<(), ValueError> {
    match owner.release_empty_page(effect).result {
        Ok(PagedListReleaseOutcome::Ready(progress)) => receipt.released_bytes = progress.released_allocation_bytes,
        Ok(PagedListReleaseOutcome::Denied) => return Err(ValueError::invariant("JSON candidate release was denied after admission")),
        Err(PagedListReleaseFailure::Work(error)) => return Err(error),
        Err(PagedListReleaseFailure::Release(error)) => return Err(ValueError::from(error)),
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Link { Entry(usize), Branch(usize) }

#[derive(Clone, Copy)]
struct Parent { branch: usize, side: usize }

#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct Branch { bit: usize, children: [Link; 2], representative: usize }

semio_framework_value::artifact_retire_leaf!(Branch);

#[derive(Default)]
enum Search {
    #[default]
    Idle,
    CompareLast,
    Find(Option<Link>),
    Insert { bit: usize, parent: Option<Parent>, current: Link, representative: usize },
    Publish { bit: usize, parent: Option<Parent>, current: Link, representative: usize },
}

#[derive(Clone, Copy)]
enum IndexState { Ordered, Replaying(usize), Indexed }

/// 📍️ Holds key lookup and insertion progress without moving original object fields.
pub struct MemberIndex {
    state: IndexState,
    branches: Candidates<Branch>,
    root: Option<Link>,
    search: Search,
}

impl Default for MemberIndex {
    fn default() -> Self {
        Self { state: IndexState::Ordered, branches: Candidates::with_page_items(16), root: None, search: Search::Idle }
    }
}

/// 🪜️ One result from the next bounded index turn.
pub enum Selection { Pending, New, Existing(usize) }

impl MemberIndex {
    /// 🔎️ Begins lookup of a complete decoded key.
    pub fn begin(&mut self) {
        self.search = if matches!(self.state, IndexState::Ordered) { Search::CompareLast } else { Search::Find(self.root) };
    }

    /// ⛽️ Quotes the next key lookup, branch inspection or branch publication.
    pub fn demand<V>(&self, entries: &Candidates<(String, V)>, demand: &mut RetirementDemand) -> Result<(), ValueError> {
        if let IndexState::Replaying(index) = self.state {
            get_demand(entries, index, demand)?;
        }
        match self.search {
            Search::CompareLast => {
                if let Some(index) = entries.len().checked_sub(1) { get_demand(entries, index, demand)?; }
            }
            Search::Find(Some(Link::Entry(index))) => return get_demand(entries, index, demand),
            Search::Find(Some(Link::Branch(index))) |
            Search::Insert { current: Link::Branch(index), .. } => return get_demand(&self.branches, index, demand),
            Search::Publish { parent, .. } => {
                reserve_demand(&self.branches, demand)?;
                if self.branches.has_reserved_slot() {
                    if let Some(parent) = parent { get_demand(&self.branches, parent.branch, demand)?; }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// 🧷️ Compares one decoded byte or changes one original index link.
    pub fn advance<V>(&mut self, entries: &Candidates<(String, V)>, key: &str, compared: &mut usize, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>, receipt: &mut RetainedCloneProgress) -> Result<Selection, ValueError> {
        if matches!(self.search, Search::CompareLast) {
            let Some(index) = entries.len().checked_sub(1) else {
                self.search = Search::Idle;
                return Ok(Selection::New);
            };
            let last = &entries.get(index).ok_or_else(index_invariant)?.0;
            let fresh = key.as_bytes().get(*compared);
            match fresh.cmp(&last.as_bytes().get(*compared)) {
                std::cmp::Ordering::Equal if fresh.is_some() => *compared += 1,
                std::cmp::Ordering::Equal => {
                    self.search = Search::Idle;
                    return Ok(Selection::Existing(index));
                }
                std::cmp::Ordering::Greater => {
                    self.search = Search::Idle;
                    return Ok(Selection::New);
                }
                std::cmp::Ordering::Less => {
                    self.state = IndexState::Replaying(0);
                    self.search = Search::Find(None);
                    *compared = 0;
                }
            }
            return Ok(Selection::Pending);
        }
        let IndexState::Replaying(index) = self.state else {
            return self.advance_tree(entries, entries.len(), key, compared, control, effect, receipt);
        };
        let key = &entries.get(index).ok_or_else(index_invariant)?.0;
        match self.advance_tree(entries, index, key, compared, control, effect, receipt)? {
            Selection::Pending => {}
            Selection::Existing(_) => return Err(index_invariant()),
            Selection::New => {
                let next = index + 1;
                self.state = if next == entries.len() { IndexState::Indexed } else { IndexState::Replaying(next) };
                self.search = Search::Find(self.root);
                *compared = 0;
            }
        }
        Ok(Selection::Pending)
    }

    fn advance_tree<V>(&mut self, entries: &Candidates<(String, V)>, new_index: usize, key: &str, compared: &mut usize, control: &mut NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>, receipt: &mut RetainedCloneProgress) -> Result<Selection, ValueError> {
        match self.search {
            Search::Idle | Search::CompareLast => return Err(ValueError::invariant("JSON member index advanced without a key")),
            Search::Find(None) => {
                self.root = Some(Link::Entry(new_index));
                self.search = Search::Idle;
                return Ok(Selection::New);
            }
            Search::Find(Some(Link::Branch(index))) => {
                let branch = self.branches.get(index).ok_or_else(index_invariant)?;
                let next = if beyond_end(key, branch.bit) {
                    Link::Entry(branch.representative)
                } else {
                    branch.children[side(key, branch.bit)]
                };
                self.search = Search::Find(Some(next));
            }
            Search::Find(Some(Link::Entry(index))) => {
                let (name, _) = entries.get(index).ok_or_else(index_invariant)?;
                let fresh = key.as_bytes().get(*compared);
                let prior = name.as_bytes().get(*compared);
                if fresh == prior {
                    if fresh.is_some() {
                        *compared += 1;
                    } else {
                        self.search = Search::Idle;
                        return Ok(Selection::Existing(index));
                    }
                } else {
                    let bit = differing_bit(*compared, fresh, prior)?;
                    self.search = Search::Insert { bit, parent: None, current: self.root.ok_or_else(index_invariant)?, representative: index };
                }
            }
            Search::Insert { bit, parent, current, representative } => {
                if let Link::Branch(index) = current {
                    let branch = self.branches.get(index).ok_or_else(index_invariant)?;
                    if branch.bit < bit {
                        let side = side(key, branch.bit);
                        self.search = Search::Insert { bit, parent: Some(Parent { branch: index, side }), current: branch.children[side], representative };
                        return Ok(Selection::Pending);
                    }
                }
                self.search = Search::Publish { bit, parent, current, representative };
            }
            Search::Publish { bit, parent, current, representative } => {
                if !reserve(&mut self.branches, control, effect, receipt)? { return Ok(Selection::Pending); }
                let index = self.branches.len();
                let mut children = [current; 2];
                children[side(key, bit)] = Link::Entry(new_index);
                self.branches.push_reserved(Branch { bit, children, representative }).map_err(|_| index_invariant())?;
                let child = Link::Branch(index);
                match parent {
                    None => self.root = Some(child),
                    Some(parent) => self.branches.get_mut(parent.branch).ok_or_else(index_invariant)?.children[parent.side] = child,
                }
                self.search = Search::Idle;
                return Ok(Selection::New);
            }
        }
        Ok(Selection::Pending)
    }

    /// 🫙️ Checks whether temporary index backing has all been returned.
    pub fn is_drained(&self) -> bool { self.branches.terminal_is_empty() }

    /// ⚖️ Quotes either one temporary branch discard or one page release.
    pub fn drain_demand(&self, demand: &mut RetirementDemand) -> Result<(), ValueError> {
        if self.branches.is_empty() {
            release_demand(&self.branches, demand)
        } else {
            demand.depth = demand.depth.max(self.branches.next_pop_depth_demand().map_err(ValueError::from)?);
            Ok(())
        }
    }

    /// 🪣️ Discards one index branch or returns one empty page before publication.
    pub fn drain(&mut self, effect: &mut RetainedAllocationEffect<'_>, receipt: &mut RetainedCloneProgress) -> Result<(), ValueError> {
        if self.branches.pop().is_none() {
            release(&mut self.branches, effect, receipt)?;
        }
        Ok(())
    }
}

impl RetireOwned for MemberIndex {
    type RetirementCursor = <Candidates<Branch> as RetireOwned>::RetirementCursor;
    fn retirement_seed(self) -> Self::RetirementCursor { self.branches.retirement_seed() }
    fn retirement_birth_bytes(&self) -> Option<usize> { self.branches.retirement_birth_bytes() }
    fn controlled_retirement_supported() -> bool { true }
}

fn get_demand<T>(list: &Candidates<T>, index: usize, demand: &mut RetirementDemand) -> Result<(), ValueError> {
    demand.depth = demand.depth.max(list.next_get_depth_demand(index).map_err(ValueError::from)?);
    Ok(())
}

fn index_invariant() -> ValueError { ValueError::invariant("JSON member index links must point to occupied candidates") }

fn side(key: &str, bit: usize) -> usize {
    let Some(byte) = key.as_bytes().get(bit / 9) else { return 0; };
    match bit % 9 { 0 => 1, bit => usize::from((byte >> (8 - bit)) & 1) }
}

fn beyond_end(key: &str, bit: usize) -> bool {
    let byte = bit / 9;
    byte > key.len() || byte == key.len() && bit % 9 != 0
}

fn differing_bit(offset: usize, fresh: Option<&u8>, prior: Option<&u8>) -> Result<usize, ValueError> {
    let bit = match (fresh, prior) {
        (Some(fresh), Some(prior)) => 1 + (fresh ^ prior).leading_zeros() as usize,
        _ => 0,
    };
    offset.checked_mul(9).and_then(|offset| offset.checked_add(bit))
        .ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "JSON member bit position overflow"))
}
