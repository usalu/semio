import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** ♻️ The declared policy of the slice worker recycling: the schema file is the single source.
 * @see ./🧬️schema/🔣️.json */
export const SLICE_RECYCLE_POLICY_V1=Object.freeze(structuredClone(schema.definitions.Policy.const));

const MESSAGES_V1=Object.freeze(structuredClone(schema.definitions.Messages.const)),count=value=>Number.isSafeInteger(value)&&value>=0?value:0;

/** 📏 The live heap above which a worker recycles on a host of `hostMegabytes`: the declared share of the physical memory, within the declared minimum and the maximum (`heapMegabytes`); the maximum where the host size is unknown.
 * @see ./🧬️schema/🔣️.json */
export function sliceRecycleHeapMegabytesV1(hostMegabytes,policy=SLICE_RECYCLE_POLICY_V1,need={}){
 const known=Number.isFinite(hostMegabytes)&&hostMegabytes>0,base=known?Math.min(policy.heapMegabytes,Math.max(policy.minimumHeapMegabytes,Math.floor(hostMegabytes*policy.heapShareBasisPoints/10000))):policy.heapMegabytes;
 const measured=Number(need.measuredMegabytes),grant=Number(need.grantMegabytes);
 if(!(measured>0))return base;
 const wanted=Math.ceil(measured*policy.needHeadroomBasisPoints/10000);
 const ceiling=grant>0?Math.floor(grant*policy.grantHeapShareBasisPoints/10000):known?Math.floor(hostMegabytes*policy.hostCeilingBasisPoints/10000):base;
 return Math.max(base,Math.min(wanted,ceiling));
}

/** 🔁 What a replacement worker books: never a warm peak (it may lower only the first booking of a read) and never less than the grant under which the heap that ended its predecessor stays within the heap threshold: that heap with `needHeadroomBasisPoints` (rounded up), over `grantHeapShareBasisPoints` of the grant (rounded up, so the share of the grant is never one megabyte short). `floorMegabytes` is that grant, 0 for a first worker; `measuredMegabytes` is the larger of the learned peak and the floor.
 * @see ./🧬️schema/🔣️.json */
export function sliceRecycleReplacementV1({carried,booking},policy=SLICE_RECYCLE_POLICY_V1){
 const heap=count(carried?.heapMegabytes);
 if(!(heap>0))return Object.freeze({warm:booking.warm,measuredMegabytes:booking.measuredMegabytes,floorMegabytes:0});
 const wanted=Math.ceil(heap*policy.needHeadroomBasisPoints/10000),floorMegabytes=Math.ceil(wanted*10000/policy.grantHeapShareBasisPoints);
 return Object.freeze({warm:false,measuredMegabytes:Math.max(booking.measuredMegabytes,floorMegabytes),floorMegabytes});
}

/** 🌱 The environment of a worker: the heap threshold, and the counters of the read when it continues a recycled one. The threshold is the host share raised to the measured need of the scope (the heap that ended the previous worker, or `measuredMegabytes` learned for the scope) with `needHeadroomBasisPoints`, never above the share of the admission grant (`grantMegabytes`) or, without a grant, of the host: a scope that measurably needs more than the host share gets it once instead of being recycled again and again.
 * @see ./🧬️schema/🔣️.json */
export function sliceRecycleEnvironmentV1(state,policy=SLICE_RECYCLE_POLICY_V1,hostMegabytes=undefined,need={}){
 const measuredMegabytes=Math.max(count(state?.heapMegabytes),count(need.measuredMegabytes));
 return Object.freeze({[policy.heapEnvironment]:String(sliceRecycleHeapMegabytesV1(hostMegabytes,policy,{measuredMegabytes,grantMegabytes:need.grantMegabytes})),...state===undefined?{}:{[policy.stateEnvironment]:JSON.stringify(state)}});
}

/** 📦 The counters a worker continues from; zeros for a read that was never recycled or whose state is unreadable. */
export function sliceRecycleCarriedV1(environment=process.env,policy=SLICE_RECYCLE_POLICY_V1){
 let value;try{value=JSON.parse(environment[policy.stateEnvironment]??"null");}catch{value=null;}
 const state=value!==null&&typeof value==="object"?value:{};
 return Object.freeze({recycles:count(state.recycles),round:count(state.round),passes:count(state.passes),owners:count(state.owners),heapMegabytes:count(state.heapMegabytes),limitMegabytes:count(state.limitMegabytes),...state.inventoryHandedOver===true?{inventoryHandedOver:true}:{}});
}

