//! 📦️ A resumable pair stage keeps original sources and all partial owners through closure.
use semio_framework_value_native_decoding_loan::NativeDecodeCloseControl;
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

/// 🪪️ The expected document identity; `kind`, `standard` and `subset` are pinned by the typed Pack admission, `document` and `schema` are compared with the received History.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OriginalPairIdentity<'a> { pub document: &'a str, pub schema: &'a str, pub kind: &'a str, pub standard: &'a str, pub subset: &'a str }
impl OriginalPairIdentity<'_> {
    /// 🪪️ Admits exactly the received History document id and schema, byte for byte.
    pub fn admits(&self, document: &str, schema: &str) -> bool { self.document == document && self.schema == schema }
}
/// ✅️ The typed genesis and History whose identity was verified before handoff.
pub type OriginalVerifiedPair<P> = (P, HistoryLog);
/// 🫴️ The concrete pair stays typed until history and document identity are independently resolved.
pub struct OriginalTypedPairStage<P: OriginalArtifactPackReceiving> {
    birth: OriginalArtifactPairBirth<P>,
    pair: Option<Box<OriginalArtifactPairReceiving<P>>>,
    digest: Option<[u8; 32]>,
    identity_verified: bool,
}
impl<P: OriginalArtifactPackReceiving> OriginalTypedPairStage<P> {
    pub fn new(pack: &[u8], spr: &[u8], limits: PackLimits, history: OriginalArtifactHistoryReadLimits, native: &NativeDecodeControl<'_>) -> Result<Self, OriginalArtifactPairFailure> {
        Ok(Self { birth: OriginalArtifactPairBirth::new(pack, spr, limits, history, native)?, pair: None, digest: None, identity_verified: false })
    }
    /// 🪪️ Compares the received History identity with the expected document and schema before any handoff.
    pub fn verify_identity(&mut self, pack: &[u8], spr: &[u8], native: &dyn NativeDecodeCloseControl, expected: OriginalPairIdentity<'_>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, OriginalArtifactPairFailure> {
        let result = (|| {
            let pair = self.pair.as_ref().ok_or_else(|| OriginalArtifactPairFailure::from(invalid("original pair has not been admitted")))?;
            pair.demands(pack, spr, native, effect.grant().maximum_copy_bytes)?;
            if !pair.is_ready() { return Err(invalid("original pair is not ready for identity verification").into()); }
            let history = pair.history_output.value().as_ref().ok_or_else(|| OriginalArtifactPairFailure::from(invalid("original pair History is absent")))?;
            if !expected.admits(&history.doc_id, &history.schema) { return Err(invalid("original pair identity differs from the expected document identity").into()); }
            self.digest = pair.pack_digest();
            self.identity_verified = true;
            Ok(Default::default())
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() }
    }
    /// 🌱️ After parser closure, the exact owned Pack enters its admitted typed genesis under the digest scanned in bounded chunks.
    pub fn admit_genesis(&mut self, verified: &mut Option<OriginalVerifiedPair<P>>, pack: &mut Option<Vec<u8>>, output: &mut Option<(semio_os_vcs::io::binary::genesis::AdmittedArtifactGenesis<P>, HistoryLog)>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, OriginalArtifactPairFailure> {
        let result = (|| {
            if !self.identity_verified || !(self.pair.is_none() && self.birth.terminal_is_empty()) { return Err(invalid("original pair genesis requires a verified and closed pair").into()); }
            if output.is_some() || verified.is_none() || pack.is_none() { return Err(invalid("original pair genesis inputs are not exactly present").into()); }
            let digest = self.digest.ok_or_else(|| OriginalArtifactPairFailure::from(invalid("original pair digest is absent")))?;
            let demand = metadata::<(semio_os_vcs::io::binary::genesis::AdmittedArtifactGenesis<P>, HistoryLog)>();
            if !funds(effect.grant(), demand) || effect.maximum_work_units() == 0 { return Ok(Default::default()); }
            perform(effect)?;
            let (snapshot, history) = verified.take().unwrap();
            let bytes = pack.take().unwrap();
            *output = Some((semio_os_vcs::io::binary::genesis::AdmittedArtifactGenesis::from_verified_pack(snapshot, bytes, digest), history));
            Ok(receipt(demand))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() }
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
#[path="🔐️owned/🦀️.rs"]
mod owned;
pub use owned::*;
