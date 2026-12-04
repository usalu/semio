//! 🧵️ Source-bound Process Viewer clipboard encoding.

use semio_framework_job::{InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_pack_json::{JsonBorrowNoContext, JsonBorrowedWriteCursor, JsonNativeSource};
use semio_framework_value::{NativeEncodeControl, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::RetainedCloneClose};
use semio_s_artifact_process_process3d_model::snapshot::ProcessStep;
use std::mem::size_of;

#[derive(semio_framework_value::RetireOwned)]
struct Buffers {
    source: Option<OriginalSourceBinding>,
    sequence: Option<(usize, usize)>,
    cursor: JsonBorrowedWriteCursor,
    text: Option<String>,
    oversize: bool,
    taken: bool,
}

pub(crate) struct ProcessCopyEncoder {
    buffers: Option<Buffers>,
    retirement: RetainedCloneClose,
    closing: bool,
}

impl Default for ProcessCopyEncoder {
    fn default() -> Self {
        let mut cursor = JsonBorrowedWriteCursor::new();
        cursor.set_output_ceiling(semio_plugin::kernel::CLIPBOARD_TEXT_MAX_BYTES);
        Self { buffers: Some(Buffers { source: None, sequence: None, cursor, text: None, oversize: false, taken: false }), retirement: Default::default(), closing: false }
    }
}

impl ProcessCopyEncoder {
    pub(crate) fn is_ready(&self) -> bool { self.buffers.as_ref().is_some_and(|buffers| buffers.text.is_some()) }
    pub(crate) fn is_oversize(&self) -> bool { self.buffers.as_ref().is_some_and(|buffers| buffers.oversize) }

    pub(crate) fn advance(&mut self, steps: &Vec<ProcessStep>, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let buffers = self.buffers.as_mut().ok_or_else(|| ValueError::invariant("Process copy encoder is closed"))?;
        if self.closing || cx.is_cancelled() || cx.should_yield() || buffers.text.is_some() || buffers.oversize || buffers.taken { return Ok(()); }
        let identity = (steps as *const Vec<ProcessStep> as usize, steps.len());
        if let Some(binding) = buffers.source {
            if !binding.matches(cx) || buffers.sequence != Some(identity) { return Err(ValueError::invariant("Process copy changed its original source").into()); }
        } else {
            let copied = size_of::<Option<OriginalSourceBinding>>() + size_of::<Option<(usize, usize)>>();
            if !cx.retained_work_can_enter(RetirementDemand { copy_bytes: copied, depth: 1, ..Default::default() }) { return Ok(()); }
            buffers.source = Some(OriginalSourceBinding::borrow(cx));
            buffers.sequence = Some(identity);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(());
        }
        let mut grant = cx.retained_grant();
        let metadata = size_of::<Option<String>>().max(size_of::<bool>());
        if grant.maximum_copy_bytes < metadata { return Ok(()); }
        grant.maximum_copy_bytes -= metadata;
        let total = cx.original_total_retained_grant();
        let Some((result, performed)) = cx.with_original_source_effect(grant, |cx, effect| {
            let source = JsonNativeSource { root: steps, context: &JsonBorrowNoContext };
            let actions = 16.min(effect.remaining_work_units()?.try_into().unwrap_or(usize::MAX));
            let mut live = |_| !cx.is_cancelled();
            let mut native = NativeEncodeControl::new_retained(&mut live);
            let result = buffers.cursor.step_with_demand(&source, actions, &mut native, effect.grant());
            let mut progress = buffers.cursor.normal_step_progress();
            if progress.retained_capacity_bytes != 0 { *effect.actual() = Some(progress.retained_capacity_bytes); }
            if !effect.performed(buffers.cursor.last_turn_work().max(1))? { return Err(ValueError::invariant("Process copy exceeded its admitted work")); }
            let result = match result {
                Ok((Some(text), _)) => { buffers.text = Some(text); progress.copied_bytes += size_of::<Option<String>>(); Ok(()) }
                Ok((None, Some(demand))) if demand.copy_bytes > total.maximum_copy_bytes.saturating_sub(metadata) || demand.capacity_bytes > total.maximum_capacity_bytes || demand.depth > total.maximum_depth => Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Process copy cannot fund its next encoding phase")),
                Ok(_) => Ok(()),
                Err(error) if error.kind == ValueRefusalKind::OwnershipLimit && error.message == "controlled JSON output exceeds caller limit" => { buffers.oversize = true; progress.copied_items = progress.copied_items.max(1); progress.copied_bytes += size_of::<bool>(); Ok(()) }
                Err(error) => Err(error),
            };
            Ok::<_, ValueError>((result, progress))
        })? else { return Ok(()) };
        let (body, progress) = result?;
        cx.consume_retained(progress)?;
        cx.consume_fuel(performed as u64);
        Ok(body?)
    }

    pub(crate) fn take_text(&mut self, output: &mut Option<String>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let buffers = self.buffers.as_mut().ok_or_else(|| ValueError::invariant("Process copy encoder is closed"))?;
        if !buffers.source.is_some_and(|binding| binding.matches(cx)) || output.is_some() { return Err(ValueError::invariant("Process copy refused another source or occupied output").into()); }
        let copied = 2 * size_of::<Option<String>>() + size_of::<bool>();
        if self.closing || cx.is_cancelled() || cx.should_yield() || buffers.text.is_none() || !cx.retained_work_can_enter(RetirementDemand { copy_bytes: copied, depth: 1, ..Default::default() }) { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() })?;
        *output = buffers.text.take();
        buffers.taken = true;
        cx.consume_fuel(1);
        Ok(true)
    }

    pub(crate) fn begin_close(&mut self) { self.closing = true; }
    pub(crate) fn terminal_is_empty(&self) -> bool { self.closing && self.buffers.is_none() && self.retirement.is_empty() }
    pub(crate) fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.retirement.next_owner_demands::<Buffers>(self.buffers.is_some(), &None, body)
    }
    pub(crate) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.begin_close();
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demands(body)?;
        let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| {
            if !self.retirement.is_empty() { return self.retirement.step_granted(body, effect); }
            let turn = self.retirement.begin_granted(&mut self.buffers, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
        })?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step })
    }
}
