"""🪙️ Builds lent-cargo-books-what-it-needs-stage from live's text. usage: python3 -I lent-cargo-books-stage.py; refuses a text that no longer has the lines it changes."""
import hashlib,json,os
R='/Users/ueli/Documents/semio/';S='/Users/ueli/.local/share/semio/lent-cargo-books-what-it-needs-stage/'
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/';C=B+'🚀️offload/🔬️checkout-test/';T=C+'🧪️tests/🎟️lent-cargo/'
bases,texts={},{}
def edit(path,*changes):
    data=open(R+path,'rb').read();text=data.decode();digest=hashlib.sha256(data).hexdigest()
    for old,new in changes:
        assert text.count(old)==1,(path[-60:],old[:80],text.count(old));text=text.replace(old,new)
    bases[path]=digest;texts[path]=text
    os.makedirs(S+'base',exist_ok=True);open(S+'base/'+digest,'wb').write(data)

edit(C+'👷️worker/🟦️.ts',
 ('prepareSnapshot?:boolean;reserved?:boolean;retainedRust?','prepareSnapshot?:boolean;reserved?:boolean;jobsPaid?:(megabytes:number)=>number;retainedRust?'),
 ('''run.prepareSnapshot?{...run.env,...snapshotPreparationCarryV1(reservation)}:run.env;
''','''run.prepareSnapshot?{...run.env,...snapshotPreparationCarryV1(reservation)}:run.env;

/** 🪙️ The command line a run starts: with `jobsPaid` (the cargo gate) its `--jobs` is at most what the grant of its task pays for, never more than it asked from the free memory of the machine; any other run, and a run without a grant, starts as begun. Pure.
 * @see ../🧪️tests/🎟️lent-cargo/🐍️.py */
export const checkoutRunArgumentsV1=(run:Readonly<{argv:readonly string[];jobsPaid?:(megabytes:number)=>number}>,megabytes:number|undefined):readonly string[]=>{
 if(run.jobsPaid===undefined||megabytes===undefined)return run.argv;
 const paid=run.jobsPaid(megabytes);
 return run.argv.map((word,index)=>run.argv[index-1]==="--jobs"?String(Math.min(Number(word),paid)):word);
};
'''),
 ('''   catch(error){built.dispose();return fail(String((error as Error)?.message??error).slice(0,120));}
''','''   catch(error){built.dispose();return fail(String((error as Error)?.message??error).slice(0,120));}
   const jobsPaid=cargo?(await import("../../../../🦀️rust-change/🟦️.ts")).rustJobsV1:undefined;
'''),
 ('kind:"run",argv:command,cwd:built.directory,nonce:request.nonce,origin:input.replica.origin,env:sealedStoredJobEnvironmentV1(environment,built.directory),\n','kind:"run",argv:command,cwd:built.directory,nonce:request.nonce,origin:input.replica.origin,env:sealedStoredJobEnvironmentV1(environment,built.directory),...jobsPaid===undefined?{}:{reserved:true,jobsPaid},\n'))

edit(B+'👷️worker/🟦️.ts',
 ('import {checkoutRunEnvironmentV1,createCheckoutTestChunkWriterV1}','import {checkoutRunArgumentsV1,checkoutRunEnvironmentV1,createCheckoutTestChunkWriterV1}'),
 ('await execute([...checkoutRun.argv],checkoutRunEnvironmentV1','await execute([...checkoutRunArgumentsV1(checkoutRun,run.reservation?.megabytes)],checkoutRunEnvironmentV1'))

