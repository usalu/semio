//! 🚪 Original array command ingress through paid worksheet cursor publication.
use super::cursor::{WorksheetCursorBirth, retire_worksheet_cursor, worksheet_cursor_close_demand};
use crate::{
    XlsxEditorCommand,
    array_input::{lifecycle::{ArrayInputStatus, RetainedArrayInput}, paid_input_step},
    retained_source::{OriginalWorksheetRead, WorksheetReadCapture, WorksheetReadRetirement},
};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_plugin::retained_command::{ArtifactCommandSnapshotRead, __job::{InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext}};
use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::WorksheetAddressCursor;
use std::{mem::size_of, sync::Arc};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArrayWorksheetIngressStep {
    Waiting,
    Progress,
    InvalidRange,
    InvalidFormula,
    Ready,
}

#[derive(Default)]
pub struct WorksheetLookupOwners {
    pub read: Option<OriginalWorksheetRead>,
    pub cursor: Option<Box<WorksheetAddressCursor>>,
}

#[derive(Default)]
pub struct ArrayWorksheetIngress {
    input: Option<RetainedArrayInput>,
    capture: WorksheetReadCapture,
    birth: Option<WorksheetCursorBirth>,
    closing_read: Option<WorksheetReadRetirement>,
}

impl ArrayWorksheetIngress {
    /// 📥 Admits the resident input and moves the original fields on separate turns.
    pub fn receive(
        &mut self, command: &mut SnapshotEditingCommand<XlsxEditorCommand>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if let Some(input) = self.input.as_mut() { return input.receive(command, cx); }
        if !matches!(command, SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula { .. })) {
            return Err(ValueError::invariant("worksheet ingress requires an original array creation command").into());
        }
        let binding = OriginalSourceBinding::borrow(cx);
        paid_input_step(cx, slot_demand::<RetainedArrayInput>(), 1, || {
            self.input = Some(RetainedArrayInput::new(binding));
        })?;
        Ok(false)
    }

    pub fn input(&self) -> Option<&RetainedArrayInput> { self.input.as_ref() }

    /// 📤 Releases the compacted expression from its original byte custody into the next work phase.
    pub fn take_formula(&mut self, output: &mut Option<String>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.input.as_mut().ok_or_else(missing_input)?.take_formula(output, cx)
    }

    /// 📏 Quotes the next input, Store read, or cursor birth action.
    pub fn demand(&self, owners: &WorksheetLookupOwners, copy: usize) -> Result<RetirementDemand, ValueError> {
        let input = self.input().ok_or_else(missing_input)?;
        Ok(if input.ready_bounds().is_none() {
            input.work_demand(copy)?
        } else if owners.read.is_none() {
            self.capture.next_demand()
        } else if owners.cursor.is_some() {
            RetirementDemand::default()
        } else if let Some(birth) = self.birth.as_ref() {
            birth.demand()
        } else {
            slot_demand::<WorksheetCursorBirth>()
        })
    }

    /// 🌱 Drives at most one effect and keeps all owners resident between turns.
    pub fn advance(
        &mut self, source: &ArtifactCommandSnapshotRead<'_, XlsxSnapshot>, owner: &Arc<XlsxSnapshot>,
        owners: &mut WorksheetLookupOwners, cx: &mut StepContext<'_>,
    ) -> Result<ArrayWorksheetIngressStep, OriginalTurnFailure> {
        use ArrayWorksheetIngressStep as S;
        let before = cx.retained_progress();
        let input = self.input.as_mut().ok_or_else(missing_input)?;
        if input.ready_bounds().is_none() {
            match input.advance(cx)? {
                ArrayInputStatus::InvalidRange => return Ok(S::InvalidRange),
                ArrayInputStatus::InvalidFormula => return Ok(S::InvalidFormula),
                _ => {}
            }
        } else if let Some(read) = owners.read.as_ref() {
            let generation = source.operation.generation;
            let revision = source.operation.canonical_base_revision;
            if !read.matches_turn(cx) || !read.matches(generation, revision, owner) {
                return Err(ValueError::invariant("worksheet ingress lost its exact Store authority").into());
            }
            if let Some(cursor) = owners.cursor.as_deref() {
                self.check_cursor(cursor, read)?;
                return Ok(S::Ready);
            }
            if let Some(birth) = self.birth.as_mut() {
                if birth.advance(read, owner, &mut owners.cursor, cx)? { return Ok(S::Ready); }
            } else {
                let binding = OriginalSourceBinding::borrow(cx);
                let lease = read.lease().ok_or_else(|| ValueError::invariant("worksheet Store lease absent"))?;
                paid_input_step(cx, slot_demand::<WorksheetCursorBirth>(), 1, || {
                    self.birth = Some(WorksheetCursorBirth::new(binding, lease, owner));
                })?;
            }
        } else {
            if self.birth.is_some() || owners.cursor.is_some() || self.closing_read.is_some() {
                return Err(ValueError::invariant("worksheet ingress cannot replace its original Store read").into());
            }
            let generation = source.operation.generation;
            let revision = source.operation.canonical_base_revision;
            if self.capture.prepared() {
                self.capture.take(source, generation, revision, owner, &mut owners.read, cx)?;
            } else {
                self.capture.prepare(source, generation, revision, owner, cx)?;
            }
        }
        Ok(if cx.retained_progress() == before { S::Waiting } else { S::Progress })
    }

    /// ♻ Quotes one close action in ownership order while the original Store read remains resident.
    pub fn close_demand(&self, owners: &WorksheetLookupOwners, copy: usize) -> Result<RetirementDemand, ValueError> {
        if self.expects_returned_read(owners) {
            return Err(ValueError::invariant("worksheet ingress cannot close before its issued read returns"));
        }
        if let Some(birth) = self.birth.as_ref().filter(|birth| !birth.terminal_is_empty()) {
            let read = held_read(owners).ok_or_else(missing_read)?;
            check_birth_read(birth, read)?;
            return birth.close_demand(read.snapshot());
        }
        if let Some(cursor) = owners.cursor.as_deref() {
            let read = held_read(owners).ok_or_else(missing_read)?;
            self.check_cursor(cursor, read)?;
            return worksheet_cursor_close_demand(&owners.cursor, read.snapshot());
        }
        if let Some(retirement) = self.closing_read.as_ref().filter(|retirement| !retirement.is_empty()) {
            return retirement.demand(copy);
        }
        if held_read(owners).is_some() { return Ok(OriginalWorksheetRead::begin_close_demand()); }
        if self.capture.prepared() { return Ok(self.capture.close_demand()); }
        if let Some(input) = self.input().filter(|input| !input.terminal_is_empty()) { return input.close_demand(copy); }
        Ok(RetirementDemand::default())
    }

    /// 🧹 Releases cursor scratch and backing before the bound read, then the original input fields.
    pub fn close_step(
        &mut self, owners: &mut WorksheetLookupOwners, cx: &mut StepContext<'_>,
    ) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.expects_returned_read(owners) {
            return Err(ValueError::invariant("worksheet ingress cannot close before its issued read returns").into());
        }
        if let Some(birth) = self.birth.as_mut().filter(|birth| !birth.terminal_is_empty()) {
            let read = held_read(owners).ok_or_else(missing_read)?;
            check_birth_read(birth, read)?;
            return birth.close_step(read.snapshot(), cx);
        }
        if let Some(cursor) = owners.cursor.as_deref() {
            let read = owners.read.as_ref().filter(|read| read.has_read()).ok_or_else(missing_read)?;
            self.check_cursor(cursor, read)?;
            let snapshot = read.snapshot();
            let matches_turn = read.matches_turn(cx);
            if !matches_turn { return Err(ValueError::invariant("worksheet close requires its original source").into()); }
            let binding = OriginalSourceBinding::borrow(cx);
            return retire_worksheet_cursor(&mut owners.cursor, snapshot, binding, cx);
        }
        if let Some(retirement) = self.closing_read.as_mut().filter(|retirement| !retirement.is_empty()) {
            return retirement.close_step(cx);
        }
        let (advanced, demand) = if let Some(read) = owners.read.as_mut().filter(|read| read.has_read()) {
            (read.begin_close(&mut self.closing_read, cx)?, OriginalWorksheetRead::begin_close_demand())
        } else if self.capture.prepared() {
            let demand = self.capture.close_demand();
            (self.capture.cancel(cx)?, demand)
        } else if let Some(input) = self.input.as_mut().filter(|input| !input.terminal_is_empty()) {
            return input.close_step(cx);
        } else {
            return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() });
        };
        let progress = if advanced {
            RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
        } else {
            Default::default()
        };
        Ok(InteractiveJobCloseStep::Pending { progress })
    }

    pub(super) fn check_cursor(&self, cursor: &WorksheetAddressCursor, read: &OriginalWorksheetRead) -> Result<(), ValueError> {
        let birth = self.birth.as_ref().filter(|birth| birth.published_cursor_matches(cursor))
            .ok_or_else(|| ValueError::invariant("worksheet ingress requires its original cursor backing"))?;
        check_birth_read(birth, read)
    }

    fn expects_returned_read(&self, owners: &WorksheetLookupOwners) -> bool {
        self.birth.is_some() && self.closing_read.is_none() && owners.read.is_none()
    }

    pub fn terminal_is_empty(&self, owners: &WorksheetLookupOwners) -> bool {
        !self.expects_returned_read(owners)
            && owners.cursor.is_none()
            && held_read(owners).is_none()
            && !self.capture.prepared()
            && self.birth.as_ref().is_none_or(WorksheetCursorBirth::terminal_is_empty)
            && self.closing_read.as_ref().is_none_or(WorksheetReadRetirement::is_empty)
            && self.input().is_none_or(RetainedArrayInput::terminal_is_empty)
    }
}

fn slot_demand<T>() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<Option<T>>(), depth: 1, ..Default::default() }
}

fn missing_input() -> ValueError { ValueError::invariant("worksheet ingress has no original array command") }

fn missing_read() -> ValueError { ValueError::invariant("worksheet cursor requires its original read through close") }

fn held_read(owners: &WorksheetLookupOwners) -> Option<&OriginalWorksheetRead> {
    owners.read.as_ref().filter(|read| read.has_read())
}

fn check_birth_read(birth: &WorksheetCursorBirth, read: &OriginalWorksheetRead) -> Result<(), ValueError> {
    if birth.issued_read_matches(read) { return Ok(()); }
    Err(ValueError::invariant("worksheet ingress requires its original cursor lease"))
}
