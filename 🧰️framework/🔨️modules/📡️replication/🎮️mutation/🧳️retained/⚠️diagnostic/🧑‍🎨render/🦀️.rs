//! 🎨️ Bounded rendering of a diagnostic over already bound original sources.
use super::{
    message::{NumericSegment, RetainedDiagnosticMessage},
    message_size::MessageSize,
    number,
    parts::{RetainedDiagnosticPart, RetainedDiagnosticSpec},
    segments::{MessageSegment, MessageSegments},
    target::RetainedDiagnosticTarget,
};
use semio_framework_replication_retained_field::{
    conclude, field::{Done, Flight, Reply}, retained_mutation_demand_fits, retained_routed,
};
use semio_framework_replication_mutation::MUTATION_MESSAGE_ENTRY_BYTES;
use semio_framework_value::{
    OriginalRetirementCloseLoan, OriginalRetirementPoll, RetainedAllocationEffect,
    RetirementDemand, RetirementPollExit, ValueError, ValueRefusalKind,
    retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep},
};
use semio_framework_value_paged_text::paged_text::TextReadView;
use std::mem::size_of;

#[derive(Clone, Copy)]
enum Input<'a> {
    Text(TextReadView<'a>),
    Numeric(NumericSegment),
}

#[derive(Clone, Copy)]
enum Action<'a> {
    Size,
    Allocate(usize),
    Select,
    Next,
    Text(TextReadView<'a>),
    StartNumber(NumericSegment),
    Number(NumericSegment),
    Ready,
}

/// 🧵️ Owns the size frontier, current segment and paid output until transfer or retirement.
pub(crate) struct DiagnosticRender {
    size: MessageSize,
    segments: MessageSegments,
    writer: Option<RetainedDiagnosticMessage>,
    list_len: usize,
    total: usize,
    selection_pending: bool,
    numeric_started: bool,
    flight: Flight,
}

fn invalid() -> ValueError {
    ValueError::invariant("diagnostic render lost its bound source or frontier")
}

fn quote(copy_bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
}

