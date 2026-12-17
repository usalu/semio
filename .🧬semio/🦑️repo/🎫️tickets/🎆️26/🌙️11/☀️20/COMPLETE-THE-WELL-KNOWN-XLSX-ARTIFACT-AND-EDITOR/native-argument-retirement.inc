//! 🧹️ Retires the admitted argument owner through its original decoder and retained reply.
use super::decoder_scope::NativePasteDecoderReceipt;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{
    OriginalRetirementFailure, RetainedCloneGrant, RetirementDemand, ValueError,
    retained_clone::{OriginalEffectAuthority, OriginalEffectProducer, OriginalSourceTurnIdentity},
};
use semio_framework_value_native_owned::native_decoding::{
    NativeReceivingEffect, NativeReceivingEffectPoll, NativeReceivingFailure,
};
use semio_s_artifact_stdio_xlsx_base_native_packet::{
    action_source::OwnedArgumentSource,
    close_producer::{ClipboardCloseContext, ClipboardCloseProducer, ClipboardCloseTarget},
};
use std::mem::size_of;

#[derive(Clone, Copy)]
struct CloseOffer {
    turn: OriginalSourceTurnIdentity,
    body: usize,
    demand: RetirementDemand,
    grant: RetainedCloneGrant,
    work: u64,
}

/// 🪢️ Holds one exact original retirement action until its child and typed reply have returned.
#[derive(Default)]
pub struct ArgumentRetirement {
    offer: Option<CloseOffer>,
    authority: Option<OriginalEffectAuthority<ClipboardCloseProducer>>,
    frame: NativeReceivingEffect<OriginalRetirementFailure>,
    returned: bool,
}

impl ArgumentRetirement {
    /// 📏️ Prices installing or retiring the inline original effect authority and offer.
    pub fn custody_bytes() -> usize {
        size_of::<Option<CloseOffer>>() + size_of::<Option<OriginalEffectAuthority<ClipboardCloseProducer>>>() + size_of::<bool>()
    }

    /// 🎟️ Selects the exact source handle, demand, work and slice used by every later retry.
    pub fn select(source: &mut OwnedArgumentSource, body: usize, turn: OriginalSourceTurnIdentity)
        -> Result<impl FnOnce(&mut Self) + use<>, ValueError>
    {
        let (demand, work) = source.close_quote(body)?;
        if work == 0 { return Err(invalid()); }
        let context = ClipboardCloseContext { target: ClipboardCloseTarget::Arguments(source), body, turn };
        let producer = ClipboardCloseProducer::select(&context)?;
        let grant = StepContext::native_retirement_quote(demand, work).0;
        let offer = CloseOffer { turn, body, demand, grant, work };
        Ok(move |owner: &mut Self| {
            assert!(owner.terminal_is_empty());
            owner.authority = Some(OriginalEffectAuthority::new(producer));
            owner.offer = Some(offer);
        })
    }

    /// ⏭️ Drives or recovers the resident original producer without replacing its Work or reply.
    pub fn receive(
        &mut self, source: &mut OwnedArgumentSource, output: &mut Option<NativePasteDecoderReceipt>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        let offer = self.offer.ok_or_else(invalid)?;
        let authority = self.authority.as_mut().ok_or_else(invalid)?;
        if !cx.original_retirement_active() || cx.original_source_turn_identity() != Some(offer.turn)
            || cx.native_receiving_identity().is_none() || self.returned || output.is_some()
        {
            return Err(invalid().into());
        }
        let mut context = ClipboardCloseContext {
            target: ClipboardCloseTarget::Arguments(source), body: offer.body, turn: offer.turn,
        };
        authority.producer().validate_context(&context)?;
        let frame = &mut self.frame;
        let returned = &mut self.returned;
        cx.with_native_retirement_receiving_exact_value(output, (offer.grant, offer.work), |native, offered, available| {
            if offered != offer.grant || available < offer.work { return Err(invalid()); }
            match native.receive_original_effect(offer.demand, offer.work, frame, authority, |_, effect, owner, action| {
                if effect.work_source_turn() != Some(offer.turn) { return Err(invalid()); }
                owner.drive(&mut context, effect, action)
            })? {
                NativeReceivingEffectPoll::Pending { .. } => Ok(Ok(())),
                NativeReceivingEffectPoll::Complete(outcome) => {
                    *returned = true;
                    Ok(outcome.result.map(|_| ()).map_err(NativeReceivingFailure::RetirementEffect))
                }
            }
        })
    }

    /// 🪹️ Reports a returned original action before its separately paid inline retirement.
    pub fn can_retire(&self) -> bool {
        self.returned && self.frame.has_no_retained_custody()
            && self.authority.as_ref().is_some_and(|authority| !authority.has_pending_action())
    }

    /// ♻️ Returns the plain producer once all of its native custody has been paid.
    pub fn retire(&mut self) {
        assert!(self.can_retire());
        let Some(authority) = self.authority.take() else { unreachable!() };
        match authority.into_producer() {
            Ok(_) => { self.offer = None; self.returned = false; }
            Err(authority) => {
                self.authority = Some(authority);
                unreachable!("the idle original argument retirement producer was never born into another Work")
            }
        }
    }

    /// 📫️ Reports whether a new source action may be selected.
    pub fn terminal_is_empty(&self) -> bool {
        self.offer.is_none() && self.authority.is_none() && !self.returned && self.frame.has_no_retained_custody()
    }
}

fn invalid() -> ValueError { ValueError::invariant("original argument retirement changed its source or frozen offer") }
