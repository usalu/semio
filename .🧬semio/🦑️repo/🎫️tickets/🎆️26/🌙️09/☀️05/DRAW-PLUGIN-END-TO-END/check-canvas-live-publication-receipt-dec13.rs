use semio_framework_job_context::{Generation,OperationId,OriginalSourceRetirementReserve,RetainedCloneGrant,InteractiveJobCloseStep};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
const FLOOR:RetainedCloneGrant=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_release_bytes:4096,maximum_depth:4,..RetainedCloneGrant{maximum_items:0,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:0}};
fn make_job(id:u64)->OriginalJobFixtureCaller{let mut job=OriginalJobFixtureCaller::admit(OperationId(id),Generation(1),STOCK,||Some(0),u64::MAX,1<<22);job.retain_dispatch().unwrap();job.birth_returns(STOCK);job}
fn reserve(job:&mut OriginalJobFixtureCaller,slot:&mut Box<Option<OriginalSourceRetirementReserve>>){for _ in 0..32{if job.turn(STOCK,|cx|cx.reserve_original_source_retirement(slot,FLOOR,128)).unwrap(){break}}assert!(slot.is_some())}
fn finish(job:&mut OriginalJobFixtureCaller,slot:&mut Box<Option<OriginalSourceRetirementReserve>>,outcome:&mut Box<Option<bool>>){for _ in 0..32{let step=job.turn(STOCK,|cx|cx.fixture_publish_from_original_source_reserve(slot,outcome,8,||panic!("publication replay"))).unwrap();if matches!(step,InteractiveJobCloseStep::Complete{..}){break}}assert!(slot.is_none())}
#[test] fn preflight_denies_then_success_is_durable_across_pending_settlement(){
 let mut job=make_job(201);let mut slot=Box::new(None);let mut outcome=Box::new(None);reserve(&mut job,&mut slot);let mut count=0;
 let short=RetainedCloneGrant{maximum_copy_bytes:1,..STOCK};let step=job.turn(short,|cx|cx.fixture_publish_from_original_source_reserve(&mut slot,&mut outcome,8,||{count+=1;true})).unwrap();assert!(matches!(step,InteractiveJobCloseStep::Pending{..}));assert_eq!(count,0);assert_eq!(*outcome,None);
 let step=job.turn(STOCK,|cx|cx.fixture_publish_from_original_source_reserve(&mut slot,&mut outcome,8,||{count+=1;true})).unwrap();assert!(matches!(step,InteractiveJobCloseStep::Pending{..}));assert_eq!(count,1);assert_eq!(*outcome,Some(true));assert!(slot.is_some());
 let mut foreign=make_job(202);let result=foreign.turn(STOCK,|cx|cx.fixture_publish_from_original_source_reserve(&mut slot,&mut outcome,8,||panic!("foreign replay")));assert!(result.is_err());foreign.retire_exact();assert_eq!(*outcome,Some(true));
 *outcome=Some(false);assert!(job.turn(STOCK,|cx|cx.fixture_publish_from_original_source_reserve(&mut slot,&mut outcome,8,||panic!("tampered outcome"))).is_err());*outcome=Some(true);
 let mut other=Box::new(Some(true));assert!(job.turn(STOCK,|cx|cx.fixture_publish_from_original_source_reserve(&mut slot,&mut other,8,||panic!("moved outcome"))).is_err());
 finish(&mut job,&mut slot,&mut outcome);assert_eq!(count,1);job.retire_exact();
}
#[test] fn failed_platform_is_terminal_and_not_replayed(){
 let mut job=make_job(203);let mut slot=Box::new(None);let mut outcome=Box::new(None);reserve(&mut job,&mut slot);let mut count=0;
 let step=job.turn(STOCK,|cx|cx.fixture_publish_from_original_source_reserve(&mut slot,&mut outcome,8,||{count+=1;false})).unwrap();assert!(matches!(step,InteractiveJobCloseStep::Pending{..}));assert_eq!(*outcome,Some(false));finish(&mut job,&mut slot,&mut outcome);assert_eq!(count,1);job.retire_exact();
}

