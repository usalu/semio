use super::*;
use semio_plugin_commit_witness::commit_witness_delivery::{WitnessDeliveryCursor,WitnessPageToken};

/// 🧪️ A paid page settlement feeds the exact bounded reactor response and release.
#[test]
fn paid_witness_cursor_and_control_effect_preserve_exact_birth_and_token(){
 let token=WitnessPageToken{receiver:7,operation:42,generation:12,sequence:3,attempt:1};
 let key=ControlKey{receiver:7,operation:42,admission_generation:9,request_id:11,action:ControlAction::Page(token)};
 let response=ControlResponse{key,status:ControlStatus::Ready};
 let close=instance_lifetime::NativeCloseKey{lifetime:semio_framework::kernel::ActorInstanceLifetime{activation_generation:1,instance_id:7,guest_lifetime:1},allocation:1};
 let state=Box::pin(ReactorTurnState::new());let mut c=caller();let mut decoder=decoder(&mut c);let pages=[6];let mut cursor=WitnessDeliveryCursor::new(7,42,9,&pages).unwrap();
 cursor.reserve(&pages,token,None,grant()).unwrap();cursor.request_receipt(token,9,11,grant()).unwrap();
 assert_eq!(cursor.receipt_settled(token,9,11),Some(false));assert!(cursor.acknowledge(token));
 let denied=RetainedCloneGrant{maximum_items:0,..grant()};cursor.settle(&pages,denied).unwrap();assert_eq!(cursor.receipt_settled(token,9,11),Some(false));
 cursor.settle(&pages,grant()).unwrap();assert_eq!(cursor.receipt_settled(token,9,11),Some(true));
 c.turn(grant(),|cx|{assert!(state.as_ref().reserve_control_response(key,close,cx)?);assert!(state.as_ref().control_response()?.complete(response));assert!(state.as_ref().prepare_control_frame(cx)?);Ok(())}).unwrap();
 for _ in 0..100{if c.turn_with_decoder(grant(),&mut decoder,|cx|state.as_ref().advance_control_frame(cx)).unwrap(){break}}
 let mut effects=Vec::new();c.turn(grant(),|cx|{assert!(state.as_ref().publish_control_frame(&mut effects,2,cx)?);Ok(())}).unwrap();
 let Effect::SendMessage{payload,..}=&effects[0]else{panic!("result effect")};let frame=ack_wire::decode(payload).unwrap();assert_eq!(frame.phase,ack_wire::WitnessAckPhase::Result);assert_eq!(frame.outcome,Some(ack_wire::WitnessAckOutcome::Applied));assert_eq!((frame.token.receiver,frame.token.operation,frame.token.generation,frame.token.sequence,frame.token.attempt,frame.admission_generation,frame.request_id),(7,42,12,3,1,9,11));
 let foreign=ControlResponse{key:ControlKey{action:ControlAction::Page(WitnessPageToken{sequence:4,..token}),..key},..response};assert!(!state.as_ref().can_accept_control_response(foreign,close).unwrap());
 c.turn(grant(),|cx|{assert!(!state.as_ref().replay_control_response(foreign.key,close,cx)?);assert!(state.as_ref().replay_control_response(key,close,cx)?);assert!(state.as_ref().prepare_control_frame(cx)?);Ok(())}).unwrap();
 for _ in 0..100{if c.turn_with_decoder(grant(),&mut decoder,|cx|state.as_ref().advance_control_frame(cx)).unwrap(){break}}
 c.turn(grant(),|cx|{assert!(state.as_ref().publish_control_frame(&mut effects,3,cx)?);Ok(())}).unwrap();let Effect::SendMessage{payload:replayed,..}=&effects[1]else{panic!("replay effect")};assert_eq!(ack_wire::decode(replayed),Some(frame));
 c.turn(grant(),|cx|{assert!(state.as_ref().accept_control_response(response,close,cx)?);assert!(state.as_ref().prepare_control_frame(cx)?);Ok(())}).unwrap();
 for _ in 0..100{if c.turn_with_decoder(grant(),&mut decoder,|cx|state.as_ref().advance_control_frame(cx)).unwrap(){break}}
 c.turn(grant(),|cx|{assert!(state.as_ref().publish_control_frame(&mut effects,3,cx)?);assert!(state.as_ref().request_control_release(response,close,cx)?);Ok(())}).unwrap();
 let Effect::SendMessage{payload,..}=&effects[2]else{panic!("settled effect")};let settled=ack_wire::decode(payload).unwrap();assert_eq!(settled.phase,ack_wire::WitnessAckPhase::Settled);assert_eq!(settled.outcome,frame.outcome);assert_eq!(settled.token,frame.token);
 for _ in 0..100{if c.turn(grant(),|cx|state.as_ref().close_control_response(cx)).unwrap(){break}}assert!(state.as_ref().terminal_is_empty());
 cursor.retire_receipt(token,9,11,grant());cursor.close_step(grant());assert!(cursor.terminal_is_empty());close_effects(effects);c.close_decoder(&mut decoder,grant());c.retire(grant());
}

/// 🛑️ Cancelling a held page exchange retires its original event and response under paid turns.
#[test]
fn cancelled_page_exchange_retires_original_event_and_response(){
 use semio_framework::kernel::Event;
 let token=WitnessPageToken{receiver:7,operation:42,generation:12,sequence:3,attempt:1};
 let key=ControlKey{receiver:7,operation:42,admission_generation:9,request_id:11,action:ControlAction::Page(token)};
 let close=instance_lifetime::NativeCloseKey{lifetime:semio_framework::kernel::ActorInstanceLifetime{activation_generation:1,instance_id:7,guest_lifetime:1},allocation:1};let foreign=instance_lifetime::NativeCloseKey{allocation:2,..close};
 let state=Box::pin(ReactorTurnState::new());let mut c=caller();let mut event=Some(Event::Message{source:MessageEndpoint::Shell{instance:PluginInstanceId("7".to_owned())},payload:vec![1,2,3]});
 c.turn(grant(),|cx|{assert!(state.as_ref().reserve_control_response(key,close,cx)?);assert!(state.as_ref().capture_control_event(&mut event,Some(close),false,cx)?);Ok(())}).unwrap();
 assert!(!state.as_ref().control_close_matches(foreign).unwrap());assert!(!state.as_ref().control_event_matches(foreign).unwrap());
 let denied=RetainedCloneGrant{maximum_items:0,..grant()};c.turn(denied,|cx|{assert!(!state.as_ref().close_control_event(cx)?);Ok(())}).unwrap();assert!(!state.as_ref().control_event_empty());
 for _ in 0..100{if c.turn(grant(),|cx|state.as_ref().close_control_event(cx)).unwrap(){break}}assert!(state.as_ref().control_event_empty());
 for _ in 0..100{if c.turn(grant(),|cx|state.as_ref().close_control_response(cx)).unwrap(){break}}assert!(state.as_ref().terminal_is_empty());c.retire(grant());
}
