from pathlib import Path
import hashlib
import json

root = Path(__file__).parent / "🗑️generated"
source = root / "native-settlement" / "ingress-owner.rs"
output = root / "ingress-payload-close"
base = source.read_bytes()
text = base.decode()

def replace(before, after):
    global text
    assert text.count(before) == 1, (before, text.count(before))
    text = text.replace(before, after)

replace("    advance_producer::AdvanceContext, birth::BirthContext, bootstrap_owner::{BootstrapOwner, BootstrapPhase},",
        "    advance_producer::AdvanceContext, argument_retirement::ArgumentRetirement, birth::BirthContext,\n    bootstrap_owner::{BootstrapOwner, BootstrapPhase},")
replace("pub enum NativeIngressClose { Pending, FaultsResident, ReceivingDrained }",
        """pub enum NativeIngressClose { Pending, FaultsResident, ReceivingDrained }

/// ♻️ Reports the payload frontier until its controlled teardown is complete.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NativePayloadClose { Pending, FaultResident, PacketResident, Complete }""")
replace("    settlement_close: RetainedCloneClose,",
        """    settlement_close: RetainedCloneClose,
    argument_retirement: ArgumentRetirement,
    payload_receipt: Option<NativePasteDecoderReceipt>,
    payload_receipt_close: RetainedCloneClose,""")
replace("            settlement_receipt: None, settlement_close: Default::default(),",
        """            settlement_receipt: None, settlement_close: Default::default(),
            argument_retirement: Default::default(), payload_receipt: None, payload_receipt_close: Default::default(),""")
replace("settlement_receipt,settlement_close}=this;", "settlement_receipt,settlement_close,..}=this;")
replace("""        let mut bootstrap = unsafe { Pin::new_unchecked(bootstrap) };
        let mut context = context(request, source, packet, status, failure, depth, cx)?;
        if !bootstrap.as_ref().terminal_is_empty() || plan.is_some() {""",
        """        if receipt.as_ref().is_some_and(decoder_fault) {
            return Ok(NativeIngressClose::FaultsResident);
        }
        if receipt.is_some() || !receipt_close.is_empty() {
            retire_outcome(receipt, receipt_close, cx)?;
            return Ok(NativeIngressClose::Pending);
        }
        let mut bootstrap = unsafe { Pin::new_unchecked(bootstrap) };
        if cx.native_receiving_identity().is_none() {
            if source.is_some() || packet.is_some() || status.is_some() || failure.is_some()
                || plan.is_some() || !bootstrap.as_ref().terminal_is_empty() || !bootstrap_admission.terminal_is_empty()
                || bootstrap_result.is_some() || bootstrap_failure.is_some() || !round.terminal_is_empty()
            {
                return Err(invalid().into());
            }
            return Ok(if native_fault.is_some() || packet_fault.is_some() { NativeIngressClose::FaultsResident }
                else { NativeIngressClose::ReceivingDrained });
        }
        let mut context = context(request, source, packet, status, failure, depth, cx)?;
        if !bootstrap.as_ref().terminal_is_empty() || plan.is_some() {""")
replace("""        if receipt.is_some() || !receipt_close.is_empty() {
            retire_outcome(receipt, receipt_close, cx)?;
            return Ok(NativeIngressClose::Pending);
        }
        if !round.terminal_is_empty()""",
        """        if !round.terminal_is_empty()""")

