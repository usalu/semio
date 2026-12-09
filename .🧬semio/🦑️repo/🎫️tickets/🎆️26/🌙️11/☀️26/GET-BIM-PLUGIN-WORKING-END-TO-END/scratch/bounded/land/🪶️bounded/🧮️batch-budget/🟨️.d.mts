/** 🧮 How many owners one batch may hold for a heap budget. */
export function sliceBatchSizeV1(input:{budgetMegabytes:number;floorMegabytes?:number;spilledOwners?:number;bytesPerSpilledOwner?:number;perOwnerPeakMegabytes?:number;unmeasuredMegabytes?:number;limit?:number}):number;
export function perOwnerPeakV1(input:{previousMegabytes?:number;sampleMegabytes:number;decayBasisPoints?:number}):number;
