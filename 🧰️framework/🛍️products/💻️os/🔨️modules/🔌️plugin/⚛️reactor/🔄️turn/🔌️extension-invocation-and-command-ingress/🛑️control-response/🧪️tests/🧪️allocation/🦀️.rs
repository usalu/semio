use super::*;
thread_local!{static CLOCK_READS_LEFT:std::cell::Cell<usize>=const{std::cell::Cell::new(usize::MAX)};static CLOCK_TICK:std::cell::Cell<u64>=const{std::cell::Cell::new(1)};static CLOCK_EXPIRED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
fn expiring_clock()->Option<u64>{CLOCK_READS_LEFT.with(|left|match left.get(){0=>{left.set(usize::MAX);CLOCK_EXPIRED.with(|expired|expired.set(true));None}n=>{if n!=usize::MAX{left.set(n-1)}Some(CLOCK_TICK.with(|tick|{tick.set(tick.get()+1000);tick.get()}))}})}

/// 🧪️ An oversized born allocation stays owned, never offers a frame, and closes only under grant.
#[test]
fn control_frame_overcapacity_retains_original_candidate_until_paid_close(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🔣️allocation-cases.json")).unwrap();
 let row=fixture["cases"].as_array().unwrap().iter().find(|row|row["name"]=="oversized-actual").unwrap();
 let requested=row["requested"].as_u64().unwrap() as usize;let actual=row["actual"].as_u64().unwrap() as usize;
 assert_eq!(requested,ack_wire::WITNESS_ACK_BYTES);
 let state=Box::pin(ReactorTurnState::new());let key=ControlKey{receiver:7,operation:42,admission_generation:9,request_id:11,action:ControlAction::Page(semio_plugin_commit_witness::commit_witness_delivery::WitnessPageToken{receiver:7,operation:42,generation:12,sequence:3,attempt:1})};
 let response=ControlResponse{key,status:ControlStatus::Ready};let close=instance_lifetime::NativeCloseKey{lifetime:semio_framework::kernel::ActorInstanceLifetime{activation_generation:1,instance_id:7,guest_lifetime:1},allocation:1};
 let mut c=caller();let mut decoder=semio_framework_job::OriginalJobDecodeOwner::empty();for _ in 0..100{if c.turn(grant(),|cx|decoder.admit_step(cx)).unwrap(){break}}assert!(decoder.source_loan_admitted());c.birth_returns(grant());
 c.turn(grant(),|cx|{assert!(state.as_ref().reserve_control_response(key,close,cx)?);assert!(state.as_ref().control_response()?.complete(response));assert!(state.as_ref().prepare_control_frame(cx)?);Ok(())}).unwrap();
 let limited=RetainedCloneGrant{maximum_capacity_bytes:row["grant"].as_u64().unwrap() as usize,..grant()};
 for _ in 0..100{let result=c.turn_with_decoder(limited,&mut decoder,|cx|state.as_ref().advance_control_frame_with_allocator(cx,|_|{let mut bytes=Vec::new();bytes.try_reserve_exact(actual).unwrap();Ok(bytes)}));if state.as_ref().control_frame_candidate_capacity().unwrap().is_some(){break}if result.is_err(){break}}
 assert!(state.as_ref().control_frame_candidate_capacity().unwrap().is_some_and(|capacity|capacity>limited.maximum_capacity_bytes));
 let mut effects=Vec::new();c.turn(grant(),|cx|{assert!(!state.as_ref().publish_control_frame(&mut effects,1,cx)?);Ok(())}).unwrap();assert!(effects.is_empty());
 let denied=RetainedCloneGrant{maximum_items:0,..grant()};c.turn_with_decoder(denied,&mut decoder,|cx|{assert!(!state.as_ref().close_control_response(cx)?);Ok(())}).unwrap();assert!(!state.as_ref().terminal_is_empty());
 for _ in 0..100{if c.turn_with_decoder(grant(),&mut decoder,|cx|state.as_ref().close_control_response(cx)).unwrap(){break}}
 assert!(state.as_ref().terminal_is_empty());c.close_decoder(&mut decoder,grant());c.retire(grant());
}

/// ⏰️ An interrupted original construction closes on cancellation without publishing or rerunning.
#[test]
fn interrupted_control_frame_source_cancels_without_new_effect(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../🔣️interrupted-allocation.json")).unwrap();let mut witnessed=false;
 for reads in 0..=law["clockSweep"].as_u64().unwrap() as usize{
  CLOCK_READS_LEFT.with(|left|left.set(usize::MAX));let g=grant();let stock=RetainedCloneGrant{maximum_items:1000*g.maximum_items,maximum_copy_bytes:1000*g.maximum_copy_bytes,maximum_capacity_bytes:1000*g.maximum_capacity_bytes,maximum_release_bytes:1000*g.maximum_release_bytes,..g};
  let mut c=OriginalJobFixtureCaller::admit(OperationId(7000+reads as u64),Generation(1),stock,expiring_clock,1<<40,1<<16);c.retain_dispatch().unwrap();let mut decoder=decoder(&mut c);c.birth_returns(g);
  let state=Box::pin(ReactorTurnState::new());let token=semio_plugin_commit_witness::commit_witness_delivery::WitnessPageToken{receiver:7,operation:42,generation:12,sequence:3,attempt:1};let key=ControlKey{receiver:7,operation:42,admission_generation:9,request_id:11,action:ControlAction::Page(token)};let response=ControlResponse{key,status:ControlStatus::Ready};let close=instance_lifetime::NativeCloseKey{lifetime:semio_framework::kernel::ActorInstanceLifetime{activation_generation:1,instance_id:7,guest_lifetime:1},allocation:1};
  c.turn(g,|cx|{assert!(state.as_ref().reserve_control_response(key,close,cx)?);assert!(state.as_ref().control_response()?.complete(response));assert!(state.as_ref().prepare_control_frame(cx)?);Ok(())}).unwrap();
  c.refreshed_turn_with_decoder(g,&mut decoder,|cx|state.as_ref().advance_control_frame_with_allocator(cx,|_|panic!("the first turn only retains admission"))).unwrap();
  c.refreshed_turn_with_decoder(g,&mut decoder,|cx|{let mut home=state.as_ref().get_ref().control_frame.borrow_mut();let ControlFrameHome{allocation,candidate,..}=&mut *home;let admission=allocation.as_mut().expect("original frame admission");let demand=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:ack_wire::WITNESS_ACK_BYTES,release_bytes:0,depth:1};assert_eq!(semio_framework_job::admit_original_construction(cx,candidate,admission,demand,1,|_,_|panic!("binding cannot construct"))?,semio_framework_job::OriginalConstructionStatus::Pending);assert!(admission.matches(cx));Ok(())}).unwrap();
  let calls=std::cell::Cell::new(0);CLOCK_EXPIRED.with(|expired|expired.set(false));CLOCK_READS_LEFT.with(|left|left.set(reads));let _=c.refreshed_turn_with_decoder(g,&mut decoder,|cx|state.as_ref().advance_control_frame_with_allocator(cx,|length|{calls.set(calls.get()+1);let mut bytes=Vec::new();bytes.try_reserve_exact(length).unwrap();Ok(bytes)}));CLOCK_READS_LEFT.with(|left|left.set(usize::MAX));
  let (interrupted,original_candidate)={let home=state.as_ref().get_ref().control_frame.borrow();(CLOCK_EXPIRED.with(|expired|expired.get())&&home.allocation.as_ref().is_some_and(|owner|owner.frame_interrupted()||owner.failure_untaken()),home.candidate.as_ref().map(|bytes|bytes.as_ptr()))};
  if interrupted{witnessed=original_candidate.is_some();if witnessed{assert_eq!(calls.get(),1)}c.cancel().cancel_now();assert_eq!(law["cancelled"],true);let mut effects=Vec::new();c.refreshed_turn_with_decoder(g,&mut decoder,|cx|{assert!(!state.as_ref().publish_control_frame(&mut effects,1,cx)?);Ok(())}).unwrap();assert_eq!(effects.len(),law["newEffects"].as_u64().unwrap() as usize);let denied=RetainedCloneGrant{maximum_items:0,..g};assert!(!c.refreshed_turn_with_decoder(denied,&mut decoder,|cx|state.as_ref().close_control_response(cx)).unwrap());}
  let mut closed=false;for _ in 0..1024{let done=c.refreshed_turn_with_decoder(g,&mut decoder,|cx|state.as_ref().close_control_response(cx)).unwrap();if interrupted&&original_candidate.is_some(){let home=state.as_ref().get_ref().control_frame.borrow();if home.allocation.as_ref().is_some_and(|owner|!owner.terminal_is_empty()){assert_eq!(home.candidate.as_ref().map(|bytes|bytes.as_ptr()),original_candidate,"the born candidate survives its original Source recovery")}}if done{closed=true;break}}
  assert!(closed&&state.as_ref().terminal_is_empty(),"original control frame did not retire after Source interruption");assert!(calls.get()<=law["constructorRunsAtMost"].as_u64().unwrap() as usize);c.close_decoder(&mut decoder,g);c.retire(g);if witnessed{break}
 }
 assert!(witnessed,"the clock sweep must interrupt the real Source after the frame candidate is born");
}
