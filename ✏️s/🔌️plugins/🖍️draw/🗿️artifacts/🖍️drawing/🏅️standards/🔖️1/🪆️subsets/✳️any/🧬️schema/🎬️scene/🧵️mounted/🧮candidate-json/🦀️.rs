//! 🧮️ Owns the private JSON projection until an exact mounted candidate can publish it.

use std::mem::size_of;

use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_pack_json::JsonBorrowedPagedOutput;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep,
    RetirementDemand, ValueError,
};
use semio_plugin::app::{plugin_pay_unit, plugin_settle_poll};
use semio_plugin::PluginLifecycleFailure;

use super::scene_bindings::SceneBindings;
use super::scene_json_source::{RasterText, SceneFrame, SceneJsonSource};
use super::scene_json_turn::write_scene_json_turn;
use super::{DocumentScenePlan, PublicationPlan, PublicationPlanBinding, SceneIdentity, SceneLaneBytes};

#[derive(semio_framework_value::RetireOwned)]
struct SceneJsonOwners {
    bindings: Option<SceneBindings>,
    output: Option<SceneLaneBytes>,
}

pub(super) struct CandidateJson {
    identity: SceneIdentity,
    job: u64,
    plan: PublicationPlanBinding,
    assets_only: bool,
    segment_limit: usize,
    cancelled: bool,
    frame: Option<SceneFrame>,
    writer: Option<JsonBorrowedPagedOutput>,
    owners: Option<SceneJsonOwners>,
    retiring: Option<ControlledRetirement<SceneJsonOwners>>,
}

impl CandidateJson {
    pub(super) fn new(
        identity: SceneIdentity,
        job: u64,
        plan: PublicationPlan<'_>,
        assets_only: bool,
        frame: Option<SceneFrame>,
        segment_limit: usize,
    ) -> Self {
        Self {
            identity,
            job,
            plan: plan.binding(),
            assets_only,
            segment_limit,
            cancelled: false,
            frame,
            writer: None,
            owners: Some(SceneJsonOwners { bindings: None, output: None }),
            retiring: None,
        }
    }

    fn matches(&self, identity: SceneIdentity, job: u64, plan: PublicationPlan<'_>) -> bool {
        !self.cancelled
            && self.identity.matches(identity)
            && self.job == job
            && self.plan == plan.binding()
    }

    pub(super) fn ready(&self) -> bool {
        !self.cancelled && self.owners.as_ref().is_some_and(|owners| owners.output.is_some())
    }

    pub(super) fn advance(
        &mut self,
        identity: SceneIdentity,
        job: u64,
        plan: PublicationPlan<'_>,
        assets: &[RasterText],
        cx: &mut StepContext<'_>,
    ) -> Result<(), OriginalTurnFailure> {
        self.advance_reusing(identity, job, plan, assets, None, cx)
    }

    pub(super) fn advance_reusing(
        &mut self, identity: SceneIdentity, job: u64, plan: PublicationPlan<'_>, assets: &[RasterText],
        baseline: Option<(&DocumentScenePlan, &[RasterText])>, cx: &mut StepContext<'_>,
    ) -> Result<(), OriginalTurnFailure> {
        if !self.matches(identity, job, plan) {
            return Err(ValueError::invariant("drawing.viewer.json-owner-changed").into());
        }
        let owners = self.owners.as_mut()
            .ok_or_else(|| ValueError::invariant("drawing.viewer.json-owner-missing"))?;
        if owners.output.is_some() {
            return Ok(());
        }
        if owners.bindings.is_none() {
            let bytes = size_of::<Option<SceneBindings>>();
            if !admit_metadata(cx, bytes) {
                return Ok(());
            }
            owners.bindings = Some(SceneBindings::new(identity, job, plan, assets, self.assets_only));
            settle_metadata(cx, bytes)?;
            return Ok(());
        }
        let bindings = owners.bindings.as_mut().unwrap();
        if !bindings.ready(identity, job, plan, assets) {
            return bindings.advance(identity, job, plan, assets, cx);
        }
        if self.writer.is_none() {
            let bytes = size_of::<Option<JsonBorrowedPagedOutput>>();
            if !admit_metadata(cx, bytes) {
                return Ok(());
            }
            let segment_bytes = semio_ui_contract::window_resource::WINDOW_RESOURCE_MAX_BYTES - 3;
            let ceiling = self.segment_limit.saturating_mul(segment_bytes);
            self.writer = Some(JsonBorrowedPagedOutput::new(64, ceiling)?);
            settle_metadata(cx, bytes)?;
            return Ok(());
        }
        let source = SceneJsonSource::new_reusing(plan, assets, bindings, self.frame.as_ref(), self.assets_only, baseline)?;
        write_scene_json_turn(self.writer.as_mut().unwrap(), &source, &mut owners.output, cx)
    }