insert = """    /// 🧹️ Retires a standalone argument source after its receiving owners have drained.
    pub fn close_payload(
        self: Pin<&mut Self>, request: &ArtifactReservedToolJobRequest<A>, cx: &mut StepContext<'_>,
    ) -> Result<NativePayloadClose, OriginalTurnFailure> {
        original(request, cx)?;
        if !cx.original_retirement_active() { return Err(invalid().into()); }
        let this = unsafe { self.get_unchecked_mut() };
        if this.plan.is_some() || !unsafe { Pin::new_unchecked(&this.bootstrap) }.terminal_is_empty()
            || !this.bootstrap_admission.terminal_is_empty() || this.bootstrap_result.is_some()
            || this.bootstrap_failure.is_some() || !this.round.terminal_is_empty()
            || this.receipt.is_some() || !this.receipt_close.is_empty()
            || this.settlement_receipt.is_some() || !this.settlement_close.is_empty()
            || this.status.is_some() || this.failure.is_some()
        {
            return Err(invalid().into());
        }
        if this.payload_receipt.as_ref().is_some_and(decoder_fault) {
            return Ok(NativePayloadClose::FaultResident);
        }
        if this.payload_receipt.is_some() || !this.payload_receipt_close.is_empty() {
            retire_outcome(&mut this.payload_receipt, &mut this.payload_receipt_close, cx)?;
            return Ok(NativePayloadClose::Pending);
        }
        if this.packet.is_some() {
            if this.source.is_some() || !this.argument_retirement.terminal_is_empty() { return Err(invalid().into()); }
            return Ok(NativePayloadClose::PacketResident);
        }
        if this.argument_retirement.can_retire() {
            replace_slot(cx, ArgumentRetirement::custody_bytes(), || this.argument_retirement.retire())?;
            return Ok(NativePayloadClose::Pending);
        }
        let Some(source) = this.source.as_mut() else {
            if !this.argument_retirement.terminal_is_empty() { return Err(invalid().into()); }
            return Ok(NativePayloadClose::Complete);
        };
        if !this.argument_retirement.terminal_is_empty() {
            this.argument_retirement.receive(source, &mut this.payload_receipt, cx)?;
        } else if source.terminal_is_empty() {
            replace_slot(cx, size_of_val(&this.source), || this.source = None)?;
        } else {
            let turn = cx.original_source_turn_identity().ok_or_else(invalid)?;
            let (grant, _) = cx.native_receiving_preview();
            let admit = ArgumentRetirement::select(source, grant.maximum_copy_bytes, turn)?;
            replace_slot(cx, ArgumentRetirement::custody_bytes(), || admit(&mut this.argument_retirement))?;
        }
        Ok(NativePayloadClose::Pending)
    }

    /// 📤 Hands the original decoder failure to the parent before dependent cancellation continues.
    pub fn take_decoder_failure(
        self: Pin<&mut Self>, output: &mut Option<NativePasteDecoderReceipt>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        let this = unsafe { self.get_unchecked_mut() };
        take_decoder_failure(&mut this.receipt, &this.receipt_close, output, cx)
    }

    /// 📬️ Returns a failure from the separate payload retirement under its original custody.
    pub fn take_payload_failure(
        self: Pin<&mut Self>, output: &mut Option<NativePasteDecoderReceipt>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        let this = unsafe { self.get_unchecked_mut() };
        take_decoder_failure(&mut this.payload_receipt, &this.payload_receipt_close, output, cx)
    }

"""
replace("    /// 📏 Quotes the receipt retirement before echoing it to the caller.", insert + "    /// 📏 Quotes the receipt retirement before echoing it to the caller.") if "    /// 📏 Quotes the receipt retirement before echoing it to the caller." in text else replace("    pub fn decoder_close_demand(", insert + "    pub fn decoder_close_demand(")
replace("fn retire_outcome<T: RetireOwned>(", """fn decoder_fault(receipt: &NativePasteDecoderReceipt) -> bool {
    receipt.source_refusal.is_some() || !matches!(&receipt.call, Ok(Ok(())))
}

fn take_decoder_failure(
    slot: &mut Option<NativePasteDecoderReceipt>, close: &RetainedCloneClose,
    output: &mut Option<NativePasteDecoderReceipt>, cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure> {
    if !cx.original_retirement_active() || output.is_some() || !close.is_empty() {
        return Err(invalid().into());
    }
    if !slot.as_ref().is_some_and(decoder_fault) { return Ok(false); }
    replace_slot(cx, 2 * size_of_val(slot), || *output = slot.take())
}

fn retire_outcome<T: RetireOwned>(""")

candidate = text.encode()
(output / "ingress-owner.rs").write_bytes(candidate)
module = root / "paste-ingress-recovery" / "module.rs"
(output / "module.rs").write_text(module.read_text() + '\n#[path="argument-retirement.rs"]\npub mod argument_retirement;\n')
manifest = {"preimage": hashlib.sha256(base).hexdigest(),
            "hashes": {f.name: hashlib.sha256(f.read_bytes()).hexdigest() for f in output.glob("*.rs")}}
(output / "payload.json").write_text(json.dumps(manifest, indent=2) + "\n")
print(manifest)
