"""WRV draft: applies the mesh gate verb `rebaseline` (schema, JS gate, Rust twin, fixture, TS test, Python oracle, Rust test).
Run only after FLIGHT 85 VIEW READY:  python3 -I apply-rebaseline.py   (idempotent, every anchor asserted, nothing partial on a miss)."""
import json,os,sys
M="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh"
P=lambda *a:os.path.join(M,*a)
AT=1796900000000
def marker(at): return json.dumps({"version":1,"sequence":0,"atMs":at,"by":"mesh-gate","reason":"remote-rebaseline"},separators=(",",":"),ensure_ascii=False)
edits=[]
texts={}
def current(path):
    if path not in texts: texts[path]=open(path,encoding="utf-8").read()
    return texts[path]
def edit(path,old,new,marker_text=None):
    s=current(path)
    if (marker_text or new) in s: return
    assert s.count(old)==1,(path,old[:60],s.count(old))
    texts[path]=s.replace(old,new,1)

S=P("🧬️schema","🔣️.json")
edit(S,'    "restart-replica",\n    "adopt",','    "restart-replica",\n    "rebaseline",\n    "adopt",','"rebaseline",\n    "adopt"')
edit(S,'     "restart-replica": {\n      "enabled": true,\n      "arguments": "none"\n     },\n','     "restart-replica": {\n      "enabled": true,\n      "arguments": "none"\n     },\n     "rebaseline": {\n      "enabled": true,\n      "arguments": "cancel-word"\n     },\n','"arguments": "cancel-word"')
edit(S,'    "restart": {\n     "kickstartTimeoutMilliseconds": 120000,','    "rebaseline": {\n     "file": ".cache/f/boot/rebaseline.json",\n     "resyncedFile": ".cache/f/boot/resynced.json",\n     "by": "mesh-gate",\n     "reason": "remote-rebaseline",\n     "cancelWord": "cancel"\n    },\n    "restart": {\n     "kickstartTimeoutMilliseconds": 120000,','"cancelWord": "cancel"')
edit(S,'    "route"\n   ],\n   "properties": {\n    "version": {\n     "const": 1\n    },','    "route",\n    "rebaseline"\n   ],\n   "properties": {\n    "version": {\n     "const": 1\n    },\n    "rebaseline": {\n     "type": "array",\n     "items": {\n      "type": "object",\n      "additionalProperties": false,\n      "required": ["atMs", "marker"],\n      "properties": {"atMs": {"type": "integer"}, "marker": {"type": "string"}}\n     }\n    },','"rebaseline": {\n     "type": "array"')

J=P("🟨️.mjs")
edit(J,'const sleep=milliseconds=>new Promise(done=>{setTimeout(done,milliseconds);});\n','''const sleep=milliseconds=>new Promise(done=>{setTimeout(done,milliseconds);});

/** 🧭️ The bytes of the rebaseline marker the replica reads (`markRebaselineAtV1`): `{version,sequence,atMs,by,reason}` as compact JSON.
 * @see ./🧬️schema/🔣️.json `Policy.rebaseline`
 * @see ../../🟦️.ts `markRebaselineAtV1` */
export const meshRebaselineMarkerV1=(atMs,policy=meshPolicyV1)=>JSON.stringify({version:1,sequence:0,atMs,by:policy.rebaseline.by,reason:policy.rebaseline.reason});

/** 🔄️ Makes this worktree receive-only until it caught up with the mesh (`rebaseline`), or takes the marker away again while no catch-up finished (`rebaseline cancel`): the marker is written atomically, then the replica restarts so the daemon boots receive-only; files differing from the mesh head are kept under `.cache/f/lost/` by the replica. */
export function meshRebaselineV1(cancel,platform=meshPlatformV1(),nowMs=Date.now(),restart=meshRestartReplicaV1){
 const worktree=entryManifest(platform)?.worktree;
 if(typeof worktree!=="string")throw Error("no worktree / kein Arbeitsbaum");
 const marker=join(worktree,...meshPolicyV1.rebaseline.file.split("/")),resynced=existsSync(join(worktree,...meshPolicyV1.rebaseline.resyncedFile.split("/"))),there=existsSync(marker);
 if(cancel){
  if(!there)return {cancelled:false,reason:resynced?"lifted":"absent"};
  rmSync(marker,{force:true});
  return {cancelled:true,restarted:restart(platform)};
 }
 if(there)return {marked:true,already:true,restarted:restart(platform)};
 mkdirSync(dirname(marker),{recursive:true});
 const temp=`${marker}.${process.pid}.tmp`;writeFileSync(temp,meshRebaselineMarkerV1(nowMs));renameSync(temp,marker);
 return {marked:true,already:false,restarted:restart(platform)};
}
''','export function meshRebaselineV1(')
edit(J,'rule.arguments==="digest"?args.length===1&&/^[0-9a-f]{64}$/u.test(args[0]):true;','rule.arguments==="digest"?args.length===1&&/^[0-9a-f]{64}$/u.test(args[0]):rule.arguments==="cancel-word"?args.length===0||args.length===1&&args[0]===policy.rebaseline.cancelWord:true;')
edit(J,'verdict.verb==="restart-replica"?meshRestartReplicaV1(platform):','verdict.verb==="restart-replica"?meshRestartReplicaV1(platform):verdict.verb==="rebaseline"?meshRebaselineV1(args.length===1,platform):')

