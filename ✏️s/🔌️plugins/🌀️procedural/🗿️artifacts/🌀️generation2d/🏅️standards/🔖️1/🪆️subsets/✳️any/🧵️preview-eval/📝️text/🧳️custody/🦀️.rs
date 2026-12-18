//! 🧳️ Original revision-bound Text read storage and scan custody.

use semio_framework_job::{close_original_effect_step, InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{DslValue, PagedList, PagedListReservationFailure, PagedListReservationOutcome, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::RetainedCloneClose};
use semio_os_flow::{FlowEvalSession, SharedOwner, neural::EvalChannels};
use super::{OwnedTextReadReply, TextReadBinding, TextReplyIntake, candidate::{TextEvaluationScan, TextEvaluationTurn}};

type EvaluationChannels = SharedOwner<EvalChannels>;

#[derive(Clone, Copy, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct TextPreviewRevision {
    pub store: u64,
    pub revision: [u8; 32],
    pub provisional: u64,
}

#[derive(semio_framework_value::RetireOwned)]
pub struct TextPreviewRead {
    pub current: TextPreviewRevision,
    pub window_id: String,
    pub window_kind_id: String,
    pub generation: String,
    pub revision: String,
    pub handle: String,
    pub cancellation_id: String,
    pub cancelling: bool,
    pub reply: Option<OwnedTextReadReply>,
}

impl TextPreviewRead {
    pub fn binding(&self) -> TextReadBinding<'_> {
        TextReadBinding {
            window_id: &self.window_id, window_kind_id: &self.window_kind_id, generation: &self.generation,
            revision: &self.revision, handle: &self.handle, cancellation_id: &self.cancellation_id,
        }
    }

    /// 🪙️ Accepts into this exact row only after the mount's current revision has been revalidated.
    pub fn receive(&mut self, output: &mut DslValue, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<TextReplyIntake> {
        if self.reply.is_some() {
            return RetainedWorkOutcome { result: Ok(TextReplyIntake::Ignored), work: 0 };
        }
        let Self { window_id, window_kind_id, generation, revision, handle, cancellation_id, cancelling, reply, .. } = self;
        let binding = TextReadBinding { window_id, window_kind_id, generation, revision, handle, cancellation_id };
        OwnedTextReadReply::intake(binding, *cancelling, output, reply, effect)
    }
}

type Reads = PagedList<TextPreviewRead, {usize::MAX}>;

#[derive(Default)]
pub struct TextPreviewReads {
    rows: Option<Reads>,
    close: RetainedCloneClose,
    invalidated: bool,
}

impl TextPreviewReads {
    pub fn invalidate(&mut self) { self.invalidated = !self.terminal_is_empty(); }

    pub fn invalidated(&self) -> bool { self.invalidated }

    /// 🪟️ Borrows accepted content for exactly the requested live mount, revision and evaluated drawing.
    pub fn body(&self, current: TextPreviewRevision, window_id: &str, window_kind_id: &str, handle: &str) -> Option<&DslValue> {
        if self.invalidated { return None; }
        let rows = self.rows.as_ref()?;
        (0..rows.len()).rev().filter_map(|index| rows.get(index)).find_map(|row| {
            if row.current != current || row.window_id != window_id || row.window_kind_id != window_kind_id || row.handle != handle || row.cancelling {
                return None;
            }
            row.reply.as_ref().map(|reply| &reply.body)
        })
    }

    pub fn get(&self, ordinal: usize) -> Option<&TextPreviewRead> {
        self.rows.as_ref()?.get(ordinal)
    }

    pub fn get_mut(&mut self, ordinal: usize) -> Option<&mut TextPreviewRead> {
        self.rows.as_mut()?.get_mut(ordinal)
    }

    pub fn len(&self) -> usize { self.rows.as_ref().map_or(0, Reads::len) }

