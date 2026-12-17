/// 🧮 Divides one turn between the retained frame and its original producer.
pub fn partition_canvas_frame_grant(
    total: semio_framework_job::RetainedCloneGrant,
    quoted_frame: semio_framework_job::RetainedCloneGrant,
    favor_frame: bool,
) -> Option<(semio_framework_job::RetainedCloneGrant, semio_framework_job::RetainedCloneGrant)> {
    use semio_framework_job::RetainedCloneGrant as G;
    if quoted_frame.maximum_items>total.maximum_items || quoted_frame.maximum_copy_bytes>total.maximum_copy_bytes
        || quoted_frame.maximum_capacity_bytes>total.maximum_capacity_bytes || quoted_frame.maximum_release_bytes>total.maximum_release_bytes
        || quoted_frame.maximum_depth>total.maximum_depth { return None }
    let split=|whole:usize,required:usize| { let half=whole/2+usize::from(favor_frame && whole%2!=0); required.max(half) };
    let frame=G { maximum_items:split(total.maximum_items,quoted_frame.maximum_items), maximum_copy_bytes:split(total.maximum_copy_bytes,quoted_frame.maximum_copy_bytes),
        maximum_capacity_bytes:split(total.maximum_capacity_bytes,quoted_frame.maximum_capacity_bytes), maximum_release_bytes:split(total.maximum_release_bytes,quoted_frame.maximum_release_bytes), maximum_depth:total.maximum_depth };
    let producer=G { maximum_items:total.maximum_items-frame.maximum_items, maximum_copy_bytes:total.maximum_copy_bytes-frame.maximum_copy_bytes,
        maximum_capacity_bytes:total.maximum_capacity_bytes-frame.maximum_capacity_bytes, maximum_release_bytes:total.maximum_release_bytes-frame.maximum_release_bytes, maximum_depth:total.maximum_depth };
    Some((frame,producer))
}

/// 🧾 Records whether a partitioned frame turn ran or retained a failed loan.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CanvasPartitionedFrameTurn { Pending, Complete, Fault }

