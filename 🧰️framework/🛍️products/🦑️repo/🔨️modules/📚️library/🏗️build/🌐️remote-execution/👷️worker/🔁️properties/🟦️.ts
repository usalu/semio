import type {RemoteExecutionPropertyV1} from "../../🟦️.ts";

/** 🧩️ Retains every original non-checkout property while identifying the final checkout-owned suffix. */
export function workerPropertyBaseV1(properties:readonly RemoteExecutionPropertyV1[],marker:RemoteExecutionPropertyV1,names:readonly string[]):readonly RemoteExecutionPropertyV1[]|undefined{
 const at=properties.findLastIndex(row=>row.name===marker.name&&row.value===marker.value);if(at<0||properties.slice(at+1).some(row=>!names.includes(row.name)))return undefined;return properties.slice(0,at);
}

/** 🔁️ Coalesces fresh local property reads and serializes same-identity registration without touching running work. */
export function createWorkerPropertyRefreshV1(input:Readonly<{signal:AbortSignal;read:()=>Promise<readonly RemoteExecutionPropertyV1[]>;apply:(properties:readonly RemoteExecutionPropertyV1[])=>void;published:()=>string|undefined;register:()=>Promise<void>}>):Readonly<{refresh:()=>Promise<void>;settled:()=>Promise<void>}>{
 let flight:Promise<void>|undefined;
 const refresh=():Promise<void>=>flight??=(async()=>{input.signal.throwIfAborted();const properties=await input.read();input.signal.throwIfAborted();input.apply(properties);if(input.published()!==JSON.stringify(properties))await input.register();})().finally(()=>{flight=undefined;});
 return Object.freeze({refresh,settled:()=>flight?.then(()=>{},()=>{})??Promise.resolve()});
}
