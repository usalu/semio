from pathlib import Path
import hashlib
import json

t=Path(__file__).resolve().parent
g=t/"🗑️generated"
o=g/"paste-ingress-owner"
o.mkdir(exist_ok=True)
entries=[]
def patch(s,a,z):
    assert s.count(a)==1,a
    return s.replace(a,z)
def write(n,s,p,dest=None):
    f=o/n
    with f.open("x") as handle:handle.write(s)
    digest=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
    entries.append({"candidate":n,"destination":dest or n,"prior":digest(p),"sha256":digest(f)})
p=g/"paste-decoder-scope"/"bootstrap-owner.rs"
s=p.read_text()
a=s.index("    /// 📬 Polls the existing")
s=s[:a]+"""    /// 📐 Reads the recorded bootstrap body parameter without selecting a new native child.
    pub fn receiving_body(self: Pin<&Self>) -> Result<usize, ValueError> {
        let this = self.get_ref();
        if let Some((body, _)) = this.child.request { return Ok(body); }
        let authority = this.authority.as_ref().ok_or_else(invalid)?;
        Ok(authority.producer().quote()?.0.copy_bytes)
    }

"""+s[a:]
write("bootstrap-owner.rs",s+"\n"+(t/"native-ingress-bootstrap-phase.inc").read_text(),p)
p=g/"paste-ingress-round"/"round.rs"
s=p.read_text()
a=s.index("    /// 🔖 Borrows")
s=s[:a]+"""    /// 🧷 Reports whether an original attempt still owns a selected producer.
    pub fn authority_is_resident(&self) -> bool { self.authority.is_some() }

"""+s[a:]
write("round.rs",s,p)
p=t/"native-paste-ingress-owner.inc"
s=p.read_text()
s=patch(s,"let quote = bootstrap.as_ref().receiving_offer(&context, 0, 1)?;\n                    receive_bootstrap(bootstrap.as_mut(), &mut context, quote.0.maximum_copy_bytes, 1, receipt, cx)?;",
    "let body = bootstrap.as_ref().receiving_body()?;\n                    receive_bootstrap(bootstrap.as_mut(), &mut context, body, 1, receipt, cx)?;")
s=patch(s,"        if matches!(bootstrap_result, Some(BirthResult::Failure)) || bootstrap_failure.is_some() {\n            return Ok(NativeIngressStep::BootstrapFailure);\n        }\n","")
s=patch(s,"        if plan.is_some() || !bootstrap.as_ref().terminal_is_empty() {",
    """        if bootstrap.as_ref().terminal_is_empty() &&
            (matches!(bootstrap_result, Some(BirthResult::Failure)) || bootstrap_failure.is_some())
        {
            return Ok(NativeIngressStep::BootstrapFailure);
        }
        if plan.is_some() || !bootstrap.as_ref().terminal_is_empty() {""")
s=patch(s,"    /// 🧾 Borrows all independent decoder faults",(t/"native-paste-ingress-receipt-close.inc").read_text()+"    /// 🧾 Borrows all independent decoder faults")
write("ingress-owner.rs",s,p)
p=g/"paste-decoder-scope"/"module.rs"
write("module.rs",p.read_text()+'\n#[path="ingress-owner.rs"]\npub mod ingress_owner;\n',p,"🦀️.rs")
with (o/"manifest.json").open("x") as f:json.dump(entries,f,ensure_ascii=False,indent=2)
print(o)
