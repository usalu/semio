//! 🔎️ A visible scene's thumbnail requests, funded work, and retained picker results.
use semio_framework_job::{OriginalTurnFailure, StepContext, close_original_source_effect_step, receive_original_retained_work};
use semio_framework_pixels::{png_encoding::PagedPngDataUri, retirement::PagedRasterLease};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retirement::controlled::ControlledRetirement, retained_clone::retained_clone_grant_admits};
use semio_plugin::{PluginLifecycleFailure, app::{plugin_pay_unit, plugin_settle_poll}};
use semio_s_artifact_draw_drawing_model::thumbnail::funded::ThumbnailWork;
use semio_s_artifact_draw_drawing_scene::raster::RasterSceneAsset;
use std::{cell::Cell, mem::size_of, sync::Arc};

const ASSETS: usize = semio_s_artifact_draw_drawing_model::limits::SHOWN_ASSETS;
const WORDS: usize = ASSETS.div_ceil(u64::BITS as usize);
const RETAINED_PREVIEWS: usize = 32;
type Entry = (usize, PagedPngDataUri);
#[path="♻️reuse/🦀️.rs"]mod reuse;
pub use reuse::{PickerReuse,PickerReuseStatus};

/// 🪟️ The asset ordinals requested by one successful properties projection.
#[derive(Default)]
pub struct PickerInterest { visible: [Cell<u64>; WORDS], pending: [Cell<u64>; WORDS] }

impl PickerInterest {
    pub fn see(&self, ordinal: usize) {
        if ordinal >= ASSETS { return; }
        let word = &self.visible[ordinal / 64];
        word.set(word.get() | (1u64 << (ordinal % 64)));
    }
    pub fn insert(&self, ordinal: usize) {
        self.see(ordinal);
        if ordinal >= ASSETS { return; }
        let word = &self.pending[ordinal / 64];
        word.set(word.get() | (1u64 << (ordinal % 64)));
    }
}


/// 🔖️ Requests and output owned by one exact visual, with one active thumbnail job at a time.
#[derive(Default)]
pub struct PickerPreviews {
    pending: [u64; WORDS],
    settled: [u64; WORDS],
    ready: [u64; WORDS],
    visible: [u64; WORDS],
    previous: [u64; WORDS],
    epoch: u64,
    entries: Vec<Entry>,
    evicting: Option<ControlledRetirement<PagedPngDataUri>>,
    retiring: Option<ControlledRetirement<Vec<Entry>>>,
    pub job: Option<u64>,
    retry: bool,
}

impl PickerPreviews {
    pub fn get(&self, ordinal: usize) -> Option<&PagedPngDataUri> {
        self.entries.iter().find(|(index, _)| *index == ordinal).map(|(_, source)| source)
    }

    pub fn is_settled(&self, ordinal: usize) -> bool {
        ordinal < ASSETS && self.settled[ordinal / 64] & (1u64 << (ordinal % 64)) != 0
    }

    pub fn finish_job(&mut self, job: u64) {
        if self.job == Some(job) {
            self.job = None;
            self.retry = self.needs_job();
        }
    }

    /// 📌️ Replaces queued demand with the current viewport without interrupting the active thumbnail.
    pub fn set_interest(&mut self, interest: PickerInterest) {
        let visible = std::array::from_fn(|word| interest.visible[word].get());
        let next = std::array::from_fn(|word| interest.pending[word].get() & !self.settled[word]);
        let was_evicting = self.eviction_needed();
        let pending_changed = next != self.pending;
        if visible != self.visible { self.previous = self.visible; self.visible = visible; }
        self.pending = next;
        if pending_changed || was_evicting != self.eviction_needed() || self.eviction_needed() { self.retry = self.needs_job(); }
    }

    pub fn take_retry(&mut self) -> bool { std::mem::take(&mut self.retry) }
    pub fn needs_job(&self) -> bool { self.job.is_none() && (self.next().is_some() || self.eviction_needed() || self.evicting.is_some()) }

