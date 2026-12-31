import {sleepUnlessAborted} from "../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import {hostFloorMegabytesV1,type HostCapacityPolicyV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {newHostCapacityIdV1,tryHoldHostCapacityV1,type HostRunV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import {readHostWardenStateV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {measuredHostPeakV1,hostEstimateLineageV1,learnableHostRunV1,readHostEstimateStoreV1,recordHostOutcomeV1,updateHostEstimateStoreV1,hostLearnCeilingV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts";
import {remoteExecutionNeedMegabytesV1,REMOTE_EXECUTION_NEED_POLICY_V1,type RemoteExecutionLedgerRoomV1,type RemoteExecutionNeedClassV1} from "../../🌡️load/🧮️need/🟦️.ts";
import {admitRemoteExecutionActionV1,remoteExecutionLoadSaturatedV1,remoteExecutionPressureGateV1,remoteExecutionActionMegabytesV1,type RemoteExecutionAdmissionV1,type RemoteExecutionHostViewV1} from "../../🌡️load/🟦️.ts";
import {readReadyStageClaimV1,withReadyStageV1} from "../../🌡️load/🪑️stage-claim/🟦️.ts";
import type {RemoteExecutionReserveV1} from "../../👷️worker/🟦️.ts";
import {attendedV1,personIdleMillisecondsV1,sideBySideClassV1,sideBySideEnvironmentV1} from "./🤝️side-by-side/🟦️.ts";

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

/** 📏️ The largest lent job the gate of this machine would hold right now, without joining its queue, and what limits it: the figure the machine publishes in its load report (`need.ledger`), so the scheduler places on it every job that fits and none that its lease must refuse. The answer is the lease decision itself, asked for sizes in steps of `ledger.stepMegabytes` between the declared bounds of the need policy and bisected (a job that fits stays admitted when it shrinks); 0 names the refusal of the smallest job. The leases of this worker (`owner` is its pid) count by what they hold, because the scheduler charges the part they still grow into. Pure apart from the view.
 * @see ../../🌡️load/🧮️need/🧬️schema/🔣️.json
 * @see ../../🧪️tests/🎟️lease/🟦️.ts */
export function remoteExecutionLeaseRoomV1(view:RemoteExecutionHostViewV1,policy:HostCapacityPolicyV1,nowMs:number,owner?:number):RemoteExecutionLedgerRoomV1{
 const {declared,ledger:{stepMegabytes}}=REMOTE_EXECUTION_NEED_POLICY_V1,sizeOf=(step:number):number=>Math.min(declared.maximumMegabytes,declared.minimumMegabytes+step*stepMegabytes);
 const held={...view,grants:view.grants.map(grant=>grant.operation!=="remote-execution"||grant.pid!==owner?grant:{...grant,reservedMegabytes:grant.observedMegabytes??0,observedMegabytes:grant.observedMegabytes??0})};
 const refusal=(step:number):string|undefined=>{const answer=admitRemoteExecutionActionV1({view:held,running:0,concurrency:1,nowMs,policy,megabytes:sizeOf(step),held:[]});return answer.admit?undefined:answer.reason;};
 let low=-1,high=Math.ceil((declared.maximumMegabytes-declared.minimumMegabytes)/stepMegabytes),limit=refusal(high);
 if(limit===undefined)return {roomMegabytes:declared.maximumMegabytes,limit:"none"};
 while(high-low>1){const middle=(low+high)>>1,reason=refusal(middle);if(reason===undefined)low=middle;else{high=middle;limit=reason;}}
 return {roomMegabytes:low<0?0:sizeOf(low),limit};
}

/** 🧰️ What the lease needs of its machine. */
export type RemoteExecutionLeaseOptionsV1=Readonly<{
 directory:string;policy:HostCapacityPolicyV1;environment:Readonly<Record<string,string|undefined>>;simulated:boolean;
 view:()=>Promise<RemoteExecutionHostViewV1>;personIdle?:()=>Promise<number|null>;now:()=>number;control:Parameters<typeof tryHoldHostCapacityV1>[0]["control"];
}>;

