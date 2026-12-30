"""👁️ Writes the second look into healer-looks-again-stage (once, after healer-looks-again-fixture.py). Never touches live."""
import os
H=os.path.expanduser('~/.local/share/semio/healer-looks-again-stage/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/')
def edit(p,old,new):
    t=open(H+p,encoding='utf-8').read();assert t.count(old)==1,(p,old[:90],t.count(old));open(H+p,'w',encoding='utf-8').write(t.replace(old,new))
Z='🧬️schema/🔣️.json'
edit(Z,'"probeRoundMaximumMilliseconds": 30000,\n','"probeRoundMaximumMilliseconds": 30000,\n        "look": {"actions": ["restart-replica", "restart-wedged", "rebaseline", "direct-restart", "adopt-code"], "ownStaleMilliseconds": 120000, "readMaximumMilliseconds": 10000},\n')
edit(Z,'        "heal.refused": {','''        "heal.looked-again": {"en": "{peer}: {action} not ordered: a second look right before the order, at what the peer attests now and at what every healer did, no longer asks for it.", "de": "{peer}: {action} nicht befohlen: Ein zweiter Blick unmittelbar vor dem Befehl, auf das jetzt Attestierte und auf das Tun aller Healer, verlangt ihn nicht mehr."},
        "heal.blind-own-attest": {"en": "{peer}: {action} not ordered: this healer's own newest attestation in the store is {seconds} s old (limit {limit} s), so it may not see its peers either; it orders no restart, rebaseline or adoption in this round.", "de": "{peer}: {action} nicht befohlen: Die neueste eigene Attestierung dieses Healers im Speicher ist {seconds} s alt (Grenze {limit} s), er sieht darum vielleicht auch seine Peers nicht; er befiehlt in dieser Runde keinen Neustart, kein Neuaufsetzen und keine Übernahme."},
        "heal.blind-own-write": {"en": "{peer}: {action} not ordered: this healer cannot write to the store (limit {limit} s since its last write); it orders no restart, rebaseline or adoption in this round.", "de": "{peer}: {action} nicht befohlen: Dieser Healer kann nicht in den Speicher schreiben (Grenze {limit} s seit dem letzten Schreiben); er befiehlt in dieser Runde keinen Neustart, kein Neuaufsetzen und keine Übernahme."},
        "heal.blind-slow-read": {"en": "{peer}: {action} not ordered: reading the store for the second look took {seconds} s (limit {limit} s); it orders no restart, rebaseline or adoption in this round.", "de": "{peer}: {action} nicht befohlen: Das Lesen des Speichers für den zweiten Blick dauerte {seconds} s (Grenze {limit} s); er befiehlt in dieser Runde keinen Neustart, kein Neuaufsetzen und keine Übernahme."},
        "heal.refused": {''')
