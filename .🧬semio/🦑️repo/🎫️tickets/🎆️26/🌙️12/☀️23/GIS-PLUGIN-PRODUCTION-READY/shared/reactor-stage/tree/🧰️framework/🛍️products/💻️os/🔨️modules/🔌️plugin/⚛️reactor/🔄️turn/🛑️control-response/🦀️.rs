//! 🛑️ Disabled-by-default original Source admission for exact control exchanges.
use semio_framework::kernel::{Event, MessageEndpoint};
use semio_framework_actor::typed_operation_page::witness_abandon as wire;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand};
use semio_plugin_reactor_extension_ingress::ReactorTurnState;
use semio_plugin_reactor_lifecycle::{instance_lifetime, life_reactor_close::reactor_close_fault};
use semio_plugin_commit_witness::commit_witness_control_response::{ControlAction, ControlKey, ControlResponse, ControlStatus};
use std::{mem::size_of, pin::Pin};
#[path="✅️witness-ack/🦀️.rs"]
mod witness_ack;
#[cfg(test)]
#[path="🧪️supersession/🦀️.rs"]
mod supersession_tests;

/// 🚫️ Negotiation remains disabled until host custody and paid acceptance are verified.
pub const ENABLED: bool = false;
/// 🎯️ What became of one offered control input.
pub enum Selection {
    Unhandled,
    Pending,
    Handled,
}
#[derive(Clone, Copy)]
enum Input {
    Request(wire::WitnessAbandonAction, wire::WitnessAbandonKey),
    Accepted(wire::WitnessAbandonStatus, wire::WitnessAbandonAction, wire::WitnessAbandonKey),
    Release(wire::WitnessAbandonStatus, wire::WitnessAbandonAction, wire::WitnessAbandonKey),
}
/// 🗝️ The close key of the live lifetime `instance` runs under.
pub fn native_close_key<PA: semio_plugin_reactor_app::PluginApp>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>, instance: u32) -> Result<instance_lifetime::NativeCloseKey, semio_framework::Fault> {
    runtime.live_instance_key(instance).map_err(|error|reactor_close_fault(if error.message=="lifecycle authority busy"{"lifecycle authority busy"}else{"instance has no acknowledged live lifetime"}))
}
fn decode(payload: &[u8]) -> Option<Input> {
    if let Some((action, key)) = wire::decode_request(payload) {
        return Some(Input::Request(action, key));
    }
    if let Some((status, action, key)) = wire::decode_accepted(payload) {
        return Some(Input::Accepted(status, action, key));
    }
    wire::decode_release(payload).map(|(status, action, key)| Input::Release(status, action, key))
}
fn action(value: wire::WitnessAbandonAction) -> ControlAction {
    match value {
        wire::WitnessAbandonAction::Request => ControlAction::Request,
        wire::WitnessAbandonAction::Poll => ControlAction::Poll,
        wire::WitnessAbandonAction::Ack => ControlAction::Ack,
    }
}
fn status(value: wire::WitnessAbandonStatus) -> ControlStatus {
    match value {
        wire::WitnessAbandonStatus::Rejected => ControlStatus::Rejected,
        wire::WitnessAbandonStatus::Retry => ControlStatus::Retry,
        wire::WitnessAbandonStatus::Pending => ControlStatus::Pending,
        wire::WitnessAbandonStatus::Ready => ControlStatus::Ready,
        wire::WitnessAbandonStatus::Acknowledged => ControlStatus::Acknowledged,
    }
}
fn key(action_value: wire::WitnessAbandonAction, value: wire::WitnessAbandonKey) -> ControlKey {
    ControlKey { receiver: value.receiver, operation: value.operation, admission_generation: value.admission_generation, request_id: value.request_id, action: action(action_value) }
}
fn page_superseded_by_abandon(owner:ControlKey,request:wire::WitnessAbandonKey)->bool{
 matches!(owner.action,ControlAction::Page(_))&&owner.receiver==request.receiver&&owner.operation==request.operation&&owner.admission_generation==request.admission_generation
}
fn advance_page_supersession(state:Pin<&ReactorTurnState>,request:wire::WitnessAbandonKey,close:instance_lifetime::NativeCloseKey,cx:&mut StepContext<'_>)->Result<Option<bool>,OriginalTurnFailure>{
 let owner=state.control_response()?.owner();
 if !owner.is_some_and(|owner|page_superseded_by_abandon(owner,request))||!state.control_close_matches(close)?{return Ok(None)}
 if !state.control_event_empty(){state.close_control_event(cx)?;return Ok(Some(false))}
 Ok(Some(state.close_control_response(cx)?))
}
fn eligible(cx: &StepContext<'_>, extra: RetirementDemand, extra_items: usize) -> Result<bool, OriginalTurnFailure> {
    if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() < (extra_items + 1) as u64 {
        return Ok(false);
    }
    let grant = cx.retained_grant();
    let copy_bytes = extra.copy_bytes.checked_add(ReactorTurnState::control_event_capture_demand().copy_bytes).ok_or_else(|| reactor_close_fault("control event quote overflows"))?;
    let progress = RetainedCloneProgress { copied_items: extra_items + 1, copied_bytes: copy_bytes, retained_capacity_bytes: extra.capacity_bytes, released_bytes: extra.release_bytes, ..Default::default() };
    if grant.maximum_depth < extra.depth.max(1) || !progress.fits(grant) {
        return Ok(false);
    }
    cx.retained_progress().checked_add(progress)?;
    Ok(true)
}
fn take(state: Pin<&ReactorTurnState>, events: &mut Option<Event>, close_key: Option<instance_lifetime::NativeCloseKey>, handled: bool, cx: &mut StepContext<'_>) -> Result<Selection, OriginalTurnFailure> {
    if state.capture_control_event(events, close_key, handled, cx)? { Ok(Selection::Handled) } else { Ok(Selection::Pending) }
}

