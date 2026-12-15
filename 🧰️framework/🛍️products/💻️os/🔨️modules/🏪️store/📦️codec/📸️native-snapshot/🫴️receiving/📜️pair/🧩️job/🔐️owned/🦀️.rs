//! 🔐️ Pair sources stay exclusively owned and immutable until their paid handoff or cancellation.
use super::*;

/// 🧳️ The original Pack and SPR move into this job before the source-bound scan begins.
pub struct OriginalOwnedPairJob<P: OriginalArtifactPackReceiving + Send + 'static> {
    pack: OwnedSlot<Vec<u8>>,
    spr: OwnedSlot<Vec<u8>>,
    stage: OriginalTypedPairStage<P>,
    verified: OwnedSlot<OriginalVerifiedPair<P>>,
}
impl<P: OriginalArtifactPackReceiving + Send + 'static> OriginalOwnedPairJob<P> {
    /// 📏️ Prices only the inline header; both byte allocations remain their original owners.
    pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() } }
    /// 🎟️ Moves the original sources only after the actual effect admits their job header.
    pub fn admit(pack: &mut Option<Vec<u8>>, spr: &mut Option<Vec<u8>>, limits: PackLimits, history: OriginalArtifactHistoryReadLimits, native: &NativeDecodeControl<'_>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, OriginalArtifactPairFailure> {
        let result = (|| {
            if output.is_some() { return Err(invalid("owned pair job destination is occupied").into()); }
            let pack_ref = pack.as_ref().ok_or_else(|| OriginalArtifactPairFailure::from(invalid("original Pack is absent")))?;
            let spr_ref = spr.as_ref().ok_or_else(|| OriginalArtifactPairFailure::from(invalid("original SPR is absent")))?;
            let demand = Self::birth_demand();
            if !funds(effect.grant(), demand) || effect.maximum_work_units() == 0 { return Ok(Default::default()); }
            let stage = OriginalTypedPairStage::new(pack_ref, spr_ref, limits, history, native)?;
            perform(effect)?;
            let mut original_pack = OwnedSlot::default();
            let mut original_spr = OwnedSlot::default();
            *original_pack.value = pack.take();
            *original_spr.value = spr.take();
            *output = Some(Self { pack: original_pack, spr: original_spr, stage, verified: Default::default() });
            Ok(receipt(demand))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() }
    }
    fn sources(&self) -> Result<(&[u8], &[u8]), OriginalArtifactPairFailure> {
        Ok((self.pack.value.as_ref().ok_or_else(|| OriginalArtifactPairFailure::from(invalid("original Pack is absent")))?, self.spr.value.as_ref().ok_or_else(|| OriginalArtifactPairFailure::from(invalid("original SPR is absent")))?))
    }
    pub fn demands(&self, native: &dyn NativeDecodeCloseControl, body: usize) -> Result<RetirementDemand, OriginalArtifactPairFailure> {
        let (pack, spr) = self.sources()?; self.stage.demands(pack, spr, native, body)
    }
    pub fn step(&mut self, native: &mut NativeDecodeControl<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, OriginalArtifactPairFailure> {
        match (self.pack.value.as_ref(), self.spr.value.as_ref()) {
            (Some(pack), Some(spr)) => self.stage.step(pack, spr, native, body, effect),
            _ => RetainedWorkOutcome { result: Err(invalid("original pair sources are absent").into()), work: effect.performed_work() },
        }
    }
    pub fn is_ready(&self) -> bool { self.stage.is_ready() }
    pub fn verify_identity(&mut self, native: &dyn NativeDecodeCloseControl, expected: OriginalPairIdentity<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, OriginalArtifactPairFailure> {
        match (self.pack.value.as_ref(), self.spr.value.as_ref()) {
            (Some(pack), Some(spr)) => self.stage.verify_identity(pack, spr, native, expected, effect),
            _ => RetainedWorkOutcome { result: Err(invalid("original pair sources are absent").into()), work: effect.performed_work() },
        }
    }
    pub fn take_pair(&mut self, native: &dyn NativeDecodeCloseControl, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, OriginalArtifactPairFailure> {
        match (self.pack.value.as_ref(), self.spr.value.as_ref()) {
            (Some(pack), Some(spr)) => self.stage.take_pair(pack, spr, native, &mut self.verified.value, effect),
            _ => RetainedWorkOutcome { result: Err(invalid("original pair sources are absent").into()), work: effect.performed_work() },
        }
    }
    /// ♻️ Closes the pair parser while keeping both original sources immutable.
    pub fn close_pair_step(&mut self, native: &mut dyn NativeDecodeCloseControl, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<RetainedCloneStep, OriginalArtifactPairFailure> {
        match (self.pack.value.as_ref(), self.spr.value.as_ref()) {
            (Some(pack), Some(spr)) => self.stage.close_step(pack, spr, native, effect),
            _ => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid("original pair sources are absent").into()), work: effect.performed_work() }),
        }
    }
    pub fn pair_closed(&self) -> bool { self.stage.terminal_is_empty() }
    /// ✅️ Reports that the verified typed genesis and History were taken from the parser.
    pub fn has_verified_pair(&self) -> bool { self.verified.value.is_some() }
    /// 🌱️ After parser closure, the exact owned Pack enters the admitted typed genesis.
    pub fn admit_genesis(&mut self, output: &mut Option<(semio_os_vcs::io::binary::genesis::AdmittedArtifactGenesis<P>, HistoryLog)>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, OriginalArtifactPairFailure> {
        self.stage.admit_genesis(&mut self.verified.value, &mut self.pack.value, output, effect)
    }
    /// 📏️ Quotes the actual next source, decoder or typed-owner retirement turn.
    pub fn close_demands(&self, native: &dyn NativeDecodeCloseControl, body: usize) -> Result<RetirementDemand, OriginalArtifactPairFailure> {
        if !self.stage.terminal_is_empty() { let (pack, spr) = self.sources()?; return self.stage.close_demands(pack, spr, native, body); }
        if !self.verified.terminal_is_empty() { return self.verified.close_demands(body).map_err(Into::into); }
        if !self.pack.terminal_is_empty() { return self.pack.close_demands(body).map_err(Into::into); }
        if !self.spr.terminal_is_empty() { return self.spr.close_demands(body).map_err(Into::into); }
        Ok(Default::default())
    }
    /// ♻️ Cancels and releases every retained source and partial typed owner through paid turns.
    pub fn close_step(&mut self, native: &mut dyn NativeDecodeCloseControl, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<RetainedCloneStep, OriginalArtifactPairFailure> {
        if !self.stage.terminal_is_empty() { return self.close_pair_step(native, effect); }
        let result = if !self.verified.terminal_is_empty() { closed(self.verified.close_step(effect)) }
            else if !self.pack.terminal_is_empty() { closed(self.pack.close_step(effect)) }
            else if !self.spr.terminal_is_empty() { closed(self.spr.close_step(effect)) }
            else { Ok(RetainedCloneStep::Complete(Default::default())) };
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
    }
    pub fn terminal_is_empty(&self) -> bool { self.stage.terminal_is_empty() && self.verified.terminal_is_empty() && self.pack.terminal_is_empty() && self.spr.terminal_is_empty() }
}
