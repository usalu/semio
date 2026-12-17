use receipt::OriginalRetainedReceipt;
impl StepContext<'_>{fn retained_progress(&self)->RetainedCloneProgress{*self.retained_progress}}
#[derive(Default)]struct Decoder{frame:Option<ValueError>}
impl Decoder{fn frame_receipt_slot_mut(&mut self)->&mut Option<ValueError>{&mut self.frame}}
#[derive(Debug,PartialEq,Eq)]enum UiDocumentFramePhase{Paint,Fault}
struct UiDocumentFrameCursor{native_frame_receipt_action:Option<receipt::OriginalRetainedReceipt>,native_frame_receipt:Option<P>,native_decoder:Decoder,phase:UiDocumentFramePhase}
fn canvas_cursor()->UiDocumentFrameCursor{UiDocumentFrameCursor{native_frame_receipt_action:None,native_frame_receipt:None,native_decoder:Decoder::default(),phase:UiDocumentFramePhase::Paint}}

#[test]
fn renderer_receipt_driver_resumes_and_closes_without_duplicate_debit(){
 let source=Parent(OriginalSourceTurnIssuer::new());let mut budget=budget();let mut total=P::default();let mut cursor=canvas_cursor();
 {let mut cx=turn(&source,&mut budget,&mut total);assert!(cx.reserve_original_retained_receipt(&mut cursor.native_frame_receipt_action,STOCK).unwrap());cursor.native_frame_receipt=Some(RECEIPT);}
 let before=total;
 {let mut cx=turn(&source,&mut budget,&mut total);cx.grant.maximum_copy_bytes=0;let(state,progress)=cursor.advance_canvas_frame_receipt(&mut cx,false);assert_eq!((state,progress),(CanvasFrameReceiptDrive::Pending,P::default()));}
 assert_eq!(total,before);assert!(cursor.native_frame_receipt.is_some());
 {let mut cx=turn(&source,&mut budget,&mut total);let(state,progress)=cursor.advance_canvas_frame_receipt(&mut cx,false);assert_eq!((state,progress),(CanvasFrameReceiptDrive::Pending,RECEIPT));}
 let posted=before.checked_add(RECEIPT).unwrap();assert_eq!(total,posted);assert_eq!(budget.state.spent,posted);assert!(cursor.native_frame_receipt_action.as_ref().unwrap().is_settled());
 {let mut cx=turn(&source,&mut budget,&mut total);let(state,_)=cursor.advance_canvas_frame_receipt(&mut cx,true);assert_eq!(state,CanvasFrameReceiptDrive::Ready);}
 assert!(cursor.native_frame_receipt.is_none()&&cursor.native_frame_receipt_action.is_none());assert_eq!(budget.state.spent,total);
}

#[test]
fn renderer_receipt_driver_refuses_foreign_source_without_discard(){
 let source=Parent(OriginalSourceTurnIssuer::new());let foreign=Parent(OriginalSourceTurnIssuer::new());let mut budget=budget();let mut total=P::default();let mut cursor=canvas_cursor();
 {let mut cx=turn(&source,&mut budget,&mut total);assert!(cx.reserve_original_retained_receipt(&mut cursor.native_frame_receipt_action,STOCK).unwrap());cursor.native_frame_receipt=Some(RECEIPT);}
 let before=total;{let mut cx=turn(&foreign,&mut budget,&mut total);assert_eq!(cursor.advance_canvas_frame_receipt(&mut cx,false).0,CanvasFrameReceiptDrive::Blocked);}
 assert_eq!(total,before);assert_eq!(budget.state.spent,before);assert!(cursor.native_frame_receipt.is_some()&&cursor.native_frame_receipt_action.is_some()&&cursor.native_decoder.frame.is_some());assert_eq!(cursor.phase,UiDocumentFramePhase::Fault);
}

#[test]
fn renderer_receipt_driver_closes_unfilled_action_on_cancel(){
 let source=Parent(OriginalSourceTurnIssuer::new());let mut budget=budget();let mut total=P::default();let mut cursor=canvas_cursor();
 {let mut cx=turn(&source,&mut budget,&mut total);assert!(cx.reserve_original_retained_receipt(&mut cursor.native_frame_receipt_action,STOCK).unwrap());assert_eq!(cursor.advance_canvas_frame_receipt(&mut cx,false).0,CanvasFrameReceiptDrive::Idle);assert_eq!(cursor.advance_canvas_frame_receipt(&mut cx,true).0,CanvasFrameReceiptDrive::Ready);}
 assert!(cursor.native_frame_receipt_action.is_none());
}
