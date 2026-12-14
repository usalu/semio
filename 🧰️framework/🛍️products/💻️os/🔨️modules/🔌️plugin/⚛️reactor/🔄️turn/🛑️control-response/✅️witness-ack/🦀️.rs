//! ✅️ Exact ACK control selection under the shared paid response owner.
use super::*;
use semio_framework_actor::typed_operation_page::witness_ack as wire;

fn control_key(frame:wire::WitnessAckFrame)->ControlKey{
 let token=semio_plugin_commit_witness::commit_witness_delivery::WitnessPageToken{receiver:frame.token.receiver,operation:frame.token.operation,generation:frame.token.generation,sequence:frame.token.sequence,attempt:frame.token.attempt};
 ControlKey{receiver:token.receiver,operation:token.operation,admission_generation:frame.admission_generation,request_id:frame.request_id,action:ControlAction::Page(token)}
}
fn response(frame:wire::WitnessAckFrame)->Option<ControlResponse>{Some(ControlResponse{key:control_key(frame),status:match frame.outcome?{wire::WitnessAckOutcome::Applied=>ControlStatus::Ready,wire::WitnessAckOutcome::Refused=>ControlStatus::Rejected,wire::WitnessAckOutcome::Pending=>return None}})}
pub(super) fn select<PA:semio_plugin_reactor_app::PluginApp>(runtime:&semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,state:Pin<&ReactorTurnState>,events:&mut Option<Event>,cx:&mut StepContext<'_>)->Result<Option<Selection>,OriginalTurnFailure>{
 let Some(Event::Message{source:MessageEndpoint::Shell{instance},payload})=events.as_ref()else{return Ok(None)};
 let Some(frame)=wire::decode(payload)else{return Ok(None)};
 if !matches!(frame.phase,wire::WitnessAckPhase::Request|wire::WitnessAckPhase::Accepted|wire::WitnessAckPhase::Release){return Ok(None)}
 if !state.control_event_empty(){return Ok(Some(Selection::Pending))}
 if instance.0.parse::<u32>().ok()!=Some(frame.token.receiver){return Ok(Some(if eligible(cx,RetirementDemand::default(),0)?{take(state,events,None,true,cx)?}else{Selection::Pending}))}
 let close=match native_close_key(runtime,frame.token.receiver){Ok(key)=>key,Err(error) if error.message=="lifecycle authority busy"=>return Ok(Some(Selection::Pending)),Err(_)=>return Ok(Some(if eligible(cx,RetirementDemand::default(),0)?{take(state,events,None,true,cx)?}else{Selection::Pending}))};
 let key=control_key(frame);
 match frame.phase{
  wire::WitnessAckPhase::Request=>{
   let slot=state.control_response()?;let owner=slot.owner();let pending=slot.pending();let offered=slot.offered();let accepted=slot.accepted();let settled=slot.settled_offered();let replay=slot.replay_pending();let settled_replay=slot.settled_replay_pending();let mut demand=slot.reservation_demands();let offer=slot.offer_demands();drop(slot);
   match owner{
    None=>{demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<instance_lifetime::NativeCloseKey>>()).ok_or_else(||reactor_close_fault("control reservation quote overflows"))?;if !eligible(cx,demand,1)?||!state.reserve_control_response(key,close,cx)?{return Ok(Some(Selection::Pending))}}
    Some(existing) if existing==key&&state.control_close_matches(close)?=>{
     if accepted&&settled&&!settled_replay{if !eligible(cx,offer,1)?||!state.replay_settled_control(pending.expect("accepted response"),close,cx)?{return Ok(Some(Selection::Pending))}}
     else if !accepted&&pending.is_some()&&offered&&!replay{if !eligible(cx,offer,1)?||!state.replay_control_response(key,close,cx)?{return Ok(Some(Selection::Pending))}}
     else if !eligible(cx,RetirementDemand::default(),0)?{return Ok(Some(Selection::Pending))}
    }
    _=>return Ok(Some(Selection::Pending)),
   }
   let handled=state.control_response()?.pending().is_some();Ok(Some(take(state,events,Some(close),handled,cx)?))
  }
  wire::WitnessAckPhase::Accepted|wire::WitnessAckPhase::Release=>{
   let Some(response)=response(frame)else{return Ok(Some(if eligible(cx,RetirementDemand::default(),0)?{take(state,events,Some(close),true,cx)?}else{Selection::Pending}))};
   if !state.can_accept_control_response(response,close)?{let slot=state.control_response()?;let matching=slot.pending()==Some(response)&&slot.offered();drop(slot);if matching&&state.control_close_matches(close)?{return Ok(Some(Selection::Pending))}return Ok(Some(if eligible(cx,RetirementDemand::default(),0)?{take(state,events,Some(close),true,cx)?}else{Selection::Pending}))}
   if frame.phase==wire::WitnessAckPhase::Accepted{let slot=state.control_response()?;let replay=slot.accepted()&&slot.settled_offered()&&!slot.settled_replay_pending();let demand=slot.offer_demands();drop(slot);if replay{if !eligible(cx,demand,1)?||!state.replay_settled_control(response,close,cx)?{return Ok(Some(Selection::Pending))}return Ok(Some(take(state,events,Some(close),true,cx)?))}}
   let demand=RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()};
   if cx.retirement_should_yield()||!eligible(cx,demand,1)?{return Ok(Some(Selection::Pending))}
   let done=if frame.phase==wire::WitnessAckPhase::Accepted{state.accept_control_response(response,close,cx)?}else{state.request_control_release(response,close,cx)?};
   if !done{return Ok(Some(Selection::Pending))}Ok(Some(take(state,events,Some(close),frame.phase==wire::WitnessAckPhase::Accepted,cx)?))
  }
  _=>Ok(None),
 }
}

