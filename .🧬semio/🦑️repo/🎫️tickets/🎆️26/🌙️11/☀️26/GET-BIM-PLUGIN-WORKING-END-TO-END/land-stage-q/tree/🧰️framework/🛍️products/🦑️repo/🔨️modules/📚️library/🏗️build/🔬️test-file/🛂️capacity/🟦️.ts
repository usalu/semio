import {BUILD_HOST_CAPACITY_POLICY_V1,createCapacityControlV1} from "../../🌡️host-capacity/🎛️control/🟦️.ts";
import {buildCapacityAskV1} from "../../🌡️host-capacity/🟦️.ts";
import {parseBuildInvocationV1} from "../../🧭️invocation/🟦️.ts";
import {HOST_POLICY_V1} from "../../🏡️resident/📨️protocol/🎚️policy/🟨️.mjs";
import {sliceCeilingMegabytesV1} from "../../🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs";
import {learnedHostSlicePeakV1} from "../../🗓️scheduler/📈️learn/🟦️.ts";
import {cargoGrantFloorV1,cargoOrchestrationMegabytesV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts";
import {hostCapacityDirectoryV1,hostClassBoundV1,hostFloorMegabytesV1,hostLearnCeilingV1,hostProfileV1,hostRunAfterNeedV1,learnableHostRunV1,newHostCapacityIdV1,readHostEstimateStoreV1,recordHostOutcomeV1,sizeHostRequestV1,updateHostEstimateStoreV1,withHostCapacityV1,type HostCapacityPolicyV1,type HostCapacityPortsV1,type HostRunV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";

/** 🛂️ What a local test run is told by the capacity gate: the environment that carries its grant (children inherit it, so the host warden finds the grant of their tree) and the megabytes booked for it. */
export type TestFileGrantV1=Readonly<{environment:Readonly<Record<string,string>>;megabytes:number}>;

/** 🛂️ The wait for a grant: with `milliseconds`, after that long without admission the wait ends with a {@link TestFileCapacityExpiredV1}; without it the request queues for as long as the host needs, and only `signal` ends it (a landing gate must never fail because the host is busy). The body never starts then, and the wait never counts against what the body is allowed to run. `queuedSinceMs` is when the caller first queued (the gate of a landing queues once for all its files): the request takes its place in the line at that time instead of behind every newer arrival. */
export type TestFileCapacityWaitV1=Readonly<{milliseconds?:number;signal?:AbortSignal;queuedSinceMs?:number}>;

/** ⏳️ A wait for a capacity grant that outlasted its bound: nothing ran. `waitedMs` is how long it waited, `holder` the last wait line the gate printed (who it waited behind). */
export class TestFileCapacityExpiredV1 extends Error{
 readonly code="capacity-wait-expired";
 constructor(readonly waitedMs:number,readonly holder:string){super("capacity-wait-expired after "+waitedMs+" ms: "+holder);}
}

/** 🛂️ Runs `body` under a capacity grant, queueing like every other repo work, for at most `wait.milliseconds` before the grant is held; a port so tests replace the gate. A declared nested Repo command supplies the arguments needed to reserve its native or graph orchestration. */
export type TestFileCapacityV1=<T>(suite:string,environment:NodeJS.ProcessEnv,body:(grant:TestFileGrantV1)=>Promise<T>,nestedArguments?:readonly string[],wait?:TestFileCapacityWaitV1)=>Promise<T>;

/** ⚙️ What a capacity gate of test files may be told: the policy, the grant directory, the gate ports and the notice line writer; tests replace them. */
export type TestFileCapacityPortsV1=Readonly<{policy?:HostCapacityPolicyV1;directory?:string;gate?:HostCapacityPortsV1;write?:(line:string)=>void;now?:()=>number;totalMegabytes?:number;hold?:typeof withHostCapacityV1}>;

/** 🔢️ The megabytes a suite books: the peak its earlier local runs measured (never below the operation's minimum, never above the machine's share), else the operation's declared size.
 * @see ../../🔣️policy.json */
export function testFileBookingV1(policy:HostCapacityPolicyV1,lineage:readonly string[],input:Readonly<{declared:number;minimum:number;capacity:number;store:Parameters<typeof hostClassBoundV1>[1];now:number}>):number{
 const bound=hostClassBoundV1(policy,input.store,lineage,input.now),share=Math.max(input.minimum,Math.floor(input.capacity*policy.estimates.maximumShareBasisPoints/10000));
 return Math.min(share,bound.source==="measured"?Math.max(input.minimum,bound.megabytes):input.declared);
}

/** 🦀️ The megabytes a cargo-routed test file must book: the nested `repo cargo` reserves its orchestration inside the grant of the test file (the declared size, grown by the unit count its class last planned), so a smaller grant fails there with `cargo-orchestration-grant`. */
export function testFileCargoFloorV1(policy:HostCapacityPolicyV1,directory:string,args:readonly string[],environment:NodeJS.ProcessEnv):number{
 const fixed=policy.operations.find(row=>row.name==="cargo")?.fixedMegabytes??0;
 try{
  const ask=buildCapacityAskV1(parseBuildInvocationV1(args,environment).args,environment,policy);
  return ask===undefined?cargoOrchestrationMegabytesV1(fixed,undefined):cargoGrantFloorV1(fixed,directory,ask.lineage);
 }catch{return cargoOrchestrationMegabytesV1(fixed,undefined);}
}

/** 📏️ Resolves the same live booking for scheduler admission and the capacity gate. */
export function prepareTestFileCapacityV1(suite:string,environment:NodeJS.ProcessEnv,nestedArguments?:readonly string[],ports:TestFileCapacityPortsV1={}){
 const policy=ports.policy??BUILD_HOST_CAPACITY_POLICY_V1,host=hostProfileV1(environment),sized=sizeHostRequestV1(policy,{id:newHostCapacityIdV1(),operation:"test-file",host,environment});if(sized===undefined)return undefined;
 const directory=ports.directory??hostCapacityDirectoryV1(environment),now=ports.now??Date.now,lineage=["test-file","test-file:"+suite];
 const capacity=Math.max(0,(ports.totalMegabytes??host.totalMegabytes)-hostFloorMegabytesV1(policy,host)),minimum=sized.minimumMegabytes??sized.fixedMegabytes;
 const megabytes=testFileBookingV1(policy,lineage,{declared:sized.fixedMegabytes,minimum,capacity,store:readHostEstimateStoreV1(directory),now:now()});
 let fixedMegabytes=megabytes,minimumMegabytes=minimum;
 if(nestedArguments?.[0]==="run"){
  const {minimumMegabytes:graphFloor,hostCapBasisPoints,maximumMegabytes}=HOST_POLICY_V1.sliceHostElasticity;
  const ceiling=sliceCeilingMegabytesV1({hostMegabytes:host.totalMegabytes,hostCapBasisPoints,maximumMegabytes});
  const learnedTasks=learnedHostSlicePeakV1(environment,ceiling,now,undefined,"tasks"),graphPeak=Math.max(graphFloor,HOST_POLICY_V1.sliceUnlearnedMegabytes,learnedTasks>0?learnedTasks:HOST_POLICY_V1.sliceHostElasticity.unmeasuredMegabytes);
  minimumMegabytes=minimum+graphFloor;
  fixedMegabytes=Math.max(megabytes,minimum+graphPeak);
 }else if(nestedArguments!==undefined){
  const cargoFloor=testFileCargoFloorV1(policy,directory,nestedArguments,environment);
  minimumMegabytes=Math.max(minimum,cargoFloor);
  fixedMegabytes=Math.max(megabytes,cargoFloor);
 }
 const request={...sized,fixedMegabytes,minimumMegabytes,retainReservation:true,label:"test-file "+suite.slice(0,100)};
 return{policy,directory,now,lineage,capacity,megabytes,request};
}

/** 🏗️ Builds the capacity gate of a local test run: a retained reservation of the `test-file` operation, sized from the suite's learned peak, held while the child runs and learned from its outcome, so the host warden never meets a test tree without a grant. The wait for the grant has its own bound (`wait`): when it expires the wait is cancelled and {@link TestFileCapacityExpiredV1} thrown, so the caller reports the file not run. */
export function createTestFileCapacityV1(ports:TestFileCapacityPortsV1={}):TestFileCapacityV1{
 return async (suite,environment,body,nestedArguments,wait)=>{
  const prepared=prepareTestFileCapacityV1(suite,environment,nestedArguments,ports);if(prepared===undefined)return body({environment:{},megabytes:0});
  const {policy,directory,now,lineage,capacity,megabytes,request}=prepared;
  let failed=false;
  const learn=async (observed:HostRunV1):Promise<void>=>{
   const run=hostRunAfterNeedV1(observed,observed.needMegabytes);
   if(!learnableHostRunV1(failed?"failed":run.status,{limited:run.limited===true,pressured:run.pressured===true}))return;
   await updateHostEstimateStoreV1(directory,policy,store=>recordHostOutcomeV1(policy,store,lineage,{operation:"test-file",jobs:1,peakMegabytes:Math.min(run.peakMegabytes,hostLearnCeilingV1(policy,capacity)),defaultMegabytes:Math.max(1,megabytes),activeMilliseconds:run.activeMilliseconds,peakAtMilliseconds:run.peakAtMilliseconds,endedAtMs:run.endedAtMs,keepPeak:true}),{now:Date.now});
  };
  const waiting=createCapacityControlV1(),bound=new AbortController(),began=now(),print=ports.write??(line=>{process.stderr.write(line+"\n");});
  let admitted=false,last="";
  const timer=wait?.milliseconds===undefined?undefined:setTimeout(()=>{if(!admitted)bound.abort(new TestFileCapacityExpiredV1(now()-began,last));},wait.milliseconds),control={...waiting.control,signal:AbortSignal.any([waiting.control.signal,bound.signal,...wait?.signal?[wait.signal]:[]])};
  try{
   return await (ports.hold??withHostCapacityV1)({...ports.gate,directory,policy,request:wait?.queuedSinceMs===undefined?request:{...request,queuedSinceMs:wait.queuedSinceMs},control,environment,learn,write:line=>{last=line.trim()||last;print(line);}},async handle=>{
    admitted=true;clearTimeout(timer);
    try{return await body({environment:handle.environment,megabytes:handle.plan.memoryMegabytes});}
    catch(error){failed=true;throw error;}
   });
  }catch(error){
   if(!admitted&&bound.signal.aborted&&bound.signal.reason instanceof TestFileCapacityExpiredV1)throw bound.signal.reason;
   throw error;
  }finally{clearTimeout(timer);waiting.dispose();}
 };
}

