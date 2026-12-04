//! 🏦️ Drives the XLSX preflight actor from the original native Source authorities.
use semio_framework_value::{OriginalRetirementFailure, RetainedCloneRef, ValueError, native_decoding::{NativeDecodeControl, NativeReceivingEffect, NativeReceivingEffectPoll}, retained_clone::OriginalEffectAuthority};
use semio_os_kernel::{RetainedDiffOwner, RetainedDiffPreflightStep};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff, snapshot::XlsxSnapshot};
use super::{preflight_producer::{PreflightCall, PreflightProducer}, source_bank::Bank};

pub struct NativePreflight {
    frame: NativeReceivingEffect<OriginalRetirementFailure>,
    producer: OriginalEffectAuthority<PreflightProducer>,
    work: u64,
    last_control_work: Option<u128>,
}

impl Default for NativePreflight {
    fn default() -> Self { Self { frame: NativeReceivingEffect::default(), producer: OriginalEffectAuthority::new(PreflightProducer), work: 0, last_control_work: None } }
}

impl NativePreflight {
    pub fn pending(&self) -> bool { self.frame.has_pending_recovery() }
    pub fn last_control_work(&self) -> Option<u128> { self.last_control_work }

    pub fn finish(self) {
        assert!(!self.frame.has_pending_recovery(), "fixture native effect still owns a pending reply");
        if let Err(_resident) = self.producer.into_producer() { panic!("fixture producer still owns a native action"); }
    }

    pub fn advance(&mut self, bank: &mut Bank, native: &mut NativeDecodeControl<'_>, owner: &mut RetainedDiffOwner<XlsxSnapshot, XlsxDiff>, diff: RetainedCloneRef<'_, XlsxDiff>, original: RetainedCloneRef<'_, XlsxSnapshot>, post: RetainedCloneRef<'_, XlsxSnapshot>, terminal: &mut Option<RetainedDiffPreflightStep>, body: usize, maximum: u64) -> Result<NativeReceivingEffectPoll<OriginalRetirementFailure>, ValueError> {
        self.last_control_work = None;
        let pending = self.frame.has_pending_recovery();
        if self.frame.phase() == semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty {
            let (selected, work) = bank.run(native, |control| {
                let before = control.actual_work();
                let selected = owner.advance_preflight_control(diff, original, post, body, maximum, super::wide_grant(), control)?;
                let work = control.actual_work().checked_sub(before).ok_or_else(|| ValueError::invariant("native preflight Work regressed"))?;
                Ok((selected, work))
            })?;
            if selected { self.last_control_work = Some(work); return Ok(NativeReceivingEffectPoll::Pending { work }); }
        }
        let demand = if pending { self.frame.pending_demand().ok_or_else(|| ValueError::invariant("pending preflight lost its quote"))? } else { owner.preflight_demand(diff, original, post, body, maximum)? };
        if !pending { self.work = owner.preflight_work_demand(diff, original, post, body, maximum)?; }
        let work = self.work;
        bank.run(native, |control| control.receive_original_effect(demand, work, &mut self.frame, &mut self.producer, |control, effect, producer, action| {
            producer.drive(&mut PreflightCall { owner, diff, original, post, control, terminal, source: effect.work_source_turn(), body, maximum }, effect, action)
        }))
    }
}
