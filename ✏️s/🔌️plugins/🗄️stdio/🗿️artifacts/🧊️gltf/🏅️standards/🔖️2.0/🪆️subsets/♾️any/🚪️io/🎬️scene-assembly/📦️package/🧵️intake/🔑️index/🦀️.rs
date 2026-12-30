//! 🔑️ Bounded, caller-funded radix indexing of package paths.
use semio_framework_value::{PagedList, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::paged::PagedBytes;

const LEAF: usize = usize::MAX;
const MAX_NODES: usize = 2 * super::MAX_RECORDS - 1;
type Node = [usize; 5];

/// 🌳️ Owns fixed-size radix nodes and the original normalized path bytes in separately admitted pages.
#[derive(semio_framework_value::RetireOwned)]
pub struct PackagePathIndex { nodes: PagedList<Node, MAX_NODES>, keys: PagedBytes<{isize::MAX as usize}>, ordinals: PagedList<usize, 4096>, root: Option<usize>, count: usize, active: bool, closed: bool }
impl Default for PackagePathIndex {
    fn default() -> Self { Self { nodes: PagedList::default(), keys: PagedBytes::default(), ordinals: PagedList::default(), root: None, count: 0, active: false, closed: false } }
}
impl PackagePathIndex {
    pub fn len(&self) -> usize { self.count }
    pub fn is_empty(&self) -> bool { self.count == 0 }
    pub fn is_active(&self) -> bool { self.active }
    pub fn key_bytes(&self) -> &PagedBytes<{isize::MAX as usize}> { &self.keys }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum Phase { Search, Compare, Seek, CopyKey, Leaf, Branch, Link, Ordinal, Done }
/// 🧭️ A path probe holds no borrowed source; every turn receives the same immutable normalized byte slice.
#[derive(semio_framework_value::RetireOwned)]
pub struct PackagePathProbe {
    source: usize, length: usize, ordinal: usize, lookup_only: bool, phase: Phase, cursor: usize, leaf: usize,
    compared: usize, leaf_start: usize, leaf_length: usize, leaf_ordinal: usize, difference: usize, parent: Option<(usize, usize)>, old_child: usize,
    key_start: usize, key_at: usize, new_leaf: usize, new_branch: usize, found: Option<usize>,
}
impl PackagePathProbe {
    pub(crate) fn matches_key(&self, key: &[u8]) -> bool {
        self.source == key.as_ptr() as usize && self.length == key.len()
    }
    /// 📍️ Begins a probe; the source address and contents must remain stable until completion or package close.
    fn new(index: &PackagePathIndex, key: &[u8], ordinal: usize, lookup_only: bool) -> Self {
        Self { source: key.as_ptr() as usize, length: key.len(), ordinal, lookup_only, phase: Phase::Search, cursor: index.root.unwrap_or(0), leaf: 0, compared: 0, leaf_start: 0, leaf_length: 0, leaf_ordinal: 0, difference: 0, parent: None, old_child: 0, key_start: 0, key_at: 0, new_leaf: 0, new_branch: 0, found: None }
    }
    pub fn is_done(&self) -> bool { self.phase == Phase::Done }
    /// 🪪️ Returns the previously committed ordinal on duplicate, or `None` for a new path.
    pub fn found(&self) -> Option<usize> { self.found }
    fn bit(key: &[u8], index: usize) -> bool {
        let at = index / 9; let within = index % 9;
        match key.get(at) { None => false, Some(_) if within == 0 => true, Some(byte) => *byte & (1u8 << (8 - within)) != 0 }
    }
}

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn fixed(copy_bytes: usize, depth: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth, ..Default::default() } }
fn receipt(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn pay(effect: &mut RetainedAllocationEffect<'_>, units: u64) -> Result<(), ValueError> {
    if effect.performed(units)? { Ok(()) } else { Err(invalid("path index exceeded original work")) }
}
impl PackagePathProbe {
    fn node_quote(index: &PackagePathIndex, at: usize) -> Result<(RetirementDemand, u64), ValueError> {
        let pages = &index.nodes;
        let depth = pages.next_get_depth_demand(at).map_err(ValueError::from)? + 1;
        let work = pages.get_source_work_demand(at).map_err(ValueError::from)?.checked_add(1).ok_or_else(|| invalid("path index work overflow"))?;
        Ok((fixed(std::mem::size_of::<Node>() + 4 * std::mem::size_of::<usize>(), depth), work))
    }
    fn node(index: &PackagePathIndex, at: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Node, ValueError> {
        let quote = index.nodes.get_source_work_demand(at).map_err(ValueError::from)?;
        let turn = index.nodes.get_source_step(at, quote);
        pay(effect, u64::try_from(turn.work).map_err(|_| invalid("path index work overflow"))?)?;
        let node = *turn.result.map_err(ValueError::from)?.ok_or_else(|| invalid("path index node disappeared"))?;
        pay(effect, 1)?; Ok(node)
    }
    /// 📐️ Quotes one node, octet, allocation or publication action.
    pub fn next_demand(&self, index: &PackagePathIndex) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        let fixed_turn = || Some((fixed(4 * std::mem::size_of::<usize>(), 1), 1));
        match self.phase {
            Phase::Done => Ok(None),
            Phase::Search if index.root.is_none() => Ok(fixed_turn()),
            Phase::Search | Phase::Seek => Self::node_quote(index, self.cursor).map(Some),
            Phase::Compare if self.compared < self.length && self.compared < self.leaf_length => {
                let at = self.leaf_start.checked_add(self.compared).ok_or_else(|| invalid("path index position overflow"))?;
                let pages = index.keys.retained_bytes();
                let depth = pages.next_get_depth_demand(at).map_err(ValueError::from)? + 1;
                let work = pages.get_source_work_demand(at).map_err(ValueError::from)?.checked_add(1).ok_or_else(|| invalid("path index work overflow"))?;
                Ok(Some((fixed(4 * std::mem::size_of::<usize>() + 2, depth), work)))
            }
            Phase::Compare | Phase::Link if self.parent.is_none() => Ok(fixed_turn()),
            Phase::Compare => Ok(fixed_turn()),
            Phase::CopyKey if self.key_at == self.length => Ok(fixed_turn()),
            Phase::CopyKey if index.keys.reserved_byte_slots() == 0 => Ok(Some((index.keys.byte_backing_demand()?, index.keys.byte_backing_work()?))),
            Phase::CopyKey => {
                let pages = index.keys.retained_bytes(); let mut demand = pages.push_reserved_source_demand().map_err(ValueError::from)?;
                demand.copy_bytes = demand.copy_bytes.checked_add(std::mem::size_of::<usize>() + 1).ok_or_else(|| invalid("path index copy overflow"))?;
                Ok(Some((demand, pages.push_reserved_source_work_demand().map_err(ValueError::from)?.checked_add(1).ok_or_else(|| invalid("path index work overflow"))?)))
            }
            Phase::Leaf | Phase::Branch if !index.nodes.has_reserved_slot() => {
                let pages = &index.nodes;
                Ok(Some((RetirementDemand { copy_bytes: pages.next_reserve_copy_byte_demand().map_err(ValueError::from)?, capacity_bytes: pages.next_allocation_bytes().map_err(ValueError::from)?, depth: pages.next_reserve_depth_demand().map_err(ValueError::from)?, ..Default::default() }, pages.reserve_one_work_demand().map_err(ValueError::from)?)))
            }
            Phase::Leaf | Phase::Branch => {
                let pages = &index.nodes; let mut demand = pages.push_reserved_source_demand().map_err(ValueError::from)?;
                demand.copy_bytes = demand.copy_bytes.checked_add(4 * std::mem::size_of::<usize>()).ok_or_else(|| invalid("path index copy overflow"))?;
                Ok(Some((demand, pages.push_reserved_source_work_demand().map_err(ValueError::from)?.checked_add(1).ok_or_else(|| invalid("path index work overflow"))?)))
            }
            Phase::Ordinal if !index.ordinals.has_reserved_slot() => {
                let pages = &index.ordinals;
                Ok(Some((RetirementDemand { copy_bytes: pages.next_reserve_copy_byte_demand().map_err(ValueError::from)?, capacity_bytes: pages.next_allocation_bytes().map_err(ValueError::from)?, depth: pages.next_reserve_depth_demand().map_err(ValueError::from)?, ..Default::default() }, pages.reserve_one_work_demand().map_err(ValueError::from)?)))
            }
            Phase::Ordinal => {
                let pages = &index.ordinals; let mut demand = pages.push_reserved_source_demand().map_err(ValueError::from)?;
                demand.copy_bytes = demand.copy_bytes.checked_add(3 * std::mem::size_of::<usize>()).ok_or_else(|| invalid("path ordinal copy overflow"))?;
                Ok(Some((demand, pages.push_reserved_source_work_demand().map_err(ValueError::from)?.checked_add(1).ok_or_else(|| invalid("path ordinal work overflow"))?)))
            }
            Phase::Link => Self::node_quote(index, self.parent.expect("linked parent").0).map(Some),
        }
    }
}

impl PackagePathProbe {
    /// 🎮️ Performs one paid lookup, path-copy, node-reservation or publication turn.
    pub fn advance(&mut self, index: &mut PackagePathIndex, key: &[u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if !index.active || index.closed { return Err(invalid("path index probe is not active")); }
        if !self.matches_key(key) { return Err(invalid("path index source changed")); }
        let Some((demand, work)) = self.next_demand(index)? else { return Ok(Default::default()); };
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(Default::default()); }
        match self.phase {
            Phase::Search if index.root.is_none() => {
                pay(effect, 1)?;
                if self.lookup_only { self.phase = Phase::Done; index.active = false; }
                else { self.key_start = index.keys.len(); self.phase = Phase::CopyKey; }
                Ok(receipt(demand))
            }
            Phase::Search => {
                let node = Self::node(index, self.cursor, effect)?;
                if node[0] == LEAF { self.leaf = self.cursor; self.leaf_start = node[1]; self.leaf_length = node[2]; self.leaf_ordinal = node[3]; self.compared = 0; self.phase = Phase::Compare; }
                else { self.cursor = node[1 + usize::from(Self::bit(key, node[0]))]; }
                Ok(receipt(demand))
            }
            Phase::Compare if self.compared < self.length && self.compared < self.leaf_length => {
                let at = self.leaf_start.checked_add(self.compared).ok_or_else(|| invalid("path index position overflow"))?;
                let pages = index.keys.retained_bytes(); let quote = pages.get_source_work_demand(at).map_err(ValueError::from)?;
                let turn = pages.get_source_step(at, quote); pay(effect, u64::try_from(turn.work).map_err(|_| invalid("path index work overflow"))?)?;
                let previous = *turn.result.map_err(ValueError::from)?.ok_or_else(|| invalid("path index byte disappeared"))?;
                pay(effect, 1)?; let current = key[self.compared];
                if current != previous && self.lookup_only { self.phase = Phase::Done; index.active = false; }
                else if current != previous {
                    let bit = (current ^ previous).leading_zeros() as usize;
                    self.difference = self.compared.checked_mul(9).and_then(|n| n.checked_add(1 + bit)).ok_or_else(|| invalid("path index bit overflow"))?;
                    self.cursor = index.root.ok_or_else(|| invalid("path index root disappeared"))?; self.parent = None; self.phase = Phase::Seek;
                } else { self.compared += 1; }
                Ok(receipt(demand))
            }
            Phase::Compare => {
                pay(effect, 1)?;
                if self.length == self.leaf_length { self.found = Some(self.leaf_ordinal); self.phase = Phase::Done; index.active = false; }
                else if self.lookup_only { self.phase = Phase::Done; index.active = false; }
                else {
                    self.difference = self.compared.checked_mul(9).ok_or_else(|| invalid("path index bit overflow"))?;
                    self.cursor = index.root.ok_or_else(|| invalid("path index root disappeared"))?; self.parent = None; self.phase = Phase::Seek;
                }
                Ok(receipt(demand))
            }
            Phase::Seek => {
                let node = Self::node(index, self.cursor, effect)?;
                if node[0] != LEAF && node[0] < self.difference {
                    let side = usize::from(Self::bit(key, node[0])); self.parent = Some((self.cursor, side)); self.cursor = node[1 + side];
                } else {
                    if index.count >= super::MAX_RECORDS { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "package path index is full")); }
                    self.old_child = self.cursor; self.key_start = index.keys.len(); self.phase = Phase::CopyKey;
                }
                Ok(receipt(demand))
            }
            Phase::CopyKey if self.key_at == self.length => { pay(effect, 1)?; self.phase = Phase::Leaf; Ok(receipt(demand)) }
            Phase::CopyKey if index.keys.reserved_byte_slots() == 0 => index.keys.reserve_byte_backing_funded(effect),
            Phase::CopyKey => {
                pay(effect, 1)?; let mut byte = Some(key[self.key_at]); let turn = index.keys.retained_bytes_mut().push_reserved_effect(&mut byte, effect);
                let mut progress = turn.result?.progress();
                if byte.is_none() { self.key_at += 1; progress.copied_bytes += std::mem::size_of::<usize>() + 1; }
                Ok(progress)
            }
            Phase::Leaf | Phase::Branch if !index.nodes.has_reserved_slot() => {
                use semio_framework_value::{PagedListReservationFailure, PagedListReservationOutcome};
                match index.nodes.reserve_one_funded(effect).result {
                    Ok(PagedListReservationOutcome::Denied) => Ok(Default::default()),
                    Ok(PagedListReservationOutcome::Ready(progress)) => Ok(progress),
                    Err(PagedListReservationFailure::Work(error)) => Err(error),
                    Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => {
                        let progress = RetainedCloneProgress { copied_items: usize::from(copied_bytes != 0 || error.allocated_bytes != 0), copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() };
                        Err(ValueError::from(error.refusal()).with_retained_progress(progress))
                    }
                }
            }
            Phase::Leaf | Phase::Branch => {
                let leaf = self.phase == Phase::Leaf; let next = index.nodes.len();
                let node = if leaf { [LEAF, self.key_start, self.length, self.ordinal, 0] } else {
                    let side = usize::from(Self::bit(key, self.difference)); let mut value = [self.difference, self.old_child, self.old_child, 0, 0]; value[1 + side] = self.new_leaf; value
                };
                pay(effect, 1)?; let mut input = Some(node); let turn = index.nodes.push_reserved_effect(&mut input, effect); let mut progress = turn.result?.progress();
                if input.is_none() {
                    progress.copied_bytes += 4 * std::mem::size_of::<usize>();
                    if leaf { self.new_leaf = next; self.phase = if index.root.is_some() { Phase::Branch } else { Phase::Link }; }
                    else { self.new_branch = next; self.phase = Phase::Link; }
                }
                Ok(progress)
            }
            Phase::Link if self.parent.is_none() => {
                pay(effect, 1)?; index.root = Some(if index.root.is_none() { self.new_leaf } else { self.new_branch }); self.phase = Phase::Ordinal; Ok(receipt(demand))
            }
            Phase::Link => {
                let (parent, side) = self.parent.ok_or_else(|| invalid("path index parent disappeared"))?;
                let quote = index.nodes.get_source_work_demand(parent).map_err(ValueError::from)?;
                let turn = index.nodes.get_mut_source_step(parent, quote); pay(effect, u64::try_from(turn.work).map_err(|_| invalid("path index work overflow"))?)?;
                let node = turn.result.map_err(ValueError::from)?.ok_or_else(|| invalid("path index parent disappeared"))?;
                pay(effect, 1)?; node[1 + side] = self.new_branch; self.phase = Phase::Ordinal; Ok(receipt(demand))
            }
            Phase::Ordinal if !index.ordinals.has_reserved_slot() => {
                use semio_framework_value::{PagedListReservationFailure, PagedListReservationOutcome};
                match index.ordinals.reserve_one_funded(effect).result {
                    Ok(PagedListReservationOutcome::Denied) => Ok(Default::default()),
                    Ok(PagedListReservationOutcome::Ready(progress)) => Ok(progress),
                    Err(PagedListReservationFailure::Work(error)) => Err(error),
                    Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => {
                        let progress = RetainedCloneProgress { copied_items: usize::from(copied_bytes != 0 || error.allocated_bytes != 0), copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() };
                        Err(ValueError::from(error.refusal()).with_retained_progress(progress))
                    }
                }
            }
            Phase::Ordinal => {
                pay(effect, 1)?; let mut leaf = Some(self.new_leaf); let turn = index.ordinals.push_reserved_effect(&mut leaf, effect); let mut progress = turn.result?.progress();
                if leaf.is_none() { progress.copied_bytes += 3 * std::mem::size_of::<usize>(); index.count += 1; index.active = false; self.phase = Phase::Done; }
                Ok(progress)
            }
            Phase::Done => Ok(Default::default()),
        }
    }
}

