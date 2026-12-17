//! 💼️ A Source-owned caller recipient for one authenticated canonical pair projection.
use super::*;
use semio_framework_dsl_record::receiving::OwnedSlot;
use semio_framework_job::{close_original_effect_step, OriginalNativeRetirement, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{retirement::RetireOwned, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError};

/// 🚧️ Separates a projection fence refusal from a caller Source refusal.
pub(crate) enum PaidProjectionFailure { Source(OriginalTurnFailure), Fence(CanonicalPairMountError) }
impl From<OriginalTurnFailure> for PaidProjectionFailure { fn from(error: OriginalTurnFailure) -> Self { Self::Source(error) } }
impl From<ValueError> for PaidProjectionFailure { fn from(error: ValueError) -> Self { Self::Source(error.into()) } }

/// 🧳️ Holds both accepted and rejected outputs until this Source pays their retirement.
pub(crate) struct PaidPairProjection<T: RetireOwned> {
    source: OriginalSourceBinding,
    slot: OwnedSlot<T>,
    published: bool,
}
impl<T: RetireOwned> PaidPairProjection<T> {
    /// 📥️ Admits the empty recipient on the actual original caller Source.
    pub(crate) fn admit(cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let bytes = std::mem::size_of::<Self>();
        let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        if cx.should_yield() || cx.is_cancelled() || !cx.admit_work_step(demand)? { return Ok(None) }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(Some(Self { source: OriginalSourceBinding::borrow(cx), slot: OwnedSlot::default(), published: false }))
    }
    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.source.matches(cx) { return Err(ValueError::invariant("canonical projection changed its original Source").into()) }
        Ok(())
    }
    /// 📥️ Retains any callback result even when the actor or final authorization fence refuses it.
    pub(crate) fn project(
        &mut self, binding: &HubRemoteBinding, mount: &CanonicalPairMount, wall_now_ms: i64, cx: &mut StepContext<'_>,
        project: impl FnOnce(&CanonicalPairMountIdentity, &ArtifactFrontier, &[u8], &[u8], &mut Option<T>, &mut StepContext<'_>) -> Result<(), CanonicalPairMountError>,
    ) -> Result<bool, PaidProjectionFailure> {
        let started = std::time::Instant::now();
        self.project_with_clock(binding, mount, || receipt_wall_now(wall_now_ms, started), cx, project)
    }
    pub(crate) fn project_with_clock(
        &mut self, binding: &HubRemoteBinding, mount: &CanonicalPairMount, clock: impl FnMut() -> i64, cx: &mut StepContext<'_>,
        project: impl FnOnce(&CanonicalPairMountIdentity, &ArtifactFrontier, &[u8], &[u8], &mut Option<T>, &mut StepContext<'_>) -> Result<(), CanonicalPairMountError>,
    ) -> Result<bool, PaidProjectionFailure> {
        self.validate(cx)?;
        if self.published || self.slot.value.is_some() { return Err(PaidProjectionFailure::Source(ValueError::invariant("canonical projection recipient is occupied").into())) }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<bool>(), depth: 1, ..Default::default() };
        if cx.should_yield() || cx.is_cancelled() || !cx.admit_work_step(demand)? { return Ok(false) }
        binding.project_mounted_canonical_pair_into_with_clock(mount, &mut self.slot.value, clock, |identity, frontier, pack, spr, output| project(identity, frontier, pack, spr, output, cx)).map_err(PaidProjectionFailure::Fence)?;
        if cx.is_cancelled() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled, "canonical projection was cancelled before publication").into()) }
        if cx.should_yield() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "canonical projection exhausted its publication turn").into()) }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<bool>(), ..Default::default() })?;
        cx.consume_fuel(1);
        self.published = true;
        Ok(true)
    }
    /// 👁️ Only a successful final fence permits a same-Source borrow.
    pub(crate) fn value(&self, cx: &StepContext<'_>) -> Result<Option<&T>, OriginalTurnFailure> {
        self.validate(cx)?;
        Ok(self.published.then(|| self.slot.value.as_ref()).flatten())
    }
}
impl<T: RetireOwned> OriginalNativeRetirement for PaidPairProjection<T> {
    fn close_on_source(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        cx.with_original_retirement(|cx| {
            if !self.slot.terminal_is_empty() {
                let demand = self.slot.close_demands(cx.retained_grant().maximum_copy_bytes)?;
                close_original_effect_step(cx, demand, |effect| self.slot.close_step(effect).map(RetainedCloneStep::Progress))?;
            } else if self.published {
                let demand = RetirementDemand { copy_bytes: std::mem::size_of::<bool>(), depth: 1, ..Default::default() };
                if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false) }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<bool>(), ..Default::default() })?;
                cx.consume_fuel(1); self.published = false;
            }
            Ok(self.terminal_is_empty())
        })
    }
    fn terminal_is_empty(&self) -> bool { self.slot.terminal_is_empty() && !self.published }
}
