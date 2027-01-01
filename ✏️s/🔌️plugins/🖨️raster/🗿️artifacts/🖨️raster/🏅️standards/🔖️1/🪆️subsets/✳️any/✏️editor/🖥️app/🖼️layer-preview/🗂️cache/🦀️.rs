//! 🗂️ Bounded retained thumbnails for one mounted Raster instance.
use super::candidate::{VisibleCandidate, validate::ValidatedVisibleCandidate};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_plugin::__job::{OriginalTurnFailure, StepContext, close_original_effect_step};
use semio_s_artifact_raster_raster_model::SemioImageSnapshot;
use semio_ui_contract::UiText;
use std::mem::size_of;

/// 📦️ A completed text and the exact retained source alias that produced it.
#[derive(semio_framework_value::RetireOwned)]
struct Entry { candidate: ValidatedVisibleCandidate, text: UiText }

/// 📏️ The bounded number of retained sources per mounted instance.
pub const ROWS: usize = 128;

/// 🗂️ One tree window of independently retained rows and one controlled eviction cursor.
pub struct ThumbnailCache {
    entries: [Option<Entry>; ROWS],
    retiring: Option<ControlledRetirement<Entry>>,
    next: usize,
    epoch: u64,
    visible: u128,
    order: [u8; ROWS],
    len: usize,
}

impl Default for ThumbnailCache {
    fn default() -> Self { Self { entries: std::array::from_fn(|_| None), retiring: None, next: 0, epoch: 0, visible: 0, order: [0; ROWS], len: 0 } }
}

/// 🚦️ One bounded lookup turn, with no partially copied result exposed.
pub enum LookupStep<'a> { Pending, Hit(&'a UiText), Miss }

/// 🔍️ Inline cursor for a single exact borrowed-source lookup.
#[derive(Default)]
pub struct ThumbnailLookup {
    frontier: Option<VisibleCandidate>,
    owner: usize,
    key_pointer: usize,
    key_len: usize,
    image_pointer: usize,
    epoch: u64,
    index: usize,
    offset: usize,
    comparing: bool,
}

/// 🧭️ A bounded one-slot cursor over an unchanged cache instance.
#[derive(Default)]
pub struct ThumbnailEnumeration { owner: usize, epoch: u64, index: usize, started: bool }

/// 📑️ A borrowed entry is valid only for this exact cache borrow.
pub enum EnumerationStep<'a> { Pending, Item(&'a ValidatedVisibleCandidate, &'a UiText), Done, Invalid }

impl ThumbnailCache {
    /// 🔢️ Counts retained preview owners for a conservative render grant.
    pub fn len(&self) -> usize { self.len }

    /// 🪟️ Collects ready URIs for binary search by this immutable document's row address.
    pub fn current_rows(&self, snapshot: usize, generation: u64, revision: [u8; 32], incarnation: u64) -> ([Option<(usize, usize, &UiText)>; ROWS], usize) {
        let mut rows = [None; ROWS];
        let mut count = 0;
        for &slot in &self.order[..self.len] {
            let index = usize::from(slot);
            let entry = self.entries[index].as_ref().expect("cache ordering refers to a live entry");
            let frontier = &entry.candidate.frontier;
            if frontier.snapshot == snapshot && frontier.generation == generation && frontier.revision == revision && frontier.incarnation == incarnation {
                rows[count] = Some((frontier.row, index, &entry.text));
                count += 1;
            }
        }
        (rows, count)
    }

    pub(crate) fn record_visible(&mut self, visible: u128, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let demand = RetirementDemand { copy_bytes: size_of::<u128>(), depth: 1, ..Default::default() };
        if visible != self.visible && !cx.should_yield() && !cx.is_cancelled() && cx.fuel_remaining() > 0 && retained_clone_grant_admits(cx.retained_grant(), demand) {
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            self.visible = visible;
        }
        Ok(())
    }

    pub(crate) fn contains_frontier(&self, candidate: VisibleCandidate) -> bool {
        let order = &self.order[..self.len];
        let start = order.partition_point(|slot| self.frontier(*slot).row < candidate.row);
        order[start..].iter().map(|slot| self.frontier(*slot)).take_while(|frontier| frontier.row == candidate.row).any(|frontier| frontier == candidate)
    }

    fn frontier(&self, slot: u8) -> VisibleCandidate {
        self.entries[usize::from(slot)].as_ref().expect("cache ordering refers to a live entry").candidate.frontier
    }

