import{expect,test}from"bun:test";
import{fork,type ChildProcess}from"node:child_process";
import{EventEmitter}from"node:events";
import{mkdirSync,mkdtempSync,realpathSync,rmSync,readdirSync,existsSync}from"node:fs";
import{join}from"node:path";
import{tmpdir}from"node:os";
import{fileURLToPath}from"node:url";
import Ajv from"ajv";
import{createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{newHostCapacityIdV1,readHostCapacityPolicyV1,verifyHostCapacityAttachmentV1,withHostCapacityV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import{handoffCapacityV1,newCapacityChallengeV1}from"../🟦️.ts";
import{runIndependentCapacityWorkerV1}from"../🚀️independent/🟦️.ts";
import{createSlicePoolV1}from"../../🟨️.mjs";
import schema from"../🧬️schema/🔣️.json" with{type:"json"};
import fixture from"./🔣️.json" with{type:"json"};
import buildPolicy from"../../../../../../🔣️policy.json" with{type:"json"};
const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0}}),sample=async()=>({host:{version:1 as const,atMs:Date.now(),platform:process.platform==="darwin"?"darwin" as const:process.platform==="win32"?"win32" as const:"linux" as const,cores:10,totalMegabytes:32768,availableMegabytes:30000,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:800,openFilesMaximum:245760,attachedImages:null},swappedOutMegabytes:0});
const generated=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(generated,{recursive:true});
const control=()=>({signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined});
const worker=(directory:string,nonce:string)=>fork(fileURLToPath(new URL("./👷️child.ts",import.meta.url)),[],{execPath:process.execPath,env:{...process.env,SEMIO_HOST_CAPACITY_DIRECTORY:directory,TEST_HANDOFF_NONCE:nonce},stdio:["ignore","ignore","pipe","ipc"]});
const ready=(child:ChildProcess)=>new Promise<void>((resolve,reject)=>{child.on("message",function on(message:any){if(message?.type==="ready"){child.off("message",on);resolve();}});child.once("error",reject);});
const endpoint=(child:ChildProcess)=>({pid:child.pid!,send:(message:unknown)=>child.send(message as never),listen:(handler:(message:unknown)=>void)=>{child.on("message",handler);return()=>child.off("message",handler);},stop:()=>new Promise<void>(resolve=>{if(child.exitCode!==null||child.signalCode!==null)return resolve();const timer=setTimeout(()=>child.kill("SIGKILL"),1000);child.once("exit",()=>{clearTimeout(timer);resolve();});child.kill();})});

