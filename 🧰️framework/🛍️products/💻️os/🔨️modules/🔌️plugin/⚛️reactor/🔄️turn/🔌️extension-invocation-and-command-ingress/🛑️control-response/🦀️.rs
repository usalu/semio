//! 📦️ Original Source custody for a frozen control-response frame.
use super::{instance_lifetime, reactor_close_fault, ReactorTurnState};
use semio_framework::kernel::{Effect, MessageEndpoint, PluginInstanceId};
use semio_framework_actor::typed_operation_page::witness_abandon as wire;
use semio_framework_actor::typed_operation_page::witness_ack as ack_wire;
use semio_framework_job::{OriginalConstructionAdmission,OriginalConstructionDemand,OriginalTurnFailure, StepContext};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin_commit_witness::commit_witness_control_frame::ControlFrameReceiver;
use semio_plugin_commit_witness::commit_witness_control_response::{ControlAction, ControlResponse, ControlStatus};
use std::{mem::size_of, pin::Pin};
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

type Frame = ControlFrameReceiver<{ ack_wire::WITNESS_ACK_BYTES }>;
const _: [(); wire::RESPONSE_BYTES] = [(); wire::SETTLED_BYTES];
fn bounded_capacity(existing: usize, added: usize, maximum: usize) -> Option<usize> {
    existing.checked_add(added).filter(|total| *total <= maximum)
}
pub(super) struct ControlFrameHome {
    owner: Option<Frame>,
    allocation: Option<OriginalConstructionAdmission>,
    candidate: Option<Vec<u8>>,
    candidate_close: Option<ControlledRetirement<Vec<u8>>>,
    allocation_settled: bool,
    target: Option<String>,
    publication: Option<Effect>,
    refused: Option<ControlledRetirement<(String, Vec<u8>)>>,
    closing: bool,
}
impl ControlFrameHome {
    pub(super) const fn new() -> Self {
        Self { owner: None, allocation: None, candidate: None, candidate_close: None, allocation_settled: false, target: None, publication: None, refused: None, closing: false }
    }
    pub(super) fn empty(&self) -> bool {
        self.owner.is_none() && self.allocation.is_none() && self.candidate.is_none() && self.candidate_close.is_none() && !self.allocation_settled && self.target.is_none() && self.publication.is_none() && self.refused.is_none() && !self.closing
    }
}
impl Drop for ControlFrameHome {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.empty(), "control frame home reached Drop before paid retirement")
    }
}

