import {hostFloorMegabytesV1,type HostCapacityPolicyV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {newHostCapacityIdV1,tryHoldHostCapacityV1,type HostRunV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import {readHostWardenStateV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {measuredHostPeakV1,hostEstimateLineageV1,learnableHostRunV1,readHostEstimateStoreV1,recordHostOutcomeV1,updateHostEstimateStoreV1,hostLearnCeilingV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts";
import {remoteExecutionNeedMegabytesV1,remoteExecutionNeedSmallestV1,type RemoteExecutionNeedClassV1} from "../../🌡️load/🧮️need/🟦️.ts";
import {admitRemoteExecutionActionV1,remoteExecutionLoadSaturatedV1,remoteExecutionPressureGateV1,remoteExecutionActionMegabytesV1,type RemoteExecutionAdmissionV1,type RemoteExecutionHostViewV1} from "../../🌡️load/🟦️.ts";
import {readReadyStageClaimV1,withReadyStageV1} from "../../🌡️load/🪑️stage-claim/🟦️.ts";
import type {RemoteExecutionReserveV1} from "../../👷️worker/🟦️.ts";

/** 🏷️ The label a fleet job carries in the ledger, so `repo capacity status` names what a lent grant of this machine runs for another one: `fleet:` and the gate class of the job, or `fleet:action` for any other action. */
export const remoteExecutionLeaseLabelV1=(needClass?:RemoteExecutionNeedClassV1):string=>`fleet:${needClass??"action"}`;

/** 🪜️ The class of the learned estimates a fleet job of a gate class teaches and is sized from: `remote-execution` and the gate class, so what a test file held never shapes the typecheck gate. */
export const remoteExecutionLeaseLineageV1=(needClass:RemoteExecutionNeedClassV1):readonly string[]=>hostEstimateLineageV1("remote-execution",needClass);

/** 💾️ The megabytes the grant of a fleet job books: the budget its requester declares when it is a valid one (a test file: its row of the file budget table); else the peak the gate class measured on this machine (`learned`, within the declared bounds); else the default of the class, only for a class never seen; for an action without a gate class the peak its requester declared, else the build kind of the policy. Pure.
 * @see ../../🌡️load/🧮️need/🟦️.ts
 * @see ../../🧪️tests/🎟️lease/🐍️.py */
export const remoteExecutionLeaseMegabytesV1=(task:Readonly<{megabytes:number;needClass?:RemoteExecutionNeedClassV1}>,policy:HostCapacityPolicyV1,learned?:number):number=>{
 return task.needClass===undefined?task.megabytes>0?task.megabytes:remoteExecutionActionMegabytesV1(policy):remoteExecutionNeedMegabytesV1(task.needClass,task.megabytes,undefined,learned);
};

/** 🎓️ The peak this machine measured for the gate class of a fleet job (`undefined` for a class never seen or without a gate class): what the grant of the next job of the class is sized from.
 * @see remoteExecutionLeaseLineageV1 */
export const remoteExecutionLeaseLearnedV1=(directory:string,policy:HostCapacityPolicyV1,needClass:RemoteExecutionNeedClassV1|undefined,nowMs:number):number|undefined=>needClass===undefined?undefined:measuredHostPeakV1(policy,readHostEstimateStoreV1(directory),remoteExecutionLeaseLineageV1(needClass),nowMs);

/** 🔌️ The refusal reason the remote execution protocol knows for a reason of the host capacity gate: everything that is a plain lack of room is `memory`. Pure. */
export const remoteExecutionLeaseRefusalV1=(reason:string):Extract<RemoteExecutionAdmissionV1,{admit:false}>["reason"]=>reason==="fits"||reason==="reduced"||reason==="override"||reason==="shrunk"||reason==="never"||reason==="starved"||reason==="lent"||reason==="session-cap"?"memory":reason as Extract<RemoteExecutionAdmissionV1,{admit:false}>["reason"];

/** 🔭️ Whether the gate of this machine would hold the grant of the smallest gate action right now, without joining its queue: the question the machine answers in its load report (`need.admits`), so a machine whose gate cannot lend even that is busy for the scheduler instead of accepting a job it must refuse. It reads the grants (the leases of the running fleet jobs among them) and the queue of local work, never a count of its own. Pure apart from the view.
 * @see ../../🧪️tests/🎟️lease/🟦️.ts */
export const remoteExecutionLeaseFitsV1=(view:RemoteExecutionHostViewV1,policy:HostCapacityPolicyV1,nowMs:number):boolean=>admitRemoteExecutionActionV1({view,running:0,concurrency:1,nowMs,policy,megabytes:remoteExecutionNeedMegabytesV1(remoteExecutionNeedSmallestV1()),held:[]}).admit;

/** 🧰️ What the lease needs of its machine. */
export type RemoteExecutionLeaseOptionsV1=Readonly<{
 directory:string;policy:HostCapacityPolicyV1;environment:Readonly<Record<string,string|undefined>>;simulated:boolean;
 view:()=>Promise<RemoteExecutionHostViewV1>;now:()=>number;control:Parameters<typeof tryHoldHostCapacityV1>[0]["control"];
}>;

/** 🎟️ The reservation of a worker: every job the fleet gives this machine, a gate action included, holds a grant of the host capacity gate of this machine (operation `remote-execution`, lent class, the megabytes of {@link remoteExecutionLeaseMegabytesV1}, observed from the memory of the job's process group) for as long as it runs. The grant is what `repo capacity status` lists and what the warden reads: the processes below the worker's pid are admitted work, never a heavy tree without a grant. A gate that cannot hold the grant right now (load, pressure, the queue of local work) refuses the job with its reason, and the worker reports itself busy. */
export function createRemoteExecutionLeaseV1(options:RemoteExecutionLeaseOptionsV1):RemoteExecutionReserveV1{
 const {directory,policy,environment,simulated,view,now,control}=options;
 return async(task,run)=>{
  const megabytes=remoteExecutionLeaseMegabytesV1(task,policy,remoteExecutionLeaseLearnedV1(directory,policy,task.needClass,now()));
  const learn=async(run:HostRunV1):Promise<void>=>{
   if(task.needClass===undefined||!learnableHostRunV1(run.status,{pressured:run.pressured===true}))return;
   const lineage=remoteExecutionLeaseLineageV1(task.needClass),host=(await view()).host,capacity=host.totalMegabytes-hostFloorMegabytesV1(policy,host);
   await updateHostEstimateStoreV1(directory,policy,store=>recordHostOutcomeV1(policy,store,lineage,{operation:"remote-execution",jobs:1,peakMegabytes:Math.min(run.peakMegabytes,hostLearnCeilingV1(policy,Math.max(0,capacity))),defaultMegabytes:Math.max(1,megabytes),activeMilliseconds:run.activeMilliseconds,peakAtMilliseconds:run.peakAtMilliseconds,endedAtMs:run.endedAtMs,keepPeak:true}),{now});
  };
  const result=await tryHoldHostCapacityV1({directory,policy,control,environment,now,learn,observe:async()=>task.observedMegabytes(),
   request:{id:newHostCapacityIdV1(),operation:"remote-execution",label:remoteExecutionLeaseLabelV1(task.needClass),priority:"lent",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,retainReservation:true},
   ...simulated?{sample:async()=>({host:{...(await view()).host,atMs:now()} as HostSampleV1,swappedOutMegabytes:null})}:{warden:()=>readHostWardenStateV1(directory)},
   review:(host,grants,at)=>{
    if(remoteExecutionLoadSaturatedV1(host))return "load";
    const pressure=remoteExecutionPressureGateV1(host,megabytes,policy.swap.activeBasisPointsPerSecond);
    if(pressure==="pressure-warn"||pressure==="pressure-critical")return pressure;
    const sample=pressure==="relaxed"?{...host,pressure:"normal" as const}:host;
    return simulated?{host:sample,grants}:withReadyStageV1({host:sample,grants},readReadyStageClaimV1(directory,at),at);
   },
  },handle=>run({id:handle.id,environment:handle.environment}));
  return result.admit?result:{admit:false,reason:remoteExecutionLeaseRefusalV1(result.reason)};
 };
}