test("real grant attachment gates a specific child and cancelled handoffs release the grant",async()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture.message)).toBe(true);
 for(const mode of ["success","cancel","bad-ack","timeout","invalid-grant","stop-fail"]){
  const directory=mkdtempSync(join(realpathSync(generated),"handoff-")),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},nonce=newCapacityChallengeV1(),child=worker(directory,nonce),seen:unknown[]=[];const entered=Promise.withResolvers<void>();child.on("message",(m:any)=>{seen.push(m);if(m?.type==="entered")entered.resolve();});await ready(child);
  const probed=new Promise<void>(resolve=>{const receive=(m:any)=>{if(m?.type==="probed"){child.off("message",receive);resolve();}};child.on("message",receive);});child.send({...fixture.message,pid:child.pid!+1,nonce});child.send({type:"probe"});await probed;expect(seen.some((m:any)=>m?.type==="entered")).toBe(false);
  try{await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:handoff",maximumElapsedMilliseconds:0},{},Date.now()),async original=>{
   const controller=new AbortController(),phase=createIssuedResourceControlV1(original,"fixture:handoff",0,controller.signal);
   await withHostCapacityV1({directory,environment,policy,control:control(),sample,write:()=>undefined,request:{id:newHostCapacityIdV1(),operation:"graph-plan",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:fixture.megabytes,perJobMegabytes:0,cpuPerJob:1,retainReservation:true}},async grant=>{
    expect(seen.some((m:any)=>m?.type==="entered")).toBe(false);expect(verifyHostCapacityAttachmentV1(environment,grant.id,child.pid!,policy,grant.reservedMegabytes)).toBe(false);let released=0;const port=endpoint(child),selected=mode==="stop-fail"?{...port,send:()=>true,stop:async()=>{throw Error("stop failed");}}:mode==="cancel"||mode==="timeout"?{...port,send:()=>true}:mode==="bad-ack"?{...port,listen:(handler:(message:unknown)=>void)=>port.listen((message:any)=>handler(message?.kind==="capacity-verified"?{...message,pid:message.pid+1}:message))}:port,pending=handoffCapacityV1(original,phase,mode==="invalid-grant"?{...grant,id:"not-live-grant"}:grant,environment,policy,selected,()=>{released++;},mode==="timeout"?50:fixture.timeoutMilliseconds,nonce);
    if(mode==="stop-fail"){controller.abort(Error(fixture.cancelReason));await expect(pending).rejects.toThrow("capacity remains held");expect(released).toBe(0);expect(readdirSync(join(directory,"grants")).some(n=>n.endsWith(".json"))).toBe(true);await port.stop();}else if(mode==="cancel"){controller.abort(Error(fixture.cancelReason));await expect(pending).rejects.toThrow(fixture.cancelReason);expect(released).toBe(1);}else if(mode==="bad-ack"){await expect(pending).rejects.toThrow("worker-capacity-acknowledgement-mismatch");expect(released).toBe(1);}else if(mode==="timeout"||mode==="invalid-grant"){await expect(pending).rejects.toThrow(mode==="timeout"?"worker-capacity-acknowledgement-timed-out":"independent-live-graph-grant-required");expect(released).toBe(1);}else{await pending;await entered.promise;expect(verifyHostCapacityAttachmentV1(environment,grant.id,child.pid!,policy,grant.reservedMegabytes)).toBe(true);expect(verifyHostCapacityAttachmentV1(environment,grant.id,child.pid!+1,policy,grant.reservedMegabytes)).toBe(false);expect(verifyHostCapacityAttachmentV1(environment,grant.id,child.pid!,policy,grant.reservedMegabytes+1)).toBe(false);expect(released).toBe(0);expect(seen.some((m:any)=>m?.type==="entered")).toBe(true);await port.stop();}
   });
  });expect(!existsSync(join(directory,"grants"))||readdirSync(join(directory,"grants")).filter(n=>n.endsWith(".json")).length===0).toBe(true);}finally{await endpoint(child).stop();rmSync(directory,{recursive:true,force:true});}
 }
},15000);

test("an independently admitted worker completes while the ordinary slice slot is held",async()=>{
 const directory=mkdtempSync(join(realpathSync(generated),"independent-")),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},started=Promise.withResolvers<EventEmitter>();
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused"),maximum:1,hostMegabytes:8192,pressure:()=>({sample:()=>({tripped:false})}),reaper:{reap:async()=>0,killNow:()=>undefined},createWorker:()=>{const child=Object.assign(new EventEmitter(),{terminate:async()=>undefined});started.resolve(child);return child;}} as never);
 const ordinary=pool.run({root:"/whole"});let child:ChildProcess|undefined;
 try{
  const busy=await started.promise;expect(pool.stats()).toMatchObject({active:1,started:1});
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:independent",maximumElapsedMilliseconds:0},{},Date.now()),async original=>{
   const phase=createIssuedResourceControlV1(original,"fixture:independent",0);
   const answer=await runIndependentCapacityWorkerV1(original,phase,{environment,policy,megabytes:fixture.megabytes,timeoutMilliseconds:fixture.timeoutMilliseconds,sample,write:()=>undefined},nonce=>{
    child=worker(directory,nonce);const port=endpoint(child),result=new Promise<string>(resolve=>child!.on("message",(message:any)=>{if(message?.type==="entered")resolve("selected");})),gone=new Promise<void>(resolve=>child!.once("exit",()=>resolve()));return{...port,result,gone};
   });
   expect(answer).toBe("selected");expect(pool.stats()).toMatchObject({active:1,started:1});expect(!existsSync(join(directory,"grants"))||readdirSync(join(directory,"grants")).filter(n=>n.endsWith(".json")).length===0).toBe(true);
  });
  busy.emit("message",{type:"done",graph:{}});await ordinary;
 }finally{if(child)await endpoint(child).stop();await pool.close();rmSync(directory,{recursive:true,force:true});}
},15000);

