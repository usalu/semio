import type { RecoveryCreatedInstanceV1, RecoveryPortAdoptionResultV1, RecoveryRetirementPollV1 } from "../adoption-custody.ts";
/** 🛑 Refuses adoption and never mistakes an unverified destroy acknowledgement for exact retirement. */
export function refuseUnprovenRecoveryV1(created:RecoveryCreatedInstanceV1,handle:{destroyApp(instanceId:number):Promise<void>}):RecoveryPortAdoptionResultV1 {
  let pending:Promise<RecoveryRetirementPollV1>|null=null;
  return {kind:"deferred",retirement:{created,poll:()=>{
    pending ??= Promise.resolve().then(()=>handle.destroyApp(created.instanceId)).then(()=>"failed" as const,()=>"failed" as const);
    return pending;
  }}};
}