#[test] fn exact_success_copy_differs_from_failure_and_cancel_can_drain(){
 let mut observed=[0usize;2];
 for (i,accepted) in [false,true].into_iter().enumerate(){
  let mut job=make_job(210+i as u64);let mut slot=Box::new(None);let mut outcome=Box::new(None);reserve(&mut job,&mut slot);
  job.turn(STOCK,|cx|cx.fixture_publish_from_original_source_reserve(&mut slot,&mut outcome,8,||accepted)).unwrap();
  if accepted{job.cancel().cancel_now();}
  let next=job.retirement_turn(STOCK,|cx|cx.with_original_retirement(|cx|cx.fixture_publish_from_original_source_reserve(&mut slot,&mut outcome,8,||panic!("settlement replay")))).unwrap();
  let InteractiveJobCloseStep::Pending{progress}=next else{panic!("expected settled pending")};observed[i]=progress.copied_bytes;assert!(observed[i]>8);
  for _ in 0..32{let step=job.retirement_turn(STOCK,|cx|cx.with_original_retirement(|cx|cx.fixture_publish_from_original_source_reserve(&mut slot,&mut outcome,8,||panic!("close replay")))).unwrap();if matches!(step,InteractiveJobCloseStep::Complete{..}){break}}
  assert!(slot.is_none());assert_eq!(*outcome,Some(accepted));job.retire_exact();
 }
 assert_eq!(observed[1]-observed[0],8);
}

#[test] fn cancellation_before_entry_does_not_call_platform(){
 let mut job=make_job(220);let mut slot=Box::new(None);let mut outcome=Box::new(None);reserve(&mut job,&mut slot);job.cancel().cancel_now();let mut called=false;
 let step=job.retirement_turn(STOCK,|cx|cx.with_original_retirement(|cx|cx.fixture_publish_from_original_source_reserve(&mut slot,&mut outcome,8,||{called=true;true}))).unwrap();assert!(matches!(step,InteractiveJobCloseStep::Pending{..}));assert!(!called);assert_eq!(*outcome,None);
 for _ in 0..32{if job.retirement_turn(STOCK,|cx|cx.with_original_retirement(|cx|cx.release_cancelled_source_retirement(&mut slot))).unwrap(){break}}assert!(slot.is_none());job.retire_exact();
}

#[test] fn actual_return_supplier_refuses_competing_borrow_then_settles_without_replay(){
 use semio_framework_job_context::{StepBudget,RetainedCloneProgress};
 let mut job=make_job(230);let mut slot=Box::new(None);let mut outcome=Box::new(None);reserve(&mut job,&mut slot);let mut count=0;
 let step=job.turn(STOCK,|cx|{
  let published=cx.fixture_publish_from_original_source_reserve(&mut slot,&mut outcome,8,||{count+=1;true})?;
  let mut sequence=0;let mut spent=RetainedCloneProgress::default();let parent=cx.original_source_parent()?;
  let contended=parent.borrow_context(StepBudget::new(1<<20,u64::MAX,STOCK),||Some(0),&mut sequence,&mut spent);
  assert!(contended.is_err(),"the actual same Source supplier must refuse a second owner");
  Ok(published)
 }).unwrap();assert!(matches!(step,InteractiveJobCloseStep::Pending{..}));assert_eq!(*outcome,Some(true));assert_eq!(count,1);
 finish(&mut job,&mut slot,&mut outcome);assert_eq!(count,1);job.retire_exact();
}

#[test] fn panic_keeps_uncertain_presentation_from_replay_or_cancel_release(){
 let mut job=make_job(240);let mut slot=Box::new(None);let mut outcome=Box::new(None);reserve(&mut job,&mut slot);let mut called=0;
 let before=job.turn(STOCK,|cx|Ok(cx.original_return_budget().unwrap().get().snapshot())).unwrap();
 let panic=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let _=job.turn(STOCK,|cx|cx.fixture_publish_from_original_source_reserve(&mut slot,&mut outcome,8,||{called+=1;panic!("fixture uncertain platform") }));}));assert!(panic.is_err());assert_eq!(called,1);assert_eq!(*outcome,None);
 let after=job.turn(STOCK,|cx|Ok(cx.original_return_budget().unwrap().get().snapshot())).unwrap();assert_eq!(after.claims,before.claims);assert_eq!(after.held_copy_bytes,before.held_copy_bytes);assert_eq!(after.held_fuel,before.held_fuel);assert_eq!(after.spent,before.spent);assert_eq!(after.work,before.work);
 assert!(job.turn(STOCK,|cx|cx.fixture_publish_from_original_source_reserve(&mut slot,&mut outcome,8,||{called+=1;true})).is_err());assert_eq!(called,1);job.cancel().cancel_now();
 assert!(!job.retirement_turn(STOCK,|cx|cx.release_cancelled_source_retirement(&mut slot)).unwrap());assert!(slot.is_some());
 std::mem::forget(slot);std::mem::forget(job);
}
