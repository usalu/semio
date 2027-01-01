//! 📌️ One funded visible-row request owned by the mounted Raster instance.
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::{RetainedCloneGrant, retained_clone_grant_admits};
use semio_plugin::{ArtifactInstanceOperationOwner, PluginLifecycleFailure, PluginLifecycleStep};
use semio_plugin::__job::{OriginalTurnFailure, StepContext};

/// 🪪️ A row address is only an opaque token until the matching source lease and incarnation are checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VisibleCandidate {
    pub snapshot: usize,
    pub row: usize,
    pub generation: u64,
    pub revision: [u8; 32],
    pub incarnation: u64,
}

/// 🧵️ The instance retains at most one candidate and never dereferences its address.
#[derive(Default)]
pub struct RasterInstanceOwner { candidate: Option<VisibleCandidate>, cache: Option<Box<super::cache::ThumbnailCache>>, refresh: Option<u32>, closing: bool }

impl RasterInstanceOwner {
    pub(crate) fn candidate_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Option<VisibleCandidate>>() + size_of::<Option<u32>>() + 1, depth: 1, ..Default::default() }
    }

    fn pay(cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let demand = Self::candidate_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < 40 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(40);
        Ok(true)
    }

    /// 🛎️ Records one scoped refresh after its completed cache entry is admitted.
    pub fn request_refresh(&mut self, instance: u32, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || instance == 0 { return Ok(false); }
        if self.refresh == Some(instance) { return Ok(true); }
        if self.refresh.is_some() { return Ok(false); }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<u32>>(), depth: 1, ..Default::default() };
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; cx.consume_fuel(1);
        self.refresh = Some(instance);
        Ok(true)
    }
    /// 🔎️ Borrows the exact instance's outstanding panel refresh.
    pub fn refresh_pending(&self, instance: u32) -> bool { !self.closing && self.refresh == Some(instance) }
    /// ✅️ Acknowledges only the panel refresh admitted by the host outbox.
    pub fn take_refresh(&mut self, instance: u32) -> bool {
        if self.refresh_pending(instance) { self.refresh = None; true } else { false }
    }

    /// 🗂️ Admits one private cache only under its original allocation grant.
    pub fn admit_cache(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing { return Ok(false); }
        if self.cache.is_some() { return Ok(true); }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<Box<super::cache::ThumbnailCache>>>(), capacity_bytes: std::mem::size_of::<super::cache::ThumbnailCache>(), depth: 1, ..Default::default() };
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        self.cache = Some(Box::new(super::cache::ThumbnailCache::default()));
        Ok(true)
    }

    /// 🔎️ Borrows this instance's live preview data.
    pub fn cache(&self) -> Option<&super::cache::ThumbnailCache> {
        if self.closing { None } else { self.cache.as_deref() }
    }

    /// 🫴️ Borrows only this live instance's cache.
    pub fn cache_mut(&mut self) -> Option<&mut super::cache::ThumbnailCache> {
        if self.closing { None } else { self.cache.as_deref_mut() }
    }

    /// 📥️ Retains the latest materialized row until the actor takes its exact request.
    pub fn offer(&mut self, candidate: VisibleCandidate, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || candidate.snapshot == 0 || candidate.row == 0 || !Self::pay(cx)? { return Ok(false); }
        self.candidate = Some(candidate);
        Ok(true)
    }

    /// 🪟️ Protects cached rows still materialized in a completed Layers render.
    pub fn record_visible(&mut self, visible: u128, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if let Some(cache) = self.cache_mut() { cache.record_visible(visible, cx)?; }
        Ok(())
    }

    /// 👁️ Copies the current opaque token under the original caller grant.
    pub fn peek(&self, cx: &mut StepContext<'_>) -> Result<Option<VisibleCandidate>, OriginalTurnFailure> {
        if self.closing || self.candidate.is_none() || !Self::pay(cx)? { return Ok(None); }
        Ok(self.candidate)
    }

    /// 🧹️ Retires only the matching stale request, including after cancellation.
    pub fn discard(&mut self, expected: VisibleCandidate, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let demand = Self::candidate_demand();
        if self.closing || cx.retirement_should_yield() || cx.fuel_remaining() < 40 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(40);
        if self.candidate != Some(expected) { return Ok(false); }
        self.candidate = None;
        Ok(true)
    }

    /// 📤️ Transfers a matching token; callers must independently hold its exact committed source lease.
    pub fn take(&mut self, expected: VisibleCandidate, cx: &mut StepContext<'_>) -> Result<Option<VisibleCandidate>, OriginalTurnFailure> {
        if self.closing || !Self::pay(cx)? || self.candidate != Some(expected) { return Ok(None); }
        Ok(self.candidate.take())
    }
}

impl ArtifactInstanceOperationOwner for RasterInstanceOwner {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.closing { return Ok(Self::candidate_demand()); }
        if let Some(cache) = &self.cache {
            if !cache.is_empty() { return cache.retirement_demand(body); }
            return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<Box<super::cache::ThumbnailCache>>>(), release_bytes: std::mem::size_of::<super::cache::ThumbnailCache>(), depth: 1, ..Default::default() });
        }
        Ok(Default::default())
    }
    fn maintenance_step(&mut self, _cx: &mut StepContext<'_>, _grant: RetainedCloneGrant) -> Result<PluginLifecycleStep, PluginLifecycleFailure> {
        Ok(PluginLifecycleStep::Complete(Default::default()))
    }
    fn close_step(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<PluginLifecycleStep, PluginLifecycleFailure> {
        if self.closing && self.cache.is_none() { return Ok(PluginLifecycleStep::Complete(Default::default())); }
        let grant = semio_plugin::app::original_lifecycle_grant(cx, grant);
        let demand = self.retirement_demands(grant.maximum_copy_bytes)?;
        if cx.retirement_should_yield() || !semio_plugin::app::plugin_grant_funds(demand, grant) { return Ok(PluginLifecycleStep::AwaitingInput { reason: "Raster candidate close requires its original grant" }); }
        if !self.closing {
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            cx.consume_retained(progress)?;
            cx.consume_fuel(1);
            self.candidate = None;
            self.refresh = None;
            self.closing = true;
            return Ok(if self.cache.is_none() { PluginLifecycleStep::Complete(progress) } else { PluginLifecycleStep::Progress(progress) });
        }
        if self.cache.as_ref().is_some_and(|cache| !cache.is_empty()) {
            let before = cx.retained_progress();
            cx.with_retained_loan(grant, |cx| self.cache.as_mut().expect("cache remains present").retire_step(cx))?;
            return Ok(PluginLifecycleStep::Progress(semio_plugin::app::original_lifecycle_delta(before, cx.retained_progress())?));
        }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() };
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        drop(self.cache.take());
        Ok(PluginLifecycleStep::Complete(progress))
    }
    fn terminal_is_empty(&self) -> bool { self.closing && self.candidate.is_none() && self.cache.is_none() && self.refresh.is_none() }
}

#[path = "🔍️validate/🦀️.rs"]
pub mod validate;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
