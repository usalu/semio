import {expect,test} from "bun:test";
import Ajv from "ajv";
import cases from "./acceptance-capacity-cases.json";
import {sealAndHoldV1, scheduledHeldSourceV1, createHeldSourceRaterV1} from "./acceptance-capacity.ts";

test("a sealed source retains its owner while returning its surplus before publishing",async()=>{
 const schema={type:"array",minItems:3,items:{type:"object",required:["native","shrinkFails","expected","fails"],properties:{native:{type:"boolean"},shrinkFails:{type:"boolean"},expected:{type:"array",items:{type:"string"}},fails:{type:"boolean"}}}};
 expect(new Ajv().validate(schema,cases)).toBe(true);
 for(const row of cases){const calls:string[]=[],pid=process.pid,lease={};let held:unknown;
  const run=sealAndHoldV1({seal:async()=>{calls.push("seal");return lease},settle:()=>{calls.push("settle")},shrink:row.native?undefined:async()=>{calls.push("shrink");if(row.shrinkFails)throw Error("failed shrink")},publish:value=>{calls.push("publish");expect(value).toBe(lease);expect(process.pid).toBe(pid)},hold:async value=>{calls.push("hold");held=value},release:()=>calls.push("release")});
  if(row.fails)await expect(run).rejects.toThrow("failed shrink");else{await run;expect(held).toBe(lease)}
  expect(calls).toEqual(row.expected);
 }
});


