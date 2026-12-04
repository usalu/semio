import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../🌡️host-capacity/🎛️control/🟦️.ts";
import {hostCapacityDirectoryV1,newHostCapacityIdV1,withHostCapacityV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";

/** 🎟️ Admits one compiler process and passes its actual grant only to that process tree. */
export async function withTypecheckCompilerCapacityV1<T>(environment:NodeJS.ProcessEnv,signal:AbortSignal|undefined,body:(environment:NodeJS.ProcessEnv,signal:AbortSignal)=>Promise<T>,hold:typeof withHostCapacityV1=withHostCapacityV1):Promise<T>{
 signal?.throwIfAborted();
 const controller=new AbortController(),forward=()=>controller.abort(signal?.reason);
 signal?.addEventListener("abort",forward,{once:true});
 const control={signal:controller.signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))};
 const policy=BUILD_HOST_CAPACITY_POLICY_V1,request={id:newHostCapacityIdV1(),operation:"exec",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:policy.kinds.check.megabytes,perJobMegabytes:0,cpuPerJob:1,retainReservation:true,label:"typecheck compiler"};
 try{return await hold({directory:hostCapacityDirectoryV1(environment),policy,request,control,environment},handle=>body({...environment,...handle.environment},handle.preempted?AbortSignal.any([control.signal,handle.preempted]):control.signal));}
 finally{signal?.removeEventListener("abort",forward);}
}
