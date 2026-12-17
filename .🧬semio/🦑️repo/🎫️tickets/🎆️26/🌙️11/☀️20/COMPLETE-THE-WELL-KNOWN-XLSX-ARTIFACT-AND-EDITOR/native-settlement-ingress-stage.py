from pathlib import Path
import hashlib
import json

root = Path(__file__).parent / "🗑️generated"
source = root / "paste-ingress-recovery"
destination = root / "native-settlement"
entries = []

def change(name, edit):
    data = (source / (name + ".rs")).read_bytes()
    candidate = edit(data.decode()).encode()
    assert candidate != data
    (destination / (name + ".rs")).write_bytes(candidate)
    entries.append({"file": name + ".rs", "preimage": hashlib.sha256(data).hexdigest(),
                    "candidate": hashlib.sha256(candidate).hexdigest()})

def replace(text, old, new, count=1):
    assert text.count(old) == count, (old, text.count(old), count)
    return text.replace(old, new)

def orphan(text):
    text = text.replace("receive_original_retained_work, ", "").replace(", receive_original_retained_work", "")
    text = replace(text, "cx: &mut StepContext<'_>,", "receipt: &mut Option<semio_framework_job::OriginalNativeReceivingOutcome>, cx: &mut StepContext<'_>,")
    first = text.index("        if cx.retirement_should_yield()")
    last = text.index("\n    }", first)
    return text[:first] + """        cx.with_native_settlement(receipt, demand, 1, |effect| {
            let start = effect.performed_boundary();
            let result = self.apply(phase, child, context, output, demand, effect);
            RetainedWorkOutcome { result, work: effect.performed_since(start).expect("native failure return Work") }
        })""" + text[last:]

def round_owner(text):
    text = replace(text, "cx: &mut StepContext<'_>,\n    ) -> Result<bool, OriginalTurnFailure> {\n        let authority = self.authority.as_ref().ok_or_else(invalid)?;\n        self.native_failure.advance(context, &mut self.child, authority, output, cx)",
        """receipt: &mut Option<semio_framework_job::OriginalNativeReceivingOutcome>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        let authority = self.authority.as_ref().ok_or_else(invalid)?;
        self.native_failure.advance(context, &mut self.child, authority, output, receipt, cx)""")
    text = replace(text, "pub fn settle(&mut self, context: &mut AdvanceContext<'_, A>, cx: &mut StepContext<'_>)",
        "pub fn settle(&mut self, context: &mut AdvanceContext<'_, A>, receipt: &mut Option<semio_framework_job::OriginalNativeReceivingOutcome>, cx: &mut StepContext<'_>)")
    first = text.index("        let waits =", text.index("pub fn settle("))
    last = text.index("\n    }", first)
    return text[:first] + """        let authority = self.authority.as_ref().ok_or_else(invalid)?;
        cx.with_native_settlement(receipt, demand, work, |effect| match plan {
            Settlement::Success(plan) => self.success.advance(plan, context, &mut self.child, authority, &mut self.accepted, effect),
            Settlement::Failure(plan) => self.failure.advance(plan, context, &mut self.child, authority, &mut self.refused, effect),
        })""" + text[last:]

