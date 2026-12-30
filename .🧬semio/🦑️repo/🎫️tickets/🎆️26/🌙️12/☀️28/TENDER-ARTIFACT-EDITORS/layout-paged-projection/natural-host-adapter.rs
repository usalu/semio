//! 📂️ Host-facing natural-file cursor over the original typed receiver.
use super::receiving_owner::{NaturalJsonAdvance, NaturalJsonOwner, NaturalJsonProgress, NaturalJsonValidation};
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{DslValue, NativeReceive, RetainedAllocationEffect, RetireOwned, RetirementDemand, ValueError};
use semio_plugin::{NaturalFileDecodeCursor, NaturalFileDecodeFailure, NaturalFileDecodeProgress, NaturalFileDecodeStep, PluginLifecycleStep};

/// 🧳️ Reports the actual receiving and retirement receipts to the natural-file host.
pub struct NaturalHostAdapter<M: NativeReceive<DslValue> + RetireOwned + Sync + 'static, V: NaturalJsonValidation<M>> {
    owner: NaturalJsonOwner<M, V>,
    previous: NaturalFileDecodeProgress,
    delivered: bool,
}
impl<M: NativeReceive<DslValue> + RetireOwned + Sync + 'static, V: NaturalJsonValidation<M>> NaturalHostAdapter<M, V> {
    /// 🌱️ Wraps an admitted original owner and its allocation accounting.
    pub fn new(owner: NaturalJsonOwner<M, V>) -> Self {
        Self { owner, previous: NaturalFileDecodeProgress::default(), delivered: false }
    }
    fn progress(&self, value: NaturalJsonProgress, decoded: usize) -> Result<NaturalFileDecodeProgress, ValueError> {
        let output = self.owner.admitted_output_bytes();
        if output < self.previous.owned_output_bytes { return Err(ValueError::invariant("natural JSON output accounting moved backwards")); }
        Ok(NaturalFileDecodeProgress { consumed_input_bytes: value.copied_input_bytes, decoded_items: decoded, owned_output_bytes: output, completed_work_units: value.completed_work_units })
    }
}
impl<M, V> NaturalFileDecodeCursor<M> for NaturalHostAdapter<M, V>
where M: NativeReceive<DslValue> + RetireOwned + Send + Sync + 'static,
      V: NaturalJsonValidation<M> + Send {
    fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<NaturalFileDecodeStep<M>, NaturalFileDecodeFailure> {
        if self.delivered { return Err(OriginalTurnFailure::from(ValueError::invariant("natural JSON output was already delivered")).into()); }
        let turn = self.owner.advance_measured(cx)?;
        let (measured, ready) = match turn {
            NaturalJsonAdvance::Yield => return Ok(NaturalFileDecodeStep::Yield),
            NaturalJsonAdvance::Progress(value) => (value, false),
            NaturalJsonAdvance::Ready(value) => (value, true),
        };
        let mut output = None;
        let (delivered, measured) = if ready { self.owner.take_output_measured(&mut output, cx)? } else { (false, measured) };
        let progress = self.progress(measured, usize::from(ready)).map_err(OriginalTurnFailure::from)?;
        if delivered {
            self.delivered = true;
            self.previous = progress;
            return Ok(NaturalFileDecodeStep::Complete { snapshot: output.ok_or_else(|| OriginalTurnFailure::from(ValueError::invariant("natural JSON output vanished")))?, progress });
        }
        if progress == self.previous { return Ok(NaturalFileDecodeStep::Yield); }
        self.previous = progress;
        Ok(NaturalFileDecodeStep::Progress(progress))
    }
    fn begin_close(&mut self) { if !self.owner.terminal_is_empty() { self.owner.begin_close(); } }
    fn close_step(&mut self, _: &mut RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, ValueError> {
        if self.owner.terminal_is_empty() { Ok(PluginLifecycleStep::Complete(Default::default())) }
        else { Err(ValueError::invariant("natural JSON requires original close before physical release")) }
    }
    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> { Ok(self.owner.original_close_demand(body)?.unwrap_or_default()) }
    fn terminal_is_empty(&self) -> bool { self.owner.terminal_is_empty() }
    fn original_close_demand(&self, body: usize) -> Result<Option<RetirementDemand>, ValueError> { self.owner.original_close_demand(body) }
    fn close_original_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> { self.owner.close_measured(cx) }
}

/// 🎟️ Atomically transfers one paged source and funded adapter into the host slot.
pub fn admit_natural_host<M, V>(
    input: &mut Option<semio_plugin::NaturalFilePagedSource>,
    maximum: usize,
    maximum_output: usize,
    projector: for<'a> fn(&'a M) -> &'a dyn semio_framework_pack_json::ArtifactCanonicalJsonTree,
    validation: &mut Option<V>,
    receiving: &mut Option<semio_plugin::NaturalFileDecodeOwner<M>>,
    cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure>
where M: NativeReceive<DslValue> + RetireOwned + Send + Sync + 'static,
      V: NaturalJsonValidation<M> + Send + 'static {
    if receiving.is_some() {
        if input.is_some() || validation.is_some() { return Err(ValueError::invariant("natural JSON owner admission is duplicated").into()); }
        return Ok(true);
    }
    let input_ref = input.as_ref().and_then(|owner| owner.original()).ok_or_else(|| ValueError::invariant("natural JSON paged input is absent"))?;
    if input_ref.len() > maximum { return Err(ValueError::invariant("natural JSON input exceeds its admitted extent").into()); }
    if validation.is_none() { return Err(ValueError::invariant("natural JSON admission lost its owner configuration").into()); }
    let capacity = std::mem::size_of::<NaturalHostAdapter<M, V>>();
    let copied = capacity.checked_add(std::mem::size_of::<semio_plugin::NaturalFileDecodeOwner<M>>()).ok_or_else(|| ValueError::invariant("natural JSON admission size overflow"))?;
    let grant = cx.retained_grant();
    if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || copied > grant.maximum_copy_bytes || capacity > grant.maximum_capacity_bytes { return Ok(false); }
    let owner = NaturalJsonOwner::with_validation_and_budget(input.take().unwrap(), maximum, maximum_output, projector, validation.take().unwrap());
    *receiving = Some(semio_plugin::NaturalFileDecodeOwner::Controlled(Box::new(NaturalHostAdapter::new(owner))));
    cx.consume_fuel(1);
    cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copied, retained_capacity_bytes: capacity, ..Default::default() })?;
    Ok(true)
}
