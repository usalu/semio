//! 🧰️ Original-owner preparation of the inline BRep header claim and exact Pack.

use super::{CapturedClaim, ClaimCapture, InlineCarrierRefusal, INLINE_CARRIER_MAX_BYTES, SOURCE_CARRIER_HEADER_BYTES, parse_inline_header};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;

/// 📦️ The exact native Pack and producer metadata ready for typed snapshot receiving.
#[derive(semio_framework_value::RetireOwned)]
pub struct PreparedSourceCarrier {
    claim: CapturedClaim,
    bytes: Vec<u8>,
}

impl PreparedSourceCarrier {
    /// 🪪️ Returns the claim captured from this original Pack.
    pub fn claim(&self) -> &CapturedClaim { &self.claim }

    /// 📚️ Borrows the exact Pack without allowing the allocation to be replaced during decode.
    pub fn pack(&self) -> &[u8] { &self.bytes[self.claim.pack_offset..] }

    /// 📦️ Borrows the full original carrier for preservation with the derived preview.
    pub fn carrier(&self) -> &[u8] { &self.bytes }
}

/// 🛬️ Holds the original file allocation while its producer claim is checked.
#[derive(semio_framework_value::RetireOwned)]
pub struct SourceCarrierPreparation {
    bytes: Option<Vec<u8>>,
    capture: Option<ClaimCapture>,
    claim: Option<CapturedClaim>,
    pack_limit: Option<InlineCarrierRefusal>,
    generation: u64,
    cancelled: bool,
    taken: bool,
}

