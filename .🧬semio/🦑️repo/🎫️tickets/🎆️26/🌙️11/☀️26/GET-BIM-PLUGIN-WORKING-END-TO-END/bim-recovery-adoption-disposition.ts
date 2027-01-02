type BaseOwner = Readonly<{owner:object;handle:object;instanceId:number}>;
type SpawnedOwner = BaseOwner & Readonly<{workspace:object;generation:number}>;
type Candidate = Readonly<{kind:"primary";captured:BaseOwner;current:BaseOwner|null;pending:object|null;busy:boolean}> | Readonly<{kind:"spawned";captured:SpawnedOwner;current:SpawnedOwner|null}>;
export type RecoveryAdoptionDispositionV1 = "ready" | "defer" | "stale";
/** 🪪 Classifies one synchronous exact-owner observation; it grants no authority by itself. */
export function recoveryAdoptionDispositionV1(candidate:Candidate):RecoveryAdoptionDispositionV1 {
  const {captured,current}=candidate;
  if (!current || captured.owner===null || typeof captured.owner!=="object" || captured.handle===null || typeof captured.handle!=="object" || !Number.isInteger(captured.instanceId) || captured.instanceId<0 || captured.instanceId>0xffffffff || captured.owner!==current.owner || captured.handle!==current.handle || captured.instanceId!==current.instanceId) return "stale";
  if (candidate.kind==="spawned") {
    const expected=candidate.captured,actual=candidate.current;
    if (!actual || expected.workspace===null || typeof expected.workspace!=="object" || !Number.isSafeInteger(expected.generation) || expected.generation<0 || expected.workspace!==actual.workspace || expected.generation!==actual.generation) return "stale";
    return "ready";
  }
  if (candidate.pending!==null) return candidate.pending===captured.owner ? "defer" : "stale";
  return candidate.busy ? "defer" : "ready";
}
