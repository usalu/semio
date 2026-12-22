import {readUnitCostV1,writeUnitCostV1} from "../🚦️admission/🟦️.ts";
import {remoteWorkerDurationV1} from "../🪪️profile/🟦️.ts";

/** 📖️ Reads a remote native final worker-phase sample. */
export const readRemoteFinalCostV1=(root:string,key:string):number|undefined=>readUnitCostV1(root,key);

/** 💾️ Records a valid uncached worker phase under its remote-only key. */
export function recordRemoteFinalCostV1(root:string,key:string|undefined,phases:Parameters<typeof remoteWorkerDurationV1>[0],cached:boolean):void{
 const duration=remoteWorkerDurationV1(phases,cached);if(key!==undefined&&duration!==undefined)writeUnitCostV1(root,key,duration);
}