fn input(target: RetainedDiagnosticTarget<'_>) -> Result<Input<'_>, ValueError> {
    match target {
        RetainedDiagnosticTarget::Number(value) => Ok(Input::Numeric(NumericSegment::Number(value.to_bits()))),
        RetainedDiagnosticTarget::Unsigned(source) => Ok(Input::Numeric(NumericSegment::Count(*source.get() as usize))),
        _ => Ok(Input::Text(target.text().ok_or_else(invalid)?)),
    }
}

fn input_length(input: Input<'_>) -> Option<usize> {
    let mut bytes = [0; number::NUMBER_BYTES];
    match input {
        Input::Text(text) => Some(text.len()),
        Input::Numeric(NumericSegment::Number(bits)) => number::format_f64(f64::from_bits(bits), &mut bytes),
        Input::Numeric(NumericSegment::Count(value)) => number::format_usize(value, &mut bytes),
    }
}

impl DiagnosticRender {
    pub(crate) fn new(spec: RetainedDiagnosticSpec, list_len: usize, total: usize) -> Self {
        Self {
            size: MessageSize::new(spec, list_len, total),
            segments: MessageSegments::new(spec, list_len),
            writer: None,
            list_len,
            total,
            selection_pending: false,
            numeric_started: false,
            flight: Default::default(),
        }
    }

    pub(crate) fn is_done(&self) -> bool {
        self.writer.is_some() && self.segments.current().is_none()
    }

    pub(crate) fn source_slot(&self) -> Option<usize> {
        if self.size.result().is_none() {
            return match self.size.current_part() {
                Some(RetainedDiagnosticPart::Target(index) | RetainedDiagnosticPart::Detail(index)) => Some(index),
                _ => None,
            };
        }
        match self.segments.current() {
            Some(MessageSegment::Slot(index)) => Some(index),
            _ => None,
        }
    }

    fn action<'a, const N: usize>(
        &self,
        sources: [RetainedDiagnosticTarget<'a>; N],
        rows: &'a [String],
    ) -> Result<Action<'a>, ValueError> {
        if rows.len() != self.list_len {
            return Err(invalid());
        }
        let Some(bytes) = self.size.result() else {
            return Ok(Action::Size);
        };
        if self.size.bounded_bytes() > MUTATION_MESSAGE_ENTRY_BYTES {
            return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "diagnostic message exceeds the owned row bound"));
        }
        let Some(writer) = self.writer.as_ref() else {
            return Ok(Action::Allocate(bytes));
        };
        let Some(segment) = self.segments.current() else {
            return Ok(Action::Ready);
        };
        if self.selection_pending {
            return Ok(Action::Next);
        }
        if writer.segment_done() {
            return Ok(Action::Select);
        }
        let fragment = match segment {
            MessageSegment::Text(text) => Input::Text(TextReadView::from_str(text)),
            MessageSegment::Slot(index) => input(*sources.get(index).ok_or_else(invalid)?)?,
            MessageSegment::ListRow(index) => Input::Text(TextReadView::from_str(rows.get(index).ok_or_else(invalid)?)),
            MessageSegment::ListCount => Input::Numeric(NumericSegment::Count(self.list_len)),
            MessageSegment::TotalCount => Input::Numeric(NumericSegment::Count(self.total)),
            MessageSegment::Separator => Input::Text(TextReadView::from_str(", ")),
        };
        Ok(match fragment {
            Input::Text(text) => Action::Text(text),
            Input::Numeric(value) if !self.numeric_started => Action::StartNumber(value),
            Input::Numeric(value) => Action::Number(value),
        })
    }

    pub(crate) fn demand<const N: usize>(
        &self,
        sources: [RetainedDiagnosticTarget<'_>; N],
        rows: &[String],
        body: usize,
        max: u64,
    ) -> Result<RetirementDemand, ValueError> {
        match self.action(sources, rows)? {
            Action::Size => Ok(quote(size_of::<MessageSize>())),
            Action::Allocate(_) => Ok(quote(size_of::<Option<RetainedDiagnosticMessage>>())),
            Action::Select => Ok(quote(size_of::<MessageSegments>() + size_of::<bool>())),
            Action::Next => {
                let mut demand = RetainedDiagnosticMessage::next_segment_demand();
                demand.copy_bytes += 2 * size_of::<bool>();
                Ok(demand)
            }
            Action::Text(text) => self.writer.as_ref().ok_or_else(invalid)?.demand(text, body, max),
            Action::StartNumber(_) => {
                let mut demand = self.writer.as_ref().ok_or_else(invalid)?.numeric_start_demand()?;
                demand.copy_bytes += size_of::<bool>();
                Ok(demand)
            }
            Action::Number(value) => self.writer.as_ref().ok_or_else(invalid)?.numeric_demand(value, body, max),
            Action::Ready => Ok(Default::default()),
        }
    }

    pub(crate) fn work_demand<const N: usize>(
        &self,
        sources: [RetainedDiagnosticTarget<'_>; N],
        rows: &[String],
        body: usize,
        max: u64,
    ) -> Result<u64, ValueError> {
        let work = match self.action(sources, rows)? {
            Action::Size => match self.size.current_part() {
                Some(RetainedDiagnosticPart::Target(index) | RetainedDiagnosticPart::Detail(index)) => {
                    let source = *sources.get(index).ok_or_else(invalid)?;
                    if matches!(input(source)?, Input::Numeric(_)) { number::NUMBER_BYTES as u64 + 1 } else { 1 }
                }
                _ => 1,
            },
            Action::Text(text) => self.writer.as_ref().ok_or_else(invalid)?.work_demand(text, body, max)?,
            Action::StartNumber(_) => self.writer.as_ref().ok_or_else(invalid)?.numeric_start_work_demand()? + 1,
            Action::Number(value) => self.writer.as_ref().ok_or_else(invalid)?.numeric_work_demand(value, body, max)?,
            Action::Ready => 0,
            _ => 1,
        };
        Ok(if work <= max { work } else { 0 })
    }

    pub(crate) fn advance_into<'r, const N: usize>(
        &mut self, sources: [RetainedDiagnosticTarget<'_>; N], rows: &[String],
        body: usize, max: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>,
    ) -> Result<Done<'r>, ValueError> {
        self.advance(sources, rows, body, max, effect, reply, false)
    }

    pub(crate) fn recover_advance_into<'r, const N: usize>(
        &mut self, sources: [RetainedDiagnosticTarget<'_>; N], rows: &[String],
        body: usize, max: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>,
    ) -> Result<Done<'r>, ValueError> {
        self.advance(sources, rows, body, max, effect, reply, true)
    }

    fn advance<'r, const N: usize>(
        &mut self, sources: [RetainedDiagnosticTarget<'_>; N], rows: &[String],
        body: usize, max: u64, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool,
    ) -> Result<Done<'r>, ValueError> {
        let base = effect.performed_work();
        let grant = effect.grant();
        let mut work = 0;
        let result: Result<RetainedCloneStep, RetirementPollExit> = (|| {
            let action = self.action(sources, rows)?;
            if recover || matches!(action, Action::Text(_) | Action::Number(_)) {
                let writer = self.writer.as_mut().ok_or_else(invalid)?;
                let route = match action {
                    Action::Text(_) => 1,
                    Action::Number(_) => 2,
                    _ => return Err(invalid().into()),
                };
                let step = retained_routed!(self.flight, effect, recover, route, body, max, None,
                    work, |r| match action {
                        Action::Text(text) => writer.advance_into(text, body, max, effect, r),
                        Action::Number(value) => writer.advance_numeric_into(value, body, max, effect, r),
                        _ => Err(invalid()),
                    },
                    match action {
                        Action::Text(text) => writer.recover_advance_into(text, body, max, effect, r),
                        Action::Number(value) => writer.recover_advance_numeric_into(value, body, max, effect, r),
                        _ => Err(invalid()),
                    })?;
                return Ok(RetainedCloneStep::Progress(step.progress()));
            }

            if !self.flight.idle() {
                return Err(invalid().into());
            }
            let selected = self.work_demand(sources, rows, body, max)?;
            let demand = self.demand(sources, rows, body, max)?;
            if selected == 0 || !retained_mutation_demand_fits(demand, grant) {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let progress = RetainedCloneProgress {
                copied_items: 1,
                copied_bytes: demand.copy_bytes,
                ..Default::default()
            };
            work = u128::from(selected);
            match action {
                Action::Size => {
                    self.size.advance(
                        |index| input(*sources.get(index)?).ok().and_then(input_length),
                        |index| rows.get(index).map(String::len),
                    ).ok_or_else(invalid)?;
                }
                Action::Allocate(bytes) => self.writer = Some(RetainedDiagnosticMessage::new(bytes)),
                Action::Select => {
                    self.segments.advance().ok_or_else(invalid)?;
                    self.selection_pending = self.segments.current().is_some();
                }
                Action::Next => {
                    let advanced = self.writer.as_mut().ok_or_else(invalid)?.next_segment(grant)?;
                    if advanced.is_none() {
                        return Err(invalid().into());
                    }
                    self.selection_pending = false;
                    self.numeric_started = false;
                }
                Action::StartNumber(value) => {
                    let turn = self.writer.as_mut().ok_or_else(invalid)?.numeric_start(value, effect);
                    work = turn.work;
                    if turn.result?.is_none() {
                        return Ok(RetainedCloneStep::Progress(Default::default()));
                    }
                    self.numeric_started = true;
                    work += 1;
                }
                _ => return Err(invalid().into()),
            }
            Ok(RetainedCloneStep::Progress(progress))
        })();
        conclude(effect, base, result, work, |step| step.progress(), reply)
    }

    pub(crate) fn take_demand() -> RetirementDemand {
        RetainedDiagnosticMessage::take_demand()
    }

    pub(crate) fn take(&mut self, grant: RetainedCloneGrant) -> Result<Option<(String, RetainedCloneProgress)>, ValueError> {
        if !self.is_done() {
            return Err(invalid());
        }
        self.writer.as_mut().ok_or_else(invalid)?.take(grant)
    }

    pub(crate) fn begin_close(&mut self) {
        if let Some(writer) = self.writer.as_mut() {
            writer.begin_close();
        }
    }

    pub(crate) fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        self.writer.as_ref().map_or_else(|| Ok(Default::default()), |writer| writer.close_demand(body))
    }

    pub(crate) fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        self.writer.as_ref().map_or_else(|| Ok(0), |writer| writer.close_work_demand(body))
    }

    pub(crate) fn requires_original_birth(&self) -> bool {
        self.writer.as_ref().is_some_and(RetainedDiagnosticMessage::requires_original_birth)
    }

    pub(crate) fn requires_original_control(&self) -> bool {
        self.writer.as_ref().is_some_and(RetainedDiagnosticMessage::requires_original_control)
    }

    pub(crate) fn close_original_birth_step(&mut self, loan: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        self.writer.as_mut().expect("selected diagnostic message birth").close_original_birth_step(loan, grant)
    }

    pub(crate) fn close_into<'r>(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        self.writer.as_mut().ok_or_else(invalid)?.close_into(body, effect, reply)
    }

    pub(crate) fn recover_close_into<'r>(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        self.writer.as_mut().ok_or_else(invalid)?.recover_close_into(body, effect, reply)
    }

    pub(crate) fn close_original_into<'r>(&mut self, loan: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        self.writer.as_mut().ok_or_else(invalid)?.close_original_into(loan, body, effect, reply)
    }

    pub(crate) fn recover_close_original_into<'r>(&mut self, loan: &mut OriginalRetirementCloseLoan<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>) -> Result<Done<'r>, ValueError> {
        self.writer.as_mut().ok_or_else(invalid)?.recover_close_original_into(loan, body, effect, reply)
    }

    pub(crate) fn terminal_is_empty(&self) -> bool {
        self.flight.idle() && self.writer.as_ref().is_none_or(RetainedDiagnosticMessage::terminal_is_empty)
    }
}