    pub(super) fn take(
        &mut self,
        identity: SceneIdentity,
        job: u64,
        plan: PublicationPlan<'_>,
        grant: RetainedCloneGrant,
    ) -> Option<(SceneLaneBytes, RetainedCloneProgress)> {
        let bytes = size_of::<Option<SceneLaneBytes>>();
        if !self.matches(identity, job, plan) || grant.maximum_items == 0
            || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes
        {
            return None;
        }
        let output = self.owners.as_mut()?.output.take()?;
        Some((output, RetainedCloneProgress {
            copied_items: 1,
            copied_bytes: bytes,
            ..Default::default()
        }))
    }

    pub(super) fn cancel(&mut self) {
        self.cancelled = true;
    }

    pub(super) fn terminal_is_empty(&self) -> bool {
        self.writer.is_none() && self.owners.is_none() && self.retiring.is_none()
    }

    pub(super) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(writer) = self.writer.as_ref() {
            if writer.terminal_is_empty() {
                return Ok(RetirementDemand {
                    copy_bytes: size_of::<Option<JsonBorrowedPagedOutput>>(), depth: 1, ..Default::default()
                });
            }
            if !writer.close_requested() {
                return Ok(RetirementDemand {
                    copy_bytes: size_of::<bool>(), depth: 1, ..Default::default()
                });
            }
            return writer.close_demands(body);
        }
        match self.retiring.as_ref() {
            Some(owner) if !owner.terminal_is_empty() => owner.next_demand(body),
            _ => Ok(RetirementDemand { depth: usize::from(!self.terminal_is_empty()), ..Default::default() }),
        }
    }

    pub(super) fn close_step(
        &mut self,
        body: usize,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, PluginLifecycleFailure> {
        if self.terminal_is_empty() {
            return Ok(RetainedCloneStep::Complete(Default::default()));
        }
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        if let Some(writer) = self.writer.as_mut() {
            if writer.terminal_is_empty() {
                let bytes = size_of::<Option<JsonBorrowedPagedOutput>>();
                if grant.maximum_copy_bytes < bytes {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                }
                plugin_pay_unit(effect)?;
                self.writer = None;
                return Ok(RetainedCloneStep::Progress(RetainedCloneProgress {
                    copied_items: 1, copied_bytes: bytes, ..Default::default()
                }));
            }
            if !writer.close_requested() {
                let progress = writer.cancel(effect)?.unwrap_or_default();
                return Ok(RetainedCloneStep::Progress(progress));
            }
            return plugin_settle_poll(writer.close_step(body, effect))
                .map(|step| RetainedCloneStep::Progress(step.progress()));
        }
        if let Some(owner) = self.retiring.as_mut() {
            if !owner.terminal_is_empty() {
                return plugin_settle_poll(owner.step(body, effect));
            }
            plugin_pay_unit(effect)?;
            self.retiring = None;
            return Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                copied_items: 1,
                ..Default::default()
            }));
        }
        plugin_pay_unit(effect)?;
        self.retiring = self.owners.take().map(ControlledRetirement::retain);
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress {
            copied_items: 1,
            ..Default::default()
        }))
    }
}

fn admit_metadata(cx: &StepContext<'_>, bytes: usize) -> bool {
    let grant = cx.retained_grant();
    !cx.is_cancelled() && !cx.should_yield() && cx.fuel_remaining() != 0 && grant.maximum_items != 0
        && grant.maximum_depth != 0 && grant.maximum_copy_bytes >= bytes
}

fn settle_metadata(cx: &mut StepContext<'_>, bytes: usize) -> Result<(), OriginalTurnFailure> {
    cx.consume_retained(RetainedCloneProgress {
        copied_items: 1,
        copied_bytes: bytes,
        ..Default::default()
    })?;
    cx.consume_fuel(1);
    Ok(())
}
