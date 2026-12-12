from pathlib import Path
import difflib,hashlib,json
T=Path(__file__).parent;G=T/"🗑️generated";base=Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity")
paths={"request":base/"📏️decision/🧭️run/policy.rs","selection":base/"🎫️gate/🚪️selection/🦀️.rs","rows":base/"🎫️gate/📋️rows/🦀️.rs","receipt":base/"🎫️gate/📜️receipt/🦀️.rs","request_test":base/"📏️decision/🧭️run/🧪️tests/🦀️.rs","ledger_test":base/"🎫️gate/🧪️tests/🦀️.rs"}
changes={path:path.read_text() for path in paths.values()}
def once(path,old,new):
 s=changes[path]
 if s.count(old)!=1:raise ValueError(f"{path}: expected one anchor: {old[:90]}")
 changes[path]=s.replace(old,new,1)
p=paths["request"];once(p,"    unit_peak_megabytes:Option<u64>,\n    ramp:Option<Ramp>,","    unit_peak_megabytes:Option<u64>,\n    exclusive_key:Option<String>,\n    ramp:Option<Ramp>,")
s=changes[p];a="unit_peak_megabytes:None";b="unit_peak_megabytes: None";assert s.count(a)==3 and s.count(b)==1;s=s.replace(a,a+", exclusive_key:None").replace(b,b+", exclusive_key: None");changes[p]=s
once(p,"impl Request {\n",'''impl Request {
    /// 🔑️ Binds the request to an exclusive resource in the existing capacity ledger.
    pub fn with_exclusive_key(mut self, key: &str) -> Result<Self, Error> {
        self.exclusive_key = Some(key.to_owned());
        self.verify()?;
        Ok(self)
    }

''')
once(p,'        if let Some(since) = self.queued_since { wire["queuedSinceMs"] = since.into(); }','        if let Some(since) = self.queued_since { wire["queuedSinceMs"] = since.into(); }\n        if let Some(key) = &self.exclusive_key { wire["exclusiveKey"] = key.as_str().into(); }')
p=paths["selection"];once(p,'for name in ["rampMilliseconds","rampSlot","curveMegabytes","unitPeakMegabytes","expectedMilliseconds","label"]','for name in ["exclusiveKey","rampMilliseconds","rampSlot","curveMegabytes","unitPeakMegabytes","expectedMilliseconds","label"]')
p=paths["rows"];once(p,'grant["operation"] == waiter["request"]["operation"]\n        && grant["admittedAtMs"]','grant["operation"] == waiter["request"]["operation"]\n        && grant.get("exclusiveKey") == waiter["request"].get("exclusiveKey")\n        && grant["admittedAtMs"]')
once(p,'if !same_grant(&before, &after) || before["revision"].as_u64()','if !same_grant(&before, &after) || before.get("exclusiveKey") != after.get("exclusiveKey") || before["revision"].as_u64()')
p=paths["receipt"];once(p,'["operation", "jobs", "cpu", "reservedMegabytes", "plan", "rebuildScope", "rebuildScopeMode", "processAttachmentMode"]','["operation", "jobs", "cpu", "reservedMegabytes", "plan", "rebuildScope", "rebuildScopeMode", "processAttachmentMode", "exclusiveKey"]')
p=paths["request_test"];changes[p]+='''

#[test]
fn exclusive_key_is_validated_and_retained_in_native_request() {
    let request=policy().request("volume-1234","cargo",None,1).unwrap();
    let wire=request.clone().with_exclusive_key("cargo-volume-0000000000000007").unwrap().wire().unwrap();
    let value:Value=serde_json::from_str(&wire).unwrap();
    assert_eq!(value["exclusiveKey"],"cargo-volume-0000000000000007");
    assert!(request.clone().with_exclusive_key("").is_err());
    assert!(request.with_exclusive_key(&"x".repeat(129)).is_err());
}
'''
p=paths["ledger_test"];changes[p]+='''

#[test]
fn exclusive_key_is_preserved_across_atomic_admission_and_revision() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("transitions.json")).unwrap();
    let scratch=Scratch::new("volume-key");let root=scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();let mut tx=LedgerTransaction::try_acquire(&root).unwrap().unwrap();
    let mut waiter=fixture["waiter"].clone();waiter["request"]["exclusiveKey"]="cargo-volume-0000000000000007".into();
    let waiting=serde_json::to_vec(&waiter).unwrap();tx.enqueue(&waiting).unwrap();
    let mut grant=fixture["grant"].clone();let wrong=serde_json::to_vec(&grant).unwrap();assert!(tx.admit(&waiting,&wrong).is_err());
    grant["exclusiveKey"]="cargo-volume-0000000000000007".into();let admitted=serde_json::to_vec(&grant).unwrap();tx.admit(&waiting,&admitted).unwrap();
    let mut changed=grant.clone();changed["revision"]=(grant["revision"].as_u64().unwrap()+1).into();changed["exclusiveKey"]="cargo-volume-0000000000000008".into();
    assert!(tx.revise_grant(&admitted,&serde_json::to_vec(&changed).unwrap()).is_err());
}
'''
patch=[];hashes={}
for path,after in changes.items():
 before=path.read_text();hashes[str(path)]={"pre":hashlib.sha256(before.encode()).hexdigest(),"post":hashlib.sha256(after.encode()).hexdigest()}
 patch.extend(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path)))
out="".join(patch).encode();(G/"rust-volume-broker-bridge.patch").write_bytes(out);(G/"rust-volume-broker-bridge-hashes.json").write_text(json.dumps(hashes,ensure_ascii=False,indent=2)+"\n")
print(json.dumps({"files":len(changes),"sha256":hashlib.sha256(out).hexdigest()}))
