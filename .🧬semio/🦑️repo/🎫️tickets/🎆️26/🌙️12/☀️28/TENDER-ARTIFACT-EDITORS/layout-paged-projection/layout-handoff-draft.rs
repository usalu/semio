//! 🫴️ Layout natural decoder's funded typed-output handoff, for integration with its cursor.
use crate::LayoutSnapshot;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_pack_json::OriginalJsonReceiving;
use semio_framework_value::{retained_clone::retained_clone_grant_admits, ValueError};

/// 🎁️ Transfers the validated receiver value into the host-owned snapshot slot.
/// The receiver retains the issuing factory and must still complete its original close.
pub fn take_layout_snapshot(
    receiving: &mut OriginalJsonReceiving<LayoutSnapshot>,
    output: &mut Option<LayoutSnapshot>,
    cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure> {
    if output.is_some() {
        return Err(ValueError::invariant("Layout natural output slot is occupied").into());
    }
    let body = cx.retained_grant().maximum_copy_bytes;
    let demand = receiving.take_owned_demands(body)?;
    if cx.is_cancelled() || cx.should_yield() || !retained_clone_grant_admits(cx.retained_grant(), demand) {
        return Ok(false);
    }
    let grant = cx.retained_grant();
    let mut scope = None;
    let mut outcome = None;
    let Some((ran, work)) = cx.with_original_source_effect(grant, |cx, effect| {
        cx.with_native_receiving_work(&mut scope, demand, |native, offered, _| {
            outcome = Some(receiving.take_owned_into(output, native, body, &mut effect.nested(offered)));
            Ok(())
        })
    })? else { return Ok(false) };
    if ran? {
        scope.ok_or_else(|| ValueError::invariant("Layout handoff lost receiving scope"))?.into_result()?;
        let turn = outcome.ok_or_else(|| ValueError::invariant("Layout handoff lost its receipt"))?;
        let step = turn.result?;
        let issued = cx.receiving_issued_grant().ok_or_else(|| ValueError::invariant("Layout handoff lost its receiving grant"))?;
        cx.consume_receiving_retained(issued, step.progress())?;
    }
    cx.consume_fuel(u64::try_from(work).map_err(|_| ValueError::invariant("Layout handoff work overflow"))?);
    Ok(output.is_some())
}

/// ♻️ Persists a receiver close effect and its quote across scheduler turns.
#[derive(Default)]
pub struct LayoutReceiverClose {
    frame: semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
    selected: Option<semio_framework_value::RetirementDemand>,
}

impl LayoutReceiverClose {
    /// 🧹️ Closes the receiver under its original invocation and settles its actual receipt.
    pub fn step(&mut self, receiver: &mut OriginalJsonReceiving<LayoutSnapshot>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        use semio_framework_value::{native_decoding::NativeReceivingEffectPoll, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, ValueRefusalKind};
        if receiver.terminal_is_empty() && !self.frame.has_pending_recovery() { return Ok(true); }
        cx.with_original_retirement(|cx| {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = match self.selected {
                Some(demand) => demand,
                None => { let demand = receiver.close_demands(body)?; self.selected = Some(demand); demand }
            };
            let mut scope = None;
            let mut result = None;
            let quote = StepContext::native_retirement_quote(demand, 4096);
            let ran = cx.with_native_retirement_receiving(&mut scope, quote, |native, _, _| {
                let turn = if self.frame.has_pending_recovery() {
                    let turn = native.finish_retirement_receiving(&mut self.frame);
                    RetainedWorkOutcome { result: turn.result.map(RetainedCloneStep::Progress).map_err(|error| ValueError::new(ValueRefusalKind::InvariantViolated, format!("Layout receiving recovery: {error:?}"))), work: turn.work }
                } else {
                    match native.receive_effect(demand, 4096, &mut self.frame, |native, effect| {
                        let before = effect.performed_work();
                        let source = effect.work_source_turn();
                        let mut result = None;
                        let invocation = semio_framework_value_control_contract::with_original_invocation(source, effect, &mut |effect| {
                            result = Some(native.with_original_close(|loan| Ok::<_, ValueError>(receiver.close_step(loan, effect))));
                        });
                        let work = effect.performed_work().saturating_sub(before);
                        let result = match invocation {
                            Err(error) => Err(error.into()),
                            Ok(()) => match result.expect("original invocation executed") {
                                Ok(RetainedWorkPoll::Complete(turn)) => turn.result,
                                Ok(RetainedWorkPoll::Pending { .. }) => Ok(RetainedCloneStep::Progress(Default::default())),
                                Err(error) => Err(error.into()),
                            }
                        };
                        RetainedWorkOutcome { result, work }
                    }) {
                        Ok(NativeReceivingEffectPoll::Pending { work }) => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work },
                        Ok(NativeReceivingEffectPoll::Complete(turn)) => RetainedWorkOutcome { result: turn.result.map_err(|error| ValueError::new(ValueRefusalKind::InvariantViolated, format!("Layout close effect: {error:?}"))), work: turn.work },
                        Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 },
                    }
                };
                result = Some(turn);
                Ok(())
            })?;
            if ran {
                scope.ok_or_else(|| ValueError::invariant("Layout close lost receiving scope"))?.into_result()?;
                result.ok_or_else(|| ValueError::invariant("Layout close lost its receipt"))?.result?;
                if !self.frame.has_pending_recovery() { self.selected = None; }
            }
            Ok(())
        })?;
        Ok(receiver.terminal_is_empty() && !self.frame.has_pending_recovery())
    }
}