test("the process gate shrinks and releases the same live holder",async()=>{
 const {mkdtempSync,mkdirSync,readFileSync,rmSync,readdirSync}=await import("node:fs");
 const {join}=await import("node:path");
 const root=import.meta.dir,generated=join(root,"🗑️generated");mkdirSync(generated,{recursive:true});
 const directory=mkdtempSync(join(generated,"capacity-test-"));
 const gate=await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts");
 const policyFile=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json");
 const policy=gate.readHostCapacityPolicyV1({...policyFile.default.hostCapacity,load:{...policyFile.default.hostCapacity.load,overrideAfterMilliseconds:100},wait:{...policyFile.default.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
 const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined};
 const request={id:gate.newHostCapacityIdV1(),operation:"command" as const,priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:1024,perJobMegabytes:0,cpuPerJob:1,retainReservation:true,label:"process-source-test"};
 const sample=async()=>({host:{version:1 as const,atMs:Date.now(),platform:"darwin" as const,cores:10,totalMegabytes:16384,availableMegabytes:12000,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:10},swappedOutMegabytes:0});
 try{await gate.withHostCapacityV1({directory,policy,request,control,environment:{LANG:"en_US.UTF-8"},sample,write:()=>undefined},async handle=>{
  const row=()=>JSON.parse(readFileSync(join(directory,"grants",`${handle.id}.json`),"utf8"));
  expect(handle.inherited).toBe(false);expect(row().pid).toBe(process.pid);expect(row().reservedMegabytes).toBe(1024);
  const rater=createHeldSourceRaterV1({signal:control.signal,shrink:handle.shrink!});
  expect(await rater.initial(800*1048576)).toBe(1024);
  for(const rss of [58,59,57])await rater.sample(rss*1048576);
  expect(row().reservedMegabytes).toBe(512);expect(row().pid).toBe(process.pid);
 });expect(readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json"))).toHaveLength(0);}finally{rmSync(directory,{recursive:true,force:true});}
},10000);


test("scheduler releases the capture job while the same source holder remains live",async()=>{
 const {mkdtempSync,mkdirSync,rmSync}=await import("node:fs"),{join}=await import("node:path");
 const core=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts");
 const storeApi=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts");
 const scheduler=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🎟️ticket/🟦️.ts");
 const generated=join(import.meta.dir,"🗑️generated");mkdirSync(generated,{recursive:true});const directory=mkdtempSync(join(generated,"scheduler-test-"));
 const store=storeApi.createFileSchedulerStoreV1(directory,{...core.SCHEDULER_POLICY_V1,maxPerAgent:1,pollMs:5},{host:()=>({budgetMegabytes:10000})});
 const request=(id:string)=>({id,agent:"a",workspace:"w",class:"plan" as const,priority:"agent" as const,depth:0,key:id,estimate:{class:"phase:compile",floorMegabytes:0,limitMegabytes:1024}});
 let release!:()=>void;const held=new Promise<void>(resolve=>{release=resolve});let sealed!:()=>void;const ready=new Promise<void>(resolve=>{sealed=resolve});let running=false,liveLease:unknown;const pid=process.pid,lease={};
 try{
  const source=scheduledHeldSourceV1((work,signal)=>scheduler.runScheduledV1(store,request("source"),work,{signal}),async publish=>{running=true;liveLease=lease;publish();sealed();await held;liveLease=undefined;running=false;},new AbortController().signal);
  await ready;
  const next=await scheduler.runScheduledV1(store,request("next"),async()=>{expect(running).toBe(true);expect(process.pid).toBe(pid);expect(liveLease).toBe(lease);return{exit:"ok"}});
  expect(next.exit).toBe("ok");expect(running).toBe(true);release();await source;expect(running).toBe(false);
 }finally{release();rmSync(directory,{recursive:true,force:true});}
},10000);


test("scheduler cancellation drains an unsealed holder",async()=>{
 const controller=new AbortController();let drained=false;
 const source=scheduledHeldSourceV1(async(work,signal)=>{const job=new AbortController();signal.addEventListener("abort",()=>job.abort(signal.reason),{once:true});return {...await work({signal:job.signal}),shared:false}},async(_ready,signal)=>{await new Promise<void>(resolve=>{signal.addEventListener("abort",()=>{drained=true;resolve()},{once:true});controller.abort(Error("cancel"))});},controller.signal);
 await expect(source).rejects.toThrow();expect(drained).toBe(true);
});


test("scheduler completion retains the same real shrunken grant until source release",async()=>{
 const {mkdtempSync,mkdirSync,readFileSync,rmSync,existsSync}=await import("node:fs"),{join}=await import("node:path"),{Database}=await import("bun:sqlite");
 const core=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts"),storeApi=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts"),scheduler=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🎟️ticket/🟦️.ts");
 const gate=await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts"),policyFile=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"),fixture=await import("./acceptance-lifecycle.json");
 const schema={type:"object",required:["history","memory"],properties:{history:{type:"array",minItems:6,items:{type:"string"}},memory:{type:"array",minItems:6,items:{type:"integer"}}}};expect(new Ajv().validate(schema,fixture.default)).toBe(true);
 const generated=join(import.meta.dir,"🗑️generated");mkdirSync(generated,{recursive:true});const directory=mkdtempSync(join(generated,"combined-holder-"));
 const store=storeApi.createFileSchedulerStoreV1(join(directory,"schedule"),{...core.SCHEDULER_POLICY_V1,maxPerAgent:1,pollMs:5},{host:()=>({budgetMegabytes:10000})});
 const policy=gate.readHostCapacityPolicyV1({...policyFile.default.hostCapacity,load:{...policyFile.default.hostCapacity.load,overrideAfterMilliseconds:100},wait:{...policyFile.default.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
 const host=()=>({version:1 as const,atMs:Date.now(),platform:"darwin" as const,cores:10,totalMegabytes:16384,availableMegabytes:12000,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:10});
 const request=(id:string)=>({id,agent:"a",workspace:"w",class:"plan" as const,priority:"agent" as const,depth:0,key:id,estimate:{class:"phase:compile",floorMegabytes:0,limitMegabytes:1024}});
 const ask={id:gate.newHostCapacityIdV1(),operation:"command" as const,priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:1024,perJobMegabytes:0,cpuPerJob:1,retainReservation:true,label:"process-combined-test"};
 const capacity=join(directory,"capacity"),events:string[]=[],memory:number[]=[],pid=process.pid,lease={};let heldLease:unknown,grantPath="",release!:()=>void,started!:()=>void;
 const held=new Promise<void>(resolve=>{release=resolve}),ready=new Promise<void>(resolve=>{started=resolve}),db=new Database(":memory:");
 const record=(event:string)=>{events.push(event);const row=existsSync(grantPath)?JSON.parse(readFileSync(grantPath,"utf8")):null;memory.push(row?.reservedMegabytes??0);if(row)expect(row.pid).toBe(pid)};
 try{
  const source=scheduledHeldSourceV1((work,signal)=>scheduler.runScheduledV1(store,request("source-combined"),work,{signal}),async(publish,signal)=>{
   const control={signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined};
   await gate.withHostCapacityV1({directory:capacity,policy,request:ask,control,environment:{LANG:"en_US.UTF-8"},sample:async()=>({host:host(),swappedOutMegabytes:0}),observe:async()=>0,write:()=>undefined},async handle=>{
    grantPath=join(capacity,"grants",`${handle.id}.json`);record("admitted");
    await sealAndHoldV1({seal:async()=>{heldLease=lease;record("sealed");return lease},settle:()=>undefined,shrink:async()=>{expect(await handle.shrink!(512)).toBe(512);record("shrunk")},publish:value=>{expect(value).toBe(lease);record("published");publish();started()},hold:async()=>{await held},release:()=>{heldLease=undefined}});
   });record("released");
  },new AbortController().signal);
  await ready;
  const next=await scheduler.runScheduledV1(store,request("next-combined"),async()=>{expect(heldLease).toBe(lease);record("next");return{exit:"ok"}});
  expect(next.exit).toBe("ok");expect(heldLease).toBe(lease);release();await source;expect(heldLease).toBeUndefined();
  const oracle=db.query("SELECT NOT EXISTS(SELECT 1 FROM json_each(?1) e JOIN json_each(?2) a ON e.key=a.key WHERE e.value<>a.value) AND json_array_length(?1)=json_array_length(?2) AS ok");
  expect((oracle.get(JSON.stringify(fixture.default.history),JSON.stringify(events)) as {ok:number}).ok).toBe(1);
  expect((oracle.get(JSON.stringify(fixture.default.memory),JSON.stringify(memory)) as {ok:number}).ok).toBe(1);
 }finally{release();db.close();rmSync(directory,{recursive:true,force:true})}
},10000);


test("parked source settles high sealing RSS before reducing its own grant",async()=>{
 const {Database}=await import("bun:sqlite"),db=new Database(":memory:"),targets:number[]=[],signal=new AbortController();let reserved=1024;
 const oracle=db.query("SELECT min(1024,max(512,cast(ceil(?1*1.5+128) as integer))) AS target");
 const rate=createHeldSourceRaterV1({signal:signal.signal,shrink:async target=>{targets.push(target);const released=reserved-target;reserved=target;return released;}});
 try{
  await rate.initial(800*1048576);expect(reserved).toBe(1024);
  await rate.sample(70*1048576);await rate.sample(800*1048576);await rate.sample(58*1048576);expect(reserved).toBe(1024);
  await rate.sample(57*1048576);await rate.sample(59*1048576);
  expect(reserved).toBe((oracle.get(59) as {target:number}).target);expect(targets).toEqual([512]);
  signal.abort(Error("cancel"));await expect(rate.sample(50*1048576)).rejects.toThrow("cancel");expect(targets).toEqual([512]);
 }finally{db.close();}
});


test("measurement requires a successful owned terminal",async()=>{
 const {EventEmitter}=await import("node:events"),{Database}=await import("bun:sqlite"),{settleAcceptanceChildV1,runAcceptanceChildV1}=await import("./acceptance-capacity.ts");
 const cases=(await import("./acceptance-child-cases.json")).default,db=new Database(":memory:");
 const oracle=db.query("select case when ?1=1 then \"lost\" when ?2=0 and ?3 is null then \"accepted\" else \"failed\" end as outcome");
 try{
  await runAcceptanceChildV1([process.execPath,"-e","process.exit(0)"],process.cwd(),process.env,new AbortController().signal);
  for(const row of cases){
   const child=Object.assign(new EventEmitter(),{pid:99999999,stdin:null,stdout:null,stderr:null});
   const result=settleAcceptanceChildV1(child as never,"fixture",new AbortController().signal,{graceMilliseconds:5,livenessMilliseconds:2,present:()=>false});
   if(!row.vanished)queueMicrotask(()=>child.emit("close",row.code,row.signal));
   let outcome="accepted";
   try{await result;}catch(error){const cause=error instanceof Error?error.cause:undefined;outcome=typeof cause==="object"&&cause!==null&&(cause as {kind?:string}).kind==="terminal-lost"?"lost":"failed";if(row.vanished)expect(cause).toEqual({version:1,kind:"terminal-lost",program:"fixture",pid:99999999});}
   expect(outcome).toBe((oracle.get(Number(row.vanished),row.code,row.signal) as {outcome:string}).outcome);
  }
 }finally{db.close();}
},10000);


test("measurement cancellation terminates its owned child",async()=>{
 const {runAcceptanceChildV1}=await import("./acceptance-capacity.ts"),controller=new AbortController();
 const reason=Error("measurement cancelled"),running=runAcceptanceChildV1([process.execPath,"-e","setInterval(()=>{},1000)"],process.cwd(),process.env,controller.signal);
 setTimeout(()=>controller.abort(reason),50);
 await expect(running).rejects.toThrow("measurement cancelled");
},10000);


test("publication rejects a ticket cancelled before an ok completion",async()=>{
 const {mkdtempSync,mkdirSync,readFileSync,rmSync}=await import("node:fs"),{join}=await import("node:path"),{Database}=await import("bun:sqlite");
 const core=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts"),storeApi=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts"),scheduler=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🎟️ticket/🟦️.ts"),{publishAcceptedMeasurementV1}=await import("./acceptance-capacity.ts");
 const cases=(await import("./acceptance-publication-cases.json")).default,generated=join(import.meta.dir,"🗑️generated");mkdirSync(generated,{recursive:true});const directory=mkdtempSync(join(generated,"publication-test-")),db=new Database(":memory:"),oracle=db.query("select case when ?1=0 and ?2=\"ok\" then 1 else 0 end as publish");
 try{for(const row of cases){
  const path=join(directory,row.id),store=storeApi.createFileSchedulerStoreV1(path,{...core.SCHEDULER_POLICY_V1,pollMs:5},{host:()=>({budgetMegabytes:10000})});
  const request={id:row.resubmitted?`${row.id}~1`:row.id,agent:"a",workspace:"w",class:"plan" as const,priority:"agent" as const,depth:0,key:row.id,estimate:{class:"phase:compile",floorMegabytes:0,limitMegabytes:1024}},signal=new AbortController().signal;
  const result=await scheduler.runScheduledV1(store,request,async()=>{
   if(row.cancelled)await store.transact((_state,at)=>({events:[{type:"cancelled" as const,at,ticket:row.id}],result:undefined}));
   return {exit:"ok"};
  });
  expect(result.exit).toBe("ok");let published=false;
  const publish=()=>{published=true};
  if(row.cancelled)await expect(publishAcceptedMeasurementV1(store,result,{id:row.id,key:row.id},signal,publish)).rejects.toThrow("without cancellation");
  else await publishAcceptedMeasurementV1(store,result,{id:row.id,key:row.id},signal,publish);
  expect(Number(published)).toBe((oracle.get(Number(row.cancelled),result.exit) as {publish:number}).publish);
  await expect(publishAcceptedMeasurementV1(store,{...result,shared:true},{id:row.id,key:row.id},signal,()=>{throw Error("published shared")})).rejects.toThrow("did not own");
  await expect(publishAcceptedMeasurementV1(store,{...result,jobId:"other"},{id:row.id,key:row.id},signal,()=>{throw Error("published wrong ticket")})).rejects.toThrow("did not own");
  await expect(publishAcceptedMeasurementV1(store,{...result,jobId:`${row.id}~${store.policy.maxResubmits+1}`},{id:row.id,key:row.id},signal,()=>{throw Error("published out of range")})).rejects.toThrow("did not own");
  await expect(publishAcceptedMeasurementV1(store,result,{id:row.id,key:"other"},signal,()=>{throw Error("published wrong key")})).rejects.toThrow("without cancellation");
  const events=readFileSync(join(path,"log.ndjson"),"utf8").trim().split("\n").map(line=>JSON.parse(line).e);
  if(row.cancelled){const cancel=events.findIndex(event=>event.type==="cancelled"),complete=events.findIndex(event=>event.type==="completed"&&event.exit==="ok");expect(cancel).toBeGreaterThanOrEqual(0);expect(complete).toBeGreaterThan(cancel);}
 }}finally{db.close();rmSync(directory,{recursive:true,force:true});}
},10000);


test("managed measurement settles child and releases lane and grant before scheduler completion",async()=>{
 const {mkdtempSync,mkdirSync,readFileSync,rmSync,existsSync}=await import("node:fs"),{join}=await import("node:path"),{Database}=await import("bun:sqlite");
 const core=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts"),storeApi=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts"),scheduler=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🎟️ticket/🟦️.ts"),snapshot=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts"),gate=await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts"),policyFile=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"),{runAcceptanceChildV1,publishAcceptedMeasurementV1}=await import("./acceptance-capacity.ts");
 const generated=join(import.meta.dir,"🗑️generated");mkdirSync(generated,{recursive:true});const directory=mkdtempSync(join(generated,"managed-child-")),db=new Database(":memory:"),events:string[]=[];
 const store=storeApi.createFileSchedulerStoreV1(join(directory,"scheduler"),{...core.SCHEDULER_POLICY_V1,pollMs:5},{host:()=>({budgetMegabytes:10000})});
 const policy=gate.readHostCapacityPolicyV1({...policyFile.default.hostCapacity,load:{...policyFile.default.hostCapacity.load,overrideAfterMilliseconds:100},wait:{...policyFile.default.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0}}),host=()=>({version:1 as const,atMs:Date.now(),platform:"darwin" as const,cores:10,totalMegabytes:16384,availableMegabytes:12000,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:10});
 const job={id:"managed",agent:"a",workspace:"w",class:"plan" as const,priority:"agent" as const,depth:0,key:"managed",estimate:{class:"phase:compile",floorMegabytes:0,limitMegabytes:1024}},ask={id:gate.newHostCapacityIdV1(),operation:"command" as const,priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:1024,perJobMegabytes:0,cpuPerJob:1,retainReservation:true},signal=AbortSignal.timeout(8000),control={signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>undefined},staged=join(directory,"staged"),final=join(directory,"final");let grant="";
 try{
  const result=await scheduler.runScheduledV1(store,job,async()=>{
   await gate.withHostCapacityV1({directory:join(directory,"capacity"),policy,request:ask,control,environment:{LANG:"en_US.UTF-8"},sample:async()=>({host:host(),swappedOutMegabytes:0}),observe:async()=>0,write:()=>undefined},async handle=>{
    grant=join(directory,"capacity","grants",`${handle.id}.json`);expect(existsSync(grant)).toBe(true);events.push("admitted");
    const lease=await snapshot.snapshotTakeLaneV1(join(directory,"base"),"lane");
    try{await runAcceptanceChildV1(["repo","tools","exec","--light","bun","--","-e","if(process.env.SEMIO_SCHEDULED_JOB!==process.env.TEST_EXPECTED_JOB||process.env.SEMIO_HOST_CAPACITY_GRANT!==process.env.TEST_EXPECTED_GRANT)throw Error(\"missing context\");require(\"node:fs\").writeFileSync(process.env.TEST_STAGED,\"ok\")"],process.cwd(),{...process.env,...handle.environment,SEMIO_SCHEDULER_DIRECTORY:join(directory,"scheduler"),SEMIO_HOST_CAPACITY_DIRECTORY:join(directory,"capacity"),SEMIO_SCHEDULED_JOB:job.id,TEST_EXPECTED_JOB:job.id,TEST_EXPECTED_GRANT:handle.id,TEST_STAGED:staged},signal,(stage,pid)=>{expect(pid).toBeGreaterThan(0);events.push(stage)});expect(readFileSync(staged,"utf8")).toBe("ok");}finally{lease.release();}
    expect(existsSync(join(directory,"base","lane.lock"))).toBe(false);events.push("lane-released");
   });
   expect(existsSync(grant)).toBe(false);events.push("grant-returned");return {exit:"ok"};
  });
  events.push("scheduler-returned");await publishAcceptedMeasurementV1(store,result,job,signal,()=>{require("node:fs").renameSync(staged,final)});events.push("published");expect(readFileSync(final,"utf8")).toBe("ok");
  const expected=(await import("./acceptance-managed-lifecycle.json")).default;expect((db.query("select json(?1)=json(?2) as ok").get(JSON.stringify(expected),JSON.stringify(events)) as {ok:number}).ok).toBe(1);
 }finally{db.close();rmSync(directory,{recursive:true,force:true});}
},15000);
