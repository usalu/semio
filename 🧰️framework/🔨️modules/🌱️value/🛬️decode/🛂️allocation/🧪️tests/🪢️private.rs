//! 🪢️ Native-only forwarded frame state law.
use crate::{eff,ValueError,NativeAllocationEvent as Event};
#[test]
fn forwarded_frame_retains_owned_output_and_pending_original_work(){
 use crate::native_decoding::{NativeForwardedDecodeFrame,NativeDecodeRetirementRecipient};
 let mut recipient=NativeDecodeRetirementRecipient::new();let mut receipt=None;let mut observer=|_|true;let mut allocation=crate::NativeAllocationAuthority::new(eff::Port(|_:Event|Ok(())));let mut work=crate::OriginalWorkAuthority::new(eff::Producer{maximum:u64::MAX});
 let output=Box::new(73u64);let pointer=std::ptr::from_ref(output.as_ref());
 let failure=allocation.with_send_loan(&mut (),|allocation_loan|work.with_loan(&mut (),|work_loan|{let mut frame=NativeForwardedDecodeFrame::begin(&mut receipt,128,&mut observer,allocation_loan,&mut recipient).unwrap();
  let answer=frame.scope(|control|control.with_work_recipient(work_loan,|control|{assert!(control.prepare_work(1)?);control.depth=1;Ok::<_,ValueError>(output)}));
  let failure=answer.unwrap_err();assert_eq!(std::ptr::from_ref(failure.output.as_ref().unwrap().as_ref()),pointer);assert!(failure.operation.is_none());assert!(failure.context.is_some());assert!(failure.receipt_refusal.is_none());
  drop(frame);failure}).unwrap()).unwrap();
 assert!(receipt.as_ref().unwrap().has_pending_work());
 allocation.with_send_loan(&mut (),|allocation_loan|work.with_loan(&mut (),|work_loan|{let mut frame=NativeForwardedDecodeFrame::begin(&mut receipt,128,&mut observer,allocation_loan,&mut recipient).unwrap();
  frame.scope(|control|control.with_work_recipient(work_loan,|control|control.cancel_work())).unwrap();drop(frame);}).unwrap()).unwrap();
 assert!(!receipt.as_ref().unwrap().has_pending_work());drop(failure);assert!(allocation.into_port().is_ok());assert!(work.into_recipient().is_ok());
}