R=P("🦀️.rs")
edit(R,'        "digest" =>','        "cancel-word" => args.is_empty() || (args.len() == 1 && args[0] == policy["rebaseline"]["cancelWord"].as_str().unwrap_or("cancel")),\n        "digest" =>','"cancel-word" =>')
edit(R,'/// 🔎️ The verdict on a hardware address','''/// 🧭️ The bytes of the rebaseline marker the replica reads, exactly as `meshRebaselineMarkerV1`.
/// @see ./🧬️schema/🔣️.json `Policy.rebaseline`
pub fn rebaseline_marker(at_ms: i64, policy: &Value) -> String {
    let text = |key: &str| Value::String(policy["rebaseline"][key].as_str().unwrap_or("").to_string()).to_string();
    format!("{{\\"version\\":1,\\"sequence\\":0,\\"atMs\\":{at_ms},\\"by\\":{},\\"reason\\":{}}}", text("by"), text("reason"))
}

/// 🔎️ The verdict on a hardware address''','pub fn rebaseline_marker')

F=P("🧪️tests","🧫️fixtures","🔣️.json")
s=open(F,encoding="utf-8").read()
if '"rebaseline"' not in s:
    d=json.loads(s)
    g=d["gate"]
    for cmd,exp in [("rebaseline",{"ok":True,"verb":"rebaseline","args":[]}),("rebaseline cancel",{"ok":True,"verb":"rebaseline","args":["cancel"]}),("rebaseline now",{"ok":False,"verb":"rebaseline","reason":"argument-invalid"}),("rebaseline cancel cancel",{"ok":False,"verb":"rebaseline","reason":"argument-invalid"})]: g.append({"command":cmd,"expected":exp})
    d["rebaseline"]=[{"atMs":AT,"marker":marker(AT)},{"atMs":0,"marker":marker(0)}]
    texts[F]=json.dumps(d,indent=1,ensure_ascii=False)+"\n"

