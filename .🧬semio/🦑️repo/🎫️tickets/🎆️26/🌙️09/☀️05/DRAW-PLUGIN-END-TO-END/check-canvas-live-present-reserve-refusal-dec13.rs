use semio_framework_job_context::{Generation,OperationId,OriginalSourceRetirementReserve,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,InteractiveJobCloseStep};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
const FLOOR:RetainedCloneGrant=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_release_bytes:4096,maximum_depth:4,..RetainedCloneGrant{maximum_items:0,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:0}};
#[test] fn retirement_reserve_does_not_authorize_live_presentation(){
 let mut job=OriginalJobFixtureCaller::admit(OperationId(101),Generation(1),STOCK,||Some(0),u64::MAX,1<<22);job.retain_dispatch().unwrap();job.birth_returns(STOCK);
 let mut slot:Box<Option<OriginalSourceRetirementReserve>>=Box::new(None);
 for _ in 0..32{if job.turn(STOCK,|cx|cx.reserve_original_source_retirement(&mut slot,FLOOR,128)).unwrap(){break}}assert!(slot.is_some());
 let quote=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_depth:1,..Default::default()};
 let mut invoked=false;let r=job.turn(STOCK,|cx|cx.retire_from_original_source_reserve(&mut slot,quote,4,|e|{invoked=true;assert!(e.performed(1)?);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:64,..Default::default()}))})).unwrap();
 assert!(matches!(r,InteractiveJobCloseStep::Pending{progress} if progress==Default::default()));assert!(!invoked);assert!(slot.is_some());
 for _ in 0..32{let step=job.retirement_turn(STOCK,|cx|cx.with_original_retirement(|cx|cx.retire_from_original_source_reserve(&mut slot,quote,4,|e|{assert!(e.performed(1)?);Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:64,..Default::default()}))}))).unwrap();if matches!(step,InteractiveJobCloseStep::Complete{..}){break}}
 assert!(slot.is_none());job.retire_exact();
}
