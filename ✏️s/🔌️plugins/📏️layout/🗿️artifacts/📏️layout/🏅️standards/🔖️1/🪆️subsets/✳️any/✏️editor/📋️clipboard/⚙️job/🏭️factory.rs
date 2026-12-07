//! 🏭️ Funded retirement issuer for the typed Clipboard packet receiver.
use std::sync::Arc;
use semio_framework_job::{OriginalTurnFailure, StepContext, close_original_effect_step, receive_original_retained_work};
use semio_framework_value::{ArtifactOwnedValueRetirementFactory, FactoryAuthority, OwnedValueRetirementFactory, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};
use semio_framework_value::retirement::allocation_return::{admit_shared_allocation, shared_allocation_value_demand, shared_allocation_work_demand};
use semio_s_artifact_layout_layout_clipboard_core::packet::LayoutClipboard;

type Factory = OwnedValueRetirementFactory<LayoutClipboard>;
/// 🪪️ Original typed retirement authority for a decoded Layout Clipboard packet.
pub type PacketIssuer = dyn ArtifactOwnedValueRetirementFactory<LayoutClipboard>;

/// 🎟️ Holds the factory's genuine funded Arc until all receiver aliases return.
#[derive(Default)]
pub struct PacketFactory {
    factory: Option<Arc<PacketIssuer>>,
    closing_factory: Option<FactoryAuthority>,
    closing: bool,
}

impl PacketFactory {
    /// 🏗️ Admits the actual shared factory allocation on the job's original Source turn.
    pub fn step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing { return Err(ValueError::invariant("Clipboard packet factory is closing").into()); }
        if self.factory.is_some() { return Ok(true); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        let mut demand = shared_allocation_value_demand::<Factory>()?;
        demand.copy_bytes = demand.copy_bytes.checked_add(std::mem::size_of::<Option<Arc<PacketIssuer>>>()).ok_or_else(|| ValueError::invariant("Clipboard factory extent overflow"))?;
        let grant = cx.retained_grant();
        if !retained_clone_grant_admits(grant, demand) { return Ok(false); }
        let quote = shared_allocation_work_demand();
        let Some((result, work)) = cx.with_original_effect(grant, |_, effect| {
            if !effect.performed(quote)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let turn = admit_shared_allocation(Factory::default(), grant, effect.actual());
            let (factory, mut progress) = turn.result.map_err(|(error, _)| error)?;
            progress.copied_bytes = demand.copy_bytes;
            self.factory = Some(factory);
            Ok(RetainedCloneStep::Complete(progress))
        })? else { return Ok(false) };
        receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result, work })?;
        Ok(self.factory.is_some())
    }

    /// 🪪️ Borrows the exact factory authority for decoder admission.
    pub fn get(&self) -> Option<&Arc<PacketIssuer>> { self.factory.as_ref() }

    /// ♻️ Requests paid release after decoder and output factory aliases close.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// 📏️ Quotes the next authority transfer or retirement.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(owner) = &self.closing_factory { return if owner.terminal_is_empty() { Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<FactoryAuthority>>(), depth: 1, ..Default::default() }) } else { owner.demands(body) }; }
        Ok(RetirementDemand { copy_bytes: if self.factory.is_some() { std::mem::size_of::<Option<Arc<PacketIssuer>>>() + std::mem::size_of::<Option<FactoryAuthority>>() } else { 0 }, depth: usize::from(self.factory.is_some()), ..Default::default() })
    }

    /// 🧹️ Retires one factory authority frontier under its original effect.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.closing { return Err(ValueError::invariant("Clipboard packet factory is not closing").into()); }
        if self.closing_factory.is_none() && self.factory.is_some() {
            let demand = self.close_demand(cx.retained_grant().maximum_copy_bytes)?;
            let grant = cx.retained_grant();
            if cx.retirement_should_yield() || !retained_clone_grant_admits(grant, demand) { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            self.closing_factory = Some(FactoryAuthority::new(self.factory.take().expect("Clipboard factory authority")));
            return Ok(false);
        }
        if let Some(owner) = &mut self.closing_factory {
            if !owner.terminal_is_empty() {
                let body = cx.retained_grant().maximum_copy_bytes;
                close_original_effect_step(cx, owner.demands(body)?, |effect| owner.step(body, effect))?;
                return Ok(false);
            }
            let bytes = std::mem::size_of::<Option<FactoryAuthority>>();
            let grant = cx.retained_grant();
            if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            self.closing_factory = None;
        }
        Ok(self.terminal_is_empty())
    }

    /// ✅️ The factory owner and its retirement authority are both empty.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.factory.is_none() && self.closing_factory.is_none() }
}

impl Drop for PacketFactory {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.factory.is_none() && self.closing_factory.is_none(), "Clipboard packet factory requires funded closure"); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::RetainedCloneGrant;

    const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1024 * 1024, maximum_release_bytes: 1024 * 1024, maximum_depth: 64 };
    const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };

    #[test]
    fn original_factory_birth_and_cancellation_settle() {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(743), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
        let mut factory = PacketFactory::default();
        for _ in 0..128 { if caller.turn(GRANT, |cx| factory.step(cx)).unwrap() { break; } }
        assert!(factory.get().is_some());
        factory.begin_close(); caller.cancel().cancel_now();
        for _ in 0..10000 { if factory.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| factory.close_step(cx)).unwrap(); }
        assert!(factory.terminal_is_empty()); caller.retire(STOCK);
    }
}
