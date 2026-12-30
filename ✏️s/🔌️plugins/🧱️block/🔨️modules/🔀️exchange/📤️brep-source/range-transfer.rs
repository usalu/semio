use semio_framework::Fault;
use semio_framework_job::{close_original_effect_step, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_plugin::host::{Host, RetainedOriginalHost, requests::SharedRequestReceiver};
pub(super) use semio_plugin::host::CurrentByteRangeRequest;

type Reply = Result<Vec<u8>, Fault>;
#[derive(Default)]
pub(super) struct RangeTransfer { receiver: Option<SharedRequestReceiver>, wake: Option<std::task::Waker>, reply: Option<Reply>, retiring: Option<ControlledRetirement<Reply>>, attempts: u8 }
impl RangeTransfer {
    pub fn is_idle(&self) -> bool { self.receiver.is_none() && self.wake.is_none() && self.reply.is_none() && self.retiring.is_none() }
    pub fn reply(&self) -> Option<Result<&[u8], &Fault>> { self.reply.as_ref().map(|r| r.as_ref().map(Vec::as_slice)) }
    pub fn send_demand(request: &CurrentByteRangeRequest) -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Option<SharedRequestReceiver>>() + std::mem::size_of::<Option<std::task::Waker>>() + std::mem::size_of::<Option<CurrentByteRangeRequest>>() + std::mem::size_of::<u8>(), capacity_bytes: SharedRequestReceiver::admission_capacity_bytes(), release_bytes: request.url.capacity(), depth: 1, ..Default::default() }
    }
    pub fn send(&mut self, host: &Host, request: &mut Option<CurrentByteRangeRequest>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.is_idle() { return Err(ValueError::invariant("range transfer is busy").into()); }
        let owned = request.as_ref().ok_or_else(|| ValueError::invariant("range request missing"))?;
        let demand = Self::send_demand(owned);
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let wake = std::task::Waker::noop().clone();
        let admitted = host.retained_original_host().current_byte_range_retained(request, wake.clone());
        let Some(receiver) = admitted else {
            let retry = fixed(std::mem::size_of::<u8>());
            spend(cx, retry)?;
            self.attempts = self.attempts.saturating_add(1);
            if self.attempts >= 64 { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "current byte range admission remained unavailable").into()); }
            return Ok(false);
        };
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, released_bytes: demand.release_bytes })?;
        cx.consume_fuel(1);
        self.receiver = Some(receiver);
        self.wake = Some(wake);
        self.attempts = 0;
        Ok(true)
    }
    pub fn take_fault(&mut self, cx: &mut StepContext<'_>) -> Result<Option<Fault>, OriginalTurnFailure> {
        if !matches!(self.reply, Some(Err(_))) { return Ok(None); }
        let demand = fixed(std::mem::size_of::<Option<Reply>>());
        if cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(None); }
        spend(cx, demand)?;
        let Some(Err(fault)) = self.reply.take() else { unreachable!() };
        Ok(Some(fault))
    }
    pub fn settle(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.reply.is_none() {
            let Some(receiver) = self.receiver.as_mut() else { return Ok(false) };
            self.reply = receiver.take_original(cx)?;
            if self.reply.is_none() && receiver.is_disconnected() { return Err(ValueError::invariant("range reply disconnected").into()); }
            return Ok(false);
        }
        self.close_receiver(cx)?;
        Ok(self.receiver.is_none())
    }
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.receiver.as_ref().is_some_and(SharedRequestReceiver::is_pending) { return Ok(RetainedOriginalHost::cancel_current_byte_range_demand()); }
        if let Some(receiver) = self.receiver.as_ref() {
            return if receiver.terminal_is_empty() { Ok(fixed(std::mem::size_of::<Option<SharedRequestReceiver>>() + std::mem::size_of::<Option<std::task::Waker>>())) } else { receiver.close_demands(body) };
        }
        if let Some(retiring) = self.retiring.as_ref() {
            return if retiring.terminal_is_empty() { Ok(fixed(std::mem::size_of::<Option<ControlledRetirement<Reply>>>())) } else { retiring.next_demand(body) };
        }
        if self.reply.is_some() { return Ok(fixed(std::mem::size_of::<Option<Reply>>() + std::mem::size_of::<Option<ControlledRetirement<Reply>>>())); }
        Ok(Default::default())
    }
    pub fn close(&mut self, host: &Host, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.receiver.as_ref().is_some_and(SharedRequestReceiver::is_pending) {
            let demand = self.close_demand(0)?;
            if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(false); }
            let owner = host.retained_original_host(); let wake = self.wake.as_ref().ok_or_else(|| ValueError::invariant("range wake missing"))?;
            let receiver = self.receiver.as_mut().unwrap();
            close_original_effect_step(cx, demand, |effect| {
                let result = owner.cancel_original_receiver(receiver, wake, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            })?;
            return Ok(false);
        }
        if self.receiver.is_some() { self.close_receiver(cx)?; return Ok(self.is_idle()); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(self.is_idle()); }
        if let Some(retiring) = self.retiring.as_mut() {
            if retiring.terminal_is_empty() { self.retiring = None; spend(cx, demand)?; }
            else { close_original_effect_step(cx, demand, |effect| retiring.step(body, effect))?; }
        } else if let Some(reply) = self.reply.take() { self.retiring = Some(ControlledRetirement::retain(reply)); spend(cx, demand)?; }
        Ok(self.is_idle())
    }
    fn close_receiver(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let body = cx.retained_grant().maximum_copy_bytes;
        let Some(receiver) = self.receiver.as_mut() else { return Ok(()) };
        let demand = if receiver.terminal_is_empty() { fixed(std::mem::size_of::<Option<SharedRequestReceiver>>() + std::mem::size_of::<Option<std::task::Waker>>()) } else { receiver.close_demands(body)? };
        if cx.retirement_should_yield() || !cx.retained_work_can_enter(demand) { return Ok(()); }
        if receiver.terminal_is_empty() { self.receiver = None; self.wake = None; return spend(cx, demand); }
        close_original_effect_step(cx, demand, |effect| {
            let result = receiver.close_step(effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        })?;
        Ok(())
    }
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn spend(cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<(), OriginalTurnFailure> {
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; cx.consume_fuel(1); Ok(())
}
