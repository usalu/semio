import {HostWardenCancelledErrorV1,retryAfterHostWardenCancelV1,type HostWardenRetryOptionsV1} from "../../../🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";

/** 🧯️ Selects only cancellations of this failed, still-owned Cargo attempt. */
export function cargoWardenCancelsV1<T extends Readonly<{pid:number;ancestors:readonly number[];atMs:number}>>(pid:number,startedMs:number,status:number,aborted:boolean,records:readonly T[]):readonly T[]{
 return status===0||aborted?[]:records.filter(record=>record.atMs>=startedMs&&(record.pid===pid||record.ancestors.includes(pid)));
}
/** 🪪️ Selects only the Warden cancellation of the exact observed planning process. */
export function cargoPlanningWardenCancelsV1<T extends Readonly<{pid:number;start:string;atMs:number}>>(child:Readonly<{pid:number;start:string}>|undefined,startedMs:number,signal:string|null,aborted:boolean,records:readonly T[]):readonly T[]{
 return !child||!child.start||signal!=="SIGTERM"||aborted?[]:records.filter(record=>record.pid===child.pid&&record.start===child.start&&record.atMs>=startedMs);
}
/** 🔁️ Rechecks the held plan and creates a fresh capture for every admitted attempt. */
export function retryCargoArtifactAttemptV1<T>(recheck:()=>Promise<void>,capture:()=>Promise<T|HostWardenCancelledErrorV1>,options:HostWardenRetryOptionsV1):Promise<T>{
 return retryAfterHostWardenCancelV1(async()=>{await recheck();const result=await capture();if(result instanceof HostWardenCancelledErrorV1)throw result;return result;},options);
}

/** 🧹️ Cleanup must succeed before a warden-cancelled capture can be retried. */
export function cargoCleanupSupersedesV1(failed:boolean,failure:unknown):boolean{return !failed||failure instanceof HostWardenCancelledErrorV1;}