/// 🎟️ Reserves the exact response or settles the exact acceptance before taking its input.
pub fn select<PA: semio_plugin_reactor_app::PluginApp>(
    runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,
    state: Pin<&ReactorTurnState>,
    events: &mut Option<Event>,
    cx: &mut StepContext<'_>,
    enabled: bool,
) -> Result<Selection, OriginalTurnFailure> {
    if !enabled {
        return Ok(Selection::Unhandled);
    }
    if let Some(selection)=witness_ack::select(runtime,state,events,cx)?{return Ok(selection)}
    let Some(Event::Message { source: MessageEndpoint::Shell { instance }, payload }) = events.as_ref() else { return Ok(Selection::Unhandled) };
    let Some(input) = decode(payload) else { return Ok(Selection::Unhandled) };
    if let Input::Request(wire::WitnessAbandonAction::Request,request)=input {
        let owner=state.control_response()?.owner();
        if owner.is_some_and(|owner|page_superseded_by_abandon(owner,request))&&instance.0.parse::<u32>().ok()==Some(request.receiver){
            let close=match native_close_key(runtime,request.receiver){Ok(key)=>key,Err(error) if error.message=="lifecycle authority busy"=>return Ok(Selection::Pending),Err(_)=>return Ok(Selection::Pending)};
            if advance_page_supersession(state,request,close,cx)?.is_some(){return Ok(Selection::Pending)}
        }
    }
    if !state.control_event_empty() { return Ok(Selection::Pending) }
    let (action_value, wire_key) = match input {
        Input::Request(action, key) | Input::Accepted(_, action, key) | Input::Release(_, action, key) => (action, key),
    };
    if instance.0.parse::<u32>().ok() != Some(wire_key.receiver) {
        return if eligible(cx, RetirementDemand::default(), 0)? { take(state, events, None, true, cx) } else { Ok(Selection::Pending) };
    }
    let close_key = match native_close_key(runtime, wire_key.receiver) {
        Ok(key) => key,
        Err(error) if error.message == "lifecycle authority busy" => return Ok(Selection::Pending),
        Err(_) => return if eligible(cx, RetirementDemand::default(), 0)? { take(state, events, None, true, cx) } else { Ok(Selection::Pending) },
    };
    let control_key = key(action_value, wire_key);
    match input {
        Input::Request(..) => {
            let slot = state.control_response()?;
            let owner = slot.owner();
            let pending = slot.pending();
            let offered = slot.offered();
            let replay = slot.replay_pending();
            let accepted = slot.accepted();
            let settled = slot.settled_offered();
            let settled_replay = slot.settled_replay_pending();
            let mut demand = slot.reservation_demands();
            let offer = slot.offer_demands();
            drop(slot);
            match owner {
                None => {
                    demand.copy_bytes += size_of::<Option<instance_lifetime::NativeCloseKey>>();
                    if !eligible(cx, demand, 1)? || !state.reserve_control_response(control_key, close_key, cx)? {
                        return Ok(Selection::Pending);
                    }
                }
                Some(existing) if existing == control_key && state.control_close_matches(close_key)? => {
                    if accepted && settled && !settled_replay {
                        let response = pending.expect("accepted response retains outcome");
                        if !eligible(cx, offer, 1)? || !state.replay_settled_control(response, close_key, cx)? {
                            return Ok(Selection::Pending);
                        }
                    } else if !accepted && pending.is_some() && offered && !replay {
                        if !eligible(cx, offer, 1)? || !state.replay_control_response(control_key, close_key, cx)? {
                            return Ok(Selection::Pending);
                        }
                    } else if !eligible(cx, RetirementDemand::default(), 0)? {
                        return Ok(Selection::Pending);
                    }
                }
                Some(_) if settled && state.control_close_matches(close_key)? => {
                    state.close_control_response(cx)?;
                    return Ok(Selection::Pending);
                }
                _ => return Ok(Selection::Pending),
            }
            let handled = state.control_response()?.pending().is_some();
            take(state, events, Some(close_key), handled, cx)
        }
        Input::Accepted(status_value, ..) => {
            let response = ControlResponse { key: control_key, status: status(status_value) };
            if !state.can_accept_control_response(response, close_key)? {
                let slot = state.control_response()?;
                let matching = slot.pending() == Some(response) && slot.offered();
                drop(slot);
                if matching && state.control_close_matches(close_key)? {
                    return Ok(Selection::Pending);
                }
                if !eligible(cx, RetirementDemand::default(), 0)? {
                    return Ok(Selection::Pending);
                }
                return take(state, events, Some(close_key), true, cx);
            }
            let slot = state.control_response()?;
            let accepted = slot.accepted();
            let settled = slot.settled_offered();
            let replay = slot.settled_replay_pending();
            let offer = slot.offer_demands();
            drop(slot);
            if accepted && settled && !replay {
                if !eligible(cx, offer, 1)? || !state.replay_settled_control(response, close_key, cx)? {
                    return Ok(Selection::Pending);
                }
            } else if accepted {
                if !eligible(cx, RetirementDemand::default(), 0)? {
                    return Ok(Selection::Pending);
                }
            } else {
                let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
                if cx.retirement_should_yield() || !eligible(cx, demand, 1)? || !state.accept_control_response(response, close_key, cx)? {
                    return Ok(Selection::Pending);
                }
            }
            take(state, events, Some(close_key), true, cx)
        }
        Input::Release(status_value, ..) => {
            let response = ControlResponse { key: control_key, status: status(status_value) };
            if !state.can_accept_control_response(response, close_key)? {
                let slot = state.control_response()?;
                let matching = slot.pending() == Some(response) && slot.settled_offered();
                drop(slot);
                if matching && state.control_close_matches(close_key)? {
                    return Ok(Selection::Pending);
                }
                if !eligible(cx, RetirementDemand::default(), 0)? {
                    return Ok(Selection::Pending);
                }
                return take(state, events, Some(close_key), true, cx);
            }
            let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
            if cx.retirement_should_yield() || !eligible(cx, demand, 1)? || !state.request_control_release(response, close_key, cx)? {
                return Ok(Selection::Pending);
            }
            take(state, events, Some(close_key), true, cx)
        }
    }
}

