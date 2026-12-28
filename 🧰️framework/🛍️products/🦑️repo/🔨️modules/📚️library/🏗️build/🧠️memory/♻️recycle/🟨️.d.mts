/** ♻️ The declared policy of the slice worker recycling. */
export interface SliceRecyclePolicyV1{readonly version:1;readonly heapMegabytes:number;readonly heapShareBasisPoints:number;readonly minimumHeapMegabytes:number;readonly maximumRecycles:number;readonly minimumEvictedBasisPoints:number;readonly ceilingBasisPoints:number;readonly futileBasisPoints:number;readonly needHeadroomBasisPoints:number;readonly grantHeapShareBasisPoints:number;readonly hostCeilingBasisPoints:number;readonly footprintEveryOwners:number;readonly heapEnvironment:string;readonly stateEnvironment:string}
export declare const SLICE_RECYCLE_POLICY_V1:SliceRecyclePolicyV1;
/** 📦 The counters a recycled read carries. */
export interface SliceRecycleStateV1{readonly recycles:number;readonly round:number;readonly passes:number;readonly owners:number;readonly heapMegabytes:number;readonly limitMegabytes?:number;readonly inventoryHandedOver?:boolean}
export interface SliceRecycleDecisionV1{readonly heapMegabytes:number;readonly limitMegabytes:number;readonly recycles:number}
/** 📏 The live heap above which a worker recycles on a host of `hostMegabytes`. */
export interface SliceRecycleNeedV1{readonly measuredMegabytes?:number;readonly grantMegabytes?:number}
export function sliceRecycleHeapMegabytesV1(hostMegabytes?:number,policy?:SliceRecyclePolicyV1,need?:SliceRecycleNeedV1):number;
export function sliceRecycleEnvironmentV1(state?:SliceRecycleStateV1,policy?:SliceRecyclePolicyV1,hostMegabytes?:number,need?:SliceRecycleNeedV1):Readonly<Record<string,string>>;
export function sliceRecycleCarriedV1(environment?:Readonly<Record<string,string|undefined>>,policy?:SliceRecyclePolicyV1):SliceRecycleStateV1;
export function sliceRecycleDecisionV1(input:{environment?:Readonly<Record<string,string|undefined>>;heapBytes:number;kept:number;evicted:number;carried?:SliceRecycleStateV1},policy?:SliceRecyclePolicyV1):SliceRecycleDecisionV1|undefined;
export function sliceRecycleErrorV1(input:{decision:SliceRecycleDecisionV1;round:number;passes:number;owners:number;carried?:SliceRecycleStateV1},policy?:SliceRecyclePolicyV1):Error&{code:"SEMIO_SLICE_RECYCLE";recycle:SliceRecycleStateV1};
export function sliceRecycleOfV1(error:unknown):SliceRecycleStateV1|undefined;

export function sliceRecycleReplacementV1(input:{carried?:SliceRecycleStateV1;booking:{warm:boolean;measuredMegabytes:number}},policy?:SliceRecyclePolicyV1):Readonly<{warm:boolean;measuredMegabytes:number;floorMegabytes:number}>;
export function sliceFootprintRecycleDecisionV1(input:{environment?:Readonly<Record<string,string|undefined>>;footprintBytes:number;budgetBytes:number;remaining:number;carried?:SliceRecycleStateV1},policy?:SliceRecyclePolicyV1):SliceRecycleDecisionV1|undefined;
export function sliceFootprintBytesV1(usage:{heapUsed:number;external:number}):number;
