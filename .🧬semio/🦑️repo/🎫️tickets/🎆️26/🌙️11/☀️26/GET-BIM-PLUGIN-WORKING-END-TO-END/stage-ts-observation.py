from pathlib import Path
import difflib,hashlib,json
root=Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity")
ticket=Path(__file__).parent
files={}
def get(rel):
 p=root/rel;s=p.read_text();files[str(p)]=[s,s];return s
def put(rel,s):files[str(root/rel)][1]=s
def replace(s,a,b):
 assert s.count(a)==1,(a[:120],s.count(a));return s.replace(a,b,1)
schema=get("🧬️schema/🔣️.json")
pos=schema.index('    "GrantStats": {'); a,b=schema[:pos],schema[pos:]
a=replace(a,'        "observedMegabytes": {','        "observationUncertain": {"type": "boolean"},\n        "observationId": {"type": "string", "pattern": "^[A-Za-z0-9_-]{8,32}$"},\n        "observationAtMs": {"type": "integer", "minimum": 0},\n        "observedMegabytes": {')
b=replace(b,'        "observedTree": {','        "observationId": {"type": "string", "pattern": "^[A-Za-z0-9_-]{8,32}$"},\n        "observedTree": {')
put("🧬️schema/🔣️.json",a+b)
decision=get("📏️decision/🟦️.ts")
decision=replace(decision,'observedMegabytes:number|null;observedTree?:ObservedTreeV1;', 'observedMegabytes:number|null;observationId?:string;observationAtMs?:number;observationUncertain?:boolean;observedTree?:ObservedTreeV1;')
decision=replace(decision,'"childlessSinceMs"|"observedTree">;','"childlessSinceMs"|"observedTree"|"observationId">;')
for name in ("keptHostMegabytesV1","chargedHostMegabytesV1"):
 start=decision.index("export function "+name+"("); end=decision.index("\n}",start)+2; f=decision[start:end]; f=replace(f,'"unitPeakMegabytes">','"unitPeakMegabytes"|"observationUncertain">'); brace=f.index('{',f.index('):number'))+1; f=f[:brace]+'\n if(grant.observationUncertain===true)return grant.reservedMegabytes;'+f[brace:];decision=decision[:start]+f+decision[end:]
