//! ⏰️ The exact mounted Original reader and its worker share one readiness port.
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, ValueError};
use semio_framework_value::retirement::allocation_return::{admit_shared_allocation_from, shared_allocation_slot_demand, shared_uninitialized_work_demand};
use semio_plugin_actor_host::requests::SharedRequestReceiver;
use semio_plugin_decl_views::tool_run_contract::{ToolRunJobPort, ToolRunJobPortState};
use std::task::Waker;

#[cfg(test)]
#[path = "📖️original-wake-test.rs"]
mod tests;

/// 🪢️ A read-only scheduling port. The worker cannot dispatch effects through it.
#[derive(semio_framework_value::RetireOwned)]
pub struct DocumentOriginalReadWake(ToolRunJobPort);

impl DocumentOriginalReadWake {
    /// 🎟️ Admits one readiness backing into the mounted command's actual pending owner.
    pub fn admit(output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        const WORK: u64 = shared_uninitialized_work_demand() + 3;
        if output.is_some() { return Ok(true); }
        let mut demand = shared_allocation_slot_demand::<ToolRunJobPortState>()?;
        demand.copy_bytes += size_of::<Option<Self>>();
        let available = cx.retained_grant();
        if cx.should_yield() || cx.fuel_remaining() < WORK || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let grant = RetainedCloneGrant {
            maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes,
            maximum_depth: demand.depth, ..available
        };
        let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| {
            if !effect.performed(WORK)? { return Ok(RetainedCloneProgress::default()); }
            let mut input = Some(ToolRunJobPortState::default());
            let mut backing = None;
            let turn = admit_shared_allocation_from(&mut input, &mut backing, effect.grant(), effect.actual());
            let mut progress = turn.result?.progress();
            if let Some(inner) = backing {
                *output = Some(Self(ToolRunJobPort { inner }));
                progress.copied_bytes += size_of::<Option<Self>>();
            }
            Ok::<_,ValueError>(progress)
        })? else { return Ok(false); };
        cx.consume_work(work);
        cx.consume_retained(result?)?;
        Ok(output.is_some())
    }

    /// 👁️ Reports whether this operation is waiting on its own receiver.
    pub fn is_waiting(&self) -> bool { self.0.is_waiting() }

    pub(crate) fn alias(&self) -> Self { Self(self.0.clone()) }

    pub(super) fn waker(&self) -> Waker { self.0.request_waker() }

    pub(super) fn park_while_pending(&self, receiver: &SharedRequestReceiver) -> bool {
        self.0.wait();
        if receiver.is_pending() { return self.is_waiting(); }
        self.0.wake();
        false
    }
}
