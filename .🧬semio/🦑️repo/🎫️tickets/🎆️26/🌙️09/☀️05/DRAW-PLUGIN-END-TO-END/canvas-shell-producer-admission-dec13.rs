impl ShellChromeChildCursor {
    /// 📥 Admits an explicit request for the current unpainted window under its original job turn.
    #[cfg(all(not(target_arch="wasm32"),not(target_os="wasi")))]
    pub fn request_canvas_producer_original_step(
        &mut self,
        incoming:&mut Option<semio_renderer_wgpu_ui_engine::scene_interaction::CanvasMountedProducerLimits>,
        cx:&mut semio_framework_job::StepContext<'_>,
    )->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if self.phase!=4||self.window.is_none()||self.fault||self.canvas_admission_fault||self.document.phase_name()!="ingress"||!self.document_owners_empty()||incoming.is_none(){return Ok(false)}
        let bytes=std::mem::size_of::<Option<semio_renderer_wgpu_ui_engine::scene_interaction::CanvasMountedProducerLimits>>()
            +std::mem::size_of::<Option<semio_framework_job::OriginalTurnFailure>>();
        if !cx.charge_retained_item(bytes,0,0)?{return Ok(false)}
        self.canvas_limits=incoming.take();Ok(true)
    }

    /// 🧺 Covers all document and producer-admission owners before a child reset.
    pub fn document_owners_empty(&self)->bool{
        #[cfg(all(not(target_arch="wasm32"),not(target_os="wasi")))]
        if self.canvas_limits.is_some()||self.canvas_pending.is_some(){return false}
        self.document.retirement_is_empty()
    }

    /// ♻️ Returns a pending admission before closing its installed document producer.
    pub fn close_document_owners_original_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        #[cfg(all(not(target_arch="wasm32"),not(target_os="wasi")))]
        if self.canvas_limits.is_some()||self.canvas_pending.is_some(){
            return UiDocumentFrameCursor::close_canvas_producer_admission_original_step(&mut self.canvas_limits,&mut self.canvas_pending,cx)
        }
        self.document.close_original_step(cx)
    }

    /// 🔄 Resets the document only after all of its admission and producer owners are empty.
    pub fn reset_document_owners_original_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if self.document_owners_empty(){self.document=UiDocumentFrameCursor::default();return Ok(true)}
        self.close_document_owners_original_step(cx)?;Ok(false)
    }
}
