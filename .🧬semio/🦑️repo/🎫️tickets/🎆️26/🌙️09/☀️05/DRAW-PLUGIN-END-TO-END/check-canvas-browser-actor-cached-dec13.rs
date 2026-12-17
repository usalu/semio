use semio_framework_actor_retained_context::OriginalActorContextSlot;
use semio_framework_actor_retained_turn::{RetainedTurnInput, OriginalActorSuccession, OriginalActorTurnWork};
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepBudget};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
fn clock()->Option<u64>{Some(1)}
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:100000,maximum_copy_bytes:16777216,maximum_capacity_bytes:16777216,maximum_release_bytes:16777216,maximum_depth:128}}
fn scope(i:RetainedTurnInput)->StepBudget{StepBudget::new(i.work.fuel,i.work.absolute_deadline_us,i.grant)}
fn advance(i:&mut RetainedTurnInput,p:RetainedCloneProgress,w:u64){let r=i.return_original(p,w).unwrap();i.epoch+=1;i.grant=r.remaining;i.work.fuel=r.remaining_fuel;}
#[test]
fn cached_real_actor_preserves_source_and_dispatch_across_stock_successions(){
 let mut i=RetainedTurnInput{operation:31,generation:1,epoch:1,work:OriginalActorTurnWork{clock_binding:31,absolute_deadline_us:1000000,fuel:1000000},grant:grant()};let mut slot=OriginalActorContextSlot::empty();
 loop{let c=slot.admit_step(i,scope(i),clock);let ready=c.result.unwrap().ready;advance(&mut i,c.receipt_spent,c.work_units_spent);if ready{break}}
 let mut binding:Option<OriginalSourceBinding>=None;let mut dispatch=None;
 for tenure in 0..3{
  let mut spent=RetainedCloneProgress::default();let c=slot.dispatch_step(i,scope(i),&mut spent,clock,|cx|->Result<(),OriginalTurnFailure>{let now=cx.original_source_turn_identity().unwrap();if let Some(old)=dispatch{assert_eq!(old,now)}else{dispatch=Some(now)}if let Some(old)=binding{assert!(old.matches(cx))}else{binding=Some(OriginalSourceBinding::borrow(cx))}Ok(())});c.result.unwrap();advance(&mut i,c.receipt_spent,c.work_units_spent);
  let offered=OriginalActorSuccession{operation:i.operation,generation:i.generation,epoch:i.epoch,successor:41+tenure,grant:grant(),fuel:1000000};let c=slot.succeed_step(i,scope(i),clock,offered);assert!(c.result.unwrap().ready);assert_eq!(slot.tenure(),Some(offered.successor));i.epoch+=1;i.grant=grant();i.work.fuel=1000000;
 }
 for _ in 0..1024{if slot.terminal_is_empty(){return}let c=slot.close_step(i,scope(i));assert!(c.result.is_ok());advance(&mut i,c.receipt_spent,c.work_units_spent)}panic!("actor close stalled")
}

#[test]
fn cached_real_actor_succession_with_preissued_return(){
 use semio_framework_job::OriginalCallerReturnPlace;
 let mut i=RetainedTurnInput{operation:31,generation:1,epoch:1,work:OriginalActorTurnWork{clock_binding:31,absolute_deadline_us:1000000,fuel:1000000},grant:grant()};let mut slot=OriginalActorContextSlot::empty();
 loop{let c=slot.admit_step(i,scope(i),clock);let ready=c.result.unwrap().ready;advance(&mut i,c.receipt_spent,c.work_units_spent);if ready{break}}
 let mut cell=0u64;let address=&mut cell as *mut u64 as usize;let mut place=OriginalCallerReturnPlace::empty();let mut preissued=false;
 for _ in 0..64{let mut spent=RetainedCloneProgress::default();let c=slot.dispatch_step(i,scope(i),&mut spent,clock,|cx|->Result<(),OriginalTurnFailure>{if !place.is_admitted(){place.admit_sized(cx,address,8)?;}else if !preissued{preissued=place.preissue_capture(cx,address,8)?;if preissued{cell=7}}Ok(())});c.result.unwrap();advance(&mut i,c.receipt_spent,c.work_units_spent);if preissued{break}}
 assert!(preissued);let offered=OriginalActorSuccession{operation:i.operation,generation:i.generation,epoch:i.epoch,successor:41,grant:grant(),fuel:1000000};let c=slot.succeed_step(i,scope(i),clock,offered);let succeeded=c.result.as_ref().is_ok_and(|r|r.ready);assert!(succeeded,"a preissued return survives succession");if succeeded{i.epoch+=1;i.grant=grant();i.work.fuel=1000000}else{advance(&mut i,c.receipt_spent,c.work_units_spent)}
 for _ in 0..64{if place.terminal_is_empty(){break}let mut spent=RetainedCloneProgress::default();let c=slot.dispatch_step(i,scope(i),&mut spent,clock,|cx|->Result<(),OriginalTurnFailure>{place.settle_return(cx)?;Ok(())});c.result.unwrap();advance(&mut i,c.receipt_spent,c.work_units_spent)}assert!(place.terminal_is_empty());assert_eq!(cell,7);
 for _ in 0..1024{if slot.terminal_is_empty(){return}let c=slot.close_step(i,scope(i));assert!(c.result.is_ok());advance(&mut i,c.receipt_spent,c.work_units_spent)}panic!("actor close stalled")
}