M='🟨️.mjs'
edit(M,'/** 🔁️ One healer round of this machine:','''/** 🕶️ Why a healer must not trust its own sight (`Eyes` of the schema), `null` when it may: `own-attest` without an attestation of its own in the store younger than `look.ownStaleMilliseconds` (the daemons attest every 5 to 20 s, so two minutes are six missed rounds, and far below the 20 minutes after which a peer counts as silent), `own-write` when it cannot write there and no write of it is younger than that, `slow-read` when the second look took longer than `look.readMaximumMilliseconds`. A pure function shared with the Rust twin and the Python oracle through the fixture. */
export function healSightV1(eyes,policy=healPolicyV1){
 const rule=policy.look,stale=age=>!Number.isFinite(age)||age>rule.ownStaleMilliseconds;
 return stale(eyes.attestAgeMs)?"own-attest":stale(eyes.writtenAgeMs)?"own-write":eyes.readMilliseconds>rule.readMaximumMilliseconds?"slow-read":null;
}

/** 👁️ Whether an order of `action` for `peer` still stands at the second look: `null` when the healer can trust its sight (`healSightV1`) and the plan made again from what is read now (`again`, the same pure plan function) holds the same action for the peer, else why not (`changed` or the fault of the sight). A pure function shared with the Rust twin and the Python oracle through the fixture. */
export const healLookV1=(peer,action,eyes,again,policy=healPolicyV1)=>healSightV1(eyes,policy)??(again.some(step=>step.peer===peer&&step.action===action)?null:"changed");

/** 🔭️ The eyes of the healer `self` now: it writes `<store>/v1/fleet/heal/sight/<self>.json`, reads its own attestation and does `read`; answers the eyes, the time and what `read` answered. */
function healEyesV1(storeRoot,self,clock,read=()=>[]){
 const began=performance.now();let writtenAgeMs=null;
 try{writeAtomic(join(healStorePathsV1(storeRoot).root,"sight",`${self}.json`),JSON.stringify({version:1,healer:self,wallMs:clock()}));writtenAgeMs=0;}catch{}
 const atMs=clock(),mine=readJson(join(storeRoot,"v1","origins",self,"attest.json")),again=read(atMs);
 return {eyes:{attestAgeMs:Number.isInteger(mine?.wallMs)?Math.max(0,atMs-mine.wallMs):null,writtenAgeMs,readMilliseconds:Math.round(performance.now()-began)},again};
}

/** 🗣️ The typed notice of a withheld order. */
const healWithheldV1=(peer,action,why,eyes,policy)=>why==="changed"?healNoticeV1("heal.looked-again",{peer,action}):healNoticeV1(`heal.blind-${why}`,{peer,action,seconds:why==="slow-read"?Math.round(eyes.readMilliseconds/1000):eyes.attestAgeMs===null?"?":Math.round(eyes.attestAgeMs/1000),limit:(why==="slow-read"?policy.look.readMaximumMilliseconds:policy.look.ownStaleMilliseconds)/1000});

/** 🔁️ One healer round of this machine:''')
edit(M,'Resolves to the audited rows. */\nexport async function healRoundV1','Right before an order that ends or resets a peer\'s sync (`look.actions`) the peer is read again with the time of now and planned again (`healLookV1`); a healer that cannot trust its own sight gives no such order in the round and says so once. Resolves to the audited rows. */\nexport async function healRoundV1')
edit(M,''' const origin=name=>join(input.storeRoot,"v1","origins",name),targets=[];
''',''' const origin=name=>join(input.storeRoot,"v1","origins",name),targets=[],clock=input.clock??Date.now;
 const seen=(entry,probe,atMs)=>{const attest=readJson(join(origin(entry.originId),"attest.json")),newer=readJson(join(origin(entry.originId),"newer-code.json"));return {origin:entry.originId,attest:attest===undefined?null:{ageMs:Math.max(0,atMs-attest.wallMs),digest:attest.daemonDigest??"",kind:healDigestKindV1(input.storeRoot,attest.daemonDigest),stalledMs:healStalledV1(readJson(join(origin(entry.originId),"activity.json")),entry.originId)},activity:healActivityV1(readJson(join(origin(entry.originId),"activity.json")),entry.originId,atMs),retired:readJson(join(origin(entry.originId),"retired.json"))?.retired===true,newerCode:newer===undefined?null:{state:String(newer.state),ageMs:Math.max(0,atMs-(newer.atMs??newer.wallMs??0))},reachable:probe.status===0&&probe.answer?.ok===true,status:probe.status===0&&probe.answer?.ok===true?probe.answer.result:null,macs:entry.macs,entry,error:probe.error};};
''')
t=open(H+M,encoding='utf-8').read()
a=t.index('  const attest=readJson(join(origin(entry.originId),"attest.json")),newer=')
b=t.index('\n }\n for(const target of targets){\n  const file=healStorePathsV1(input.storeRoot).wedged')
t=t[:a]+'''  const probe=await call({peer:entry,verb:"status",args:[],directory,timeoutSeconds:policy.probeTimeoutSeconds});
  targets.push(seen(entry,probe,nowMs));'''+t[b:]