/// 📨️ Completes the reserved exact request once; accepted confirmations were settled at selection.
async fn dispatch<PA: semio_plugin_reactor_app::PluginApp>(
    runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,
    state: Pin<&ReactorTurnState>,
    instance: Option<u32>,
    input: Input,
    cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure> {
    let Input::Request(action_value, wire_key) = input else { return Ok(true) };
    if instance != Some(wire_key.receiver) {
        return Ok(true);
    }
    let close_key = match native_close_key(runtime, wire_key.receiver) {
        Ok(key) => key,
        Err(error) if error.message == "lifecycle authority busy" => return Ok(false),
        Err(_) => return Ok(true),
    };
    let control_key = key(action_value, wire_key);
    if !state.control_close_matches(close_key)? {
        return Ok(true);
    }
    {
        let slot = state.control_response()?;
        if slot.owner() != Some(control_key) || slot.pending().is_some() {
            return Ok(true);
        }
    }
    let result = match action_value {
        wire::WitnessAbandonAction::Request => {
            if semio_plugin_runtime_ops::ops_typed_operations::plugin_request_witness_abandon(runtime, wire_key.receiver, wire_key.operation, wire_key.admission_generation, cx).await? {
                ControlStatus::Pending
            } else {
                ControlStatus::Retry
            }
        }
        wire::WitnessAbandonAction::Poll => match semio_plugin_runtime_ops::ops_typed_operations::plugin_witness_abandon_ready(runtime, wire_key.receiver, wire_key.operation, wire_key.admission_generation).await? {
            Some(true) => ControlStatus::Ready,
            Some(false) => ControlStatus::Pending,
            None => ControlStatus::Rejected,
        },
        wire::WitnessAbandonAction::Ack => {
            if semio_plugin_runtime_ops::ops_typed_operations::plugin_acknowledge_witness_abandon(runtime, wire_key.receiver, wire_key.operation, wire_key.admission_generation, cx).await? {
                ControlStatus::Acknowledged
            } else {
                ControlStatus::Retry
            }
        }
    };
    let mut slot = state.control_response()?;
    if !slot.complete(ControlResponse { key: control_key, status: result }) {
        return Err(reactor_close_fault("control response lost its exact request owner").into());
    }
    Ok(true)
}

/// 📨️ Completes the owned request without holding its input borrow across the app call.
pub async fn dispatch_pending<PA: semio_plugin_reactor_app::PluginApp>(
    runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,
    state: Pin<&ReactorTurnState>,
    cx: &mut StepContext<'_>,
) -> Result<(), OriginalTurnFailure> {
    let Some((instance, input, ack)) = state.inspect_control_event(|instance, payload| (instance.parse::<u32>().ok(), decode(payload),semio_framework_actor::typed_operation_page::witness_ack::decode(payload)))? else { return Ok(()) };
    if let Some(ack)=ack { if witness_ack::dispatch(runtime,state,instance,ack,cx).await? { state.mark_control_event_handled(cx)?; } return Ok(()) }
    let Some(input) = input else { return Err(reactor_close_fault("owned control input no longer decodes").into()) };
    if dispatch(runtime, state, instance, input, cx).await? { state.mark_control_event_handled(cx)?; }
    Ok(())
}
