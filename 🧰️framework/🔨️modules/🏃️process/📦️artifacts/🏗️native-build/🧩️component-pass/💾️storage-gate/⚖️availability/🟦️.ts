import { nativeImageAvailabilityCorrectionMillisecondsV1, nativeImageRealAvailableBytesV1, nativeImageRefreshProbeDueV1, nativeImageVolumeLatchedV1 } from "../../../💾️storage/🍎️image/⚖️availability/🟦️.ts";

type Observation = Readonly<{rootBytes:number;hostBytes:number;device:string;mounted:boolean}>;
/** ⚖️ Reconciles a mounted image's stale figure only from its actual bounded container observation. */
export function createStorageAvailabilityV1(ports:Readonly<{platform:string;now:()=>number;observe:()=>Observation;probe:()=>number|undefined}>):Readonly<{read:()=>number;reconcile:()=>void}>{
 let correction:Readonly<{device:string;rootBytes:number;containerBytes:number;at:number}>|undefined;
 const reconcile=()=>{
  correction=undefined;const row=ports.observe();
  if(ports.platform!=="darwin"||!row.mounted||!nativeImageRefreshProbeDueV1(row.rootBytes,row.hostBytes))return;
  const containerBytes=ports.probe();
  if(containerBytes===undefined||!Number.isSafeInteger(containerBytes)||containerBytes<0||nativeImageVolumeLatchedV1(row.rootBytes,containerBytes,row.hostBytes))return;
  correction=Object.freeze({device:row.device,rootBytes:row.rootBytes,containerBytes,at:ports.now()});
 };
 const read=()=>{
  const row=ports.observe(),known=correction;
  if(!known||!row.mounted||row.device!==known.device||ports.now()-known.at>nativeImageAvailabilityCorrectionMillisecondsV1||row.rootBytes===0)return row.rootBytes;
  const container=Math.max(0,known.containerBytes-Math.max(0,known.rootBytes-row.rootBytes));
  return nativeImageRealAvailableBytesV1(row.rootBytes,container,row.hostBytes);
 };
 return Object.freeze({read,reconcile});
}
