/** 🪆️ Compiler admission consumes only the original parent memory grant. */
import {hermeticScratchRootV1} from "../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createConnection} from "node:net";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {uptime} from "node:os";
import {join} from "node:path";
import {ADMISSION_POLICY_V1,parentCompilerMemoryAllowanceBytesV1,startAdmissionBrokerV1,unitKeyV1,type AdmitRequestV1,type CachedRequestV1,type UnitObservationV1} from "../../🟦️.ts";
import {ownProcessIdentityV1} from "../../../../../🔖️identity/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import requests from "../🧫️fixtures/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import resume from "./🔣️resume.json" with {type:"json"};
import {awaitArtifactParentCompilerMemoryV1} from "../../🏗️artifact/🟦️.ts";
import {hostUpgradePathV1} from "../../../../../🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";

const MiB=1<<20,base=requests.requests.valid[0]! as unknown as AdmitRequestV1,pass={id:"wasm-release-00",profile:"release",target:"host"};

test("artifact compiler waits for a verified lent or quiet parent",async()=>{
 const root=mkdtempSync(join(hermeticScratchRootV1("parent"),"parent-resume-"));
 using db=new Database(":memory:");
 const id="native_parent_001",reservedMegabytes=2048,identity=ownProcessIdentityV1();
 const waitOracle=db.query("select (?1='matching' and ?2='lent') as waits, case when ?1!='matching' then 0 when ?2='lent' and ?3='cancelled' then null when ?2='live' or (?2 in ('lent','quiet') and ?3='live') then ?4 else 0 end as allowance");
 try{
  for(const [index,row] of resume.entries()){
   const directory=join(root,String(index)),grants=join(directory,"grants"),file=join(grants,id+".json");
   mkdirSync(grants,{recursive:true});
   const write=(state:string)=>{
    if(state==="missing"){rmSync(file,{force:true});return;}
    const now=Date.now();
    writeFileSync(file,JSON.stringify({id,operation:"run",jobs:2,cpu:2,reservedMegabytes,admittedAtMs:now,observedMegabytes:null,pid:identity.pid,startMs:identity.startMs,bootAtMs:Math.round((now-uptime()*1000)/1000)*1000,...state==="lent"?{lentSinceMs:now}:state==="quiet"?{quiet:true}:{}}));
   };
   write(row.state);
   const environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_HOST_CAPACITY_GRANT:row.claim==="matching"?id:"native_parent_002",SEMIO_HOST_CAPACITY_PLAN:JSON.stringify({version:1,id,jobs:2,cpu:2,memoryMegabytes:reservedMegabytes,fixedMegabytes:256,floorMegabytes:2048})};
   let waits=0;
   const owner=new AbortController(),reason=Error("Parent wait cancelled"),control={signal:owner.signal,remainingMilliseconds:()=>2000,publish:()=>undefined,yieldContinuation:async()=>undefined};
   const expected=waitOracle.get(row.claim,row.state,row.next,reservedMegabytes) as {waits:number;allowance:number|null};
   expect(expected).toEqual({waits:row.expectedWaits,allowance:row.expectedMiB});
   const result=awaitArtifactParentCompilerMemoryV1(environment,control,async()=>{waits++;if(row.next==="cancelled")owner.abort(reason);else write(row.next);});
   if(row.state==="quiet"){
    expect(JSON.parse(readFileSync(hostUpgradePathV1(directory,id),"utf8"))).toMatchObject({pid:process.pid});
    write(row.next);
   }
   if(expected.allowance===null)await expect(result).rejects.toBe(reason);
   else expect(await result).toBe(expected.allowance*MiB);
   expect(waits).toBe(expected.waits);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});
const unit=(crate:string):AdmitRequestV1=>({...base,crate,package:crate,crateTypes:["lib"],target:"host",externs:[],pid:1});
const history=(units:Readonly<Record<string,number>>)=>new Map<string,readonly UnitObservationV1[]>(Object.entries(units).map(([crate,peak])=>{
 const key=unitKeyV1(unit(crate),pass.profile);
 return [key,[{v:1,key,peakRssBytes:peak*MiB,peakChargedBytes:peak*MiB,pressured:false,outputBytes:0,wallMs:1000,cpuMs:1000,remainingMs:0,atMs:1,lines:0}]];
}));
const connect=(endpoint:string,request:CachedRequestV1|Omit<AdmitRequestV1,"op">&{op:"admit"|"probe"})=>{
 const socket=createConnection(endpoint),queue:Record<string,unknown>[]=[],readers:((reply:Record<string,unknown>)=>void)[]=[];
 let partial="";
 socket.setTimeout(2000);
 socket.on("timeout",()=>socket.destroy(new Error("Admission reply timed out")));
 socket.on("error",()=>undefined);
 socket.on("connect",()=>socket.write(JSON.stringify(request)+"\n"));
 socket.on("data",chunk=>{partial+=chunk;let next:number;while((next=partial.indexOf("\n"))>=0){const reply=JSON.parse(partial.slice(0,next));partial=partial.slice(next+1);const reader=readers.shift();if(reader)reader(reply);else queue.push(reply);}});
 return {socket,next:()=>queue.length?Promise.resolve(queue.shift()!):new Promise<Record<string,unknown>>((accept,reject)=>{readers.push(accept);socket.once("error",reject);})};
};

test("live parent reservation is authoritative in the actual inherited environment",()=>{
 const directory=mkdtempSync(join(hermeticScratchRootV1("parent"),"parent-runtime-")),id="native_parent_001",db=new Database(":memory:");
 try {
  for(const [index,row] of fixture.ledgers.entries()){
   const scope=join(directory,String(index));mkdirSync(join(scope,"grants"),{recursive:true});
   const environment:Record<string,string>={SEMIO_HOST_CAPACITY_DIRECTORY:scope};
   if(row.carriedMiB!==null)environment.SEMIO_HOST_CAPACITY_PLAN=JSON.stringify({version:1,id,jobs:4,cpu:4,memoryMegabytes:row.carriedMiB,fixedMegabytes:256,floorMegabytes:2048});
   if(row.claim!=="none")environment.SEMIO_HOST_CAPACITY_GRANT=row.claim==="matching"?id:"native_parent_002";
   if(row.reservedMiB!==null)writeFileSync(join(scope,"grants",id+".json"),JSON.stringify({id,operation:"run",jobs:2,cpu:2,reservedMegabytes:row.reservedMiB,admittedAtMs:Date.now(),observedMegabytes:null,pid:process.pid,startMs:ownProcessIdentityV1().startMs,bootAtMs:Math.round((Date.now()-uptime()*1000)/1000)*1000,...row.state==="quiet"?{quiet:true}:row.state==="lent"?{lentSinceMs:Date.now()}:{} }));
   const oracle=db.query("select case when ?1='none' then null when ?1='matching' and ?2='live' then ?3 else 0 end as allowance").get(row.claim,row.state,row.reservedMiB) as {allowance:number|null};
   expect(oracle.allowance,row.name).toBe(row.expectedMiB);
   expect(parentCompilerMemoryAllowanceBytesV1(environment),row.name).toBe(oracle.allowance===null?undefined:oracle.allowance*MiB);
  }
 }finally{db.close();rmSync(directory,{recursive:true,force:true});}
});

test("broker refuses permanently oversized local work before the first waiter or remote fallback",async()=>{
 const db=new Database(":memory:"),validate=new Ajv({strict:true}).compile(schema.definitions.RefusalV1);
 try{for(const row of fixture.broker){
  const parent=row.parentMiB===null?undefined:row.parentMiB*MiB,expected=db.query("select case when ?1 is not null and (?2*1048576*23+19)/20>?1 then 'refused' else 'admitted' end as verdict").get(parent??null,row.peakMiB) as {verdict:string};
  expect(expected.verdict,row.name).toBe(row.expected);
  let clock=1_000_000;
  const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,history:history({first:row.peakMiB}),parentMemoryAllowanceBytes:parent,now:()=>clock,available:()=>row.availableMiB===null?undefined:row.availableMiB*MiB,warden:()=>"calm",cancels:()=>[]});
  broker.registerPass(pass);
  const probe=connect(broker.endpoint,{...unit("first"),op:"probe"});
  const client=connect(broker.endpoint,unit("first"));
  try{
   expect(await probe.next(),row.name).toMatchObject({op:"headroom",wait:row.expected==="refused"||row.wait});
   const first=await client.next();
   if(row.expected==="refused"){
    expect(validate(first),row.name).toBe(true);
    expect(first,row.name).toMatchObject({op:"refused",reason:"parent-memory",allowanceBytes:parent});
    clock+=ADMISSION_POLICY_V1.available.waitMilliseconds;
    broker.observe({nonRustcBytes:0,swapOutBytesPerSecond:null});
    expect(broker.stats(),row.name).toMatchObject({running:0,waiting:0});
   }else if(row.wait){
    expect(first,row.name).toMatchObject({op:"verdict",admitted:false});
    clock+=ADMISSION_POLICY_V1.available.waitMilliseconds;
    broker.observe({nonRustcBytes:0,swapOutBytesPerSecond:null});
    expect(await client.next(),row.name).toMatchObject({op:"verdict",admitted:true});
   }else expect(first,row.name).toMatchObject({op:"verdict",admitted:true});
  }finally{client.socket.destroy();probe.socket.destroy();await broker.close();}
 }}finally{db.close();}
});

