import assert from "node:assert/strict";
import {existsSync,readdirSync,readFileSync,renameSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {spawn,spawnSync} from "node:child_process";
import {setTimeout as delay} from "node:timers/promises";
import {createGrantGrowthPortV1,withRootCommandCapacityV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";
import {parentCompilerMemoryAllowanceBytesV1,startAdmissionBrokerV1,type UnitObservationV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";

const [wrapper,compiler,work,language,mode]=process.argv.slice(2) as [string,string,string,"en"|"de","compile"|"revoke"];
const directory=process.env.SEMIO_HOST_CAPACITY_DIRECTORY!,id=process.env.SEMIO_HOST_CAPACITY_GRANT!;
const mib=1048576,parentAllowance=parentCompilerMemoryAllowanceBytesV1(process.env);
const rows=()=>readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json")).map(name=>JSON.parse(readFileSync(join(directory,"grants",name),"utf8")));
async function until<T>(check:()=>T|undefined):Promise<T>{
 const deadline=Date.now()+15000;
 while(Date.now()<deadline){
  const value=check();
  if(value!==undefined)return value;
  await delay(10);
 }
 throw Error("No settlement within fifteen seconds");
}
await withRootCommandCapacityV1("root:dev hub",async(_initial,pending)=>{
const admitted=await pending;
assert.equal(admitted.SEMIO_HOST_CAPACITY_GRANT,id);
const parent=rows().find(row=>row.id===id);
assert.equal(parent?.rebuildScopeMode,"fixed-retained");
assert.equal(parent.rebuildScope,id);
assert.equal(parentAllowance,768*mib);
writeFileSync(join(work,"issued.tmp"),JSON.stringify({id,plan:admitted.SEMIO_HOST_CAPACITY_PLAN}));
renameSync(join(work,"issued.tmp"),join(work,"issued.json"));
await until(()=>existsSync(join(work,"sibling-checked"))?true:undefined);
const childEnv:NodeJS.ProcessEnv={...process.env,...admitted,SEMIO_HOST_CAPACITY_PHASE_MARKS:"off"};
const port=createGrantGrowthPortV1({environment:childEnv});
const ask={unit:"forged",extraMegabytes:16,waitMilliseconds:3000,signal:new AbortController().signal,write:()=>{}};
const forgedPlan=JSON.parse(childEnv.SEMIO_HOST_CAPACITY_PLAN!);
for(const plan of [undefined,JSON.stringify({...forgedPlan,memoryMegabytes:767})]){
 const untrusted=createGrantGrowthPortV1({environment:{...childEnv,SEMIO_HOST_CAPACITY_PLAN:plan}});
 await assert.rejects(untrusted.acquire(ask));
 assert.deepEqual(rows().map(row=>row.id),[id]);
}
const covered=await port.acquire({...ask,recalculate:()=>0});
assert.ok(covered.granted);
try{
 assert.equal(covered.megabytes,0);
 assert.deepEqual(rows().map(row=>row.id),[id]);
}finally{covered.release();}
const key="fixture@scope_witness|host|release|bin";
const forecastRows:UnitObservationV1[]=mode==="revoke"?[1,2].map(lines=>({v:1,key,lines,peakRssBytes:896*mib,outputBytes:0,wallMs:1000,cpuMs:1,remainingMs:0,atMs:lines})):[];
const history=new Map<string,readonly UnitObservationV1[]>([[key,forecastRows]]);
const growth={...port,local:()=>({origin:"local",totalMegabytes:8192,floorMegabytes:2048,interactiveReserveMegabytes:0,budgetBasisPoints:10000}),fleet:()=>undefined};
let child:ReturnType<typeof spawn>|undefined,settled:Promise<number|null>|undefined;
let paidId:string|undefined,pids:number[]|undefined,revoked=false;
const broker=await startAdmissionBrokerV1({physicalBytes:8*1024*mib,totalBytes:8*1024*mib,reserveBytes:0,parentMemoryAllowanceBytes:parentAllowance,
 growth,history,strictFinals:true,available:()=>7*1024*mib,warden:()=>"calm",cancels:()=>[],
 log:line=>process.stderr.write(line+"\n"),
 onGrowthRevoked:async(reason)=>{
  assert.equal(mode,"revoke");
  assert.equal((reason as Error).cause,"interrupted");
  assert.ok(child?.pid&&settled&&pids&&paidId);
  for(const pid of pids)process.kill(pid,0);
  assert.deepEqual(rows().map(row=>row.id).sort(),[id,paidId].sort());
  await delay(150);
  for(const pid of pids)process.kill(pid,0);
  assert.deepEqual(rows().map(row=>row.id).sort(),[id,paidId].sort());
  revoked=true;
  child.kill("SIGTERM");
  await settled;
 },
});
broker.registerPass({id:"scoped-witness",profile:"release",target:"host"});
try{
 child=spawn(wrapper,[compiler,"--crate-name","scope_witness","--crate-type","bin","--emit","link","--out-dir",work,join(work,"unit.rs")],{
  cwd:work,env:{...childEnv,SEMIO_BUILD_BROKER:broker.endpoint,SEMIO_BUILD_PASS:"scoped-witness",CARGO_PRIMARY_PACKAGE:"1",CARGO_PKG_NAME:"fixture"},
  stdio:["ignore","ignore","inherit"],
 });
 settled=new Promise((resolve,reject)=>{child!.once("error",reject);child!.once("close",resolve);});
 const supplement=await until(()=>rows().find(row=>row.operation==="cargo-growth"));
 paidId=supplement.id;
 assert.equal(supplement.label,"unit-growth:"+id);
 assert.equal(rows().find(row=>row.id===id)?.reservedMegabytes,768);
 assert.ok(supplement.reservedMegabytes>0);
 const program=join(work,process.platform==="win32"?"scope_witness.exe":"scope_witness");
 let output:string|null=null;
 if(mode==="revoke"){
  pids=await until(()=>existsSync(join(work,"pids.json"))?JSON.parse(readFileSync(join(work,"pids.json"),"utf8")):undefined);
  assert.ok(pids);
  const probe="import ctypes,sys; p=ctypes.CDLL('/usr/lib/libproc.dylib'); b=ctypes.create_string_buffer(4096); p.proc_pidpath(int(sys.argv[1]),b,len(b)); print(b.value.decode())";
  await until(()=>spawnSync(process.env.SCOPED_PROOF_PYTHON!,["-c",probe,String(pids![0])],{encoding:"utf8"}).stdout.trim()===process.env.SCOPED_PROOF_RUSTC?true:undefined);
  process.kill(supplement.pid,"SIGINT");
  assert.equal(await settled,143);
  assert.ok(revoked);
  for(const pid of pids){
   assert.throws(()=>process.kill(pid,0),(error:unknown)=>(error as NodeJS.ErrnoException).code==="ESRCH");
  }
  assert.ok(!existsSync(program));
 }else{
  await until(()=>existsSync(join(work,"compiler.pid"))?true:undefined);
  await delay(100);
  assert.ok(rows().some(row=>row.id===supplement.id));
  writeFileSync(join(work,"continue"),"");
  assert.equal(await settled,0);
  assert.ok(existsSync(program));
  output=program;
 }
 assert.ok(!readdirSync(join(directory,"grants")).some(path=>path.includes(".rebuild.")));
 await until(()=>rows().length===1?true:undefined);
 assert.equal(rows()[0]?.id,id);
 assert.equal(readdirSync(join(directory,"queue")).length,0);
 console.log(JSON.stringify({version:1,language,parent:id,scope:parent.rebuildScope,scopeMode:parent.rebuildScopeMode,
  parentAllowanceMiB:parentAllowance!/mib,paidMiB:supplement.reservedMegabytes,compiler:readFileSync(join(work,"compiler.pid"),"utf8"),
  mode,output,revoked,reaped:pids??[],settled:true,legacyPins:0}));
}finally{
 if(child?.exitCode===null){child.kill("SIGTERM");if(settled)await settled;}
 await broker.close();
}
},{environment:process.env,directory,background:true,retainReservation:true});