/** 🎟️ The reservation of a worker: every job the fleet gives this machine, a gate action included, holds a grant of the host capacity gate of this machine (operation `remote-execution`, lent class, the megabytes of {@link remoteExecutionLeaseMegabytesV1}, observed from the memory of the job's process group) for as long as it runs. The grant is what `repo capacity status` lists and what the warden reads: the processes below the worker's pid are admitted work, never a heavy tree without a grant. A gate that cannot hold the grant right now (load, pressure, the queue of local work) refuses the job with its reason, and the worker reports itself busy. A ledger that another process writes at this moment answers like a queue: as long as the view of the machine shows nothing that holds the job back, the lease asks again after each pause of `ledger.busyRetryMilliseconds`. A reason that the protocol does not know goes along as `why`.
 * @see ../../🌡️load/🧮️need/🧬️schema/🔣️.json */
export function createRemoteExecutionLeaseV1(options:RemoteExecutionLeaseOptionsV1):RemoteExecutionReserveV1{
 const {directory,policy,environment,simulated,view,now,control}=options;
 const sideBySide=async(needClass:RemoteExecutionNeedClassV1|undefined,megabytes:number):Promise<Parameters<typeof sideBySideEnvironmentV1>[1]|undefined>=>{
  if(needClass===undefined||!sideBySideClassV1(needClass))return undefined;
  const seen=await view(),idleMilliseconds=await (options.personIdle??(simulated?async()=>null:personIdleMillisecondsV1))();
  return {needClass,megabytes,cores:seen.host.cores,attended:attendedV1({idleMilliseconds,grants:seen.grants,waiters:seen.waiters,nowMs:now()})};
 };
 return async(task,run)=>{
  const megabytes=remoteExecutionLeaseMegabytesV1(task,policy,remoteExecutionLeaseLearnedV1(directory,policy,task.needClass,now()));
  const beside=await sideBySide(task.needClass,megabytes);
  const learn=async(run:HostRunV1):Promise<void>=>{
   if(task.needClass===undefined||!learnableHostRunV1(run.status,{pressured:run.pressured===true}))return;
   const lineage=remoteExecutionLeaseLineageV1(task.needClass),host=(await view()).host,capacity=host.totalMegabytes-hostFloorMegabytesV1(policy,host);
   await updateHostEstimateStoreV1(directory,policy,store=>recordHostOutcomeV1(policy,store,lineage,{operation:"remote-execution",jobs:1,peakMegabytes:Math.min(run.peakMegabytes,hostLearnCeilingV1(policy,Math.max(0,capacity))),defaultMegabytes:Math.max(1,megabytes),activeMilliseconds:run.activeMilliseconds,peakAtMilliseconds:run.peakAtMilliseconds,endedAtMs:run.endedAtMs,keepPeak:true}),{now});
  };
  const hold=()=>tryHoldHostCapacityV1({directory,policy,control,environment,now,learn,observe:async()=>task.observedMegabytes(),
   request:{id:newHostCapacityIdV1(),operation:"remote-execution",label:remoteExecutionLeaseLabelV1(task.needClass),priority:"lent",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,retainReservation:true},
   ...simulated?{sample:async()=>({host:{...(await view()).host,atMs:now()} as HostSampleV1,swappedOutMegabytes:null})}:{warden:()=>readHostWardenStateV1(directory)},
   review:(host,grants,at)=>{
    if(remoteExecutionLoadSaturatedV1(host))return "load";
    const pressure=remoteExecutionPressureGateV1(host,megabytes,policy.swap.activeBasisPointsPerSecond);
    if(pressure==="pressure-warn"||pressure==="pressure-critical")return pressure;
    const sample=pressure==="relaxed"?{...host,pressure:"normal" as const}:host;
    return simulated?{host:sample,grants}:withReadyStageV1({host:sample,grants},readReadyStageClaimV1(directory,at),at);
   },
  },handle=>run({id:handle.id,environment:beside===undefined?handle.environment:sideBySideEnvironmentV1(handle.environment,beside),megabytes}));
  let result=await hold();
  for(const pause of REMOTE_EXECUTION_NEED_POLICY_V1.ledger.busyRetryMilliseconds){
   if(result.admit||result.reason!=="queue-order"||control.signal.aborted)break;
   const seen=admitRemoteExecutionActionV1({view:await view(),running:0,concurrency:1,nowMs:now(),policy,megabytes,held:[]});
   if(!seen.admit)break;
   await sleepUnlessAborted(pause,control.signal);
   if(!control.signal.aborted)result=await hold();
  }
  if(result.admit)return result;
  const reason=remoteExecutionLeaseRefusalV1(result.reason);
  return {admit:false,reason,...reason===result.reason?{}:{why:result.reason}};
 };
}
