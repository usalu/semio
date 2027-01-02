//! 🔗️ Transfers one original linked snapshot to a media export producer.

use std::mem::size_of;

use semio_framework_job::{close_original_effect_step, close_original_source_effect_step, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{
    retirement::controlled::ControlledRetirement, RetainedCloneProgress, RetainedWorkOutcome,
    RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind,
};
use semio_plugin_reactor_tasks::tasks_extension_continuation::{
    host_for_instance, RequestCancellationIdentity, SharedRequestReceiver,
};

const MAX_SNAPSHOT_BYTES: usize = 32 * 1024 * 1024;

#[derive(Default)]
pub(crate) struct LinkedMediaInput {
    receiver: Option<SharedRequestReceiver>,
    binding: Option<OriginalSourceBinding>,
    cancellation: Option<RequestCancellationIdentity>,
    drained: bool,
    pub(crate) pack: Option<Vec<u8>>,
    retiring: Option<ControlledRetirement<Vec<u8>>>,
}

#[derive(Debug, PartialEq, Eq)]
enum ReceiverClose { Mark, Capture, Drain, Close }

impl ReceiverClose {
    fn next(pending: bool, marked: bool, identified: bool, drained: bool) -> Self {
        if drained { Self::Close }
        else if identified { Self::Drain }
        else if marked { Self::Capture }
        else if pending { Self::Mark }
        else { Self::Close }
    }
}

fn snapshot_fits(bytes: usize) -> bool { (1..=MAX_SNAPSHOT_BYTES).contains(&bytes) }

fn fixed<T>() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<T>(), depth: 1, ..Default::default() }
}