impl SourceCarrierPreparation {
    /// 🌱️ Transfers the original byte owner into the preparation without copying its payload.
    pub fn start(
        input: &mut Option<Vec<u8>>,
        generation: u64,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(Option<Self>, RetainedCloneProgress), ValueError> {
        let bytes = input.as_ref().ok_or_else(|| ValueError::invariant("BRep carrier input is absent"))?;
        if !(SOURCE_CARRIER_HEADER_BYTES..=INLINE_CARRIER_MAX_BYTES).contains(&bytes.len()) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "BRep carrier is outside its inline extent"));
        }
        let copy_bytes = size_of::<Option<Vec<u8>>>() + size_of::<Option<Self>>();
        let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? { return Ok((None, Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("BRep carrier admission did not have funded work")); }
        let owner = Self {
            bytes: input.take(), capture: None, claim: None, pack_limit: None, generation,
            cancelled: false, taken: false,
        };
        Ok((Some(owner), RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() }))
    }

    /// ⏭️ Advances producer claim validation by one funded fragment.
    pub fn step(
        &mut self,
        generation: u64,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        self.accept_generation(generation)?;
        if self.claim.is_some() || self.pack_limit.is_some() { return Ok(Default::default()); }
        let bytes = self.bytes.as_deref().ok_or_else(|| ValueError::invariant("BRep carrier bytes are absent"))?;
        if let Some(capture) = self.capture.as_mut() {
            if capture.ready() {
                let (claim, progress) = capture.take(effect)?;
                self.claim = claim;
                return Ok(progress);
            }
            return capture.step(bytes, generation, effect);
        }
        let copy_bytes = size_of::<Option<InlineCarrierRefusal>>();
        let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? { return Ok(Default::default()); }
        if let Err(InlineCarrierRefusal::PackLimit { bytes, maximum }) = parse_inline_header(bytes) {
            if !effect.performed(1)? { return Err(ValueError::invariant("BRep Pack limit classification did not have funded work")); }
            self.pack_limit = Some(InlineCarrierRefusal::PackLimit { bytes, maximum });
            return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() });
        }
        let (capture, progress) = ClaimCapture::start(bytes, generation, effect)?;
        self.capture = capture;
        Ok(progress)
    }

    /// 📏️ Borrows the paid limit cause while the same preparation remains current.
    pub fn pack_limit(&self) -> Option<InlineCarrierRefusal> {
        if self.cancelled || self.taken { return None; }
        self.pack_limit
    }

    /// ✅️ Reports whether both the exact Pack and its validated claim are ready.
    pub fn ready(&self) -> bool {
        !self.cancelled && !self.taken && self.claim.is_some() && self.bytes.is_some()
    }

    /// 📤️ Transfers the complete claim and Pack in the same funded action.
    pub fn take(
        &mut self,
        generation: u64,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(Option<PreparedSourceCarrier>, RetainedCloneProgress), ValueError> {
        self.accept_generation(generation)?;
        if !self.ready() { return Err(ValueError::invariant("BRep carrier preparation is incomplete")); }
        let copy_bytes = size_of::<Option<CapturedClaim>>() + size_of::<Option<Vec<u8>>>()
            + size_of::<Option<PreparedSourceCarrier>>() + size_of::<bool>();
        let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? { return Ok((None, Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::invariant("BRep carrier handoff did not have funded work")); }
        let bytes = self.bytes.take().expect("ready carrier preparation has its original backing");
        let claim = self.claim.take().expect("ready carrier preparation has its claim");
        self.taken = true;
        Ok((Some(PreparedSourceCarrier { claim, bytes }), RetainedCloneProgress {
            copied_items: 1, copied_bytes: copy_bytes, ..Default::default()
        }))
    }

    /// 🛑️ Withholds partial state and leaves all owned storage available for retirement.
    pub fn cancel(&mut self) { self.cancelled = true; }

    fn accept_generation(&self, generation: u64) -> Result<(), ValueError> {
        if self.cancelled {
            return Err(ValueError::literal(ValueRefusalKind::Canceled, "BRep carrier preparation was cancelled"));
        }
        if self.taken || self.generation != generation {
            return Err(ValueError::invariant("BRep carrier preparation no longer owns this generation"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brep::{Frame, Unit, encode_source_carrier};
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};

    #[test]
    fn pack_limit_is_paid_and_retained_until_terminal_refusal() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📦️carrier/🧪️limits.json")).unwrap();
        let maximum = fixture["limit"].as_u64().unwrap() as usize;
        let grant = RetainedCloneGrant { maximum_items: 128, maximum_copy_bytes: 8192, maximum_capacity_bytes: 8192, maximum_release_bytes: 8192, maximum_depth: 64 };
        let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
        let mut wallet = AuthoringWallet::new(grant, 1 << 20);
        let mut input = Some(encode_source_carrier("x", Unit::Millimetre, Frame::ZUp, &vec![0; maximum + 1]).unwrap());
        let (turn, _) = wallet.run_settled(grant, 1, |effect| {
            let result = SourceCarrierPreparation::start(&mut input, 8, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        }).unwrap().unwrap();
        let (owner, progress) = turn.result.unwrap(); wallet.post(progress).unwrap();
        let mut owner = owner.unwrap();
        let (turn, _) = wallet.run_settled(denied, 1, |effect| {
            let result = owner.step(8, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        }).unwrap().unwrap();
        assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap(), Default::default());
        assert_eq!(owner.pack_limit(), None);
        let (turn, _) = wallet.run_settled(grant, 1, |effect| {
            let result = owner.step(8, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        }).unwrap().unwrap();
        assert_eq!(turn.work, 1); wallet.post(turn.result.unwrap()).unwrap();
        assert_eq!(owner.pack_limit(), Some(super::super::InlineCarrierRefusal::PackLimit { bytes: maximum + 1, maximum }));
        assert!(!owner.ready()); owner.cancel(); assert_eq!(owner.pack_limit(), None);
        for malformed in 0..2 {
            let mut bytes = encode_source_carrier("x", Unit::Millimetre, Frame::ZUp, &vec![0; maximum + 1]).unwrap();
            if malformed == 0 { bytes[0] = 0; } else { bytes.pop(); }
            let mut input = Some(bytes);
            let (turn, _) = wallet.run_settled(grant, 1, |effect| {
                let result = SourceCarrierPreparation::start(&mut input, 9, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            }).unwrap().unwrap();
            let (owner, progress) = turn.result.unwrap(); wallet.post(progress).unwrap();
            let mut owner = owner.unwrap();
            let (turn, _) = wallet.run_settled(grant, 1, |effect| {
                let result = owner.step(9, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            }).unwrap().unwrap();
            assert!(turn.result.is_err()); assert_eq!(owner.pack_limit(), None);
        }
    }

    #[test]
    fn exact_pack_and_claim_move_once_after_funded_preparation() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("../🧪️tests/🔣️carrier-boundaries.json")).unwrap();
        let id = fixture["sourceId"].as_str().unwrap();
        let pack = include_bytes!("../../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🖼️assets/🧊️solid/🎒️.pack.semio");
        let generation = fixture["preparation"]["generation"].as_u64().unwrap();
        let foreign = fixture["preparation"]["foreignGeneration"].as_u64().unwrap();
        let grant = RetainedCloneGrant {
            maximum_items: 128, maximum_copy_bytes: 8192, maximum_capacity_bytes: 8192,
            maximum_release_bytes: 8192, maximum_depth: 64,
        };
        let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
        let mut wallet = AuthoringWallet::new(grant, 1 << 20);
        let mut input = Some(encode_source_carrier(id, Unit::Millimetre, Frame::ZUp, pack).unwrap());
        let original = input.as_ref().unwrap().as_ptr();

        let (turn, _) = wallet.run_settled(denied, 1, |effect| {
            let result = SourceCarrierPreparation::start(&mut input, generation, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        }).unwrap().unwrap();
        assert!(turn.result.unwrap().0.is_none());
        assert!(input.is_some());

        let (turn, _) = wallet.run_settled(grant, 1, |effect| {
            let result = SourceCarrierPreparation::start(&mut input, generation, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        }).unwrap().unwrap();
        let (owner, progress) = turn.result.unwrap();
        wallet.post(progress).unwrap();
        let mut owner = owner.unwrap();
        assert!(input.is_none());

        let (turn, _) = wallet.run_settled(grant, 64, |effect| {
            let result = owner.step(foreign, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        }).unwrap().unwrap();
        assert!(turn.result.is_err());
        assert_eq!(turn.work, 0);

        for _ in 0..fixture["preparation"]["maximumTurns"].as_u64().unwrap() {
            if owner.ready() { break; }
            let (turn, _) = wallet.run_settled(grant, 64, |effect| {
                let result = owner.step(generation, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
            }).unwrap().unwrap();
            wallet.post(turn.result.unwrap()).unwrap();
        }
        assert!(owner.ready());
        let (turn, _) = wallet.run_settled(denied, 1, |effect| {
            let result = owner.take(generation, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        }).unwrap().unwrap();
        assert!(turn.result.unwrap().0.is_none());
        assert!(owner.ready());
        let (turn, _) = wallet.run_settled(grant, 1, |effect| {
            let result = owner.take(generation, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        }).unwrap().unwrap();
        let (prepared, progress) = turn.result.unwrap();
        wallet.post(progress).unwrap();
        let prepared = prepared.unwrap();
        assert!(!owner.ready());
        assert_eq!(prepared.claim().source_id(), id);
        assert_eq!(prepared.claim().unit, Unit::Millimetre);
        assert_eq!(prepared.claim().frame, Frame::ZUp);
        assert_eq!(prepared.pack(), pack);
        assert_eq!(prepared.carrier(), encode_source_carrier(id, Unit::Millimetre, Frame::ZUp, pack).unwrap());
        assert_eq!(prepared.carrier().as_ptr(), original);
        check_original_decode(prepared, fixture["preparation"]["maximumTurns"].as_u64().unwrap());
    }

    fn check_original_decode(prepared: PreparedSourceCarrier, maximum_turns: u64) {
        use crate::pack::snapshot::ArtifactPack;
        use semio_framework_job::{Generation, OperationId, OriginalJobDecodeOwner, OriginalJobFixtureCaller};
        use semio_framework_value::retirement::controlled::ControlledRetirement;

        let grant = RetainedCloneGrant {
            maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20,
            maximum_release_bytes: 1 << 20, maximum_depth: 128,
        };
        let expected = crate::brep::SemioBrepSnapshot::decode_pack(prepared.pack()).unwrap();
        let pointer = prepared.pack().as_ptr();
        let mut caller = OriginalJobFixtureCaller::admit(
            OperationId(922), Generation(1), grant, semio_framework_job::default_now_us, u64::MAX, 1 << 24,
        );
        let mut owner = OriginalJobDecodeOwner::empty();
        for _ in 0..maximum_turns {
            if caller.turn(grant, |cx| Ok(owner.admit_step(cx)?)).unwrap() { break; }
        }
        assert!(owner.source_loan_admitted());

        let mut receiving = crate::brep::InlineBrepReceiving::default();
        for _ in 0..maximum_turns {
            if caller.turn_with_decoder(grant, &mut owner, |cx| receiving.step(&prepared, cx)).unwrap() { break; }
        }
        let mut output = None;
        assert!(caller.turn_with_decoder(grant, &mut owner, |cx| receiving.take(&prepared, &mut output, cx)).unwrap());
        assert_eq!(output.as_ref(), Some(&expected));
        assert_eq!(prepared.pack().as_ptr(), pointer);
        let mut duplicate_output = None;
        assert!(caller.turn_with_decoder(grant, &mut owner, |cx| receiving.take(&prepared, &mut duplicate_output, cx)).is_err());

        for _ in 0..maximum_turns {
            if receiving.terminal_is_empty() { break; }
            receiving.close_demand(grant.maximum_copy_bytes).unwrap();
            caller.turn_with_decoder(grant, &mut owner, |cx|
                cx.with_original_retirement(|cx| receiving.close_step(cx).map(|_| ()))
            ).unwrap();
        }
        assert!(receiving.terminal_is_empty());

        let mut retirement = ControlledRetirement::retain((prepared, output.unwrap()));
        for _ in 0..maximum_turns {
            if retirement.terminal_is_empty() { break; }
            caller.turn_with_decoder(grant, &mut owner, |cx| cx.with_original_retirement(|cx| {
                let body = cx.retained_grant().maximum_copy_bytes;
                let demand = retirement.next_demand(body)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| retirement.step(body, effect)).map(|_| ())
            })).unwrap();
        }
        assert!(retirement.terminal_is_empty());

        for _ in 0..maximum_turns {
            if owner.terminal_is_empty() { break; }
            caller.turn(grant, |cx| cx.with_original_retirement(|cx| owner.close_on_source(cx).map(|_| ()))).unwrap();
        }
        assert!(owner.terminal_is_empty());
        caller.retire(grant);
    }
}
