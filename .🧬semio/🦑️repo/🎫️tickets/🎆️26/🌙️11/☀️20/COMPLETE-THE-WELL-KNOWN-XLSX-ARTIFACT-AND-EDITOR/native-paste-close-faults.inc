//! 🧾️ Retains each original paste refusal until its caller observes and retires it.
use super::{
    decoder_scope::NativePasteDecoderReceipt,
    ingress_owner::{NativeIngressClose, NativePasteIngress, NativePayloadClose, replace_slot, retire_outcome},
};
use semio_framework_job::{OriginalNativeReceivingOutcome, OriginalTurnFailure, StepContext};
use semio_framework_value::{ValueError, retained_clone::RetainedCloneClose};
use semio_framework_value_native_owned::native_decoding::NativeReceivingEffectOutcome;
use semio_plugin::{ArtifactApp, ArtifactReservedToolJobRequest};
use semio_s_artifact_stdio_xlsx_base_native_packet::action_packet::ActionPacketFailure;
use std::{mem::size_of, pin::Pin};

#[derive(Clone, Copy)]
enum FaultKind { Native, Packet, Decoder, Settlement, Payload }

/// 🛎️ Lends the exact failure and its independent context and Source refusals.
pub enum NativePasteFault<'a> {
    Native(&'a NativeReceivingEffectOutcome<ValueError>),
    Packet(&'a ActionPacketFailure),
    Decoder(&'a NativePasteDecoderReceipt),
    Settlement(&'a OriginalNativeReceivingOutcome),
    Payload(&'a NativePasteDecoderReceipt),
}

/// 🧳️ Holds the failure returned from one original close lane until its paid retirement.
#[derive(Default)]
pub struct NativePasteCloseFaults {
    native: Option<NativeReceivingEffectOutcome<ValueError>>,
    packet: Option<ActionPacketFailure>,
    decoder: Option<NativePasteDecoderReceipt>,
    settlement: Option<OriginalNativeReceivingOutcome>,
    payload: Option<NativePasteDecoderReceipt>,
    closing: Option<FaultKind>,
    cursor: RetainedCloneClose,
}

impl NativePasteCloseFaults {
    /// 👁️ Lends the first resident failure while the owner still holds its complete payload.
    pub fn fault(&self) -> Option<NativePasteFault<'_>> {
        if self.closing.is_some() { return None; }
        self.native.as_ref().map(NativePasteFault::Native)
            .or_else(|| self.packet.as_ref().map(NativePasteFault::Packet))
            .or_else(|| self.decoder.as_ref().map(NativePasteFault::Decoder))
            .or_else(|| self.settlement.as_ref().map(NativePasteFault::Settlement))
            .or_else(|| self.payload.as_ref().map(NativePasteFault::Payload))
    }

    /// ♻️ Returns the observed failure through its typed funded retirement, one step per turn.
    pub fn retire_observed(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !cx.original_retirement_active() { return Err(invalid().into()); }
        let Some(kind) = self.closing else {
            let Some(fault) = self.fault() else { return Ok(self.terminal_is_empty()); };
            let kind = match fault {
                NativePasteFault::Native(_) => FaultKind::Native,
                NativePasteFault::Packet(_) => FaultKind::Packet,
                NativePasteFault::Decoder(_) => FaultKind::Decoder,
                NativePasteFault::Settlement(_) => FaultKind::Settlement,
                NativePasteFault::Payload(_) => FaultKind::Payload,
            };
            replace_slot(cx, size_of::<Option<FaultKind>>(), || self.closing = Some(kind))?;
            return Ok(false);
        };
        let empty = match kind {
            FaultKind::Native => self.native.is_none(),
            FaultKind::Packet => self.packet.is_none(),
            FaultKind::Decoder => self.decoder.is_none(),
            FaultKind::Settlement => self.settlement.is_none(),
            FaultKind::Payload => self.payload.is_none(),
        };
        if empty && self.cursor.is_empty() {
            replace_slot(cx, size_of::<Option<FaultKind>>(), || self.closing = None)?;
            return Ok(self.terminal_is_empty());
        }
        match kind {
            FaultKind::Native => retire_outcome(&mut self.native, &mut self.cursor, cx)?,
            FaultKind::Packet => retire_outcome(&mut self.packet, &mut self.cursor, cx)?,
            FaultKind::Decoder => retire_outcome(&mut self.decoder, &mut self.cursor, cx)?,
            FaultKind::Settlement => retire_outcome(&mut self.settlement, &mut self.cursor, cx)?,
            FaultKind::Payload => retire_outcome(&mut self.payload, &mut self.cursor, cx)?,
        };
        Ok(false)
    }

    /// 🪹️ Reports that no refusal or retirement cursor still needs the originating close turn.
    pub fn terminal_is_empty(&self) -> bool {
        self.closing.is_none() && self.cursor.is_empty() && self.native.is_none() && self.packet.is_none()
            && self.decoder.is_none() && self.settlement.is_none() && self.payload.is_none()
    }
}

/// 🚦 Keeps cancellation pending while any paste fault or payload still holds custody.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NativePasteCloseStep { Pending, Fault, PacketPending, Complete }

impl<A: ArtifactApp> NativePasteIngress<A> {
    /// 🛑 Drives receiving and payload close in order and hands back each actual failure before continuing.
    pub fn close(
        mut self: Pin<&mut Self>, request: &mut ArtifactReservedToolJobRequest<A>, depth: usize,
        faults: &mut NativePasteCloseFaults, cx: &mut StepContext<'_>,
    ) -> Result<NativePasteCloseStep, OriginalTurnFailure> {
        if !cx.original_retirement_active() { return Err(invalid().into()); }
        if faults.closing.is_some() { return Ok(NativePasteCloseStep::Pending); }
        if faults.fault().is_some() { return Ok(NativePasteCloseStep::Fault); }

        match self.as_mut().close_receiving(request, depth, &mut faults.native, &mut faults.packet, cx)? {
            NativeIngressClose::Pending => {
                return Ok(if faults.fault().is_some() { NativePasteCloseStep::Fault } else { NativePasteCloseStep::Pending });
            }
            NativeIngressClose::FaultsResident => {
                if faults.fault().is_none() {
                    if self.as_ref().settlement_receipt().is_some() {
                        self.as_mut().take_settlement_failure(&mut faults.settlement, cx)?;
                    } else if self.as_ref().decoder_receipt().is_some() {
                        self.as_mut().take_decoder_failure(&mut faults.decoder, cx)?;
                    } else { return Err(invalid().into()); }
                }
                return Ok(if faults.fault().is_some() { NativePasteCloseStep::Fault } else { NativePasteCloseStep::Pending });
            }
            NativeIngressClose::ReceivingDrained => {}
        }

        Ok(match self.as_mut().close_payload(request, cx)? {
            NativePayloadClose::Pending => NativePasteCloseStep::Pending,
            NativePayloadClose::PacketResident => NativePasteCloseStep::PacketPending,
            NativePayloadClose::Complete => NativePasteCloseStep::Complete,
            NativePayloadClose::FaultResident => {
                if self.take_payload_failure(&mut faults.payload, cx)? { NativePasteCloseStep::Fault }
                else { NativePasteCloseStep::Pending }
            }
        })
    }
}

fn invalid() -> ValueError { ValueError::invariant("native paste fault changed its original close custody") }
