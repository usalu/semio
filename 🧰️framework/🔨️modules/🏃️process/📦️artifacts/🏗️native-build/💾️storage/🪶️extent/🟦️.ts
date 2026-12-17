/** 📐️ Reports the bytes a backing file may allocate, which is its declared extent: the physical identity pinned by receipts, equal to the former block count when the backing was preallocated and stable while a sparse backing grows. */
export function nativeImageBackingAllocatedBytesV1<T extends number|bigint>(row:Readonly<{size:T}>):T{return row.size;}

/** 🧮️ Reports the physical allocation of the exact observed sparse backing from its 512-byte stat blocks. */
export function nativeImageBackingPhysicalBytesV1(row:Readonly<{blocks:bigint}>):bigint{if(typeof row.blocks!=="bigint"||row.blocks<0n)throw Error("Exact nonnegative physical backing blocks required");return row.blocks*512n;}
