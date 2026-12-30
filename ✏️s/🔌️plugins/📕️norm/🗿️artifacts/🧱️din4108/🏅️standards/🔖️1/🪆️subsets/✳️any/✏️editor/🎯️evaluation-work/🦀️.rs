//! 🎯️ The hosted evaluation of DIN 4108's registered empty-zone rule.

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod evaluation_work_tests;

#[cfg(test)]
static FIRST_RECEIVE: std::sync::Mutex<Vec<(EvaluationSource, String, u8)>> = std::sync::Mutex::new(Vec::new());

#[cfg(test)]
static LAST_FRONTIER: std::sync::Mutex<Vec<(EvaluationSource, String, u64)>> = std::sync::Mutex::new(Vec::new());
#[cfg(test)]
static LAST_RECONCILE: std::sync::Mutex<Vec<(EvaluationSource, String, u64)>> = std::sync::Mutex::new(Vec::new());

#[cfg(test)]
type EvaluationPhaseTrace = (EvaluationSource, String, Vec<(&'static str, usize, usize)>);
#[cfg(test)]
static EVALUATION_PHASES: std::sync::Mutex<Vec<EvaluationPhaseTrace>> = std::sync::Mutex::new(Vec::new());

#[cfg(test)]
fn trace_evaluation_phase(source: EvaluationSource, window: &str, phase: &'static str, advanced: bool) {
    let mut traces = EVALUATION_PHASES.lock().unwrap();
    let Some((_, _, counts)) = traces.iter_mut().find(|(existing, id, _)| *existing == source && id == window) else { return };
    if let Some((_, turns, progressed)) = counts.last_mut().filter(|(stage, _, _)| *stage == phase) {
        *turns += 1;
        *progressed += usize::from(advanced);
    } else if counts.len() < 64 {
        counts.push((phase, 1, usize::from(advanced)));
    }
}

#[cfg(test)]
fn take_evaluation_phases(source: EvaluationSource, window: &str) -> Vec<(&'static str, usize, usize)> {
    let mut traces = EVALUATION_PHASES.lock().unwrap();
    traces.iter().position(|(existing, id, _)| *existing == source && id == window).map(|index| traces.remove(index).2).unwrap_or_default()
}

#[cfg(test)]
fn register_first_receive(source: EvaluationSource, window: &str) {
    let mut entries = FIRST_RECEIVE.lock().unwrap();
    entries.retain(|(existing, id, _)| *existing != source || id != window);
    entries.push((source, window.to_owned(), 0));
    let mut traces = EVALUATION_PHASES.lock().unwrap();
    traces.retain(|(existing, id, _)| *existing != source || id != window);
    traces.push((source, window.to_owned(), Vec::new()));
    let mut frontiers = LAST_FRONTIER.lock().unwrap();
    frontiers.retain(|(existing, id, _)| *existing != source || id != window);
    frontiers.push((source, window.to_owned(), 0));
    let mut reconcile = LAST_RECONCILE.lock().unwrap();
    reconcile.retain(|(existing, id, _)| *existing != source || id != window);
    reconcile.push((source, window.to_owned(), 0));
}

#[cfg(test)]
fn record_last_frontier(source: EvaluationSource, window: &str, bits: u64) {
    if let Some((_, _, value)) = LAST_FRONTIER.lock().unwrap().iter_mut().find(|(existing, id, _)| *existing == source && id == window) { *value = bits; }
}

#[cfg(test)]
fn take_last_frontier(source: EvaluationSource, window: &str) -> u64 {
    let mut entries = LAST_FRONTIER.lock().unwrap();
    entries.iter().position(|(existing, id, _)| *existing == source && id == window).map(|index| entries.remove(index).2).unwrap_or(0)
}

#[cfg(test)]
fn record_last_reconcile(source: EvaluationSource, window: &str, bits: u64) {
    if let Some((_, _, value)) = LAST_RECONCILE.lock().unwrap().iter_mut().find(|(existing, id, _)| *existing == source && id == window) { *value = bits; }
}

#[cfg(test)]
fn record_reconcile_post(source: EvaluationSource, window: &str, post: &semio_framework_value::native_decoding::NativeReceivingEffect<OriginalRetirementFailure>) {
    if let Some((_, _, value)) = LAST_RECONCILE.lock().unwrap().iter_mut().find(|(existing, id, _)| *existing == source && id == window) {
        if *value & (1 << 20) == 0 { *value |= 1 << 20;*value |= u64::from(post.child_failure().is_some()) << 21; }
    }
}

#[cfg(test)]
fn take_last_reconcile(source: EvaluationSource, window: &str) -> u64 {
    let mut entries = LAST_RECONCILE.lock().unwrap();
    entries.iter().position(|(existing, id, _)| *existing == source && id == window).map(|index| entries.remove(index).2).unwrap_or(0)
}

#[cfg(test)]
fn take_first_receive(source: EvaluationSource, window: &str) -> u8 {
    let mut entries = FIRST_RECEIVE.lock().unwrap();
    entries.iter().position(|(existing, id, _)| *existing == source && id == window).map(|index| entries.remove(index).2 & 63).unwrap_or(0)
}

#[cfg(test)]
fn peek_first_receive(source: EvaluationSource, window: &str) -> u8 {
    FIRST_RECEIVE.lock().unwrap().iter().find(|(existing, id, _)| *existing == source && id == window).map_or(0, |(_, _, value)| *value & 63)
}

#[cfg(test)]
fn peek_local_admission(source: EvaluationSource, window: &str) -> bool {
    FIRST_RECEIVE.lock().unwrap().iter().find(|(existing, id, _)| *existing == source && id == window).is_some_and(|(_, _, value)| *value & 64 != 0)
}

#[cfg(test)]
fn record_local_admission(source: EvaluationSource, window: &str, born: bool) {
    if let Some((_, _, value)) = FIRST_RECEIVE.lock().unwrap().iter_mut().find(|(existing, id, _)| *existing == source && id == window) {
        *value = (*value & !64) | if born { 64 } else { 0 };
    }
}

#[cfg(test)]
fn record_first_receive(source: EvaluationSource, window: &str, bits: u8) {
    if let Some((_, _, value)) = FIRST_RECEIVE.lock().unwrap().iter_mut().find(|(existing, id, _)| *existing == source && id == window) {
        if *value & 63 == 0 { *value |= bits; }
    }
}

#[cfg(test)]
fn record_declined_start(source: EvaluationSource, window: &str) {
    if let Some((_, _, value)) = FIRST_RECEIVE.lock().unwrap().iter_mut().find(|(existing, id, _)| *existing == source && id == window) { *value |= 128; }
}

#[cfg(test)]
fn peek_declined_start(source: EvaluationSource, window: &str) -> bool {
    FIRST_RECEIVE.lock().unwrap().iter().find(|(existing, id, _)| *existing == source && id == window).is_some_and(|(_, _, value)| *value & 128 != 0)
}

#[cfg(test)]
fn peek_last_frontier(source: EvaluationSource, window: &str) -> u64 {
    LAST_FRONTIER.lock().unwrap().iter().find(|(existing, id, _)| *existing == source && id == window).map_or(0, |(_, _, value)| *value)
}

use super::{Din4108Command, Din4108Family, Din4108PlayApp, Din4108Snapshot};
use semio_framework_action_bus::{OriginalToolJobIdentity, OriginalToolSourceBinding};
use semio_framework_job::{close_original_source_effect_step, original_receiving_scope_headroom, InteractiveJobCloseStep, OriginalObservedReceivingOutcomeExt, OriginalTurnFailure, OriginalTurnPrimary, StepContext};
use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_plugin::app::ArtifactOwnedToolJobContext;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, producer::admit_retained_tool_producer_measured_scoped};
use semio_plugin::{ArtifactOwnedToolJobRequest, EditorApp, Emit, ErasedToolJob};
use semio_s_artifact_norm_din4108_inferences::units::{
    zones_none::{DecoderRecovery, PaidZoneResult, ZoneLocalHandoff, ZoneLocalOutcome},
    zones_none_receiver::{OuterFrameRecovery, ReceiverStatus, ZoneReceiver},
    zones_none_admission::ZoneRecoveryPostOwner,
};
use semio_s_plugin_norm_app_surface::{NormEvaluationRead, NormEvaluationSelection, NormHandoffStep, NormSelectionStep, NORM_RETAINED_RAW_BYTES};
use semio_s_plugin_norm_compliance::{CheckResult, incremental_evaluation::EvaluationSource};
use std::mem::size_of;

#[path = "⚠️observed-failure.rs"]
mod observed_failure;
use observed_failure::ObservedFailure;
#[path = "🛑️cancellation.rs"]
mod cancellation;
use cancellation::retire_native_frame;

const TOOL: &str = "evaluateUnits";
const UNIT: &str = "part:zones-none";
type App = EditorApp<Din4108PlayApp>;
type WorkStep = ArtifactCommandWorkStep<App>;
type ObservedSource = semio_framework_job::OriginalNativeReceivingOutcome<semio_framework_job::OriginalObservedReceivingPoll>;

pub(super) fn build(request: &mut Option<ArtifactOwnedToolJobRequest<App>>, output: &mut Option<ErasedToolJob>, cx: &mut StepContext<'_>) -> Result<Option<bool>, OriginalTurnFailure> {
    let original = request.as_ref().ok_or_else(invalid)?;
    let Din4108Command::EvaluateUnits(arguments) = &*original.command else { return Ok(None); };
    if !selected_request(window(Some(&original.context)).is_ok(), arguments.units.as_deref()) {
        return Ok(None);
    }
    let mut demand = ZoneReceiver::constructor_demand();
    let post_bytes = ZoneRecoveryPostOwner::constructor_demand().copy_bytes.checked_mul(9).ok_or_else(invalid)?;
    demand.copy_bytes = demand.copy_bytes.checked_add(post_bytes).and_then(|bytes| bytes.checked_add(size_of::<ControlledRetirement<ObservedSource>>())).and_then(|bytes| bytes.checked_add(size_of::<semio_framework_job::OriginalDomainReservation<ObservedFailure>>())).and_then(|bytes| bytes.checked_add(size_of::<Option<ZoneLocalHandoff>>())).and_then(|bytes| bytes.checked_add(size_of::<ControlledRetirement<ZoneLocalOutcome>>())).ok_or_else(invalid)?;
    admit_retained_tool_producer_measured_scoped(
        request, output, cx, Din4108Command::command_id, NORM_RETAINED_RAW_BYTES, 1, false,
        demand,
        |input, scope| {
            scope.admit_owner(demand)?;
            let source = EvaluationSource {
                app_instance_id: input.app_instance_id,
                generation: input.operation.generation.0,
                canonical_revision: input.canonical_base_revision,
            };
            Ok((DinEvaluation::new(scope.identity(), source), RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        },
    ).map(Some)
}

fn selected_request(has_window: bool, units: Option<&[String]>) -> bool {
    has_window && matches!(units, Some([id]) if id == UNIT)
}

fn invalid() -> ValueError { ValueError::invariant("DIN evaluation work lost its original selection or Store source") }

fn window(context: Option<&ArtifactOwnedToolJobContext<App>>) -> Result<&str, ValueError> {
    context.and_then(|context| context.view_state.as_ref())
        .and_then(|view| view.window_id.as_deref()).filter(|id| !id.is_empty()).ok_or_else(invalid)
}

fn progress(stage: &'static str, preview: &'static str, advanced: bool) -> WorkStep {
    let preview = preview.as_bytes();
    if advanced { WorkStep::Progress { stage, preview } } else { WorkStep::Pending { stage, preview } }
}

struct DinEvaluation {
    binding: OriginalToolSourceBinding,
    source: EvaluationSource,
    selection: NormEvaluationSelection,
    read: NormEvaluationRead<Din4108Snapshot>,
    receiver: ZoneReceiver,
    local_arm: ZoneRecoveryPostOwner,
    local_arm_cancel: ZoneRecoveryPostOwner,
    observed: ControlledRetirement<ObservedSource>,
    failure: semio_framework_job::OriginalDomainReservation<ObservedFailure>,
    local_handoff: Option<ZoneLocalHandoff>,
    local_result: ControlledRetirement<ZoneLocalOutcome>,
    local_admission: ZoneRecoveryPostOwner,
    local_transfer: ZoneRecoveryPostOwner,
    local_take: ZoneRecoveryPostOwner,
    local_reconcile: ZoneRecoveryPostOwner,
    local_consumer: ZoneRecoveryPostOwner,
    local_clear: ZoneRecoveryPostOwner,
    local_reset: ZoneRecoveryPostOwner,
    paid: ControlledRetirement<PaidZoneResult>,
    replaced: ControlledRetirement<Vec<CheckResult>>,
}

impl DinEvaluation {
    #[cfg(test)]
    fn frontier_bits(&self) -> u64 {
        let observed = self.observed.original();
        let flags = [observed.is_some(), self.observed_child_ready(), self.observed_reconciled(), self.released_observation(), self.retiring_unentered_observation(), self.receiver.needs_live_local_admission(), self.receiver.needs_local_request(), self.local_handoff.is_some(), self.local_handoff.as_ref().is_some_and(|owner| owner.terminal_is_empty()), self.local_result.original().is_some(), self.local_result_success(), self.local_result.terminal_is_empty(), observed.is_some_and(|scope| scope.is_refused()), observed.and_then(|scope| scope.call.as_ref().ok()).is_some_and(|value| value.source_settled())];
        let mut bits = 0u64;for (index, value) in flags.into_iter().enumerate() { bits |= u64::from(value) << index; }
        for (index, owner) in [&self.local_arm, &self.local_admission, &self.local_transfer, &self.local_take, &self.local_reconcile, &self.local_consumer, &self.local_clear, &self.local_reset].into_iter().enumerate() {
            let shift = 14 + index * 3;bits |= u64::from(owner.is_born()) << shift;bits |= u64::from(owner.post().is_some()) << (shift + 1);bits |= u64::from(owner.terminal_is_empty()) << (shift + 2);
        }
        if let Some(post) = self.local_reconcile.post() {
            let work = post.child_work();bits |= u64::from(post.has_accepted_receipt()) << 38;bits |= u64::from(post.has_refused_receipt()) << 39;bits |= u64::from(work == Some(0)) << 40;bits |= u64::from(work.is_some_and(|work| work > 0)) << 41;
        }
        bits
    }

    fn new(identity: OriginalToolJobIdentity, source: EvaluationSource) -> Self {
        Self {
            binding: identity.source_binding(),
            source,
            selection: NormEvaluationSelection::new(identity),
            read: Default::default(),
            receiver: ZoneReceiver::vacant(),
            local_arm: ZoneRecoveryPostOwner::vacant(),
            local_arm_cancel: ZoneRecoveryPostOwner::vacant(),
            observed: ControlledRetirement::empty(),
            failure: Default::default(),
            local_handoff: None,
            local_result: ControlledRetirement::empty(),
            local_admission: ZoneRecoveryPostOwner::vacant(),
            local_transfer: ZoneRecoveryPostOwner::vacant(),
            local_take: ZoneRecoveryPostOwner::vacant(),
            local_reconcile: ZoneRecoveryPostOwner::vacant(),
            local_consumer: ZoneRecoveryPostOwner::vacant(),
            local_clear: ZoneRecoveryPostOwner::vacant(),
            local_reset: ZoneRecoveryPostOwner::vacant(),
            paid: ControlledRetirement::empty(),
            replaced: ControlledRetirement::empty(),
        }
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if self.binding.matches(cx) { Ok(()) } else { Err(invalid()) }
    }

    fn observed_failure_pending(&self) -> bool {
        self.failure.pending() || self.observed.original().is_some_and(observed_failure::failed)
    }

    fn observed_failure_demand(&self) -> RetirementDemand {
        if !self.failure.ready() { return semio_framework_job::original_domain_failure_demand::<ObservedFailure>(); }
        if self.observed.original().is_some() { return RetirementDemand { copy_bytes: size_of::<ObservedFailure>() + size_of::<Option<ObservedFailure>>(), depth: 1, ..Default::default() }; }
        RetirementDemand { depth: 1, ..Default::default() }
    }

    fn drive_observed_failure(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.failure.ready() { self.failure.prepare(cx)?;return Ok(()); }
        if let Some(slot) = self.observed.original_slot_mut().filter(|slot| slot.is_some()) {
            self.failure.capture_original(cx, || ObservedFailure { original: slot.take().expect("observed failure remains resident") })?;
            return Ok(());
        }
        if let Some(failure) = semio_framework_job::admit_original_domain_failure(&mut self.failure, cx)? { return Err(failure); }
        Ok(())
    }

    fn retiring_unentered_observation(&self) -> bool {
        if self.observed.terminal_is_empty() || self.local_arm.post().is_none() || !self.local_admission.terminal_is_empty() {
            return false;
        }
        self.observed.original().is_none_or(|scope| {
            scope.observed_receiving_receipt().is_some_and(|receipt| receipt.poll().retryable_without_semantic_custody())
        })
    }

    fn retire_observation(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.observed.next_demand(body)?;
        close_original_source_effect_step(cx, demand, |effect| self.observed.step(body, effect))
    }

    fn observed_child_ready(&self) -> bool {
        self.observed.original().and_then(|scope| scope.observed_receiving_receipt()).is_some_and(|receipt| {
            let poll = receipt.poll();
            let (_, _, _, child_failure, observation_failure) = poll.observation();
            poll.witness().is_some() && child_failure.is_none() && observation_failure.is_none()
        })
    }

    fn observed_reconciled(&self) -> bool {
        self.local_reconcile.post().is_some() && self.observed.original().is_some_and(|scope| !scope.is_refused()
            && scope.call.as_ref().is_ok_and(|value| !value.source_settled()))
    }

    fn released_observation(&self) -> bool {
        !self.observed.terminal_is_empty() && self.local_handoff.is_none() && self.local_result.terminal_is_empty()
            && self.local_arm.terminal_is_empty() && self.local_arm_cancel.terminal_is_empty() && self.local_admission.terminal_is_empty()
            && self.local_transfer.terminal_is_empty() && self.local_take.terminal_is_empty() && self.local_reconcile.terminal_is_empty()
            && self.local_consumer.terminal_is_empty() && self.local_clear.terminal_is_empty() && self.local_reset.terminal_is_empty()
            && self.observed.original().map_or(true, |scope| !scope.is_refused()
                && scope.call.as_ref().is_ok_and(|value| !value.source_settled()))
    }

    fn publication_custody_ready(&self) -> bool {
        self.observed.terminal_is_empty() && self.failure.terminal_is_empty() && self.local_handoff.is_none() && self.local_result.terminal_is_empty()
            && self.local_arm.terminal_is_empty() && self.local_arm_cancel.terminal_is_empty() && self.local_admission.terminal_is_empty()
            && self.local_transfer.terminal_is_empty() && self.local_take.terminal_is_empty() && self.local_reconcile.terminal_is_empty()
            && self.local_consumer.terminal_is_empty() && self.local_clear.terminal_is_empty() && self.local_reset.terminal_is_empty()
    }

    fn publication_ready(&self) -> bool {
        self.receiver.terminal_is_empty() && self.publication_custody_ready()
    }

    fn local_result_success(&self) -> bool {
        self.local_result.original().is_some_and(|outcome| outcome.result.is_ok())
    }

    fn owned_handoff_demand(&self, body: usize, retiring: bool) -> Result<RetirementDemand, ValueError> {
        if self.local_reset.post().is_some() {
            if self.local_consumer.post().is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
            if !self.local_consumer.terminal_is_empty() { return self.local_consumer.close_demand(body); }
            if self.local_handoff.is_some() { return if self.local_clear.is_born() { self.local_clear.owned_clear_demand() } else { Ok(ZoneRecoveryPostOwner::birth_demand()) }; }
            if self.local_clear.post().is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
            if self.local_clear.has_pending_frame() && !self.local_clear.frame_ready_to_close() { return self.local_clear.owned_clear_demand(); }
            if !self.local_clear.terminal_is_empty() { return self.local_clear.close_demand(body); }
            if !self.local_result.terminal_is_empty() {
                if !self.observed_reconciled() || (!retiring && self.local_result.original().is_some() && !self.local_result_success()) { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
                return self.local_result.next_demand(body);
            }
            if self.local_arm.post().is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
            if !self.local_arm.terminal_is_empty() { return self.local_arm.close_demand(body); }
            if self.local_take.post().is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
            if !self.local_take.terminal_is_empty() { return self.local_take.close_demand(body); }
            if self.local_reconcile.post().is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
            if !self.local_reconcile.terminal_is_empty() { return self.local_reconcile.close_demand(body); }
            return Ok(RetirementDemand { depth: 1, ..Default::default() });
        }
        if self.local_reset.reset_ready_to_close() { return self.local_reset.close_demand(body); }
        if self.local_take.post().is_some() {
            if self.local_transfer.post().is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
            if !self.local_transfer.terminal_is_empty() { return self.local_transfer.close_demand(body); }
            if self.local_reconcile.post().is_some() {
                if !self.observed_reconciled() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
                if self.local_consumer.post().is_some() {
                    if self.local_reset.post().is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
                    return if self.local_reset.is_born() { self.local_reset.owned_reset_armed_demand() } else { Ok(ZoneRecoveryPostOwner::birth_demand()) };
                }
                return if self.local_consumer.is_born() { self.local_consumer.owned_consumer_demand() } else { Ok(ZoneRecoveryPostOwner::birth_demand()) };
            }
            return Ok(if self.local_reconcile.is_born() { semio_framework_job::OriginalObservedReceivingPoll::reconcile_equal_demand() } else { ZoneRecoveryPostOwner::birth_demand() });
        }
        if self.local_transfer.post().is_some() {
            if self.local_admission.post().is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
            if !self.local_admission.terminal_is_empty() { return self.local_admission.close_demand(body); }
            return if self.local_take.is_born() { self.local_take.owned_take_demand() } else { Ok(ZoneRecoveryPostOwner::birth_demand()) };
        }
        if self.local_admission.post().is_some() {
            return if self.local_transfer.is_born() { self.local_transfer.transfer_demand(&self.receiver) } else { Ok(ZoneRecoveryPostOwner::birth_demand()) };
        }
        if self.local_admission.is_born() { return self.local_admission.admission_demand(&self.receiver); }
        Ok(ZoneRecoveryPostOwner::birth_demand())
    }

    fn holds_refused_post(&self) -> bool {
        [&self.local_arm, &self.local_arm_cancel, &self.local_admission, &self.local_transfer, &self.local_take, &self.local_reconcile, &self.local_consumer, &self.local_clear, &self.local_reset].into_iter().any(|owner| owner.is_refused())
    }

    fn demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.holds_refused_post() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
        if self.observed_failure_pending() { return Ok(self.observed_failure_demand()); }
        if self.retiring_unentered_observation() { return self.observed.next_demand(body); }
        if self.owns_observed_close() { return self.observed_close_demand(body); }
        if self.local_arm_cancel.post().is_some() {
            if self.local_arm.post().is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
            if !self.local_arm.terminal_is_empty() { return self.local_arm.close_demand(body); }
            return Ok(RetirementDemand { depth: 1, ..Default::default() });
        }
        if self.local_arm_cancel.reset_ready_to_close() { return self.local_arm_cancel.close_demand(body); }
        if self.local_arm.post().is_none() && self.local_arm.has_pending_frame() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
        if self.local_arm.post().is_some() && self.receiver.needs_cancel_fresh_request() {
            if !self.local_arm_cancel.is_born() { return Ok(ZoneRecoveryPostOwner::birth_demand()); }
            return self.local_arm_cancel.cancel_fresh_demand();
        }
        if self.local_arm.post().is_some() && self.receiver.needs_local_recovery_admission() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
        if self.local_reset.post().is_some() {
            if self.local_take.post().is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
            if !self.local_take.terminal_is_empty() { return self.local_take.close_demand(body); }
            return Ok(RetirementDemand { depth: 1, ..Default::default() });
        }
        if self.local_reset.reset_ready_to_close() { return self.local_reset.close_demand(body); }
        if self.local_take.post().is_some() {
            if self.local_transfer.post().is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
            if !self.local_transfer.terminal_is_empty() { return self.local_transfer.close_demand(body); }
            if self.receiver.needs_local_outcome_retirement() { return self.receiver.local_outcome_close_demand(body); }
            if self.receiver.needs_local_outcome_reset() || self.local_reset.is_born() {
                if !self.local_reset.is_born() { return Ok(ZoneRecoveryPostOwner::birth_demand()); }
                return self.local_reset.reset_demand();
            }
            return Ok(RetirementDemand { depth: 1, ..Default::default() });
        }
        if self.local_transfer.post().is_some() {
            if self.local_admission.post().is_some() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
            if !self.local_admission.terminal_is_empty() { return self.local_admission.close_demand(body); }
            if !self.local_take.is_born() { return Ok(ZoneRecoveryPostOwner::birth_demand()); }
            return self.local_take.take_demand();
        }
        if self.local_admission.post().is_some() {
            if !self.local_transfer.is_born() { return Ok(ZoneRecoveryPostOwner::birth_demand()); }
            return self.local_transfer.transfer_demand(&self.receiver);
        }
        if self.receiver.terminal_is_empty() && !self.local_arm.terminal_is_empty() { return if self.local_arm.post().is_some() || self.local_arm.has_pending_frame() { Ok(RetirementDemand { depth: 1, ..Default::default() }) } else { self.local_arm.close_demand(body) }; }
        if self.receiver.terminal_is_empty() && !self.local_arm_cancel.terminal_is_empty() { return if self.local_arm_cancel.post().is_some() || self.local_arm_cancel.has_pending_frame() { Ok(RetirementDemand { depth: 1, ..Default::default() }) } else { self.local_arm_cancel.close_demand(body) }; }
        if self.receiver.terminal_is_empty() && !self.observed.terminal_is_empty() { return self.observed.next_demand(body); }
        if self.receiver.terminal_is_empty() && !self.local_admission.terminal_is_empty() { return self.local_admission.close_demand(body); }
        if self.receiver.terminal_is_empty() && !self.local_transfer.terminal_is_empty() { return self.local_transfer.close_demand(body); }
        if self.receiver.terminal_is_empty() && !self.local_take.terminal_is_empty() { return self.local_take.close_demand(body); }
        if self.receiver.terminal_is_empty() && !self.local_reset.terminal_is_empty() { return self.local_reset.close_demand(body); }
        if self.local_admission.is_born() { return self.local_admission.admission_demand(&self.receiver); }
        if self.receiver.needs_local_recovery_admission() { return Ok(ZoneRecoveryPostOwner::birth_demand()); }
        if self.receiver.needs_finish() { return Ok(ZoneReceiver::action_metadata_demand()); }
        if self.receiver.needs_begin_decoder_recovery() { return Ok(ZoneReceiver::decoder_begin_demand()); }
        match self.receiver.decoder_recovery() {
            DecoderRecovery::Local((_, _, grant)) | DecoderRecovery::ReceiverOwn((_, _, grant)) => {
                return Ok(RetirementDemand {
                    copy_bytes: grant.maximum_copy_bytes,
                    capacity_bytes: grant.maximum_capacity_bytes,
                    release_bytes: grant.maximum_release_bytes,
                    depth: grant.maximum_depth,
                });
            }
            DecoderRecovery::Release => return Ok(ZoneReceiver::decoder_recovery_release_demand()),
            DecoderRecovery::Nested => return Ok(RetirementDemand { depth: 1, ..Default::default() }),
            DecoderRecovery::None => {}
        }
        if self.receiver.requires_recovery() { return self.receiver.demands(body, 1); }
        if !self.receiver.terminal_is_empty() { return self.receiver.close_demands(body); }
        if !self.paid.terminal_is_empty() { return self.paid.next_demand(body); }
        if !self.replaced.terminal_is_empty() { return self.replaced.next_demand(body); }
        if !self.failure.terminal_is_empty() { return self.failure.retirement_demands(body); }
        if !self.read.terminal_is_empty() { return self.read.close_demand(body); }
        self.selection.close_demand(body)
    }
}

impl ArtifactCommandWork<App> for DinEvaluation {
    fn tool_id(&self) -> &'static str { TOOL }

    fn receive_original_command(&mut self, command: &mut Din4108Command, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.selection.receive::<Din4108PlayApp>(command, cx)
    }

    fn extent(&self, command: &Din4108Command, _: &Din4108Snapshot, _: &protocol::InteractionState, context: Option<&ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
        (matches!(command, Din4108Command::EvaluateUnits(_)) && window(context).is_ok()).then_some(1)
    }

    fn work_demands(&self, _: &ArtifactCommandInputs<'_, App>, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.read.recovery_source().is_err() { return self.read.work_demand(); }
        if self.observed_failure_pending() { return Ok(self.observed_failure_demand()); }
        if self.retiring_unentered_observation() { return self.observed.next_demand(body); }
        if self.paid.original().is_some() && !self.failure.terminal_is_empty() { return self.failure.retirement_demands(body); }
        if !self.selection.has_pending_unit() { return Ok(NormEvaluationSelection::metadata_demand()); }
        if self.paid.original().is_some() {
            if !self.publication_custody_ready() { return Err(invalid()); }
            if !self.receiver.terminal_is_empty() { return if self.receiver.is_closing() { self.demands(body) } else { Ok(ZoneReceiver::paid_close_demand()) }; }
            return NormEvaluationSelection::handoff_demand::<PaidZoneResult>();
        }
        if self.local_reset.post().is_some() || self.local_reset.reset_ready_to_close() { return self.owned_handoff_demand(body, false); }
        if self.released_observation() { return self.observed.next_demand(body); }
        if self.observed.original().is_some() {
            if (self.observed_child_ready() && (self.receiver.needs_live_local_admission() || self.local_admission.is_born() || self.local_transfer.is_born() || self.local_take.is_born())) || self.local_reconcile.is_born() || self.local_reset.is_born() { return self.owned_handoff_demand(body, false); }
            return Ok(RetirementDemand { depth: 1, ..Default::default() });
        }
        if self.local_arm.post().is_some() {
            if !self.failure.ready() { return Ok(semio_framework_job::original_domain_failure_demand::<ObservedFailure>()); }
            let (_, _, grant) = self.receiver.decoder_recovery_request().ok_or_else(invalid)?;
            return Ok(RetirementDemand { copy_bytes: grant.maximum_copy_bytes, capacity_bytes: grant.maximum_capacity_bytes, release_bytes: grant.maximum_release_bytes, depth: grant.maximum_depth });
        }
        if self.receiver.needs_local_request() || self.local_arm.is_born() {
            if !self.local_arm.is_born() { return Ok(ZoneRecoveryPostOwner::birth_demand()); }
            return self.local_arm.arm_demand();
        }
        if self.receiver.needs_arm() || self.receiver.needs_finish() { return Ok(ZoneReceiver::action_metadata_demand()); }
        if self.receiver.needs_arm_advance() && !self.failure.ready() { return Ok(semio_framework_job::original_domain_failure_demand::<ObservedFailure>()); }
        if self.receiver.needs_arm_advance() || self.receiver.needs_release_advance() { return Ok(ZoneReceiver::advance_request_demand()); }
        if self.receiver.status() == ReceiverStatus::Ready { return Ok(ZoneReceiver::take_demand()); }
        self.receiver.demands(body, 1)
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<WorkStep, OriginalTurnFailure> {
        self.validate(cx)?;
        let window = window(input.context)?;
        let EvaluationSource { app_instance_id, generation, canonical_revision } = self.source;
        if input.operation.app_instance_id != app_instance_id || input.operation.generation != generation
            || input.operation.canonical_base_revision != canonical_revision {
            return Err(invalid().into());
        }
        #[cfg(test)]
        record_local_admission(self.source, window, false);
        #[cfg(test)]
        record_last_frontier(self.source, window, self.frontier_bits());
        #[cfg(test)]
        if let Some(post) = self.local_reconcile.post() { record_reconcile_post(self.source, window, post); }
        #[cfg(test)]
        let progress = {
            let source = self.source;
            move |stage, preview, advanced| {
                if stage != "evaluation-rule" { trace_evaluation_phase(source, window, stage, advanced); }
                progress(stage, preview, advanced)
            }
        };
        let before = cx.retained_progress();
        if self.read.recovery_source().is_err() {
            self.read.advance(&input.snapshot_read, input.snapshot, cx)?;
            return Ok(progress("evaluation-source", r#"{"en":"Reading committed document","de":"Gespeichertes Dokument wird gelesen"}"#, cx.retained_progress() != before));
        }
        if self.observed_failure_pending() {
            self.drive_observed_failure(cx)?;
            return Ok(progress("evaluation-failure", r#"{"en":"Retaining rule failure","de":"Regelfehler wird gesichert"}"#, cx.retained_progress() != before));
        }
        if self.retiring_unentered_observation() {
            #[cfg(test)]
            if self.observed.original().is_some() { record_declined_start(self.source, window); }
            self.retire_observation(cx)?;
            return Ok(WorkStep::Replay { stage: "evaluation-local", preview: r#"{"en":"Waiting for rule resources","de":"Warten auf Regelressourcen"}"#.as_bytes() });
        }
        if self.paid.original().is_some() && !self.failure.terminal_is_empty() {
            let body = cx.retained_grant().maximum_copy_bytes;let demand = self.failure.retirement_demands(body)?;
            close_original_source_effect_step(cx, demand, |effect| self.failure.close_step(body, effect))?;
            return Ok(progress("evaluation-release", r#"{"en":"Releasing failure reservation","de":"Fehlerreservierung wird freigegeben"}"#, cx.retained_progress() != before));
        }
        if self.paid.original().is_some() && !self.receiver.terminal_is_empty() {
            if !self.publication_custody_ready() { return Err(invalid().into()); }
            if !self.receiver.is_closing() {
                advance_effect(cx, ZoneReceiver::paid_close_demand(), |effect| self.receiver.begin_paid_close(effect))?;
            } else {
                let body = cx.retained_grant().maximum_copy_bytes;
                let demand = self.demands(body)?;
                self.close_receiver(cx, demand, body)?;
            }
            return Ok(progress("evaluation-release", r#"{"en":"Releasing rule resources","de":"Regelressourcen werden freigegeben"}"#, cx.retained_progress() != before));
        }
        let source = self.read.source(generation, canonical_revision)?;
        let current = || source.original_authority().is_some_and(|read| read.commit_authority_matches(generation, canonical_revision));
        match self.selection.advance::<Din4108Family>(window, self.source, UNIT, &current, cx)? {
            NormSelectionStep::Pending => return Ok(progress("evaluation-selection", r#"{"en":"Checking selected rule","de":"Ausgewählte Regel wird geprüft"}"#, cx.retained_progress() != before)),
            NormSelectionStep::Ready => {}
            _ => return Err(invalid().into()),
        }
        if self.paid.original().is_some() {
            if !self.publication_ready() { return Err(invalid().into()); }
            let result = self.selection.handoff::<Din4108Family, _>(
                window, self.paid.original_slot_mut().ok_or_else(invalid)?,
                self.replaced.original_slot_mut().ok_or_else(invalid)?, &current,
                |producer| Ok(producer.into_rows()), cx,
            )?;
            return match result {
                NormHandoffStep::Accepted => Ok(WorkStep::Complete(Emit::default())),
                NormHandoffStep::Busy => Ok(progress("evaluation-report", r#"{"en":"Updating compliance report","de":"Prüfbericht wird aktualisiert"}"#, false)),
                NormHandoffStep::Refused | NormHandoffStep::Cancelled => Err(invalid().into()),
            };
        }
        #[cfg(test)]
        if let Some(Err(error)) = self.local_result.original().map(|value| &value.result) {
            static REPORTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if !REPORTED.swap(true, std::sync::atomic::Ordering::Relaxed) { eprintln!("DIN local result failure: {error:?}"); }
        }
        if self.local_reset.post().is_some() || self.local_reset.reset_ready_to_close() {
            self.drive_owned_release(cx, false)?;
            return Ok(progress("evaluation-release", r#"{"en":"Releasing rule observation","de":"Regelbeobachtung wird freigegeben"}"#, cx.retained_progress() != before));
        }
        if self.released_observation() {
            self.retire_observation(cx)?;
            return Ok(progress("evaluation-release", r#"{"en":"Releasing completed rule step","de":"Abgeschlossener Regelschritt wird freigegeben"}"#, cx.retained_progress() != before));
        }
        if self.observed.original().is_some() {
            #[cfg(test)]
            if let Some(value) = self.observed.original().and_then(|scope| scope.call.as_ref().ok()) {
                let poll = value.poll();
                let bits = 32 | u8::from(value.source_settled()) | (u8::from(poll.observation().0) << 1) | (u8::from(poll.witness().is_some()) << 2) | (u8::from(poll.completed_in_invocation()) << 3) | (u8::from(self.receiver.needs_live_local_admission()) << 4);
                record_first_receive(self.source, window, bits);
            }
            if (self.observed_child_ready() && (self.receiver.needs_live_local_admission() || self.local_admission.is_born() || self.local_transfer.is_born() || self.local_take.is_born())) || self.local_reconcile.is_born() || self.local_reset.is_born() {
                self.drive_live_handoff(generation, canonical_revision, window, cx)?;
            }
            #[cfg(test)]
            record_local_admission(self.source, window, self.local_admission.is_born());
            return Ok(progress("evaluation-local", r#"{"en":"Settling rule result","de":"Regelergebnis wird abgeschlossen"}"#, cx.retained_progress() != before));
        }
        if self.local_arm.post().is_some() {
            if self.receiver.needs_local_request() { return Err(invalid().into()); }
            if !self.failure.ready() { self.failure.prepare(cx)?; }
            else {
                let (_, units, grant) = self.receiver.decoder_recovery_request().ok_or_else(invalid)?;
                let output = self.observed.original_slot_mut().ok_or_else(invalid)?;
                let arm = &self.local_arm;let receiver = &mut self.receiver;
                self.failure.with_body(cx, |cx, _| cx.with_native_receiving_exact_observed(output, (grant, units), |native, actual, permit| {
                    if actual != grant { return Err(invalid()); }
                    arm.advance_armed_observed(receiver, source, generation, canonical_revision, permit, native)
                }))?;
            }
            return Ok(progress("evaluation-local", r#"{"en":"Evaluating thermal zones","de":"Thermische Zonen werden geprüft"}"#, cx.retained_progress() != before));
        }
        if self.receiver.needs_local_request() || self.local_arm.is_born() {
            self.drive_local_arm(generation, canonical_revision, cx)?;
            return Ok(progress("evaluation-arm", r#"{"en":"Preparing rule evaluation","de":"Regelprüfung wird vorbereitet"}"#, cx.retained_progress() != before));
        }
        if self.receiver.needs_arm_advance() && !self.failure.ready() {
            self.failure.prepare(cx)?;
            return Ok(progress("evaluation-failure", r#"{"en":"Preparing rule custody","de":"Regelsicherung wird vorbereitet"}"#, cx.retained_progress() != before));
        }
        #[cfg(test)]
        let receiver_phase = if self.receiver.needs_arm_advance() { "decoder-quote" }
            else if self.receiver.needs_release_advance() { "decoder-release" }
            else if self.receiver.needs_finish_advance() { "decoder-finish" }
            else if self.receiver.needs_arm() { "receiver-arm" }
            else if self.receiver.needs_finish() { "receiver-finish" }
            else if self.receiver.status() == ReceiverStatus::Ready { "receiver-take" }
            else { "decoder-step" };
        drive_rule(&mut self.receiver, &mut self.paid, source, self.source, cx)?;
        #[cfg(test)]
        trace_evaluation_phase(self.source, window, receiver_phase, cx.retained_progress() != before);
        Ok(progress("evaluation-rule", r#"{"en":"Evaluating thermal zones","de":"Thermische Zonen werden geprüft"}"#, cx.retained_progress() != before))
    }

    fn declined_start(&self) -> bool { self.retiring_unentered_observation() }

    fn begin_close(&mut self) { self.receiver.begin_close(); }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.validate(cx)?;
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.demands(body)?;
        if self.holds_refused_post() { return self.release_refused_post(cx, demand); }
        if self.observed_failure_pending() {
            self.drive_observed_failure(cx)?;
            return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() });
        }
        if self.retiring_unentered_observation() { return self.retire_observation(cx); }
        if !self.receiver.terminal_is_empty() { return self.close_receiver(cx, demand, body); }
        if !self.local_arm.terminal_is_empty() {
            if self.local_arm.post().is_some() || self.local_arm.has_pending_frame() { return Ok(InteractiveJobCloseStep::Blocked); }
            return close_post_owner(&mut self.local_arm, cx, body);
        }
        if !self.local_arm_cancel.terminal_is_empty() {
            if self.local_arm_cancel.post().is_some() || self.local_arm_cancel.has_pending_frame() { return Ok(InteractiveJobCloseStep::Blocked); }
            return close_post_owner(&mut self.local_arm_cancel, cx, body);
        }
        if self.local_handoff.is_some() || !self.local_reconcile.terminal_is_empty() || !self.local_consumer.terminal_is_empty() || !self.local_clear.terminal_is_empty() || !self.local_result.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Blocked); }
        if !self.observed.terminal_is_empty() { return self.retire_observation(cx); }
        if !self.local_admission.terminal_is_empty() { return close_post_owner(&mut self.local_admission, cx, body); }
        if !self.local_transfer.terminal_is_empty() {
            if self.local_transfer.post().is_some() { return Ok(InteractiveJobCloseStep::Blocked); }
            return close_post_owner(&mut self.local_transfer, cx, body);
        }
        if !self.local_take.terminal_is_empty() {
            if self.local_take.post().is_some() { return Ok(InteractiveJobCloseStep::Blocked); }
            return close_post_owner(&mut self.local_take, cx, body);
        }
        if !self.local_reset.terminal_is_empty() {
            if self.local_reset.post().is_some() { return Ok(InteractiveJobCloseStep::Blocked); }
            return close_post_owner(&mut self.local_reset, cx, body);
        }
        if !self.paid.terminal_is_empty() {
            return close_original_source_effect_step(cx, demand, |effect| self.paid.step(body, effect));
        }
        if !self.replaced.terminal_is_empty() {
            return close_original_source_effect_step(cx, demand, |effect| self.replaced.step(body, effect));
        }
        if !self.failure.terminal_is_empty() { return close_original_source_effect_step(cx, demand, |effect| self.failure.close_step(body, effect)); }
        if !self.read.terminal_is_empty() { return self.read.close_step(cx); }
        let complete = self.selection.close_step(cx)?;
        Ok(if complete && self.terminal_is_empty() {
            InteractiveJobCloseStep::Complete { progress: Default::default() }
        } else {
            InteractiveJobCloseStep::Pending { progress: Default::default() }
        })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.demands(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.demands(body)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.demands(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.demands(0)?.depth) }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
    fn terminal_is_empty(&self) -> bool {
        self.selection.terminal_is_empty() && self.read.terminal_is_empty() && self.receiver.terminal_is_empty()

            && self.observed.terminal_is_empty() && self.failure.terminal_is_empty()
            && self.local_arm.terminal_is_empty() && self.local_arm_cancel.terminal_is_empty() && self.local_handoff.is_none() && self.local_result.terminal_is_empty() && self.local_admission.terminal_is_empty() && self.local_transfer.terminal_is_empty() && self.local_take.terminal_is_empty() && self.local_reconcile.terminal_is_empty() && self.local_consumer.terminal_is_empty() && self.local_clear.terminal_is_empty() && self.local_reset.terminal_is_empty() && self.paid.terminal_is_empty() && self.replaced.terminal_is_empty()
    }
}

/// ⛽️ The work one armed request may quote from the free Source stock, refused once neither the free nor the returnable stock can open another receiving scope.
fn armed_units(quoted: u64, free: u64, source: u64) -> Result<u64, ValueError> {
    let scope = original_receiving_scope_headroom().2;
    if free <= scope && source <= scope {
        return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "DIN evaluation has no Source work left to arm a request"));
    }
    Ok(quoted.min(free.saturating_sub(1)))
}

fn drive_rule(receiver: &mut ZoneReceiver, paid: &mut ControlledRetirement<PaidZoneResult>, source: &semio_s_artifact_norm_din4108_inferences::units::zones_none::SnapshotSource, stamp: EvaluationSource, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    let body = cx.retained_grant().maximum_copy_bytes;
    let work = cx.fuel_remaining();
    let generation = stamp.generation;
    let revision = stamp.canonical_revision;
    if receiver.needs_arm_advance() {
        let floor = receiver.demands(body, work)?;
        let mut slice = cx.original_turn_ceiling().0;
        slice.maximum_items = slice.maximum_items.min(cx.original_total_retained_grant().maximum_items.saturating_sub(1));
        let (mut grant, units) = cx.sliced_receiving_quote(floor, slice);
        grant.maximum_items = grant.maximum_items.min(slice.maximum_items);
        let units = armed_units(units, cx.original_total_fuel_remaining(), cx.original_source_fuel_remaining())?;
        if grant.maximum_items == 0 || units == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, floor) { return Ok(()); }
        return advance_effect(cx, ZoneReceiver::advance_request_demand(), |effect| receiver.arm_advance(source, grant.maximum_copy_bytes, units, grant, effect));
    }
    if receiver.needs_release_advance() {
        return advance_effect(cx, ZoneReceiver::advance_request_demand(), |effect| receiver.release_advance(effect));
    }
    if receiver.needs_finish_advance() {
        let demand = receiver.demands(body, work)?;
        return advance_effect(cx, demand, |effect| receiver.finish_advance(source, effect));
    }
    if receiver.needs_arm() {
        return advance_effect(cx, ZoneReceiver::action_metadata_demand(), |effect| receiver.arm(source, generation, revision, body, work, effect));
    }
    if receiver.needs_finish() {
        return advance_effect(cx, ZoneReceiver::action_metadata_demand(), |effect| receiver.finish_action(effect));
    }
    match receiver.status() {
        ReceiverStatus::Ready => {
            let output = paid.original_slot_mut().ok_or_else(invalid)?;
            return advance_effect(cx, ZoneReceiver::take_demand(), |effect| receiver.take(source, output, effect));
        }
        ReceiverStatus::PendingNdpGaps => return Err(ValueError::invariant("DIN evaluation requires resolved national parameters").into()),
        ReceiverStatus::Working => {}
    }
    drive_native(receiver, source, stamp, body, work, cx)
}

fn drive_native(receiver: &mut ZoneReceiver, source: &semio_s_artifact_norm_din4108_inferences::units::zones_none::SnapshotSource, stamp: EvaluationSource, body: usize, work: u64, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    let mut scope: Option<semio_framework_job::OriginalNativeDecodeSource> = None;
    if let Some((held_body, held_work, held_grant)) = receiver.decoder_recovery_request() {
        cx.with_native_receiving_exact_value(&mut scope, (held_grant, held_work), |native, grant| {
            receiver.step(source, stamp.generation, stamp.canonical_revision, native, held_body, held_work, grant).map(Into::into)
        })?;
    } else {
        let demand = receiver.demands(body, work)?;
        cx.with_native_receiving_work_value(&mut scope, demand, |native, grant, maximum| {
            receiver.step(source, stamp.generation, stamp.canonical_revision, native, grant.maximum_copy_bytes, maximum, grant).map(Into::into)
        })?;
    }
    let Some(scope) = scope else { return Ok(()); };
    let accepted = cx.receiving_child_progress();
    let progress = scope.retained_output().map_or(accepted, |poll| if poll.is_pending() { accepted } else { poll.retained_progress() });
    let receipt_refusal = match cx.receiving_issued_grant() { Some(grant) => cx.consume_receiving_retained(grant, progress).err(), None => Some(invalid()) };
    let context_refusal = cx.original_source_parent().and_then(|parent| parent.validate_borrowed_context(cx)).err();
    if scope.is_refused() || receipt_refusal.is_some() || context_refusal.is_some() {
        return Err(OriginalTurnFailure { effects: progress, primary: OriginalTurnPrimary::NativeDecoderSource(scope), receipt_refusal, context_refusal, work_refusal: None });
    }
    let Ok(poll) = scope.call else { unreachable!() };
    if let RetainedWorkPoll::Complete(turn) = poll.into_poll() {
        if let Err(failure) = turn.result {
            return Err(OriginalTurnFailure { effects: progress, primary: OriginalTurnPrimary::NativeDecoder(failure), receipt_refusal: None, context_refusal: None, work_refusal: None });
        }
    }
    Ok(())
}

fn advance_effect(cx: &mut StepContext<'_>, demand: RetirementDemand, advance: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError>) -> Result<(), OriginalTurnFailure> {
    if cx.should_yield() || cx.is_cancelled() || !cx.retained_work_can_enter(demand) { return Ok(()); }
    if let Some((result, spent)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| advance(effect))? {
        cx.consume_work(spent);
        match result {
            Ok(progress) => cx.consume_retained(progress.unwrap_or_default())?,
            Err(error) => return Err(OriginalTurnFailure::debit_original(error, cx)),
        }
    }
    Ok(())
}

impl DinEvaluation {
    fn drive_local_arm(&mut self, generation: u64, revision: [u8; 32], cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.local_arm.is_born() { return advance_effect(cx, ZoneRecoveryPostOwner::birth_demand(), |effect| self.local_arm.birth(effect)); }
        let source = self.read.source(generation, revision)?;
        let demand = self.local_arm.arm_demand()?;let mut outcome = None;
        cx.with_native_receiving_work_value(&mut outcome, demand, |native, _, _| {
            let turn = self.local_arm.drive_arm_live(&mut self.receiver, source, generation, revision, native);
            Ok(native_frame_turn_with_receipt(turn))
        })?;
        settle_binding_frame_scope(outcome, cx)?;Ok(())
    }

    fn drive_live_handoff(&mut self, generation: u64, revision: [u8; 32], _window: &str, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.local_reset.post().is_some() || self.local_reset.reset_ready_to_close() { self.drive_owned_release(cx, false)?;return Ok(()); }
        let source = self.read.source(generation, revision)?;
        if self.local_take.post().is_some() {
            let body = cx.retained_grant().maximum_copy_bytes;
            if self.local_transfer.post().is_some() { self.reconcile_local_transfer(cx, RetirementDemand { depth: 1, ..Default::default() })?;return Ok(()); }
            if !self.local_transfer.terminal_is_empty() { close_post_owner(&mut self.local_transfer, cx, body)?;return Ok(()); }
            if self.local_reconcile.post().is_some() {
                if !self.observed_reconciled() { return Ok(()); }
                if self.local_consumer.post().is_some() {
                    if self.local_reset.post().is_some() { return Ok(()); }
                    if self.local_result.original().is_none() || self.local_handoff.as_ref().is_none_or(|owner| !owner.terminal_is_empty()) || self.local_consumer.consumer_link().is_none() { return Err(invalid().into()); }
                    if !self.local_reset.is_born() { return advance_effect(cx, ZoneRecoveryPostOwner::birth_demand(), |effect| self.local_reset.birth_after(&self.local_consumer, effect)); }
                    let demand = self.local_reset.owned_reset_armed_demand()?;let mut outcome = None;
                    cx.with_native_receiving_work_value(&mut outcome, demand, |native, _, _| {
                        let owner = self.local_handoff.as_mut().ok_or_else(invalid)?;
                        let ack = self.local_consumer.consumer_link().ok_or_else(invalid)?;
                        let turn = self.local_reset.drive_owned_reset_armed_live(&mut self.receiver, source, generation, revision, &self.local_take, &self.local_consumer, &self.local_arm, owner, ack, native);
                        Ok(native_frame_turn(turn))
                    })?;
                    settle_frame_scope(outcome)?;return Ok(());
                }
                if !self.local_consumer.is_born() { return advance_effect(cx, ZoneRecoveryPostOwner::birth_demand(), |effect| self.local_consumer.birth_after(&self.local_take, effect)); }
                let demand = self.local_consumer.owned_consumer_demand()?;let mut outcome = None;
                cx.with_native_receiving_work_value(&mut outcome, demand, |native, _, _| {
                    let owner = self.local_handoff.as_mut().ok_or_else(invalid)?;
                    let output = self.local_result.original_slot_mut().ok_or_else(invalid)?;
                    let turn = self.local_consumer.drive_owned_consumer_live(&mut self.receiver, source, generation, revision, &self.local_take, owner, output, native);
                    Ok(native_frame_turn(turn))
                })?;
                settle_frame_scope(outcome)?;return Ok(());
            }
            if !self.local_reconcile.is_born() { return advance_effect(cx, ZoneRecoveryPostOwner::birth_demand(), |effect| self.local_reconcile.birth_after(&self.local_take, effect)); }
            let demand = semio_framework_job::OriginalObservedReceivingPoll::reconcile_equal_demand();let mut outcome = None;
            #[cfg(test)]
            let trace_source = self.source;
            cx.with_native_receiving_work_value(&mut outcome, demand, |native, _, _| {
                let handoff = self.local_handoff.as_ref().ok_or_else(invalid)?;let observed = &mut self.observed;
                let turn = self.local_reconcile.drive_after_live(&self.local_take, demand, native, |proof, effect, reply| {
                    #[cfg(test)]
                    record_last_reconcile(trace_source, _window, 1);
                    let Some(evidence) = handoff.evidence(proof) else { return Ok(reply.complete(Err(invalid().into()))); };
                    #[cfg(test)]
                    let mut trace = {
                        let receipt = observed.original().and_then(|scope| scope.observed_receiving_receipt());
                        let mut bits = 3u64;
                        if let Some(receipt) = receipt {
                            bits |= 4;bits |= u64::from(receipt.poll().witness().is_some_and(|witness| witness.semantic_identity() == evidence.semantic_identity())) << 3;
                            bits |= u64::from(evidence.semantic_identity().0.matches_effect(effect)) << 4;bits |= u64::from(receipt.progress() == evidence.retained_progress()) << 5;bits |= u64::from(u128::from(receipt.work()) == evidence.work()) << 6;bits |= u64::from(receipt.poll().completed_in_invocation()) << 7;
                            bits |= u64::from(receipt.poll().observation().1 == evidence.semantic_work()) << 14;bits |= u64::from(receipt.poll().observation().1 <= u128::from(receipt.work())) << 15;
                        }
                        bits |= u64::from(semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand)) << 8;bits |= u64::from(effect.remaining_work_units().is_ok_and(|work| work >= 1)) << 9;bits
                    };
                    #[cfg(test)]
                    record_last_reconcile(trace_source, _window, trace);
                    let Some(value) = observed.original_slot_mut().and_then(Option::as_mut).and_then(|scope| scope.observed_receiving_mut()) else { return Ok(reply.complete(Err(invalid().into()))); };
                    #[cfg(test)]
                    { trace |= u64::from(value.source_settled()) << 10; }
                    let result = value.reconcile_equal(&evidence, effect, reply);
                    #[cfg(test)]
                    { trace |= u64::from(result.is_err()) << 11;trace |= u64::from(result.as_ref().is_ok_and(|reply| reply.is_recorded())) << 12;trace |= u64::from(value.source_settled()) << 13;record_last_reconcile(trace_source, _window, trace); }
                    result
                });
                Ok(native_frame_turn(turn))
            })?;
            settle_frame_scope(outcome)?;return Ok(());
        }
        if self.local_transfer.post().is_some() {
            let body = cx.retained_grant().maximum_copy_bytes;
            if self.local_admission.post().is_some() { self.reconcile_local_admission(cx, RetirementDemand { depth: 1, ..Default::default() })?;return Ok(()); }
            if !self.local_admission.terminal_is_empty() { close_post_owner(&mut self.local_admission, cx, body)?;return Ok(()); }
            if !self.local_take.is_born() { return advance_effect(cx, ZoneRecoveryPostOwner::birth_demand(), |effect| self.local_take.birth_after(&self.local_transfer, effect)); }
            let demand = self.local_take.owned_take_demand()?;let mut outcome = None;
            cx.with_native_receiving_work_value(&mut outcome, demand, |native, _, _| {
                let turn = self.local_take.drive_owned_take_live(&mut self.receiver, source, generation, revision, &self.local_transfer, &mut self.local_handoff, native);
                Ok(native_frame_turn(turn))
            })?;
            settle_frame_scope(outcome)?;return Ok(());
        }
        if self.local_admission.post().is_some() {
            if !self.local_transfer.is_born() { return advance_effect(cx, ZoneRecoveryPostOwner::birth_demand(), |effect| self.local_transfer.birth_after(&self.local_admission, effect)); }
            let demand = self.local_transfer.transfer_demand(&self.receiver)?;let mut outcome = None;
            cx.with_native_receiving_work_value(&mut outcome, demand, |native, _, _| {
                let turn = self.local_transfer.drive_transfer_live(&mut self.receiver, source, generation, revision, &self.local_admission, native);
                Ok(native_frame_turn(turn))
            })?;
            settle_frame_scope(outcome)?;return Ok(());
        }
        if !self.local_admission.is_born() { return advance_effect(cx, ZoneRecoveryPostOwner::birth_demand(), |effect| self.local_admission.birth(effect)); }
        let demand = self.local_admission.admission_demand(&self.receiver)?;let mut outcome = None;
        cx.with_native_receiving_work_value(&mut outcome, demand, |native, _, _| {
            let turn = self.local_admission.drive_admission_live(&mut self.receiver, source, generation, revision, native);
            Ok(native_frame_turn_with_receipt(turn))
        })?;
        settle_binding_frame_scope(outcome, cx)?;Ok(())
    }

    fn drive_owned_release(&mut self, cx: &mut StepContext<'_>, retiring: bool) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let body = cx.retained_grant().maximum_copy_bytes;
        let post = RetirementDemand { depth: 1, ..Default::default() };
        let pending = InteractiveJobCloseStep::Pending { progress: Default::default() };
        if self.local_reset.post().is_some() {
            if self.local_consumer.post().is_some() { return self.reconcile_owned_consumer_post(cx); }
            if !self.local_consumer.terminal_is_empty() {
                return close_post_owner(&mut self.local_consumer, cx, body);
            }
            if self.local_handoff.is_some() && !self.local_clear.is_born() {
                let demand = ZoneRecoveryPostOwner::birth_demand();
                if retiring { return close_metadata(cx, demand, |effect| self.local_clear.birth_after(&self.local_reset, effect)); }
                advance_effect(cx, demand, |effect| self.local_clear.birth_after(&self.local_reset, effect))?;
                return Ok(pending);
            }
            if self.local_handoff.is_some() || self.local_clear.has_pending_frame() && !self.local_clear.frame_ready_to_close() && self.local_clear.post().is_none() {
                let demand = self.local_clear.owned_clear_demand()?;
                if retiring {
                    return retire_native_frame(cx, demand, |control| self.local_clear.drive_owned_clear_retirement(
                        &self.local_take, &self.local_reset, &mut self.local_handoff, control,
                    ));
                }
                let mut outcome = None;
                cx.with_native_receiving_work_value(&mut outcome, demand, |native, _, _| {
                    let turn = self.local_clear.drive_owned_clear_live(&self.local_take, &self.local_reset, &mut self.local_handoff, native);
                    Ok(native_frame_turn(turn))
                })?;
                return settle_frame_scope(outcome);
            }
            if self.local_clear.post().is_some() { return reconcile_post_owner(&mut self.local_clear, cx); }
            if !self.local_clear.terminal_is_empty() {
                return close_post_owner(&mut self.local_clear, cx, body);
            }
            if !self.local_result.terminal_is_empty() {
                if !self.observed_reconciled() || (!retiring && self.local_result.original().is_some() && !self.local_result_success()) {
                    return Ok(if retiring { InteractiveJobCloseStep::Blocked } else { pending });
                }
                let demand = self.local_result.next_demand(body)?;
                return close_original_source_effect_step(cx, demand, |effect| self.local_result.step(body, effect));
            }
            if self.local_arm.post().is_some() { return self.reconcile_owned_arm_post(cx); }
            if !self.local_arm.terminal_is_empty() {
                return close_post_owner(&mut self.local_arm, cx, body);
            }
            if self.local_take.post().is_some() { return self.reconcile_local_take(cx, post); }
            if !self.local_take.terminal_is_empty() {
                return close_post_owner(&mut self.local_take, cx, body);
            }
            if self.local_reconcile.post().is_some() { return reconcile_post_owner(&mut self.local_reconcile, cx); }
            if !self.local_reconcile.terminal_is_empty() {
                return close_post_owner(&mut self.local_reconcile, cx, body);
            }
            return self.reconcile_owned_reset_post(cx);
        }
        if self.local_reset.reset_ready_to_close() {
            return close_post_owner(&mut self.local_reset, cx, body);
        }
        Ok(pending)
    }

    fn reconcile_owned_consumer_post(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let demand = RetirementDemand { depth: 1, ..Default::default() };let mut outcome = None;
        cx.with_native_retirement_receiving_value(&mut outcome, StepContext::native_retirement_quote(demand, 1), |native, _, _| {
            let before = native.actual_work();let result = match self.local_handoff.as_ref() {
                Some(owner) => self.local_consumer.reconcile_owned_consumer(&self.local_reset, &self.local_take, owner, native),
                None => Err(invalid()),
            };let work = native.actual_work().saturating_sub(before);
            Ok(RetainedWorkOutcome { result: result.map(|()| semio_framework_job::OriginalNativeFrameStatus::Pending).map_err(Into::into), work }.into())
        })?;
        settle_frame_scope(outcome)
    }

    fn reconcile_owned_arm_post(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let demand = RetirementDemand { depth: 1, ..Default::default() };let mut outcome = None;
        cx.with_native_retirement_receiving_value(&mut outcome, StepContext::native_retirement_quote(demand, 1), |native, _, _| {
            let before = native.actual_work();let result = self.local_arm.reconcile_arm(&self.local_reset, native);let work = native.actual_work().saturating_sub(before);
            Ok(RetainedWorkOutcome { result: result.map(|()| semio_framework_job::OriginalNativeFrameStatus::Pending).map_err(Into::into), work }.into())
        })?;
        settle_frame_scope(outcome)
    }

    fn reconcile_owned_reset_post(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let demand = RetirementDemand { depth: 1, ..Default::default() };let mut outcome = None;
        cx.with_native_retirement_receiving_value(&mut outcome, StepContext::native_retirement_quote(demand, 1), |native, _, _| {
            let before = native.actual_work();let result = self.local_reset.reconcile_owned_reset(&self.local_take, &self.local_arm, &self.local_consumer, &self.local_clear, &self.local_reconcile, &self.local_result, &self.local_handoff, native);let work = native.actual_work().saturating_sub(before);
            Ok(RetainedWorkOutcome { result: result.map(|()| semio_framework_job::OriginalNativeFrameStatus::Pending).map_err(Into::into), work }.into())
        })?;
        settle_frame_scope(outcome)
    }

    fn release_refused_post(&mut self, cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let mut outcome = None;
        cx.with_native_retirement_receiving_value(&mut outcome, StepContext::native_retirement_quote(demand, 1), |native, _, _| {
            let before = native.actual_work();
            let result = match [&mut self.local_arm, &mut self.local_arm_cancel, &mut self.local_admission, &mut self.local_transfer, &mut self.local_take, &mut self.local_reconcile, &mut self.local_consumer, &mut self.local_clear, &mut self.local_reset].into_iter().find(|owner| owner.is_refused()) {
                Some(owner) => owner.release_refused(native),
                None => Err(invalid().into()),
            };
            let work = native.actual_work().saturating_sub(before);
            Ok(RetainedWorkOutcome { result: result.map(|()| semio_framework_job::OriginalNativeFrameStatus::Pending), work }.into())
        })?;
        settle_frame_scope(outcome)
    }

    fn close_receiver(&mut self, cx: &mut StepContext<'_>, demand: RetirementDemand, body: usize) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.holds_refused_post() { return self.release_refused_post(cx, demand); }
        if self.owns_observed_close() { return self.close_observed(cx, demand, body); }
        if self.local_arm_cancel.post().is_some() {
            if self.local_arm.post().is_some() { return self.reconcile_local_arm(cx, demand); }
            if !self.local_arm.terminal_is_empty() { return close_post_owner(&mut self.local_arm, cx, body); }
            return self.reconcile_local_arm_cancel(cx, demand);
        }
        if self.local_arm_cancel.reset_ready_to_close() { return close_post_owner(&mut self.local_arm_cancel, cx, body); }
        if self.local_arm.post().is_none() && self.local_arm.has_pending_frame() { return Ok(InteractiveJobCloseStep::Blocked); }
        if self.local_arm.post().is_some() && self.receiver.needs_cancel_fresh_request() { return self.close_local_arm_cancel(cx, demand); }
        if self.local_arm.post().is_some() && self.receiver.needs_local_recovery_admission() { return Ok(InteractiveJobCloseStep::Blocked); }
        if self.local_reset.post().is_some() {
            if self.local_take.post().is_some() { return self.reconcile_local_take(cx, demand); }
            if !self.local_take.terminal_is_empty() { return close_post_owner(&mut self.local_take, cx, body); }
            return self.reconcile_local_reset(cx, demand);
        }
        if self.local_reset.reset_ready_to_close() { return close_post_owner(&mut self.local_reset, cx, body); }
        if self.local_take.post().is_some() {
            if self.local_transfer.post().is_some() { return self.reconcile_local_transfer(cx, demand); }
            if !self.local_transfer.terminal_is_empty() { return close_post_owner(&mut self.local_transfer, cx, body); }
            if self.receiver.needs_local_outcome_retirement() { return self.retire_local_outcome(cx, demand, body); }
            if self.receiver.needs_local_outcome_reset() || self.local_reset.is_born() { return self.close_local_reset(cx, demand); }
            return Ok(InteractiveJobCloseStep::Blocked);
        }
        if self.local_transfer.post().is_some() {
            if self.local_admission.post().is_some() { return self.reconcile_local_admission(cx, demand); }
            if !self.local_admission.terminal_is_empty() { return close_post_owner(&mut self.local_admission, cx, body); }
            return self.close_local_take(cx, demand);
        }
        if self.local_admission.post().is_some() { return self.close_local_transfer(cx, demand); }
        if self.local_admission.is_born() || self.receiver.needs_local_recovery_admission() { return self.close_local_admission(cx, demand); }
        if self.receiver.needs_finish() {
            return close_metadata(cx, demand, |effect| self.receiver.finish_action(effect));
        }
        if self.receiver.needs_begin_decoder_recovery() {
            return close_metadata(cx, demand, |effect| self.receiver.begin_decoder_recovery(effect));
        }
        match self.receiver.decoder_recovery() {
            DecoderRecovery::Local((_, work, grant)) | DecoderRecovery::ReceiverOwn((_, work, grant)) => {
                let mut outcome: Option<semio_framework_job::OriginalNativeDecodeSource> = None;
                cx.with_native_retirement_receiving_value(&mut outcome, (grant, work), |native, _, _| Ok(self.receiver.recover_decoder(native).into()))?;
                let Some(outcome) = outcome else { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); };
                let progress = outcome.retained_output().map_or_else(Default::default, |poll| poll.retained_progress());
                if outcome.is_refused() {
                    return Err(OriginalTurnFailure { effects: progress, primary: OriginalTurnPrimary::NativeDecoderSource(outcome), receipt_refusal: None, context_refusal: None, work_refusal: None });
                }
                let Ok(poll) = outcome.call else { unreachable!() };
                if let RetainedWorkPoll::Complete(turn) = poll.into_poll() {
                    if let Err(failure) = turn.result {
                        return Err(OriginalTurnFailure { effects: progress, primary: OriginalTurnPrimary::NativeDecoder(failure), receipt_refusal: None, context_refusal: None, work_refusal: None });
                    }
                }
                return Ok(InteractiveJobCloseStep::Pending { progress });
            }
            DecoderRecovery::Release => return close_metadata(cx, demand, |effect| self.receiver.finish_decoder_recovery(effect)),
            DecoderRecovery::Nested => return Ok(InteractiveJobCloseStep::Blocked),
            DecoderRecovery::None => {}
        }
        if self.receiver.requires_recovery() { return self.recover_receiver(cx, demand); }
        let work = self.receiver.close_work_demand(body)?;
        let progress = cx.recover_native_receiving(demand, |native| {
            match native.with_original_effect_retirement_reported(demand, work, |native, effect| self.receiver.close_step(native, effect)) {
                Ok(Some((poll, spent))) => close_receipt(poll, spent),
                Ok(None) => RetainedWorkOutcome { result: Ok(Default::default()), work: 0 },
                Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 },
            }
        })?;
        Ok(InteractiveJobCloseStep::Pending { progress })
    }

    fn close_local_admission(&mut self, cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.local_admission.is_born() {
            let progress = cx.recover_native_receiving(demand, |native| {
                match native.with_original_effect_retirement_reported(demand, 1, |_, effect| self.local_admission.birth(effect)) {
                    Ok(Some((result, work))) => RetainedWorkOutcome { result: result.map(|progress| progress.unwrap_or_default()).map_err(Into::into), work },
                    Ok(None) => RetainedWorkOutcome { result: Ok(Default::default()), work: 0 },
                    Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 },
                }
            })?;
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        let (grant, work) = StepContext::native_retirement_quote(demand, 1);
        let quote = semio_framework_value::invocation_extent(grant, work)?;
        let mut outcome = None;
        cx.with_native_retirement_receiving_value(&mut outcome, quote, |native, _, _| {
            let turn = self.local_admission.drive_admission(&mut self.receiver, native);
            Ok(native_frame_turn_with_receipt(turn))
        })?;
        settle_binding_frame_scope(outcome, cx)
    }

    fn close_local_transfer(&mut self, cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.local_transfer.is_born() {
            let progress = cx.recover_native_receiving(demand, |native| {
                match native.with_original_effect_retirement_reported(demand, 1, |_, effect| self.local_transfer.birth_after(&self.local_admission, effect)) {
                    Ok(Some((result, work))) => RetainedWorkOutcome { result: result.map(|progress| progress.unwrap_or_default()).map_err(Into::into), work },
                    Ok(None) => RetainedWorkOutcome { result: Ok(Default::default()), work: 0 },
                    Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 },
                }
            })?;
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        let quote = StepContext::native_retirement_quote(demand, 1);
        let mut outcome = None;
        cx.with_native_retirement_receiving_value(&mut outcome, quote, |native, _, _| {
            use semio_framework_job::OriginalNativeFrameStatus as Status;
            use semio_framework_value::native_decoding::NativeReceivingEffectState;
            let turn = self.local_transfer.drive_transfer(&mut self.receiver, &self.local_admission, native);
            let (result, work) = match turn {
                Ok(NativeReceivingEffectState::Pending { work }) => (Ok(Status::Pending), work),
                Ok(NativeReceivingEffectState::Ready { work }) => (Ok(Status::Settled(Default::default())), work),
                Err(error) => (Err(error.into()), 0),
            };
            Ok(RetainedWorkOutcome { result, work }.into())
        })?;
        settle_frame_scope(outcome)
    }

    fn close_local_take(&mut self, cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.local_take.is_born() {
            let progress = cx.recover_native_receiving(demand, |native| {
                match native.with_original_effect_retirement_reported(demand, 1, |_, effect| self.local_take.birth_after(&self.local_transfer, effect)) {
                    Ok(Some((result, work))) => RetainedWorkOutcome { result: result.map(|progress| progress.unwrap_or_default()).map_err(Into::into), work },
                    Ok(None) => RetainedWorkOutcome { result: Ok(Default::default()), work: 0 },
                    Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 },
                }
            })?;
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        let quote = StepContext::native_retirement_quote(demand, 1);
        let mut outcome = None;
        cx.with_native_retirement_receiving_value(&mut outcome, quote, |native, _, _| {
            use semio_framework_job::OriginalNativeFrameStatus as Status;
            use semio_framework_value::native_decoding::NativeReceivingEffectState;
            let turn = self.local_take.drive_take(&mut self.receiver, &self.local_transfer, native);
            let (result, work) = match turn {
                Ok(NativeReceivingEffectState::Pending { work }) => (Ok(Status::Pending), work),
                Ok(NativeReceivingEffectState::Ready { work }) => (Ok(Status::Settled(Default::default())), work),
                Err(error) => (Err(error.into()), 0),
            };
            Ok(RetainedWorkOutcome { result, work }.into())
        })?;
        settle_frame_scope(outcome)
    }

    fn close_local_reset(&mut self, cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.local_reset.is_born() {
            let progress = cx.recover_native_receiving(demand, |native| {
                match native.with_original_effect_retirement_reported(demand, 1, |_, effect| self.local_reset.birth_after(&self.local_take, effect)) {
                    Ok(Some((result, work))) => RetainedWorkOutcome { result: result.map(|progress| progress.unwrap_or_default()).map_err(Into::into), work },
                    Ok(None) => RetainedWorkOutcome { result: Ok(Default::default()), work: 0 },
                    Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 },
                }
            })?;
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        let quote = StepContext::native_retirement_quote(demand, 1);
        let mut outcome = None;
        cx.with_native_retirement_receiving_value(&mut outcome, quote, |native, _, _| {
            use semio_framework_job::OriginalNativeFrameStatus as Status;
            use semio_framework_value::native_decoding::NativeReceivingEffectState;
            let turn = self.local_reset.drive_reset(&mut self.receiver, &self.local_take, native);
            let (result, work) = match turn {
                Ok(NativeReceivingEffectState::Pending { work }) => (Ok(Status::Pending), work),
                Ok(NativeReceivingEffectState::Ready { work }) => (Ok(Status::Settled(Default::default())), work),
                Err(error) => (Err(error.into()), 0),
            };
            Ok(RetainedWorkOutcome { result, work }.into())
        })?;
        settle_frame_scope(outcome)
    }

    fn close_local_arm_cancel(&mut self, cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.local_arm_cancel.is_born() {
            let progress = cx.recover_native_receiving(demand, |native| {
                match native.with_original_effect_retirement_reported(demand, 1, |_, effect| self.local_arm_cancel.birth_after(&self.local_arm, effect)) {
                    Ok(Some((result, work))) => RetainedWorkOutcome { result: result.map(|progress| progress.unwrap_or_default()).map_err(Into::into), work },
                    Ok(None) => RetainedWorkOutcome { result: Ok(Default::default()), work: 0 },
                    Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 },
                }
            })?;
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        let quote = StepContext::native_retirement_quote(demand, 1);
        let mut outcome = None;
        cx.with_native_retirement_receiving_value(&mut outcome, quote, |native, _, _| {
            use semio_framework_job::OriginalNativeFrameStatus as Status;
            use semio_framework_value::native_decoding::NativeReceivingEffectState;
            let turn = self.local_arm_cancel.drive_cancel_fresh(&mut self.receiver, &self.local_arm, native);
            let (result, work) = match turn {
                Ok(NativeReceivingEffectState::Pending { work }) => (Ok(Status::Pending), work),
                Ok(NativeReceivingEffectState::Ready { work }) => (Ok(Status::Settled(Default::default())), work),
                Err(error) => (Err(error.into()), 0),
            };
            Ok(RetainedWorkOutcome { result, work }.into())
        })?;
        settle_frame_scope(outcome)
    }

    fn reconcile_local_admission(&mut self, cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let quote = StepContext::native_retirement_quote(demand, 1);
        let mut outcome = None;
        cx.with_native_retirement_receiving_value(&mut outcome, quote, |native, _, _| {
            let before = native.actual_work();
            let result = match self.local_transfer.post() {
                Some(post) => self.local_admission.reconcile_admission(&self.receiver, post, native),
                None => Err(invalid()),
            };
            let work = native.actual_work().saturating_sub(before);
            Ok(RetainedWorkOutcome { result: result.map(|()| semio_framework_job::OriginalNativeFrameStatus::Pending).map_err(Into::into), work }.into())
        })?;
        settle_frame_scope(outcome)
    }

    fn reconcile_local_transfer(&mut self, cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let quote = StepContext::native_retirement_quote(demand, 1);
        let mut outcome = None;
        cx.with_native_retirement_receiving_value(&mut outcome, quote, |native, _, _| {
            let before = native.actual_work();
            let result = match self.local_take.post() {
                Some(post) => self.local_transfer.reconcile_transfer(&self.receiver, post, native),
                None => Err(invalid()),
            };
            let work = native.actual_work().saturating_sub(before);
            Ok(RetainedWorkOutcome { result: result.map(|()| semio_framework_job::OriginalNativeFrameStatus::Pending).map_err(Into::into), work }.into())
        })?;
        settle_frame_scope(outcome)
    }

    fn reconcile_local_take(&mut self, cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let quote = StepContext::native_retirement_quote(demand, 1);
        let mut outcome = None;
        cx.with_native_retirement_receiving_value(&mut outcome, quote, |native, _, _| {
            let before = native.actual_work();
            let result = self.local_take.reconcile_take(&self.local_reset, native);
            let work = native.actual_work().saturating_sub(before);
            Ok(RetainedWorkOutcome { result: result.map(|()| semio_framework_job::OriginalNativeFrameStatus::Pending).map_err(Into::into), work }.into())
        })?;
        settle_frame_scope(outcome)
    }

    fn reconcile_local_reset(&mut self, cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let quote = StepContext::native_retirement_quote(demand, 1);
        let mut outcome = None;
        cx.with_native_retirement_receiving_value(&mut outcome, quote, |native, _, _| {
            let before = native.actual_work();
            let result = self.local_reset.reconcile_reset(&self.local_take, native);
            let work = native.actual_work().saturating_sub(before);
            Ok(RetainedWorkOutcome { result: result.map(|()| semio_framework_job::OriginalNativeFrameStatus::Pending).map_err(Into::into), work }.into())
        })?;
        settle_frame_scope(outcome)
    }

    fn reconcile_local_arm(&mut self, cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let quote = StepContext::native_retirement_quote(demand, 1);
        let mut outcome = None;
        cx.with_native_retirement_receiving_value(&mut outcome, quote, |native, _, _| {
            let before = native.actual_work();
            let result = self.local_arm.reconcile_take(&self.local_arm_cancel, native);
            let work = native.actual_work().saturating_sub(before);
            Ok(RetainedWorkOutcome { result: result.map(|()| semio_framework_job::OriginalNativeFrameStatus::Pending).map_err(Into::into), work }.into())
        })?;
        settle_frame_scope(outcome)
    }

    fn reconcile_local_arm_cancel(&mut self, cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let quote = StepContext::native_retirement_quote(demand, 1);
        let mut outcome = None;
        cx.with_native_retirement_receiving_value(&mut outcome, quote, |native, _, _| {
            let before = native.actual_work();
            let result = self.local_arm_cancel.reconcile_reset(&self.local_arm, native);
            let work = native.actual_work().saturating_sub(before);
            Ok(RetainedWorkOutcome { result: result.map(|()| semio_framework_job::OriginalNativeFrameStatus::Pending).map_err(Into::into), work }.into())
        })?;
        settle_frame_scope(outcome)
    }

    fn retire_local_outcome(&mut self, cx: &mut StepContext<'_>, demand: RetirementDemand, body: usize) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let grant = cx.retained_grant();
        let progress = cx.recover_native_receiving(demand, |native| {
            let Some(take) = self.local_take.post() else { return RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }; };
            if self.receiver.local_outcome_requires_original_birth() {
                return match self.receiver.local_outcome_original_birth(native, take, grant) {
                    Ok(poll) => close_receipt(poll, 0),
                    Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 },
                };
            }
            match self.receiver.retire_local_recovery_outcome(native, take, body) {
                Ok(Some((poll, spent))) => close_receipt(poll, spent),
                Ok(None) => RetainedWorkOutcome { result: Ok(Default::default()), work: 0 },
                Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 },
            }
        })?;
        Ok(InteractiveJobCloseStep::Pending { progress })
    }

    fn recover_receiver(&mut self, cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        use semio_framework_job::OriginalNativeFrameStatus as Status;
        let quote = StepContext::native_retirement_quote(demand, 1);
        let mut outcome = None;
        cx.with_native_retirement_receiving_value(&mut outcome, quote, |native, _, _| {
            let turn = self.receiver.recover_outer_frame(native);
            Ok(RetainedWorkOutcome { result: turn.result.map(|state| match state {
                OuterFrameRecovery::Idle => Status::Idle,
                OuterFrameRecovery::Pending => Status::Pending,
                OuterFrameRecovery::Settled(progress) => Status::Settled(progress),
                OuterFrameRecovery::DecoderPending => Status::ChildPending,
                OuterFrameRecovery::Unsupported => Status::Unsupported,
            }), work: turn.work }.into())
        })?;
        let Some(outcome): Option<semio_framework_job::OriginalNativeFrameSource> = outcome else { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); };
        let progress = outcome.retained_output().map_or_else(Default::default, |frame| frame.retained_progress());
        if outcome.is_refused() {
            return Err(OriginalTurnFailure { effects: progress, primary: OriginalTurnPrimary::NativeFrameSource(outcome), receipt_refusal: None, context_refusal: None, work_refusal: None });
        }
        let Ok(frame) = outcome.call else { unreachable!() };
        match frame.into_outcome().result {
            Err(failure) => Err(OriginalTurnFailure { effects: progress, primary: OriginalTurnPrimary::Receiving(failure), receipt_refusal: None, context_refusal: None, work_refusal: None }),
            Ok(Status::ChildPending | Status::Unsupported) => Ok(InteractiveJobCloseStep::Blocked),
            Ok(_) => Ok(InteractiveJobCloseStep::Pending { progress }),
        }
    }

}

fn reconcile_post_owner(owner: &mut ZoneRecoveryPostOwner, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    let demand = RetirementDemand { depth: 1, ..Default::default() };let mut outcome = None;
    cx.with_native_retirement_receiving_value(&mut outcome, StepContext::native_retirement_quote(demand, 1), |native, _, _| {
        let before = native.actual_work();let result = owner.reconcile_own_success(native);let work = native.actual_work().saturating_sub(before);
        Ok(RetainedWorkOutcome { result: result.map(|()| semio_framework_job::OriginalNativeFrameStatus::Pending).map_err(Into::into), work }.into())
    })?;
    settle_frame_scope(outcome)
}

fn close_post_owner(owner: &mut ZoneRecoveryPostOwner, cx: &mut StepContext<'_>, body: usize) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let grant = cx.retained_grant();
        let demand = owner.close_demand(body)?;
        let work = owner.close_work_demand(body)?.max(1);
        let progress = cx.recover_native_receiving(demand, |native| {
            match native.with_original_close(|loan| owner.selected_original_birth(loan, body, grant)) {
                Ok(Some(poll)) => return close_receipt(poll, 0),
                Ok(None) => {},
                Err(error) => return RetainedWorkOutcome { result: Err(error.into()), work: 0 },
            }
            match native.with_original_effect_retirement_reported(demand, work, |native, effect| owner.close_step(native, effect)) {
                Ok(Some((poll, spent))) => close_receipt(poll, spent),
                Ok(None) => RetainedWorkOutcome { result: Ok(Default::default()), work: 0 },
                Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 },
            }
        })?;
        Ok(InteractiveJobCloseStep::Pending { progress })
    }


fn native_frame_turn(turn: Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError>) -> semio_framework_job::OriginalNativeFrameOutcome {
    native_frame_turn_with_receipt(turn.map(|state| (state, RetainedCloneProgress::default())))
}

fn native_frame_turn_with_receipt(turn: Result<(semio_framework_value::native_decoding::NativeReceivingEffectState, RetainedCloneProgress), ValueError>) -> semio_framework_job::OriginalNativeFrameOutcome {
    use semio_framework_job::OriginalNativeFrameStatus as Status;
    use semio_framework_value::native_decoding::NativeReceivingEffectState;
    let (result, work) = match turn {
        Ok((NativeReceivingEffectState::Pending { work }, _)) => (Ok(Status::Pending), work),
        Ok((NativeReceivingEffectState::Ready { work }, progress)) => (Ok(Status::Settled(progress)), work),
        Err(error) => (Err(error.into()), 0),
    };
    RetainedWorkOutcome { result, work }.into()
}

fn settle_binding_frame_scope(outcome: Option<semio_framework_job::OriginalNativeFrameSource>, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    let progress = outcome.as_ref().and_then(|scope| scope.retained_output()).map_or_else(Default::default, |frame| frame.retained_progress());
    if progress == RetainedCloneProgress::default() { return settle_frame_scope(outcome); }
    let receipt = match cx.receiving_issued_grant() {
        Some(grant) => cx.consume_receiving_retained(grant, progress),
        None => cx.consume_retained(progress),
    };
    match settle_frame_scope(outcome) {
        Ok(step) => receipt.map(|_| step).map_err(Into::into),
        Err(mut failure) => {
            failure.receipt_refusal = receipt.err();
            Err(failure)
        }
    }
}

fn settle_frame_scope(outcome: Option<semio_framework_job::OriginalNativeFrameSource>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    let Some(outcome) = outcome else { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); };
    let progress = outcome.retained_output().map_or_else(Default::default, |frame| frame.retained_progress());
    if outcome.is_refused() {
        return Err(OriginalTurnFailure { effects: progress, primary: OriginalTurnPrimary::NativeFrameSource(outcome), receipt_refusal: None, context_refusal: None, work_refusal: None });
    }
    let Ok(frame) = outcome.call else { unreachable!() };
    match frame.into_outcome().result {
        Err(failure) => Err(OriginalTurnFailure { effects: progress, primary: OriginalTurnPrimary::Receiving(failure), receipt_refusal: None, context_refusal: None, work_refusal: None }),
        Ok(_) => Ok(InteractiveJobCloseStep::Pending { progress }),
    }
}

fn close_receipt(poll: RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>, spent: u128) -> RetainedWorkOutcome<RetainedCloneProgress, OriginalRetirementFailure> {
    match poll {
        RetainedWorkPoll::Complete(turn) => RetainedWorkOutcome { result: turn.result.map(|step| step.progress()), work: turn.work.max(spent) },
        RetainedWorkPoll::Pending { work } => RetainedWorkOutcome { result: Ok(Default::default()), work: work.max(spent) },
    }
}

fn close_metadata(cx: &mut StepContext<'_>, demand: RetirementDemand, close: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    close_original_source_effect_step(cx, demand, |effect| {
        let before = effect.performed_work();
        let result = close(effect).map(|p| RetainedCloneStep::Progress(p.unwrap_or_default()));
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() - before })
    })
}