test("independent cancellation retains the grant until its child is stopped",async()=>{
 const directory=mkdtempSync(join(realpathSync(generated),"independent-cancel-")),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},entered=Promise.withResolvers<void>(),stopping=Promise.withResolvers<void>(),allowStop=Promise.withResolvers<void>();let child:ChildProcess|undefined;
 try{await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:independent-cancel",maximumElapsedMilliseconds:0},{},Date.now()),async original=>{
  const abort=new AbortController(),phase=createIssuedResourceControlV1(original,"fixture:independent-cancel",0,abort.signal),reason=Error("independent cancelled");
  const run=runIndependentCapacityWorkerV1(original,phase,{environment,policy,megabytes:fixture.megabytes,timeoutMilliseconds:fixture.timeoutMilliseconds,sample,write:()=>undefined},nonce=>{
   child=worker(directory,nonce);const port=endpoint(child),gone=new Promise<void>(resolve=>child!.once("exit",()=>resolve()));child.on("message",(message:any)=>{if(message?.type==="entered")entered.resolve();});return{...port,stop:async()=>{stopping.resolve();await allowStop.promise;await port.stop();},gone,result:new Promise<never>(()=>{})};
  });void run.catch(()=>undefined);await entered.promise;abort.abort(reason);await stopping.promise;expect(readdirSync(join(directory,"grants")).some(name=>name.endsWith(".json"))).toBe(true);expect(child?.exitCode).toBeNull();allowStop.resolve();await expect(run).rejects.toBe(reason);expect(!existsSync(join(directory,"grants"))||readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json")).length===0).toBe(true);
 });}finally{allowStop.resolve();if(child)await endpoint(child).stop();rmSync(directory,{recursive:true,force:true});}
},15000);

test("independent dispatch refuses capacity bypass before a child starts",async()=>{
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:independent-disabled",maximumElapsedMilliseconds:0},{},Date.now()),async original=>{
  const phase=createIssuedResourceControlV1(original,"fixture:independent-disabled",0);let spawned=0;
  await expect(runIndependentCapacityWorkerV1(original,phase,{environment:{LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY:"off"},policy,megabytes:fixture.megabytes,timeoutMilliseconds:fixture.timeoutMilliseconds},()=>{spawned++;throw Error("unexpected spawn");})).rejects.toThrow("independent-graph-capacity-required");expect(spawned).toBe(0);
 });
});

test("an independently admitted worker that exits without a result releases its grant",async()=>{
 const directory=mkdtempSync(join(realpathSync(generated),"independent-exit-")),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory};let child:ChildProcess|undefined;
 try{await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:independent-exit",maximumElapsedMilliseconds:0},{},Date.now()),async original=>{
  const phase=createIssuedResourceControlV1(original,"fixture:independent-exit",0);
  await expect(runIndependentCapacityWorkerV1(original,phase,{environment,policy,megabytes:fixture.megabytes,timeoutMilliseconds:fixture.timeoutMilliseconds,sample,write:()=>undefined},nonce=>{
   child=worker(directory,nonce);const port=endpoint(child),gone=new Promise<void>(resolve=>child!.once("exit",()=>resolve()));child.on("message",(message:any)=>{if(message?.type==="entered")child!.kill();});return{...port,gone,result:new Promise<never>(()=>{})};
  })).rejects.toThrow("independent-worker-exited-before-settlement");
  expect(!existsSync(join(directory,"grants"))||readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json")).length===0).toBe(true);
 });}finally{if(child)await endpoint(child).stop();rmSync(directory,{recursive:true,force:true});}
},15000);
