import {readFileSync} from "node:fs";
import policyV1 from "../🔣️.json" with {type:"json"};
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../🌡️host-capacity/🎛️control/🟦️.ts";
import {hostCapacityDirectoryV1,hostGateLineageV1,learnableHostRunV1,newHostCapacityIdV1,readHostEstimateStoreV1,recordHostOutcomeV1,requireHostCapacityV1,updateHostEstimateStoreV1,withHostCapacityV1,type HostEstimateStoreV1,type HostRequestV1,type HostRunV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import {estimateHostRatioV1,hostOutgrownFixedMegabytesV1,measuredHostPeakV1,rampHostRequestV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts";
import {hostRunRoomMegabytesV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {typecheckHeapMegabytesV1,typecheckHeapOptionsV1} from "../🧠️heap/🟦️.ts";
import {refuseTypecheckV1} from "../📖️texts/🟦️.ts";
import {hostProfileV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪞️profile/🟦️.ts";

/** 🎫️ What one compiler run books: the megabytes, where they come from and the most this machine can ever grant. */
export type TypecheckBookingV1=Readonly<{megabytes:number;source:"first-run"|"outgrown"|"measured";roomMegabytes:number;fits:boolean}>;

/** ⚖️ Books what a type check may really use, never a share of a flat default: the peak its class measured plus margin; while it has measured too little, the largest peak it held when that is above the declared first-run megabytes; else that declared default, cut to what the machine can grant (a default is no evidence that a check needs more).
 * @see ./🧪️tests/🔣️.json */
export function typecheckBookingV1(input:Readonly<{store:HostEstimateStoreV1;lineage:readonly string[];totalMegabytes:number;nowMs:number}>):TypecheckBookingV1{
 const policy=BUILD_HOST_CAPACITY_POLICY_V1,{firstRunMegabytes,minimumMegabytes}=policyV1.compiler.capacity,roomMegabytes=hostRunRoomMegabytesV1(policy,{totalMegabytes:input.totalMegabytes});
 const measured=measuredHostPeakV1(policy,input.store,input.lineage,input.nowMs),outgrown=hostOutgrownFixedMegabytesV1(policy,input.store,input.lineage,firstRunMegabytes,Number.MAX_SAFE_INTEGER);
 const [megabytes,source]=measured!==undefined?[Math.max(minimumMegabytes,measured),"measured" as const]:outgrown>firstRunMegabytes?[outgrown,"outgrown" as const]:[Math.min(firstRunMegabytes,roomMegabytes),"first-run" as const];
 return Object.freeze({megabytes,source,roomMegabytes,fits:megabytes<=roomMegabytes});
}

/** 🎟️ Admits one compiler process and passes its actual grant only to that process tree, with a heap ceiling inside the grant. A booking this machine cannot grant in full starts no compiler; a nested grant is sized by its owner. */
export async function withTypecheckCompilerCapacityV1<T>(environment:NodeJS.ProcessEnv,signal:AbortSignal|undefined,body:(environment:NodeJS.ProcessEnv,signal:AbortSignal)=>Promise<T>,hold:typeof withHostCapacityV1=withHostCapacityV1,selectedFiles?:number):Promise<T>{
 signal?.throwIfAborted();
 const controller=new AbortController(),forward=()=>controller.abort(signal?.reason);
 signal?.addEventListener("abort",forward,{once:true});
 const control={signal:controller.signal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))};
 const policy=BUILD_HOST_CAPACITY_POLICY_V1,directory=hostCapacityDirectoryV1(environment),host=hostProfileV1(environment),small=selectedFiles!==undefined&&selectedFiles<=policyV1.compiler.small.maximumFiles,lineage=small?Object.freeze(["gate-typecheck-small"]):hostGateLineageV1("typecheck"),cold=policy.gates.typecheck;
 const store=readHostEstimateStoreV1(directory),nowMs=Date.now(),booking=typecheckBookingV1({store,lineage,totalMegabytes:host.totalMegabytes,nowMs});
 const declared=requireHostCapacityV1<HostRequestV1>("Request",Object.freeze({id:newHostCapacityIdV1(),operation:"exec",priority:"batch",label:"typecheck compiler",minimumJobs:1,preferredJobs:1,fixedMegabytes:booking.megabytes,minimumMegabytes:booking.megabytes,perJobMegabytes:0,cpuPerJob:cold.cpu,retainReservation:true}));
 const request=rampHostRequestV1(declared,declared,estimateHostRatioV1(policy,store,lineage,nowMs),booking.source==="measured");
 const learn=async(run:HostRunV1):Promise<void>=>{if(!learnableHostRunV1(run.status,{limited:run.limited===true,pressured:run.pressured===true,overran:run.peakMegabytes>booking.megabytes}))return;await updateHostEstimateStoreV1(directory,policy,store=>recordHostOutcomeV1(policy,store,lineage,{operation:"exec",jobs:run.jobs,peakMegabytes:Math.min(run.peakMegabytes,booking.roomMegabytes),defaultMegabytes:cold.megabytes,activeMilliseconds:run.activeMilliseconds,peakAtMilliseconds:run.peakAtMilliseconds,endedAtMs:run.endedAtMs,keepPeak:true}),{now:Date.now});};
 try{
  if(!booking.fits)throw refuseTypecheckV1("refused","capacity.never-fits",{megabytes:booking.megabytes,room:booking.roomMegabytes,total:host.totalMegabytes});
  return await hold({directory,policy,request,control,environment,learn},handle=>{
   const granted=handle.reservedMegabytes>0&&!handle.bypassed?handle.reservedMegabytes:booking.megabytes;
   if(!handle.inherited&&granted<booking.megabytes)throw refuseTypecheckV1("refused","capacity.short-grant",{megabytes:booking.megabytes,granted});
   const child={...environment,...handle.environment},heap=Math.min(typecheckHeapMegabytesV1(policyV1,host.totalMegabytes),granted);
   return body({...child,NODE_OPTIONS:typecheckHeapOptionsV1(child.NODE_OPTIONS??"",heap)},handle.preempted?AbortSignal.any([control.signal,handle.preempted]):control.signal);
  });
 }
 finally{signal?.removeEventListener("abort",forward);}
}

/** 🔢️ How many files a selection configuration names (`files` of the configuration the compiler is given), `undefined` when it names none or cannot be read: the size of a check is what it is told to check, never a guess.
 * @see ../🔣️.json `compiler.small` */
export function typecheckSelectionFilesV1(configuration:string):number|undefined{
 try{const files=(JSON.parse(readFileSync(configuration,"utf8")) as {files?:unknown}).files;return Array.isArray(files)?files.length:undefined;}catch{return undefined;}
}