T=P("🧪️tests","🟦️.ts")
edit(T,' for(const row of fixture.rotation)expect(meshRotationV1(row.createdMs,fixture.nowMs)).toBe(row.expected);\n',' for(const row of fixture.rotation)expect(meshRotationV1(row.createdMs,fixture.nowMs)).toBe(row.expected);\n for(const row of fixture.rebaseline)expect(meshRebaselineMarkerV1(row.atMs)).toBe(row.marker);\n','meshRebaselineMarkerV1(row.atMs)')
edit(T,'import {meshLogV1,','import {meshRebaselineV1,meshRebaselineMarkerV1,meshLogV1,','import {meshRebaselineV1,')
edit(P("🟨️.d.mts"),'export function meshRestartReplicaV1(platform?: MeshPlatformV1): MeshRowV1;','export function meshRestartReplicaV1(platform?: MeshPlatformV1): MeshRowV1;\n/** 🧭️ The bytes of the rebaseline marker. */\nexport function meshRebaselineMarkerV1(atMs: number, policy?: MeshRowV1): string;\n/** 🔄️ Marks (or with `cancel` unmarks) this worktree for a receive-only rebaseline and restarts the replica. */\nexport function meshRebaselineV1(cancel: boolean, platform?: MeshPlatformV1, nowMs?: number, restart?: (platform?: MeshPlatformV1) => MeshRowV1): MeshRowV1;','export function meshRebaselineV1(cancel')
O0=None
O=P("🧪️tests","🐍️oracle","🐍️.py")
edit(O,'for case in FIXTURE["gate"]:','for case in FIXTURE["rebaseline"]: same(json.dumps({"version":1,"sequence":0,"atMs":case["atMs"],"by":POLICY["rebaseline"]["by"],"reason":POLICY["rebaseline"]["reason"]},separators=(",",":")),case["marker"],"rebaseline marker %d"%case["atMs"])\nfor case in FIXTURE["gate"]:','FIXTURE["rebaseline"]')
edit(O,'"digest":len(args)==1','"cancel-word":len(args)==0 or args==[POLICY["rebaseline"]["cancelWord"]],"digest":len(args)==1','"cancel-word":len(args)')
RT=P("🧪️tests","🦀️.rs")
edit(RT,'    for case in fixture["mac"]','    for case in fixture["rebaseline"].as_array().unwrap() { assert_eq!(rebaseline_marker(case["atMs"].as_i64().unwrap(), policy), case["marker"].as_str().unwrap()); }\n    for case in fixture["mac"]','rebaseline_marker(case')

TEST_BEHAVIOUR='''
test("rebaseline writes the marker atomically once, restarts, answers already on a second call, and cancel removes it while no catch-up finished",()=>{
 const worktree=temporary(),entry=temporary(),previous=process.env["SEMIO_FLEET_ENTRY_DIR"];
 writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree}));process.env["SEMIO_FLEET_ENTRY_DIR"]=entry;
 try{
  const calls:string[]=[],restart=(platform?:string)=>{calls.push(String(platform));return {before:1,after:2};},marker=join(worktree,".cache","f","boot","rebaseline.json");
  expect(meshRebaselineV1(false,"linux",1796900000000,restart)).toEqual({marked:true,already:false,restarted:{before:1,after:2}});
  expect(readFileSync(marker,"utf8")).toBe(meshRebaselineMarkerV1(1796900000000));
  expect(meshRebaselineV1(false,"linux",1796900000001,restart).already).toBe(true);
  expect(readFileSync(marker,"utf8")).toBe(meshRebaselineMarkerV1(1796900000000));
  expect(meshRebaselineV1(true,"linux",0,restart).cancelled).toBe(true);expect(existsSync(marker)).toBe(false);
  expect(meshRebaselineV1(true,"linux",0,restart)).toEqual({cancelled:false,reason:"absent"});
  mkdirSync(join(worktree,".cache","f","boot"),{recursive:true});writeFileSync(join(worktree,".cache","f","boot","resynced.json"),"{}");
  expect(meshRebaselineV1(true,"linux",0,restart)).toEqual({cancelled:false,reason:"lifted"});
  expect(calls.length).toBe(3);
 }finally{if(previous===undefined)delete process.env["SEMIO_FLEET_ENTRY_DIR"];else process.env["SEMIO_FLEET_ENTRY_DIR"]=previous;}
});
'''
tt=current(T)
if "rebaseline writes the marker atomically" not in tt: texts[T]=tt.rstrip("\n")+"\n"+TEST_BEHAVIOUR

changed=[p for p,t in texts.items() if open(p,encoding="utf-8").read()!=t]
for p in changed: open(p,"w",encoding="utf-8").write(texts[p])
print("changed",len(changed),"files")
