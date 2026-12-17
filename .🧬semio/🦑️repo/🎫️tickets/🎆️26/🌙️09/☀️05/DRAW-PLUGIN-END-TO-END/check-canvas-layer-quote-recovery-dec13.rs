use semio_framework_job_context::{Generation, OperationId, OriginalRetainedReceipt, OriginalSourceTurnIdentity, RetainedCloneGrant, RetainedCloneProgress, receive_original_retained_work};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, ValueError};
use quote::{CanvasLayerQuoteCursor, CanvasLayerPaidQuoteStep};

const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};
fn caller(operation:OperationId,generation:Generation)->OriginalJobFixtureCaller {
 let mut c=OriginalJobFixtureCaller::admit(operation,generation,STOCK,||Some(0),u64::MAX,1<<22);
 c.retain_dispatch().unwrap();c.birth_returns(STOCK);c
}

struct QuoteCustody<'a> { cursor: CanvasLayerQuoteCursor<'a>, receipt: Option<OriginalRetainedReceipt> }

#[test]
fn receipt_captured_within_effect_recovers_after_interruption(){
 let mut c=caller(OperationId(91),Generation(9));
 let layer:CanvasLayer=serde_json::from_str(r#"{"id":"owned"}"#).unwrap();
 let mut owner=QuoteCustody{cursor:CanvasLayerQuoteCursor::new(&layer),receipt:None};
 let bytes=std::mem::size_of::<CanvasLayerQuoteCursor<'_>>();
 let progress=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};
 c.turn(STOCK,|cx|{assert!(cx.reserve_original_retained_receipt(&mut owner.receipt,STOCK)?);Ok(())}).unwrap();
 let panic=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{
  let _=c.turn(STOCK,|cx|->Result<(),semio_framework_job_context::OriginalTurnFailure>{
   cx.with_original_source_effect(STOCK,|_,effect|{
    let next=owner.cursor.step_paid(||effect.performed(1)).unwrap();
    assert!(matches!(next,CanvasLayerPaidQuoteStep::Advanced(Ok(_))));
    owner.receipt.as_mut().unwrap().record(progress).unwrap();
    panic!("interruption after capture");
   })?;
   Ok(())
  });
 }));
 assert!(panic.is_err());assert!(owner.receipt.as_ref().unwrap().has_actual());
 c.turn(STOCK,|cx|{
  let before=cx.original_return_budget().unwrap().get().snapshot().spent;
  let received=cx.retained_progress();
  assert!(cx.settle_original_retained_receipt(owner.receipt.as_mut().unwrap())?);
  assert_eq!(cx.retained_progress(),received.checked_add(progress)?);
  assert_eq!(cx.original_return_budget().unwrap().get().snapshot().spent,before.checked_add(progress)?);
  assert!(cx.settle_original_retained_receipt(owner.receipt.as_mut().unwrap())?);
  assert!(cx.close_original_retained_receipt(&mut owner.receipt)?);
  Ok(())
 }).unwrap();
 c.retire(STOCK);
}

#[test]
fn caught_interruption_returns_work_before_later_receipt_settlement(){
 let mut c=caller(OperationId(91),Generation(9));
 let layer:CanvasLayer=serde_json::from_str(r#"{"id":"owned"}"#).unwrap();
 let mut owner=QuoteCustody{cursor:CanvasLayerQuoteCursor::new(&layer),receipt:None};
 let bytes=std::mem::size_of::<CanvasLayerQuoteCursor<'_>>();
 let progress=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};
 c.turn(STOCK,|cx|{assert!(cx.reserve_original_retained_receipt(&mut owner.receipt,STOCK)?);Ok(())}).unwrap();
 let outer=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{
  let _=c.turn(STOCK,|cx|->Result<(),semio_framework_job_context::OriginalTurnFailure>{
   let (caught,work)=cx.with_original_source_effect(STOCK,|_,effect|{
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{
     assert!(matches!(owner.cursor.step_paid(||effect.performed(1)).unwrap(),CanvasLayerPaidQuoteStep::Advanced(Ok(_))));
     owner.receipt.as_mut().unwrap().record(progress).unwrap();
     panic!("interruption inside captured action");
    }))
   })?.unwrap();
   assert!(caught.is_err());assert_eq!(work,1);
   receive_original_retained_work::<ValueError>(cx,RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work})?;
   panic!("interruption after Work received");
  });
 }));
 assert!(outer.is_err());assert!(owner.receipt.as_ref().unwrap().has_actual());
 c.turn(STOCK,|cx|{
  let before=cx.original_return_budget().unwrap().get().snapshot().spent;
  let recipient=cx.retained_progress();
  assert!(cx.settle_original_retained_receipt(owner.receipt.as_mut().unwrap())?);
  assert_eq!(cx.retained_progress(),recipient.checked_add(progress)?);
  assert_eq!(cx.original_return_budget().unwrap().get().snapshot().spent,before.checked_add(progress)?);
  assert!(cx.close_original_retained_receipt(&mut owner.receipt)?);Ok(())
 }).unwrap();
 c.retire(STOCK);
}