/** ⚖️ Whether a worker with `heapBytes` of live heap hands the read over now: never without a threshold in its environment, never after the maximum number of recycles, never when the fresh worker of a recycled read is not smaller than the one it replaced (`futileBasisPoints`: its heap is a live set that another handover would only rebuild), and, below the ceiling, only when the next pass observes at least the declared share of the owners again (`evicted` of `kept` plus `evicted`), because a handover discards everything the worker verified and a fresh worker starts with a cold inventory of the tree.
 * @see ./🧬️schema/🔣️.json */
export function sliceRecycleDecisionV1({environment=process.env,heapBytes,kept,evicted,carried=sliceRecycleCarriedV1(environment)},policy=SLICE_RECYCLE_POLICY_V1){
 const limit=Number(environment[policy.heapEnvironment]);
 if(!Number.isFinite(limit)||limit<=0||!Number.isFinite(heapBytes)||carried.recycles>=policy.maximumRecycles)return undefined;
 const heap=Math.round(heapBytes/1048576);
 if(heap<=limit)return undefined;
 if(carried.recycles>0&&carried.heapMegabytes>0&&heap*10000>=carried.heapMegabytes*policy.futileBasisPoints)return undefined;
 const pays=kept+evicted===0||evicted*10000>=(kept+evicted)*policy.minimumEvictedBasisPoints,ceiling=heap*10000>limit*policy.ceilingBasisPoints;
 return pays||ceiling?Object.freeze({heapMegabytes:heap,limitMegabytes:limit,recycles:carried.recycles+1}):undefined;
}

/** 🪫 Whether an in-process worker hands the rest of the owners to a fresh worker now: only with a threshold in the environment, a recycle left, owners left, and a footprint (heap plus external memory, measured after a collection) still above the worker's own memory budget; never when the fresh worker of a recycled read is not smaller than the one it replaced (`futileBasisPoints`).
 * @see ./🧬️schema/🔣️.json */
export function sliceFootprintRecycleDecisionV1({environment=process.env,footprintBytes,budgetBytes,remaining,carried=sliceRecycleCarriedV1(environment)},policy=SLICE_RECYCLE_POLICY_V1){
 const limit=Number(environment[policy.heapEnvironment]);
 if(!Number.isFinite(limit)||limit<=0||!Number.isFinite(footprintBytes)||!Number.isFinite(budgetBytes)||!(remaining>0)||carried.recycles>=policy.maximumRecycles||footprintBytes<=budgetBytes)return undefined;
 const footprint=Math.round(footprintBytes/1048576);
 if(carried.recycles>0&&carried.heapMegabytes>0&&footprint*10000>=carried.heapMegabytes*policy.futileBasisPoints)return undefined;
 return Object.freeze({heapMegabytes:footprint,limitMegabytes:Math.round(budgetBytes/1048576),recycles:carried.recycles+1});
}

/** 🧮 The footprint a worker holds: its live heap plus its external memory, the measure the memory guard of the slice uses. */
export const sliceFootprintBytesV1=({heapUsed,external})=>heapUsed+external;

/** 🤝 The error that ends a worker at a pass boundary: both texts, the counters the next worker continues from. */
export function sliceRecycleErrorV1({decision,round,passes,owners,carried=sliceRecycleCarriedV1()},policy=SLICE_RECYCLE_POLICY_V1){
 const fields={heap:decision.heapMegabytes,limit:decision.limitMegabytes,round,recycles:decision.recycles,maximum:policy.maximumRecycles},render=template=>template.replace(/\{([a-z]+)\}/gu,(_token,name)=>String(fields[name]??""));
 const state=Object.freeze({recycles:decision.recycles,round,passes:carried.passes+passes,owners,heapMegabytes:decision.heapMegabytes,limitMegabytes:decision.limitMegabytes,...carried.inventoryHandedOver===true?{inventoryHandedOver:true}:{}});
 return Object.assign(Error(render(MESSAGES_V1.en)+"\n"+render(MESSAGES_V1.de)),{code:"SEMIO_SLICE_RECYCLE",recycle:state});
}

/** 🔎 The counters of a recycle handover that `error` is or wraps (a cause up to four deep), nothing for every other failure. */
export function sliceRecycleOfV1(error){
 for(let depth=0,value=error;value!==null&&typeof value==="object"&&depth<=4;depth++,value=value.cause)if(value.code==="SEMIO_SLICE_RECYCLE"&&value.recycle!==undefined)return value.recycle;
 return undefined;
}
