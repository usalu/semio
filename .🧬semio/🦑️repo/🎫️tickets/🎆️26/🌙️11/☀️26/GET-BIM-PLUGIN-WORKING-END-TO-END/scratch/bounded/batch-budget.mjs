/** 📦 How many owners a slice read may run at once under a heap budget: the budget less the fixed floor of the worker and the resident index of the spilled owners, divided by the largest in-flight growth of one owner measured so far, never below one and never above `limit`. An owner that has not been measured counts as `unmeasuredMegabytes`; a budget the floor already exhausts still runs one owner (the read must make progress, the recycle and shrink rules bound the rest).
 * @see ./🧪️tests/batch-budget.test.ts */
export function sliceBatchSizeV1({budgetMegabytes,floorMegabytes=0,spilledOwners=0,bytesPerSpilledOwner=100,perOwnerPeakMegabytes=0,unmeasuredMegabytes=64,limit=8}){
 const room=budgetMegabytes-floorMegabytes-spilledOwners*bytesPerSpilledOwner/1048576,each=perOwnerPeakMegabytes>0?perOwnerPeakMegabytes:unmeasuredMegabytes;
 if(!(room>0)||!(each>0))return 1;
 return Math.max(1,Math.min(limit,Math.floor(room/each)));
}

/** 📈 The largest in-flight growth of one owner after a new sample: the larger of the old peak decayed by `decayBasisPoints` and the sample, so one outlier lowers the batch for a while and not for ever. */
export function perOwnerPeakV1({previousMegabytes=0,sampleMegabytes,decayBasisPoints=9000}){return Math.max(previousMegabytes*decayBasisPoints/10000,sampleMegabytes);}