impl PackagePathIndex {
    /// 📐️ Quotes creation of one exclusive probe frame.
    pub fn begin_demand() -> RetirementDemand { fixed(std::mem::size_of::<PackagePathProbe>() + std::mem::size_of::<Option<PackagePathProbe>>(), 1) }
    /// 🪪️ A caller supplies the same immutable path until the probe has completed or the index is retired.
    pub fn begin(&mut self, key: &[u8], ordinal: usize, output: &mut Option<PackagePathProbe>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        self.begin_mode(key, ordinal, false, output, effect)
    }
    /// 🔎️ Begins a read-only probe; a missing resource does not change the retained index.
    pub fn begin_lookup(&mut self, key: &[u8], output: &mut Option<PackagePathProbe>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        self.begin_mode(key, 0, true, output, effect)
    }
    fn begin_mode(&mut self, key: &[u8], ordinal: usize, lookup_only: bool, output: &mut Option<PackagePathProbe>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.active || self.closed || output.is_some() { return Err(invalid("path index already has an active probe")); }
        let demand = Self::begin_demand(); if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        pay(effect, 1)?; *output = Some(PackagePathProbe::new(self, key, ordinal, lookup_only)); self.active = true; Ok(Some(receipt(demand)))
    }
    /// 📐️ Quotes retirement of a read-only probe and its exclusive marker.
    pub(super) fn cancel_lookup_demand() -> RetirementDemand {
        fixed(std::mem::size_of::<Option<PackagePathProbe>>() + std::mem::size_of::<bool>(), 1)
    }
    /// 🛑️ Releases a read-only probe without reading the path or retiring the shared index.
    pub(super) fn cancel_lookup(&mut self, probe: &mut Option<PackagePathProbe>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let lookup = probe.as_ref().ok_or_else(|| invalid("path lookup is absent"))?;
        if self.closed || !lookup.lookup_only || self.active == lookup.is_done() {
            return Err(invalid("path lookup is not available for cancellation"));
        }
        let demand = Self::cancel_lookup_demand();
        if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        pay(effect, 1)?;
        *probe = None;
        self.active = false;
        Ok(Some(receipt(demand)))
    }
    /// 📐️ Quotes transfer of original pages to a controlled retirement owner.
    pub fn handoff_demand() -> RetirementDemand { fixed(2 * std::mem::size_of::<Self>() + std::mem::size_of::<Option<Self>>(), 1) }
    /// ♻️ Moves all committed and provisional pages to a vacant retirement receiver, including after cancellation.
    pub fn handoff(&mut self, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.closed || output.is_some() { return Err(invalid("path index retirement receiver is unavailable")); }
        let demand = Self::handoff_demand(); if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        pay(effect, 1)?; let mut retired = std::mem::take(self); retired.active = false; retired.closed = true; *output = Some(retired); self.closed = true; Ok(Some(receipt(demand)))
    }
}

