//! 📦️ A resumable pair stage keeps original sources and all partial owners through closure.
use super::*;

/// 🧩️ The erased source stage accepts only its original sources and native owner.
pub trait OriginalPairStage: Send {
    fn demands(&self, pack: &[u8], spr: &[u8], native: &dyn NativeDecodeCloseControl, body: usize) -> Result<RetirementDemand, OriginalArtifactPairFailure>;
    fn step(&mut self, pack: &[u8], spr: &[u8], native: &mut NativeDecodeControl<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, OriginalArtifactPairFailure>;
    fn is_ready(&self) -> bool;
    fn close_demands(&self, pack: &[u8], spr: &[u8], native: &dyn NativeDecodeCloseControl, body: usize) -> Result<RetirementDemand, OriginalArtifactPairFailure>;
    fn close_step(&mut self, pack: &[u8], spr: &[u8], native: &mut dyn NativeDecodeCloseControl, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<RetainedCloneStep, OriginalArtifactPairFailure>;
    fn terminal_is_empty(&self) -> bool;
}

/// 🫴️ The concrete pair stays typed until history and document identity are independently resolved.
pub struct OriginalTypedPairStage<P: OriginalArtifactPackReceiving> {
    birth: OriginalArtifactPairBirth<P>,
    pair: Option<Box<OriginalArtifactPairReceiving<P>>>,
}
impl<P: OriginalArtifactPackReceiving> OriginalTypedPairStage<P> {
    pub fn new(pack: &[u8], spr: &[u8], limits: PackLimits, history: OriginalArtifactHistoryReadLimits, native: &NativeDecodeControl<'_>) -> Result<Self, OriginalArtifactPairFailure> {
        Ok(Self { birth: OriginalArtifactPairBirth::new(pack, spr, limits, history, native)?, pair: None })
    }
    /// 📬️ Transfers the original genesis and history only after their receive completes.
    pub fn take_pair(&mut self, pack: &[u8], spr: &[u8], native: &dyn NativeDecodeCloseControl, output: &mut Option<(P, HistoryLog)>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, OriginalArtifactPairFailure> {
        let result = (|| {
            let pair = self.pair.as_mut().ok_or_else(|| OriginalArtifactPairFailure::from(invalid("original pair has not been admitted")))?;
            pair.demands(pack, spr, native, effect.grant().maximum_copy_bytes)?;
            if !pair.is_ready() || output.is_some() { return Err(invalid("original pair is not ready for handoff").into()); }
            if !funds(effect.grant(), pair.take_demand()) || effect.maximum_work_units() == 0 { return Ok(Default::default()); }
            perform(effect)?;
            pair.take_into(output, effect.grant()).map_err(Into::into)
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() }
    }
}
impl<P: OriginalArtifactPackReceiving + Send + 'static> OriginalPairStage for OriginalTypedPairStage<P> {
    fn demands(&self, pack: &[u8], spr: &[u8], native: &dyn NativeDecodeCloseControl, body: usize) -> Result<RetirementDemand, OriginalArtifactPairFailure> {
        match &self.pair { Some(pair) => pair.demands(pack, spr, native, body), None => self.birth.demands(pack, spr, native, body).map_err(Into::into) }
    }
    fn step(&mut self, pack: &[u8], spr: &[u8], native: &mut NativeDecodeControl<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, OriginalArtifactPairFailure> {
        match &mut self.pair { Some(pair) => pair.step(pack, spr, native, body, effect), None => self.birth.step(pack, spr, native, body, &mut self.pair, effect) }
    }
    fn is_ready(&self) -> bool { self.pair.as_ref().is_some_and(|pair| pair.is_ready()) }
    fn close_demands(&self, pack: &[u8], spr: &[u8], native: &dyn NativeDecodeCloseControl, body: usize) -> Result<RetirementDemand, OriginalArtifactPairFailure> {
        match &self.pair {
            Some(pair) if pair.terminal_is_empty() => { pair.close_demands(pack, spr, native, body)?; Ok(RetirementDemand { copy_bytes: size_of::<Option<Box<OriginalArtifactPairReceiving<P>>>>(), release_bytes: size_of::<OriginalArtifactPairReceiving<P>>(), depth: 1, ..Default::default() }) },
            Some(pair) => pair.close_demands(pack, spr, native, body),
            None => self.birth.close_demands(pack, spr, native).map_err(Into::into),
        }
    }
    fn close_step(&mut self, pack: &[u8], spr: &[u8], native: &mut dyn NativeDecodeCloseControl, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<RetainedCloneStep, OriginalArtifactPairFailure> {
        if let Some(pair) = &mut self.pair {
            if !pair.terminal_is_empty() { return pair.close_step(pack, spr, native, effect); }
            let result = (|| {
                let demand = self.close_demands(pack, spr, native, effect.grant().maximum_copy_bytes)?;
                if !funds(effect.grant(), demand) || effect.maximum_work_units() == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
                perform(effect)?;
                drop(self.pair.take());
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }))
            })();
            return RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() });
        }
        let turn = self.birth.close_step(pack, spr, native, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(RetainedCloneStep::Progress).map_err(Into::into), work: turn.work })
    }
    fn terminal_is_empty(&self) -> bool { self.pair.is_none() && self.birth.terminal_is_empty() }
}
