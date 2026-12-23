//! 🔎️ Original evaluation lease for a window-scoped Text preview scan.

use semio_framework_job::{close_original_effect_step, InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::RetainedCloneClose, retirement::arc_custody::original::SharedOriginalStorage};
use semio_os_flow::{FlowEvalSession, neural::EvalChannels};
use semio_s_artifact_procedural_2d_preview_eval::text_read::candidate::{TextEvaluationScan, TextEvaluationTurn};
use super::super::super::protocol;
use semio_s_artifact_procedural_2d_preview_eval::text_read::custody::{TextReadDraft, TextScanLease};

/// 🪟️ Selects the mounted preview whose evaluated Text capabilities are to be read.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "flow-draw-text-scan")]
pub struct FlowDrawTextScan {
    pub window_id: String,
    pub window_kind_id: String,
}

/// 🧷️ The scanner is only admitted through its original retained command work.
pub fn handle(
    _payload: &FlowDrawTextScan, _doc: &semio_plugin::ArtifactView<'_, super::super::super::Generation2dSnapshot>,
    _cfg: &semio_plugin::ConfigView<'_, super::super::super::Generation2dConfig>, _session: &mut FlowEvalSession,
) -> Result<semio_plugin::Emit<super::super::super::Generation2dMutation, super::super::super::Generation2dConfigMutation>, semio_plugin::Fault> {
    Err(semio_plugin::Fault::from("Text scan requires its original retained command"))
}

fn decimal(mut value: u64, buffer: &mut [u8; 20]) -> &str {
    let mut start = buffer.len();
    loop {
        start -= 1;
        buffer[start] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 { break; }
    }
    std::str::from_utf8(&buffer[start..]).expect("decimal digits are UTF-8")
}

fn with_field<R>(field: usize, payload: &FlowDrawTextScan, operation: &semio_plugin::AppOperationContext, handle: &[u8; 64], f: impl FnOnce(&str) -> R) -> R {
    let mut number = [0; 20];
    let mut revision = [0; 64];
    let source = match field {
        0 => payload.window_id.as_str(),
        1 => payload.window_kind_id.as_str(),
        2 => decimal(operation.generation, &mut number),
        3 => {
            const HEX: &[u8; 16] = b"0123456789abcdef";
            for (index, byte) in operation.canonical_base_revision.iter().enumerate() {
                revision[index * 2] = HEX[usize::from(byte >> 4)];
                revision[index * 2 + 1] = HEX[usize::from(byte & 15)];
            }
            std::str::from_utf8(&revision).expect("hex digits are UTF-8")
        }
        4 => std::str::from_utf8(handle).expect("the Text candidate checked its key"),
        5 => decimal(operation.operation_id, &mut number),
        _ => "",
    };
    f(source)
}

type Calls = semio_framework_value::PagedList<semio_plugin::ExtensionInvocation, {usize::MAX}>;

/// 🛰️ Owns the channel scan and its pending row until the read request is published.
pub struct TextPreviewScanWork {
    owner: semio_plugin::ArtifactInstanceOperationOwnerHandle,
    window: usize,
    admitted: bool,
    lease: TextScanLease,
    handle: Option<[u8; 64]>,
    draft: Option<TextReadDraft>,
    row: Option<usize>,
    authority: Option<super::TextPreviewRevision>,
    cancellation: u64,
    invocation: semio_s_artifact_procedural_2d_preview_eval::text_read::invocation::TextReadInvocationWork,
    calls: Option<Vec<semio_plugin::ExtensionInvocation>>,
    pages: Option<Calls>,
    pending_call: Option<semio_plugin::ExtensionInvocation>,
    pages_close: RetainedCloneClose,
    scan_done: bool,
    seen: usize,
    seen_done: bool,
    first_row: Option<usize>,
    close_row: usize,
    row_end: usize,
    pending_close: RetainedCloneClose,
    emitted: bool,
    published: bool,
    closing: bool,
    close: RetainedCloneClose,
    calls_close: RetainedCloneClose,
}