impl ReactorTurnState {
    /// 🎟️ Captures only the slot's frozen exact response, after paying its inline frame quote.
    pub fn prepare_control_frame(self: Pin<&Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if cx.should_yield() || cx.fuel_remaining() == 0 {
            return Ok(false);
        }
        let slot = self.control_response()?;
        let Some(response) = slot.pending() else { return Ok(false) };
        if !slot.needs_offer() {
            return Ok(false);
        }
        let mut home = self.get_ref().control_frame.try_borrow_mut().map_err(|_| reactor_close_fault("control frame authority is busy"))?;
        if !home.empty() {
            return Ok(false);
        }
        let parent = size_of::<Option<Frame>>() + ack_wire::WITNESS_ACK_BYTES;
        let demand = Frame::capture_demand();
        let quoted = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes + parent, ..Default::default() };
        let grant = cx.retained_grant();
        if grant.maximum_depth == 0 || !quoted.fits(grant) {
            return Ok(false);
        }
        cx.retained_progress().checked_add(quoted)?;
        let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - parent, ..grant };
        let captured = if let ControlAction::Page(token) = response.key.action {
            if token.receiver != response.key.receiver || token.operation != response.key.operation { return Err(reactor_close_fault("witness ACK token changed owner").into()) }
            let outcome = match response.status { ControlStatus::Ready => ack_wire::WitnessAckOutcome::Applied, ControlStatus::Rejected => ack_wire::WitnessAckOutcome::Refused, _ => return Err(reactor_close_fault("witness ACK result is not terminal").into()) };
            let frame = ack_wire::WitnessAckFrame { phase: if slot.accepted(){ack_wire::WitnessAckPhase::Settled}else{ack_wire::WitnessAckPhase::Result}, outcome: Some(outcome), token: semio_framework_actor::typed_operation_page::TypedOperationResultToken { receiver: token.receiver, operation: token.operation, generation: token.generation, sequence: token.sequence, attempt: token.attempt }, admission_generation: response.key.admission_generation, request_id: response.key.request_id }.encode().ok_or_else(||reactor_close_fault("invalid witness ACK frame"))?;
            Frame::capture_slice(&frame, child)
        } else {
            let action = match response.key.action { ControlAction::Request => wire::WitnessAbandonAction::Request, ControlAction::Poll => wire::WitnessAbandonAction::Poll, ControlAction::Ack => wire::WitnessAbandonAction::Ack, ControlAction::Page(_) => unreachable!() };
            let status = match response.status { ControlStatus::Rejected => wire::WitnessAbandonStatus::Rejected, ControlStatus::Retry => wire::WitnessAbandonStatus::Retry, ControlStatus::Pending => wire::WitnessAbandonStatus::Pending, ControlStatus::Ready => wire::WitnessAbandonStatus::Ready, ControlStatus::Acknowledged => wire::WitnessAbandonStatus::Acknowledged };
            let key = wire::WitnessAbandonKey { receiver: response.key.receiver, operation: response.key.operation, admission_generation: response.key.admission_generation, request_id: response.key.request_id };
            let frame = if slot.accepted() { wire::encode_settled(status, action, key) } else { wire::encode_response(status, action, key) };
            Frame::capture_slice(&frame, child)
        };
        let Some((owner, mut progress)) = captured else { return Ok(false) };
        home.owner = Some(owner);
        progress.copied_bytes += parent;
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        Ok(true)
    }
    /// 🪜️ Advances the original frame receiver under the caller's paid Source.
    pub fn advance_control_frame(self: Pin<&Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.advance_control_frame_with_allocator(cx,|length|{let mut bytes=Vec::new();bytes.try_reserve_exact(length).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"control frame allocation failed"))?;Ok(bytes)})
    }
    fn advance_control_frame_with_allocator(self:Pin<&Self>,cx:&mut StepContext<'_>,allocate:impl FnOnce(usize)->Result<Vec<u8>,ValueError>)->Result<bool,OriginalTurnFailure>{
        let mut home = self.get_ref().control_frame.try_borrow_mut().map_err(|_| reactor_close_fault("control frame authority is busy"))?;
        if home.closing {
            return Ok(false);
        }
        let Some(length)=home.owner.as_ref().and_then(Frame::allocation_needed)else{
            let Some(owner)=home.owner.as_mut()else{return Ok(false)};
            if owner.ready(){return Ok(true)}let grant=cx.retained_grant();
            let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|owner.advance(effect))?else{return Ok(false)};
            cx.consume_work(work);let step=result?;cx.consume_retained(step.progress())?;return Ok(owner.ready())
        };
        if home.allocation.is_none()&&!home.allocation_settled{
            let demand=RetirementDemand{copy_bytes:size_of::<Option<OriginalConstructionAdmission>>(),depth:1,..Default::default()};
            cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{home.allocation=Some(OriginalConstructionAdmission::default());RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}})?;Ok(())})?;return Ok(false)
        }
        if !home.allocation_settled {
            let ControlFrameHome{allocation,candidate,..}=&mut *home;
            let admission=allocation.as_mut().expect("retained frame allocation");
            let demand=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:length,release_bytes:0,depth:1};
            let done=semio_framework_job::admit_original_construction_settled(cx,admission,candidate,demand,1,|_,actual|{
                let result=allocate(length).map(|bytes|{let capacity=bytes.capacity();*actual=Some(capacity);(bytes,RetainedCloneProgress{copied_items:1,retained_capacity_bytes:capacity,..Default::default()})});RetainedWorkOutcome{work:1,result}
            })?;
            if done{let demand=RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()};cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{home.allocation_settled=true;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}})?;Ok(())})?;}
            return Ok(false)
        }
        if home.allocation.as_ref().is_some_and(|owner|!owner.terminal_is_empty()) {home.allocation.as_mut().unwrap().retire_step(cx)?;return Ok(false)}
        if home.allocation.is_some(){let demand=RetirementDemand{copy_bytes:size_of::<Option<OriginalConstructionAdmission>>(),depth:1,..Default::default()};cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{home.allocation=None;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}})?;Ok(())})?;return Ok(false)}
        if cx.should_yield()||cx.is_cancelled()||cx.fuel_remaining()==0{return Ok(false)}let grant=cx.retained_grant();let parent=size_of::<bool>();let demand=home.owner.as_ref().expect("retained frame").install_backing_demand();let copy=demand.copy_bytes.checked_add(parent).ok_or_else(||reactor_close_fault("frame handoff quote overflows"))?;let quoted=RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()};if grant.maximum_depth<demand.depth||!quoted.fits(grant){return Ok(false)}cx.retained_progress().checked_add(quoted)?;let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-parent,..grant};
        let ControlFrameHome{owner,candidate,allocation_settled,..}=&mut *home;
        let step=owner.as_mut().expect("retained frame").install_backing(candidate,child)?;let mut progress=step.progress();
        if matches!(step,RetainedCloneStep::Complete(_)){*allocation_settled=false;progress.copied_bytes+=parent}
        cx.consume_retained(progress)?;if progress.copied_items!=0{cx.consume_fuel(1)}Ok(owner.as_ref().is_some_and(Frame::ready))
    }
    #[cfg(test)]
    fn control_frame_candidate_capacity(self:Pin<&Self>)->Result<Option<usize>,OriginalTurnFailure>{Ok(self.get_ref().control_frame.try_borrow().map_err(|_|reactor_close_fault("control frame authority is busy"))?.candidate.as_ref().map(Vec::capacity))}
    /// 📤️ Transfers a complete frame as a funded Shell effect while retaining its exact outcome for acceptance.
    pub fn publish_control_frame(self: Pin<&Self>, effects: &mut Vec<Effect>, maximum: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.publish_control_frame_using(effects, maximum, cx, |target, bytes| target.try_reserve_exact(bytes))
    }
    fn publish_control_frame_using(
        self: Pin<&Self>,
        effects: &mut Vec<Effect>,
        maximum: usize,
        cx: &mut StepContext<'_>,
        reserve_target: impl FnOnce(&mut String, usize) -> Result<(), std::collections::TryReserveError>,
    ) -> Result<bool, OriginalTurnFailure> {
        if cx.should_yield() || cx.fuel_remaining() < 2 || effects.len() >= maximum {
            return Ok(false);
        }
        let mut slot = self.control_response()?;
        let Some(response) = slot.pending() else { return Ok(false) };
        if !slot.needs_offer() {
            return Ok(false);
        }
        let mut home = self.get_ref().control_frame.try_borrow_mut().map_err(|_| reactor_close_fault("control frame authority is busy"))?;
        if home.closing || home.target.is_some() || home.publication.is_some() || home.refused.is_some() {
            return Ok(false);
        }
        let Some(owner) = home.owner.as_ref() else { return Ok(false) };
        if !owner.ready() {
            return Ok(false);
        }
        let mut digits = [0u8; 10];
        let mut number = response.key.receiver;
        let mut start = digits.len();
        loop {
            start -= 1;
            digits[start] = b'0' + (number % 10) as u8;
            number /= 10;
            if number == 0 {
                break;
            }
        }
        let name = &digits[start..];
        let capacity = if effects.len() == effects.capacity() {
            effects.len().checked_add(1).and_then(|n| n.checked_mul(size_of::<Effect>())).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "control effect capacity quote overflows"))?
        } else {
            0
        };
        let relocation = if capacity > 0 { effects.len().checked_mul(size_of::<Effect>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "control effect relocation quote overflows"))? } else { 0 };
        let parent = relocation
            .checked_add(name.len())
            .and_then(|n| n.checked_add(size_of::<Effect>()))
            .and_then(|n| n.checked_add(size_of::<Option<Effect>>() * 2))
            .and_then(|n| n.checked_add(size_of::<Option<Frame>>()))
            .and_then(|n| n.checked_add(2 * size_of::<Option<String>>() + size_of::<String>()))
            .ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "control effect parent quote overflows"))?;
        let target_copy = relocation.checked_add(name.len()).and_then(|n| n.checked_add(size_of::<Option<String>>())).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "control target copy quote overflows"))?;
        let take = owner.take_demand();
        let offer = slot.offer_demands();
        let copy = parent.checked_add(take.copy_bytes).and_then(|n| n.checked_add(offer.copy_bytes)).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "control effect copy quote overflows"))?;
        let old_capacity = if capacity > 0 { effects.capacity().checked_mul(size_of::<Effect>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "control effect old capacity overflows"))? } else { 0 };
        let grant = cx.retained_grant();
        let capacity_quote = capacity.checked_add(name.len()).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "control effect capacity quote overflows"))?;
        let quoted = RetainedCloneProgress { copied_items: 2, copied_bytes: copy, retained_capacity_bytes: capacity_quote, released_bytes: old_capacity, ..Default::default() };
        if grant.maximum_depth == 0 || !quoted.fits(grant) {
            return Ok(false);
        }
        cx.retained_progress().checked_add(quoted)?;
        let mut retained = 0;
        let mut released = 0;
        if capacity > 0 {
            effects.try_reserve_exact(1).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "control effect destination allocation failed"))?;
            retained = effects.capacity().checked_mul(size_of::<Effect>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "control effect actual capacity overflows"))?;
            released += old_capacity
        }
        if retained > grant.maximum_capacity_bytes || released > grant.maximum_release_bytes {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "control effect actual allocation exceeds its grant")
                .with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: relocation, retained_capacity_bytes: retained, released_bytes: released })
                .into());
        }
        let mut target = String::new();
        if reserve_target(&mut target, name.len()).is_err() {
            return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "control effect target allocation failed")
                .with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: relocation, retained_capacity_bytes: retained, released_bytes: released })
                .into());
        }
        target.push_str(std::str::from_utf8(name).expect("decimal receiver"));
        let target_capacity = target.capacity();
        home.target = Some(target);
        let actual = retained.checked_add(target_capacity).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "control effect actual capacity overflows"))?;
        if bounded_capacity(retained, target_capacity, grant.maximum_capacity_bytes).is_none() {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "control target actual allocation exceeds its grant")
                .with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: target_copy, retained_capacity_bytes: actual, released_bytes: released })
                .into());
        }
        retained = actual;
        let child = RetainedCloneGrant {
            maximum_items: grant.maximum_items.checked_sub(1).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "control effect item grant underflows"))?,
            maximum_copy_bytes: grant.maximum_copy_bytes.checked_sub(parent).and_then(|n| n.checked_sub(offer.copy_bytes)).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "control effect copy grant underflows"))?,
            maximum_capacity_bytes: grant.maximum_capacity_bytes.checked_sub(retained).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "control effect capacity grant underflows"))?,
            maximum_release_bytes: grant.maximum_release_bytes.checked_sub(released).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "control effect release grant underflows"))?,
            ..grant
        };
        let Some((payload, _taken)) = home.owner.as_mut().expect("control frame owner").take_wire(child)? else { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "funded control frame transfer was refused").into()) };
        home.owner = None;
        let target = home.target.take().expect("funded control target owner");
        home.publication = Some(Effect::SendMessage { target: MessageEndpoint::Shell { instance: PluginInstanceId(target) }, payload , origin: None });
        let progress = RetainedCloneProgress { copied_items: 2, copied_bytes: copy, retained_capacity_bytes: retained, released_bytes: released, ..Default::default() };
        cx.consume_retained(progress)?;
        let marked = slot.mark_offered(response, RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: offer.copy_bytes, ..grant });
        if !matches!(marked, RetainedCloneStep::Complete(_)) {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "control response offer authority changed").into());
        }
        effects.push(home.publication.take().expect("control effect owner"));
        cx.consume_fuel(2);
        Ok(true)
    }
    /// 🔭️ Checks the exact live exchange and that no replay payload is still owned.
    pub fn can_accept_control_response(self: Pin<&Self>, response: ControlResponse, key: instance_lifetime::NativeCloseKey) -> Result<bool, OriginalTurnFailure> {
        let slot = self.control_response()?;
        if slot.pending() != Some(response) || !slot.offered() {
            return Ok(false);
        }
        let close = self.get_ref().control_close_key.try_borrow().map_err(|_| reactor_close_fault("control close authority is busy"))?;
        if *close != Some(key) {
            return Ok(false);
        }
        let home = self.get_ref().control_frame.try_borrow().map_err(|_| reactor_close_fault("control frame authority is busy"))?;
        Ok(home.empty())
    }
    /// ✅️ Marks the exact accepted outcome under the original Source, preserving its retry owner.
    pub fn accept_control_response(self: Pin<&Self>, response: ControlResponse, key: instance_lifetime::NativeCloseKey, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.can_accept_control_response(response, key)? {
            return Ok(false);
        }
        let mut slot = self.control_response()?;
        let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
        let mut accepted = false;
        cx.with_original_retirement(|cx| {
            semio_framework_job::close_original_retained_step(cx, demand, |grant| {
                let step = slot.accept(response, grant);
                let progress = step.progress();
                if matches!(step, RetainedCloneStep::Complete(_)) {
                    accepted = true
                }
                RetainedWorkOutcome { work: u128::from(progress.copied_items != 0), result: Ok(RetainedCloneStep::Progress(progress)) }
            })?;
            Ok(())
        })?;
        Ok(accepted)
    }
    /// 🔁️ Admits exact retransmission of an already offered settled confirmation.
    pub fn replay_settled_control(self: Pin<&Self>, response: ControlResponse, key: instance_lifetime::NativeCloseKey, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.can_accept_control_response(response, key)? || cx.should_yield() || cx.fuel_remaining() == 0 {
            return Ok(false);
        }
        let mut slot = self.control_response()?;
        let demand = slot.offer_demands();
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        let grant = cx.retained_grant();
        if grant.maximum_depth == 0 || !progress.fits(grant) {
            return Ok(false);
        }
        cx.retained_progress().checked_add(progress)?;
        let step = slot.replay_settled(response, grant);
        let progress = step.progress();
        cx.consume_retained(progress)?;
        if progress.copied_items != 0 {
            cx.consume_fuel(1)
        }
        Ok(matches!(step, RetainedCloneStep::Complete(_)))
    }
    /// ♻️ Marks the exact settled scalar exchange for paid final release.
    pub fn request_control_release(self: Pin<&Self>, response: ControlResponse, key: instance_lifetime::NativeCloseKey, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.can_accept_control_response(response, key)? {
            return Ok(false);
        }
        let mut slot = self.control_response()?;
        let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
        let mut requested = false;
        cx.with_original_retirement(|cx| {
            semio_framework_job::close_original_retained_step(cx, demand, |grant| {
                let step = slot.request_release(response, grant);
                let progress = step.progress();
                if matches!(step, RetainedCloneStep::Complete(_)) {
                    requested = true
                }
                RetainedWorkOutcome { work: u128::from(progress.copied_items != 0), result: Ok(RetainedCloneStep::Progress(progress)) }
            })?;
            Ok(())
        })?;
        Ok(requested)
    }
    /// ♻️ Closes the partial receiving owner before retiring its frozen response.
    pub(super) fn close_control_frame(self: Pin<&Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let mut home = self.get_ref().control_frame.try_borrow_mut().map_err(|_| reactor_close_fault("control frame authority is busy"))?;
        if home.empty() {
            return Ok(true);
        }
        if !home.closing {
            let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
            cx.with_original_retirement(|cx| {
                semio_framework_job::close_original_retained_step(cx, demand, |_| {
                    if let Some(owner) = home.owner.as_mut() {
                        owner.begin_close()
                    }
                    home.closing = true;
                    RetainedWorkOutcome { work: 1, result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) }
                })?;
                Ok(())
            })?;
            return Ok(false);
        }
        if let Some(owner)=home.allocation.as_mut(){
            if !owner.terminal_is_empty(){cx.with_original_retirement(|cx|owner.retire_interrupted_step(cx).map(|_|()))?;return Ok(false)}
            let demand=RetirementDemand{copy_bytes:size_of::<Option<OriginalConstructionAdmission>>(),depth:1,..Default::default()};cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{home.allocation=None;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}})?;Ok(())})?;return Ok(false)
        }
        if home.candidate.is_some(){
            let demand=RetirementDemand{copy_bytes:size_of::<Option<Vec<u8>>>()+size_of::<Option<ControlledRetirement<Vec<u8>>>>()+size_of::<Vec<u8>>(),depth:1,..Default::default()};
            cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{let candidate=home.candidate.take().expect("retained frame candidate");home.candidate_close=Some(ControlledRetirement::retain(candidate));RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}})?;Ok(())})?;return Ok(false)
        }
        if let Some(owner)=home.candidate_close.as_mut(){
            if !owner.terminal_is_empty(){let demand=owner.next_demand(cx.retained_grant().maximum_copy_bytes)?;cx.with_original_retirement(|cx|semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(effect.grant().maximum_copy_bytes,effect)).map(|_|()))?;return Ok(false)}
            let demand=RetirementDemand{copy_bytes:size_of::<Option<ControlledRetirement<Vec<u8>>>>(),depth:1,..Default::default()};cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{home.candidate_close=None;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}})?;Ok(())})?;return Ok(false)
        }
        if home.allocation_settled{let demand=RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()};cx.with_original_retirement(|cx|{semio_framework_job::close_original_retained_step(cx,demand,|_|{home.allocation_settled=false;RetainedWorkOutcome{work:1,result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}})?;Ok(())})?;return Ok(false)}
        if home.publication.is_some() {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<Effect>>() + size_of::<Option<ControlledRetirement<(String, Vec<u8>)>>>() + size_of::<(String, Vec<u8>)>(), depth: 1, ..Default::default() };
            cx.with_original_retirement(|cx| {
                semio_framework_job::close_original_retained_step(cx, demand, |_| {
                    let Effect::SendMessage { target: MessageEndpoint::Shell { instance }, payload , .. } = home.publication.take().expect("control effect owner") else { unreachable!("control response targets Shell") };
                    home.refused = Some(ControlledRetirement::retain((instance.0, payload)));
                    RetainedWorkOutcome { work: 1, result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) }
                })?;
                Ok(())
            })?;
            return Ok(false);
        }
        if home.target.is_some() {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<String>>() + size_of::<Option<ControlledRetirement<(String, Vec<u8>)>>>() + size_of::<(String, Vec<u8>)>(), depth: 1, ..Default::default() };
            cx.with_original_retirement(|cx| {
                semio_framework_job::close_original_retained_step(cx, demand, |_| {
                    let target = home.target.take().expect("control target owner");
                    home.refused = Some(ControlledRetirement::retain((target, Vec::new())));
                    RetainedWorkOutcome { work: 1, result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) }
                })?;
                Ok(())
            })?;
            return Ok(false);
        }
        if let Some(owner) = home.refused.as_mut() {
            if !owner.terminal_is_empty() {
                let demand = owner.next_demand(cx.retained_grant().maximum_copy_bytes)?;
                cx.with_original_retirement(|cx| semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(effect.grant().maximum_copy_bytes, effect)).map(|_| ()))?;
                return Ok(false);
            }
            let demand = RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<(String, Vec<u8>)>>>(), depth: 1, ..Default::default() };
            cx.with_original_retirement(|cx| {
                semio_framework_job::close_original_retained_step(cx, demand, |_| {
                    home.refused = None;
                    RetainedWorkOutcome { work: 1, result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) }
                })?;
                Ok(())
            })?;
            return Ok(false);
        }
        if home.owner.as_ref().is_some_and(Frame::terminal_is_empty) {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<Frame>>(), depth: 1, ..Default::default() };
            cx.with_original_retirement(|cx| {
                semio_framework_job::close_original_retained_step(cx, demand, |_| {
                    home.owner = None;
                    RetainedWorkOutcome { work: 1, result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) }
                })?;
                Ok(())
            })?;
            return Ok(false);
        }
        if let Some(owner) = home.owner.as_mut() {
            let demand = owner.close_demand(cx.retained_grant().maximum_copy_bytes)?;
            cx.with_original_retirement(|cx| {
                semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                    let result = owner.close_step(effect);
                    let work = effect.performed_work().max(u128::from(result.as_ref().is_ok_and(|step| step.progress() != Default::default())));
                    RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work })
                })
                .map(|_| ())
            })?;
            return Ok(false);
        }
        let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
        cx.with_original_retirement(|cx| {
            semio_framework_job::close_original_retained_step(cx, demand, |_| {
                home.closing = false;
                RetainedWorkOutcome { work: 1, result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) }
            })?;
            Ok(())
        })?;
        Ok(home.empty())
    }
}