test("parent room accounts for driver overhead and other live compilers",async()=>{
 const row=fixture.overhead,oracle=new Database(":memory:");
 try{
  expect(oracle.query("select ?1*20-?2*20 < ?3*23 overhead, ?1*20 < (?3+?4)*23 concurrency").get(row.parentMiB,row.nonCompilerMiB,row.peakMiB,row.secondPeakMiB)).toEqual({overhead:1,concurrency:1});
 }finally{oracle.close();}
 let clock=1_000_000;
 const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,history:history({first:row.peakMiB,second:row.secondPeakMiB}),parentMemoryAllowanceBytes:row.parentMiB*MiB,now:()=>clock,available:()=>undefined,warden:()=>"calm",cancels:()=>[]});
 broker.registerPass(pass);
 broker.observe({nonRustcBytes:row.nonCompilerMiB*MiB,swapOutBytesPerSecond:null});
 const first=connect(broker.endpoint,unit("first"));
 let second:ReturnType<typeof connect>|undefined;
 try{
  expect(await first.next()).toMatchObject({op:"verdict",admitted:false});
  expect(broker.runningSchedulerPids()).toEqual([]);
  clock+=ADMISSION_POLICY_V1.nonRustcWindowMs+1;
  broker.observe({nonRustcBytes:0,swapOutBytesPerSecond:null});
  expect(await first.next()).toMatchObject({op:"verdict",admitted:true});
  second=connect(broker.endpoint,{...unit("second"),pid:2});
  expect(await second.next()).toMatchObject({op:"verdict",admitted:false});
  expect(broker.runningSchedulerPids()).toEqual([1]);
  first.socket.destroy();
  expect(await second.next()).toMatchObject({op:"verdict",admitted:true});
  expect(broker.runningSchedulerPids()).toEqual([2]);
 }finally{first.socket.destroy();second?.socket.destroy();await broker.close();}
});

