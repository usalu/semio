import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../🌡️host-capacity/🎛️control/🟦️.ts";
import {hostCapacityDirectoryV1,hostFloorMegabytesV1,hostGateLineageV1,hostLearnCeilingV1,learnableHostRunV1,newHostCapacityIdV1,readHostEstimateStoreV1,recordHostOutcomeV1,sizeGateRequestV1,updateHostEstimateStoreV1,withHostCapacityV1,type HostRunV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import {hostProfileV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪞️profile/🟦️.ts";

/** 🎟️ Admits one compiler process and passes its actual grant only to that process tree. */
export async function withTypecheckCompilerCapacityV1<T>(environment:NodeJS.ProcessEnv,signal:AbortSignal|undefined,body:(environment:NodeJS.ProcessEnv,signal:AbortSignal)=>Promise<T>,hold:typeof withHostCapacityV1=withHostCapacityV1):Promise<T>{
 signal?.throwIfAborted();
 const controller=new AbortController(),forward=()=>controller.abort(signal?.reason);
 signal?.addEventListener("abort",forward,{once:true});
 const control={signal:controller.signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))};
 const policy=BUILD_HOST_CAPACITY_POLICY_V1,directory=hostCapacityDirectoryV1(environment),host=hostProfileV1(environment),capacity=Math.max(0,host.totalMegabytes-hostFloorMegabytesV1(policy,host)),request=sizeGateRequestV1(policy,readHostEstimateStoreV1(directory),"typecheck",{id:newHostCapacityIdV1(),operation:"exec",priority:"batch",label:"typecheck compiler"},capacity,Date.now());
 const learn=async(run:HostRunV1):Promise<void>=>{if(!learnableHostRunV1(run.status,{limited:run.limited===true,pressured:run.pressured===true}))return;await updateHostEstimateStoreV1(directory,policy,store=>recordHostOutcomeV1(policy,store,hostGateLineageV1("typecheck"),{operation:"exec",jobs:run.jobs,peakMegabytes:Math.min(run.peakMegabytes,hostLearnCeilingV1(policy,capacity)),defaultMegabytes:policy.gates.typecheck.megabytes,activeMilliseconds:run.activeMilliseconds,peakAtMilliseconds:run.peakAtMilliseconds,endedAtMs:run.endedAtMs,keepPeak:true}),{now:Date.now});};
 try{return await hold({directory,policy,request,control,environment,learn},handle=>body({...environment,...handle.environment},handle.preempted?AbortSignal.any([control.signal,handle.preempted]):control.signal));}
 finally{signal?.removeEventListener("abort",forward);}
}
