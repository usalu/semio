import json,sys
B=sys.argv[1];DRY="--dry" in sys.argv;R=B+"/🔁️replica";A=B+"/🩺️attest"
missing=[]
def rd(p):return open(p,encoding="utf8").read()
def wr(p,t):open(p,"w",encoding="utf8").write(t)
def edit(p,old,new,count=1):
    t=rd(p)
    if new in t:return
    if t.count(old)!=count:missing.append((p.split("shared-worktree/")[-1],old[:70],t.count(old)));return
    if not DRY:wr(p,t.replace(old,new))
sp=A+"/🧬️schema/🔣️.json"
if not DRY:
    s=json.loads(rd(sp));props=s["definitions"]["Attestation"]["properties"] if "Attestation" in s["definitions"] else None
    assert props is not None,list(s["definitions"])[:12]
    if "faults" not in props:
        props["faults"]={"description":"EN: the top faults the daemon holds right now (at most five, the worst first), each with its count, first and last millisecond and its message in both languages, so that a machine that applies nothing says why in the store. DE: die wichtigsten Fehler, die der Daemon gerade hält (höchstens fünf, der schlimmste zuerst), je mit Anzahl, erster und letzter Millisekunde und Meldung in beiden Sprachen, damit eine Maschine, die nichts anwendet, im Store sagt, warum.","type":"array","maxItems":5,"items":{"type":"object","additionalProperties":False,"required":["kind","count","sinceMs","lastMs","en","de"],"properties":{"kind":{"type":"string","pattern":"^[a-z][a-z0-9-]{0,39}$"},"count":{"$ref":"#/definitions/Count"},"sinceMs":{"$ref":"#/definitions/Count"},"lastMs":{"$ref":"#/definitions/Count"},"en":{"type":"string","maxLength":512},"de":{"type":"string","maxLength":512}}}}
        wr(sp,json.dumps(s,ensure_ascii=False,indent=2)+"\n")