    fn protected(&self, ordinal: usize) -> bool { (self.visible[ordinal / 64] | self.previous[ordinal / 64]) & (1u64 << (ordinal % 64)) != 0 }
    fn eviction_needed(&self) -> bool { self.entries.len() > RETAINED_PREVIEWS && (0..WORDS).any(|word| self.ready[word] & !(self.visible[word] | self.previous[word]) != 0) }

    fn next(&self) -> Option<usize> {
        self.pending.iter().enumerate().find(|(_, bits)| **bits != 0).map(|(word, bits)| word * 64 + bits.trailing_zeros() as usize)
    }

    fn settle(&mut self, ordinal: usize) {
        let bit = 1u64 << (ordinal % 64);
        self.pending[ordinal / 64] &= !bit;
        self.settled[ordinal / 64] |= bit;
    }

    pub fn terminal_is_empty(&self) -> bool { self.entries.capacity() == 0 && self.retiring.is_none() && self.evicting.is_none() }

    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(owner) = &self.evicting { return if owner.terminal_is_empty() { Ok(RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<PagedPngDataUri>>>(), depth: 1, ..Default::default() }) } else { owner.next_demand(body) }; }
        self.retiring.as_ref().map_or_else(|| Ok(RetirementDemand { depth: usize::from(!self.terminal_is_empty()), ..Default::default() }), |owner| owner.next_demand(body))
    }

    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, PluginLifecycleFailure> {
        if let Some(owner) = &mut self.evicting {
            if !owner.terminal_is_empty() { return plugin_settle_poll(owner.step(body, effect)); }
            let demand = RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<PagedPngDataUri>>>(), depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(RetainedCloneStep::Progress(Default::default())); }
            plugin_pay_unit(effect)?;
            self.evicting = None;
            return Ok(RetainedCloneStep::Progress(copy(demand.copy_bytes)));
        }
        if let Some(owner) = &mut self.retiring {
            if !owner.terminal_is_empty() { return plugin_settle_poll(owner.step(body, effect)); }
            plugin_pay_unit(effect)?;
            self.retiring = None;
        } else if self.entries.capacity() != 0 {
            plugin_pay_unit(effect)?;
            self.retiring = Some(ControlledRetirement::retain(std::mem::take(&mut self.entries)));
        }
        Ok(if self.terminal_is_empty() { RetainedCloneStep::Complete(copy(0)) } else { RetainedCloneStep::Progress(copy(0)) })
    }
}

fn copy(bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } }

/// 🖼️ Work stays in an isolated job while its result transfers into the scene's catalogue.
#[derive(Default)]
pub struct PreviewRun {
    work: Option<(usize, Box<ThumbnailWork>)>,
    rejected: Option<ControlledRetirement<PagedRasterLease>>,
    published: bool,
    eviction_cursor: usize,
}