test("a measured serial Draw-size final runs at once in a fully paid parent whatever the host room is, and in an underpaid one after the stall bound",async()=>{
 const row=fixture.drawFinal,db=new Database(":memory:");
 try{
  expect(db.query("select 23*?1+20*?2>20*?3 as underpaid, 23*?1+20*?2<=20*?4 as paid, 23*?1>20*(?5-2457) as held, 23*?1<=20*(?6-2457) as physical").get(row.peakMiB,row.coordinatorMiB,row.underpaidMiB,row.paidMiB,row.shortAvailableMiB,row.availableMiB)).toEqual({underpaid:1,paid:1,held:1,physical:1});
 }finally{db.close();}
 for(const parentMiB of [row.underpaidMiB,row.paidMiB]){
  let pressure:"guard"|"calm"="guard",availableMiB:number|undefined=row.availableMiB,clock=1_000_000;
  const request={...unit("draw_final"),crateTypes:["cdylib"],target:"wasm32-wasip2"},key=unitKeyV1(request,pass.profile),observations=history({draw_final:row.peakMiB}).values().next().value!;
  const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,totalBytes:16*1024*MiB,history:new Map([[key,observations.map(row=>({...row,key}))]]),parentMemoryAllowanceBytes:parentMiB*MiB,now:()=>clock,available:()=>availableMiB===undefined?undefined:availableMiB*MiB,warden:()=>pressure,cancels:()=>[],waits:{publishMilliseconds:20}});
  broker.registerPass(pass);
  const observe=()=>broker.observe({nonRustcBytes:row.coordinatorMiB*MiB,swapOutBytesPerSecond:0});
  observe();
  const client=connect(broker.endpoint,request);
  try{
   expect(await client.next()).toMatchObject({op:"verdict",admitted:false});
   pressure="calm";
   availableMiB=row.shortAvailableMiB;
   observe();
   if(parentMiB===row.paidMiB)expect(await client.next()).toMatchObject({op:"verdict",admitted:true});
   else{
    expect(broker.stats()).toMatchObject({running:0,waiting:1});
    clock+=ADMISSION_POLICY_V1.bounds.stallMilliseconds+1;
    observe();
    for(let round=0;round<200&&broker.stats().running===0;round++)await new Promise(done=>setTimeout(done,20));
    expect(broker.stats()).toMatchObject({running:1,waiting:0});
   }
  }finally{client.socket.destroy();await broker.close();}
 }
});