at=A+"/🩺️attester/🦀️.rs"
edit(at,"    /// 🌿️ The git state, `None` while it is not observed.\n    fn git(&mut self)","    /// 🚧️ The top faults of the daemon (`kind`, `count`, `sinceMs`, `lastMs`, `en`, `de`), the worst first; the attester states at most five.\n    fn faults(&self) -> Vec<Value> { Vec::new() }\n    /// 🌿️ The git state, `None` while it is not observed.\n    fn git(&mut self)")
edit(at,'        if !failures.is_empty() { record["failures"] = Value::Array(failures); }','        if !failures.is_empty() { record["failures"] = Value::Array(failures); }\n        if !faults.is_empty() { record["faults"] = Value::Array(faults.clone()); }')
edit(at,'        let failures: Vec<Value> = self.ports.failures().iter().take(8)','        let faults: Vec<Value> = self.ports.faults().iter().take(5).map(|fault| json!({"kind": fault["kind"], "count": fault["count"], "sinceMs": fault["sinceMs"], "lastMs": fault["lastMs"], "en": fault["en"], "de": fault["de"]})).collect();\n        let failures: Vec<Value> = self.ports.failures().iter().take(8)')
edit(at,"self.started, pending, failures, git.map(|state| &state.commit)","self.started, pending, failures, faults, git.map(|state| &state.commit)")
fl=R+"/🏃️daemon/🛡️fleet/🦀️.rs"
edit(fl,"struct Shared { latency: Option<Value>,","struct Shared { faults: Vec<Value>, latency: Option<Value>,")
edit(fl,"    fn failures(&self) -> Vec<(String, u64, u64)> { held(&self.shared).failures.clone() }","    fn failures(&self) -> Vec<(String, u64, u64)> { held(&self.shared).failures.clone() }\n    fn faults(&self) -> Vec<Value> { held(&self.shared).faults.clone() }")
edit(fl,"    /// 🚨️ Feeds the failure list;","    /// 🚧️ Feeds the findings of the faults of the engine that the next attestation states (the first five).\n    pub fn faults(&mut self, list: &[Value]) { held(&self.shared).faults = list.iter().take(5).cloned().collect(); }\n\n    /// 🚨️ Feeds the failure list;")
edit(R+"/🏃️daemon/🦀️.rs","fleet.failures(&failures.list(), now); let complete","fleet.failures(&failures.list(), now); fleet.faults(&replica.faults.findings(5)); let complete")
ts=A+"/🟦️.ts"
edit(ts,"failures?:readonly FailureSummaryV1[];","failures?:readonly FailureSummaryV1[];faults?:readonly FleetFaultV1[];")
edit(ts,"export type FleetAttestationV1=","/** 🚧️ One fault the daemon holds, as the attestation states it (`faults` of the schema): the kind, how often, first and last millisecond, and the message in both languages. */\nexport type FleetFaultV1=Readonly<{kind:string;count:number;sinceMs:number;lastMs:number;en:string;de:string}>;\n\nexport type FleetAttestationV1=")
edit(ts,"failures?:()=>readonly FailureSummaryV1[];","failures?:()=>readonly FailureSummaryV1[];faults?:()=>readonly FleetFaultV1[];")
edit(ts,"failures=options.failures?.()??[];","failures=options.failures?.()??[],faults=(options.faults?.()??[]).slice(0,5);")
edit(ts,"refusal,failures,gitState?.commit","refusal,failures,faults,gitState?.commit")
edit(ts,"failures.length===0?{}:{failures},","failures.length===0?{}:{failures},...faults.length===0?{}:{faults},")
tt=A+"/🧪️tests/🟦️.ts"
edit(tt,'test("a replica that cannot read blobs is named by a blobs warning','test("an attestation carries the top faults of the daemon in both languages and the schema refuses more than five or a message without a language",async()=>{\n const store=temp("faults"),fault=(kind:string)=>({kind,count:3,sinceMs:1,lastMs:2,en:"a fault",de:"ein Fehler"}),base={version:1 as const,originId:"a1",groupId:"g1",platform:"linux",wallMs:1_700_000_000_000,hlc:"1700000000000-000000-a1",sync:true,code:"d".repeat(64),cursors:{},files:1,manifest:"1".repeat(64),head:null,indexTree:null,view:null,guards:null,latency:null,queue:{incoming:0}};\n await writeAttestationV1(store,{...base,faults:[fault("bad-line"),fault("torn")]} as never);\n expect((await readAttestationV1(store,"a1"))?.faults?.map(item=>item.kind)).toEqual(["bad-line","torn"]);\n expect(validator("Attestation")({...base,faults:Array.from({length:6},(_,index)=>fault(`k${index}`))})).toBe(false);\n expect(validator("Attestation")({...base,faults:[{kind:"x",count:1,sinceMs:1,lastMs:1,en:"a"}]})).toBe(false);\n});\n\ntest("a replica that cannot read blobs is named by a blobs warning')
rt=A+"/🧪️tests/🦀️.rs"
if not DRY and "the_attestation_states_the_top_faults" not in rd(rt):
    wr(rt,rd(rt).rstrip("\n")+'''

struct Faulty;
impl Ports for Faulty {
    fn now(&self) -> u64 { 1_000_000 }
    fn code(&mut self) -> Option<String> { Some("d".repeat(64)) }
    fn reachable(&mut self) -> bool { true }
    fn admit(&mut self, _digest: &str) -> Result<(), String> { Ok(()) }
    fn faults(&self) -> Vec<Value> { (0..7).map(|index| json!({"kind": format!("k{index}"), "count": 3, "sinceMs": 1, "lastMs": 2, "en": "a fault", "de": "ein Fehler", "path": "dropped"})).collect() }
}

#[test]
fn the_attestation_states_the_top_faults_of_the_daemon_at_most_five_with_both_languages() {
    let store = std::env::temp_dir().join(format!("attester-faults-{}", std::process::id()));
    let _ = fs::remove_dir_all(&store);
    fs::create_dir_all(&store).unwrap();
    let mut attester = Attester::new(Faulty, Options::new(store.clone(), "a1", "g1", "linux"));
    assert!(attester.start());
    let snapshot = Snapshot { sync: true, files: 1, expected: None, unappliable: None, manifest_rows: None, manifest_digest: None, manifest_finding: None, manifest_explained: None, manifest_judged: None, publish_ground: None, manifest_basis: None, manifest_heads: None, queue_blobs: Vec::new(), manifest: "1".repeat(64), cursors: Default::default(), incoming: 0, hlc: "0000001000000-000000-a1".into(), buckets: None, busy: false };
    assert_eq!(attester.tick(&snapshot), Tick::Written);
    let written = read_attestation(&store, "a1").unwrap();
    assert_eq!(written["faults"].as_array().unwrap().len(), 5);
    assert_eq!(written["faults"][0]["de"], "ein Fehler");
    assert!(written["faults"][0].get("path").is_none());
    let _ = fs::remove_dir_all(&store);
}
''')
print("MISSING" if missing else "ANCHORS OK",*missing,sep="\n")
sys.exit(1 if missing else 0)
