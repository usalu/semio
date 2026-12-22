//! 🛡️ Capacity classification for authenticated recovery work.

/** 🧹️ Uses the existing maintenance class for an exact admitted inactive cache reset. */
export function recoveryCapacityOperationV1(plan:Readonly<{kind:string}>|undefined):"maintenance"|undefined{
 return plan?.kind==="cache-reset"?"maintenance":undefined;
}
