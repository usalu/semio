//! 🛡️ Capacity classification for authenticated recovery work.

/** 🧹️ Uses maintenance capacity for authenticated cache retirement and reset. */
export function recoveryCapacityOperationV1(plan:Readonly<{kind:string}>|undefined):"maintenance"|undefined{
 return plan?.kind==="maintenance"||plan?.kind==="cache-reset"?"maintenance":undefined;
}