open(H+M,'w',encoding='utf-8').write(t)
edit(M,''' for(const step of planned){
  const target=targets.find(row=>row.origin===step.peer);
''',''' let blind=false;
 const look=async(step,target)=>{
  const probe=step.action==="restart-wedged"||step.action==="rebaseline"||step.state!==undefined&&target!==undefined?await call({peer:target.entry,verb:"status",args:[],directory,timeoutSeconds:policy.probeTimeoutSeconds}):target===undefined?undefined:{status:target.reachable?0:1,answer:{ok:target.reachable,result:target.status},error:target.error};
  return healEyesV1(input.storeRoot,input.self,clock,atMs=>{
   const fresh=healHistoryV1(directory,atMs,input.storeRoot),budget=policy.maximumPerHour-fresh.hourCount;
   if(step.action==="direct-restart")return healDirectPlanV1({unmeshed:healEnrolledV1(input.storeRoot,atMs,meshPolicyV1).filter(row=>row.originId===step.peer).map(row=>({...row,reason:unmeshed.find(old=>old.originId===step.peer)?.reason})),pinned,healers,self:input.self,history:fresh.history,nowMs:atMs,budget,busy:[]},policy);
   const now=seen(target.entry,probe,atMs);
   if(step.state!==undefined)return healLoopPlanV1({nowMs:atMs,targets:[{origin:now.origin,retired:now.retired,reachable:now.reachable,error:now.error,status:now.status,evidence:healLoopEvidenceV1(input.storeRoot,now.origin,atMs,now.status?.wallMs??null),memory:healLoopReadV1(input.storeRoot,now.origin)}],unmeshed:[],busy:[],budget});
   return healPlanV1({nowMs:atMs,pinned,pinnedBootVersion,hourCount:fresh.hourCount,history:fresh.history,targets:[now]},policy);
  });
 };
 for(const step of planned){
  const target=targets.find(row=>row.origin===step.peer);
''')
edit(M,'  if(step.action==="operator"){remember(step.peer,step.state,"report");audit(step.peer,"operator","refused",reasonOf(step),{state:step.state,operatorOnly:true});continue;}\n','''  if(step.action==="operator"){remember(step.peer,step.state,"report");audit(step.peer,"operator","refused",reasonOf(step),{state:step.state,operatorOnly:true});continue;}
  if(policy.look.actions.includes(step.action)){
   if(blind)continue;
   const {eyes,again}=await look(step,target),why=healLookV1(step.peer,step.action,eyes,again,policy);
   if(why!==null){blind=why!=="changed";audit(step.peer,step.action,"held",healWithheldV1(step.peer,step.action,why,eyes,policy),{why,eyes});continue;}
  }
''')
edit(M,'const lease=await healAcquireLeaseV1(input.storeRoot,step.peer,input.self,step.action,nowMs,policy,input.settleMs);','const lease=await healAcquireLeaseV1(input.storeRoot,step.peer,input.self,step.action,clock(),policy,input.settleMs);')
edit(M,'''  const lease=await healAcquireLeaseV1(input.storeRoot,offender.origin,input.self,"rebaseline",nowMs,policy,input.settleMs);''','''  const {eyes}=healEyesV1(input.storeRoot,input.self,input.clock??Date.now),why=healSightV1(eyes,policy);
  if(why!==null){audit("held",healWithheldV1(offender.origin,"rebaseline",why,eyes,policy),{why,eyes});break;}
  const lease=await healAcquireLeaseV1(input.storeRoot,offender.origin,input.self,"rebaseline",(input.clock??Date.now)(),policy,input.settleMs);''')