test("fleet-only pass accepts cached outputs but refuses local fallback before spawning the compiler",async()=>{
 const row=fixture.fleetOnly,request=unit("fleet"),broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,history:history({fleet:row.peakMiB}),parentMemoryAllowanceBytes:row.parentMiB*MiB,available:()=>undefined,warden:()=>"calm",cancels:()=>[]});
 broker.registerPass({...pass,placement:"fleet-only"});
 const probe=connect(broker.endpoint,{...request,op:"probe"});
 const cached=connect(broker.endpoint,{...request,op:"cached",cacheKey:"a".repeat(64),provenance:null});
 const fallback=connect(broker.endpoint,request);
 let retry:ReturnType<typeof connect>|undefined;
 try{
  expect(await probe.next()).toMatchObject({op:"headroom",wait:true});
  expect(await cached.next()).toMatchObject({op:"verdict",admitted:true});
  const refusal=await fallback.next();
  expect(new Ajv({strict:true}).compile(schema.definitions.RefusalV1)(refusal)).toBe(true);
  expect(refusal).toMatchObject({op:"refused",reason:row.reason,allowanceBytes:row.allowanceBytes});
  expect(broker.placementFailed(pass.id)).toBe(true);
  expect(broker.stats()).toMatchObject({running:0,waiting:0});
  broker.registerPass(pass);
  expect(broker.placementFailed(pass.id)).toBe(false);
  retry=connect(broker.endpoint,request);
  expect(await retry.next()).toMatchObject({op:"verdict",admitted:true});
 }finally{probe.socket.destroy();cached.socket.destroy();fallback.socket.destroy();retry?.socket.destroy();await broker.close();}
});

test("broker follows a parent grant that grew in place after it started",async()=>{
 const db=new Database(":memory:"),startMiB=2048,grownMiB=4096,peakMiB=3000;
 let liveMiB=startMiB;
 try{
  expect(db.query("select ?1<?2 and ?2<=?3 as needs_growth").get(startMiB,peakMiB,grownMiB)).toEqual({needs_growth:1});
  const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,history:history({first:peakMiB}),parentMemoryAllowanceBytes:startMiB*MiB,liveParentMemoryAllowanceBytes:()=>liveMiB*MiB,available:()=>16*1024*MiB,warden:()=>"calm",cancels:()=>[]});
  broker.registerPass(pass);
  liveMiB=grownMiB;
  const client=connect(broker.endpoint,unit("first"));
  try{
   expect(await client.next()).toMatchObject({op:"verdict",admitted:true});
  }finally{client.socket.destroy();await broker.close();}
 }finally{db.close();}
});

