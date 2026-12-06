import {HostWardenCancelledErrorV1,retryAfterHostWardenCancelV1,type HostWardenRetryOptionsV1} from "../../../🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {withContainedIssuedResourceControlV1} from "../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";

/** 🧯️ Selects only cancellations of this failed, still-owned Cargo attempt. */
export function cargoWardenCancelsV1<T extends Readonly<{pid:number;ancestors:readonly number[];atMs:number}>>(pid:number,startedMs:number,status:number,aborted:boolean,records:readonly T[]):readonly T[]{
 return status===0||aborted?[]:records.filter(record=>record.atMs>=startedMs&&(record.pid===pid||record.ancestors.includes(pid)));
}
/** 🪪️ Selects only the Warden cancellation of the exact observed planning process. */
export function cargoPlanningWardenCancelsV1<T extends Readonly<{pid:number;start:string;atMs:number}>>(child:Readonly<{pid:number;start:string}>|undefined,startedMs:number,signal:string|null,aborted:boolean,records:readonly T[]):readonly T[]{
 return !child||!child.start||signal!=="SIGTERM"||aborted?[]:records.filter(record=>record.pid===child.pid&&record.start===child.start&&record.atMs>=startedMs);
}
/** 🔐️ Authenticates the exact signalled Cargo child of an unpublished warm pass. */
export function componentPassWardenCancelV1(child:Readonly<{pid:number;start:string}>|undefined,startedMs:number,endedMs:number,signal:string|null,aborted:boolean,eligible:boolean,record:Readonly<{pid:number;start:string;atMs:number}>|null):boolean{
 return !!child&&!!child.start&&(signal==="SIGTERM"||signal==="SIGKILL")&&!aborted&&eligible&&!!record&&record.pid===child.pid&&record.start===child.start&&record.atMs>=startedMs&&record.atMs<=endedMs;
}
/** 🧾️ Accepts only completed bookkeeping for the failed unlinked pass. */
export function componentPassReplayStagesV1(pass:string,stages:readonly Readonly<{component:string;stage:string;ok:boolean}>[]):boolean{
 return stages.every(row=>row.component===pass&&row.ok&&(row.stage==="provenance"||row.stage==="reclaim"));
}
/** 🔁️ Rechecks the held plan and creates a fresh capture for every admitted attempt. */
export function retryCargoArtifactAttemptV1<T>(recheck:()=>Promise<void>,capture:()=>Promise<T|HostWardenCancelledErrorV1>,options:HostWardenRetryOptionsV1):Promise<T>{
 return retryAfterHostWardenCancelV1(async()=>{await recheck();const result=await capture();if(result instanceof HostWardenCancelledErrorV1)throw result;return result;},options);
}
/** 🔁️ Re-enters the fully unwound component attempt and retains the original Cargo failure. */
export async function retryComponentPassWardenV1<T>(run:()=>Promise<T>,options:HostWardenRetryOptionsV1):Promise<T>{
 let original:unknown;
 try{return await retryAfterHostWardenCancelV1(async()=>{try{return await run();}catch(error){if(error instanceof HostWardenCancelledErrorV1)original=error.cause;throw error;}},options);}
 catch(error){if(error instanceof HostWardenCancelledErrorV1&&original!==undefined&&error.cause===undefined){error.message+="\nOriginal Cargo failure: "+(original instanceof Error?original.message:String(original));Object.defineProperty(error,"cause",{value:original});}throw error;}
}
/** 🧰️ Retires one driver attempt before any enclosing recovery policy receives its failure. */
export async function runContainedComponentPassV1<T>(control:Parameters<typeof withContainedIssuedResourceControlV1>[0],run:(control:Parameters<typeof withContainedIssuedResourceControlV1>[0])=>Promise<T>):Promise<T>{
 const result=await withContainedIssuedResourceControlV1(control,run);if(result.status==="failed")throw result.error;return result.value;
}

/** 🧹️ Cleanup must succeed before a warden-cancelled capture can be retried. */
export function cargoCleanupSupersedesV1(failed:boolean,failure:unknown):boolean{return !failed||failure instanceof HostWardenCancelledErrorV1;}