def ingress(text):
    text = replace(text, "OriginalTurnFailure, StepContext,", "OriginalNativeReceivingOutcome, OriginalTurnFailure, StepContext,")
    text = replace(text, "    receipt_close: RetainedCloneClose,",
        "    receipt_close: RetainedCloneClose,\n    settlement_receipt: Option<OriginalNativeReceivingOutcome>,\n    settlement_close: RetainedCloneClose,")
    text = replace(text, "receipt_close: Default::default(),", "receipt_close: Default::default(),\n            settlement_receipt: None, settlement_close: Default::default(),")
    pos = text.index("        let Self {source,", text.index("    pub fn advance("))
    text = text[:pos] + """        if this.settlement_receipt.as_ref().is_some_and(|receipt| receipt.source_refusal.is_some() || receipt.call.is_err()) {
            return Ok(NativeIngressStep::DecoderFailure);
        }
        if this.settlement_receipt.is_some() || !this.settlement_close.is_empty() {
            cx.with_original_retirement(|cx| retire_outcome(&mut this.settlement_receipt, &mut this.settlement_close, cx))?;
            return Ok(NativeIngressStep::Pending);
        }
""" + text[pos:]
    text = replace(text,
        "        if this.round.authority_is_resident() || this.receipt.is_some() || !this.receipt_close.is_empty() {",
        "        if this.round.authority_is_resident() || this.receipt.is_some() || !this.receipt_close.is_empty()\n            || this.settlement_receipt.is_some() || !this.settlement_close.is_empty() {")
    text = replace(text, "round,receipt,..}=this;", "round,receipt,settlement_receipt,..}=this;")
    text = replace(text, "round,receipt,receipt_close}=this;", "round,receipt,receipt_close,settlement_receipt,settlement_close}=this;")
    pos = text.index("        let mut bootstrap =", text.index("    pub fn close_receiving("))
    text = text[:pos] + """        if settlement_receipt.as_ref().is_some_and(|receipt| receipt.source_refusal.is_some() || receipt.call.is_err()) {
            return Ok(NativeIngressClose::FaultsResident);
        }
        if settlement_receipt.is_some() || !settlement_close.is_empty() {
            retire_outcome(settlement_receipt, settlement_close, cx)?;
            return Ok(NativeIngressClose::Pending);
        }
""" + text[pos:]
    text = replace(text, "bootstrap_failure, receipt, cx)?;", "bootstrap_failure, receipt, settlement_receipt, cx)?;", 2)
    text = replace(text, "round.settle(&mut context, cx)?;", "round.settle(&mut context, settlement_receipt, cx)?;", 2)
    text = replace(text, "round.return_native_failure(&context, native_fault, cx)?;", "round.return_native_failure(&context, native_fault, settlement_receipt, cx)?;")
    text = replace(text, "    receipt: &mut Option<NativePasteDecoderReceipt>, cx: &mut StepContext<'_>,",
        "    receipt: &mut Option<NativePasteDecoderReceipt>, settlement_receipt: &mut Option<OriginalNativeReceivingOutcome>,\n    cx: &mut StepContext<'_>,")
    text = replace(text, "paid(cx, demand, work, |effect| bootstrap.as_mut().settle", "cx.with_native_settlement(settlement_receipt, demand, work, |effect| bootstrap.as_mut().settle")
    text = replace(text, "paid(cx, BootstrapOwner::<A>::finish_demand(), 1,", "cx.with_native_settlement(settlement_receipt, BootstrapOwner::<A>::finish_demand(), 1,")
    pos = text.index("    ///", text.index("    pub fn decoder_receipt("))
    text = text[:pos] + """    /// 🧾 Borrows the separate paid-settlement outcome, including any Source refusal.
    pub fn settlement_receipt(self: Pin<&Self>) -> Option<&OriginalNativeReceivingOutcome> {
        self.get_ref().settlement_receipt.as_ref()
    }


    /// 📤 Hands the complete settlement fault to the parent before allowing the receiving frontier to close.
    pub fn take_settlement_failure(
        self: Pin<&mut Self>, output: &mut Option<OriginalNativeReceivingOutcome>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !cx.original_retirement_active() || output.is_some() { return Err(invalid().into()); }
        let this = unsafe { self.get_unchecked_mut() };
        if !this.settlement_close.is_empty() { return Err(invalid().into()); }
        if !this.settlement_receipt.as_ref().is_some_and(|receipt| receipt.source_refusal.is_some() || receipt.call.is_err()) {
            return Ok(false);
        }
        let bytes = 2 * size_of_val(&this.settlement_receipt);
        replace_slot(cx, bytes, || *output = this.settlement_receipt.take())
    }

""" + text[pos:]
    return text

change("orphan-failure", orphan)
change("round", round_owner)
change("ingress-owner", ingress)
(destination / "ingress.json").write_text(json.dumps(entries, indent=2) + "\n")
print(entries)