impl TextPreviewScanWork {
    pub fn new(owner: semio_plugin::ArtifactInstanceOperationOwnerHandle) -> Self {
        Self { owner, window: 0, admitted: false, lease: Default::default(), handle: None, draft: None, row: None, authority: None, cancellation: 0, invocation: semio_s_artifact_procedural_2d_preview_eval::text_read::invocation::TextReadInvocationWork::new(false), calls: None, pages: None, pending_call: None, pages_close: Default::default(), scan_done: false, seen: 0, seen_done: false, first_row: None, close_row: 0, row_end: 0, pending_close: Default::default(), emitted: false, published: false, closing: false, close: Default::default(), calls_close: Default::default() }
    }

    fn progress<A: super::super::super::Generation2dCommandApp>() -> semio_plugin::retained_command::ArtifactCommandWorkStep<A> {
        semio_plugin::retained_command::ArtifactCommandWorkStep::Progress { stage: "drawTextScan", preview: br#"{"en":"Reading drawing text","de":"Zeichnungstext wird gelesen"}"# }
    }

    fn complete<A: super::super::super::Generation2dCommandApp>() -> semio_plugin::retained_command::ArtifactCommandWorkStep<A> {
        semio_plugin::retained_command::ArtifactCommandWorkStep::Complete(semio_plugin::Emit::default())
    }

    fn matches_row(&self, row: &super::TextPreviewRead) -> bool {
        let mut digits = [0; 20];
        Some(row.current) == self.authority && row.cancellation_id == decimal(self.cancellation, &mut digits)
            && self.handle.as_ref().is_some_and(|handle| row.handle.as_bytes() == handle)
    }

    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.first_row.is_some() { return Ok(RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<usize>>() + std::mem::size_of::<usize>() + 1, depth: 1, ..Default::default() }); }
        if !self.lease.terminal_is_empty() { return self.lease.close_demand(body); }
        if !self.invocation.terminal_is_empty() { return self.invocation.close_demand(body); }
        if self.pending_call.is_some() || !self.pending_close.is_empty() { return self.pending_close.next_owner_demands::<semio_plugin::ExtensionInvocation>(self.pending_call.is_some(), &None, body); }
        if self.pages.is_some() || !self.pages_close.is_empty() { return self.pages_close.next_owner_demands::<Calls>(self.pages.is_some(), &None, body); }
        if let Some(draft) = &self.draft {
            if draft.row.is_some() || !self.close.is_empty() { return self.close.next_owner_demands::<super::TextPreviewRead>(draft.row.is_some(), &None, body); }
        }
        if self.calls.is_some() || !self.calls_close.is_empty() { return self.calls_close.next_owner_demands::<Vec<semio_plugin::ExtensionInvocation>>(self.calls.is_some(), &None, body); }
        Ok(Default::default())
    }

    fn page_demand(&self) -> Result<RetirementDemand, ValueError> {
        let Some(pages) = &self.pages else { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<Calls>>(), depth: 1, ..Default::default() }); };
        if pages.has_reserved_slot() {
            let mut demand = pages.push_reserved_source_demand().map_err(|error| ValueError::literal(ValueRefusalKind::OwnershipLimit, error.reason))?;
            demand.copy_bytes = demand.copy_bytes.saturating_add(Self::reset_copy());
            return Ok(demand);
        }
        let capacity = pages.len().checked_add(1).ok_or_else(|| ValueError::invariant("Text call count overflow"))?;
        Ok(RetirementDemand {
            copy_bytes: pages.next_capacity_copy_byte_demand(capacity).map_err(|error| ValueError::literal(ValueRefusalKind::OwnershipLimit, error.reason))?,
            capacity_bytes: pages.next_capacity_allocation_bytes(capacity).map_err(|error| ValueError::literal(ValueRefusalKind::OwnershipLimit, error.reason))?.unwrap_or_default(),
            depth: pages.next_capacity_depth_demand(capacity).map_err(|error| ValueError::literal(ValueRefusalKind::OwnershipLimit, error.reason))?,
            ..Default::default()
        })
    }

    fn reset_copy() -> usize {
        std::mem::size_of::<Option<[u8; 64]>>() + std::mem::size_of::<Option<TextReadDraft>>() + std::mem::size_of::<Option<usize>>() + std::mem::size_of::<usize>() + 1 + std::mem::size_of::<semio_s_artifact_procedural_2d_preview_eval::text_read::invocation::TextReadInvocationWork>()
    }
}

impl<A: super::super::super::Generation2dCommandApp> semio_plugin::retained_command::ArtifactCommandWork<A> for TextPreviewScanWork {
    fn tool_id(&self) -> &'static str { "flowDrawTextScan" }

