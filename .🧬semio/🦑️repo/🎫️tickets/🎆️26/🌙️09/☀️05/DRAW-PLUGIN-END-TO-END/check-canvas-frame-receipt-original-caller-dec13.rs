
mod semio_framework_job { pub use semio_framework_job_context::{StepContext,RetainedCloneGrant,RetainedCloneProgress}; }

#[derive(Default)]
struct DecoderForFrame { refusal:Option<semio_framework_value::ValueError> }
impl DecoderForFrame {
    fn frame_receipt_slot_mut(&mut self)->&mut Option<semio_framework_value::ValueError>{&mut self.refusal}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum UiDocumentFramePhase { Paint,Fault }
struct UiDocumentFrameCursor {
    native_frame_receipt_action:Option<OriginalRetainedReceipt>,
    native_frame_receipt:Option<RetainedCloneProgress>,
    native_decoder:DecoderForFrame,
    phase:UiDocumentFramePhase,
}

#[test]
fn frame_cursor_drives_a_cancelled_receipt_on_the_real_original_retirement_path(){
    use CanvasFrameReceiptDrive::*;
    TICK.with(|tick|tick.set(0));
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(91),Generation(9),STOCK,observed_now,2000,1<<22);
    caller.retain_dispatch().unwrap();
    caller.birth_returns(STOCK);
    let mut cursor=UiDocumentFrameCursor{
        native_frame_receipt_action:None,native_frame_receipt:None,native_decoder:DecoderForFrame::default(),phase:UiDocumentFramePhase::Paint,
    };
    caller.turn(STOCK,|cx|{
        assert!(cx.reserve_original_retained_receipt(&mut cursor.native_frame_receipt_action,STOCK)?);
        cursor.native_frame_receipt=Some(RECEIPT);
        Ok(())
    }).unwrap();
    caller.cancel().cancel_now();
    TICK.with(|tick|tick.set(10_000));
    let no_copy=RetainedCloneGrant{maximum_copy_bytes:0,..STOCK};
    let (state,progress)=caller.turn(no_copy,|cx|cx.with_original_retirement(|cx|Ok(cursor.advance_canvas_frame_receipt(cx,true)))).unwrap();
    assert_eq!((state,progress),(Pending,Default::default()));
    assert!(cursor.native_frame_receipt.is_some());
    let (state,progress)=caller.turn(STOCK,|cx|cx.with_original_retirement(|cx|{
        let before=cx.original_return_budget().unwrap().get().snapshot().spent;
        let result=cursor.advance_canvas_frame_receipt(cx,true);
        assert_eq!(cx.original_return_budget().unwrap().get().snapshot().spent,before.checked_add(RECEIPT)?);
        Ok(result)
    })).unwrap();
    assert_eq!((state,progress),(Pending,RECEIPT));
    let (state,progress)=caller.turn(STOCK,|cx|cx.with_original_retirement(|cx|Ok(cursor.advance_canvas_frame_receipt(cx,true)))).unwrap();
    assert_eq!(state,Ready);
    assert_eq!(progress.copied_items,1);
    assert!(progress.copied_bytes>0);
    assert_eq!(progress.retained_capacity_bytes,0);
    assert!(cursor.native_frame_receipt.is_none()&&cursor.native_frame_receipt_action.is_none());
    assert_eq!(cursor.phase,UiDocumentFramePhase::Paint);
    TICK.with(|tick|tick.set(0));
    caller.retire(STOCK);
}