test("a strict final that fits the grant never waits for host memory forever: paid foreign work runs it at once, unpaid foreign work for no longer than the stall bound; one over the grant is refused at once",async()=>{
 const row=fixture.livelock,db=new Database(":memory:");
 try{
  expect(db.query("select 23*?1>20*(?2-?3) as over_budget, 23*?1<=20*?2 as fits_grant, 23*?1+20*?4<=20*?2 as paid, 23*?1+20*?3>20*?2 as unpaid, 23*?5>20*?6 as over_grant").get(row.peakMiB,row.parentMiB,row.foreignMiB,row.paidForeignMiB,row.overGrantPeakMiB,row.overGrantParentMiB)).toEqual({over_budget:1,fits_grant:1,paid:1,unpaid:1,over_grant:1});
 }finally{db.close();}
 const request={...unit("repo"),crateTypes:["bin"],primary:true,emitsLink:true},key=unitKeyV1(request,pass.profile),observation=(peakMiB:number)=>new Map([[key,[{...history({repo:peakMiB}).values().next().value![0]!,key}]]]);
 const replies=async(client:ReturnType<typeof connect>,until:(reply:Record<string,unknown>)=>boolean)=>{for(let round=0;round<20;round++){const reply=await client.next();if(until(reply))return reply;}return undefined;};
 for(const [parentMiB,peakMiB,foreignMiB,expected] of [[row.parentMiB,row.peakMiB,row.paidForeignMiB,"at-once"],[row.parentMiB,row.peakMiB,row.foreignMiB,"after-stall"],[row.overGrantParentMiB,row.overGrantPeakMiB,row.paidForeignMiB,"refused"]] as const){
  let clock=1_000_000;
  const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,totalBytes:16*1024*MiB,history:observation(peakMiB),parentMemoryAllowanceBytes:parentMiB*MiB,now:()=>clock,available:()=>row.availableMiB*MiB,warden:()=>"calm",cancels:()=>[],waits:{publishMilliseconds:20}});
  broker.registerPass(pass);
  broker.observe({nonRustcBytes:foreignMiB*MiB,swapOutBytesPerSecond:0});
  const client=connect(broker.endpoint,request),name=`${row.name}: ${expected}`;
  try{
   const first=await client.next();
   if(expected==="at-once")expect(first,name).toMatchObject({op:"verdict",admitted:true});
   else if(expected==="refused")expect(first,name).toMatchObject({op:"refused",reason:"parent-memory",allowanceBytes:parentMiB*MiB});
   else{
    expect(first,name).toMatchObject({op:"verdict",admitted:false});
    clock+=ADMISSION_POLICY_V1.bounds.stallMilliseconds+1;
    expect(await replies(client,reply=>reply.admitted===true),name).toMatchObject({op:"verdict",admitted:true});
   }
  }finally{client.socket.destroy();await broker.close();}
 }
});

test("a unit that fits the grant while nothing runs is not held by a warden that is tight only because of a grant overrun (the build's own idle processes), but is held by every other guard cause and by danger",async()=>{
 const row=fixture.livelock,request={...unit("repo"),crateTypes:["bin"],primary:true,emitsLink:true},key=unitKeyV1(request,pass.profile),observation=new Map([[key,[{...history({repo:row.peakMiB}).values().next().value![0]!,key}]]]);
 for(const [level,trigger,expected] of [["guard","grant","at-once"],["guard","available","held"],["danger","grant","held"]] as const){
  const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,totalBytes:16*1024*MiB,history:observation,parentMemoryAllowanceBytes:row.parentMiB*MiB,available:()=>row.availableMiB*MiB,warden:()=>level,wardenTrigger:()=>trigger,cancels:()=>[],waits:{publishMilliseconds:20}});
  broker.registerPass(pass);
  broker.observe({nonRustcBytes:row.paidForeignMiB*MiB,swapOutBytesPerSecond:0});
  const client=connect(broker.endpoint,request),name=`${level} by ${trigger}`;
  try{
   const first=await client.next();
   expect(first,name).toMatchObject({op:"verdict",admitted:expected==="at-once"});
  }finally{client.socket.destroy();await broker.close();}
 }
});