edit(C+'📐️policy/🟦️.ts',
 ('import schema from "../🧬️schema/🔣️.json" with {type:"json"};\n','import schema from "../🧬️schema/🔣️.json" with {type:"json"};\nimport rustRules from "../../../../🦀️rust-change/🔣️.json" with {type:"json"};\n'),
 ('else the declared need (`undefined` leaves the class need to decide). Pure.\n * @see ../🧬️schema/🔣️.json */','else the declared need (`undefined` leaves the class need to decide); a cargo gate never asks less than one compile unit of the Rust gate takes, whatever a run that compiled little has taught. Pure.\n * @see ../🧬️schema/🔣️.json\n * @see ../🧪️tests/🎟️lent-cargo/🐍️.py */'),
 ('''rules:typeof CHECKOUT_TEST_POLICY_V1.measured=CHECKOUT_TEST_POLICY_V1.measured):number|undefined{
 if(learned===undefined||!Number.isFinite(learned)||learned<=0)return declared;
 return Math.min(rules.maximumMegabytes,Math.max(rules.minimumMegabytes,Math.ceil(learned*rules.marginBasisPoints/10000)));
}''','''rules:typeof CHECKOUT_TEST_POLICY_V1.measured=CHECKOUT_TEST_POLICY_V1.measured,klass?:RemoteExecutionNeedClassV1):number|undefined{
 const need=learned===undefined||!Number.isFinite(learned)||learned<=0?declared:Math.min(rules.maximumMegabytes,Math.max(rules.minimumMegabytes,Math.ceil(learned*rules.marginBasisPoints/10000)));
 return klass!=="cargo"||need===undefined?need:Math.max(rustRules.gate.memory.ceilingMegabytes,need);
}

/** 🎓️ Whether the measured peak of an answered gate says what its class needs: a cargo gate that built no crate measured only its own launcher and teaches nothing. Pure.
 * @see ../🧪️tests/🎟️lent-cargo/🐍️.py */
export const checkoutTestTeachesPeakV1=(klass:RemoteExecutionNeedClassV1,result:unknown):boolean=>klass!=="cargo"||((result as {built?:readonly string[]}).built?.length??0)>0;'''))

edit(C+'🔌️client/🟦️.ts',
 ('import {checkoutTestNeedV1,','import {checkoutTestNeedV1,checkoutTestTeachesPeakV1,'),
 ('need=checkoutTestNeedV1(input.needMegabytes,readUnitPeakV1(peaks,peakKey,1));','need=checkoutTestNeedV1(input.needMegabytes,readUnitPeakV1(peaks,peakKey,1),undefined,klass);'),
 ('if(outputs.peakMegabytes!==undefined)writeUnitPeakV1','if(outputs.peakMegabytes!==undefined&&checkoutTestTeachesPeakV1(klass,answer.result))writeUnitPeakV1'))

edit(C+'🧪️tests/🟦️.ts',
 ('''  expect(Number(jobs)).toBeGreaterThanOrEqual(1);
''','''  expect(Number(jobs)).toBeGreaterThanOrEqual(1);
  expect(run.reserved).toBe(true);
  expect(run.jobsPaid!(1536)).toBe(1);
'''))

