export interface RuntimeCachePolicyV1{readonly maximumBasisPoints:number;readonly reserveBytes:number;readonly keepNewestPerDirectory:number;readonly inUseMilliseconds:number;readonly directoryPattern:string}
export interface RuntimeEntryV1{readonly directory:string;readonly name:string;readonly bytes:number;readonly mtimeMs:number;readonly inUse:boolean}
export const RUNTIME_CACHE_POLICY_V1:RuntimeCachePolicyV1;
export function runtimeBudgetBytesV1(options:{totalBytes:number;availableBytes:number;cacheBytes:number;maximumBasisPoints:number;reserveBytes:number}):number;
export function runtimeEvictionV1(options:{entries:readonly RuntimeEntryV1[];incomingBytes?:number;budgetBytes:number;keepNewest:number}):string[];
export function enforceRuntimeCacheV1(options:{runtimeDirectory:string;current:string;keep?:string;live?:Iterable<string>;incomingBytes?:number;policy?:RuntimeCachePolicyV1;now?:()=>number;free?:(path:string)=>{availableBytes:number;totalBytes?:number}|undefined}):string[];
