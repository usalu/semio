
use semio_framework_job_context::{Generation, OperationId, OriginalRetainedReceipt, RetainedCloneGrant, RetainedCloneProgress, receive_original_retained_work};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, ValueError};
const JOB_STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};

fn paid_dock_step<'a>(caller:&mut OriginalJobFixtureCaller, probe:&mut candidate::DockStackBodyProbe<'a>, owner:&mut Option<OriginalRetainedReceipt>, grant:RetainedCloneGrant)->candidate::DockBodyProbeStep<'a> {
 caller.turn(grant,|cx|{
  let bytes=std::mem::size_of::<candidate::DockStackBodyProbe<'_>>().checked_mul(2).unwrap();
  let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|{
   let g=effect.grant();
   if g.maximum_items<2||g.maximum_copy_bytes<bytes||g.maximum_depth<1||!effect.performed(1)? {return Ok::<_,ValueError>(candidate::DockBodyProbeStep::Blocked)}
   let mut staged=*probe;
   let step=staged.step(||Ok::<bool,ValueError>(true))?;
   *probe=staged;
   Ok(step)
  })? else {return Ok(candidate::DockBodyProbeStep::Blocked)};
  let result=result?;
  if matches!(result,candidate::DockBodyProbeStep::Blocked){assert_eq!(work,0);return Ok(result)}
  assert_eq!(work,1);
  let progress=RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()};
  owner.as_mut().unwrap().record(progress)?;
  receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;
  let source_before=cx.original_return_budget().unwrap().get().snapshot().spent;
  let recipient_before=cx.retained_progress();
  assert!(cx.settle_original_retained_receipt(owner.as_mut().unwrap())?);
  assert_eq!(cx.retained_progress(),recipient_before.checked_add(progress)?);
  assert_eq!(cx.original_return_budget().unwrap().get().snapshot().spent,source_before.checked_add(progress)?);
  Ok(result)
 }).unwrap()
}
#[test]
fn original_job_meters_each_dock_probe_turn_and_resumes_after_denial() {
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),JOB_STOCK,||Some(0),u64::MAX,1<<22);
 caller.retain_dispatch().unwrap();caller.birth_returns(JOB_STOCK);
 let dock=dock();let path=[1,1];let bounds=Rect::new(-13.0,11.0,240.0,90.0);
 let expected=dock.stack_body_on_path(bounds,&path);let mut probe=candidate::DockStackBodyProbe::new(&dock,bounds,&path);
 let mut receipt=None;let mut steps=0;
 let actual=loop {
  caller.turn(JOB_STOCK,|cx|{assert!(cx.reserve_original_retained_receipt(&mut receipt,JOB_STOCK)?);Ok(())}).unwrap();
  let denied=RetainedCloneGrant{maximum_copy_bytes:0,..JOB_STOCK};
  assert!(matches!(paid_dock_step(&mut caller,&mut probe,&mut receipt,denied),candidate::DockBodyProbeStep::Blocked));
  assert!(!receipt.as_ref().unwrap().has_actual());
  let result=paid_dock_step(&mut caller,&mut probe,&mut receipt,JOB_STOCK);steps+=1;
  assert!(receipt.as_ref().unwrap().is_settled());
  caller.turn(JOB_STOCK,|cx|{assert!(cx.close_original_retained_receipt(&mut receipt)?);Ok(())}).unwrap();
  match result {candidate::DockBodyProbeStep::Pending=>{},candidate::DockBodyProbeStep::Complete(value)=>break value,_=>panic!("paid")}
 };
 assert!(steps>10);assert_eq!(actual.map(|(_,active,body)|(active,body)),expected.map(|(_,active,body)|(active,body)));
 caller.retire(JOB_STOCK);
}
#[cfg(feature="probe_borrow_check")]
fn dock_cannot_change_while_probe_borrows_it(){
 let mut dock=dock();let path=[1,1];let mut probe=candidate::DockStackBodyProbe::new(&dock,Rect::new(0.0,0.0,10.0,10.0),&path);
 dock.maximized_stack=Some(vec![0]);
 let _=probe.step(||Ok::<bool,()>(true));
}
