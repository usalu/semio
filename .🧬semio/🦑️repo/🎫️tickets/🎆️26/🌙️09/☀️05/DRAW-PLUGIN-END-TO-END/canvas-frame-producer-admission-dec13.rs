#[cfg(all(not(target_arch="wasm32"),not(target_os="wasi")))]
impl UiDocumentFrameCursor {
    /// 📥 Funds one producer allocation or cursor takeover, retaining the caller's owners on refusal.
    pub fn install_canvas_producer_original_step(
        &mut self,
        limits:&mut Option<crate::scene_interaction::CanvasMountedProducerLimits>,
        pending:&mut Option<Box<dyn UiDocumentProducerRetirement>>,
        cx:&mut semio_framework_job::StepContext<'_>,
    )->Result<(bool,bool),semio_framework_job::OriginalTurnFailure>{
        use semio_framework_job::{RetainedCloneProgress,receive_original_retained_work};
        use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome};
        if self.producer.is_some(){return Ok((limits.is_none()&&pending.is_none(),false))}
        if pending.is_none(){
            let (_,advanced)=crate::scene_interaction::CanvasMountedProducer::reserve_original_step(limits,pending,cx)?;
            return Ok((false,advanced));
        }
        let grant=cx.retained_grant();
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|self.install_producer(pending,effect))? else{return Ok((false,false))};
        let mut advanced=false;
        let result=result.map(|progress|{
            let progress=progress.unwrap_or_default();
            advanced=progress!=RetainedCloneProgress::default();
            RetainedCloneStep::Progress(progress)
        });
        if advanced||work!=0||result.is_err(){receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;}
        Ok((self.producer.is_some(),advanced))
    }

    /// ♻️ Returns a cancelled admission's pending producer and scalar limits one paid step at a time.
    pub fn close_canvas_producer_admission_original_step(
        limits:&mut Option<crate::scene_interaction::CanvasMountedProducerLimits>,
        pending:&mut Option<Box<dyn UiDocumentProducerRetirement>>,
        cx:&mut semio_framework_job::StepContext<'_>,
    )->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_job::{InteractiveJobCloseStep as S,OriginalTurnFailure,RetainedCloneProgress};
        if let Some(producer)=pending.as_mut(){
            if !producer.terminal_is_empty(){
                let step=producer.close_original_step(cx)?;
                return match step {
                    S::Complete{progress} if producer.terminal_is_empty()=>Ok(S::Pending{progress}),
                    S::Complete{..}=>Err(OriginalTurnFailure::debit_original(semio_framework_value::ValueError::invariant("pending Canvas producer completed before retirement"),cx)),
                    other=>Ok(other),
                }
            }
            let bytes=std::mem::size_of_val(producer.as_ref());
            if !cx.charge_retirement_retained_item(0,0,bytes).map_err(|error|OriginalTurnFailure::debit_original(error,cx))?{return Ok(S::Pending{progress:Default::default()})}
            *pending=None;
            return Ok(S::Pending{progress:RetainedCloneProgress{copied_items:1,released_bytes:bytes,..Default::default()}})
        }
        if limits.is_some(){
            let bytes=std::mem::size_of::<Option<crate::scene_interaction::CanvasMountedProducerLimits>>();
            if !cx.charge_retirement_retained_item(bytes,0,0).map_err(|error|OriginalTurnFailure::debit_original(error,cx))?{return Ok(S::Pending{progress:Default::default()})}
            *limits=None;
            return Ok(S::Pending{progress:RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}})
        }
        Ok(S::Complete{progress:Default::default()})
    }
}