    fn extent(&self, command: &super::super::super::Generation2dCommand, snapshot: &super::super::super::Generation2dSnapshot, interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>) -> Option<usize> {
        super::super::super::generation2d_bounded_extent(command, snapshot, interaction)
    }

    fn work_demands(&self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, A>, _body: usize) -> Result<RetirementDemand, ValueError> {
        let super::super::super::Generation2dCommand::FlowDrawTextScan(payload) = input.command else { return Err(ValueError::invariant("Text scan received another command")); };
        if self.scan_done {
            if self.pending_call.is_some() { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<semio_plugin::ExtensionInvocation>() + std::mem::size_of::<Option<semio_plugin::ExtensionInvocation>>(), depth: 1, ..Default::default() }); }
            if self.calls.is_none() {
                let count = self.pages.as_ref().map_or(0, Calls::len);
                return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<Vec<semio_plugin::ExtensionInvocation>>>(), capacity_bytes: count.checked_mul(std::mem::size_of::<semio_plugin::ExtensionInvocation>()).ok_or_else(|| ValueError::invariant("Text call allocation overflow"))?, depth: 1, ..Default::default() });
            }
            if let Some(pages) = &self.pages {
                if !pages.is_empty() { return pages.pop_source_demand().map_err(|error| ValueError::literal(ValueRefusalKind::OwnershipLimit, error.reason)); }
                return self.pages_close.next_owner_demands::<Calls>(true, &None, _body);
            }
            if !self.pages_close.is_empty() { return self.pages_close.next_owner_demands::<Calls>(false, &None, _body); }
            return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Vec<semio_plugin::ExtensionInvocation>>() + 1, depth: 1, ..Default::default() });
        }
        if self.pending_call.is_some() { return self.page_demand(); }
        if self.handle.is_some() && !self.seen_done { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<usize>() + std::mem::size_of::<Option<[u8; 64]>>() + 1, depth: 1, ..Default::default() }); }
        if let (Some(draft), Some(handle)) = (&self.draft, &self.handle) {
            if !draft.complete() { return with_field(draft.field(), payload, input.operation, handle, |source| draft.demand(source)); }
        }
        if self.draft.as_ref().is_some_and(|draft| draft.complete() && draft.row.is_some()) {
            return self.owner.inspect_original::<super::super::Generation2dInstanceOperationOwner, _>(|owner| {
                let mut demand = owner.text_replies.push_demand()?;
                demand.copy_bytes = demand.copy_bytes.saturating_add(2 * std::mem::size_of::<Option<usize>>() + 2 * std::mem::size_of::<usize>());
                Ok(demand)
            })?.unwrap_or(Ok(Default::default()));
        }
        if let Some(index) = self.row {
            let result = self.owner.inspect_original::<super::super::Generation2dInstanceOperationOwner, _>(|owner| {
                if owner.text_replies.invalidated() { return Ok(Default::default()); }
                let Some(row) = owner.text_replies.get(index) else { return Ok(Default::default()); };
                if !self.matches_row(row) { return Ok(Default::default()); }
                let (mut demand, _) = self.invocation.demands(row.binding())?;
                demand.copy_bytes = demand.copy_bytes.saturating_add(std::mem::size_of::<Option<semio_plugin::ExtensionInvocation>>());
                Ok(demand)
            })?;
            return result.unwrap_or(Ok(Default::default()));
        }
        if self.admitted && self.handle.is_none() && !self.lease.has_channels() {
            let target = super::super::super::generation2d_preview_target(&payload.window_kind_id).ok_or_else(|| ValueError::invariant("Text scan window kind is unknown"))?;
            let result = self.owner.inspect_original::<super::super::Generation2dInstanceOperationOwner, _>(|owner| {
                let session = match target { semio_s_artifact_procedural_2d_preview_eval::PreviewEvalTarget::Document => owner.eval_session.as_ref(), semio_s_artifact_procedural_2d_preview_eval::PreviewEvalTarget::Generation => owner.generation_session.as_ref() };
                session.ok_or_else(|| ValueError::invariant("Text scan session is absent"))?.eval_channels_lease_demand()
            })?;
            return result.unwrap_or(Ok(Default::default()));
        }
        Ok(RetirementDemand { copy_bytes: 4096, depth: 1, ..Default::default() })
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<Self>()) }

    fn step(&mut self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<A>, OriginalTurnFailure> {
        let super::super::super::Generation2dCommand::FlowDrawTextScan(payload) = input.command else { return Err(ValueError::invariant("Text scan received another command").into()); };
        if self.closing || cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "Text scan was cancelled").into()); }
        let Some(target) = super::super::super::generation2d_preview_target(&payload.window_kind_id) else { return Ok(Self::complete()); };
        let Some(context) = input.context else { return Ok(Self::complete()); };
        let Some(view) = context.view_state.as_deref() else { return Ok(Self::complete()); };
        let current = input.snapshot_read.source.is_some_and(|source| source.matches(cx))
            && input.snapshot_read.original.and_then(|read| read.try_borrow().ok()).is_some_and(|read| {
                read.as_ref().is_some_and(|read| std::ptr::eq(read.get(), input.snapshot)
                    && read.commit_authority_matches(input.operation.generation, input.operation.canonical_base_revision))
            });
        if !current { return Ok(Self::complete()); }
        if !self.admitted {
            let Some(window) = view.window_instances.get(self.window) else { return Ok(Self::complete()); };
            let work = (window.id.len() + window.window_kind_id.len() + payload.window_id.len() + payload.window_kind_id.len() + 1) as u64;
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<usize>() + 1, depth: 1, ..Default::default() };
            if cx.should_yield() || cx.fuel_remaining() < work || !cx.retained_work_can_enter(demand) { return Ok(Self::progress()); }
            cx.consume_fuel(work);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            self.admitted = window.id == payload.window_id && window.window_kind_id == payload.window_kind_id;
            if !self.admitted { self.window += 1; }
            return Ok(Self::progress());
        }
        if cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(Self::progress()); }
        cx.consume_fuel(1);
        let baseline = self.owner.inspect_original::<super::super::Generation2dInstanceOperationOwner, _>(|owner| {
            if owner.closing || owner.text_replies.invalidated() { return false; }
            let session = match target { semio_s_artifact_procedural_2d_preview_eval::PreviewEvalTarget::Document => owner.eval_session.as_ref(), semio_s_artifact_procedural_2d_preview_eval::PreviewEvalTarget::Generation => owner.generation_session.as_ref() };
            session.is_some_and(|session| self.lease.matches(session))
        })?;
        match baseline { Some(true) => {}, Some(false) => return Ok(Self::complete()), None => return Ok(Self::progress()) }
        if self.scan_done {
            if self.pending_call.is_some() {
                let demand = RetirementDemand { copy_bytes: std::mem::size_of::<semio_plugin::ExtensionInvocation>() + std::mem::size_of::<Option<semio_plugin::ExtensionInvocation>>(), depth: 1, ..Default::default() };
                if cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(Self::progress()); }
                cx.consume_fuel(1);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                self.calls.as_mut().expect("Text call vector reserved").push(self.pending_call.take().expect("Text call exists"));
                return Ok(Self::progress());
            }
            if self.calls.is_none() {
                let count = self.pages.as_ref().map_or(0, Calls::len);
                if count == 0 { return Ok(Self::complete()); }
                let bytes = count.checked_mul(std::mem::size_of::<semio_plugin::ExtensionInvocation>()).ok_or_else(|| ValueError::invariant("Text call allocation overflow"))?;
                let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<Vec<semio_plugin::ExtensionInvocation>>>(), capacity_bytes: bytes, depth: 1, ..Default::default() };
                if cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(Self::progress()); }
                let grant = cx.retained_grant();
                let Some((result, work)) = cx.with_original_effect(grant, |_, effect| {
                    if !effect.performed(1)? { return Ok(RetainedCloneProgress::default()); }
                    let mut calls = Vec::new();
                    calls.try_reserve_exact(count).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "Text scan call allocation failed"))?;
                    let actual = calls.capacity().saturating_mul(std::mem::size_of::<semio_plugin::ExtensionInvocation>());
                    if actual != 0 { *effect.actual() = Some(actual); }
                    self.calls = Some(calls);
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
                    if actual > effect.grant().maximum_capacity_bytes { return Err(ValueError::invariant("Text call allocation exceeded its grant").with_retained_progress(progress)); }
                    Ok(progress)
                })? else { return Ok(Self::progress()); };
                cx.consume_work(work);
                let progress = result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
                cx.consume_retained(progress)?;
                return Ok(Self::progress());
            }
            if self.pages.as_ref().is_some_and(|pages| !pages.is_empty()) {
                let pages = self.pages.as_mut().expect("Text pages exist");
                let demand = pages.pop_source_demand().map_err(|error| ValueError::literal(ValueRefusalKind::OwnershipLimit, error.reason))?;
                if !cx.retained_work_can_enter(demand) { return Ok(Self::progress()); }
                let grant = cx.retained_grant();
                let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| pages.pop_source_step(&mut self.pending_call, effect))? else { return Ok(Self::progress()); };
                cx.consume_work(work);
                if work != turn.work { return Err(ValueError::invariant("Text call pop Work differs from its receipt").into()); }
                let step = turn.result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
                cx.consume_retained(step.progress())?;
                return Ok(Self::progress());
            }
            if self.pages.is_some() || !self.pages_close.is_empty() {
                let body = cx.retained_grant().maximum_copy_bytes;
                let demand = self.pages_close.next_owner_demands::<Calls>(self.pages.is_some(), &None, body)?;
                let step = close_original_effect_step(cx, demand, |effect| {
                    if !self.pages_close.is_empty() { return self.pages_close.step_granted(body, effect); }
                    let turn = self.pages_close.begin_granted(&mut self.pages, effect);
                    RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
                })?;
                return Ok(match step { InteractiveJobCloseStep::Blocked => Self::progress(), _ => Self::progress() });
            }
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Vec<semio_plugin::ExtensionInvocation>>() + 1, depth: 1, ..Default::default() };
            if cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(Self::progress()); }
            cx.consume_fuel(1);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            self.emitted = true;
            return Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::Complete(semio_plugin::Emit { extension_invocations: self.calls.take().expect("Text call vector exists"), ..Default::default() }));
        }
        if self.pending_call.is_some() {
            let demand = self.page_demand()?;
            if cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(Self::progress()); }
            if self.pages.is_none() {
                cx.consume_fuel(1);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                self.pages = Some(Calls::new());
                return Ok(Self::progress());
            }
            let pages = self.pages.as_mut().expect("Text pages exist");
            cx.consume_fuel(1);
            let grant = cx.retained_grant();
            let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| {
                if pages.has_reserved_slot() { return pages.push_reserved_effect(&mut self.pending_call, effect); }
                let result = pages.reserve_one_funded(effect);
                RetainedWorkOutcome {
                    work: result.work,
                    result: result.result.map(|outcome| match outcome {
                        semio_framework_value::PagedListReservationOutcome::Denied => RetainedCloneStep::Progress(Default::default()),
                        semio_framework_value::PagedListReservationOutcome::Ready(progress) => RetainedCloneStep::Progress(progress),
                    }).map_err(|error| match error {
                        semio_framework_value::PagedListReservationFailure::Work(error) => error,
                        semio_framework_value::PagedListReservationFailure::Allocation { error, copied_bytes } => ValueError::literal(ValueRefusalKind::OwnershipLimit, error.reason).with_retained_progress(RetainedCloneProgress { copied_items: usize::from(error.allocated_bytes != 0), copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() }),
                    }),
                }
            })? else { return Ok(Self::progress()); };
            cx.consume_work(work);
            if work != turn.work { return Err(ValueError::invariant("Text call page Work differs from its receipt").into()); }
            let step = turn.result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
            cx.consume_retained(step.progress())?;
            if self.pending_call.is_none() {
                if !self.invocation.terminal_is_empty() { return Err(ValueError::invariant("Text invocation retained state after donation").into()); }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: Self::reset_copy(), ..Default::default() })?;
                self.handle = None;
                self.draft = None;
                self.row = None;
                self.seen = 0;
                self.seen_done = false;
                self.invocation = semio_s_artifact_procedural_2d_preview_eval::text_read::invocation::TextReadInvocationWork::new(false);
            }
            return Ok(Self::progress());
        }
        if self.handle.is_none() {
            if self.lease.has_channels() && !cx.retained_work_can_enter(RetirementDemand { copy_bytes: 4096, depth: 1, ..Default::default() }) { return Ok(Self::progress()); }
            let outcome = self.owner.with_mut::<super::super::Generation2dInstanceOperationOwner, _>(|owner| {
                if owner.closing { return Err(semio_plugin::Fault::from("Text scan session is closing")); }
                let session = match target { semio_s_artifact_procedural_2d_preview_eval::PreviewEvalTarget::Document => owner.eval_session.as_ref(), semio_s_artifact_procedural_2d_preview_eval::PreviewEvalTarget::Generation => owner.generation_session.as_ref() }.ok_or_else(|| semio_plugin::Fault::from("Text scan session is absent"))?;
                Ok(self.lease.step(session, cx))
            });
            return match outcome {
                Ok(Ok(TextEvaluationTurn::Progress)) => Ok(Self::progress()),
                Ok(Ok(TextEvaluationTurn::Complete)) => {
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() })?;
                    self.scan_done = true;
                    Ok(Self::progress())
                },
                Ok(Ok(TextEvaluationTurn::Handle(handle))) => {
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<[u8; 64]>>(), ..Default::default() })?;
                    self.handle = Some(handle);
                    Ok(Self::progress())
                },
                Ok(Err(error)) => Err(error),
                Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => Ok(Self::progress()),
                Err(fault) => Err(fault.into()),
            };
        }
        if !self.seen_done {
            let handle = self.handle.as_ref().expect("Text handle exists");
            let work = 256_u64.saturating_add((payload.window_id.len() + payload.window_kind_id.len()) as u64);
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<usize>() + std::mem::size_of::<Option<[u8; 64]>>() + 1, depth: 1, ..Default::default() };
            if cx.should_yield() || cx.fuel_remaining() < work || !cx.retained_work_can_enter(demand) { return Ok(Self::progress()); }
            let current = super::TextPreviewRevision { store: input.operation.generation, revision: input.operation.canonical_base_revision, provisional: context.provisional_generation() };
            let outcome = self.owner.inspect_original::<super::super::Generation2dInstanceOperationOwner, _>(|owner| {
                if self.seen >= owner.text_replies.len() { return None; }
                let row = owner.text_replies.get(self.seen)?;
                Some(!row.cancelling && row.current == current && row.window_id == payload.window_id && row.window_kind_id == payload.window_kind_id && row.handle.as_bytes() == handle)
            })?;
            let Some(found) = outcome else { return Ok(Self::progress()); };
            cx.consume_fuel(work);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            match found {
                None => self.seen_done = true,
                Some(true) => { self.handle = None; self.seen = 0; },
                Some(false) => self.seen += 1,
            }
            return Ok(Self::progress());
        }
        if self.draft.is_none() {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<TextReadDraft>>() + std::mem::size_of::<Option<super::TextPreviewRevision>>() + std::mem::size_of::<u64>(), depth: 1, ..Default::default() };
            if cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(Self::progress()); }
            cx.consume_fuel(1);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            let current = super::TextPreviewRevision { store: input.operation.generation, revision: input.operation.canonical_base_revision, provisional: context.provisional_generation() };
            self.authority = Some(current);
            self.cancellation = input.operation.operation_id;
            self.draft = Some(TextReadDraft::new(current));
            return Ok(Self::progress());
        }
        let draft = self.draft.as_mut().expect("Text draft exists");
        if !draft.complete() {
            let handle = self.handle.as_ref().expect("Text handle exists");
            let grant = cx.retained_grant();
            let outcome = with_field(draft.field(), payload, input.operation, handle, |source| cx.with_original_effect(grant, |_, effect| draft.append(source, effect)))?;
            if let Some((turn, work)) = outcome {
                cx.consume_work(work);
                if work != turn.work { return Err(ValueError::invariant("Text field Work differs from its original receipt").into()); }
                let step = turn.result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
                cx.consume_retained(step.progress())?;
            }
            return Ok(Self::progress());
        }
        if self.row.is_none() {
            let grant = cx.retained_grant();
            let outcome = self.owner.with_mut::<super::super::Generation2dInstanceOperationOwner, _>(|owner| {
                if owner.closing { return Err(semio_plugin::Fault::from("Text scan owner is closing")); }
                let before = owner.text_replies.len();
                let mut demand = owner.text_replies.push_demand().map_err(|error| semio_plugin::Fault::from(error.to_string()))?;
                demand.copy_bytes = demand.copy_bytes.saturating_add(2 * std::mem::size_of::<Option<usize>>() + 2 * std::mem::size_of::<usize>());
                if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() == 0 { return Ok((before, Ok(None))); }
                cx.consume_fuel(1);
                let turn = cx.with_original_effect(grant, |_, effect| owner.text_replies.push(&mut draft.row, effect));
                Ok((before, turn))
            });
            match outcome {
                Ok((before, Ok(Some((turn, work))))) => {
                    cx.consume_work(work);
                    if work != turn.work { return Err(ValueError::invariant("Text row Work differs from its original receipt").into()); }
                    let step = turn.result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
                    cx.consume_retained(step.progress())?;
                    if draft.row.is_none() {
                        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: 2 * std::mem::size_of::<Option<usize>>() + 2 * std::mem::size_of::<usize>(), ..Default::default() })?;
                        self.row = Some(before);
                        if self.first_row.is_none() { self.first_row = Some(before); self.close_row = before; }
                        self.row_end = before.checked_add(1).ok_or_else(|| ValueError::invariant("Text row extent overflow"))?;
                    }
                }
                Ok((_, Ok(None))) => {},
                Ok((_, Err(error))) => return Err(error.into()),
                Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => {},
                Err(fault) => return Err(fault.into()),
            }
            return Ok(Self::progress());
        }
        let index = self.row.expect("Text row exists");
        let authority = self.authority;
        let cancellation = self.cancellation;
        let handle = self.handle;
        if cx.should_yield() || cx.fuel_remaining() < 100 { return Ok(Self::progress()); }
        cx.consume_fuel(100);
        let invocation = &mut self.invocation;
        let outcome = self.owner.with_mut::<super::super::Generation2dInstanceOperationOwner, _>(|owner| {
            if owner.closing || owner.text_replies.invalidated() { return Ok(None); }
            let Some(row) = owner.text_replies.get(index) else { return Ok(None); };
            let mut digits = [0; 20];
            if Some(row.current) != authority || row.cancellation_id != decimal(cancellation, &mut digits) || !handle.as_ref().is_some_and(|handle| row.handle.as_bytes() == handle) { return Ok(None); }
            let (mut demand, work) = invocation.demands(row.binding()).map_err(|error| semio_plugin::Fault::from(error.to_string()))?;
            demand.copy_bytes = demand.copy_bytes.saturating_add(std::mem::size_of::<Option<semio_plugin::ExtensionInvocation>>());
            if cx.should_yield() || cx.fuel_remaining() < work.saturating_add(1) || !cx.retained_work_can_enter(demand) { return Ok(Some(Ok(None))); }
            Ok(Some(invocation.step(row.binding(), cx)))
        });
        match outcome {
            Ok(None) => Ok(Self::complete()),
            Ok(Some(Ok(None))) => Ok(Self::progress()),
            Ok(Some(Ok(Some(call)))) => {
                cx.consume_fuel(1);
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Option<semio_plugin::ExtensionInvocation>>(), ..Default::default() })?;
                self.pending_call = Some(call);
                Ok(Self::progress())
            }
            Ok(Some(Err(error))) => Err(error),
            Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => Ok(Self::progress()),
            Err(fault) => Err(fault.into()),
        }
    }

    fn begin_close(&mut self) { self.closing = true; }

    fn needs_after_publish(&self) -> bool { self.emitted }

    fn after_publish(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let demand = RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() };
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        cx.consume_fuel(1);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() })?;
        self.published = true;
        Ok(true)
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.close_demands(body)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.depth) }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.closing = true;
        if self.first_row.is_some() {
            let demand = RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<usize>>() + std::mem::size_of::<usize>() + 1, depth: 1, ..Default::default() };
            if cx.fuel_remaining() < 128 || !cx.retained_work_can_enter(demand) { return Ok(InteractiveJobCloseStep::Blocked); }
            let index = self.close_row;
            let outcome = self.owner.with_mut::<super::super::Generation2dInstanceOperationOwner, _>(|owner| {
                if !self.published && !owner.text_replies.invalidated() {
                    let mut digits = [0; 20];
                    let cancellation = decimal(self.cancellation, &mut digits);
                    if let Some(row) = owner.text_replies.get_mut(index) {
                        if Some(row.current) == self.authority && row.cancellation_id == cancellation { row.cancelling = true; }
                    }
                }
                Ok(())
            });
            match outcome {
                Ok(()) => {
                    cx.consume_fuel(128);
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                    cx.consume_retained(progress)?;
                    self.close_row = self.close_row.saturating_add(1);
                    if self.published || self.close_row >= self.row_end { self.first_row = None; self.row = None; }
                    return Ok(InteractiveJobCloseStep::Pending { progress });
                }
                Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => return Ok(InteractiveJobCloseStep::Blocked),
                Err(fault) => return Err(fault.into()),
            }
        }
        if !self.lease.terminal_is_empty() {
            let step = self.lease.close_step(cx)?;
            return Ok(match step { InteractiveJobCloseStep::Blocked => InteractiveJobCloseStep::Blocked, _ => InteractiveJobCloseStep::Pending { progress: step.progress() } });
        }
        if !self.invocation.terminal_is_empty() {
            let step = self.invocation.close_step(cx)?;
            return Ok(match step { InteractiveJobCloseStep::Blocked => InteractiveJobCloseStep::Blocked, _ => InteractiveJobCloseStep::Pending { progress: step.progress() } });
        }
        let body = cx.retained_grant().maximum_copy_bytes;
        if self.pending_call.is_some() || !self.pending_close.is_empty() {
            let demand = self.pending_close.next_owner_demands::<semio_plugin::ExtensionInvocation>(self.pending_call.is_some(), &None, body)?;
            let step = close_original_effect_step(cx, demand, |effect| {
                if !self.pending_close.is_empty() { return self.pending_close.step_granted(body, effect); }
                let turn = self.pending_close.begin_granted(&mut self.pending_call, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            })?;
            return Ok(match step { InteractiveJobCloseStep::Blocked => InteractiveJobCloseStep::Blocked, _ => InteractiveJobCloseStep::Pending { progress: step.progress() } });
        }
        if self.pages.is_some() || !self.pages_close.is_empty() {
            let demand = self.pages_close.next_owner_demands::<Calls>(self.pages.is_some(), &None, body)?;
            let step = close_original_effect_step(cx, demand, |effect| {
                if !self.pages_close.is_empty() { return self.pages_close.step_granted(body, effect); }
                let turn = self.pages_close.begin_granted(&mut self.pages, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            })?;
            return Ok(match step { InteractiveJobCloseStep::Blocked => InteractiveJobCloseStep::Blocked, _ => InteractiveJobCloseStep::Pending { progress: step.progress() } });
        }
        if let Some(draft) = self.draft.as_mut() {
            if draft.row.is_some() || !self.close.is_empty() {
                let demand = self.close.next_owner_demands::<super::TextPreviewRead>(draft.row.is_some(), &None, body)?;
                let step = close_original_effect_step(cx, demand, |effect| {
                    if !self.close.is_empty() { return self.close.step_granted(body, effect); }
                    let turn = self.close.begin_granted(&mut draft.row, effect);
                    RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
                })?;
                return Ok(match step { InteractiveJobCloseStep::Blocked => InteractiveJobCloseStep::Blocked, _ => InteractiveJobCloseStep::Pending { progress: step.progress() } });
            }
        }
        if self.calls.is_some() || !self.calls_close.is_empty() {
            let demand = self.calls_close.next_owner_demands::<Vec<semio_plugin::ExtensionInvocation>>(self.calls.is_some(), &None, body)?;
            let step = close_original_effect_step(cx, demand, |effect| {
                if !self.calls_close.is_empty() { return self.calls_close.step_granted(body, effect); }
                let turn = self.calls_close.begin_granted(&mut self.calls, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            })?;
            return Ok(match step { InteractiveJobCloseStep::Blocked => InteractiveJobCloseStep::Blocked, _ => InteractiveJobCloseStep::Pending { progress: step.progress() } });
        }
        Ok(InteractiveJobCloseStep::Complete { progress: Default::default() })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.first_row.is_none() && self.row.is_none() && self.lease.terminal_is_empty() && self.invocation.terminal_is_empty() && self.pending_call.is_none() && self.pending_close.is_empty() && self.pages.is_none() && self.pages_close.is_empty() && self.draft.as_ref().is_none_or(|draft| draft.row.is_none()) && self.calls.is_none() && self.close.is_empty() && self.calls_close.is_empty()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
