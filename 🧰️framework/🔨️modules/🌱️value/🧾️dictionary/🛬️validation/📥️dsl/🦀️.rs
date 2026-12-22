//! 🧾️ Paid DSL dictionary receiving retains its wire until identity validation succeeds.
use super::{DictionaryWire, QuestionDictionary, UniqueIdentityValidation};
use semio_framework_dsl_record::{FieldValue, receiving::owned::*};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneStep, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl, owned::{NativeMapValidation, OriginalSourceTurnWitness}};

pub struct DictionaryReceiving {
    child: OwnedReceivingSlot<DictionaryWire>,
    wire: OwnedSlot<DictionaryWire>,
    validation: UniqueIdentityValidation,
    output: OwnedSlot<QuestionDictionary>,
    phase: u8,
    closing: bool,
    failed: bool,
}
impl DictionaryReceiving {
    fn new() -> Self { Self { child: OwnedReceivingSlot::new(), wire: Default::default(), validation: Default::default(), output: Default::default(), phase: 0, closing: false, failed: false } }
}
impl DslOwnedReceivingField for QuestionDictionary {
    type Cursor = DictionaryReceiving;
    fn receiving_cursor() -> Self::Cursor { DictionaryReceiving::new() }
}
impl DslOwnedReceivingRecord for QuestionDictionary {}
impl OwnedFieldReceiving<QuestionDictionary> for DictionaryReceiving {
    fn demands(&self, source: &Option<FieldValue>, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.closing || self.failed { return Err(invariant()); }
        match self.phase {
            0 if !self.child.is_ready() => self.child.demands(source, body).and_then(nested),
            1 => nested(metadata::<DictionaryWire>()),
            2 => self.validation.demands(self.wire.value.as_ref().ok_or_else(invariant)?, body),
            3 if !self.child.terminal_is_empty() => self.child.close_demands(body).and_then(nested),
            5 => Ok(Default::default()),
            _ => Ok(metadata::<()>()),
        }
    }
    fn select_advance(&self, source: &Option<FieldValue>, body: usize, maximum_work_units: u64) -> Result<OwnedAdvanceSelection, ValueError> {
        if self.closing || self.failed { return Err(invariant()); }
        match self.phase {
            0 if !self.child.is_ready() => self.child.select_advance(source, body, maximum_work_units),
            1 => Ok(OwnedAdvanceSelection::Local { work: self.child.take_work_demand()? }),
            3 if !self.child.terminal_is_empty() => Ok(OwnedAdvanceSelection::Local { work: self.child.close_work_demand(body)? }),
            5 => Ok(OwnedAdvanceSelection::Local { work: 0 }),
            _ => Ok(OwnedAdvanceSelection::Local { work: 1 }),
        }
    }
    fn advance_nested(&mut self, source: &mut Option<FieldValue>, native: &mut NativeDecodeControl<'_>, witness: OriginalSourceTurnWitness<'_>, body: usize, maximum_work_units: u64, grant: RetainedCloneGrant) -> OwnedPoll {
        if self.closing || self.failed || self.phase != 0 || self.child.is_ready() { return RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Err(invariant().into()), work: 0 }); }
        let poll = self.child.advance_nested(source, native, witness, body, maximum_work_units, child_grant(grant));
        poison(&mut self.failed, &poll); poll
    }
    fn recovery_pending(&self) -> bool { self.child.recovery_pending() }
    fn recover_pending(&mut self, control: &mut semio_framework_value_native_owned::native_decoding::NativeRetirementDecodeControl<'_, '_>) -> OwnedPoll { self.child.recover_pending(control) }
    fn advance_local(&mut self, source: &mut Option<FieldValue>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OwnedPoll {
        let demand = match self.demands(source, body) { Ok(d) => d, Err(error) => return done(effect, Err(error.into())) };
        if !admits(effect, demand) { return idle(effect); }
        let grant = effect.grant();
        let poll = match self.phase {
            0 if !self.child.is_ready() => { let poll = self.child.advance_local(source, body, &mut effect.nested(child_grant(grant))); settle(effect, poll) },
            1 => { let poll = self.child.take_into(&mut self.wire.value, &mut effect.nested(child_grant(grant))); after(effect, normal(poll), |_| self.phase = 2) },
            2 => {
                let result = self.validation.advance(self.wire.value.as_ref().unwrap(), body, effect);
                match result {
                    Ok(step) => { if matches!(step, RetainedCloneStep::Complete(_)) { self.phase = 3; } done(effect, Ok(step.progress())) },
                    Err(error) => done(effect, Err(error.into())),
                }
            },
            3 if !self.child.terminal_is_empty() => { let poll = self.child.close_step(&mut effect.nested(child_grant(grant))); settle(effect, receiving(poll)) },
            4 => local(effect, demand, || { let wire = self.wire.value.take().ok_or_else(invariant)?; *self.output.value = Some(QuestionDictionary { entries: wire.entries }); self.phase = 5; Ok(()) }),
            5 => idle(effect),
            _ => local(effect, demand, || { self.phase += 1; Ok(()) }),
        };
        poison(&mut self.failed, &poll); poll
    }
    fn is_ready(&self) -> bool { !self.failed && !self.closing && self.phase == 5 && self.output.value.is_some() }
    fn take_into(&mut self, output: &mut Option<QuestionDictionary>, effect: &mut RetainedAllocationEffect<'_>) -> OwnedTake {
        if !self.is_ready() { return done(effect, Err(invariant())); }
        move_into(&mut self.output.value, output, effect)
    }
    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.terminal_is_empty() { return Ok(Default::default()); }
        if !self.closing { return Ok(metadata::<()>()); }
        if !self.validation.terminal_is_empty() { return Ok(self.validation.close_demand()); }
        if !self.child.terminal_is_empty() { return self.child.close_demands(body).and_then(nested); }
        if !self.wire.terminal_is_empty() { return self.wire.close_demands(body); }
        self.output.close_demands(body)
    }
    fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if self.terminal_is_empty() { return Ok(0); }
        if !self.closing || !self.validation.terminal_is_empty() { return Ok(1); }
        if !self.child.terminal_is_empty() { return self.child.close_work_demand(body); }
        if !self.wire.terminal_is_empty() { return self.wire.close_work_demand(body); }
        self.output.close_work_demand(body)
    }
    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OwnedClose {
        if self.terminal_is_empty() { return idle(effect); }
        let demand = match self.close_demands(effect.grant().maximum_copy_bytes) { Ok(d) => d, Err(error) => return done(effect, Err(error.into())) };
        if !admits(effect, demand) { return idle(effect); }
        if !self.closing { return local_close(effect, demand, || { self.closing = true; Ok(()) }); }
        if !self.validation.terminal_is_empty() { let result = self.validation.close_step(effect).map(|step| step.progress()).map_err(Into::into); return done(effect, result); }
        if !self.child.terminal_is_empty() { let grant = effect.grant(); let poll = self.child.close_step(&mut effect.nested(child_grant(grant))); return settle(effect, poll); }
        if !self.wire.terminal_is_empty() { return self.wire.close_step(effect); }
        self.output.close_step(effect)
    }
    fn terminal_is_empty(&self) -> bool { self.child.terminal_is_empty() && self.wire.terminal_is_empty() && self.validation.terminal_is_empty() && self.output.terminal_is_empty() }
}

impl semio_framework_dsl_record::DslReceivingField for QuestionDictionary {
    fn receive_value(_: &FieldValue, _: &mut Option<Self>, _: &mut semio_framework_dsl_record::receiving::NativeSnapshotDecodeOwner<'_, '_>) -> semio_framework_dsl_record::receiving::ReceivingOutcome {
        semio_framework_value::RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }
    }
}
