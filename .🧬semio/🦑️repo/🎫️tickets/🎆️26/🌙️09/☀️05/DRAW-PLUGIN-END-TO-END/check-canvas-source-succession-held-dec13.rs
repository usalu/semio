use semio_framework_job_context::{Generation,OperationId,OriginalSourceRetirementReserve,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,InteractiveJobCloseStep};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
const FLOOR:RetainedCloneGrant=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_release_bytes:4096,maximum_depth:4,..RetainedCloneGrant{maximum_items:0,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:0}};
#[test] fn succession_preserves_live_original_reserve_and_rejects_insufficient_stock(){
 let mut job=OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,||Some(0),u64::MAX,1<<22);job.retain_dispatch().unwrap();job.birth_returns(STOCK);
 let mut slot:Box<Option<OriginalSourceRetirementReserve>>=Box::new(None);
 for _ in 0..32{if job.turn(STOCK,|cx|cx.reserve_original_source_retirement(&mut slot,FLOOR,128)).unwrap(){break}}
 assert!(slot.is_some());
 let before=job.turn(STOCK,|cx|Ok(cx.original_return_budget().unwrap().get().snapshot())).unwrap();
 let short=RetainedCloneGrant{maximum_copy_bytes:1,..STOCK};assert!(job.fixture_succeed_return_stock(short,1<<22).is_err());
 let refused=job.turn(STOCK,|cx|Ok(cx.original_return_budget().unwrap().get().snapshot())).unwrap();assert_eq!(refused.claims,before.claims);assert_eq!(refused.held_copy_bytes,before.held_copy_bytes);assert_eq!(refused.spent,before.spent);
 job.turn(STOCK,|cx|{assert!(cx.charge_retained_item(16,0,0)?);Ok(())}).unwrap();
 job.fixture_succeed_return_stock(STOCK,1<<22).unwrap();
 let after=job.turn(STOCK,|cx|Ok(cx.original_return_budget().unwrap().get().snapshot())).unwrap();assert_eq!(after.claims,before.claims);assert_eq!(after.held_copy_bytes,before.held_copy_bytes);assert_eq!(after.held_release_bytes,before.held_release_bytes);assert_eq!(after.held_fuel,before.held_fuel);assert_eq!(after.spent,RetainedCloneProgress::default());
 let quote=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_depth:1,..Default::default()};let mut done=false;
 for _ in 0..32{let step=job.retirement_turn(STOCK,|cx|cx.with_original_retirement(|cx|cx.retire_from_original_source_reserve(&mut slot,quote,4,|e|{assert!(e.performed(1)?);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:64,..Default::default()}))}))).unwrap();if matches!(step,InteractiveJobCloseStep::Complete{..}){done=true;break}}
 assert!(done&&slot.is_none());let end=job.turn(STOCK,|cx|Ok(cx.original_return_budget().unwrap().get().snapshot())).unwrap();assert_eq!(end.claims,0);assert_eq!(end.held_copy_bytes,0);job.retire_exact();
}

#[test] fn succession_preserves_partially_redeemed_reserve(){
 let mut job=OriginalJobFixtureCaller::admit(OperationId(92),Generation(9),STOCK,||Some(0),u64::MAX,1<<22);job.retain_dispatch().unwrap();job.birth_returns(STOCK);let mut slot:Box<Option<OriginalSourceRetirementReserve>>=Box::new(None);
 for _ in 0..32{if job.turn(STOCK,|cx|cx.reserve_original_source_retirement(&mut slot,FLOOR,128)).unwrap(){break}}assert!(slot.is_some());
 let quote=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_depth:1,..Default::default()};
 let partial=job.retirement_turn(STOCK,|cx|cx.with_original_retirement(|cx|cx.retire_from_original_source_reserve(&mut slot,quote,4,|e|{assert!(e.performed(1)?);Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:64,..Default::default()}))}))).unwrap();let InteractiveJobCloseStep::Pending{progress}=partial else{panic!("partial action must stay owned")};assert!(progress.copied_bytes>=64);
 let before=job.turn(STOCK,|cx|Ok(cx.original_return_budget().unwrap().get().snapshot())).unwrap();assert!(before.held_copy_bytes<FLOOR.maximum_copy_bytes+10000);
 job.fixture_succeed_return_stock(STOCK,1<<22).unwrap();let after=job.turn(STOCK,|cx|Ok(cx.original_return_budget().unwrap().get().snapshot())).unwrap();assert_eq!(after.claims,before.claims);assert_eq!(after.held_copy_bytes,before.held_copy_bytes);assert_eq!(after.held_fuel,before.held_fuel);
 let mut done=false;for _ in 0..32{let step=job.retirement_turn(STOCK,|cx|cx.with_original_retirement(|cx|cx.retire_from_original_source_reserve(&mut slot,quote,4,|e|{assert!(e.performed(1)?);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:64,..Default::default()}))}))).unwrap();if matches!(step,InteractiveJobCloseStep::Complete{..}){done=true;break}}assert!(done&&slot.is_none());job.retire_exact();
}

#[test] fn cancellation_returns_live_reserve_after_stock_successor(){let mut job=OriginalJobFixtureCaller::admit(OperationId(93),Generation(9),STOCK,||Some(0),u64::MAX,1<<22);job.retain_dispatch().unwrap();job.birth_returns(STOCK);let mut slot:Box<Option<OriginalSourceRetirementReserve>>=Box::new(None);for _ in 0..32{if job.turn(STOCK,|cx|cx.reserve_original_source_retirement(&mut slot,FLOOR,128)).unwrap(){break}}assert!(slot.is_some());job.fixture_succeed_return_stock(STOCK,1<<22).unwrap();job.cancel().cancel_now();for _ in 0..32{if job.retirement_turn(STOCK,|cx|cx.with_original_retirement(|cx|cx.release_cancelled_source_retirement(&mut slot))).unwrap(){break}}assert!(slot.is_none());job.retire_exact();}