/// 🎟️ Runs one frame walk with disjoint original producer credits and preowned result slots.
pub fn run_partitioned_canvas_frame<R>(
    cx:&mut semio_framework_job::StepContext<'_>, quoted_frame:semio_framework_job::RetainedCloneGrant,
    favor_frame:bool, output:&mut Option<R>, failure:&mut Option<semio_framework_job::OriginalTurnFailure>,
    run:impl FnOnce(&mut semio_framework_job::StepContext<'_>,semio_framework_job::RetainedCloneGrant)->R,
) -> Result<CanvasPartitionedFrameTurn,semio_framework_job::OriginalTurnFailure> {
    run_partitioned_canvas_frame_into(cx,quoted_frame,favor_frame,output,failure,|loan,frame,output|{*output=Some(run(loan,frame));Ok(())})
}

/// 📥 Persists the frame result before the original loan is settled.
pub fn run_partitioned_canvas_frame_into<R>(
    cx:&mut semio_framework_job::StepContext<'_>, quoted_frame:semio_framework_job::RetainedCloneGrant,
    favor_frame:bool, output:&mut Option<R>, failure:&mut Option<semio_framework_job::OriginalTurnFailure>,
    run:impl FnOnce(&mut semio_framework_job::StepContext<'_>,semio_framework_job::RetainedCloneGrant,&mut Option<R>)->Result<(),semio_framework_job::OriginalTurnFailure>,
) -> Result<CanvasPartitionedFrameTurn,semio_framework_job::OriginalTurnFailure> {
    if output.is_some()||failure.is_some(){return Err(semio_framework_value::ValueError::invariant("Canvas frame turn destination occupied").into())}
    let copy=std::mem::size_of::<Option<R>>()+std::mem::size_of::<Option<semio_framework_job::OriginalTurnFailure>>()+std::mem::size_of::<bool>();
    let before=cx.retained_grant();
    if before.maximum_items==0||before.maximum_copy_bytes<copy||before.maximum_depth==0{return Ok(CanvasPartitionedFrameTurn::Pending)}
    let available=semio_framework_job::RetainedCloneGrant{maximum_items:before.maximum_items-1,maximum_copy_bytes:before.maximum_copy_bytes-copy,..before};
    if partition_canvas_frame_grant(available,quoted_frame,favor_frame).is_none(){return Ok(CanvasPartitionedFrameTurn::Pending)}
    if !cx.charge_retained_item(copy,0,0)? {return Ok(CanvasPartitionedFrameTurn::Pending)}
    let Some((frame,producer))=partition_canvas_frame_grant(cx.retained_grant(),quoted_frame,favor_frame) else{return Ok(CanvasPartitionedFrameTurn::Pending)};
    let result=cx.with_retained_loan(producer,|loan|run(loan,frame,output));
    match result {Ok(())=>Ok(CanvasPartitionedFrameTurn::Complete),Err(original)=>{*failure=Some(original);Ok(CanvasPartitionedFrameTurn::Fault)}}
}

/// 🧺 Keeps one document's native decoder and its independently owned refusals.
#[cfg(not(target_arch="wasm32"))]
#[derive(Default)]
pub struct CanvasFrameDecoderOwner {
    decoder:std::mem::ManuallyDrop<Option<semio_framework_job::OriginalJobDecodeOwner>>,
    scope_refusal:std::mem::ManuallyDrop<Option<semio_framework_value::ValueError>>,
    receipt_refusal:std::mem::ManuallyDrop<Option<semio_framework_value::ValueError>>,
    frame_receipt_refusal:std::mem::ManuallyDrop<Option<semio_framework_value::ValueError>>,
    original_failure:std::mem::ManuallyDrop<Option<semio_framework_job::OriginalTurnFailure>>,
    partition_failure:std::mem::ManuallyDrop<Option<semio_framework_job::OriginalTurnFailure>>,
    producer_failure:std::mem::ManuallyDrop<Option<semio_framework_job::OriginalTurnFailure>>,
    value_close:std::mem::ManuallyDrop<Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_value::ValueError>>>,
    failure_close:std::mem::ManuallyDrop<Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_job::OriginalTurnFailure>>>,
}

#[cfg(not(target_arch="wasm32"))]
impl CanvasFrameDecoderOwner {
    pub fn terminal_is_empty(&self)->bool{self.decoder.is_none()&&self.scope_refusal.is_none()&&self.receipt_refusal.is_none()&&self.frame_receipt_refusal.is_none()&&self.original_failure.is_none()&&self.partition_failure.is_none()&&self.producer_failure.is_none()&&self.value_close.is_none()&&self.failure_close.is_none()}
    pub fn is_admitted(&self)->bool{self.decoder.is_some()}
    /// 🌱 Births the inline decoder only after its full retained move is admitted.
    pub fn admit_original(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<semio_framework_job::RetainedCloneProgress>,semio_framework_value::ValueError>{
        if self.decoder.is_some(){return Ok(None)}
        if !self.terminal_is_empty(){return Err(semio_framework_value::ValueError::invariant("Canvas decoder has unretired refusal"))}
        let bytes=std::mem::size_of::<Option<semio_framework_job::OriginalJobDecodeOwner>>();let grant=effect.grant();
        if grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0||!effect.performed(1)?{return Ok(None)}
        *self.decoder=Some(semio_framework_job::OriginalJobDecodeOwner::empty());
        Ok(Some(semio_framework_job::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
    }
    /// 🌱 Births the cursor's decoder under the current original turn.
    pub fn admit_on_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if self.decoder.is_some(){return Ok(true)}
        if !self.terminal_is_empty(){return Err(semio_framework_value::ValueError::invariant("Canvas decoder has unretired refusal").into())}
        let bytes=std::mem::size_of::<Option<semio_framework_job::OriginalJobDecodeOwner>>();
        if !cx.charge_retained_item(bytes,0,0)?{return Ok(false)}
        *self.decoder=Some(semio_framework_job::OriginalJobDecodeOwner::empty());Ok(true)
    }
    /// 🤝 Lends distinct slots to the same-Source decoder turn without moving any owner.
    pub fn parts_mut(&mut self)->Option<(&mut semio_framework_job::OriginalJobDecodeOwner,&mut Option<semio_framework_value::ValueError>,&mut Option<semio_framework_value::ValueError>)>{
        if self.frame_receipt_refusal.is_some()||self.original_failure.is_some()||self.partition_failure.is_some()||self.producer_failure.is_some()||self.value_close.is_some()||self.failure_close.is_some(){return None}
        Some((self.decoder.as_mut()?,&mut *self.scope_refusal,&mut *self.receipt_refusal))
    }
    pub fn failure_slot_mut(&mut self)->&mut Option<semio_framework_job::OriginalTurnFailure>{&mut *self.original_failure}
    pub fn producer_failure_slot_mut(&mut self)->&mut Option<semio_framework_job::OriginalTurnFailure>{&mut *self.producer_failure}
    pub fn frame_receipt_slot_mut(&mut self)->&mut Option<semio_framework_value::ValueError>{&mut *self.frame_receipt_refusal}
    /// 🪢 Borrows all disjoint frame-turn owners together, only before any refusal.
    pub fn turn_parts_mut(&mut self)->Option<(&mut semio_framework_job::OriginalJobDecodeOwner,&mut Option<semio_framework_value::ValueError>,&mut Option<semio_framework_value::ValueError>,&mut Option<semio_framework_job::OriginalTurnFailure>,&mut Option<semio_framework_job::OriginalTurnFailure>,&mut Option<semio_framework_job::OriginalTurnFailure>)>{
        if self.scope_refusal.is_some()||self.receipt_refusal.is_some()||self.frame_receipt_refusal.is_some()||self.original_failure.is_some()||self.partition_failure.is_some()||self.producer_failure.is_some()||self.value_close.is_some()||self.failure_close.is_some(){return None}
        Some((self.decoder.as_mut()?,&mut *self.scope_refusal,&mut *self.receipt_refusal,&mut *self.original_failure,&mut *self.partition_failure,&mut *self.producer_failure))
    }
    /// ♻️ Returns refusals one paid frontier at a time, then closes the decoder on its original Source.
    pub fn close_original_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_job::{InteractiveJobCloseStep as S,OriginalTurnFailure,RetainedCloneProgress};
        use semio_framework_value::retirement::controlled::ControlledRetirement;
        if let Some(owner)=self.value_close.as_mut(){
            if !owner.terminal_is_empty(){let demand=owner.selected_demand(cx.retained_grant().maximum_copy_bytes.min(1024)).map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;return semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(effect.grant().maximum_copy_bytes.min(1024),effect))}
            let bytes=std::mem::size_of::<Option<ControlledRetirement<semio_framework_value::ValueError>>>();
            if !cx.charge_retirement_retained_item(bytes,0,0).map_err(|error|OriginalTurnFailure::debit_original(error,cx))?{return Ok(S::Pending{progress:Default::default()})}
            *self.value_close=None;return Ok(S::Pending{progress:RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}})
        }
        if let Some(owner)=self.failure_close.as_mut(){
            if !owner.terminal_is_empty(){let demand=owner.selected_demand(cx.retained_grant().maximum_copy_bytes.min(1024)).map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;return semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(effect.grant().maximum_copy_bytes.min(1024),effect))}
            let bytes=std::mem::size_of::<Option<ControlledRetirement<OriginalTurnFailure>>>();
            if !cx.charge_retirement_retained_item(bytes,0,0).map_err(|error|OriginalTurnFailure::debit_original(error,cx))?{return Ok(S::Pending{progress:Default::default()})}
            *self.failure_close=None;return Ok(S::Pending{progress:RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}})
        }
        if self.scope_refusal.is_some()||self.receipt_refusal.is_some()||self.frame_receipt_refusal.is_some(){
            let bytes=std::mem::size_of::<ControlledRetirement<semio_framework_value::ValueError>>();
            if !cx.charge_retirement_retained_item(bytes,0,0).map_err(|error|OriginalTurnFailure::debit_original(error,cx))?{return Ok(S::Pending{progress:Default::default()})}
            *self.value_close=Some(ControlledRetirement::retain(self.scope_refusal.take().or_else(||self.receipt_refusal.take()).or_else(||self.frame_receipt_refusal.take()).expect("owned decoder refusal")));
            return Ok(S::Pending{progress:RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}})
        }
        if self.original_failure.is_some()||self.partition_failure.is_some()||self.producer_failure.is_some(){
            let bytes=std::mem::size_of::<ControlledRetirement<OriginalTurnFailure>>();
            if !cx.charge_retirement_retained_item(bytes,0,0).map_err(|error|OriginalTurnFailure::debit_original(error,cx))?{return Ok(S::Pending{progress:Default::default()})}
            *self.failure_close=Some(ControlledRetirement::retain(self.original_failure.take().or_else(||self.partition_failure.take()).or_else(||self.producer_failure.take()).expect("owned frame failure")));
            return Ok(S::Pending{progress:RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}})
        }
        if let Some(decoder)=self.decoder.as_mut(){
            if !decoder.terminal_is_empty(){decoder.close_on_source(cx)?;return Ok(S::Pending{progress:Default::default()})}
            let bytes=std::mem::size_of::<Option<semio_framework_job::OriginalJobDecodeOwner>>();
            if !cx.charge_retirement_retained_item(bytes,0,0).map_err(|error|OriginalTurnFailure::debit_original(error,cx))?{return Ok(S::Pending{progress:Default::default()})}
            *self.decoder=None;return Ok(S::Pending{progress:RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}})
        }
        Ok(S::Complete{progress:Default::default()})
    }
}

#[cfg(not(target_arch="wasm32"))]
impl Drop for CanvasFrameDecoderOwner {
    fn drop(&mut self){
        if !self.terminal_is_empty(){assert!(std::thread::panicking(),"Canvas frame decoder must retire");return}
        unsafe{std::mem::ManuallyDrop::drop(&mut self.decoder);std::mem::ManuallyDrop::drop(&mut self.scope_refusal);std::mem::ManuallyDrop::drop(&mut self.receipt_refusal);std::mem::ManuallyDrop::drop(&mut self.frame_receipt_refusal);std::mem::ManuallyDrop::drop(&mut self.original_failure);std::mem::ManuallyDrop::drop(&mut self.partition_failure);std::mem::ManuallyDrop::drop(&mut self.producer_failure);std::mem::ManuallyDrop::drop(&mut self.value_close);std::mem::ManuallyDrop::drop(&mut self.failure_close);}
    }
}
