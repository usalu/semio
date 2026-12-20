//! 🧺️ Pays for each native receipt outcome before releasing its retained owner.
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use semio_framework_value::{OriginalRetirementFailure, OriginalRetirementPoll, RetainedAllocationEffect, RetainedWorkOutcome, ValueError, native_decoding::{NativeDecodeControl, NativeReceivingEffect, NativeReceivingEffectPoll}, retirement::RetireOwned, retained_clone::{OriginalEffectAuthority, OriginalEffectProducer, OriginalEffectReply, OriginalEffectReplyComplete, OriginalSourceTurnIdentity, RetainedCloneClose, RetainedCloneGrant, RetainedCloneStep}};
use super::source_bank::Bank;

pub struct OutcomeCall<'turn, 'source> { owner: &'turn mut RetainedCloneClose, control: &'turn mut NativeDecodeControl<'source>, source: Option<OriginalSourceTurnIdentity>, body: usize }
pub struct OutcomeProducer;
impl OutcomeProducer {
    fn forward<'reply>(call: &mut OutcomeCall<'_, '_>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, RetainedCloneStep, OriginalRetirementFailure>, recover: bool) -> Result<OriginalEffectReplyComplete<'reply, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        if call.owner.requires_original_control() {
            call.control.with_retirement::<_, ValueError>(effect.grant(), |retirement| retirement.with_original_close(|loan| if recover { call.owner.recover_step_original_into(loan, call.body, effect, reply) } else { call.owner.step_original_into(loan, call.body, effect, reply) }))
        } else if recover { call.owner.recover_step_into(call.body, effect, reply) } else { call.owner.step_into(call.body, effect, reply) }
    }
}
impl OriginalEffectProducer for OutcomeProducer {
    type Output = RetainedCloneStep; type Failure = OriginalRetirementFailure;
    type Context<'turn, 'source> = OutcomeCall<'turn, 'source> where 'source: 'turn;
    fn validate_context<'turn, 'source>(&self, _: &Self::Context<'turn, 'source>) -> Result<(), ValueError> where 'source: 'turn { Ok(()) }
    fn source_turn<'turn, 'source>(&self, call: &Self::Context<'turn, 'source>) -> Option<OriginalSourceTurnIdentity> where 'source: 'turn { call.source }
    fn receive<'reply, 'turn, 'source>(&mut self, call: &mut Self::Context<'turn, 'source>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, Self::Output, Self::Failure>) -> Result<OriginalEffectReplyComplete<'reply, Self::Output, Self::Failure>, ValueError> where 'source: 'turn { Self::forward(call, effect, reply, false) }
    fn recover<'reply, 'turn, 'source>(&mut self, call: &mut Self::Context<'turn, 'source>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, Self::Output, Self::Failure>) -> Result<OriginalEffectReplyComplete<'reply, Self::Output, Self::Failure>, ValueError> where 'source: 'turn { Self::forward(call, effect, reply, true) }
}

pub enum OutcomeAdvance { Complete, Begin(NativeReceivingEffectPoll<ValueError>), Birth(OriginalRetirementPoll), Action(NativeReceivingEffectPoll<OriginalRetirementFailure>) }
pub struct NativeOutcomeClose { owner: RetainedCloneClose, begin: NativeReceivingEffect<ValueError>, frame: NativeReceivingEffect<OriginalRetirementFailure>, producer: OriginalEffectAuthority<OutcomeProducer>, begin_work: u64, work: u64 }
impl Default for NativeOutcomeClose { fn default() -> Self { Self { owner: RetainedCloneClose::vacant(), begin: NativeReceivingEffect::default(), frame: NativeReceivingEffect::default(), producer: OriginalEffectAuthority::new(OutcomeProducer), begin_work: 0, work: 0 } } }
impl NativeOutcomeClose {
    pub fn finish(self) {
        assert!(self.owner.is_empty() && !self.begin.has_pending_recovery(), "fixture retirement is still resident");
        assert!(!self.frame.has_pending_recovery(), "fixture native effect still owns a pending reply");
        if let Err(_resident) = self.producer.into_producer() { panic!("fixture producer still owns a native action"); }
    }

    pub fn advance<T: RetireOwned>(&mut self, bank: &mut Bank, native: &mut NativeDecodeControl<'_>, value: &mut Option<T>, body: usize, grant: RetainedCloneGrant) -> Result<OutcomeAdvance, ValueError> {
        let pending_begin = self.begin.has_pending_recovery();
        let pending = self.frame.has_pending_recovery();
        if !pending_begin && !pending && self.owner.is_empty() && value.is_none() { return Ok(OutcomeAdvance::Complete); }
        if pending_begin || !pending && self.owner.is_empty() && value.is_some() {
            let demand = if pending_begin { self.begin.pending_demand().ok_or_else(|| ValueError::invariant("pending outcome admission lost its quote"))? } else { self.owner.next_owner_demands::<T>(true, &None, body)? };
            if !pending_begin { self.begin_work = self.owner.next_owner_work::<T>(true, &None, body)?; }
            let work = self.begin_work;
            return bank.run(native, |control| control.receive_effect(demand, work, &mut self.begin, |_, effect| {
                let turn = self.owner.begin_granted(value, effect);
                RetainedWorkOutcome { result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Progress(Default::default()))), work: turn.work }
            })).map(OutcomeAdvance::Begin);
        }
        if !pending && self.owner.requires_original_birth() {
            return bank.run(native, |control| control.with_retirement::<_, ValueError>(grant, |retirement| retirement.with_original_close(|loan| Ok(self.owner.step_original_birth(loan, grant))))).map(OutcomeAdvance::Birth);
        }
        let demand = if pending { self.frame.pending_demand().ok_or_else(|| ValueError::invariant("pending outcome retirement lost its quote"))? } else { self.owner.next_owner_demands::<T>(false, &None, body)? };
        if !pending { self.work = self.owner.next_owner_work::<T>(false, &None, body)?; }
        let work = self.work;
        bank.run(native, |control| control.receive_original_effect(demand, work, &mut self.frame, &mut self.producer, |control, effect, producer, action| producer.drive(&mut OutcomeCall { owner: &mut self.owner, control, source: effect.work_source_turn(), body }, effect, action))).map(OutcomeAdvance::Action)
    }
}
