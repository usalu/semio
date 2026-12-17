from pathlib import Path
import hashlib
import json

t=Path(__file__).resolve().parent
g=t/"🗑️generated"
o=g/"paste-ingress-recovery"
p=g/"paste-ingress-owner"/"ingress-owner.rs"
old=p.read_text()
a=old.index("            let phase = bootstrap.as_ref().phase(&context)?;")
z=old.index("            return Ok(NativeIngressStep::Pending);",a)
existing=old[a:z]
s=old[:a]+"""            step_bootstrap(bootstrap.as_mut(), &mut context, bootstrap_admission, bootstrap_result, bootstrap_failure, receipt, cx)?;
"""+old[z:]
a=s.index("/// 📦 Keeps the original argument")
s=s[:a]+"""/// 🪫 Reports the receiving-side close frontier before the parent retires the packet payload.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NativeIngressClose { Pending, FaultsResident, ReceivingDrained }

"""+s[a:]
a=s.index("    /// 📏 Quotes paid retirement")
s=s[:a]+(t/"native-ingress-close-owner.inc").read_text()+s[a:]
a=s.index("fn context<'a")
helper="""fn step_bootstrap<A: ArtifactApp>(
    mut bootstrap: Pin<&mut BootstrapOwner<A>>, context: &mut BirthContext<'_, A>, bootstrap_admission: &mut OriginalConstructionAdmission,
    bootstrap_result: &mut Option<BirthResult>, bootstrap_failure: &mut Option<NativeReceivingEffectOutcome<ValueError>>,
    receipt: &mut Option<NativePasteDecoderReceipt>, cx: &mut StepContext<'_>,
) -> Result<(), OriginalTurnFailure> {
    let closing = cx.original_retirement_active();
"""+existing.replace("            ","",0).replace("&context", "context").replace("&mut context,", "context,")
helper=helper.replace("            let phase", "    let phase").replace("            match phase", "    match phase")
for line in helper.splitlines():
    pass
helper="\n".join(l[8:] if l.startswith("        ") else l for l in helper.splitlines())+"\n"
helper=helper.replace("""        BootstrapPhase::Admit => { bootstrap.as_mut().admit(context, cx, bootstrap_admission)?; }""",
"""        BootstrapPhase::Admit => {
            if !closing { bootstrap.as_mut().admit(context, cx, bootstrap_admission)?; }
            else if !bootstrap_admission.terminal_is_empty() { bootstrap_admission.retire_step(cx)?; }
            else if context.plan.is_some() {
                replace_slot(cx, size_of_val(&*context.plan), || *context.plan = None)?;
            }
        }""")
needle="        BootstrapPhase::Receive => {"
assert helper.count(needle)==1
helper=helper.replace(needle,"""        BootstrapPhase::Receive if closing => {
            if bootstrap.as_ref().receive_is_pending() {
                bootstrap.as_mut().recover(context, cx)?;
            } else {
                paid(cx, BootstrapOwner::<A>::transfer_demand()?, 1, |effect| {
                    let outcome = bootstrap.as_mut().cancel_unstarted(context, effect);
                    RetainedWorkOutcome {
                        result: outcome.result.map(|progress| progress.map_or_else(
                            || RetainedCloneStep::Progress(Default::default()), RetainedCloneStep::Complete,
                        )),
                        work: outcome.work,
                    }
                })?;
            }
        }
"""+needle)
assert "else if !bootstrap_admission.terminal_is_empty()" in helper
helper+="    Ok(())\n}\n\n"
s=s[:a]+helper+s[a:]
f=o/"ingress-owner.rs"
with f.open("x") as handle:handle.write(s)
digest=lambda x: hashlib.sha256(x.read_bytes()).hexdigest()
m=o/"manifest.json"
j=json.loads(m.read_text())
j.append({"candidate":f.name,"destination":f.name,"prior":digest(p),"sha256":digest(f)})
m.write_text(json.dumps(j,ensure_ascii=False,indent=2))
print(f)
