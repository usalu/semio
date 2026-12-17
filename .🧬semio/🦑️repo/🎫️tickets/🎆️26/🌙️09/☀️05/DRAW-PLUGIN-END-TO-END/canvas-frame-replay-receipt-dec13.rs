/// 🧾 Reports the receipt frontier without exposing an unsettled paint result.
#[cfg(not(target_arch="wasm32"))]
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CanvasFrameReceiptDrive { Idle, Pending, Ready, Blocked }

/// 📏 Narrows a frame share to the quote bound to its original receipt action.
#[cfg(not(target_arch="wasm32"))]
fn canvas_frame_quote_cap(a:semio_framework_job::RetainedCloneGrant,b:semio_framework_job::RetainedCloneGrant)->semio_framework_job::RetainedCloneGrant{
    semio_framework_job::RetainedCloneGrant{maximum_items:a.maximum_items.min(b.maximum_items),maximum_copy_bytes:a.maximum_copy_bytes.min(b.maximum_copy_bytes),maximum_capacity_bytes:a.maximum_capacity_bytes.min(b.maximum_capacity_bytes),maximum_release_bytes:a.maximum_release_bytes.min(b.maximum_release_bytes),maximum_depth:a.maximum_depth.min(b.maximum_depth)}
}

/// 🧮 Captures a Source receipt delta without assuming a returned action did no work.
#[cfg(not(target_arch="wasm32"))]
fn canvas_frame_receipt_delta(before:semio_framework_job::RetainedCloneProgress,after:semio_framework_job::RetainedCloneProgress)->Option<semio_framework_job::RetainedCloneProgress>{
    Some(semio_framework_job::RetainedCloneProgress{copied_items:after.copied_items.checked_sub(before.copied_items)?,copied_bytes:after.copied_bytes.checked_sub(before.copied_bytes)?,retained_capacity_bytes:after.retained_capacity_bytes.checked_sub(before.retained_capacity_bytes)?,released_bytes:after.released_bytes.checked_sub(before.released_bytes)?})
}

#[cfg(not(target_arch="wasm32"))]
impl UiDocumentFrameCursor {
    /// 🪙 Settles an outstanding frame receipt before another owner spends the original Source.
    pub fn advance_canvas_frame_receipt(&mut self,cx:&mut semio_framework_job::StepContext<'_>,closing:bool)->(CanvasFrameReceiptDrive,semio_framework_job::RetainedCloneProgress){
        use CanvasFrameReceiptDrive as D;
        let empty=semio_framework_job::RetainedCloneProgress::default();
        let Some(action)=self.native_frame_receipt_action.as_mut() else{return (if self.native_frame_receipt.is_some(){D::Blocked}else{D::Idle},empty)};
        if self.native_decoder.frame_receipt_slot_mut().is_some(){return (D::Blocked,empty)}
        if !action.has_actual(){
            if let Some(raw)=self.native_frame_receipt {
                if let Err(error)=action.record(raw){*self.native_decoder.frame_receipt_slot_mut()=Some(error);self.phase=UiDocumentFramePhase::Fault;return (D::Blocked,empty)}
            } else if !closing {return (D::Idle,empty)}
        }
        let before=cx.retained_progress();
        let result=if action.has_actual()&&!action.is_settled(){cx.settle_original_retained_receipt(action)}else{cx.close_original_retained_receipt(&mut self.native_frame_receipt_action)};
        let Some(progress)=canvas_frame_receipt_delta(before,cx.retained_progress()) else{*self.native_decoder.frame_receipt_slot_mut()=Some(semio_framework_value::ValueError::invariant("frame receipt progress moved backwards"));self.phase=UiDocumentFramePhase::Fault;return (D::Blocked,empty)};
        match result {
            Ok(false)=>(D::Pending,progress),
            Ok(true) if self.native_frame_receipt_action.is_some()=>(D::Pending,progress),
            Ok(true)=>{self.native_frame_receipt=None;(D::Ready,progress)},
            Err(error)=>{*self.native_decoder.frame_receipt_slot_mut()=Some(error);self.phase=UiDocumentFramePhase::Fault;(D::Blocked,progress)}
        }
    }
}
