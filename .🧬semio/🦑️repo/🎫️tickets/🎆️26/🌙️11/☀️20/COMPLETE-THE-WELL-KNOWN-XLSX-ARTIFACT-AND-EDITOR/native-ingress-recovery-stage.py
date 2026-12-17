from pathlib import Path
import hashlib
import json
t=Path(__file__).resolve().parent
g=t/"🗑️generated"
o=g/"paste-ingress-recovery"
o.mkdir(exist_ok=True)
base=g/"paste-ingress-owner"
def patch(s,a,z):
    assert s.count(a)==1,a
    return s.replace(a,z)
entries=[]
def write(n,s,p,dest=None):
    f=o/n
    with f.open("x") as handle:handle.write(s)
    digest=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
    entries.append({"candidate":n,"destination":dest or n,"prior":digest(p),"sha256":digest(f)})
p=t/"native-ingress-orphan-failure.inc"
write("orphan-failure.rs",p.read_text(),p)
p=base/"bootstrap-owner.rs"
s=p.read_text()
a=s.index("    /// 📏 Quotes the existing native settlement")
s=s[:a]+"""    /// 🛑 Reports the already issued native child whose action may need original recovery.
    pub fn receive_is_pending(self: Pin<&Self>) -> bool { self.get_ref().child.pending() }

    /// 🛟 Recovers the already issued bootstrap action through the same original native decoder.
    pub fn recover(
        self: Pin<&mut Self>, context: &mut BirthContext<'_, A>, cx: &mut StepContext<'_>,
    ) -> Result<RetainedCloneProgress, OriginalTurnFailure> {
        use semio_framework_value_native_owned::native_decoding::NativeReceivingEffectState;
        let this = unsafe { self.get_unchecked_mut() };
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let authority = this.authority.as_mut().ok_or_else(invalid)?;
        authority.producer().check(context)?;
        let (demand, work, items) = authority.producer().quote()?;
        if !cx.original_retirement_active() || !context.ingress.request.source_binding.matches(cx)
            || cx.original_source_turn_identity() != Some(context.ingress.turn)
            || cx.native_receiving_identity() != Some(context.ingress.decoder) || !this.child.pending()
            || this.child.demand != Some(demand) || this.child.work != Some(work)
            || !this.child.grant.is_some_and(|grant| grant.maximum_items >= items && retained_clone_grant_admits(grant, demand))
            || !matches!((this.child.request, this.child.ceiling), (Some((_, maximum)), Some(ceiling)) if maximum == ceiling)
        {
            return Err(invalid().into());
        }
        cx.recover_native_receiving(demand, |native| {
            let state = this.child.recover_original_retained(native, authority, |_, effect, authority, action| {
                if effect.work_source_turn() != Some(context.ingress.turn) { return Err(invalid()); }
                authority.drive(context, effect, action)
            });
            match state {
                Ok(NativeReceivingEffectState::Pending { work }) | Ok(NativeReceivingEffectState::Ready { work }) =>
                    RetainedWorkOutcome { result: Ok(RetainedCloneProgress::default()), work },
                Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 },
            }
        })
    }

    /// ⏹ Returns an admitted bootstrap producer whose native action never started.
    pub fn cancel_unstarted(
        self: Pin<&mut Self>, context: &BirthContext<'_, A>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
        let this = unsafe { self.get_unchecked_mut() };
        if this.result.is_some() || this.failure.is_some() || this.settlement.has_started()
            || !this.child.terminal_is_empty() || !this.child.effect.has_no_retained_custody()
        {
            return RetainedWorkOutcome { result: Err(invalid()), work: 0 };
        }
        settle::transfer_bootstrap(context, &this.child, &this.settlement, &mut this.authority, &mut this.producer, effect)
    }

"""+s[a:]
write("bootstrap-owner.rs",s,p)

p=base/"round.rs"
s=p.read_text()
s=patch(s,"    failure::{AdvanceFailure, AdvanceFailureHandoff, AdvanceFailurePlan},",
    "    failure::{AdvanceFailure, AdvanceFailureHandoff, AdvanceFailurePlan}, orphan_failure::NativeFailureReturn,")
s=patch(s,"NativeDecodeControl, NativeReceivingFailure","NativeDecodeControl, NativeReceivingEffectOutcome, NativeReceivingFailure")
s=patch(s,"    refused: Option<AdvanceFailureHandoff>,","    refused: Option<AdvanceFailureHandoff>,\n    native_failure: NativeFailureReturn,")
s=patch(s,"            accepted: None, refused: None,","            accepted: None, refused: None, native_failure: Default::default(),")
a=s.index("    /// 📏 Reports exactly")
s=s[:a]+"""    /// 🪫 Reports a frozen native child that has yet to return its original frame.
    pub fn receive_is_pending(&self) -> bool { self.child.pending() }

    /// 📏 Quotes the original effect failure kept outside typed packet settlement.
    pub fn native_failure_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        self.native_failure.demand(&self.child)
    }

    /// 🧾 Returns the whole native effect failure and clears its frozen frame metadata.
    pub fn return_native_failure(
        &mut self, context: &AdvanceContext<'_, A>, output: &mut Option<NativeReceivingEffectOutcome<ValueError>>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        let authority = self.authority.as_ref().ok_or_else(invalid)?;
        self.native_failure.advance(context, &mut self.child, authority, output, cx)
    }

"""+s[a:]
s=s.replace("self.accepted.is_some() || self.refused.is_some() || self.settlement(context)?.is_some()",
    "self.accepted.is_some() || self.refused.is_some() || self.settlement(context)?.is_some() || self.native_failure_demand()?.is_some()",1)
s=s.replace("|| !self.success.terminal_is_empty() || !self.failure.terminal_is_empty()","|| !self.success.terminal_is_empty() || !self.failure.terminal_is_empty() || !self.native_failure.terminal_is_empty()")
s=patch(s,"&& self.success.terminal_is_empty() && self.failure.terminal_is_empty() && self.accepted.is_none()", 
    "&& self.success.terminal_is_empty() && self.failure.terminal_is_empty() && self.native_failure.terminal_is_empty() && self.accepted.is_none()")
write("round.rs",s,p)
p=base/"module.rs"
write("module.rs",p.read_text()+'\n#[path="orphan-failure.rs"]\npub mod orphan_failure;\n',p,"🦀️.rs")
with (o/"manifest.json").open("x") as f:json.dump(entries,f,ensure_ascii=False,indent=2)
print(o)
