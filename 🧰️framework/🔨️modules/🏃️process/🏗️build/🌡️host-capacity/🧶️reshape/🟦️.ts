import {hostFloorMegabytesV1,hostInteractiveReserveMegabytesV1,type HostCapacityPolicyV1,type HostRequestV1,type HostSampleV1} from "../📏️decision/🟦️.ts";

/** 🧶️ The sizes of a request that the reshaping may change. */
export type HostShapeV1=Readonly<Pick<HostRequestV1,"minimumJobs"|"preferredJobs"|"fixedMegabytes"|"perJobMegabytes"|"minimumMegabytes"|"floorMegabytes">>;

/** 🧶️ The most memory one request may ever be booked at on this host: what lies above the floor and the reserve of the interactive lane within the budget share, the exact limit above which the decision calls a request infeasible.
 * @see ./🧪️tests/🟦️.ts */
export function hostShapeLimitMegabytesV1(policy:HostCapacityPolicyV1,host:Pick<HostSampleV1,"totalMegabytes">):number{
 const cap=Math.max(0,host.totalMegabytes-hostFloorMegabytesV1(policy,host));
 return Math.floor(Math.max(0,cap-hostInteractiveReserveMegabytesV1(policy,host))*policy.memory.budgetBasisPoints/10000);
}

/** 🧶️ Reshapes a request to the memory `limitMegabytes` that this host can give out (its structural limit, or what is free of foreign holders for a while): memory per job and the fixed block scale down together, never below `hardMegabytes` (the one true hard floor, `estimates.minimumMegabytes`), the preferred jobs shrink to what fits, a declared minimum or reduced-start floor never exceeds the new least need. A request that fits is returned unchanged; `undefined` only when the hard floor itself exceeds the limit. A pure function that every language ports as written.
 * @see ./🐍️.py
 * @see ./🧪️tests/🧬️vectors.json */
export function reshapeHostRequestV1<T extends HostShapeV1>(request:T,limitMegabytes:number,hardMegabytes:number):T|undefined{
 if(hardMegabytes>limitMegabytes)return undefined;
 const jobs=request.minimumJobs,need=request.fixedMegabytes+jobs*request.perJobMegabytes,scaled=need>limitMegabytes;
 let fixed=scaled?Math.floor(request.fixedMegabytes*limitMegabytes/need):request.fixedMegabytes;
 const per=scaled?Math.floor(request.perJobMegabytes*limitMegabytes/need):request.perJobMegabytes;
 if(scaled)fixed=Math.max(fixed,hardMegabytes-jobs*per);
 const least=fixed+jobs*per,preferred=per>0?Math.max(jobs,Math.min(request.preferredJobs,Math.floor(Math.max(0,limitMegabytes-fixed)/per))):request.preferredJobs;
 const minimum=request.minimumMegabytes===undefined?undefined:Math.min(request.minimumMegabytes,least);
 return Object.freeze({...request,fixedMegabytes:fixed,perJobMegabytes:per,preferredJobs:preferred,...minimum===undefined?{}:{minimumMegabytes:minimum},...request.floorMegabytes===undefined?{}:{floorMegabytes:Math.min(request.floorMegabytes,minimum??least)}});
}
