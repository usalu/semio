import os,json,hashlib,shutil
R='/Users/ueli/Documents/semio/';H=os.path.expanduser('~/.local/share/semio/');S=H+'land-circuit-stage/';L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/'
sha=lambda b:hashlib.sha256(b).hexdigest()
def base(p):
    for s in ('gate-submitted-stage','b7-source-stage','5a8-1-stage'):
        if os.path.exists(H+s+'/tree/'+p): return open(H+s+'/tree/'+p,'rb').read()
    return open(R+p,'rb').read() if os.path.exists(R+p) else None
def one(t,a,b): assert t.count(a)==1,(t.count(a),a[:90]);return t.replace(a,b)
shutil.rmtree(S,ignore_errors=True);bases={}
def put(p,new):
    b=base(p);os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w').write(new);bases[p]=sha(b) if b else None
    if b: os.makedirs(S+'base',exist_ok=True);open(S+'base/'+sha(b),'wb').write(b)
c=L+'🛰️remote/🛑️circuit/🟦️.ts'
put(c,'''import type {LandPolicyV1} from "../../🟦️.ts";

/** 🛑️ The fleet circuit of one gate run: after `infrastructureRefusals` infrastructure refusals in a row of requests a worker could have seen, or `unsubmittedRefusals` in a row that never left this machine (`submitted: false`: observation, session or upload failed), the run stops asking the fleet and every gate runs here at once. A refusal that does not say whether it was submitted counts as submitted. Any other answer (a verdict, a busy fleet, no capable worker) shows that the fleet infrastructure works and resets both counts; a cancelled or skipped request says nothing and changes nothing; once open the circuit stays open for the rest of the run. The limits are `gates.fleetCircuit` of the land policy.
 * @see ../../🧬️schema/🔣️.json
 * @see ../../🧪️tests/🛑️fleet-circuit/📮️submitted/🔣️.json */
export type LandFleetCircuitV1=Readonly<{open:()=>boolean;record:(answer:Readonly<{kind:string;reason?:string;submitted?:boolean}>|undefined)=>void;streak:()=>number}>;

export const LAND_FLEET_CIRCUIT_REASON_V1="circuit-open";

export function landFleetCircuitV1(limits:LandPolicyV1["gates"]["fleetCircuit"]):LandFleetCircuitV1{
 let asked=0,early=0;
 const open=():boolean=>asked>=limits.infrastructureRefusals||early>=limits.unsubmittedRefusals;
 return Object.freeze({
  open,
  streak:()=>early>=limits.unsubmittedRefusals?early:asked,
  record:answer=>{
   if(answer===undefined||open())return;
   if(answer.kind==="unavailable"&&(answer.reason==="cancelled"||answer.reason===LAND_FLEET_CIRCUIT_REASON_V1||answer.reason==="disabled"))return;
   if(answer.kind!=="unavailable"||answer.reason!=="infrastructure"){asked=0;early=0;}
   else if(answer.submitted===false)early++;
   else asked++;
  },
 });
}
''')
r=L+'🛰️remote/🟦️.ts';t=base(r).decode()
t=one(t,'Readonly<{kind:"unavailable";reason:string;detail:string}>;\n\n/** 🔌️ Runs one gate','Readonly<{kind:"unavailable";reason:string;detail:string;submitted?:boolean}>;\n\n/** 🔌️ Runs one gate')
t=one(t,'or that no worker verified anything, with a reason and detail; the caller then runs the gate here. */','or that no worker verified anything, with a reason and detail and `submitted: false` when no request reached the scheduler; the caller then runs the gate here. */')
t=one(t,'Readonly<{kind:"open";reason:string;detail:string;why:LandRemoteWhyV1;count:number}>;','Readonly<{kind:"open";reason:string;detail:string;why:LandRemoteWhyV1;count:number;submitted?:boolean}>;')
t=one(t,'unavailable=(reason:string,detail=""):LandRemoteOutcomeV1=>({kind:"unavailable",reason,detail:detail.slice(0,rule.detailCharacters)})','unavailable=(reason:string,detail="",submitted?:boolean):LandRemoteOutcomeV1=>({kind:"unavailable",reason,detail:detail.slice(0,rule.detailCharacters),...submitted===undefined?{}:{submitted}})')
t=one(t,'landFleetCircuitV1(limits.gates.fleetCircuit.infrastructureRefusals)','landFleetCircuitV1(limits.gates.fleetCircuit)')
t=one(t,'let failed=0,until:number|undefined,queued:number|undefined,said=-Infinity;','let failed=0,until:number|undefined,queued:number|undefined,said=-Infinity,submitted:boolean|undefined;')
t=one(t,'({kind:"open",reason,detail,why,count:failed});','({kind:"open",reason,detail,why,count:failed,...submitted===undefined?{}:{submitted}});')
t=one(t,'}else [reason,detail,worker]=[done.reason,done.detail,done.worker];','}else{[reason,detail,worker]=[done.reason,done.detail,done.worker];submitted=submitted===true||done.submitted;}')
t=one(t,'catch(error){done={kind:"local",reason:"infrastructure",detail:""};','catch(error){done={kind:"local",reason:"infrastructure",detail:"",submitted:true};submitted=true;')
t=one(t,'return unavailable(found.reason,found.detail);}','return unavailable(found.reason,found.detail,found.submitted);}')
t=one(t,'circuit.record(found.kind==="open"?{kind:"unavailable",reason:found.reason}:{kind:"verdict"});','circuit.record(found.kind==="open"?{kind:"unavailable",reason:found.reason,...found.submitted===undefined?{}:{submitted:found.submitted}}:{kind:"verdict"});\n     if(found.kind==="open"&&found.submitted!==false&&found.reason!==LAND_FLEET_CIRCUIT_REASON_V1&&found.reason!=="cancelled")reached=true;')
t=one(t,'open=new Map<string,LandRemoteOpenV1>();\n','open=new Map<string,LandRemoteOpenV1>();\n   let reached=false;\n')
t=one(t,'return unavailable(first.reason,first.detail);}','return unavailable(first.reason,first.detail,reached);}')
t=one(t,'After `fleetCircuit.infrastructureRefusals` files in a row ended without the infrastructure to reach them, the port stops asking.','The port stops asking by the rule of `fleetCircuit` (see `landFleetCircuitV1`).')
put(r,t)
g=L+'🔬️gates/🟦️.ts';put(g,one(base(g).decode(),'landFleetCircuitV1(limits.gates.fleetCircuit.infrastructureRefusals)','landFleetCircuitV1(limits.gates.fleetCircuit)'))
p=L+'🔣️.json';put(p,one(base(p).decode(),'"fleetCircuit": {"infrastructureRefusals": 2}','"fleetCircuit": {"infrastructureRefusals": 2, "unsubmittedRefusals": 4}'))
q=L+'🧬️schema/🔣️.json';t=base(q).decode();i=t.index('"fleetCircuit": {"type": "object"');line=t[i:t.index('\n',i)];print(line)
new=one(line,'"required": ["infrastructureRefusals"]','"required": ["infrastructureRefusals", "unsubmittedRefusals"]');new=one(new,'"infrastructureRefusals": {"type": "integer", "minimum": 1}','"infrastructureRefusals": {"type": "integer", "minimum": 1}, "unsubmittedRefusals": {"type": "integer", "minimum": 1, "description": "The same for refusals in a row that never left this machine (`submitted: false`); higher, because one slow upload does not mean a broken fleet."}');put(q,t.replace(line,new))
f=L+'🧪️tests/🛑️fleet-circuit/🟦️.ts';t=base(f).decode();print([l[:200] for l in t.split('\n') if 'infrastructureRefusals' in l or 'landFleetCircuitV1(' in l])
open('/private/tmp/claude-501/s/543783218155/scratchpad/circuit-bases.json','w').write(json.dumps(bases,ensure_ascii=False))
json.dump({"version":1,"id":"land-circuit-stage","lane":"agent","title":"The fleet circuit does not count requests that never left this machine","after":["gate-submitted-stage"],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2)
def save(): json.dump({"version":1,"id":"land-circuit-stage","lane":"agent","title":"The fleet circuit does not count requests that never left this machine","after":["gate-submitted-stage"],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2)
t=base(f).decode()
t=one(t,'fleetCircuit:{infrastructureRefusals:refusals}}};};','fleetCircuit:{infrastructureRefusals:refusals,unsubmittedRefusals:refusals*2}}};};')
t=one(t,'landFleetCircuitV1(row.limit)','landFleetCircuitV1({infrastructureRefusals:row.limit,unsubmittedRefusals:Number.MAX_SAFE_INTEGER})')
t=one(t,'landFleetCircuitV1(1).open()','landFleetCircuitV1({infrastructureRefusals:1,unsubmittedRefusals:1}).open()')
put(f,t)
pf=L+'🧪️tests/🧩️per-file/🟦️.ts';t=base(pf).decode();k=t.index('fleetCircuit:{infrastruc');print(t[k:k+80]);put(pf,one(t,'fleetCircuit:{infrastructureRefusals}','fleetCircuit:{infrastructureRefusals,unsubmittedRefusals:base.gates.fleetCircuit.unsubmittedRefusals}'))
V=L+'🧪️tests/🛑️fleet-circuit/📮️submitted/'
n={"kind":"unavailable","reason":"infrastructure","submitted":False};y={**n,"submitted":True};u={"kind":"unavailable","reason":"infrastructure"};ok={"kind":"verdict"};busy={"kind":"unavailable","reason":"no-idle-machine","submitted":True};can={"kind":"unavailable","reason":"cancelled","submitted":False}
rows=[("two slow uploads in a row do not open it",[n,n],[False,False]),("four uploads in a row that never left open it",[n]*5,[False,False,False,True,True]),("two refusals a worker could have seen open it",[y,y],[False,True]),("a refusal that does not say counts as submitted",[u,u],[False,True]),("an upload in between does not reset the submitted ones",[y,n,y],[False,False,True]),("a submitted one in between does not reset the uploads",[n,n,n,y,n],[False,False,False,False,True]),("a verdict resets both",[y,n,n,n,ok,y,n,n,n],[False]*9),("a busy fleet resets both",[y,busy,y],[False]*3),("a cancelled request changes nothing",[y,can,y],[False,False,True]),("once open it stays open",[y,y,ok],[False,True,True])]
put(V+'🔣️.json',json.dumps({"version":1,"limits":{"infrastructureRefusals":2,"unsubmittedRefusals":4},"rows":[{"name":a,"answers":b,"open":c} for a,b,c in rows]},ensure_ascii=False,indent=1)+'\n')
put(V+'🐍️.py','''"""🐍️ Independent model of the fleet circuit: reads the vectors on stdin and prints for every row whether the circuit is open after each answer, found by looking back over the whole history instead of counting."""
import json,sys
document=json.load(sys.stdin);limits=document["limits"]
def infrastructure(answer): return answer["kind"]=="unavailable" and answer.get("reason")=="infrastructure"
def opened(history):
    told=[answer for answer in history if not (answer["kind"]=="unavailable" and answer.get("reason") in ("cancelled","circuit-open","disabled"))]
    last=max((index for index,answer in enumerate(told) if not infrastructure(answer)),default=-1)
    tail=told[last+1:]
    early=[answer for answer in tail if answer.get("submitted") is False]
    return len(tail)-len(early)>=limits["infrastructureRefusals"] or len(early)>=limits["unsubmittedRefusals"]
print(json.dumps([[any(opened(row["answers"][:stop]) for stop in range(1,end+1)) for end in range(1,len(row["answers"])+1)] for row in document["rows"]]))
''')
put(V+'🟦️.ts','''import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {landRemoteFleetV1} from "../../../🛰️remote/🟦️.ts";
import {landFleetCircuitV1} from "../../../🛰️remote/🛑️circuit/🟦️.ts";
import {readLandPolicyV1} from "../../../🟦️.ts";

type Answer=Readonly<{kind:string;reason?:string;submitted?:boolean}>;
const text=readFileSync(join(import.meta.dir,"🔣️.json"),"utf8"),vectors=JSON.parse(text) as Readonly<{limits:Readonly<{infrastructureRefusals:number;unsubmittedRefusals:number}>;rows:readonly Readonly<{name:string;answers:readonly Answer[];open:readonly boolean[]}>[]}>;

for(const row of vectors.rows)test(row.name,()=>{
 const circuit=landFleetCircuitV1(vectors.limits);
 expect(row.answers.map(answer=>{circuit.record(answer);return circuit.open();})).toEqual([...row.open]);
});

test("the independent Python model agrees with every row",()=>{
 const run=Bun.spawnSync([testPythonV1()!,"-I",join(import.meta.dir,"🐍️.py")],{stdin:Buffer.from(text)});
 expect(JSON.parse(run.stdout.toString())).toEqual(vectors.rows.map(row=>[...row.open]));
});

const changeset={stage:{version:1,id:"s",lane:"agent",title:"",bases:{},deletes:[]},entries:[],bytes:new Map()} as never;
const ask=async(submitted:boolean)=>{
 const base=readLandPolicyV1(),asked:string[]=[],limits={...base,gates:{...base.gates,fleetCircuit:{infrastructureRefusals:1,unsubmittedRefusals:3},remote:{...base.gates.remote,parallel:1,attempts:1}}};
 const port=landRemoteFleetV1("/nowhere",{},{offload:(async(request:Readonly<{file:string}>)=>{asked.push(request.file);return {kind:"local",reason:"infrastructure",detail:"upload",submitted};}) as never},limits);
 return {answer:await port({gate:{kind:"tests",paths:["a","b","c","d"].map(name=>name+".ts")},changeset,language:"en"}),asked:asked.length};
};

test("the fleet port passes on whether a request left this machine and asks on accordingly",async()=>{
 expect(await ask(false)).toMatchObject({asked:3,answer:{kind:"unavailable",reason:"infrastructure",submitted:false}});
 expect(await ask(true)).toMatchObject({asked:1,answer:{kind:"unavailable",reason:"infrastructure",submitted:true}});
});
''')
save();print(len(bases),'files')