impl PackagePathIndex {
    pub(super) fn ordinal_demand(&self, ordinal: usize) -> Result<(RetirementDemand, u64), ValueError> {
        let pages = &self.ordinals; let depth = pages.next_get_depth_demand(ordinal).map_err(ValueError::from)?.checked_add(1).ok_or_else(|| invalid("path ordinal depth overflow"))?;
        let work = pages.get_source_work_demand(ordinal).map_err(ValueError::from)?.checked_add(1).ok_or_else(|| invalid("path ordinal work overflow"))?;
        Ok((fixed(3 * std::mem::size_of::<usize>(), depth), work))
    }
    pub(super) fn ordinal_at(&self, ordinal: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RetainedCloneProgress, usize)>, ValueError> {
        let (demand, work) = self.ordinal_demand(ordinal)?; if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(None); }
        let quote = self.ordinals.get_source_work_demand(ordinal).map_err(ValueError::from)?; let turn = self.ordinals.get_source_step(ordinal, quote);
        pay(effect, u64::try_from(turn.work).map_err(|_| invalid("path ordinal work overflow"))?)?;
        let leaf = *turn.result.map_err(ValueError::from)?.ok_or_else(|| invalid("path ordinal disappeared"))?; pay(effect, 1)?;
        Ok(Some((receipt(demand), leaf)))
    }
    pub(super) fn leaf_demand(&self, leaf: usize) -> Result<(RetirementDemand, u64), ValueError> { PackagePathProbe::node_quote(self, leaf) }
    pub(super) fn leaf_at(&self, leaf: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RetainedCloneProgress, (usize, usize))>, ValueError> {
        let (demand, work) = self.leaf_demand(leaf)?; if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(None); }
        let node = PackagePathProbe::node(self, leaf, effect)?; if node[0] != LEAF { return Err(invalid("path ordinal is not a leaf")); }
        Ok(Some((receipt(demand), (node[1], node[2]))))
    }
    pub(super) fn key_demand(&self, offset: usize) -> Result<(RetirementDemand, u64), ValueError> {
        let pages = self.keys.retained_bytes(); let depth = pages.next_get_depth_demand(offset).map_err(ValueError::from)?.checked_add(1).ok_or_else(|| invalid("path byte depth overflow"))?;
        let work = pages.get_source_work_demand(offset).map_err(ValueError::from)?.checked_add(1).ok_or_else(|| invalid("path byte work overflow"))?;
        Ok((fixed(1 + std::mem::size_of::<usize>(), depth), work))
    }
    pub(super) fn key_at(&self, offset: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RetainedCloneProgress, u8)>, ValueError> {
        let (demand, work) = self.key_demand(offset)?; if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(None); }
        let pages = self.keys.retained_bytes(); let quote = pages.get_source_work_demand(offset).map_err(ValueError::from)?; let turn = pages.get_source_step(offset, quote);
        pay(effect, u64::try_from(turn.work).map_err(|_| invalid("path byte work overflow"))?)?;
        let byte = *turn.result.map_err(ValueError::from)?.ok_or_else(|| invalid("path byte disappeared"))?; pay(effect, 1)?;
        Ok(Some((receipt(demand), byte)))
    }
}