pub(super) async fn dispatch<PA:semio_plugin_reactor_app::PluginApp>(runtime:&semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,state:Pin<&ReactorTurnState>,instance:Option<u32>,frame:wire::WitnessAckFrame,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
 if !matches!(frame.phase,wire::WitnessAckPhase::Request|wire::WitnessAckPhase::Release)||instance!=Some(frame.token.receiver){return Ok(true)}
 let key=control_key(frame);let close=match native_close_key(runtime,frame.token.receiver){Ok(key)=>key,Err(error) if error.message=="lifecycle authority busy"=>return Ok(false),Err(_)=>return Ok(true)};
 if !state.control_close_matches(close)?||state.control_response()?.owner()!=Some(key){return Ok(true)}
 let token=semio_plugin_job::TypedOperationResultToken{receiver:frame.token.receiver,operation:frame.token.operation,generation:frame.token.generation,sequence:frame.token.sequence,attempt:frame.token.attempt};
 if frame.phase==wire::WitnessAckPhase::Release{if frame.outcome==Some(wire::WitnessAckOutcome::Refused){return Ok(true)}return semio_plugin_runtime_ops::ops_typed_operations::plugin_enqueue_witness_ack_release(runtime,token,frame.admission_generation,frame.request_id,cx).await}
 match semio_plugin_runtime_ops::ops_typed_operations::plugin_enqueue_witness_ack(runtime,token,frame.admission_generation,frame.request_id,cx).await?{
  None=>{if !state.control_response()?.complete(ControlResponse{key,status:ControlStatus::Rejected}){return Err(reactor_close_fault("witness ACK lost reserved refusal").into())}return Ok(true)}
  Some(false)=>return Ok(false),
  Some(true)=>{}
 }
 match semio_plugin_runtime_ops::ops_typed_operations::plugin_witness_ack_settled(runtime,token,frame.admission_generation,frame.request_id).await?{
  Some(true)=>{if !state.control_response()?.complete(ControlResponse{key,status:ControlStatus::Ready}){return Err(reactor_close_fault("witness ACK lost reserved response").into())}Ok(true)}
  _=>Ok(false),
 }
}
