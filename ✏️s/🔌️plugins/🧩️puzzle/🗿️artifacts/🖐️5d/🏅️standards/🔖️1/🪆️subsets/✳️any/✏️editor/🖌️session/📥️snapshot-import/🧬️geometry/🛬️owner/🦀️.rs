//! 🪢️ Source-bound ownership for an unregistered Block 5D geometry receive.

use std::sync::Arc;
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext, receive_original_retained_work, recover_nested_receiving, run_nested_native_receiving};
use semio_framework_pack_json::{ArtifactCanonicalJsonTree, JsonInputPolicy, OriginalJsonReceiving};
use semio_framework_value::{ArtifactOwnedValueRetirementFactory, OriginalRetirementControl, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedOwnedProjection, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::native_decoding::{NativeDecodeControl, NativeReceivingFailure};
use semio_framework_value::retained_clone::{OriginalEffectReply, OriginalEffectReplyComplete, OriginalSourceOwner, RetainedOwnedProjectionAdmission, retained_clone_grant_admits};
use super::native::GeometryWire;
#[path = "🔗️source/🦀️.rs"]
mod source;
pub use source::GeometrySourceReturnStep;
#[path = "♻️close/🦀️.rs"]
mod close;

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }

fn receiver_handoff(ready: bool, pending: bool, occupied: bool, closing: bool) -> Result<bool, ValueError> {
    if occupied || closing { return Err(invalid("geometry receiver output slot is closed or occupied")); }
    Ok(ready || pending)
}

fn run_geometry_receiver_effect(
    cx: &mut StepContext<'_>, demand: RetirementDemand, work: u64,
    run: impl FnOnce(&mut NativeDecodeControl<'_>, &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome,
) -> Result<(), OriginalTurnFailure> {
    let invocation = semio_framework_value::ORIGINAL_INVOCATION_WORK;
    if cx.fuel_remaining().saturating_sub(2 * invocation) < work { return Ok(()); }
    let issued = receiving_grant(demand, 1);
    run_nested_native_receiving(cx, issued, work + invocation, |native, _| {
        let before = native.actual_work();
        let turn = native.with_allocated_effect_reported(demand, work, run);
        RetainedWorkPoll::Complete(match turn {
            Ok(Some((outcome, spent))) => RetainedWorkOutcome { result: outcome.result.map_err(NativeReceivingFailure::from), work: spent },
            Ok(None) => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 },
            Err(error) => RetainedWorkOutcome { work: u128::from(native.actual_work().saturating_sub(before)), result: Err(error.into()) },
        })
    })
}

fn receiving_grant(demand: RetirementDemand, maximum_items: usize) -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items,
        maximum_copy_bytes: demand.copy_bytes,
        maximum_capacity_bytes: demand.capacity_bytes,
        maximum_release_bytes: demand.release_bytes,
        maximum_depth: demand.depth,
    }
}

/// 🧳️ Holds the original bytes, their alias and typed receiver until their paid handback.
pub struct GeometryWireOwner {
    source: OriginalSourceOwner<Vec<u8>, Vec<u8>>,
    source_action: Option<source::ProjectionAction>,
    source_reply: Option<source::ProjectionReply>,
    alias: RetainedOwnedProjectionAdmission<Vec<u8>>,
    wire: Option<RetainedOwnedProjection<Vec<u8>>>,
    receiver: Option<OriginalJsonReceiving<GeometryWire>>,
    closing: bool,
}

impl Default for GeometryWireOwner {
    fn default() -> Self { Self { source: OriginalSourceOwner::vacant(), source_action: None, source_reply: None, alias: RetainedOwnedProjectionAdmission::vacant(), wire: None, receiver: None, closing: false } }
}

impl GeometryWireOwner {
    /// 📏️ Quotes capture of the actual owned UTF-8 bytes.
    pub fn capture_demand() -> RetirementDemand { OriginalSourceOwner::<Vec<u8>, Vec<u8>>::capture_demand() }

