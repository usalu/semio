import {BUILD_HOST_CAPACITY_POLICY_V1,createCapacityControlV1} from "../../🌡️host-capacity/🎛️control/🟦️.ts";
import {hostCapacityDirectoryV1,hostClassBoundV1,hostFloorMegabytesV1,hostLearnCeilingV1,hostProfileV1,learnableHostRunV1,newHostCapacityIdV1,readHostEstimateStoreV1,recordHostOutcomeV1,sizeHostRequestV1,updateHostEstimateStoreV1,withHostCapacityV1,type HostCapacityPolicyV1,type HostCapacityPortsV1,type HostRunV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";

/** 🛂️ What a local test run is told by the capacity gate: the environment that carries its grant (children inherit it, so the host warden finds the grant of their tree) and the megabytes booked for it. */
export type TestFileGrantV1=Readonly<{environment:Readonly<Record<string,string>>;megabytes:number}>;

/** 🛂️ Runs `body` under a capacity grant, queueing like every other repo work; a port so tests replace the gate. */
export type TestFileCapacityV1=<T>(suite:string,environment:NodeJS.ProcessEnv,body:(grant:TestFileGrantV1)=>Promise<T>)=>Promise<T>;

/** ⚙️ What a capacity gate of test files may be told: the policy, the grant directory, the gate ports and the notice line writer; tests replace them. */
export type TestFileCapacityPortsV1=Readonly<{policy?:HostCapacityPolicyV1;directory?:string;gate?:HostCapacityPortsV1;write?:(line:string)=>void;now?:()=>number;totalMegabytes?:number}>;

/** 🔢️ The megabytes a suite books: the peak its earlier local runs measured (never below the operation's minimum, never above the machine's share), else the operation's declared size.
 * @see ../../🔣️policy.json */
export function testFileBookingV1(policy:HostCapacityPolicyV1,lineage:readonly string[],input:Readonly<{declared:number;minimum:number;capacity:number;store:Parameters<typeof hostClassBoundV1>[1];now:number}>):number{
 const bound=hostClassBoundV1(policy,input.store,lineage,input.now),share=Math.max(input.minimum,Math.floor(input.capacity*policy.estimates.maximumShareBasisPoints/10000));
 return Math.min(share,bound.source==="measured"?Math.max(input.minimum,bound.megabytes):input.declared);
}

/** 🏗️ Builds the capacity gate of a local test run: a retained reservation of the `test-file` operation, sized from the suite's learned peak, held while the child runs and learned from its outcome, so the host warden never meets a test tree without a grant. */
export function createTestFileCapacityV1(ports:TestFileCapacityPortsV1={}):TestFileCapacityV1{
 return async (suite,environment,body)=>{
  const policy=ports.policy??BUILD_HOST_CAPACITY_POLICY_V1,host=hostProfileV1(environment),sized=sizeHostRequestV1(policy,{id:newHostCapacityIdV1(),operation:"test-file",host,environment});
  if(sized===undefined)return body({environment:{},megabytes:0});
  const directory=ports.directory??hostCapacityDirectoryV1(environment),now=ports.now??Date.now,lineage=["test-file","test-file:"+suite],capacity=Math.max(0,(ports.totalMegabytes??host.totalMegabytes)-hostFloorMegabytesV1(policy,host));
  const megabytes=testFileBookingV1(policy,lineage,{declared:sized.fixedMegabytes,minimum:sized.minimumMegabytes??sized.fixedMegabytes,capacity,store:readHostEstimateStoreV1(directory),now:now()}),request={...sized,fixedMegabytes:megabytes,retainReservation:true,label:"test-file "+suite.slice(0,100)};
  let failed=false;
  const learn=async (run:HostRunV1):Promise<void>=>{
   if(failed||!learnableHostRunV1(run.status,{limited:run.limited===true,pressured:run.pressured===true}))return;
   await updateHostEstimateStoreV1(directory,policy,store=>recordHostOutcomeV1(policy,store,lineage,{operation:"test-file",jobs:1,peakMegabytes:Math.min(run.peakMegabytes,hostLearnCeilingV1(policy,capacity)),defaultMegabytes:Math.max(1,megabytes),activeMilliseconds:run.activeMilliseconds,peakAtMilliseconds:run.peakAtMilliseconds,endedAtMs:run.endedAtMs,keepPeak:true}),{now:Date.now});
  };
  const waiting=createCapacityControlV1();
  try{
   return await withHostCapacityV1({...ports.gate,directory,policy,request,control:waiting.control,environment,learn,write:ports.write??(line=>{process.stderr.write(line+"\n");})},async handle=>{
    try{return await body({environment:handle.environment,megabytes:handle.plan.memoryMegabytes});}
    catch(error){failed=true;throw error;}
   });
  }finally{waiting.dispose();}
 };
}

