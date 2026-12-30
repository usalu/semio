"""🪆️ Builds `inner-test-under-its-grant-stage`: what runs inside the job of a test or type check gate grows only within that job's grant and is answered at once when it cannot, and the hub reads that as "elsewhere with more". A machine without such a job behaves as before. Sits after `test-jobs-start-no-publication-stage`. Usage: python3 -I inner-test-under-its-grant-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';ID='inner-test-under-its-grant-stage';S=H+ID+'/'
CAP='🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/'
E='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/';C=E+'🚀️offload/🔬️checkout-test/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');bases={}
sha=lambda b:hashlib.sha256(b).hexdigest()
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
FIRST='test-jobs-start-no-publication-stage';SECOND='cargo-jobs-publish-nothing-stage'
def source(p):
    live=open(R+p,'rb').read()
    for stage in (SECOND,FIRST):
        t=H+stage+'/tree/'+p
        if os.path.exists(t) and open(t,'rb').read()!=live:return open(t,'rb').read()
    return live
def edit(p,*pairs):
    b=source(p);bases[p]=sha(b);open(S+'base/'+sha(b),'wb').write(b);t=b.decode()
    for a,c in pairs:assert t.count(a)==1,(p[-60:],t.count(a),a[:90]);t=t.replace(a,c)
    put(p,t)
def new(p,t):bases[p]=None;put(p,t)

W=CAP+'🪆️within/'
new(W+'🔣️.json',json.dumps({"version":1,"environment":"SEMIO_HOST_CAPACITY_WITHIN","marker":"[capacity:outgrown {grant}]","texts":{
"en":"this job holds {held} MB and what runs inside it needs {needed} MB; it never waits behind its own job: run it where it can book {needed} MB",
"de":"dieser Auftrag hält {held} MB und was darin läuft braucht {needed} MB; es wartet nie hinter dem eigenen Auftrag: dort ausführen, wo er {needed} MB buchen kann"}},indent=1,ensure_ascii=False)+'\n')
new(W+'🟦️.ts','''/** 🪆️ The rule of the commands inside a job of another machine: the job names its grant in the environment (`environment` of the rules), and everything that asks the gate from inside it is lent from that grant or grows within it, else is refused at once with both figures. It never queues behind its own job. A process without that variable, or whose grant is not a lent one, is not concerned.
 * @see ./🔣️.json */
import type {HostCapacityPolicyV1,HostGrantV1} from "../📏️decision/🟦️.ts";
import rules from "./🔣️.json" with {type:"json"};

/** 🎚️ The authored names and sentences of the rule. */
export const HOST_WITHIN_V1=rules;

type Outer=Pick<HostGrantV1,"id"|"reservedMegabytes"|"priority"|"lentSinceMs"|"nestedIn"|"label"|"operation">;

/** 🔎️ The grant of the job a process runs inside: the live, whole grant of the lent class its environment names, else none. Pure. */
export function hostWithinOuterV1<Row extends Outer>(environment:Readonly<Record<string,string|undefined>>,ledger:readonly Row[]):Row|undefined{
 const id=environment[rules.environment];
 return id===undefined?undefined:ledger.find(row=>row.id===id&&row.priority==="lent"&&row.lentSinceMs===undefined&&row.nestedIn===undefined);
}

/** 📏️ Why `least` megabytes do not fit the job's grant beside what else runs inside it (`self` is the asking row, when it grows): the values of the refusal `nestedExceedsGrant`, `needed` being what the job's grant would have to be; `undefined` when they fit. Pure.
 * @see ./🧪️tests/🐍️.py */
export function hostWithinShortV1(policy:HostCapacityPolicyV1,facts:Readonly<{operation:string;outer:Outer;ledger:readonly Pick<HostGrantV1,"id"|"reservedMegabytes"|"nestedIn">[];self?:string;least:number}>):Readonly<{operation:string;minimum:number;holders:string;granted:number;free:number;needed:number}>|undefined{
 const {operation,outer,ledger,self,least}=facts,free=Math.max(0,Math.floor(outer.reservedMegabytes*(policy.wait.nestedLeaseBasisPoints??10000)/10000)-ledger.reduce((sum,row)=>sum+(row.nestedIn===outer.id&&row.id!==self?row.reservedMegabytes:0),0));
 return least<=free?undefined:Object.freeze({operation,minimum:least,holders:outer.label??outer.operation,granted:outer.reservedMegabytes,free,needed:outer.reservedMegabytes-free+least});
}

/** 🏷️ The line a refusal of the rule writes, which the worker of the job reads from its output. */
export const hostWithinLineV1=(grant:string,held:number,needed:number):string=>`${rules.marker.replace("{grant}",grant)} held=${held} needed=${needed}`;

/** 👂️ What the output of a job says it outgrew its grant `grant` by, `undefined` when it says nothing of that grant. Pure. */
export function hostWithinOutgrownV1(text:string,grant:string):Readonly<{held:number;needed:number}>|undefined{
 const marker=rules.marker.replace("{grant}",grant),at=text.lastIndexOf(marker),found=at<0?null:/^ held=(\\d+) needed=(\\d+)/u.exec(text.slice(at+marker.length));
 return found===null?undefined:{held:Number(found[1]),needed:Number(found[2])};
}

/** 🗣️ The sentence of the job's refusal in `language`. */
export const hostWithinTextV1=(language:"en"|"de",held:number,needed:number):string=>rules.texts[language].replaceAll("{held}",String(held)).replaceAll("{needed}",String(needed));

/** 📭️ The refusal a holder left in the upgrade request of its grant, `undefined` for a plain request. Pure. */
export function hostWithinRefusedV1(text:string):NonNullable<ReturnType<typeof hostWithinShortV1>>|undefined{
 try{return (JSON.parse(text) as {refused?:NonNullable<ReturnType<typeof hostWithinShortV1>>}).refused;}catch{return undefined;}
}
''')

G=CAP+'🎫️gate/🟦️.ts'
edit(G,
('import type {HostReasonV1} from "../📏️decision/🟦️.ts";\n','import type {HostReasonV1} from "../📏️decision/🟦️.ts";\nimport {HOST_WITHIN_V1,hostWithinLineV1,hostWithinOuterV1,hostWithinRefusedV1,hostWithinShortV1} from "../🪆️within/🟦️.ts";\n'),
('''     if(stall.kind==="preempt"&&mine.verdict==="wait"){''','''     const outer=request.exclusiveKey===undefined&&policy.wait.nestedLeaseBasisPoints!==undefined?hostWithinOuterV1(environment,ledger):undefined,within=outer===undefined?undefined:hostNestedLeaseV1(policy,{request,ancestors:[outer],ledger});
     if(outer!==undefined){
      if(within===undefined){
       const short=hostWithinShortV1(policy,{operation:request.operation,outer,ledger,least:request.minimumMegabytes??request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes})!;
       write(hostWithinLineV1(outer.id,short.granted,short.needed));throw hostCapacityErrorV1("nestedExceedsGrant",short,environment);
      }
      mine=Object.freeze({id:request.id,verdict:"admit",jobs:within.jobs,reservedMegabytes:within.megabytes,reason:"fits"});
     }
     if(stall.kind==="preempt"&&mine.verdict==="wait"){'''),
('     nested=undefined;\n','     nested=within;\n'),
(''' const watcher=quiet?schedule.every(()=>{''',''' const growWithinV1=():boolean=>{
  if(state.nestedIn===undefined||state.nestedIn!==environment[HOST_WITHIN_V1.environment])return false;
  if(!takeLock(directory,now(),policy,pid))return true;
  try{
   const rows=readGrants(directory,now(),policy),outer=hostWithinOuterV1(environment,rows);
   if(outer===undefined)return false;
   const wanted=full!.fixedMegabytes+full!.preferredJobs*full!.perJobMegabytes,short=hostWithinShortV1(policy,{operation:full!.operation,outer,ledger:rows,self:state.id,least:wanted});
   if(short===undefined){const{quiet:_,...rest}=state,at=now();publish({...rest,jobs:full!.preferredJobs,cpu:full!.preferredJobs*full!.cpuPerJob,reservedMegabytes:wanted,resumedAtMs:at,upgradedAtMs:at});}
   else if(hostWithinRefusedV1(existsSync(upgradeFile)?readFileSync(upgradeFile,"utf8"):"")===undefined){(options.write??(line=>process.stderr.write(line+"\\n")))(hostWithinLineV1(outer.id,short.granted,short.needed));writeJson(upgradeFile,{refused:short});}
   return true;
  }finally{releaseLock(directory,pid);}
 };
 const watcher=quiet?schedule.every(()=>{'''),
('''  attempted=now();upgrading=true;
  if(state.lentSinceMs!==undefined)''','''  attempted=now();upgrading=true;
  if(growWithinV1()){upgrading=false;return;}
  if(state.lentSinceMs!==undefined)'''),
('if(growing||upgrading||rebuilding||stopped||!holding||state.quiet===true||state.lentSinceMs!==undefined||state.jobs>=full!.preferredJobs)return;','if(growing||upgrading||rebuilding||stopped||!holding||state.quiet===true||state.lentSinceMs!==undefined||state.jobs>=full!.preferredJobs||state.nestedIn!==undefined&&state.nestedIn===environment[HOST_WITHIN_V1.environment])return;'))

U=CAP+'🔼️upgrade/🟦️.ts'
edit(U,
('import {requireHostGrantV1} from "../🧗️ladder/🟦️.ts";\n','import {requireHostGrantV1} from "../🧗️ladder/🟦️.ts";\nimport {hostWithinRefusedV1} from "../🪆️within/🟦️.ts";\n'),
('settleHostGrowthV1,type HostCapacityPolicyV1,','settleHostGrowthV1,resolveHostCapacityLanguageV1,type HostCapacityPolicyV1,'),
('''   if(!current)return "absent";
   if(current.quiet!==true)return settle(key,"upgraded");''','''   if(!current)return "absent";
   const short=hostWithinRefusedV1(existsSync(request)?readFileSync(request,"utf8"):"");
   if(short!==undefined)throw hostCapacityRefusalV1(resolveHostCapacityLanguageV1(environment),"nestedExceedsGrant",short);
   if(current.quiet!==true)return settle(key,"upgraded");'''))

K=C+'👷️worker/🟦️.ts'
SEVEN='../../../../../../../../../'
edit(K,
('prepareSnapshot?:boolean;reserved?:boolean;retainedRust?:','prepareSnapshot?:boolean;reserved?:boolean;within?:boolean;retainedRust?:'),
('export const checkoutRunEnvironmentV1=(run:Readonly<{env:Readonly<Record<string,string>>;prepareSnapshot?:boolean;reserved?:boolean}>,reservation:Readonly<Record<string,string>>|undefined):Readonly<Record<string,string>>=>reservation===undefined?run.env:run.reserved?',
 'export const checkoutRunEnvironmentV1=(run:Readonly<{env:Readonly<Record<string,string>>;prepareSnapshot?:boolean;reserved?:boolean;within?:boolean}>,reservation:Readonly<Record<string,string>>|undefined):Readonly<Record<string,string>>=>reservation===undefined?run.env:run.within?{...run.env,[HOST_WITHIN_V1.environment]:reservation.SEMIO_HOST_CAPACITY_GRANT!}:run.reserved?'),
('a run that prepares a snapshot carries it to that phase only.','a run that prepares a snapshot carries it to that phase only; a run `within` (a test or type check) is told the grant of its task, inside which everything it starts stays.'),
('kind:"run",argv:command,cwd:built.directory,nonce:request.nonce,origin:input.replica.origin,','kind:"run",argv:command,cwd:built.directory,nonce:request.nonce,origin:input.replica.origin,...cargo?{}:{within:true},'),
('[input.repo,"test-file","--json","--",request.file],cwd:input.root,nonce:request.nonce,origin:input.replica.origin,','[input.repo,"test-file","--json","--",request.file],cwd:input.root,nonce:request.nonce,origin:input.replica.origin,within:true,'))
t=open(S+'tree/'+K,encoding='utf8').read();first=t.index('\nimport ')+1
put(K,t[:first]+'import {HOST_WITHIN_V1} from "'+SEVEN+'🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪆️within/🟦️.ts";\n'+t[first:])

edit(E+'👷️worker/🟦️.ts',
('import {checkoutRunEnvironmentV1,','import {hostWithinOutgrownV1,hostWithinTextV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪆️within/🟦️.ts";\nimport {checkoutRunEnvironmentV1,'),
('''  if(collected.timedOut)return fail(4,`Action exceeded its timeout of ${run.timeoutSeconds}s`);
''','''  if(collected.timedOut)return fail(4,`Action exceeded its timeout of ${run.timeoutSeconds}s`);
  const short=checkoutRun?.within===true&&run.reservation!==undefined&&collected.exitCode!==0?hostWithinOutgrownV1(new TextDecoder().decode(collected.stderr),run.reservation.id):undefined;
  if(short!==undefined)return {outcome:"refused",status:{code:8,message:`${hostWithinTextV1("en",short.held,short.needed)} / ${hostWithinTextV1("de",short.held,short.needed)}`},actionResult:null,refusal:"memory",refusalMegabytes:{measured:short.held,needed:short.needed}};
'''))

D=W+'🧪️tests/'
row=lambda id,mb,priority="lent",**more:{"id":id,"reservedMegabytes":mb,"priority":priority,"operation":"remote-execution","label":"fleet:test-file",**more}
new(D+'🔣️.json',json.dumps({
"outer":[
 {"name":"the job's grant","environment":{"SEMIO_HOST_CAPACITY_WITHIN":"outer"},"ledger":[row("other",2048),row("outer",1536)],"expected":"outer"},
 {"name":"a person's machine: no variable, a lent grant beside","environment":{},"ledger":[row("outer",1536)],"expected":None},
 {"name":"the named grant is not lent","environment":{"SEMIO_HOST_CAPACITY_WITHIN":"outer"},"ledger":[row("outer",1536,"batch")],"expected":None},
 {"name":"the job ended","environment":{"SEMIO_HOST_CAPACITY_WITHIN":"outer"},"ledger":[row("other",2048)],"expected":None}],
"short":[
 {"name":"the measured case: 2048 inside 1536","granted":1536,"others":[],"least":2048,"expected":{"free":1536,"needed":2048}},
 {"name":"fits","granted":2048,"others":[],"least":2048,"expected":None},
 {"name":"beside what already runs inside","granted":1536,"others":[303],"least":1400,"expected":{"free":1233,"needed":1703}},
 {"name":"the small check","granted":1536,"others":[],"least":303,"expected":None}],
"output":[
 {"text":"noise\\n[capacity:outgrown outer] held=1536 needed=2048\\nmore","grant":"outer","expected":{"held":1536,"needed":2048}},
 {"text":"[capacity:outgrown other] held=1536 needed=2048","grant":"outer","expected":None},
 {"text":"all good","grant":"outer","expected":None}]},indent=1,ensure_ascii=False)+'\n')
new(D+'🐍️.py','''"""🪆️ Independent Python oracle of `🔣️.json`: which grant a process runs inside, what does not fit it and what the output of a job says it outgrew. Usage: python3 -I 🐍️.py <rules>"""
import json,os,re,sys
F=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json"),encoding="utf8"))
R=json.load(open(sys.argv[1],encoding="utf8"))

def outer(case):
    wanted=case["environment"].get(R["environment"])
    return next((row["id"] for row in case["ledger"] if row["id"]==wanted and row["priority"]=="lent"),None)

def short(case):
    free=max(0,case["granted"]-sum(case["others"]))
    return None if case["least"]<=free else {"free":free,"needed":case["granted"]-free+case["least"]}

def said(case):
    found=re.findall(re.escape(R["marker"].replace("{grant}",case["grant"]))+r" held=(\\d+) needed=(\\d+)",case["text"])
    return {"held":int(found[-1][0]),"needed":int(found[-1][1])} if found else None

print(json.dumps({"outer":[outer(case) for case in F["outer"]],"short":[short(case) for case in F["short"]],"output":[said(case) for case in F["output"]]}))
''')
new(D+'🟦️.ts','''import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostCapacityOptionsV1,type HostRequestV1,type HostSampleV1} from "../../🟦️.ts";
import {requestHostCapacityUpgradeV1} from "../../🔼️upgrade/🟦️.ts";
import {HOST_WITHIN_V1 as W,hostWithinLineV1,hostWithinOuterV1,hostWithinOutgrownV1,hostWithinShortV1} from "../🟦️.ts";
import decisionFixture from "../../🧪️tests/🧫️fixtures/🔣️.json";
import fixture from "./🔣️.json";

const policy=readHostCapacityPolicyV1({...decisionFixture.policy,wait:{...decisionFixture.policy.wait,nestedLeaseBasisPoints:10000,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0,lockStaleMilliseconds:2000,staleMilliseconds:60000}});
const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const scratch=()=>{const root=mkdtempSync(join(tmpdir(),"within-"));roots.push(root);return root;};
const host=():HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:16384,availableMegabytes:16000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null});
const control=()=>({signal:AbortSignal.timeout(8000),remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined});
const request=(megabytes:number,label:string,priority:HostRequestV1["priority"]="batch"):HostRequestV1=>({id:newHostCapacityIdV1(),operation:"command",priority,minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,minimumMegabytes:megabytes,label});
const options=(directory:string,asked:HostRequestV1,over:Partial<HostCapacityOptionsV1>={}):HostCapacityOptionsV1=>({directory,policy,request:asked,control:control(),environment:{LANG:"en_US.UTF-8"},write:()=>undefined,sample:async()=>({host:host(),swappedOutMegabytes:0}),...over});
const inside=(directory:string,grant:string)=>({LANG:"en_US.UTF-8",[W.environment]:grant,SEMIO_HOST_CAPACITY_DIRECTORY:directory});

test("the rule decides as the independent oracle says",()=>{
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"..","🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const want=JSON.parse(run.stdout) as {outer:(string|null)[];short:({free:number;needed:number}|null)[];output:({held:number;needed:number}|null)[]};
 fixture.outer.forEach((row,index)=>{const got=hostWithinOuterV1(row.environment as Readonly<Record<string,string|undefined>>,row.ledger as never) as {id:string}|undefined;expect({name:row.name,id:got?.id??null}).toEqual({name:row.name,id:row.expected});expect(want.outer[index]).toBe(row.expected);});
 fixture.short.forEach((row,index)=>{
  const outer={id:"outer",reservedMegabytes:row.granted,operation:"remote-execution"} as never,got=hostWithinShortV1(policy,{operation:"command",outer,ledger:row.others.map((megabytes,at)=>({id:"n"+at,reservedMegabytes:megabytes,nestedIn:"outer"})),least:row.least});
  expect({name:row.name,short:got===undefined?null:{free:got.free,needed:got.needed}}).toEqual({name:row.name,short:row.expected});expect(want.short[index]).toEqual(row.expected);
 });
 fixture.output.forEach((row,index)=>{expect(hostWithinOutgrownV1(row.text,row.grant)??null).toEqual(row.expected);expect(want.output[index]).toEqual(row.expected);});
 expect(hostWithinOutgrownV1(hostWithinLineV1("g",1,2),"g")).toEqual({held:1,needed:2});
});

test("a command inside a job that asks more than the job holds is refused at once with both figures, never queued",async()=>{
 const directory=scratch(),outer=request(1536,"fleet:test-file","lent"),lines:string[]=[],started=Date.now();
 await withHostCapacityV1(options(directory,outer),async()=>{
  await expect(withHostCapacityV1(options(directory,request(2048,"inner"),{environment:inside(directory,outer.id),write:line=>lines.push(line)}),async()=>undefined)).rejects.toThrow(/2048 MB.*holds 1536 MB/su);
 });
 expect(Date.now()-started).toBeLessThan(5000);
 expect(hostWithinOutgrownV1(lines.join("\\n"),outer.id)).toEqual({held:1536,needed:2048});
});

test("a quiet command inside a job grows within it, and past it the one who asks to grow is told no at once",async()=>{
 for(const [granted,fits] of [[2048,true],[1536,false]] as const){
  const directory=scratch(),outer=request(granted,"fleet:test-file","lent"),quiet={...request(303,"tooling freshness check"),quiet:true},full={...request(2048,"tooling publication"),id:quiet.id};
  await withHostCapacityV1(options(directory,outer),async()=>{
   await withHostCapacityV1(options(directory,quiet,{upgrade:full,environment:inside(directory,outer.id)}),async handle=>{
    const grown=requestHostCapacityUpgradeV1({...handle.environment,...inside(directory,outer.id)},control());
    if(fits)await expect(grown).resolves.toBe("upgraded");else await expect(grown).rejects.toThrow(/2048 MB.*holds 1536 MB/su);
   });
  });
 }
});

test("without the variable of a job the same request is admitted from the machine as before",async()=>{
 const directory=scratch(),outer=request(1536,"fleet:test-file","lent"),lines:string[]=[];
 await withHostCapacityV1(options(directory,outer),async()=>{
  await withHostCapacityV1(options(directory,request(2048,"own"),{write:line=>lines.push(line)}),async handle=>{expect(handle.reservedMegabytes).toBe(2048);});
 });
 expect(lines.join("\\n")).not.toContain("outgrown");
});
''')
json.dump({"version":1,"id":ID,"lane":"agent","title":"What runs inside a test job stays inside its grant","after":[FIRST,SECOND],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