    /// 📥️ Captures the original byte owner without copying its backing.
    pub fn capture_into<'r>(&mut self, input: &mut Option<Vec<u8>>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, ValueError>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, ValueError>, ValueError> {
        if self.closing || self.wire.is_some() || self.receiver.is_some() { return Err(invalid("geometry capture is not vacant")); }
        if input.as_ref().is_none_or(|value| value.len() > super::codec::MAX_BYTES) { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "geometry input missing or over budget")); }
        self.source.capture_into(input, effect, reply)
    }

    /// 🪪️ Captures staged bytes only under the caller that admitted their exact media owner.
    pub fn capture_media_bytes(&mut self, cx: &mut StepContext<'_>, source: OriginalSourceBinding, input: &mut Option<Vec<u8>>) -> Result<bool, OriginalTurnFailure> {
        if !source.matches(cx) { return Err(invalid("geometry capture changed its original media source").into()); }
        let grant = cx.retained_grant();
        if cx.should_yield() || !retained_clone_grant_admits(grant, Self::capture_demand()) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| {
            let mut answer = None;
            let reply = OriginalEffectReply::borrow(&mut answer)?;
            drop(self.capture_into(input, effect, reply)?);
            answer.ok_or_else(|| invalid("geometry capture reply absent"))?
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(input.is_none())
    }

    /// 🧭️ Lends the actual source for staged admission before any alias exists.
    pub fn source_for_admission(&mut self) -> Result<&mut OriginalSourceOwner<Vec<u8>, Vec<u8>>, ValueError> {
        if self.closing || self.receiver.is_some() || self.wire.is_some() || !self.alias.terminal_is_empty() { return Err(invalid("geometry source is no longer admitting")); }
        Ok(&mut self.source)
    }

    /// 📏️ Quotes binding one immutable alias to the admitted source.
    pub fn alias_demand(&self) -> Result<RetirementDemand, ValueError> { self.alias.demand(self.source.original()?) }

    /// 🪢️ Binds the exact source bytes under the current original action.
    pub fn alias_into<'r>(&mut self, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, ValueError>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, ValueError>, ValueError> {
        if self.closing || self.wire.is_some() || self.receiver.is_some() { return Err(invalid("geometry alias is not vacant")); }
        self.source.authenticate_turn(effect)?;
        self.alias.admit(self.source.original()?, effect, reply)
    }

    /// 🔁️ Recovers an incomplete alias action without repeating it.
    pub fn recover_alias_into<'r>(&mut self, reply: OriginalEffectReply<'r, RetainedCloneStep, ValueError>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, ValueError>, ValueError> { self.alias.recover_admit(reply) }

    /// 📏️ Quotes the alias handoff to the receiver slot.
    pub fn take_alias_demand(&self) -> Result<RetirementDemand, ValueError> { self.alias.take_demand() }

    /// 📤️ Transfers the one retained alias without copying wire bytes.
    pub fn take_alias_into<'r>(&mut self, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, ValueError>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, ValueError>, ValueError> {
        if self.closing || self.receiver.is_some() { return Err(invalid("geometry alias handoff is closed")); }
        self.source.authenticate_turn(effect)?;
        self.alias.take(&mut self.wire, effect, reply)
    }

    /// 🔁️ Recovers an incomplete alias handoff.
    pub fn recover_take_alias_into<'r>(&mut self, reply: OriginalEffectReply<'r, RetainedCloneStep, ValueError>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, ValueError>, ValueError> { self.alias.recover_take(reply) }

    /// 🛬️ Opens the typed JSON receiver under the mounted native ledger and original Work.
    pub fn open_media_receiver(&mut self, cx: &mut StepContext<'_>, source: OriginalSourceBinding, factory: &Arc<dyn ArtifactOwnedValueRetirementFactory<GeometryWire>>) -> Result<bool, OriginalTurnFailure> {
        if !source.matches(cx) || self.closing { return Err(invalid("geometry decoder admission changed its original media source").into()); }
        if self.receiver.is_some() { return Ok(true); }
        if self.wire.is_none() { return Err(invalid("geometry decoder admission requires its original alias").into()); }
        let demand = Self::receiver_demand();
        if cx.should_yield() || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        run_geometry_receiver_effect(cx, demand, 1, |native, effect| self.admit_receiver(factory, native, effect))?;
        Ok(self.receiver.is_some())
    }

    /// 📏️ Quotes the native JSON receiver shell.
    pub fn receiver_demand() -> RetirementDemand {
        let mut demand = OriginalJsonReceiving::<GeometryWire>::constructor_demand();
        demand.copy_bytes += 2 * std::mem::size_of::<Option<RetainedOwnedProjection<Vec<u8>>>>() + std::mem::size_of::<Option<OriginalJsonReceiving<GeometryWire>>>();
        demand
    }

    /// 🛬️ Admits the exact retained alias into the typed native JSON receiver.
    pub fn admit_receiver(&mut self, factory: &Arc<dyn ArtifactOwnedValueRetirementFactory<GeometryWire>>, control: &NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let started = effect.performed_work();
        let result = (|| {
            if self.closing || self.receiver.is_some() || self.wire.is_none() { return Err(invalid("geometry receiver admission slots changed")); }
            self.source.authenticate_turn(effect)?;
            if effect.work_source_turn() != Some(control.source_witness()?.identity()) { return Err(invalid("geometry receiver changed its original source")); }
            let grant = effect.grant();
            if !retained_clone_grant_admits(grant, Self::receiver_demand()) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "geometry receiver admission exceeded work")); }
            let wire = self.wire.take().expect("wire checked");
            match OriginalJsonReceiving::admit(wire, factory, b"", |value: &GeometryWire| value as &dyn ArtifactCanonicalJsonTree, JsonInputPolicy::WellFormed, control, grant) {
                Ok((receiver, mut progress)) => {
                    self.receiver = Some(receiver);
                    progress.copied_bytes = Self::receiver_demand().copy_bytes;
                    Ok(RetainedCloneStep::Complete(progress))
                }
                Err((error, wire)) => { self.wire = Some(wire); Err(error) }
            }
        })();
        RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(started) }
    }

    /// 🛬️ Drives one decoder turn using the actual original native Source witness.
    fn receive(&mut self, control: &mut NativeDecodeControl<'_>, body: usize, work: u64, grant: RetainedCloneGrant) -> RetainedWorkPoll<RetainedCloneStep, NativeReceivingFailure> {
        let Some(receiver) = self.receiver.as_mut() else { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid("geometry receiver absent").into()), work: 0 }); };
        let witness = match control.source_witness() { Ok(witness) => witness, Err(error) => return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }) };
        receiver.advance(control, witness, body, work, grant)
    }

    /// 🛬️ Advances decoding or its paid owned handoff without switching back into parsing.
    pub fn advance_receiver(&mut self, cx: &mut StepContext<'_>, body: usize, output: &mut Option<GeometryWire>) -> Result<(), OriginalTurnFailure> {
        let receiver = self.receiver.as_ref().ok_or_else(|| invalid("geometry receiver absent"))?;
        let handoff = receiver_handoff(receiver.ready(), receiver.owned_handoff_pending(), output.is_some(), self.closing)?;
        let invocation = semio_framework_value::ORIGINAL_INVOCATION_WORK;
        let ceiling = cx.fuel_remaining().saturating_sub(if handoff { 2 * invocation } else { invocation });
        if cx.should_yield() || ceiling == 0 { return Ok(()); }
        let (demand, work, items) = if handoff {
            (receiver.take_owned_demands(body)?, receiver.take_owned_work_demand(body, ceiling)?, 1)
        } else {
            (receiver.demands(body)?, ceiling, receiver.minimum_advance_items(body, ceiling)?)
        };
        let available = cx.retained_grant();
        if work > ceiling || available.maximum_items < items || !retained_clone_grant_admits(available, demand) { return Ok(()); }
        if handoff {
            return run_geometry_receiver_effect(cx, demand, work, |native, effect| self.take_into(output, native, body, effect));
        }
        let issued = receiving_grant(demand, available.maximum_items);
        run_nested_native_receiving(cx, issued, work, |native, offered| self.receive(native, body, work, offered))
    }

    /// 🛟️ Loans the original native recovery frame to the source-owning host.
    pub fn pending_receiver_recovery(&mut self) -> Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>> {
        self.receiver.as_mut()?.pending_receiving_recovery()
    }

    /// 🚑️ Settles a refused native callback before closing its receiving owner.
    pub fn recover_receiver(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let receiver = self.receiver.as_mut().ok_or_else(|| invalid("geometry receiver absent"))?;
        let Some(demand) = receiver.pending_receiving_demand() else { return Ok(true); };
        if !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        recover_nested_receiving(cx, |native| RetainedWorkPoll::Complete(receiver.finish_receiving_recovery(native)))?;
        Ok(receiver.pending_receiving_demand().is_none())
    }

    /// 🎁️ Transfers the typed wire under the receiver's original effect.
    fn take_into(&mut self, output: &mut Option<GeometryWire>, control: &mut NativeDecodeControl<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let witness = match control.source_witness() { Ok(witness) => witness, Err(error) => return RetainedWorkOutcome { result: Err(error), work: 0 } };
        if effect.work_source_turn() != Some(witness.identity()) { return RetainedWorkOutcome { result: Err(invalid("geometry handoff changed its original source")), work: 0 }; }
        match self.receiver.as_mut() { Some(receiver) => receiver.take_owned_into(output, control, body, effect), None => RetainedWorkOutcome { result: Err(invalid("geometry receiver absent")), work: 0 } }
    }

    /// ♻️ Starts cancellation or ordinary receiver closure.
    pub fn begin_close(&mut self) { self.closing = true; if let Some(receiver) = self.receiver.as_mut() { receiver.begin_close(); } }

    /// 📏️ Quotes the receiver's next original retirement step.
    pub fn receiver_close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.receiver.as_ref().ok_or_else(|| invalid("geometry receiver absent"))?.close_demands(body) }

    /// ♻️ Retires one receiver frontier, preserving its original failure owner.
    pub fn close_receiver_step(&mut self, control: &mut dyn OriginalRetirementControl, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        match self.receiver.as_mut() { Some(receiver) => receiver.close_step(control, effect), None => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid("geometry receiver absent").into()), work: 0 }) }
    }

    /// 🧹️ Removes the closed shell only under a funded original effect.
    pub fn clear_receiver(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let started = effect.performed_work();
        let result = (|| {
            if self.receiver.as_ref().is_none_or(|receiver| !receiver.terminal_is_empty()) { return Err(invalid("geometry receiver shell is not empty")); }
            self.source.authenticate_turn(effect)?;
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<OriginalJsonReceiving<GeometryWire>>>(), depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "geometry receiver shell close exceeded work")); }
            self.receiver = None;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(started) }
    }

    /// 🔐️ Ensures aliases are closed before preparing the original byte owner for return.
    pub fn source_for_return(&mut self) -> Result<&mut OriginalSourceOwner<Vec<u8>, Vec<u8>>, ValueError> {
        if !self.closing || self.receiver.is_some() || self.wire.is_some() || !self.alias.terminal_is_empty() || self.source_action.is_some() || self.source_reply.is_some() { return Err(invalid("geometry aliases or Source replies remain live")); }
        Ok(&mut self.source)
    }

    /// 👁️ Lends an untransferred alias for its existing original retirement protocol.
    pub fn wire_for_close(&mut self) -> Option<&mut RetainedOwnedProjection<Vec<u8>>> { if self.closing { self.wire.as_mut() } else { None } }

    /// 🧹️ Removes an untransferred alias only after its original retirement completed.
    pub fn clear_wire(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let started = effect.performed_work();
        let result = (|| {
            if !self.closing || self.wire.as_ref().is_none_or(|wire| !wire.terminal_is_empty()) { return Err(invalid("geometry wire shell is not empty")); }
            self.source.authenticate_turn(effect)?;
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<RetainedOwnedProjection<Vec<u8>>>>(), depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "geometry wire shell close exceeded work")); }
            self.wire = None;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(started) }
    }

    /// 👁️ Lends an unfinished alias admission for its existing original retirement protocol.
    pub fn alias_for_close(&mut self) -> Option<(&mut RetainedOwnedProjectionAdmission<Vec<u8>>, semio_framework_value::RetainedCloneRef<'_, Vec<u8>>)> {
        if !self.closing || self.alias.terminal_is_empty() { return None; }
        Some((&mut self.alias, self.source.original().ok()?))
    }

    /// ✅️ Reports the owner only after its original bytes have been handed back.
    pub fn terminal_is_empty(&self) -> bool { self.source.terminal_is_empty() && self.source_action.is_none() && self.source_reply.is_none() && self.alias.terminal_is_empty() && self.wire.is_none() && self.receiver.is_none() }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
