use super::*;
thread_local!{static BANK:std::cell::RefCell<semio_framework_value_testing_admission::EffectBank>=std::cell::RefCell::new(semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::Wallet::new(full(),1<<40)));}
fn full()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64}}
fn fx<T>(grant:RetainedCloneGrant,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->T)->T{BANK.with(|bank|{let mut bank=bank.borrow_mut();let mut run=Some(run);let mut slot=None;let(poll,_)=semio_framework_value_testing_admission::driven::<ValueError>(&mut bank,full(),1<<20,|effect,reply,_|{slot=Some(run.take().unwrap()(&mut effect.nested(grant)));Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))});match poll{RetainedWorkPoll::Complete(turn)=>turn.result.unwrap(),_=>panic!("effect pending")};slot.unwrap()})}
fn receipt(p:RetainedCloneProgress,heap:semio_framework_trace::HeapAllocationObservation,g:RetainedCloneGrant){assert!(p.fits(g));assert_eq!((heap.requested_bytes,heap.released_bytes),(p.retained_capacity_bytes,p.released_bytes));}
fn frame_step<const N:usize>(owner:&mut ControlFrameReceiver<N>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
 let grant=effect.grant();let Some(length)=owner.allocation_needed()else{return owner.advance(effect)};
 if !fits(RetirementDemand{copy_bytes:2*size_of::<Option<Vec<u8>>>()+size_of::<Stage>(),capacity_bytes:length,depth:1,..Default::default()},grant){return Ok(RetainedCloneStep::Progress(Default::default()))}
 let mut bytes=Vec::new();bytes.try_reserve_exact(length).unwrap();let capacity=bytes.capacity();let mut candidate=Some(bytes);let step=owner.install_backing(&mut candidate,grant)?;let mut progress=step.progress();progress.retained_capacity_bytes=capacity;Ok(RetainedCloneStep::Progress(progress))
}
fn close(owner:&mut ControlFrameReceiver<62>){owner.begin_close();for _ in 0..100{if owner.terminal_is_empty(){return}let d=owner.close_demand(full().maximum_copy_bytes).unwrap();let refused=RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes.saturating_sub(1),..full()};let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||fx(refused,|e|owner.close_step(e)).unwrap());assert_eq!(step.progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||fx(full(),|e|owner.close_step(e)).unwrap());receipt(step.progress(),heap,full());}panic!("control close stalled")}
fn retire(wire:Vec<u8>){let mut owner=ControlledRetirement::retain(wire);for _ in 0..100{if owner.terminal_is_empty(){return}let result=fx(full(),|e|owner.step(full().maximum_copy_bytes,e));match result{RetainedWorkPoll::Complete(turn)=>{turn.result.unwrap();},_=>panic!("wire retirement pending")}}panic!("wire retirement stalled")}

/// 🧪️ The original receiving effect preserves the independent frame and paid partial cleanup.
#[test]
fn funded_control_frame_preserves_golden_and_retires_each_prefix(){
 BANK.with(|_|());
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let hex=fixture["frameHex"].as_str().unwrap();let bytes=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect::<Vec<_>>();let frame:[u8;62]=bytes.try_into().unwrap();assert_eq!(frame.len(),fixture["frameBytes"].as_u64().unwrap() as usize);
 let denied=RetainedCloneGrant{maximum_items:0,..full()};assert!(ControlFrameReceiver::capture(&frame,denied).is_none());
 for cut in 0..=2{let(mut owner,_)=ControlFrameReceiver::capture(&frame,full()).unwrap();for _ in 0..cut{let d=owner.next_demand(full().maximum_copy_bytes).unwrap();let refused=RetainedCloneGrant{maximum_items:0,..full()};let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||fx(refused,|e|frame_step(&mut owner,e)).unwrap());assert_eq!(step.progress(),Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(fits(d,full()));let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||fx(full(),|e|frame_step(&mut owner,e)).unwrap());receipt(step.progress(),heap,full());}if cut<2{close(&mut owner)}else{assert!(owner.ready());assert!(owner.take_wire(denied).unwrap().is_none());let(wire,p)=owner.take_wire(full()).unwrap().unwrap();assert_eq!(wire,frame);assert!(p.fits(full()));retire(wire);assert!(owner.terminal_is_empty());}}
}

/// 🧪️ One bounded owner sends the exact chosen frame length without padding.
#[test]
fn bounded_control_frame_accepts_shorter_wire_and_rejects_overflow(){
 let frame=[1u8,2,3,4,5];
 assert!(ControlFrameReceiver::<8>::capture_slice(&[0;9],full()).is_none());
 let(mut owner,_)=ControlFrameReceiver::<8>::capture_slice(&frame,full()).unwrap();
 for _ in 0..4{if owner.ready(){break}fx(full(),|effect|frame_step(&mut owner,effect)).unwrap();}
 assert!(owner.ready());let(wire,_)=owner.take_wire(full()).unwrap().unwrap();assert_eq!(wire,frame);retire(wire);assert!(owner.terminal_is_empty());
}
