import {HostWardenCancelledErrorV1,retryAfterHostWardenCancelV1,type HostWardenRetryOptionsV1} from "../../../🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import type {HostWardenCancelV1} from "../../../🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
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
const stageSignalPattern=/\bsignal SIG(?:KILL|TERM)\b/u;
/** 🔪️ Whether a failed stage ended because a process it ran was killed by a signal (the message of its own command failure or of any cause below it). */
export function stageKilledBySignalV1(error:unknown):boolean{
 for(let row=error,depth=0;row instanceof Error&&depth<8;row=row.cause,depth++)if(stageSignalPattern.test(row.message))return true;
 return false;
}
/** 🛡️ Authenticates a failed post-link stage (`transpile`, `optimize`, `browser`) as cancelled by the warden: its process died by a signal this process did not send (`aborted` false) and the warden wrote a cancel record, before the signal, for a process below this one since the stage started. The typed failure keeps the stage failure as its cause so the pass is queued again after the host calmed down (see {@link retryComponentPassWardenV1}). */
export function componentStageWardenCancelV1(error:unknown,pid:number,startedMs:number,aborted:boolean,records:readonly HostWardenCancelV1[]):HostWardenCancelledErrorV1|undefined{
 if(aborted||error instanceof HostWardenCancelledErrorV1||!stageKilledBySignalV1(error))return undefined;
 const cancels=records.filter(record=>record.atMs>=startedMs&&record.ancestors.includes(pid));
 if(!cancels.length)return undefined;
 const typed=new HostWardenCancelledErrorV1(cancels);Object.defineProperty(typed,"cause",{value:error});return typed;
}
const publishingStages=new Set(["browser","complete"]);
/** ⏳️ Whether a failed component build ended only on units that waited too long for compiler admission: every failed Cargo pass was tempfail-only (`passes`, one flag per failed pass, no compile error), and nothing else failed (no cancellation, no driver failure, no failed stage or job). Only then is the whole build run again after a pause; a compile error fails at once. */
export function componentPassTempfailOnlyV1(passes:readonly boolean[],other:Readonly<{cancelled:boolean;driverFailed:boolean;stageFailed:boolean;jobFailed:boolean}>):boolean{
 return passes.length>0&&passes.every(Boolean)&&!other.cancelled&&!other.driverFailed&&!other.stageFailed&&!other.jobFailed;
}

/** 🧾️ Whether no component of the failed driver run published a browser product yet, so the whole pass can be entered again (every completed stage is restored from the stage cache, every compile unit from the unit cache). */
export function componentStageReplayV1(stages:readonly Readonly<{stage:string;ok:boolean}>[]):boolean{
 return stages.every(row=>!row.ok||!publishingStages.has(row.stage));
}
/** 🧰️ Retires one driver attempt before any enclosing recovery policy receives its failure. */
export async function runContainedComponentPassV1<T>(control:Parameters<typeof withContainedIssuedResourceControlV1>[0],run:(control:Parameters<typeof withContainedIssuedResourceControlV1>[0])=>Promise<T>):Promise<T>{
 const result=await withContainedIssuedResourceControlV1(control,run);if(result.status==="failed")throw result.error;return result.value;
}

/** 🧹️ Cleanup must succeed before a warden-cancelled capture can be retried. */
export function cargoCleanupSupersedesV1(failed:boolean,failure:unknown):boolean{return !failed||failure instanceof HostWardenCancelledErrorV1;}
