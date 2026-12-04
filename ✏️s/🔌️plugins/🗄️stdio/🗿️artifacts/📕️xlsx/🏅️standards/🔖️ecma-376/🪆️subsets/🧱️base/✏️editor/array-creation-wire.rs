//! 📨 Decodes the original XLSX array-creation wire in funded, source-bound turns.

use semio_framework_value::{ErasedSnapshotRetirement, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_os_kernel::{ByteReader, os_store::snapshot_read::{
    artifact_retirement_admit_owned, artifact_retirement_box_close_step,
    artifact_retirement_box_demands, artifact_retirement_owned_birth_demands,
}};
use semio_plugin::retained_command::__job::{
    OriginalSourceBinding, OriginalTurnFailure, StepContext, close_original_source_effect_step,
};
use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
use semio_s_artifact_stdio_xlsx_base_commands::{XlsxEditorCommand, retained_source::effect::run_work};
use std::mem::size_of;

type Command = SnapshotEditingCommand<XlsxEditorCommand>;
const HEADER: [u8; 3] = [0, semio_os_kernel::pack_rt::OP_BINARY_FORMAT, 2];

struct Source {
    address: usize,
    length: usize,
    binding: OriginalSourceBinding,
}

enum Action<'a> {
    Bind,
    Allocate { start: usize, end: usize, length_bytes: usize },
    Copy(&'a str),
    NextField,
    Return,
}

/// 🧵 Retains the exact wire identity and three paid text slots until typed command handoff.
#[derive(Default)]
pub(super) struct ArrayCreationWire {
    source: Option<Source>,
    fields: [Option<String>; 3],
    field: usize,
    offset: usize,
    end: usize,
    unsettled: Option<RetainedCloneProgress>,
    recovery: Option<RetainedCloneProgress>,
    retirement: Option<Box<dyn ErasedSnapshotRetirement>>,
}

impl ArrayCreationWire {
    /// 🔗 Reports whether this owner still relies on the original raw payload.
    pub(super) fn retains_source(&self) -> bool { self.source.is_some() }

    /// 📏 Quotes the next byte span, allocation or command transfer.
    pub(super) fn demand(&self, wire: &[u8]) -> Result<RetirementDemand, ValueError> {
        self.action(wire).map(|action| action.demand())
    }

    /// ⏭ Performs one paid operation and returns the original typed fields only when complete.
    pub(super) fn receive(&mut self, wire: &[u8], maximum: usize, cx: &mut StepContext<'_>) -> Result<Option<Command>, OriginalTurnFailure> {
        if self.unsettled.is_some() || self.recovery.is_some() || self.retirement.is_some() || wire.len() > maximum {
            return Err(invalid("array creation wire exceeds its admitted extent or requires retirement").into());
        }
        if self.source.as_ref().is_some_and(|source| !source.binding.matches(cx)) {
            return Err(invalid("array creation wire lost its original work turn").into());
        }
        let action = self.action(wire)?;
        let demand = action.demand();
        let returning = matches!(action, Action::Return);
        let binding = OriginalSourceBinding::borrow(cx);
        let complete = run_work(cx, demand, |effect| {
            let result = (|| {
                if demand.capacity_bytes != 0 && effect.actual().is_some() {
                    return Err(ValueError::invariant("array wire allocation marker is occupied"));
                }
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                self.unsettled = Some(progress);
                match action {
                    Action::Bind => {
                        self.source = Some(Source { address: wire.as_ptr() as usize, length: wire.len(), binding });
                        self.offset = HEADER.len();
                    }
                    Action::Allocate { start, end, .. } => {
                        let mut text = String::new();
                        if demand.capacity_bytes != 0 {
                            *effect.actual() = Some(0);
                            text.try_reserve_exact(demand.capacity_bytes).map_err(|_| {
                                ValueError::literal(ValueRefusalKind::AllocationFailed, "array wire text allocation failed").with_retained_progress(progress)
                            })?;
                        }
                        progress.retained_capacity_bytes = text.capacity();
                        self.unsettled = Some(progress);
                        if demand.capacity_bytes != 0 { *effect.actual() = Some(text.capacity()); }
                        self.fields[self.field] = Some(text);
                        self.offset = start;
                        self.end = end;
                        if progress.retained_capacity_bytes < demand.capacity_bytes || progress.retained_capacity_bytes > effect.grant().maximum_capacity_bytes {
                            return Err(ValueError::invariant("array wire allocation differed from its grant").with_retained_progress(progress));
                        }
                    }
                    Action::Copy(text) => {
                        self.fields[self.field].as_mut().expect("admitted text").push_str(text);
                        self.offset += text.len();
                    }
                    Action::NextField => self.field += 1,
                    Action::Return => {}
                }
                Ok(RetainedCloneStep::Complete(progress))
            })();
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })?;
        self.unsettled = None;
        if !returning || !complete { return Ok(None); }
        let [sheet_name, range, value] = std::mem::take(&mut self.fields).map(|field| field.expect("three validated fields"));
        self.source = None;
        Ok(Some(SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula { sheet_name, range, value })))
    }

    fn action<'a>(&self, wire: &'a [u8]) -> Result<Action<'a>, ValueError> {
        let Some(source) = self.source.as_ref() else {
            if self.field != 0 || !wire.starts_with(&HEADER) {
                return Err(invalid("invalid native array creation wire header"));
            }
            return Ok(Action::Bind);
        };
        if (source.address, source.length) != (wire.as_ptr() as usize, wire.len()) {
            return Err(invalid("array creation wire allocation changed"));
        }
        if self.field == self.fields.len() {
            return if self.offset == wire.len() { Ok(Action::Return) } else { Err(invalid("trailing array creation wire bytes")) };
        }
        let Some(text) = self.fields[self.field].as_ref() else {
            let mut reader = ByteReader::new(&wire[self.offset..]);
            let length = reader.read_varint_u64().ok().and_then(|length| usize::try_from(length).ok())
                .ok_or_else(|| invalid("invalid array creation field length"))?;
            let start = self.offset + reader.position();
            let end = start.checked_add(length).filter(|&end| end <= wire.len())
                .ok_or_else(|| invalid("truncated array creation wire field"))?;
            return Ok(Action::Allocate { start, end, length_bytes: reader.position() });
        };
        if self.offset == self.end { return Ok(Action::NextField); }
        let scalar = utf8_scalar(&wire[self.offset..self.end])?;
        if scalar.len() > text.capacity().saturating_sub(text.len()) {
            return Err(ValueError::invariant("array wire text exceeded its funded capacity"));
        }
        Ok(Action::Copy(scalar))
    }

    /// ✅ Reports complete retirement of the original wire dependency and temporary text.
    pub(super) fn is_empty(&self) -> bool {
        self.source.is_none() && self.fields.iter().all(Option::is_none) && self.retirement.is_none()
            && self.unsettled.is_none() && self.recovery.is_none()
    }

    /// 📉 Quotes one paid retirement of a partially received text or the original wire binding.
    pub(super) fn close_demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if self.unsettled.is_some() || self.recovery.is_some() { return Ok(receipt_demand()); }
        if let Some(retirement) = self.retirement.as_ref() { return artifact_retirement_box_demands(retirement, copy); }
        if let Some(field) = self.fields.iter().rev().find(|field| field.is_some()) {
            return artifact_retirement_owned_birth_demands(field);
        }
        Ok(if self.source.is_some() { inline(size_of::<Option<Source>>()) } else { RetirementDemand::default() })
    }

    /// ♻️ Returns partially decoded fields before releasing use of the original wire.
    pub(super) fn close(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !cx.original_retirement_active() || !self.source.as_ref().is_some_and(|source| source.binding.matches(cx)) {
            return Err(ValueError::invariant("array wire retirement requires its original work turn").into());
        }
        let copy = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(copy)?;
        let recover = self.unsettled.is_some() || self.recovery.is_some();
        let clear_source = self.retirement.is_none() && self.fields.iter().all(Option::is_none);
        let step = close_original_source_effect_step(cx, demand, |effect| {
            if recover {
                let result = effect.performed(1).map(|admitted| {
                    if !admitted { return RetainedCloneStep::Progress(Default::default()); }
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                    self.recovery = Some(progress);
                    RetainedCloneStep::Complete(progress)
                });
                return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: result.map_err(Into::into), work: effect.performed_work() });
            }
            if self.retirement.is_some() {
                return artifact_retirement_box_close_step(&mut self.retirement, copy, effect);
            }
            if let Some(field) = self.fields.iter_mut().rev().find(|field| field.is_some()) {
                let turn = artifact_retirement_admit_owned(field, &mut self.retirement, effect);
                return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(Into::into), work: turn.work });
            }
            let result = effect.performed(1).map(|admitted| {
                if !admitted { return RetainedCloneStep::Progress(Default::default()); }
                RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
            });
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result: result.map_err(Into::into), work: effect.performed_work() })
        })?;
        if step.progress().copied_items != 0 {
            if recover {
                self.unsettled = None;
                self.recovery = None;
            } else if clear_source {
                self.source = None;
            }
        }
        Ok(())
    }
}

