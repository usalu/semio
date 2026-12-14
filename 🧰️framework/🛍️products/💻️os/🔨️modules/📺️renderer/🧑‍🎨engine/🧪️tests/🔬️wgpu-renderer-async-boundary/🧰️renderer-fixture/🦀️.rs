#[cfg(not(target_arch = "wasm32"))]
fn renderer_law_stock() -> semio_framework_job::RetainedCloneGrant { semio_framework_job::RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4096 } }
#[cfg(not(target_arch = "wasm32"))]
struct OriginalRendererFixture { caller: Option<semio_framework_job::OriginalJobFixtureCaller>, decoder: semio_framework_job::OriginalJobDecodeOwner }
#[cfg(not(target_arch = "wasm32"))]
impl OriginalRendererFixture {
    fn new() -> Self { Self::with_identity(semio_framework_job::allocate_operation_id(), semio_framework_job::Generation(1)) }
    fn with_identity(operation:semio_framework_job::OperationId,generation:semio_framework_job::Generation) -> Self { Self { caller: Some(semio_framework_job::OriginalJobFixtureCaller::admit(operation,generation,renderer_law_stock(),||Some(0),u64::MAX,1 << 48)), decoder:semio_framework_job::OriginalJobDecodeOwner::empty() } }
    fn turn<R>(&mut self, run: impl FnOnce(&mut semio_framework_job::StepContext<'_>) -> Result<R,semio_framework_job::OriginalTurnFailure>) -> Result<R,semio_framework_job::OriginalTurnFailure> { self.limited(renderer_law_stock(),run) }
    fn limited<R>(&mut self, grant:semio_framework_job::RetainedCloneGrant, run:impl FnOnce(&mut semio_framework_job::StepContext<'_>)->Result<R,semio_framework_job::OriginalTurnFailure>)->Result<R,semio_framework_job::OriginalTurnFailure>{ self.caller.as_mut().unwrap().turn_with_decoder(grant,&mut self.decoder,run) }
    fn cancel(&self) { self.caller.as_ref().unwrap().cancel().cancel_now(); }
    fn receipt(&self)->semio_framework_job::RetainedCloneProgress { self.caller.as_ref().unwrap().cumulative_receipt() }
    fn admit_job_origin(&mut self, origin: &mut OriginalJobReturnOrigin) {
        for _ in 0..64 {
            if self.turn(|cx| origin.admit(cx)).unwrap() {
                assert!(origin.body_ready());
                return;
            }
        }
        panic!("renderer job return origin was not admitted");
    }
    fn close_job_origin(&mut self, origin: &mut OriginalJobReturnOrigin) {
        for _ in 0..64 {
            if origin.terminal_is_empty() { break; }
            self.turn(|cx| origin.close_step(cx)).unwrap();
        }
        assert!(origin.terminal_is_empty());
    }
}
#[cfg(not(target_arch = "wasm32"))]
impl Drop for OriginalRendererFixture {
    fn drop(&mut self) {
        if std::thread::panicking() { return; }
        let caller=self.caller.as_mut().unwrap();
        for _ in 0..65536 { if self.decoder.terminal_is_empty(){break} caller.turn(renderer_law_stock(),|cx| { let demand=self.decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;self.decoder.close_on_source(cx)?;Ok(()) }).unwrap(); }
        assert!(self.decoder.terminal_is_empty());
        self.caller.take().unwrap().retire(renderer_law_stock());
    }
}

