import {stretchedBudgetMillisecondsV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import {expect,setDefaultTimeout,test} from "bun:test";
import Ajv from "ajv";
import cases from "./📋️cooldown.json" with {type:"json"};
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {encodeProtobufV1,REAPI_V1} from "../../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import type {RemoteExecutionRefusalV1} from "../../../🟦️.ts";
import {RemoteExecutionSchedulerV1,type RemoteExecutionSchedulerOptionsV1,type RemoteExecutionSnapshotV1} from "../../🟦️.ts";
import {RefusalCooldownsV1,type RefusalCooldownPolicyV1} from "../../🧊️cooldown/🟦️.ts";
import {readRemoteExecutionPolicyV1,requireRemoteExecutionShapeV1,type RemoteExecutionDigestV1,type RemoteExecutionWorkerRegistrationV1} from "../../../🟦️.ts";
import schema from "../../../../🏃️execution/🧬️schema/🌐️remote-execution.json" with {type:"json"};

const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
const REFUSALS=schema.definitions.Refusal.enum;
const availableCases=JSON.parse(readFileSync(new URL("./available-projection.json",import.meta.url),"utf8"));

/** ⏱️ Every test here is in-memory logic on a fake clock: one that never settles fails with its name after this bound instead of holding the file for the suite budget. */
setDefaultTimeout(stretchedBudgetMillisecondsV1(20_000));

class Memory implements RemoteExecutionContentV1{
 blobs=new Map<string,Uint8Array>();results=new Map<string,Uint8Array>();
 put(bytes:Uint8Array):RemoteExecutionDigestV1{const digest={hash:sha(bytes),size:bytes.length};this.blobs.set(digest.hash,bytes);return digest;}
 async has(_:string,hash:string){return this.blobs.has(hash);}
 async missing(_:string,digests:readonly RemoteExecutionDigestV1[]){return digests.filter(digest=>!this.blobs.has(digest.hash));}
 async read(_:string,digest:RemoteExecutionDigestV1){return this.blobs.get(digest.hash);}
 async stream(_:string,digest:RemoteExecutionDigestV1){const bytes=this.blobs.get(digest.hash);return bytes?(async function*(){yield bytes;})():undefined;}
 async write(_:string,digest:RemoteExecutionDigestV1,source:Uint8Array|AsyncIterable<Uint8Array>){this.blobs.set(digest.hash,source instanceof Uint8Array?source:new Uint8Array());}
 async readActionResult(_:string,hash:string){return this.results.get(hash);}
 async writeActionResult(_:string,hash:string,bytes:Uint8Array){this.results.set(hash,bytes);}
 action(properties:{name:string;value:string}[]=[],salt="",timeout=0):RemoteExecutionDigestV1{
  const command=this.put(encodeProtobufV1(REAPI_V1.command,{arguments:["/bin/true"],platform:{properties}}));
  return this.put(encodeProtobufV1(REAPI_V1.action,{command_digest:{hash:command.hash,size_bytes:command.size},salt:new TextEncoder().encode(salt),...(timeout?{timeout:{seconds:timeout}}:{})}));
 }
}

const profile=(name:string,properties:{name:string;value:string}[]=[{name:"OSFamily",value:"macos"}],concurrency=1):RemoteExecutionWorkerRegistrationV1=>({version:1,name,host:"h",platform:"darwin-arm64",properties,concurrency,sandbox:"isolated-root",runtime:"test",origin:name,capacity:{cores:8,memoryMegabytes:16384},confinement:"none",network:"unenforced"});

function harness(extra:Partial<RemoteExecutionSchedulerOptionsV1>={}){
 let now=1_000_000;const memory=new Memory(),events:string[]=[];
 const scheduler=new RemoteExecutionSchedulerV1({content:memory,unmatchedSeconds:30,lingerSeconds:0.05,leaseSeconds:10,maximumAttempts:3,defaultActionSeconds:60,maximumActionSeconds:600,maximumQueued:100,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:15,refusalCooldownSeconds:2,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0,now:()=>now,onEvent:event=>events.push(`${event.stage} ${event.detail}`),...extra});
 return {memory,scheduler,events,advance:(seconds:number)=>{now+=seconds*1000;scheduler.sweep();},elapse:(seconds:number)=>{now+=seconds*1000;}};
}

const submitted=(scheduler:RemoteExecutionSchedulerV1,action:RemoteExecutionDigestV1)=>{
 const rows:RemoteExecutionSnapshotV1[]=[],done=(async()=>{for await(const row of scheduler.execute({instance:"main",action,skipCacheLookup:false},new AbortController().signal))rows.push(row);})();
 return {rows,done};
};
const polled=async(scheduler:RemoteExecutionSchedulerV1,id:string,milliseconds=40)=>scheduler.poll(id,milliseconds,new AbortController().signal);
const T="aaaaaaaaaaaaaaaa",properties=[{name:"Arch",value:"arm64"},{name:"OSFamily",value:"macos"},{name:"semio-toolchain",value:T},{name:"semio-target",value:"aarch64-apple-darwin"},{name:"semio-offload-format",value:"argv-1"}];
const report=(origin:string):Parameters<RemoteExecutionSchedulerV1["acceptLoad"]>[0]=>({version:1,origin,platform:{key:`macos-arm64-${T}`,os:"macos",arch:"arm64",toolchain:T,target:"aarch64-apple-darwin"},capacity:{cores:8,memoryMegabytes:16384},running:0,queued:0,pressure:"normal",freeMegabytes:8000,load:1,headroom:true,wallMs:1_000_000,worker:{state:"idle",concurrency:4,running:0,sandbox:null,confinement:null,network:null},counters:{unit:{localHit:0,remoteHit:0,miss:0,stored:0},offload:{out:0,refused:0,fellBack:0}}});
const refused=(cause:string)=>({version:1,outcome:"refused",refusal:cause,status:{code:8,message:cause},actionResult:null}) as never;
const peak=(megabytes:number)=>[{name:"semio-peak-mb",value:String(megabytes)}];
const worker=(scheduler:RemoteExecutionSchedulerV1,origin:string)=>scheduler.register({...profile(origin,properties,4),origin} as RemoteExecutionWorkerRegistrationV1);
const claim=(scheduler:RemoteExecutionSchedulerV1,origin:string)=>(scheduler.fleetLoad().machines as readonly Record<string,any>[]).find(row=>row.origin===origin)!;

const policy:RefusalCooldownPolicyV1={baseSeconds:2,maximumSeconds:20,factor:2,replicaWaitSeconds:8,revalidateSeconds:1,kindMaximumSeconds:60,scopes:readRemoteExecutionPolicyV1().server.refusalScopes as RefusalCooldownPolicyV1["scopes"]};

test("the policy names the scope of every refusal cause of the schema",()=>{
 const server=readRemoteExecutionPolicyV1().server;
 expect(Object.keys(server.refusalScopes).sort()).toEqual([...REFUSALS].sort());
 expect(server.refusalScopes["replica-behind"]).toBe("request");expect(server.refusalScopes["input-differs"]).toBe("request");
 expect(server.refusalScopes.memory).toBe("class");expect(server.refusalScopes.slots).toBe("worker");
});

test("the back-off of one cause doubles per refusal in a row up to its cap, restarts after a quiet period and after an action completed",()=>{
 let now=0;const cooldowns=new RefusalCooldownsV1(policy,()=>now),left=(cause:"slots"|"memory"="slots")=>Math.round(((cooldowns.active("w").find(row=>row.cause===cause)?.untilMs??0)-now)/1000);
 const seconds:number[]=[];
 for(let index=0;index<6;index++){cooldowns.refuse("w","slots",0);seconds.push(left());now+=left()*1000;}
 expect(seconds,"2, 4, 8, 16, then the cap of 20").toEqual([2,4,8,16,20,20]);
 now+=40_000;cooldowns.refuse("w","slots",0);expect(left(),"a quiet period of one more cool-down restarts the streak").toBe(2);
 now+=2000;cooldowns.refuse("w","slots",0);expect(left()).toBe(4);cooldowns.succeed("w");now+=4000;cooldowns.refuse("w","slots",0);expect(left(),"a completed action ends the streak").toBe(2);
 cooldowns.refuse("w","memory",0);expect(left("memory"),"another cause has its own streak").toBe(2);
 expect(cooldowns.refuse("w","replica-behind",0),"a cause that names the request cools nothing down").toBeUndefined();
 expect(cooldowns.active("other")).toEqual([]);cooldowns.forget("w");expect(cooldowns.active("w")).toEqual([]);
});

test("a memory cool-down stops the requests that need at least the refused memory and lets smaller ones and other causes through; a worker-wide cause stops all",()=>{
 let now=0;const cooldowns=new RefusalCooldownsV1(policy,()=>now);
 cooldowns.refuse("w","memory",3000);
 expect(cooldowns.blocking("w",3000).map(row=>row.cause)).toEqual(["memory"]);expect(cooldowns.blocking("w",8000)).toHaveLength(1);
 expect(cooldowns.blocking("w",1000),"a smaller request is not blocked").toEqual([]);expect(cooldowns.blocking("w",0),"an undeclared request is not blocked by a sized one").toEqual([]);
 cooldowns.refuse("w","memory",1500);expect(cooldowns.blocking("w",1500)).toHaveLength(1);
 cooldowns.refuse("w","slots",0);expect(cooldowns.blocking("w",0).map(row=>row.cause)).toEqual(["slots"]);
 now+=60_000;expect(cooldowns.blocking("w",9000)).toEqual([]);
});

test("a worker that refuses because its replica is behind is not cooled down: another request goes to it at once, the refused one is held off for the replica wait and asked again, and after a second momentary refusal for twice as long, never given up",async()=>{
 const {memory,scheduler,advance,elapse}=harness({maximumAttempts:5}),control=[{name:"semio-offload",value:"queue"},{name:"semio-origin",value:"requester"},{name:"semio-offload-format",value:"argv-1"}];
 scheduler.acceptLoad(report("requester"));scheduler.acceptLoad(report("one"));const one=worker(scheduler,"one");
 const first=submitted(scheduler,memory.action(control,"x")),opening=await polled(scheduler,one.id,200);expect(opening.task).not.toBeNull();
 scheduler.report(one.id,opening.task!.id,refused("replica-behind"));
 expect(scheduler.status().workers[0]).toMatchObject({refused:1,headroom:true});
 expect(claim(scheduler,"one").claim).toMatchObject({cooldowns:[]});
 const unrelated=memory.action(control,"y");submitted(scheduler,unrelated);const next=await polled(scheduler,one.id,200);
 expect(next.task?.action,"the unrelated request is given at once").toEqual(unrelated);
 expect(next.task!.id).not.toBe(opening.task!.id);
 expect(await polled(scheduler,one.id,30).then(answer=>answer.task),"the refused request waits out the replica wait").toBeNull();
 const waiting=polled(scheduler,one.id,2000);advance(9);
 const again=await waiting;expect(again.task?.id.split(".")[0]).toBe(opening.task!.id.split(".")[0]);expect(again.task?.attempt).toBe(2);
 scheduler.report(one.id,again.task!.id,refused("input-differs"));
 elapse(9);expect((await polled(scheduler,one.id,30)).task,"the second pause is twice the replica wait").toBeNull();
 expect(first.rows.at(-1)!.stage,"a momentary refusal of the only machine keeps the request queued").toBe("QUEUED");
 elapse(8);const third=await polled(scheduler,one.id,200);expect(third.task?.id.split(".")[0]).toBe(opening.task!.id.split(".")[0]);
 scheduler.acceptLoad(report("one"));
 expect(claim(scheduler,"one").claim.cooldowns,"no worker-wide cool-down ever").toEqual([]);
});

test("a worker whose tools are behind is not offered to other jobs of the same requester until its pause ends or it reports another code generation, and another requester still reaches it",async()=>{
 const {memory,scheduler,elapse}=harness({maximumAttempts:5}),of=(origin:string)=>[{name:"semio-offload",value:"queue"},{name:"semio-origin",value:origin},{name:"semio-offload-format",value:"argv-1"}],told=(code:string)=>scheduler.acceptLoad({...report("one"),code});
 scheduler.acceptLoad(report("requester"));scheduler.acceptLoad(report("second"));told("a".repeat(16));const one=worker(scheduler,"one"),taken=async()=>(await polled(scheduler,one.id,60)).task;
 const first=memory.action(of("requester"),"x");submitted(scheduler,first);const opening=(await polled(scheduler,one.id,200)).task!;expect(opening.action).toEqual(first);
 scheduler.report(one.id,opening.id,refused("implementation-behind"));
 submitted(scheduler,memory.action(of("requester"),"y"));expect(await taken(),"another job of the same requester does not meet it").toBeNull();
 const other=memory.action(of("second"),"z");submitted(scheduler,other);const given=(await polled(scheduler,one.id,200)).task!;expect(given.action,"another requester is no reason to wait").toEqual(other);
 scheduler.report(one.id,given.id,refused("implementation-behind"));expect(await taken()).toBeNull();
 told("b".repeat(16));expect(await polled(scheduler,one.id,200).then(answer=>answer.task),"the new code generation is asked at once").not.toBeNull();
 elapse(1);
});

test("a worker that fails every job is offered none for a growing pause while another works on, a pinned job still reaches it and its success ends the pause",async()=>{
 const {memory,scheduler,events,elapse}=harness({maximumAttempts:9}),failed={version:1,outcome:"failed",refusal:null,status:{code:14,message:"Content store busy"},actionResult:null} as never,done={version:1,outcome:"completed",refusal:null,status:{code:0,message:""},actionResult:Buffer.from(encodeProtobufV1(REAPI_V1.actionResult,{exit_code:0})).toString("base64")} as never;
 scheduler.acceptLoad(report("broken"));scheduler.acceptLoad(report("whole"));for(const name of ["third","fourth"]){scheduler.acceptLoad(report(name));worker(scheduler,name);}const broken=scheduler.register({...profile("broken",[...properties,{name:"semio-pin",value:"broken"}],4),origin:"broken"} as RemoteExecutionWorkerRegistrationV1),whole=worker(scheduler,"whole"),taken=async(id:string)=>(await polled(scheduler,id,60)).task;
 for(let index=0;index<5;index++){submitted(scheduler,memory.action([],"job-"+index));const task=await polled(scheduler,broken.id,200);expect(task.task,"job "+index).not.toBeNull();scheduler.report(broken.id,task.task!.id,failed);const again=await polled(scheduler,whole.id,200);scheduler.report(whole.id,again.task!.id,done);}
 expect(events.filter(event=>event.includes("fails one job after the other"))).toHaveLength(1);
 expect(claim(scheduler,"broken").claim).toMatchObject({claimable:false,cooldowns:[{cause:"not-ready",scope:"worker",secondsLeft:15,streak:1}]});
 const next=memory.action([],"next");submitted(scheduler,next);expect(await taken(broken.id),"the broken worker draws no further job").toBeNull();
 expect((await taken(whole.id))?.action).toEqual(next);
 const pinned=memory.action([{name:"semio-pin",value:"broken"}],"pinned");submitted(scheduler,pinned);const probe=await polled(scheduler,broken.id,200);expect(probe.task?.action,"a job for this machine alone reaches it").toEqual(pinned);
 scheduler.report(broken.id,probe.task!.id,done);submitted(scheduler,memory.action([],"after"));expect(await taken(broken.id),"it works again").not.toBeNull();
 elapse(1);
});

test("a memory refusal cools the worker down for requests of that size only, backs off exponentially for the same cause and ends with a completed action",async()=>{
 const {memory,scheduler,advance}=harness({refusalMaximumSeconds:5}),big=memory.action(peak(3000),"big"),small=memory.action(peak(1000),"small"),bigger=memory.action(peak(4000),"bigger");
 scheduler.acceptLoad(report("one"));const one=worker(scheduler,"one");
 submitted(scheduler,big);const first=await polled(scheduler,one.id,200);expect(first.task?.action).toEqual(big);
 scheduler.report(one.id,first.task!.id,refused("memory"));
 expect(claim(scheduler,"one").claim.cooldowns).toEqual([{cause:"memory",scope:"class",secondsLeft:2,streak:1,peakMegabytes:3000}]);
 submitted(scheduler,small);submitted(scheduler,bigger);
 const given=await polled(scheduler,one.id,200);expect(given.task?.action,"the smaller request runs while the large one cools down").toEqual(small);
 expect(await polled(scheduler,one.id,30).then(answer=>answer.task),"the larger requests wait").toBeNull();
 const waiting=polled(scheduler,one.id,2000);advance(3);
 const retried=await waiting;expect(retried.task?.action,"after the cool-down the refused request comes first").toEqual(big);
 scheduler.report(one.id,retried.task!.id,refused("memory"));
 expect(claim(scheduler,"one").claim.cooldowns[0]).toMatchObject({streak:2,secondsLeft:4});
 const waiting2=polled(scheduler,one.id,2000);advance(5);const third=await waiting2;expect(third.task?.action).toEqual(big);
 scheduler.report(one.id,third.task!.id,refused("memory"));
 expect(claim(scheduler,"one").claim.cooldowns[0],"the cap of 5 seconds holds").toMatchObject({streak:3,secondsLeft:5});
 const waiting3=polled(scheduler,one.id,2000);advance(6);const fourth=await waiting3;
 scheduler.report(one.id,fourth.task!.id,{version:1,outcome:"completed",status:{code:0,message:""},actionResult:Buffer.from(encodeProtobufV1(REAPI_V1.actionResult,{exit_code:0})).toString("base64")});
 scheduler.report(one.id,given.task!.id,{version:1,outcome:"completed",status:{code:0,message:""},actionResult:Buffer.from(encodeProtobufV1(REAPI_V1.actionResult,{exit_code:0})).toString("base64")});
 const waiting4=polled(scheduler,one.id,2000);advance(1);const fifth=await waiting4;expect(fifth.task?.action).toEqual(bigger);
 scheduler.report(one.id,fifth.task!.id,refused("memory"));
 expect(claim(scheduler,"one").claim.cooldowns[0],"a completed action restarted the streak").toMatchObject({streak:1,secondsLeft:2,peakMegabytes:4000});
});

test("fleet load tells why a Ready worker is not claimable: the cool-down per cause, its seconds and its streak, and claimable again when it ends",async()=>{
 const {memory,scheduler,advance}=harness();
 scheduler.acceptLoad(report("one"));const one=worker(scheduler,"one");
 expect(claim(scheduler,"one").claim).toMatchObject({idle:false,claimable:false,slots:4});
 const action=memory.action([],"a"),waiting=polled(scheduler,one.id,200);submitted(scheduler,action);const given=await waiting;
 scheduler.report(one.id,given.task!.id,refused("slots"));
 const idle=polled(scheduler,one.id,3000),refusing=claim(scheduler,"one");
 expect(refusing.claim).toMatchObject({idle:true,claimable:false,cooldowns:[{cause:"slots",scope:"worker",streak:1}]});
 expect(refusing.worker).toMatchObject({state:"refusing",why:{code:"cooling-down"}});expect(refusing.worker.why.en).toContain("slots");expect(refusing.worker.why.de).toContain("slots");
 advance(3);scheduler.acceptLoad(report("one"));
 expect((await idle).task?.action,"the worker was claimable again and was given the refused action").toEqual(action);
 expect(claim(scheduler,"one").claim.cooldowns).toEqual([]);
});

test("a request pinned to one machine is answered at once when that machine is behind (the requester asks again itself), and the machine stays claimable for every other request",async()=>{
 const {memory,scheduler}=harness(),pinned=[{name:"semio-offload",value:"if-idle"},{name:"semio-origin",value:"requester"},{name:"semio-offload-format",value:"argv-1"},{name:"semio-pin",value:"one"}];
 scheduler.acceptLoad(report("requester"));scheduler.acceptLoad(report("one"));
 const one=scheduler.register({...profile("one",[...properties,{name:"semio-pin",value:"one"}],4),origin:"one"} as RemoteExecutionWorkerRegistrationV1);
 const run=submitted(scheduler,memory.action(pinned,"p")),given=await polled(scheduler,one.id,200);expect(given.task).not.toBeNull();
 scheduler.report(one.id,given.task!.id,refused("replica-behind"));
 await run.done;expect(run.rows.at(-1)!.outcome!.status.code,"declined at once, not held for the replica wait").toBe(8);
 expect(claim(scheduler,"one").claim.cooldowns).toEqual([]);
 const other=memory.action(pinned,"q");submitted(scheduler,other);expect((await polled(scheduler,one.id,200)).task?.action,"the next request is given to the same machine at once").toEqual(other);
});

test("a fresh report that says the machine admits work ends its cool-downs once they are a report period old: the refusing flag follows the machine, a report that still refuses or a memory report below the refused peak changes nothing",async()=>{
 const {memory,scheduler,elapse}=harness({refusalRevalidateSeconds:1,refusalCooldownSeconds:20,refusalMaximumSeconds:60});
 scheduler.acceptLoad(report("one"));const one=worker(scheduler,"one");
 const action=memory.action([],"a"),waiting=polled(scheduler,one.id,200);submitted(scheduler,action);const given=await waiting;
 scheduler.report(one.id,given.task!.id,refused("slots"));
 expect(claim(scheduler,"one").worker.state).toBe("refusing");
 elapse(0.5);scheduler.acceptLoad(report("one"));
 expect(claim(scheduler,"one").claim.cooldowns,"a report younger than the period judges nothing").toHaveLength(1);
 elapse(1);scheduler.acceptLoad({...report("one"),headroom:false});
 expect(claim(scheduler,"one").claim.cooldowns,"a machine that says no headroom keeps its cool-down").toHaveLength(1);
 scheduler.acceptLoad(report("one"));
 expect(claim(scheduler,"one").claim.cooldowns,"the machine admits work now").toEqual([]);
 expect(claim(scheduler,"one").worker.state).not.toBe("refusing");
});

test("a memory cool-down ends when the fresh free memory covers the refused request, not before",async()=>{
 const {memory,scheduler,elapse}=harness({refusalRevalidateSeconds:1,refusalCooldownSeconds:20,refusalMaximumSeconds:60});
 scheduler.acceptLoad(report("one"));const one=worker(scheduler,"one");
 const big=memory.action(peak(6000),"big"),waiting=polled(scheduler,one.id,200);submitted(scheduler,big);const given=await waiting;
 scheduler.report(one.id,given.task!.id,refused("memory"));
 elapse(2);scheduler.acceptLoad({...report("one"),freeMegabytes:5000});
 expect(claim(scheduler,"one").claim.cooldowns,"5000 MB do not cover the 6000 MB request").toHaveLength(1);
 scheduler.acceptLoad({...report("one"),freeMegabytes:7000});
 expect(claim(scheduler,"one").claim.cooldowns).toEqual([]);
});

test("fleet load counts the refusals per cause, of the fleet and of each machine, also for the causes that cool nothing down",async()=>{
 const {memory,scheduler}=harness();
 scheduler.acceptLoad(report("one"));scheduler.acceptLoad(report("two"));const one=worker(scheduler,"one"),two=worker(scheduler,"two");
 for(const [id,cause,salt] of [[one.id,"replica-behind","a"],[one.id,"slots","b"],[two.id,"slots","c"]] as const){
  const waiting=polled(scheduler,id,200);submitted(scheduler,memory.action([],salt));const given=await waiting;
  scheduler.report(id,given.task!.id,refused(cause));
 }
 const load=scheduler.fleetLoad() as {refusals:readonly {cause:string;count:number}[]};
 expect(load.refusals).toEqual([{cause:"replica-behind",count:1},{cause:"slots",count:2}]);
 expect(claim(scheduler,"one").refusals).toEqual([{cause:"replica-behind",count:1},{cause:"slots",count:1}]);
 expect(claim(scheduler,"two").refusals).toEqual([{cause:"slots",count:1}]);
});

test("the claim width of a worker is the smallest of its free slots, the whole files its measured free memory holds and the cores below the load ceiling, and says which one limits it",async()=>{
 const {scheduler}=harness();
 const width=(row:Record<string,unknown>)=>{scheduler.acceptLoad({...report("one"),...row} as never);return claim(scheduler,"one").claim.width;};
 worker(scheduler,"one");
 expect(width({freeMegabytes:8000,load:1}),"8000/1536 = 5 files, 11 cores, 4 slots").toMatchObject({count:4,limit:"slots",memory:5,cpu:11,slots:4,perFileMegabytes:1536});
 expect(width({freeMegabytes:3200,load:1})).toMatchObject({count:2,limit:"memory",memory:2});
 expect(width({freeMegabytes:8000,load:10.5}),"1.5 per core on 8 cores leaves 1 core").toMatchObject({count:1,limit:"cpu",cpu:1});
 expect(width({freeMegabytes:8000,load:12}),"no core left").toMatchObject({count:0,limit:"cpu",cpu:0});
 expect(width({freeMegabytes:8000,load:1,headroom:false}),"a machine without headroom lends none").toMatchObject({count:0});
});

test("fleet load validates an active memory cooldown after a concurrent action completes",async()=>{
 const {memory,scheduler,elapse}=harness({refusalCooldownSeconds:20}),big=memory.action(peak(3000),"big-active"),small=memory.action(peak(1000),"small-active");
 scheduler.acceptLoad(report("one"));const one=worker(scheduler,"one");
 submitted(scheduler,big);const large=await polled(scheduler,one.id,200);
 submitted(scheduler,small);const little=await polled(scheduler,one.id,200);
 scheduler.report(one.id,large.task!.id,refused("memory"));
 scheduler.report(one.id,little.task!.id,{version:1,outcome:"completed",status:{code:0,message:""},actionResult:Buffer.from(encodeProtobufV1(REAPI_V1.actionResult,{exit_code:0})).toString("base64")});
 const load=scheduler.fleetLoad(),row=claim(scheduler,"one");
 expect(row.claim.cooldowns).toEqual([cases.activeAfterSuccess]);
 expect(()=>requireRemoteExecutionShapeV1("FleetLoad",load,"fleet load")).not.toThrow();
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/FleetLoad"});
 expect(validate(load),JSON.stringify(validate.errors)).toBe(true);
 const invalid=structuredClone(load) as any;invalid.machines[0].claim.cooldowns[0].streak=cases.invalidStreak;
 expect(()=>requireRemoteExecutionShapeV1("FleetLoad",invalid,"fleet load")).toThrow();expect(validate(invalid)).toBe(false);
 submitted(scheduler,memory.action(peak(4000),"blocked-active"));expect((await polled(scheduler,one.id,30)).task).toBeNull();
 elapse(21);scheduler.acceptLoad(report("one"));const next=await polled(scheduler,one.id,200);expect(next.task).not.toBeNull();
 scheduler.report(one.id,next.task!.id,refused("memory"));
 expect(claim(scheduler,"one").claim.cooldowns[0]).toMatchObject({streak:1,secondsLeft:20});
});


test("fleet load exposes only the optional physical available memory",()=>{
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/FleetLoad"});
 for(const row of availableCases.cases){
  const {scheduler}=harness();
  const need=row.available===null?undefined:{admits:true,availableMegabytes:row.available,floorMegabytes:2048,swapOutMegabytesPerSecond:null,warden:null,background:[]};
  scheduler.acceptLoad({...report("one"),...need===undefined?{}:{need}});
  const load=scheduler.fleetLoad(),machine=(load.machines as any[])[0];
  expect(machine.availableMegabytes??null).toBe(row.available);
  expect(machine.need).toBeUndefined();
  expect(()=>requireRemoteExecutionShapeV1("FleetLoad",load,"fleet load")).not.toThrow();
  expect(validate(load),JSON.stringify(validate.errors)).toBe(true);
 }
 const {scheduler}=harness();scheduler.acceptLoad(report("one"));
 for(const value of availableCases.invalid){
  const load=structuredClone(scheduler.fleetLoad()) as any;load.machines[0].availableMegabytes=value;
  expect(()=>requireRemoteExecutionShapeV1("FleetLoad",load,"fleet load")).toThrow();expect(validate(load)).toBe(false);
 }
});


test("fleet ingress retains a precise behind-implementation refusal and rejects unknown causes",async()=>{
 const fixture=await Bun.file(new URL("./ingress-refusal.json",import.meta.url)).json() as Readonly<{cause:RemoteExecutionRefusalV1;scope:string;count:number;invalid:string}>;
 const {memory,scheduler}=harness();scheduler.acceptLoad(report("one"));const one=worker(scheduler,"one");
 const waiting=polled(scheduler,one.id,200);submitted(scheduler,memory.action([],"behind-ingress"));const given=await waiting;
 scheduler.report(one.id,given.task!.id,refused(fixture.cause));
 const load=scheduler.fleetLoad() as any;
 expect(readRemoteExecutionPolicyV1().server.refusalScopes[fixture.cause]).toBe(fixture.scope);
 expect(load.machines[0].refusals).toEqual([{cause:fixture.cause,count:fixture.count}]);
 expect(load.refusals).toEqual([{cause:fixture.cause,count:fixture.count}]);
 expect(load.machines[0].claim.cooldowns).toEqual([]);
 const independent=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/FleetLoad"});
 expect(()=>requireRemoteExecutionShapeV1("FleetLoad",load,"closed")).not.toThrow();expect(independent(load),JSON.stringify(independent.errors)).toBe(true);
 const invalid=structuredClone(load);invalid.machines[0].refusals[0].cause=fixture.invalid;
 expect(()=>requireRemoteExecutionShapeV1("FleetLoad",invalid,"closed")).toThrow();expect(independent(invalid)).toBe(false);
});