new={}
new[T+'🔣️.json']=json.dumps({
 "need":[
  {"klass":"cargo","declared":1536,"learned":610,"expected":1536},
  {"klass":"cargo","declared":None,"learned":610,"expected":1536},
  {"klass":"cargo","declared":6144,"learned":610,"expected":1536},
  {"klass":"cargo","declared":1536,"learned":4000,"expected":4600},
  {"klass":"cargo","declared":1536,"learned":None,"expected":1536},
  {"klass":"cargo","declared":None,"learned":None,"expected":None},
  {"klass":"test-file","declared":1400,"learned":610,"expected":702},
  {"klass":"test-file","declared":900,"learned":None,"expected":900},
  {"klass":"typecheck","declared":None,"learned":610,"expected":702},
  {"klass":"typecheck","declared":None,"learned":7000,"expected":8050}],
 "teach":[
  {"name":"a cargo gate that built nothing","klass":"cargo","built":[],"peak":236,"teaches":False},
  {"name":"a cargo gate that built a crate","klass":"cargo","built":["one"],"peak":3000,"teaches":True},
  {"name":"a type check","klass":"typecheck","built":[],"peak":3000,"teaches":True},
  {"name":"a test file","klass":"test-file","built":[],"peak":3000,"teaches":True}],
 "learnedBefore":610,
 "jobs":[{"megabytes":m,"asked":a,"expected":e} for m,a,e in [(512,4,1),(1536,4,1),(3071,4,1),(3072,4,2),(4608,4,3),(6144,4,4),(16384,4,4),(6144,2,2),(1536,1,1),(None,4,4)]],
 "environment":[{"gate":"cargo","granted":True,"sees":True},{"gate":"cargo","granted":False,"sees":False},{"gate":"typecheck","granted":True,"sees":False},{"gate":"tests","granted":True,"sees":False}],
 "grant":{"SEMIO_HOST_CAPACITY_GRANT":"grant-of-the-task"}
},ensure_ascii=False,indent=1)+'\n'
new[T+'🐍️.py']='''"""🪙️ Independent Python oracle of `🔣️.json`: the need a gate asks for, whether its peak teaches, the jobs a grant pays for and whether the command sees the grant. Usage: python3 -I 🐍️.py <checkout test schema> <rust change policy>"""
import json,math,os,sys
F=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json"),encoding="utf8"))
P=json.load(open(sys.argv[1],encoding="utf8"))["policy"]["measured"]
M=json.load(open(sys.argv[2],encoding="utf8"))["gate"]["memory"]

def need(row):
    value=row["declared"]
    if row["learned"]:value=min(P["maximumMegabytes"],max(P["minimumMegabytes"],math.ceil(row["learned"]*P["marginBasisPoints"]/10000)))
    if row["klass"]=="cargo" and value is not None:value=max(value,M["ceilingMegabytes"])
    return value

def teaches(row):
    return row["klass"]!="cargo" or len(row["built"])>0

def jobs(row):
    if row["megabytes"] is None:return row["asked"]
    return min(row["asked"],max(1,min(M["jobsMaximum"],min(M["capMegabytes"],row["megabytes"])//M["ceilingMegabytes"])))

def sees(row):
    return row["gate"]=="cargo" and row["granted"]

print(json.dumps({"need":[need(row) for row in F["need"]],"teach":[teaches(row) for row in F["teach"]],"jobs":[jobs(row) for row in F["jobs"]],"environment":[sees(row) for row in F["environment"]]}))
'''
new[T+'🟦️.ts']='''/** 🎟️ Law: a lent cargo gate runs under the grant of its job, asks at least what one compile unit takes, and a run that built nothing teaches no need.
 * @see ../../👷️worker/🟦️.ts, ../../📐️policy/🟦️.ts, ../../🔌️client/🟦️.ts */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {machinePathV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {rustJobsV1} from "../../../../../🦀️rust-change/🟦️.ts";
import {readUnitPeakV1,writeUnitPeakV1} from "../../../🚦️admission/🟦️.ts";
import type {OffloadSessionV1} from "../../../🟦️.ts";
import {offloadCheckoutTestV1} from "../../🔌️client/🟦️.ts";
import {CHECKOUT_TEST_POLICY_V1,checkoutTestNeedV1,checkoutTestPeakKeyV1} from "../../📐️policy/🟦️.ts";
import {stagedTextDigestV1} from "../../🧾️text/🟦️.ts";
import * as workerModule from "../../👷️worker/🟦️.ts";
import {checkoutRunEnvironmentV1,createCheckoutTestsV1} from "../../👷️worker/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const oracle=()=>{
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"..","..","🧬️schema","🔣️.json"),join(import.meta.dir,"..","..","..","..","..","🦀️rust-change","🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout) as {need:(number|null)[];teach:boolean[];jobs:number[];environment:boolean[]};
};
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),cut={"g1-server":{segment:1,bytes:1}};
const scratch=async(run:(directory:string)=>Promise<void>):Promise<void>=>{const directory=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"lent-cargo-")));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const entries=[{path:"x/a.ts",op:"write" as const,base:sha("old"),after:sha("new")}];

test("a gate asks the learned need, and a cargo gate never less than one compile unit",()=>{
 const want=oracle().need;
 fixture.need.forEach((row,index)=>{
  const got=checkoutTestNeedV1(row.declared??undefined,row.learned??undefined,undefined,row.klass as "cargo")??null;
  expect([row.klass,row.declared,row.learned,got]).toEqual([row.klass,row.declared,row.learned,row.expected]);
  expect(want[index]).toBe(row.expected);
 });
});

test("the peak of an answered gate is learned, except from a cargo gate that built no crate",async()=>{
 const want=oracle().teach;
 for(const [index,row] of fixture.teach.entries())await scratch(async root=>{
  mkdirSync(join(root,".cache/f"),{recursive:true});writeFileSync(join(root,".cache/f/machine.json"),JSON.stringify({version:1,originId:"g1-server",groupId:"g1",storeRoot:join(root,"store")}));
  const klass=row.klass as "cargo"|"typecheck"|"test-file",file=klass==="test-file"?"x/a.ts":"x/gate",peaks=machinePathV1(root,".cache","f",CHECKOUT_TEST_POLICY_V1.measured.directory),key=checkoutTestPeakKeyV1(klass,file);
  writeUnitPeakV1(peaks,key,fixture.learnedBefore,1);
  const overlay=klass==="test-file"?undefined:{value:{entries,gate:{kind:klass,paths:["x/a.ts"]}},bytes:new Map([[sha("new"),new TextEncoder().encode("new")]])};
  const result=klass==="cargo"?{kind:"cargo",exitCode:0,errors:{},built:row.built,tail:""}:klass==="typecheck"?{kind:"typecheck",exitCode:0,tail:""}:{version:1,status:"passed",seconds:0.1,bail:false,counts:{passed:1,failed:0,skipped:0,notRun:0},files:[{file,mode:"plain",table:null,suite:"plain",status:"passed",seconds:0.1,pass:1,fail:0}]};
  const stdout=Buffer.from(JSON.stringify({version:1,origin:"g1-m16",cut,...overlay===undefined?{}:{text:stagedTextDigestV1(overlay.value.entries)},result}));
  const session:OffloadSessionV1={endpoint:"http://x",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined};
  const outcome=await offloadCheckoutTestV1({root,memoRoot:root,environment:{},file,...overlay===undefined?{}:{overlay},budgetSeconds:30,language:"en",ports:{replica:{origin:"g1-server",cut:async()=>cut,ready:async()=>({ready:true,detail:""}),digest:()=>sha("new"),peers:async()=>["g1-m16"]} as never,openSession:async()=>session,ship:(async()=>({digest:{hash:"b".repeat(64),size:1},release:async()=>undefined,repair:async()=>undefined})) as never,execute:(async()=>({kind:"done",actionResult:{},cached:false,origin:"g1-m16"})) as never,read:(async()=>({stdout,stderr:Buffer.alloc(0),exitCode:0,peakMegabytes:row.peak})) as never}});
  expect([row.name,outcome.kind,outcome.kind==="local"?outcome.detail:""]).toEqual([row.name,"done",""]);
  expect([row.name,readUnitPeakV1(peaks,key,1)!==fixture.learnedBefore]).toEqual([row.name,row.teaches]);
  expect(want[index]).toBe(row.teaches);
 });
});

test("the command of a lent cargo gate sees the grant of its job; a type check and a test gate keep their environment",async()=>{
 const want=oracle().environment;
 await scratch(async directory=>{
  const worker=createCheckoutTestsV1({root:"/checkout",replica:{origin:"g1-m06",cut:async()=>cut,ready:async()=>({ready:true,detail:""}),digest:()=>sha("old")},repo:"/bin/repo",environment:{PATH:"/bin"},argv:()=>["/bin/repo","cargo","--","check","--jobs","4","-p","one"],waitMilliseconds:1000,pollMilliseconds:1001,overlay:async()=>({directory,dispose:()=>{}})});
  for(const [index,row] of fixture.environment.entries()){
   const request={version:1,nonce:"0".repeat(32),file:"x/a.ts",fileSha256:sha("new"),overlay:{entries,gate:{kind:row.gate,paths:["x/a.ts"]}},cut,language:"en",budgetSeconds:60};
   const run=await worker.begin(new TextEncoder().encode(JSON.stringify(request)),new AbortController().signal,async()=>new TextEncoder().encode("new"));
   if(run.kind!=="run")throw Error(JSON.stringify(run));
   const seen=checkoutRunEnvironmentV1(run,row.granted?fixture.grant:undefined).SEMIO_HOST_CAPACITY_GRANT===fixture.grant.SEMIO_HOST_CAPACITY_GRANT;
   expect([row.gate,row.granted,seen]).toEqual([row.gate,row.granted,row.sees]);
   expect(want[index]).toBe(row.sees);
   run.dispose();
  }
 });
});

test("a lent cargo gate starts no more jobs than its grant pays for, at least one and never more than it asked",()=>{
 const want=oracle().jobs;
 fixture.jobs.forEach((row,index)=>{
  const argv=["repo","cargo","--","check","--jobs",String(row.asked),"-p","one"];
  expect(workerModule.checkoutRunArgumentsV1({argv,jobsPaid:rustJobsV1},row.megabytes??undefined)).toEqual(["repo","cargo","--","check","--jobs",String(row.expected),"-p","one"]);
  expect(workerModule.checkoutRunArgumentsV1({argv},row.megabytes??undefined)).toEqual(argv);
  expect(want[index]).toBe(row.expected);
 });
});
'''
for path,text in {**texts,**new}.items():
    os.makedirs(os.path.dirname(S+'tree/'+path),exist_ok=True);open(S+'tree/'+path,'w').write(text)
for path in new:
    assert not os.path.exists(R+path),path;bases[path]=None
json.dump({"version":1,"id":"lent-cargo-books-what-it-needs-stage","lane":"agent","title":"A lent cargo gate runs under its grant and books at least one compile unit","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2)
print(len(bases),'files')