impl PreviewRun {
    /// 📬️ Returns whether one new thumbnail became available and whether the job is done.
    pub fn advance(&mut self, catalogue: &mut PickerPreviews, assets: &[RasterSceneAsset], cx: &mut StepContext<'_>) -> Result<(bool, bool), OriginalTurnFailure> {
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok((false, false)); }
        let body = cx.fuel_remaining().min(4096) as usize;
        if self.published || self.rejected.is_some() {
            if self.close_step(cx)? { self.published = false; }
            return Ok((false, false));
        }
        if let Some((ordinal, work)) = &mut self.work {
            if work.output_ready() {
                let extra = size_of::<Entry>() + 2 * size_of::<u64>();
                let grant = cx.retained_grant();
                if cx.fuel_remaining() < 2 || grant.maximum_items < 2 || grant.maximum_copy_bytes < extra || grant.maximum_depth == 0 { return Ok((false, false)); }
                let child = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - extra, ..grant };
                let epoch = catalogue.epoch.checked_add(1).ok_or_else(|| ValueError::invariant("drawing.picker.epoch"))?;
                let turn = work.take_output(child);
                let result = turn.result.map(|output| match output {
                    Some((source, mut progress)) => {
                        catalogue.entries.push((*ordinal, source));
                        catalogue.settle(*ordinal);
                        catalogue.ready[*ordinal / 64] |= 1u64 << (*ordinal % 64);
                        catalogue.epoch = epoch;
                        self.published = true;
                        work.cancel();
                        progress.copied_items += 1;
                        progress.copied_bytes += extra;
                        RetainedCloneStep::Progress(progress)
                    }
                    None => RetainedCloneStep::Progress(Default::default()),
                });
                receive_original_retained_work(cx, RetainedWorkOutcome { result, work: turn.work + u128::from(self.published) })?;
                return Ok((self.published, false));
            }
            if !cx.admit_work_step(work.demands(body)?)? { return Ok((false, false)); }
            let grant = cx.retained_grant();
            if let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| work.advance(body, effect))? {
                receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
            }
            return Ok((false, false));
        }
        if let Some(owner) = &mut catalogue.evicting {
            if !owner.terminal_is_empty() {
                let demand = owner.next_demand(body)?;
                close_original_source_effect_step(cx, demand, |effect| owner.step(body, effect))?;
                return Ok((false, false));
            }
            let demand = RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<PagedPngDataUri>>>(), depth: 1, ..Default::default() };
            if !Self::pay_clear(demand, cx)? { return Ok((false, false)); }
            catalogue.evicting = None;
            return Ok((false, false));
        }
        if catalogue.eviction_needed() {
            if self.eviction_cursor >= catalogue.entries.len() { self.eviction_cursor = 0; }
            let ordinal = catalogue.entries[self.eviction_cursor].0;
            if catalogue.protected(ordinal) {
                cx.consume_fuel(1);
                self.eviction_cursor += 1;
                return Ok((false, false));
            }
            let demand = RetirementDemand { copy_bytes: 2 * size_of::<Entry>() + size_of::<Option<ControlledRetirement<PagedPngDataUri>>>(), depth: 1, ..Default::default() };
            let epoch = catalogue.epoch.checked_add(1).ok_or_else(|| ValueError::invariant("drawing.picker.epoch"))?;
            if cx.retained_grant().maximum_items == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok((false, false)); }
            cx.consume_retained(copy(demand.copy_bytes))?;
            cx.consume_fuel(1);
            let (ordinal, source) = catalogue.entries.swap_remove(self.eviction_cursor);
            let bit = 1u64 << (ordinal % 64);
            catalogue.ready[ordinal / 64] &= !bit;
            catalogue.settled[ordinal / 64] &= !bit;
            catalogue.epoch = epoch;
            catalogue.evicting = Some(ControlledRetirement::retain(source));
            self.eviction_cursor = 0;
            return Ok((false, false));
        }
        let Some(ordinal) = catalogue.next() else { return Ok((false, true)); };
        let asset = assets.get(ordinal).ok_or_else(|| ValueError::invariant("drawing.picker.asset-ordinal"))?;
        if catalogue.entries.capacity() == 0 {
            reserve(&mut catalogue.entries, assets.len(), cx)?;
            return Ok((false, false));
        }
        let mut demand = ThumbnailWork::admission_demand();
        let lease_bytes = size_of::<PagedRasterLease>();
        let copy_bytes = lease_bytes + size_of::<usize>() + size_of::<Box<ThumbnailWork>>() + size_of::<ThumbnailWork>();
        demand.copy_bytes += copy_bytes;
        demand.capacity_bytes = size_of::<ThumbnailWork>();
        let grant = cx.retained_grant();
        if grant.maximum_items < 2 || !cx.admit_work_step(demand)? { return Ok((false, false)); }
        let grant = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            *effect.actual() = Some(0);
            let lease = PagedRasterLease(Arc::clone(&asset.image));
            match ThumbnailWork::admit(lease, effect.grant()) {
                Ok((worker, mut progress)) => {
                    self.work = Some((ordinal, Box::new(worker)));
                    *effect.actual() = Some(demand.capacity_bytes);
                    progress.retained_capacity_bytes += demand.capacity_bytes;
                    progress.copied_items += 1;
                    progress.copied_bytes += copy_bytes;
                    Ok(RetainedCloneStep::Progress(progress))
                }
                Err((error, lease)) => {
                    self.rejected = Some(ControlledRetirement::retain(lease));
                    Err(error.with_retained_progress(copy(lease_bytes)))
                }
            }
        })? else { return Ok((false, false)); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok((false, false))
    }

    /// 🛑️ Marks only the failed source and preserves any completed thumbnail.
    pub fn refuse_current(&self, catalogue: &mut PickerPreviews) -> bool {
        if self.published || catalogue.evicting.is_some() || (self.work.is_none() && catalogue.eviction_needed()) { return false; }
        let ordinal = self.work.as_ref().map(|(ordinal, _)| *ordinal).or_else(|| catalogue.next());
        if let Some(ordinal) = ordinal {
            catalogue.settle(ordinal);
            return true;
        }
        false
    }

    pub fn cancel(&mut self) { if let Some((_, work)) = &mut self.work { work.cancel(); } }
    pub fn terminal_is_empty(&self) -> bool { self.work.is_none() && self.rejected.is_none() }

    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(owner) = &self.rejected {
            if !owner.terminal_is_empty() { return owner.next_demand(body); }
            return Ok(RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<PagedRasterLease>>>(), depth: 1, ..Default::default() });
        }
        if let Some((_, work)) = &self.work {
            if !work.terminal_is_empty() { return work.close_demands(body); }
            return Ok(RetirementDemand { copy_bytes: size_of::<Option<(usize, Box<ThumbnailWork>)>>(), release_bytes: size_of::<ThumbnailWork>(), depth: 1, ..Default::default() });
        }
        Ok(RetirementDemand::default())
    }

    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demands(body)?;
        if let Some(owner) = &mut self.rejected {
            if !owner.terminal_is_empty() {
                close_original_source_effect_step(cx, demand, |effect| owner.step(body, effect))?;
                return Ok(false);
            }
            if !Self::pay_clear(demand, cx)? { return Ok(false); }
            self.rejected = None;
        } else if let Some((_, work)) = &mut self.work {
            if !work.terminal_is_empty() {
                close_original_source_effect_step(cx, demand, |effect| work.close_step(body, effect))?;
                return Ok(false);
            }
            if !Self::pay_clear(demand, cx)? { return Ok(false); }
            self.work = None;
        }
        Ok(self.terminal_is_empty())
    }

    fn pay_clear(demand: RetirementDemand, cx: &mut StepContext<'_>) -> Result<bool, ValueError> {
        if cx.retirement_should_yield() || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { released_bytes: demand.release_bytes, ..copy(demand.copy_bytes) })?;
        cx.consume_fuel(1);
        Ok(true)
    }

}

