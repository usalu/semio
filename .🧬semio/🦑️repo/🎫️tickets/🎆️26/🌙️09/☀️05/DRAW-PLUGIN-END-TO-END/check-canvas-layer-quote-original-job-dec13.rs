use semio_framework_job_context::{Generation, OperationId, OriginalRetainedReceipt, OriginalSourceTurnIdentity, RetainedCloneGrant, RetainedCloneProgress, receive_original_retained_work};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, ValueError};
use quote::{CanvasLayerQuoteCursor, CanvasLayerPaidQuoteStep};

const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
fn caller(operation:OperationId,generation:Generation)->OriginalJobFixtureCaller {
 let mut c=OriginalJobFixtureCaller::admit(operation,generation,STOCK,||Some(0),u64::MAX,1<<22);
 c.retain_dispatch().unwrap();c.birth_returns(STOCK);c
}
fn run(c:&mut OriginalJobFixtureCaller, cursor:&mut CanvasLayerQuoteCursor<'_>, expected:OriginalSourceTurnIdentity, op:OperationId, generation:Generation, receipt:&mut Option<OriginalRetainedReceipt>, grant:RetainedCloneGrant)->Result<bool,semio_framework_job_context::OriginalTurnFailure>{
 c.turn(grant,|cx|{
  let turn=cx.original_source_turn_identity().ok_or_else(||ValueError::invariant("missing Source"))?;
  if turn.issuer()!=expected.issuer() || cx.operation()!=op || cx.generation()!=generation {return Err(ValueError::invariant("quote Source changed").into())}
  let bytes=std::mem::size_of::<CanvasLayerQuoteCursor<'_>>();
  let result=cx.with_original_source_effect(grant,|_,effect|{
   cursor.step_paid(||{
    let g=effect.grant();
    if g.maximum_items<1 || g.maximum_copy_bytes<bytes || g.maximum_depth<1 {return Ok::<bool,ValueError>(false)}
    effect.performed(1)
   })
  })?;
  let Some((result,work))=result else{return Ok(false)};
  let result=result?;
  if matches!(result,CanvasLayerPaidQuoteStep::Blocked){assert_eq!(work,0);return Ok(false)}
  assert_eq!(work,1);
  let progress=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};
  receipt.as_mut().unwrap().record(progress)?;
  receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;
  let before_recipient=cx.retained_progress();
  let before=cx.original_return_budget().unwrap().get().snapshot().spent;
  assert!(cx.settle_original_retained_receipt(receipt.as_mut().unwrap())?);
  assert_eq!(cx.original_return_budget().unwrap().get().snapshot().spent,before.checked_add(progress)?);
  assert_eq!(cx.retained_progress(),before_recipient.checked_add(progress)?);
  Ok(true)
 })
}
#[test]
fn scan_is_denied_without_progress_then_resumes_on_same_original_source(){
 let op=OperationId(91);let generation=Generation(9);let mut c=caller(op,generation);let mut other=caller(op,generation);let mut different=caller(op,Generation(10));
 let layer:CanvasLayer=serde_json::from_str(r#"{"groups":[{"id":"g","opacity":1.0,"blendMode":"normal"}]}"#).unwrap();
 let mut scan=CanvasLayerQuoteCursor::new(&layer);let mut reference=CanvasLayerQuoteCursor::new(&layer);let mut receipt=None;
 let origin=c.turn(STOCK,|cx|{assert!(cx.reserve_original_retained_receipt(&mut receipt,STOCK)?);Ok(cx.original_source_turn_identity().unwrap())}).unwrap();
 let short=RetainedCloneGrant{maximum_copy_bytes:0,..STOCK};
 assert!(!run(&mut c,&mut scan,origin,op,generation,&mut receipt,short).unwrap());
 assert!(!receipt.as_ref().unwrap().has_actual());
 assert!(run(&mut other,&mut scan,origin,op,generation,&mut receipt,STOCK).is_err());
 assert!(run(&mut c,&mut scan,origin,op,Generation(10),&mut receipt,STOCK).is_err());
 assert!(run(&mut different,&mut scan,origin,op,generation,&mut receipt,STOCK).is_err());
 assert!(run(&mut c,&mut scan,origin,op,generation,&mut receipt,STOCK).unwrap());
 assert!(receipt.as_ref().unwrap().is_settled());
 c.turn(STOCK,|cx|{assert!(cx.close_original_retained_receipt(&mut receipt)?);Ok(())}).unwrap();
 c.turn(STOCK,|cx|{assert!(cx.reserve_original_retained_receipt(&mut receipt,STOCK)?);Ok(())}).unwrap();
 assert!(run(&mut c,&mut scan,origin,op,generation,&mut receipt,STOCK).unwrap());
 c.turn(STOCK,|cx|{assert!(cx.close_original_retained_receipt(&mut receipt)?);Ok(())}).unwrap();
 for _ in 0..2 {reference.step_paid(||Ok::<bool,()>(true)).unwrap();}
 loop {let a=scan.step_paid(||Ok::<bool,()>(true)).unwrap();let b=reference.step_paid(||Ok::<bool,()>(true)).unwrap();assert_eq!(a,b);if matches!(a,CanvasLayerPaidQuoteStep::Advanced(Ok(quote::CanvasLayerQuoteStep::Complete(_)))) {break}}
 c.retire(STOCK);other.retire(STOCK);different.retire(STOCK);
}
