//! 🧵️ Retains the original certified session through incremental STEP delivery and paid close.
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_step_geometry::geometry::{StepDelivery, StepDeliveryStep, StepLengthUnit, StepWriteSource};
use semio_s_spatial_kernel_semio_session::{BoxSessionSource, SessionCapture};

/// 🧺 Owns the exact certified session, stable key, source token and bounded STEP writer.
pub(crate) struct StepSessionDelivery { capture: Option<SessionCapture>, key: String, source: Option<BoxSessionSource>, writer: Option<StepDelivery>, closing: bool, done: bool }
impl StepSessionDelivery {
    /// 🎟️ Moves the original certified inputs only after the caller funds the writer frame.
    pub(crate) fn admit(capture: &mut Option<SessionCapture>, key: &mut Option<String>, source: &mut Option<BoxSessionSource>, release_limit: usize, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        let token = source.as_ref().ok_or_else(|| ValueError::invariant("STEP session source is missing"))?; token.validate(cx)?;
        let session = capture.as_ref().ok_or_else(|| ValueError::invariant("STEP certified session is missing"))?;
        let handle = key.as_ref().ok_or_else(|| ValueError::invariant("STEP certified key is missing"))?;
        if release_limit == 0 || release_limit > cx.original_source_total_grant().maximum_release_bytes { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "STEP session writer exceeds original release authority").into()); }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<Option<SessionCapture>>() + std::mem::size_of::<Option<String>>() + std::mem::size_of::<Option<BoxSessionSource>>(), depth: 1, ..Default::default() };
        if cx.is_cancelled() || !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(None); }
        let writer = session.with_original_certified_solid(handle, |body, solid, revision, depth| Ok(StepDelivery::new(StepWriteSource { body, solids: &[solid], revision, handle, depth }, StepLengthUnit::Metres, release_limit)))?;
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        Ok(Some(Self { capture: capture.take(), key: key.take().unwrap(), source: source.take(), writer: Some(writer), closing: false, done: false }))
    }
    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> { self.source.as_ref().ok_or_else(|| ValueError::invariant("STEP session source is missing"))?.validate(cx) }
    /// 📏️ Quotes the next bounded writer turn.
    pub(crate) fn next_demand(&self) -> Result<RetirementDemand, ValueError> {
        let session = self.capture.as_ref().ok_or_else(|| ValueError::invariant("STEP session is closed"))?;
        let writer = self.writer.as_ref().ok_or_else(|| ValueError::invariant("STEP writer is closed"))?;
        session.with_original_certified_solid(&self.key, |body, solid, revision, depth| writer.demand(StepWriteSource { body, solids: &[solid], revision, handle: &self.key, depth }))
    }
    /// ⏭️ Drives one measured original writer turn and reports completion.
    pub(crate) fn step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.closing || cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "STEP session delivery cancelled").into()); }
        let demand = self.next_demand()?; if !cx.retained_work_can_enter(demand) { return Ok(false); }
        let session = self.capture.as_ref().unwrap(); let key = &self.key; let writer = self.writer.as_mut().unwrap();
        let Some((result, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| session.with_original_certified_solid(key, |body, solid, revision, depth| writer.step(StepWriteSource { body, solids: &[solid], revision, handle: key, depth }, effect)))? else { return Ok(false); };
        cx.consume_work(work); let result = result?; cx.consume_retained(result.progress())?;
        match result { StepDeliveryStep::Ready(_) => Ok(true), StepDeliveryStep::Refused(_) => Err(crate::export_faults::ExportFault::Size.into()), _ => Ok(false) }
    }
    /// 📤 Transfers the completed original STEP allocation to an empty recipient.
    pub(crate) fn take(&mut self, output: &mut Option<String>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?; if self.closing || cx.is_cancelled() || output.is_some() { return Err(ValueError::invariant("STEP session output receiver is unavailable").into()); }
        let session = self.capture.as_ref().unwrap(); let key = &self.key; let writer = self.writer.as_mut().unwrap();
        if !writer.ready() { return Ok(false); }
        let Some((result, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| session.with_original_certified_solid(key, |body, solid, revision, depth| writer.transfer(StepWriteSource { body, solids: &[solid], revision, handle: key, depth }, output, effect)))? else { return Ok(false); };
        cx.consume_work(work); let progress = result?; cx.consume_retained(progress)?; Ok(output.is_some())
    }
    /// 🛑 Begins writer, key and session retirement.
    pub(crate) fn begin_close(&mut self) { self.closing = true; if let Some(writer) = self.writer.as_mut() { writer.begin_close(); } }
    /// 📏️ Quotes the next original close step.
    pub(crate) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(writer) = self.writer.as_ref() { if !writer.terminal_is_empty() { return Ok(writer.close_demand()); } return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<StepDelivery>>(), depth: 1, ..Default::default() }); }
        if self.key.capacity() != 0 { return Ok(RetirementDemand { release_bytes: self.key.capacity(), depth: 1, ..Default::default() }); }
        if let Some(capture) = self.capture.as_ref() { if !capture.terminal_is_empty() { return Ok(RetirementDemand { copy_bytes: capture.next_close_copy_byte_demand()?, capacity_bytes: capture.next_close_capacity_byte_demand(body)?, release_bytes: capture.next_close_release_byte_demand()?, depth: capture.next_close_depth_demand()?.max(1) }); } }
        Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<SessionCapture>>() + std::mem::size_of::<Option<BoxSessionSource>>(), depth: 1, ..Default::default() })
    }
    /// 🧹 Advances one original close unit, including after cancellation.
    pub(crate) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.done { return Ok(true); } self.validate(cx)?; self.begin_close();
        let grant = cx.retained_grant(); let demand = self.close_demand(grant.maximum_copy_bytes)?; if !cx.retained_work_can_enter(demand) { return Ok(false); }
        if self.writer.as_ref().is_some_and(|writer| !writer.terminal_is_empty()) {
            let Some((result, work)) = cx.with_original_effect(grant, |_, effect| self.writer.as_mut().unwrap().close_step(effect))? else { return Ok(false); };
            cx.consume_work(work); let progress = result?.progress(); cx.consume_retained(progress)?; return Ok(false);
        }
        if self.writer.is_some() { if !cx.charge_work_unit() { return Ok(false); } cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; self.writer.take(); return Ok(false); }
        if self.key.capacity() != 0 {
            let Some((result, work)) = cx.with_original_effect(grant, |_, effect| { if !effect.performed(1)? { return Ok(RetainedCloneProgress::default()); } let released_bytes = self.key.capacity(); drop(std::mem::take(&mut self.key)); Ok::<_, ValueError>(RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() }) })? else { return Ok(false); };
            cx.consume_work(work); let progress = result?; cx.consume_retained(progress)?; return Ok(false);
        }
        if self.capture.as_ref().is_some_and(|capture| !capture.terminal_is_empty()) {
            let Some((result, work)) = cx.with_original_effect(grant, |_, effect| self.capture.as_mut().unwrap().close_step(effect))? else { return Ok(false); };
            cx.consume_work(work); let progress = result?.progress(); cx.consume_retained(progress)?; return Ok(false);
        }
        if !cx.charge_work_unit() { return Ok(false); } cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; self.capture.take(); self.source.take(); self.done = true; Ok(true)
    }
    /// ✅ Reports when the writer and session have both been retired.
    pub(crate) fn terminal_is_empty(&self) -> bool { self.done && self.capture.is_none() && self.source.is_none() && self.writer.is_none() && self.key.capacity() == 0 }
}
impl Drop for StepSessionDelivery { fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "STEP session requires original retirement"); } }