impl Drop for ArrayCreationWire {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.is_empty(), "array creation wire requires original retirement");
    }
}

impl Action<'_> {
    fn demand(&self) -> RetirementDemand {
        let marker = 2 * size_of::<Option<RetainedCloneProgress>>();
        match self {
            Self::Bind => inline(size_of::<Option<Source>>() + size_of::<usize>() + HEADER.len() + marker),
            Self::Allocate { start, end, length_bytes } => RetirementDemand {
                capacity_bytes: end - start,
                ..inline(size_of::<Option<String>>() + 2 * size_of::<usize>() + length_bytes + marker)
            },
            Self::Copy(text) => inline(text.len() + size_of::<usize>() + marker),
            Self::NextField => inline(size_of::<usize>() + marker),
            Self::Return => inline(size_of::<[Option<String>; 3]>() + size_of::<Option<Command>>() + size_of::<Option<Source>>() + marker),
        }
    }
}

fn receipt_demand() -> RetirementDemand { inline(3 * size_of::<Option<RetainedCloneProgress>>()) }

fn inline(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }

fn utf8_scalar(bytes: &[u8]) -> Result<&str, ValueError> {
    let count = match bytes.first().copied().ok_or_else(|| invalid("missing UTF-8 scalar in array creation wire"))? {
        0..=0x7f => 1,
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => return Err(invalid("invalid UTF-8 in array creation wire")),
    };
    bytes.get(..count).and_then(|prefix| std::str::from_utf8(prefix).ok())
        .ok_or_else(|| invalid("invalid UTF-8 in array creation wire"))
}