fn spend(cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<(), OriginalTurnFailure> {
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
    cx.consume_fuel(1);
    Ok(())
}

impl LinkedMediaInput {
    pub(crate) fn is_empty(&self) -> bool {
        self.receiver.is_none() && self.pack.is_none() && self.retiring.is_none()
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        cx.original_source_parent()?;
        if self.binding.is_some_and(|binding| !binding.matches(cx)) {
            return Err(ValueError::invariant("linked snapshot changed original Source"));
        }
        Ok(())
    }

    /// 📥️ Advances one original linked request and keeps the returned Pack owned.
    pub(crate) fn advance(
        &mut self,
        instance: u32,
        address: &str,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if let Some(pack) = self.pack.as_ref() {
            if !snapshot_fits(pack.len()) {
                return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "linked snapshot is outside its byte limit").into());
            }
            if self.receiver.is_some() {
                self.close_step(instance, cx)?;
            }
            return Ok(self.receiver.is_none());
        }
        if let Some(receiver) = self.receiver.as_mut() {
            if let Some(reply) = receiver.take_original(cx)? {
                self.pack = Some(reply?);
            } else if receiver.is_disconnected() {
                return Err(ValueError::invariant("linked snapshot reply was disconnected").into());
            }
            return Ok(false);
        }
        if cx.should_yield() { return Ok(false) }
        let host = host_for_instance(instance);
        let mut grant = cx.retained_grant();
        let binding_bytes = size_of::<Option<OriginalSourceBinding>>();
        let Some(copy_bytes) = grant.maximum_copy_bytes.checked_sub(binding_bytes) else { return Ok(false) };
        grant.maximum_copy_bytes = copy_bytes;
        let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| {
            host.resolve_link_retained_funded(address, effect)
        })? else { return Ok(false) };
        cx.consume_work(work);
        if let Some((receiver, mut progress)) = result? {
            progress.copied_bytes += binding_bytes;
            self.binding = Some(OriginalSourceBinding::borrow(cx));
            self.receiver = Some(receiver);
            cx.consume_retained(progress)?;
        }
        Ok(false)
    }

    fn receiver_action(&self, receiver: &SharedRequestReceiver) -> ReceiverClose {
        ReceiverClose::next(receiver.is_pending(), receiver.cancellation_requested() == Some(true), self.cancellation.is_some(), self.drained)
    }

    fn receiver_close_demand(&self, instance: u32, receiver: &SharedRequestReceiver, action: &ReceiverClose, body: usize) -> Result<RetirementDemand, ValueError> {
        match action {
            ReceiverClose::Mark => Ok(SharedRequestReceiver::cancellation_mark_demand()),
            ReceiverClose::Capture => Ok(fixed::<RequestCancellationIdentity>()),
            ReceiverClose::Drain => host_for_instance(instance).cancel_retained_demand(self.cancellation.as_ref().expect("identified request"), false, body),
            ReceiverClose::Close if receiver.terminal_is_empty() => Ok(fixed::<(Option<SharedRequestReceiver>, Option<OriginalSourceBinding>, Option<RequestCancellationIdentity>, bool)>()),
            ReceiverClose::Close => receiver.close_demands(body),
        }
    }

    pub(crate) fn close_demand(&self, instance: u32, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(receiver) = self.receiver.as_ref() {
            return self.receiver_close_demand(instance, receiver, &self.receiver_action(receiver), body);
        }
        if let Some(retiring) = self.retiring.as_ref().filter(|owner| !owner.terminal_is_empty()) {
            return retiring.next_demand(body);
        }
        Ok(if self.retiring.is_some() {
            fixed::<Option<ControlledRetirement<Vec<u8>>>>()
        } else {
            fixed::<(Option<ControlledRetirement<Vec<u8>>>, Option<Vec<u8>>)>()
        })
    }

    /// ♻️ Returns the progress already posted while retiring the request and its optional Pack.
    pub(crate) fn close(&mut self, instance: u32, cx: &mut StepContext<'_>) -> Result<RetainedCloneProgress, OriginalTurnFailure> {
        let before = cx.retained_progress();
        self.close_step(instance, cx)?;
        let after = cx.retained_progress();
        Ok(RetainedCloneProgress {
            copied_items: after.copied_items - before.copied_items,
            copied_bytes: after.copied_bytes - before.copied_bytes,
            retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes,
            released_bytes: after.released_bytes - before.released_bytes,
        })
    }

    fn close_step(&mut self, instance: u32, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.is_empty() || cx.retirement_should_yield() { return Ok(()) }
        self.validate(cx)?;
        let body = cx.retained_grant().maximum_copy_bytes;
        if let Some(receiver) = self.receiver.as_ref() {
            let action = self.receiver_action(receiver);
            let demand = self.receiver_close_demand(instance, receiver, &action, body)?;
            match action {
                ReceiverClose::Mark => {
                    close_original_source_effect_step(cx, demand, |effect| {
                        let result = receiver.request_cancel(effect);
                        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
                    })?;
                }
                ReceiverClose::Capture => {
                    close_original_source_effect_step(cx, demand, |effect| {
                        let result = receiver.cancellation_identity(effect).map(|admitted| {
                            let Some((identity, progress)) = admitted else {
                                return semio_framework_value::RetainedCloneStep::Progress(Default::default());
                            };
                            self.cancellation = Some(identity);
                            semio_framework_value::RetainedCloneStep::Complete(progress)
                        });
                        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
                    })?;
                }
                ReceiverClose::Drain => {
                    let host = host_for_instance(instance);
                    let identity = self.cancellation.as_ref().expect("identified request");
                    close_original_source_effect_step(cx, demand, |effect| {
                        let result = host.cancel_retained_step(identity, &mut self.drained, effect);
                        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
                    })?;
                }
                ReceiverClose::Close if receiver.terminal_is_empty() => {
                    if !cx.retained_work_can_enter(demand) { return Ok(()) }
                    self.receiver = None;
                    self.binding = None;
                    self.cancellation = None;
                    self.drained = false;
                    spend(cx, demand)?;
                }
                ReceiverClose::Close => {
                    let receiver = self.receiver.as_mut().expect("closing request");
                    close_original_effect_step(cx, demand, |effect| {
                        let result = receiver.close_step(effect);
                        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
                    })?;
                }
            }
            return Ok(());
        }
        let demand = self.close_demand(instance, body)?;
        if let Some(retiring) = self.retiring.as_mut().filter(|owner| !owner.terminal_is_empty()) {
            close_original_effect_step(cx, demand, |effect| retiring.step(body, effect))?;
        } else {
            if !cx.retained_work_can_enter(demand) { return Ok(()) }
            if self.retiring.is_some() {
                self.retiring = None;
            } else {
                self.retiring = self.pack.take().map(ControlledRetirement::retain);
            }
            spend(cx, demand)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{snapshot_fits, ReceiverClose};

    #[test]
    fn linked_export_ownership_cases() {
        for row in include_str!("🧪️linked-export.csv").lines().skip(1) {
            let fields: Vec<_> = row.split(',').collect();
            let bit = |index: usize| fields[index] == "1";
            let step = ReceiverClose::next(bit(1), bit(2), bit(3), bit(4));
            assert_eq!(format!("{step:?}").to_lowercase(), fields[7], "{}", fields[0]);
            assert_eq!(snapshot_fits(fields[6].parse().unwrap()), matches!(fields[0], "completed_before_cancel" | "limit"), "{}", fields[0]);
        }
    }
}
