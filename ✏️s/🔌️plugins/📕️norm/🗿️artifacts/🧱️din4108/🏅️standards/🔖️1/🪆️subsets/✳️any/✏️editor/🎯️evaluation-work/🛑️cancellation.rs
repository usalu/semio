//! 🛑️ Retires an interrupted observed DIN rule without publishing its result.

use super::*;

impl DinEvaluation {
    pub(super) fn owns_observed_close(&self) -> bool {
        self.observed.original().is_some()
            && (self.local_reconcile.is_born()
                || self.local_reset.post().is_some()
                || self.local_reset.reset_ready_to_close()
                || self.local_arm.post().is_some() && self.observed_child_ready())
    }

    pub(super) fn observed_close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.receiver.needs_begin_decoder_recovery() {
            return Ok(ZoneReceiver::decoder_begin_demand());
        }
        self.owned_handoff_demand(body, true)
    }

    pub(super) fn close_observed(
        &mut self,
        cx: &mut StepContext<'_>,
        demand: RetirementDemand,
        body: usize,
    ) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.receiver.needs_begin_decoder_recovery() {
            return close_metadata(cx, demand, |effect| self.receiver.begin_decoder_recovery(effect));
        }
        if self.local_reset.post().is_some() || self.local_reset.reset_ready_to_close() {
            return self.drive_owned_release(cx, true);
        }
        if self.local_take.post().is_some() {
            if self.local_transfer.post().is_some() {
                return self.reconcile_local_transfer(cx, demand);
            }
            if !self.local_transfer.terminal_is_empty() {
                return close_post_owner(&mut self.local_transfer, cx, demand, body);
            }
            if self.local_reconcile.post().is_none() {
                if !self.local_reconcile.is_born() {
                    return close_metadata(cx, demand, |effect| self.local_reconcile.birth_after(&self.local_take, effect));
                }
                return retire_native_frame(cx, demand, |control| {
                    let handoff = self.local_handoff.as_ref().ok_or_else(invalid)?;
                    let observed = &mut self.observed;
                    self.local_reconcile.drive_after_retirement(&self.local_take, demand, control, |proof, effect, reply| {
                        let Some(evidence) = handoff.evidence(proof) else {
                            return Ok(reply.complete(Err(invalid().into())));
                        };
                        let Some(value) = observed.original_slot_mut().and_then(Option::as_mut)
                            .and_then(|scope| scope.observed_receiving_mut()) else {
                            return Ok(reply.complete(Err(invalid().into())));
                        };
                        value.reconcile_equal(&evidence, effect, reply)
                    })
                });
            }
            if !self.observed_reconciled() {
                return Ok(InteractiveJobCloseStep::Blocked);
            }
            if self.local_consumer.post().is_some() {
                if !self.local_reset.is_born() {
                    return close_metadata(cx, demand, |effect| self.local_reset.birth_after(&self.local_consumer, effect));
                }
                return retire_native_frame(cx, demand, |control| {
                    let owner = self.local_handoff.as_mut().ok_or_else(invalid)?;
                    let ack = self.local_consumer.consumer_link().ok_or_else(invalid)?;
                    self.local_reset.drive_owned_reset_armed_retirement(
                        &mut self.receiver, &self.local_take, &self.local_consumer, &self.local_arm, owner, ack, control,
                    )
                });
            }
            if !self.local_consumer.is_born() {
                return close_metadata(cx, demand, |effect| self.local_consumer.birth_after(&self.local_take, effect));
            }
            return retire_native_frame(cx, demand, |control| {
                let owner = self.local_handoff.as_mut().ok_or_else(invalid)?;
                let output = self.local_result.original_slot_mut().ok_or_else(invalid)?;
                self.local_consumer.drive_owned_consumer_retirement(&mut self.receiver, &self.local_take, owner, output, control)
            });
        }
        if self.local_transfer.post().is_some() {
            if self.local_admission.post().is_some() {
                return self.reconcile_local_admission(cx, demand);
            }
            if !self.local_admission.terminal_is_empty() {
                return close_post_owner(&mut self.local_admission, cx, demand, body);
            }
            if !self.local_take.is_born() {
                return close_metadata(cx, demand, |effect| self.local_take.birth_after(&self.local_transfer, effect));
            }
            return retire_native_frame(cx, demand, |control| {
                self.local_take.drive_owned_take_retirement(&mut self.receiver, &self.local_transfer, &mut self.local_handoff, control)
            });
        }
        if self.local_admission.post().is_some() {
            return self.close_local_transfer(cx, demand);
        }
        self.close_local_admission(cx, demand)
    }
}

pub(super) fn retire_native_frame(
    cx: &mut StepContext<'_>,
    demand: RetirementDemand,
    run: impl FnOnce(&mut semio_framework_job::NativeRetirementDecodeControl<'_, '_>)
        -> Result<semio_framework_value::native_decoding::NativeReceivingEffectState, ValueError>,
) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    let mut outcome = None;
    cx.with_native_retirement_receiving_value(&mut outcome, StepContext::native_retirement_quote(demand, 1),
        |control, _, _| Ok(native_frame_turn(run(control))))?;
    settle_frame_scope(outcome)
}
