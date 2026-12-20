//! ♻️ Closes the XLSX central owner through its original native retirement loan.
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use semio_framework_value::{OriginalRetirementFailure, OriginalRetirementPoll, RetainedAllocationEffect, ValueError, native_decoding::{NativeDecodeControl, NativeReceivingEffect, NativeReceivingEffectPoll}, retained_clone::{OriginalEffectAuthority, OriginalEffectProducer, OriginalEffectReply, OriginalEffectReplyComplete, OriginalSourceTurnIdentity, RetainedCloneGrant, RetainedCloneStep}};
use semio_os_kernel::RetainedDiffOwner;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff, snapshot::XlsxSnapshot};
use super::source_bank::Bank;

pub struct CloseCall<'turn, 'source> { owner: &'turn mut RetainedDiffOwner<XlsxSnapshot, XlsxDiff>, control: &'turn mut NativeDecodeControl<'source>, source: Option<OriginalSourceTurnIdentity>, body: usize }
pub struct CloseProducer;
impl CloseProducer {
    fn forward<'reply>(call: &mut CloseCall<'_, '_>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, RetainedCloneStep, OriginalRetirementFailure>, recover: bool) -> Result<OriginalEffectReplyComplete<'reply, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        if call.owner.requires_original_control() {
            call.control.with_retirement::<_, ValueError>(effect.grant(), |retirement| retirement.with_original_close(|loan| if recover { call.owner.recover_close_original_into(loan, call.body, effect, reply) } else { call.owner.close_original_into(loan, call.body, effect, reply) }))
        } else if recover { call.owner.recover_close_into(call.body, effect, reply) } else { call.owner.close_into(call.body, effect, reply) }
    }
}
impl OriginalEffectProducer for CloseProducer {
    type Output = RetainedCloneStep; type Failure = OriginalRetirementFailure;
    type Context<'turn, 'source> = CloseCall<'turn, 'source> where 'source: 'turn;
    fn validate_context<'turn, 'source>(&self, _: &Self::Context<'turn, 'source>) -> Result<(), ValueError> where 'source: 'turn { Ok(()) }
    fn source_turn<'turn, 'source>(&self, call: &Self::Context<'turn, 'source>) -> Option<OriginalSourceTurnIdentity> where 'source: 'turn { call.source }
    fn receive<'reply, 'turn, 'source>(&mut self, call: &mut Self::Context<'turn, 'source>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, Self::Output, Self::Failure>) -> Result<OriginalEffectReplyComplete<'reply, Self::Output, Self::Failure>, ValueError> where 'source: 'turn { Self::forward(call, effect, reply, false) }
    fn recover<'reply, 'turn, 'source>(&mut self, call: &mut Self::Context<'turn, 'source>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'reply, Self::Output, Self::Failure>) -> Result<OriginalEffectReplyComplete<'reply, Self::Output, Self::Failure>, ValueError> where 'source: 'turn { Self::forward(call, effect, reply, true) }
}

pub enum CloseAdvance {
    Complete,
    Recovery(semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneProgress, semio_framework_value::OriginalReceivingPrimary>),
    Birth(OriginalRetirementPoll),
    Action(NativeReceivingEffectPoll<OriginalRetirementFailure>),
}
pub struct NativeClose { frame: NativeReceivingEffect<OriginalRetirementFailure>, producer: OriginalEffectAuthority<CloseProducer>, work: u64, started: bool }
impl Default for NativeClose { fn default() -> Self { Self { frame: NativeReceivingEffect::default(), producer: OriginalEffectAuthority::new(CloseProducer), work: 0, started: false } } }
impl NativeClose {
    pub fn finish(self) {
        assert!(!self.frame.has_pending_recovery(), "fixture native effect still owns a pending reply");
        if let Err(_resident) = self.producer.into_producer() { panic!("fixture producer still owns a native action"); }
    }

    pub fn advance(&mut self, bank: &mut Bank, native: &mut NativeDecodeControl<'_>, owner: &mut RetainedDiffOwner<XlsxSnapshot, XlsxDiff>, body: usize, grant: RetainedCloneGrant) -> Result<CloseAdvance, ValueError> {
        if !self.started { owner.begin_close(); self.started = true; }
        if owner.terminal_is_empty() && !self.frame.has_pending_recovery() { return Ok(CloseAdvance::Complete); }
        let pending = self.frame.has_pending_recovery();
        if !pending && owner.pending_preflight_close_demand().is_some() {
            return bank.run(native, |control| control.with_retirement::<_, ValueError>(grant, |retirement| Ok(owner.recover_preflight_close(retirement)))).map(CloseAdvance::Recovery);
        }
        if !pending && owner.requires_original_birth() {
            return bank.run(native, |control| control.with_retirement::<_, ValueError>(grant, |retirement| retirement.with_original_close(|loan| Ok(owner.close_original_birth_step(loan, grant))))).map(CloseAdvance::Birth);
        }
        let demand = if pending { self.frame.pending_demand().ok_or_else(|| ValueError::invariant("pending central close lost its quote"))? } else { owner.close_demand(body)? };
        if !pending { self.work = owner.close_work_demand(body)?; }
        let work = self.work;
        bank.run(native, |control| control.receive_original_effect(demand, work, &mut self.frame, &mut self.producer, |control, effect, producer, action| producer.drive(&mut CloseCall { owner, control, source: effect.work_source_turn(), body }, effect, action))).map(CloseAdvance::Action)
    }
}
