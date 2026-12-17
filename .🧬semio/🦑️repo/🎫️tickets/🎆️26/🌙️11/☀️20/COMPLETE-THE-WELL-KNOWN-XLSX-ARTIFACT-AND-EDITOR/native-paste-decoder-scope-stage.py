from pathlib import Path
import hashlib
import json

t=Path(__file__).resolve().parent
g=t/"🗑️generated"
o=g/"paste-decoder-scope"
o.mkdir(exist_ok=True)
entries=[]
def write(n,s,p,dest=None):
    f=o/n
    with f.open("x") as handle:handle.write(s)
    digest=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
    entries.append({"candidate":n,"destination":dest or n,"prior":digest(p),"sha256":digest(f)})
p=g/"native-bootstrap-owner"/"owner.rs"
s=p.read_text()
a=s.index("    /// 📬 Polls the existing")
s=s[:a]+"""    /// 🔎 Quotes the same bootstrap offer before first receiving or during a pending native child.
    pub fn receiving_offer(
        self: Pin<&Self>, context: &BirthContext<'_, A>, body: usize, maximum: u64,
    ) -> Result<(RetainedCloneGrant, usize, u64), ValueError> {
        let this = self.get_ref();
        let authority = this.authority.as_ref().ok_or_else(invalid)?;
        authority.producer().check(context)?;
        if this.producer.is_some() || this.result.is_some() || this.failure.is_some()
            || this.settlement.has_started() || this.child.effect.transfer_ready()
        {
            return Err(invalid());
        }
        let (demand, work, items) = authority.producer().quote()?;
        if maximum < work { return Err(invalid()); }
        let grant = if this.child.pending() {
            let grant = this.child.grant.ok_or_else(invalid)?;
            if this.child.demand != Some(demand) || this.child.work != Some(work)
                || this.child.ceiling != Some(maximum) || this.child.request != Some((body, maximum))
                || grant.maximum_items < items || !retained_clone_grant_admits(grant, demand)
            {
                return Err(invalid());
            }
            grant
        } else {
            if authority.has_pending_action() || !this.child.terminal_is_empty()
                || !this.child.effect.has_no_retained_custody()
            {
                return Err(invalid());
            }
            RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: demand.copy_bytes,
                maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes,
                maximum_depth: demand.depth }
        };
        Ok((grant, body, maximum))
    }

"""+s[a:]
write("bootstrap-owner.rs",s,p)
p=t/"native-paste-decoder-scope.inc"
write("decoder-scope.rs",p.read_text(),p)
p=g/"paste-ingress-round"/"module.rs"
s=p.read_text()
s+='\n#[path="bootstrap-owner.rs"]\npub mod bootstrap_owner;\n#[path="decoder-scope.rs"]\npub mod decoder_scope;\n'
write("module.rs",s,p,"🦀️.rs")
with (o/"manifest.json").open("x") as f:json.dump(entries,f,ensure_ascii=False,indent=2)
print(o)