fn reserve(entries: &mut Vec<Entry>, count: usize, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    let capacity = count.checked_mul(size_of::<Entry>()).ok_or_else(|| ValueError::invariant("drawing.picker.entry-capacity"))?;
    let copied = size_of::<Vec<Entry>>();
    let demand = RetirementDemand { copy_bytes: copied, capacity_bytes: capacity, depth: 1, ..Default::default() };
    if !cx.admit_work_step(demand)? { return Ok(()); }
    let grant = cx.retained_grant();
    let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| {
        if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        *effect.actual() = Some(0);
        let result = entries.try_reserve_exact(count);
        let actual = entries.capacity() * size_of::<Entry>();
        *effect.actual() = Some(actual);
        let progress = RetainedCloneProgress { retained_capacity_bytes: actual, ..copy(copied) };
        if result.is_err() || actual > effect.grant().maximum_capacity_bytes { return Err(ValueError::invariant("drawing.picker.entry-allocation").with_retained_progress(progress)); }
        Ok(RetainedCloneStep::Progress(progress))
    })? else { return Ok(()); };
    receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
    Ok(())
}

#[cfg(test)]
#[path = "🧪️interest/🦀️.rs"]
mod interest_tests;

#[cfg(test)]
#[path = "🪟️retention/🦀️.rs"]
mod retention_tests;
