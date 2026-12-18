import {sampleHostVolumeFreeV1,type HostStatfsV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/💾️free/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import policy from "../🔣️policy.json" with {type:"json"};
import recoverySchema from "../../../../../🏗️build/🌡️host-capacity/🧹️disk-recovery/🧬️schema/🔣️.json" with {type:"json"};
import {NativeBuildReserveShortfallV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🟦️.ts";

/** 🛡️ The host floor of the policy: a share of the volume, never below the minimum and never above the maximum, so the floor grows with a small disk and stops growing on a large one. */
export type RepositoryHostFloorV1=Readonly<{minimumBytes:number;volumePercent:number;maximumBytes:number}>;
/** 🛡️ The budget of a directory partition: how it is metered and how often a full disk reclaims and retries. */
export type RepositoryBudgetRuleV1=Readonly<{meter:"native-directory";reliefAttempts:number}>;
/** 🛡️ The bytes and the number of lanes that snapshot clones may hold together. */
export type RepositoryLaneBudgetV1=Readonly<{maximumBytes:number;captureBytes:number;maximumLanes:number}>;
/** 🛡️ Why a write is refused: the host would fall below its floor, or the partition would exceed its budget. */
export type RepositoryAdmissionV1="admitted"|"floor"|"budget";
/** 🛡️ What a failed write does next: done, reclaim and write again, refuse, or let its error through. */
export type RepositoryReliefStepV1="done"|"reclaim-retry"|"refuse"|"throw";
/** 🛡️ A lane capture answer: admitted, or refused by the lane count or by the accounted bytes. */
export type RepositoryLaneAdmissionV1="admitted"|"lanes"|"bytes";

/** 🛡️ The authored host floor. */
export const repositoryHostFloorPolicyV1:RepositoryHostFloorV1=Object.freeze(policy.hostFloor);
/** 🛡️ The authored budget rule. */
export const repositoryBudgetRuleV1:RepositoryBudgetRuleV1=Object.freeze(policy.budget as RepositoryBudgetRuleV1);
/** 🛡️ The authored lane budget. */
export const repositoryLaneBudgetV1:RepositoryLaneBudgetV1=Object.freeze(policy.laneBudget);
/** 🛡️ The bilingual refusal and relief texts. */
export const REPOSITORY_FLOOR_TEXTS_V1=schema.$defs.texts.const;

/** 🛡️ `max(minimumBytes, min(maximumBytes, volumePercent of the volume))`, the free bytes the host always keeps: a tenth of a 256 GB disk, but never more than the maximum on a terabyte disk. Pure and language-agnostic. */
export function repositoryHostFloorBytesV1(volumeBytes:number,floor:RepositoryHostFloorV1=repositoryHostFloorPolicyV1):number{
 return Math.max(floor.minimumBytes,Math.min(floor.maximumBytes,Math.ceil(volumeBytes*floor.volumePercent/100)));
}

/** 🛡️ Admits a write of `incomingBytes` when it leaves the host at or above the floor and the partition within its budget; the floor is judged first, because it protects the host. */
export function repositoryAdmissionV1(input:Readonly<{budgetBytes:number;meteredBytes:number;incomingBytes:number;freeBytes:number;floorBytes:number}>):RepositoryAdmissionV1{
 if(input.freeBytes-input.incomingBytes<input.floorBytes)return "floor";
 return input.meteredBytes+input.incomingBytes>input.budgetBytes?"budget":"admitted";
}

/** 🛡️ The step after an attempt: a write that ran is done, an `ENOSPC` reclaims and retries while attempts remain and the last reclaim freed bytes, any other failure is rethrown. */
export function repositoryReliefStepV1(input:Readonly<{attempt:number;reliefAttempts:number;outcome:"written"|"enospc"|"failed";freedBytes:number}>):RepositoryReliefStepV1{
 if(input.outcome==="written")return "done";
 if(input.outcome==="failed")return "throw";
 return input.attempt>=input.reliefAttempts||input.freedBytes<=0?"refuse":"reclaim-retry";
}

/** 🛡️ Admits a lane capture while the lane count is below its limit and the accounted bytes plus one capture stay within the budget. */
export function repositoryLaneAdmissionV1(input:Readonly<{lanes:number;accountedBytes:number}>,budget:RepositoryLaneBudgetV1=repositoryLaneBudgetV1):RepositoryLaneAdmissionV1{
 if(input.lanes>=budget.maximumLanes)return "lanes";
 return input.accountedBytes+budget.captureBytes>budget.maximumBytes?"bytes":"admitted";
}

/** 🛡️ The free bytes of the host volume of a path and the floor held against them, sampled with `statfs`; `undefined` when the host does not answer. */
export function sampleRepositoryHostFloorV1(path:string,statfs?:HostStatfsV1,floor:RepositoryHostFloorV1=repositoryHostFloorPolicyV1):Readonly<{freeBytes:number;volumeBytes:number;floorBytes:number}>|undefined{
 const sample=sampleHostVolumeFreeV1(path,statfs);
 return sample===undefined?undefined:Object.freeze({...sample,floorBytes:repositoryHostFloorBytesV1(sample.volumeBytes,floor)});
}

/** 🛡️ Whether an error is the disk-full answer of the host. */
export const repositoryDiskFullV1=(error:unknown):boolean=>(error as NodeJS.ErrnoException|undefined)?.code==="ENOSPC"||(error as NodeJS.ErrnoException|undefined)?.code==="EDQUOT";

/**
 * 🛡️ Runs a write; when the host answers disk full, `reclaim` frees bytes (it is asked for `needBytes`) and the write runs again, up to `reliefAttempts` times, then the original error goes through. Cancellation stops before the next attempt and reports each relief.
 * @see repositoryReliefStepV1
 */
export async function withEnospcReliefV1<T>(write:()=>Promise<T>,reclaim:(needBytes:number,signal?:AbortSignal)=>Promise<number>,options:Readonly<{needBytes:number;reliefAttempts?:number;signal?:AbortSignal;report?:(freedBytes:number)=>void}>):Promise<T>{
 const reliefAttempts=options.reliefAttempts??recoverySchema.definitions.Policy.const.writeReliefAttempts;
 for(let attempt=0;;attempt++){
  options.signal?.throwIfAborted();
  try{return await write();}
  catch(error){
   if(error instanceof NativeBuildReserveShortfallV1||!repositoryDiskFullV1(error))throw error;
   if(attempt>=reliefAttempts)throw error;
   options.signal?.throwIfAborted();
   const freed=await reclaim(options.needBytes,options.signal);
   if(repositoryReliefStepV1({attempt,reliefAttempts,outcome:"enospc",freedBytes:freed})!=="reclaim-retry")throw error;
   options.report?.(freed);
  }
 }
}