    /// 📏️ Quotes the next list header, backing page or original record insertion.
    pub fn push_demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.invalidated { return Ok(Default::default()); }
        let Some(rows) = self.rows.as_ref() else {
            return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<Reads>>(), depth: 1, ..Default::default() });
        };
        if rows.has_reserved_slot() {
            return rows.push_reserved_source_demand().map_err(|error| ValueError::literal(ValueRefusalKind::OwnershipLimit, error.reason));
        }
        let capacity = rows.len().checked_add(1).ok_or_else(|| ValueError::invariant("text reply list extent overflow"))?;
        Ok(RetirementDemand {
            copy_bytes: rows.next_capacity_copy_byte_demand(capacity).map_err(|error| ValueError::literal(ValueRefusalKind::OwnershipLimit, error.reason))?,
            capacity_bytes: rows.next_capacity_allocation_bytes(capacity).map_err(|error| ValueError::literal(ValueRefusalKind::OwnershipLimit, error.reason))?.unwrap_or_default(),
            depth: rows.next_capacity_depth_demand(capacity).map_err(|error| ValueError::literal(ValueRefusalKind::OwnershipLimit, error.reason))?,
            ..Default::default()
        })
    }

    /// 📨️ Reserves one original row and adopts the caller's read without cloning it.
    pub fn push(&mut self, incoming: &mut Option<TextPreviewRead>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let before = effect.performed_boundary();
        let result = (|| {
            if self.invalidated { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let demand = self.push_demand()?;
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let Some(rows) = self.rows.as_mut() else {
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                self.rows = Some(Reads::default());
                return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
            };
            if rows.has_reserved_slot() { return rows.push_reserved_effect(incoming, effect).result; }
            let progress = match rows.reserve_one_funded(effect).result {
                Ok(PagedListReservationOutcome::Denied) => Default::default(),
                Ok(PagedListReservationOutcome::Ready(progress)) => progress,
                Err(PagedListReservationFailure::Work(error)) => return Err(error),
                Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => return Err(
                    ValueError::literal(ValueRefusalKind::OwnershipLimit, error.reason).with_retained_progress(RetainedCloneProgress {
                        copied_items: usize::from(error.allocated_bytes != 0), copied_bytes,
                        retained_capacity_bytes: error.allocated_bytes, ..Default::default()
                    }),
                ),
            };
            Ok(RetainedCloneStep::Progress(progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("text reply list receipt") }
    }

    pub fn terminal_is_empty(&self) -> bool { self.rows.is_none() && self.close.is_empty() }

    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.close.next_owner_demands::<Reads>(self.rows.is_some(), &None, body)
    }

    /// ♻️ Returns the full original row store, including every still-unclaimed or accepted reply.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        let step = close_original_effect_step(cx, demand, |effect| {
            if !self.close.is_empty() { return self.close.step_granted(body, effect); }
            let turn = self.close.begin_granted(&mut self.rows, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome {
                work: turn.work,
                result: turn.result.map(|value| value.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
            })
        })?;
        if self.terminal_is_empty() { self.invalidated = false; }
        Ok(match step {
            InteractiveJobCloseStep::Blocked => InteractiveJobCloseStep::Blocked,
            _ if self.terminal_is_empty() => InteractiveJobCloseStep::Complete { progress: step.progress() },
            _ => InteractiveJobCloseStep::Pending { progress: step.progress() },
        })
    }
}

/// 📝️ Builds one pending row field at a time under the original allocation and Work grant.
pub struct TextReadDraft {
    pub row: Option<TextPreviewRead>,
    field: usize,
}

impl TextReadDraft {
    pub fn new(current: TextPreviewRevision) -> Self {
        Self { row: Some(TextPreviewRead {
            current, window_id: String::new(), window_kind_id: String::new(), generation: String::new(),
            revision: String::new(), handle: String::new(), cancellation_id: String::new(), cancelling: false, reply: None,
        }), field: 0 }
    }

    pub fn field(&self) -> usize { self.field }

    pub fn complete(&self) -> bool { self.field == 6 }

    pub fn demand(&self, source: &str) -> Result<RetirementDemand, ValueError> {
        if self.complete() { return Ok(Default::default()); }
        Ok(RetirementDemand { copy_bytes: source.len().checked_add(std::mem::size_of::<String>() + std::mem::size_of::<usize>()).ok_or_else(|| ValueError::invariant("Text scan field length overflow"))?, capacity_bytes: source.len(), depth: 1, ..Default::default() })
    }