D='🟨️.d.mts'
edit(D,'/** 🔁️ One healer round of this machine:','''/** 🕶️ Why a healer must not trust its own sight, `null` when it may. */
export function healSightV1(eyes: HealRowV1, policy?: HealRowV1): "own-attest" | "own-write" | "slow-read" | null;
/** 👁️ Whether an order still stands at the second look: `null`, or why not. */
export function healLookV1(peer: string, action: string, eyes: HealRowV1, again: readonly HealRowV1[], policy?: HealRowV1): "changed" | "own-attest" | "own-write" | "slow-read" | null;
/** 🔁️ One healer round of this machine:''')
R='🦀️.rs'
edit(R,'fn strings(pairs:','''/// 🕶️ Why a healer must not trust its own sight, as `healSightV1`.
pub fn sight(eyes: &Value, policy: &Value) -> Option<&'static str> {
    let rule = &policy["look"];
    let stale = |key: &str| eyes[key].as_i64().is_none_or(|age| age > rule["ownStaleMilliseconds"].as_i64().unwrap_or(0));
    if stale("attestAgeMs") { Some("own-attest") } else if stale("writtenAgeMs") { Some("own-write") } else if eyes["readMilliseconds"].as_i64().unwrap_or(i64::MAX) > rule["readMaximumMilliseconds"].as_i64().unwrap_or(0) { Some("slow-read") } else { None }
}

/// 👁️ Whether an order still stands at the second look, as `healLookV1`: `None`, or why not.
pub fn look(peer: &str, action: &str, eyes: &Value, again: &[Value], policy: &Value) -> Option<&'static str> {
    sight(eyes, policy).or_else(|| (!again.iter().any(|step| step["peer"] == peer && step["action"] == action)).then_some("changed"))
}

fn strings(pairs:''')
edit('🧪️tests/🦀️.rs','    for case in fixture["assign"].as_array().unwrap() {','''    for case in fixture["look"].as_array().unwrap() {
        let again = plan(&case["input"], policy(), crate::mesh::policy());
        assert_eq!(json!(look(case["peer"].as_str().unwrap(), case["action"].as_str().unwrap(), &case["eyes"], &again, policy())), case["expected"], "{}", case["name"]);
    }
    for case in fixture["assign"].as_array().unwrap() {''')
P='🧪️tests/🐍️oracle/🐍️.py'
edit(P,'def shape_refused(case):','''def look(case):
    eyes,rule=case["eyes"],POLICY["look"]
    stale=lambda key: eyes[key] is None or eyes[key]>rule["ownStaleMilliseconds"]
    if stale("attestAgeMs"): return "own-attest"
    if stale("writtenAgeMs"): return "own-write"
    if eyes["readMilliseconds"]>rule["readMaximumMilliseconds"]: return "slow-read"
    return None if any(step["peer"]==case["peer"] and step["action"]==case["action"] for step in plan(case["input"])) else "changed"

def shape_refused(case):''')
edit(P,'for case in FIXTURE["assign"]:','''for case in FIXTURE["look"]:
    if look(case)!=case["expected"]: failures.append("look: "+case["name"]+": "+json.dumps(look(case)))
for case in FIXTURE["assign"]:''')
print('rule written')
# The tests that let the server healer order something give it an attestation of its own, without which it now orders nothing.
def awake(p,names,root):
    for name in names:
        t=open(H+p,encoding='utf-8').read();a=t.index('test("'+name);b=t.index('\n',a)+1;b=t.index('\n',b)+1
        if root=='storeRoot': b=t.index('\n',b)+1
        line=f' mkdirSync(join({root},"v1","origins","g1-server"),{{recursive:true}});writeFileSync(join({root},"v1","origins","g1-server","attest.json"),JSON.stringify({{wallMs:Date.now()}}));\n'
        open(H+p,'w',encoding='utf-8').write(t[:b]+line+t[b:])
awake('🧪️tests/🟦️.ts',['a round resumes a paused agent','a failing mesh call is audited','a round adopts the pinned snapshot','a round orders a restart through the store','a dry run plans without a lease'],'store')
awake('🩹️held-release/🧪️tests/↩️restore.ts',['the healer orders one receive-only rebaseline'],'storeRoot')
print('existing tests given an own attestation')
