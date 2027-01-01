//! 🧹️ Retryable original-grant retirement for one Raster preview recipient.
use crate::private_work::PrivateThumbnailWork;
use crate::candidate::validate::{ValidatedVisibleCandidate, VisibleCandidateValidation};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_framework_value::retirement::{RetireOwned, controlled::ControlledRetirement};
use semio_plugin::{ArtifactInstanceOperationOwnerAliasRetirement, ArtifactInstanceOperationOwnerHandle};
use semio_plugin::__job::{close_original_effect_step, close_original_source_effect_step, OriginalTurnFailure, StepContext};
use semio_plugin::plugin_app_close_prelude::{Effect, store::os_store::snapshot_read::SnapshotRead};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_ui_contract::UiText;
use std::mem::size_of;

/// 🧳️ Original optional owners remain in caller slots until a paid move.
pub struct RecipientRetirementSlots<'a> {
    pub work: &'a mut Option<PrivateThumbnailWork>,
    pub validator: &'a mut Option<VisibleCandidateValidation>,
    pub candidate: &'a mut Option<ValidatedVisibleCandidate>,
    pub text: &'a mut Option<UiText>,
    pub effects: &'a mut Option<Vec<Effect>>,
    pub read: &'a mut Option<SnapshotRead<RasterSnapshot>>,
    pub owner: &'a mut Option<ArtifactInstanceOperationOwnerHandle>,
}

enum Active {
    Work(ControlledRetirement<PrivateThumbnailWork>),
    Validator(ControlledRetirement<VisibleCandidateValidation>),
    Candidate(ControlledRetirement<ValidatedVisibleCandidate>),
    Text(ControlledRetirement<UiText>),
    Effects(ControlledRetirement<Vec<Effect>>),
    Read(ControlledRetirement<SnapshotRead<RasterSnapshot>>),
    Owner(ArtifactInstanceOperationOwnerAliasRetirement),
}
impl Active {
    fn empty(&self) -> bool { match self { Self::Work(v) => v.terminal_is_empty(), Self::Validator(v) => v.terminal_is_empty(), Self::Candidate(v) => v.terminal_is_empty(), Self::Text(v) => v.terminal_is_empty(), Self::Effects(v) => v.terminal_is_empty(), Self::Read(v) => v.terminal_is_empty(), Self::Owner(v) => v.terminal_is_empty() } }
    fn demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.empty() { return Ok(RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() }); }
        match self { Self::Work(v) => v.selected_demand(body), Self::Validator(v) => v.selected_demand(body), Self::Candidate(v) => v.selected_demand(body), Self::Text(v) => v.selected_demand(body), Self::Effects(v) => v.selected_demand(body), Self::Read(v) => v.selected_demand(body), Self::Owner(v) => v.demands(body) }
    }
}

/// ♻️ One retained close cursor; other original slots remain with the recipient.
#[derive(Default)]
pub struct RecipientRetirement { active: Option<Active> }
impl RecipientRetirement {
    /// 📏️ Quotes creation when not covered by the enclosing owner.
    pub fn constructor_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() } }
    /// 🏁️ Checks the helper and all original slots without changing them.
    pub fn terminal_is_empty(&self, slots: &RecipientRetirementSlots<'_>) -> bool { self.active.is_none() && slots.work.is_none() && slots.validator.is_none() && slots.candidate.is_none() && slots.text.is_none() && slots.effects.is_none() && slots.read.is_none() && slots.owner.is_none() }
    fn move_demand<T: RetireOwned>() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<T>>() + size_of::<ControlledRetirement<T>>() + size_of::<Option<Active>>(), depth: 1, ..Default::default() } }
    /// ⛽️ Quotes the next selected original-owner move or close step.
    pub fn next_demand(&self, slots: &RecipientRetirementSlots<'_>, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(active) = self.active.as_ref() { return active.demand(body); }
        Ok(if slots.work.is_some() { Self::move_demand::<PrivateThumbnailWork>() }
        else if slots.validator.is_some() { Self::move_demand::<VisibleCandidateValidation>() }
        else if slots.candidate.is_some() { Self::move_demand::<ValidatedVisibleCandidate>() }
        else if slots.text.is_some() { Self::move_demand::<UiText>() }
        else if slots.effects.is_some() { Self::move_demand::<Vec<Effect>>() }
        else if slots.read.is_some() { Self::move_demand::<SnapshotRead<RasterSnapshot>>() }
        else if slots.owner.is_some() { let mut d = ArtifactInstanceOperationOwnerAliasRetirement::constructor_demands(); d.copy_bytes += size_of::<Option<ArtifactInstanceOperationOwnerHandle>>() + size_of::<Option<Active>>(); d }
        else { RetirementDemand::default() })
    }
    /// ▶️ Pays and advances one close turn, including after cancellation.
    pub fn step(&mut self, slots: &mut RecipientRetirementSlots<'_>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.terminal_is_empty(slots) { return Ok(true); }
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 { return Ok(false); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.next_demand(slots, body)?;
        if !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        if self.active.as_ref().is_some_and(Active::empty) {
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1); self.active.take(); return Ok(self.terminal_is_empty(slots));
        }
        if let Some(active) = self.active.as_mut() {
            match active {
                Active::Work(v) => { close_original_effect_step(cx, demand, |effect| v.step(body, effect))?; }
                Active::Validator(v) => { close_original_effect_step(cx, demand, |effect| v.step(body, effect))?; }
                Active::Candidate(v) => { close_original_effect_step(cx, demand, |effect| v.step(body, effect))?; }
                Active::Text(v) => { close_original_effect_step(cx, demand, |effect| v.step(body, effect))?; }
                Active::Effects(v) => { close_original_effect_step(cx, demand, |effect| v.step(body, effect))?; }
                Active::Read(v) => { close_original_source_effect_step(cx, demand, |effect| v.step(body, effect))?; }
                Active::Owner(v) => { let grant = cx.retained_grant(); v.step(cx, grant).map_err(OriginalTurnFailure::from)?; }
            }
            return Ok(false);
        }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; cx.consume_fuel(1);
        self.active = Some(if let Some(v) = slots.work.take() { Active::Work(ControlledRetirement::retain(v)) }
        else if let Some(v) = slots.validator.take() { Active::Validator(ControlledRetirement::retain(v)) }
        else if let Some(v) = slots.candidate.take() { Active::Candidate(ControlledRetirement::retain(v)) }
        else if let Some(v) = slots.text.take() { Active::Text(ControlledRetirement::retain(v)) }
        else if let Some(v) = slots.effects.take() { Active::Effects(ControlledRetirement::retain(v)) }
        else if let Some(v) = slots.read.take() { Active::Read(ControlledRetirement::retain(v)) }
        else { Active::Owner(ArtifactInstanceOperationOwnerAliasRetirement::new(slots.owner.take().expect("selected owner"))) });
        Ok(false)
    }
}
impl Drop for RecipientRetirement {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.active.is_none(), "recipient retirement retains an original owner"); }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
