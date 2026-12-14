use super::*;

/// 🧪️ Only the same authenticated receiver and original operation birth can supersede a page exchange.
#[test]
fn abandon_supersedes_only_the_same_page_birth(){
 let token=semio_plugin_commit_witness::commit_witness_delivery::WitnessPageToken{receiver:7,operation:42,generation:12,sequence:3,attempt:1};
 let owner=ControlKey{receiver:7,operation:42,admission_generation:9,request_id:11,action:ControlAction::Page(token)};
 let request=wire::WitnessAbandonKey{receiver:7,operation:42,admission_generation:9,request_id:12};
 assert!(page_superseded_by_abandon(owner,request));
 assert!(!page_superseded_by_abandon(owner,wire::WitnessAbandonKey{receiver:8,..request}));
 assert!(!page_superseded_by_abandon(owner,wire::WitnessAbandonKey{operation:43,..request}));
 assert!(!page_superseded_by_abandon(owner,wire::WitnessAbandonKey{admission_generation:10,..request}));
 assert!(!page_superseded_by_abandon(ControlKey{action:ControlAction::Request,..owner},request));
}

/// 🛑️ The selector's real paid supersession preserves foreign and unfunded custody.
#[test]
fn same_birth_supersession_pays_event_and_slot_retirement(){
 use semio_framework::kernel::{ActorInstanceLifetime,Event,MessageEndpoint,PluginInstanceId};
 use semio_framework_job::{logical_now_us,Generation,OperationId,OriginalJobFixtureCaller};
 use semio_framework_value::RetainedCloneGrant;
 let grant=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64};
 let stock=RetainedCloneGrant{maximum_items:64000,maximum_copy_bytes:65536000,maximum_capacity_bytes:65536000,maximum_release_bytes:65536000,..grant};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(7),Generation(1),stock,logical_now_us,u64::MAX,1<<16);caller.retain_dispatch().unwrap();
 let state=Box::pin(ReactorTurnState::new());let token=semio_plugin_commit_witness::commit_witness_delivery::WitnessPageToken{receiver:7,operation:42,generation:12,sequence:3,attempt:1};
 let owner=ControlKey{receiver:7,operation:42,admission_generation:9,request_id:11,action:ControlAction::Page(token)};
 let request=wire::WitnessAbandonKey{receiver:7,operation:42,admission_generation:9,request_id:12};
 let close=instance_lifetime::NativeCloseKey{lifetime:ActorInstanceLifetime{activation_generation:1,instance_id:7,guest_lifetime:1},allocation:1};
 let mut event=Some(Event::Message{source:MessageEndpoint::Shell{instance:PluginInstanceId("7".to_owned())},payload:vec![1,2,3]});
 caller.turn(grant,|cx|{assert!(state.as_ref().reserve_control_response(owner,close,cx)?);assert!(state.as_ref().capture_control_event(&mut event,Some(close),false,cx)?);Ok(())}).unwrap();
 caller.turn(grant,|cx|{assert_eq!(advance_page_supersession(state.as_ref(),wire::WitnessAbandonKey{admission_generation:10,..request},close,cx)?,None);assert_eq!(advance_page_supersession(state.as_ref(),request,instance_lifetime::NativeCloseKey{allocation:2,..close},cx)?,None);Ok(())}).unwrap();
 assert!(!state.as_ref().control_event_empty());assert_eq!(state.as_ref().control_response().unwrap().owner(),Some(owner));
 let denied=RetainedCloneGrant{maximum_items:0,..grant};caller.turn(denied,|cx|{assert_eq!(advance_page_supersession(state.as_ref(),request,close,cx)?,Some(false));Ok(())}).unwrap();
 for _ in 0..100{if caller.turn(grant,|cx|advance_page_supersession(state.as_ref(),request,close,cx)).unwrap()==Some(true){break}}
 assert!(state.as_ref().terminal_is_empty());caller.retire(grant);
}
