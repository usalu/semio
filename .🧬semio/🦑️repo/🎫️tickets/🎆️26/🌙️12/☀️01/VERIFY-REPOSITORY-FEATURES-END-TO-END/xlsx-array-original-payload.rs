//! 📨 Ticket-local retained XLSX native array command receiver; not installed.
use std::mem::size_of;
use protocol::wire::command_ingress::{OriginalBinaryReadSource, OriginalBinarySlice, OriginalCommandField};
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind, retained_clone_grant_admits, retirement::controlled::ControlledRetirement};
use super::{XlsxEditorCommand, store};
use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;

type Command = SnapshotEditingCommand<XlsxEditorCommand>;
fn invalid(message: &'static str) -> OriginalTurnFailure { ValueError::literal(ValueRefusalKind::InvalidValue, message).into() }
fn debit(turn: RetainedWorkOutcome<RetainedCloneStep>, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    cx.consume_fuel(turn.work);
    match turn.result { Ok(step) => cx.consume_retained(step.progress()).map_err(Into::into), Err(error) => Err(OriginalTurnFailure::debit_original(error, cx)) }
}
fn pay(cx: &mut StepContext<'_>, bytes: usize, retiring: bool) -> Result<bool, OriginalTurnFailure> {
    if (if retiring { cx.retirement_should_yield() } else { cx.should_yield() }) || cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }) { return Ok(false); }
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
    cx.consume_fuel(1);
    Ok(true)
}
#[derive(Default, semio_framework_value::RetireOwned)]
#[value(crate="::semio_framework_value")]
struct Partial { offset: usize, phase: u8, byte: Option<u8>, field: OriginalCommandField, texts: [Option<String>; 3], command: Option<Command> }
/// 🧷 Retains one immutable wire identity and all partially decoded field owners.
#[derive(Default)]
pub struct ArrayOriginalPayload { binding: Option<OriginalSourceBinding>, source: Option<(usize, usize)>, partial: Option<Partial>, closing: Option<ControlledRetirement<Partial>>, delivered: bool, sealed: bool }
impl ArrayOriginalPayload {
    /// 📏 Quotes the next indivisible operation and the fuel it requires.
    pub fn demands(&self) -> Result<(RetirementDemand, u64), ValueError> {
        let copy = if self.source.is_none() {
            size_of::<Option<OriginalSourceBinding>>() + size_of::<Option<(usize, usize)>>() + size_of::<Partial>()
        } else {
            let p = self.partial.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "xlsx partial owner missing"))?;
            if p.command.is_some() { return Ok((RetirementDemand { copy_bytes: 2 * size_of::<Option<Command>>() + size_of::<bool>(), depth: 1, ..Default::default() }, 1)); }
            if p.phase < 3 { if p.byte.is_some() { size_of::<Option<u8>>() + size_of::<u8>() } else { size_of::<Option<u8>>() + size_of::<usize>() } }
            else if p.phase < 6 { if p.texts[(p.phase - 3) as usize].is_some() { size_of::<u8>() } else { return Ok(p.field.borrowed_next_demand()); } }
            else { size_of::<Command>() + 3 * size_of::<Option<String>>() }
        };
        Ok((RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() }, 1))
    }
    /// ⏭ Advances one paid byte, UTF-8 field, or ownership transfer.
    pub fn advance(&mut self, wire: &[u8], cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.binding.is_some_and(|binding| !binding.matches(cx)) { return Err(invalid("xlsx command source changed")); }
        if self.sealed || self.closing.is_some() || self.delivered { return Err(invalid("xlsx command receiver is closed")); }
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "xlsx command decoding cancelled").into()); }
        let identity = (wire.as_ptr() as usize, wire.len());
        if self.source.is_some_and(|source| source != identity) { return Err(invalid("xlsx command wire changed")); }
        if self.source.is_none() {
            if pay(cx, size_of::<Option<OriginalSourceBinding>>() + size_of::<Option<(usize, usize)>>() + size_of::<Partial>(), false)? {
                self.binding = Some(OriginalSourceBinding::borrow(cx)); self.source = Some(identity); self.partial = Some(Partial::default());
            }
            return Ok(false);
        }
        let p = self.partial.as_mut().ok_or_else(|| invalid("xlsx command receiver lost its partial owner"))?;
        if p.command.is_some() { return Ok(true); }
        if p.phase < 3 {
            if let Some(byte) = p.byte {
                let expected = match p.phase { 0 => 0, 1 => store::pack_rt::OP_BINARY_FORMAT, _ => 2 };
                if byte != expected { return Err(invalid("xlsx array command discriminator invalid")); }
                if pay(cx, size_of::<Option<u8>>() + size_of::<u8>(), false)? { p.byte = None; p.phase += 1; }
            } else {
                debit(OriginalBinarySlice::new(wire, &mut p.offset)?.read_byte_source_step(&mut p.byte, cx.retained_grant(), cx.fuel_remaining()), cx)?;
            }
            return Ok(false);
        }
        if p.phase < 6 {
            let index = (p.phase - 3) as usize;
            if p.texts[index].is_some() {
                if pay(cx, size_of::<u8>(), false)? { p.phase += 1; }
            } else {
                let (demand, work) = p.field.borrowed_next_demand();
                if cx.should_yield() || cx.fuel_remaining() < work || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
                let mut grant = cx.retained_grant();
                grant.maximum_items = 1; grant.maximum_copy_bytes = demand.copy_bytes; grant.maximum_capacity_bytes = demand.capacity_bytes; grant.maximum_release_bytes = demand.release_bytes; grant.maximum_depth = demand.depth;
                let turn = if p.field.bytes().is_some() { p.field.transfer_text_source_step(&mut p.texts[index], grant, work) }
                    else { p.field.step(&mut OriginalBinarySlice::new(wire, &mut p.offset)?, wire.len(), true, grant, work) };
                debit(turn, cx)?;
            }
            return Ok(false);
        }
        if p.offset != wire.len() { return Err(invalid("xlsx command has trailing bytes")); }
        if pay(cx, size_of::<Command>() + 3 * size_of::<Option<String>>(), false)? {
            p.command = Some(Command::Native(XlsxEditorCommand::CreateArrayFormula { sheet_name: p.texts[0].take().unwrap(), range: p.texts[1].take().unwrap(), value: p.texts[2].take().unwrap() }));
        }
        Ok(p.command.is_some())
    }
    /// 📤 Transfers the decoded command once while preserving its owned string allocations.
    pub fn take(&mut self, output: &mut Option<Command>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.binding.is_none_or(|binding| !binding.matches(cx)) || output.is_some() || self.delivered { return Err(invalid("xlsx command transfer authority changed")); }
        let Some(p) = self.partial.as_mut() else { return Ok(false) };
        if p.command.is_none() || !pay(cx, 2 * size_of::<Option<Command>>() + size_of::<bool>(), false)? { return Ok(false); }
        *output = p.command.take(); self.delivered = true; Ok(true)
    }
    /// 🛑 Seals receiving before any close turn.
    pub fn begin_close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.sealed { return Ok(true); }
        if pay(cx, size_of::<bool>(), true)? { self.sealed = true; }
        Ok(self.sealed)
    }
    /// 📐 Quotes the next retirement turn and its computational work.
    pub fn close_demands(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.sealed { return Ok((RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() }, 1)); }
        if self.partial.is_some() { return Ok((RetirementDemand { copy_bytes: size_of::<Option<Partial>>() + size_of::<Option<ControlledRetirement<Partial>>>(), depth: 1, ..Default::default() }, 1)); }
        if let Some(owner) = self.closing.as_ref() {
            if owner.terminal_is_empty() { return Ok((RetirementDemand { copy_bytes: size_of::<Option<ControlledRetirement<Partial>>>(), depth: 1, ..Default::default() }, 1)); }
            return Ok((owner.next_demand(body)?, owner.next_computational_work(body)?));
        }
        if self.source.is_some() { return Ok((RetirementDemand { copy_bytes: size_of::<Option<(usize, usize)>>() + size_of::<Option<OriginalSourceBinding>>(), depth: 1, ..Default::default() }, 1)); }
        Ok((RetirementDemand::default(), 0))
    }
    /// ♻ Retires the retained partial owner incrementally, including cancellation prefixes.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.sealed { self.begin_close(cx)?; return Ok(false); }
        if self.binding.is_some_and(|binding| !binding.matches(cx)) { return Err(invalid("xlsx close source changed")); }
        if self.partial.is_some() {
            if pay(cx, size_of::<Option<Partial>>() + size_of::<Option<ControlledRetirement<Partial>>>(), true)? { self.closing = Some(ControlledRetirement::retain(self.partial.take().unwrap())); }
            return Ok(false);
        }
        if let Some(owner) = self.closing.as_mut() {
            if owner.terminal_is_empty() { if pay(cx, size_of::<Option<ControlledRetirement<Partial>>>(), true)? { self.closing.take(); } return Ok(false); }
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = owner.next_demand(body)?; let work = owner.next_computational_work(body)?;
            if cx.retirement_should_yield() || cx.fuel_remaining() < work || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
            let result = owner.step(cx.retained_grant()); cx.consume_fuel(owner.last_turn_work());
            match result { Ok(step) => cx.consume_retained(step.progress())?, Err(error) => return Err(OriginalTurnFailure::debit_original(error, cx)) }
            return Ok(false);
        }
        if self.source.is_some() && pay(cx, size_of::<Option<(usize, usize)>>() + size_of::<Option<OriginalSourceBinding>>(), true)? { self.source = None; self.binding = None; }
        Ok(self.source.is_none())
    }
    pub fn terminal_is_empty(&self) -> bool { self.partial.is_none() && self.closing.is_none() && self.source.is_none() }
}

/// 📥 Moves the typed original fields without copying or dropping their allocations.
pub fn receive_typed(command: &mut Command, output: &mut Option<Command>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "xlsx command receiving cancelled").into()); }
    if output.is_some() { return Err(invalid("xlsx command destination occupied")); }
    let Command::Native(XlsxEditorCommand::CreateArrayFormula { sheet_name, range, value }) = command else { return Err(invalid("xlsx command is not array creation")); };
    if !pay(cx, 2 * size_of::<Command>() + 3 * size_of::<String>(), false)? { return Ok(false); }
    *output = Some(Command::Native(XlsxEditorCommand::CreateArrayFormula { sheet_name: std::mem::take(sheet_name), range: std::mem::take(range), value: std::mem::take(value) }));
    Ok(true)
}