    /// ⛽️ Quotes one fixed-slot enumeration transition.
    pub fn enumeration_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<ThumbnailEnumeration>(), depth: 1, ..Default::default() } }

    /// 📑️ Visits at most one slot and lends only its original retained metadata and text.
    pub fn enumerate_step<'a>(&'a self, cursor: &mut ThumbnailEnumeration, cx: &mut StepContext<'_>) -> Result<EnumerationStep<'a>, OriginalTurnFailure> {
        let demand = Self::enumeration_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < 4 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(EnumerationStep::Pending); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(4);
        let owner = self as *const Self as usize;
        if !cursor.started { cursor.owner = owner; cursor.epoch = self.epoch; cursor.started = true; }
        else if cursor.owner != owner || cursor.epoch != self.epoch { return Ok(EnumerationStep::Invalid); }
        if cursor.index >= self.entries.len() { return Ok(EnumerationStep::Done); }
        let index = cursor.index;
        cursor.index += 1;
        Ok(match self.entries[index].as_ref() {
            Some(entry) => EnumerationStep::Item(&entry.candidate, &entry.text),
            None => EnumerationStep::Pending,
        })
    }

    /// 🔁️ Reborrows the last selected slot only while the same cache epoch remains live.
    pub fn borrow_selection<'a>(&'a self, cursor: &ThumbnailEnumeration, cx: &mut StepContext<'_>) -> Result<EnumerationStep<'a>, OriginalTurnFailure> {
        let demand = Self::enumeration_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < 4 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(EnumerationStep::Pending); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(4);
        if !cursor.started || cursor.owner != self as *const Self as usize || cursor.epoch != self.epoch || cursor.index == 0 || cursor.index > self.entries.len() { return Ok(EnumerationStep::Invalid); }
        Ok(match self.entries[cursor.index - 1].as_ref() {
            Some(entry) => EnumerationStep::Item(&entry.candidate, &entry.text),
            None => EnumerationStep::Invalid,
        })
    }

    /// ⛽️ Quotes one incremental lookup cursor transition.
    pub fn lookup_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<ThumbnailLookup>(), depth: 1, ..Default::default() } }

    /// ⏭️ Compares one fixed header or key byte per funded original turn.
    pub fn lookup_step<'a>(&'a self, cursor: &mut ThumbnailLookup, frontier: VisibleCandidate, key: &str, image: &SemioImageSnapshot, cx: &mut StepContext<'_>) -> Result<LookupStep<'a>, OriginalTurnFailure> {
        let demand = Self::lookup_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < 48 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(LookupStep::Pending); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(48);
        if key.is_empty() || key.len() > 128 { return Ok(LookupStep::Miss); }
        let key_pointer = key.as_ptr() as usize;
        let image_pointer = image as *const SemioImageSnapshot as usize;
        let owner = self as *const Self as usize;
        if let Some(original) = cursor.frontier {
            if original != frontier || cursor.owner != owner || cursor.key_pointer != key_pointer || cursor.key_len != key.len() || cursor.image_pointer != image_pointer || cursor.epoch != self.epoch { return Ok(LookupStep::Miss); }
        } else {
            cursor.frontier = Some(frontier);
            cursor.owner = owner;
            cursor.key_pointer = key_pointer;
            cursor.key_len = key.len();
            cursor.image_pointer = image_pointer;
            cursor.epoch = self.epoch;
        }
        if cursor.index >= self.entries.len() { return Ok(LookupStep::Miss); }
        let Some(entry) = self.entries[cursor.index].as_ref() else { cursor.index += 1; cursor.comparing = false; cursor.offset = 0; return Ok(LookupStep::Pending) };
        let candidate = &entry.candidate;
        if candidate.frontier != frontier || candidate.key_len != key.len() || !std::ptr::eq(candidate.image.image(), image) {
            cursor.index += 1; cursor.comparing = false; cursor.offset = 0;
            return Ok(LookupStep::Pending);
        }
        if !cursor.comparing { cursor.comparing = true; return Ok(LookupStep::Pending); }
        if cursor.offset == key.len() { return Ok(LookupStep::Hit(&entry.text)); }
        if candidate.key[cursor.offset] != key.as_bytes()[cursor.offset] {
            cursor.index += 1; cursor.offset = 0; cursor.comparing = false;
            return Ok(LookupStep::Pending);
        }
        cursor.offset += 1;
        if cursor.offset == key.len() { return Ok(LookupStep::Hit(&entry.text)); }
        Ok(LookupStep::Pending)
    }

    /// 🔎️ Borrows only an exact row, frontier, key and live image alias match.
    pub fn lookup<'a>(&'a self, frontier: VisibleCandidate, key: &str, image: &SemioImageSnapshot, cx: &mut StepContext<'_>) -> Result<Option<&'a UiText>, OriginalTurnFailure> {
        let demand = RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() };
        let fuel = ROWS as u64 + self.len as u64 * (key.len().min(128) as u64 + 40);
        if key.len() > 128 || cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < fuel || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(None); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() })?;
        cx.consume_fuel(fuel);
        Ok(self.entries.iter().flatten().find(|entry| {
            let candidate = &entry.candidate;
            candidate.frontier == frontier && candidate.key_len == key.len() && candidate.key.get(..candidate.key_len) == Some(key.as_bytes()) && std::ptr::eq(candidate.image.image(), image)
        }).map(|entry| &entry.text))
    }

    /// ⛽️ Quotes the fixed transfer of a completed candidate and text into a free slot.
    pub fn insert_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Entry>>() + size_of::<Option<ValidatedVisibleCandidate>>() + size_of::<Option<UiText>>() + ROWS + size_of::<usize>(), depth: 1, ..Default::default() }
    }

    /// 📥️ Moves a completed result only when one free slot and its original grant are available.
    pub fn insert(&mut self, candidate: &mut Option<ValidatedVisibleCandidate>, text: &mut Option<UiText>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let demand = Self::insert_demand();
        let Some(produced) = candidate.as_ref() else { return Ok(false) };
        let work = (2 * ROWS + 16) as u64;
        if produced.key_len == 0 || produced.key_len > produced.key.len() || text.is_none() || cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < work || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        let Some(index) = self.entries.iter().position(Option::is_none) else { return Ok(false) };
        let position = self.order[..self.len].partition_point(|slot| self.frontier(*slot).row <= produced.frontier.row);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(work);
        self.order.copy_within(position..self.len, position + 1);
        self.order[position] = index as u8;
        self.entries[index] = Some(Entry { candidate: candidate.take().expect("candidate was checked"), text: text.take().expect("text was checked") });
        self.epoch = self.epoch.wrapping_add(1);
        self.len += 1;
        Ok(true)
    }

    /// 📥️ Makes room by retiring one original row outside the currently mounted window.
    pub(crate) fn publish(&mut self, candidate: &mut Option<ValidatedVisibleCandidate>, text: &mut Option<UiText>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.retiring.is_some() {
            self.retire_selected(None, cx)?;
            return Ok(false);
        }
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() <= ROWS as u64 { return Ok(false); }
        cx.consume_fuel(ROWS as u64);
        if self.len < ROWS { return self.insert(candidate, text, cx); }
        let allowed = !self.visible;
        if allowed == 0 { return Ok(false); }
        let beyond_cursor = allowed & (u128::MAX << self.next);
        let index = if beyond_cursor == 0 { allowed.trailing_zeros() } else { beyond_cursor.trailing_zeros() };
        self.retire_selected(Some(index as usize), cx)?;
        Ok(false)
    }

    /// ⛽️ Quotes the next one-entry retirement action with the same bounded body as retire_step.
    pub fn retirement_demand(&self, _body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(retirement) = self.retiring.as_ref() {
            if !retirement.terminal_is_empty() { return retirement.selected_demand(1024); }
            return Ok(RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<Entry>>>(), depth: 1, ..Default::default() });
        }
        if self.len == 0 { return Ok(RetirementDemand::default()); }
        Ok(RetirementDemand { copy_bytes: size_of::<Option<Entry>>() + size_of::<Option<ControlledRetirement<Entry>>>() + ROWS + size_of::<usize>(), depth: 1, ..Default::default() })
    }

    /// 🧹️ Retires one selected entry in paid, retryable steps, including after cancellation.
    pub fn retire_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.retiring.is_some() { return self.retire_selected(None, cx); }
        if cx.retirement_should_yield() || cx.fuel_remaining() <= ROWS as u64 { return Ok(false); }
        cx.consume_fuel(ROWS as u64);
        let index = (0..ROWS).map(|offset| (self.next + offset) % ROWS).find(|&index| self.entries[index].is_some());
        self.retire_selected(index, cx)
    }

    fn retire_selected(&mut self, index: Option<usize>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.retiring.is_none() {
            let Some(index) = index else { return Ok(true) };
            let demand = RetirementDemand { copy_bytes: size_of::<Option<Entry>>() + size_of::<Option<ControlledRetirement<Entry>>>() + ROWS + size_of::<usize>(), depth: 1, ..Default::default() };
            let work = (2 * ROWS + 1) as u64;
            if cx.retirement_should_yield() || cx.fuel_remaining() < work || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
            let position = self.order[..self.len].iter().position(|slot| usize::from(*slot) == index).expect("live cache entry has an order position");
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(work);
            self.retiring = Some(ControlledRetirement::retain(self.entries[index].take().expect("entry was selected")));
            self.next = (index + 1) % self.entries.len();
            self.order.copy_within(position + 1..self.len, position);
            self.len -= 1;
            self.visible &= !(1u128 << index);
            self.epoch = self.epoch.wrapping_add(1);
            return Ok(false);
        }
        let retirement = self.retiring.as_mut().expect("retirement is present");
        if retirement.terminal_is_empty() {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<Entry>>>(), depth: 1, ..Default::default() };
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            self.retiring = None;
            return Ok(true);
        }
        let demand = retirement.selected_demand(1024)?;
        close_original_effect_step(cx, demand, |effect| retirement.step(1024, effect))?;
        Ok(false)
    }

    /// 🏁️ Reports that no cached or retiring owner remains.
    pub fn is_empty(&self) -> bool { self.retiring.is_none() && self.entries.iter().all(Option::is_none) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
