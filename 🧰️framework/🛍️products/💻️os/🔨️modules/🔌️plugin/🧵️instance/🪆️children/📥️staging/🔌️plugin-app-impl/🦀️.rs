//! 🎷️ Staged slice of the `plugin-app-impl` band of the mounted artifact instance: its `instance-children` members (WP6 step S0 of the instance family).
//!
//! 🔌️ The `PluginApp` implementation of the mounted artifact instance with the framework-reserved settle helpers and the maintenance stage constants.
use semio_plugin_ownership::bounded_ownership::ARTIFACT_LIVE_OUTPUT_SLOTS;
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use crate::children_components::ChildComposition;
use semio_plugin_decl_emission::Emit;
use semio_framework::{Fault, FaultFrom};
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueError, retained_clone::RetainedCloneStep};
use semio_plugin_ownership::sdk_fault::plugin_sdk_fault;
use std::future::Future;
use store::{MemberFactory, Mutation, ReferenceSpaceMember};
use protocol::OpText;
use semio_plugin_reactor_app::PluginApp;
use semio_ui_contract::*;

/// 🌡️ Occupancy of the child-root or child-member retirement registry at which maintenance spends out-of-turn steps on
/// it — a quarter of the fixed [`ARTIFACT_LIVE_OUTPUT_SLOTS`], as the stores' displaced-owner pressure is of theirs.
#[doc(hidden)]
pub const MAINTENANCE_CHILD_RETIREMENT_PRESSURE_OCCUPANCY: usize = ARTIFACT_LIVE_OUTPUT_SLOTS / 4;

impl<M: ReferenceSpaceMember + MemberFactory + 'static> ChildComposition<M> {
    /// 🌡️ True while the child-root or child-member retirement registry holds at least
    /// [`MAINTENANCE_CHILD_RETIREMENT_PRESSURE_OCCUPANCY`] retirements. An app that re-points a slot at a new
    /// content-addressed child per edit (writer mints one per keystroke) admits one of each per commit, which the single
    /// fair step per turn drains once per rotation: a typing run saturated the fixed slots with
    /// `interactive-job.child-root-retirement-saturated`.
    pub fn child_retirements_under_pressure(&self) -> bool {
        self.child_content_retirements.len() >= MAINTENANCE_CHILD_RETIREMENT_PRESSURE_OCCUPANCY || self.child_member_retirements.len() >= MAINTENANCE_CHILD_RETIREMENT_PRESSURE_OCCUPANCY
    }

    /// 🔎️ The first live child whose store still holds a returned read, with the quote of taking it.
    fn next_child_snapshot_read_return(&self) -> Result<Option<(usize, RetirementDemand)>, ValueError> {
        for (ordinal, entry) in self.children.entries_physical().enumerate() {
            let demand = entry.member.returned_snapshot_read_retirement_demand()?;
            if demand != RetirementDemand::default() { return Ok(Some((ordinal, demand))); }
        }
        Ok(None)
    }

    /// 🪹️ No live child holds a returned read and the pump owns no disposer.
    pub fn child_snapshot_read_returns_are_empty(&self) -> bool {
        self.child_snapshot_read_returns.terminal_is_empty() && matches!(self.next_child_snapshot_read_return(), Ok(None))
    }

    /// 📏️ Quotes the next unit of the live children's returned reads.
    pub fn child_snapshot_read_returns_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.child_snapshot_read_returns.retirement_demands(body, || Ok(self.next_child_snapshot_read_return()?.map(|(_, demand)| demand).unwrap_or_default()))
    }

    /// ♻️ Takes or disposes one returned read of a live child.
    pub fn advance_child_snapshot_read_return(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, Fault> {
        let next = if self.child_snapshot_read_returns.terminal_is_empty() { self.next_child_snapshot_read_return().map_err(|error| plugin_sdk_fault(error.into_message()))? } else { None };
        let (ordinal, demand) = next.unwrap_or_default();
        let children = &mut self.children;
        self.child_snapshot_read_returns.drive(demand, |original| {
            let entry = children.entries_mut_physical().nth(ordinal).ok_or_else(|| plugin_sdk_fault("returned child read lost its live member"))?;
            entry.member.take_returned_snapshot_read_retirement(original).map_err(|error| plugin_sdk_fault(error.into_message()))
        }, effect)
    }

    /// 👁️ Retires the live children's returned reads on the caller's grant; false while this turn moved them without finishing.
    ///
    /// 🐛️ Every batch item of a child is prepared against a read of that child's store. Nothing took those reads back
    /// while the child lived, so its 1,024 slots ran out and every later change of the embedded document was refused.
    pub fn reclaim_child_snapshot_read_returns(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let start = cx.retained_progress();
        while !self.child_snapshot_read_returns_are_empty() {
            if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || cx.retained_grant().maximum_items == 0 { return Ok(false); }
            let before = cx.retained_progress();
            semio_plugin_ownership::bounded_ownership::plugin_effect_turn(cx, |effect| self.advance_child_snapshot_read_return(effect))?;
            if cx.retained_progress() == before { return Ok(before == start); }
        }
        Ok(true)
    }
}