decision=replace(decision,'const reservationOf=(grant:HostGrantV1)=>bookedOf(grant,','const reservationOf=(grant:HostGrantV1)=>grant.observationUncertain===true?grant.reservedMegabytes:bookedOf(grant,')
decision=replace(decision,'const retainBounded=(grant:HostGrantV1,raw:number)=>grant.operation===','const retainBounded=(grant:HostGrantV1,raw:number)=>grant.observationUncertain===true?raw:grant.operation===')
decision=replace(decision,'const aheadOf=(grant:HostGrantV1,raw:number,held:number)=>{const look=','const aheadOf=(grant:HostGrantV1,raw:number,held:number)=>{if(grant.observationUncertain===true)return raw;const look=')
put("📏️decision/🟦️.ts",decision)
status=get("🎫️gate/📖️status/🟦️.ts")
start=status.index('function withGrantStatsV1(');end=status.index('\n}',start)+2
status=status[:start]+'''export function withGrantStatsV1(directory:string,grant:HostGrantV1,nowMs:number,maximumAgeMs:number):HostGrantV1{
 const stats=readJson(join(directory,"grants",`${grant.id}.stats`));
 const uncertain=():HostGrantV1=>({...grant,observedMegabytes:null,observationUncertain:true});
 if(grant.observationUncertain===true||grant.observationId===undefined||grant.observationAtMs===undefined||grant.observationAtMs>nowMs||nowMs-grant.observationAtMs>maximumAgeMs||grant.observedMegabytes===null||!isHostCapacityV1("GrantStats",stats))return uncertain();
 const {observedTree,observationId,...facts}=stats as HostGrantStatsV1;
 if(observationId!==grant.observationId||observedTree!==undefined&&(!ownsObservedTreeV1(grant,observedTree)||observedTree.megabytes!==grant.observedMegabytes))return uncertain();
 return {...grant,...facts,...observedTree===undefined?{}:{observedTree}};
}\n'''+status[end:]
status=replace(status,'withGrantStatsV1(directory,grant)', 'withGrantStatsV1(directory,grant,now,policy.wait.staleMilliseconds)')
put("🎫️gate/📖️status/🟦️.ts",status)
gate=get("🎫️gate/🟦️.ts")
gate=replace(gate,'let total=own;for(const worker of attached)total+=await observe(worker).catch(()=>null)??0;return {observed:total};','let total=own;for(const worker of attached){const measured=await observe(worker).catch(()=>null);if(measured===null)return null;total+=measured;}return {observed:total};')
gate=replace(gate,'const sequence=++observationSequence;\n  void observeAll().then(sample=>{if(holding&&sample!==null&&sequence>publishedObservation){','const sequence=++observationSequence,observationAtMs=now();\n  void observeAll().catch(()=>null).then(sample=>{if(!holding||sequence<=publishedObservation)return;publishedObservation=sequence;if(sample===null){const {observationId:_,observationAtMs:__,...base}=state;publish({...base,observedMegabytes:null});return;}if(holding){')
gate=replace(gate,'const {observed,observedTree}=sample;publishedObservation=sequence;','const {observed,observedTree}=sample;')
gate=replace(gate,'publish({...state,observedMegabytes:observed});const clocks=idleClocks(observed,at);try{writeJson(statsPath(directory,held.id),{peakMegabytes:peak,observations:count,deviationMegabytes:count>1?Math.ceil(Math.sqrt(squares/(count-1))):0,riseMegabytes:steepest(),...clocks,...observedTree===undefined?{}:{observedTree}});}catch{}','const clocks=idleClocks(observed,at),observationId=newHostCapacityIdV1();try{writeJson(statsPath(directory,held.id),{observationId,peakMegabytes:peak,observations:count,deviationMegabytes:count>1?Math.ceil(Math.sqrt(squares/(count-1))):0,riseMegabytes:steepest(),...clocks,...observedTree===undefined?{}:{observedTree}});const {observationUncertain:_,...certain}=state;publish({...certain,observationId,observationAtMs,observedMegabytes:observed});}catch{const {observationId:_,observationAtMs:__,...base}=state;publish({...base,observedMegabytes:null});}')
gate=replace(gate,'protocol,grantPath,readJson,writeGrant:writeGrantV1,writeJson,remove,alive,bootAt:hostBootAtV1,modified,delay,checkResourceLeaseControl,','protocol,grantPath,readJson,writeGrant:writeGrantV1,writeJson,remove,alive,holderStart:holderStartV1,bootAt:hostBootAtV1,modified,delay,checkResourceLeaseControl,')
put("🎫️gate/🟦️.ts",gate)
handover=get("🎫️gate/🤝️handover/🟦️.ts")
handover=replace(handover,'const parent=await(options.parent??parentIdentityV1)().catch(()=>undefined);','const parent=await(options.parent??parentIdentityV1)().catch(()=>undefined);\n let startMs:number;try{startMs=ledger.holderStart(pid).startMs;}catch{return undefined;}\n if(!Number.isSafeInteger(startMs)||startMs<=0)return undefined;')
handover=replace(handover,'const{handover:_,...rest}=grant!,taken=requireHostCapacityV1<HostGrantV1>("Grant",{...rest,pid,bootAtMs:bootAt(directory,at)});','const{handover:_,observationId:__,observationAtMs:___,...rest}=grant!,taken=requireHostCapacityV1<HostGrantV1>("Grant",{...rest,pid,startMs,bootAtMs:bootAt(directory,at),observedMegabytes:null,observationUncertain:true});')
put("🎫️gate/🤝️handover/🟦️.ts",handover)
contract=get("🎫️gate/📋️contract/🟦️.ts")
contract=replace(contract,'alive:(pid:number,startMs?:number)=>boolean;bootAt:','alive:(pid:number,startMs?:number)=>boolean;holderStart:(pid:number)=>Readonly<{startMs:number}>;bootAt:')
put("🎫️gate/📋️contract/🟦️.ts",contract)
warden=get("🛡️warden/🔁️loop/🟦️.ts")
warden=replace(warden,'import type {HostCapacityPortsV1} from "../../🎫️gate/📋️contract/🟦️.ts";','import type {HostCapacityPortsV1} from "../../🎫️gate/📋️contract/🟦️.ts";\nimport {withGrantStatsV1} from "../../🎫️gate/📖️status/🟦️.ts";')
warden=replace(warden,'const stats=readJson(join(folder,`${value.id}.stats`)),row=value as unknown as HostGrantV1,charged=charge!==undefined&&value.retainReservation===true&&isHostCapacityV1("Grant",row)?chargedHostMegabytesV1(charge.policy,isHostCapacityV1("GrantStats",stats)?{...row,...stats as object}:row,charge.nowMs):value.reservedMegabytes;','const row=value as unknown as HostGrantV1,charged=charge!==undefined&&value.retainReservation===true&&isHostCapacityV1("Grant",row)?chargedHostMegabytesV1(charge.policy,withGrantStatsV1(dirname(folder),row,charge.nowMs,charge.policy.wait.staleMilliseconds),charge.nowMs):value.reservedMegabytes;')
put("🛡️warden/🔁️loop/🟦️.ts",warden)
patch="".join("".join(difflib.unified_diff(a.splitlines(keepends=True),b.splitlines(keepends=True),fromfile="a/"+p,tofile="b/"+p)) for p,(a,b) in files.items())
witness={p:{"before":hashlib.sha256(a.encode()).hexdigest(),"after":hashlib.sha256(b.encode()).hexdigest()} for p,(a,b) in files.items()}; witness["patchSha256"]=hashlib.sha256(patch.encode()).hexdigest()
(ticket/"ts-observation-generation.patch").write_text(patch);(ticket/"ts-observation-generation-witness.json").write_text(json.dumps(witness,indent=2)+"\n")
print(json.dumps(witness,indent=2))
