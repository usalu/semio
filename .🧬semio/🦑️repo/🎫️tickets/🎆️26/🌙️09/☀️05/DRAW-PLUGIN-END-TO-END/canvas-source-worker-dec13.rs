use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_io_binary_source::{BinarySourceStorage, BinarySourceStorageStep, reserve_binary_source_storage};

/// 🖼️ Carries the real unpublished frame and every source-storage owner through the parked turn.
pub struct CanvasSourceWorker {
    pub child: FrameCanvasRasterConversion,
    pub input: semio_ui_prepared::PreparedRenderInput,
    pub storage: Option<BinarySourceStorage>,
}
/// 🚦 Keeps allocation refusals distinct from installed storage.
pub enum CanvasSourceWorkerStep { Installed, Pending, Refused, Unbound, Closing, Unreconciled(u128) }
impl CanvasSourceWorker {
    /// 📏 Quotes the source slot and both typed destinations of the parked input.
    pub fn transfer_copy_bytes() -> Option<usize> {
        std::mem::size_of::<Option<Self>>().checked_mul(2)?.checked_add(std::mem::size_of::<Self>())
    }
    /// 📦 Moves a complete frame owner only after its typed transit is funded.
    pub fn take_funded(source: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        if source.is_none() { return Ok(None) }
        let bytes = Self::transfer_copy_bytes().ok_or_else(|| semio_framework_value::ValueError::invariant("canvas worker transfer layout overflow"))?;
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(None) }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?; cx.consume_fuel(1);
        Ok(source.take())
    }
    /// ♻️ Moves a refused source owner into controlled retirement only after its layout is paid.
    pub fn retire_storage(&mut self, cx: &mut StepContext<'_>) -> Result<Option<semio_framework_value::retirement::controlled::ControlledRetirement<BinarySourceStorage>>, OriginalTurnFailure> {
        if self.storage.is_none() { return Ok(None) }
        let bytes = std::mem::size_of::<Option<BinarySourceStorage>>().checked_add(std::mem::size_of::<semio_framework_value::retirement::controlled::ControlledRetirement<BinarySourceStorage>>()).ok_or_else(|| semio_framework_value::ValueError::invariant("source retirement layout overflow"))?;
        let grant = cx.retained_grant();
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(None) }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?; cx.consume_fuel(1);
        Ok(Some(semio_framework_value::retirement::controlled::ControlledRetirement::retain(self.storage.take().expect("retained source storage"))))
    }
    /// 🧺 Runs one source allocation under the worker's own exact original dispatch.
    pub fn allocate_and_install(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<CanvasSourceWorkerStep, OriginalTurnFailure> {
        if cx.is_cancelled() { return Ok(CanvasSourceWorkerStep::Closing) }
        if self.storage.is_some() { return Ok(CanvasSourceWorkerStep::Refused) }
        let Some((step, work)) = cx.with_original_source_effect(grant, |_, effect| self.child.step_preallocated(&mut self.input, effect))? else { return Ok(CanvasSourceWorkerStep::Pending) };
        cx.consume_fuel(work as u64);
        let request = match step {
            FrameCanvasPreallocatedStep::NeedSourceStorage(request, _) => request,
            FrameCanvasPreallocatedStep::UnboundSource => return Ok(CanvasSourceWorkerStep::Unbound),
            FrameCanvasPreallocatedStep::Step(FrameCanvasRasterStep::Pending(progress)) => { cx.consume_retained(progress)?; return Ok(CanvasSourceWorkerStep::Pending) },
            FrameCanvasPreallocatedStep::Step(FrameCanvasRasterStep::Fault(_, progress)) => { cx.consume_retained(progress)?; return Ok(CanvasSourceWorkerStep::Refused) },
            FrameCanvasPreallocatedStep::Step(FrameCanvasRasterStep::Unreconciled(progress, work)) => { cx.consume_retained(progress)?; return Ok(CanvasSourceWorkerStep::Unreconciled(work)) },
            FrameCanvasPreallocatedStep::Step(FrameCanvasRasterStep::Complete) => return Ok(CanvasSourceWorkerStep::Refused),
        };
        let Some(bytes) = std::mem::size_of::<Option<BinarySourceStorage>>().checked_mul(2) else { return Err(semio_framework_value::ValueError::invariant("source storage slot layout overflow").into()) };
        let available = cx.retained_grant();
        if cx.should_yield() || cx.fuel_remaining() == 0 || available.maximum_items == 0 || available.maximum_depth == 0 || available.maximum_copy_bytes < bytes { return Ok(CanvasSourceWorkerStep::Pending) }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?; cx.consume_fuel(1);
        self.storage = Some(BinarySourceStorage::empty(request));
        if cx.is_cancelled() { return Ok(CanvasSourceWorkerStep::Closing) }
        let Some((step, work)) = cx.with_original_source_effect(grant, |_, effect| reserve_binary_source_storage(self.storage.as_mut().expect("retained source storage"), effect))? else { return Ok(CanvasSourceWorkerStep::Pending) };
        cx.consume_fuel(work as u64);
        match step { BinarySourceStorageStep::Pending => return Ok(CanvasSourceWorkerStep::Pending), BinarySourceStorageStep::Refused(progress) => { cx.consume_retained(progress)?; return Ok(CanvasSourceWorkerStep::Refused) }, BinarySourceStorageStep::Ready(progress) => cx.consume_retained(progress)? }
        if cx.is_cancelled() { return Ok(CanvasSourceWorkerStep::Closing) }
        let Some((step, work)) = cx.with_original_source_effect(grant, |_, effect| self.child.install_preallocated_source(&mut self.storage, effect))? else { return Ok(CanvasSourceWorkerStep::Pending) };
        cx.consume_fuel(work as u64);
        match step? { Some(progress) => { cx.consume_retained(progress)?; Ok(CanvasSourceWorkerStep::Installed) }, None => Ok(CanvasSourceWorkerStep::Pending) }
    }
}