    /// 📥️ Retains a fully paid field; any allocator overshoot stays owned by the row for close.
    pub fn append(&mut self, source: &str, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        let before = effect.performed_boundary();
        let result = (|| {
            let demand = self.demand(source)?;
            let work = u64::try_from(source.len()).ok().and_then(|n| n.checked_add(1)).ok_or_else(|| ValueError::invariant("Text scan field Work overflow"))?;
            if self.complete() { return Ok(RetainedCloneStep::Complete(Default::default())); }
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            if !effect.performed(work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let row = self.row.as_mut().ok_or_else(|| ValueError::invariant("Text scan row was already donated"))?;
            let field = match self.field {
                0 => &mut row.window_id, 1 => &mut row.window_kind_id, 2 => &mut row.generation,
                3 => &mut row.revision, 4 => &mut row.handle, 5 => &mut row.cancellation_id,
                _ => return Err(ValueError::invariant("Text scan row field is invalid")),
            };
            field.try_reserve_exact(source.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "Text scan field allocation failed"))?;
            let capacity = field.capacity();
            if capacity != 0 { *effect.actual() = Some(capacity); }
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() };
            if capacity > effect.grant().maximum_capacity_bytes { return Err(ValueError::invariant("Text scan field allocation exceeded its grant").with_retained_progress(progress)); }
            field.push_str(source);
            self.field += 1;
            Ok(RetainedCloneStep::Progress(progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("Text scan field receipt") }
    }
}

/// 📌️ Holds the exact original publication until its scan has completed or been cancelled.
#[derive(Default)]
pub struct TextScanLease {
    channels: Option<EvaluationChannels>,
    scan: TextEvaluationScan,
    close: RetainedCloneClose,
}

impl TextScanLease {
    pub fn has_channels(&self) -> bool { self.channels.is_some() }

    pub fn matches(&self, session: &FlowEvalSession) -> bool { self.channels.as_ref().is_none_or(|channels| session.owns_eval_channels(channels)) }

    /// 📏️ Quotes the original alias acquisition or a scanner turn.
    pub fn acquire_demand(&self, session: &FlowEvalSession) -> Result<RetirementDemand, ValueError> {
        session.eval_channels_lease_demand()
    }

    /// 🧮️ Advances the scanner only while the same session still owns its publication.
    pub fn step(&mut self, session: &FlowEvalSession, cx: &mut StepContext<'_>) -> Result<TextEvaluationTurn, OriginalTurnFailure> {
        if self.channels.is_none() {
            let demand = self.acquire_demand(session)?;
            if cx.is_cancelled() || cx.should_yield() || !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < session.eval_channels_lease_work_demand()? {
                return Ok(TextEvaluationTurn::Progress);
            }
            let grant = cx.retained_grant();
            let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| session.retain_eval_channels_original(&mut self.channels, effect))? else {
                return Ok(TextEvaluationTurn::Progress);
            };
            cx.consume_work(work);
            let step = turn.result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
            cx.consume_retained(step.progress())?;
            if work != turn.work { return Err(ValueError::invariant("Text scan alias Work differs from its original receipt").into()); }
            return Ok(TextEvaluationTurn::Progress);
        }
        let channels = self.channels.as_ref().ok_or_else(|| ValueError::invariant("Text scan lost its original channels"))?;
        if !session.owns_eval_channels(channels) { return Err(ValueError::invariant("Text scan lost its captured evaluation baseline").into()); }
        self.scan.step(channels.get(), cx)
    }

    pub fn terminal_is_empty(&self) -> bool { self.channels.is_none() && self.close.is_empty() }

    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.close.next_owner_demands::<EvaluationChannels>(self.channels.is_some(), &None, body)
    }

    /// ♻️ Returns the captured alias, including final storage when the mounted owner moved on.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        let step = close_original_effect_step(cx, demand, |effect| {
            if !self.close.is_empty() { return self.close.step_granted(body, effect); }
            let turn = self.close.begin_granted(&mut self.channels, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome {
                work: turn.work,
                result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
            })
        })?;
        Ok(match step {
            InteractiveJobCloseStep::Blocked => InteractiveJobCloseStep::Blocked,
            _ if self.terminal_is_empty() => InteractiveJobCloseStep::Complete { progress: step.progress() },
            _ => InteractiveJobCloseStep::Pending { progress: step.progress() },
        })
    }
}

