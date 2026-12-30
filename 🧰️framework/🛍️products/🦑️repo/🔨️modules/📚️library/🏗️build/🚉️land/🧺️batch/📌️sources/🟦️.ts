import {asynchronousLimitsInventoryV1} from "../../../🚧️limits/📁️inventory/🟦️.ts";
import {limitsAllRootsV1} from "../../../🚧️limits/🟦️.ts";
import policy from "../../../🚧️limits/🔣️.json" with {type:"json"};
import {landHashV1,landLiveHashV1,landPathV1,type LandPolicyV1,type LandStageV1} from "../../🟦️.ts";

/** 📌️ Rechecks the live Cargo inventory and the lock's selected unstaged source inputs. */
export async function landClosureSourcesV1(root:string,stage:LandStageV1,limits:LandPolicyV1,signal?:AbortSignal):Promise<boolean>{
 if(stage.sourcePins===undefined||stage.manifestInventory===undefined||signal?.aborted)return false;
 const manifests=(await asynchronousLimitsInventoryV1(root,limitsAllRootsV1(root),policy,signal)).manifests;
 if(signal?.aborted||landHashV1(new TextEncoder().encode(JSON.stringify([...manifests].sort())))!==stage.manifestInventory)return false;
 try{
  return Object.entries(stage.sourcePins).every(([path,expected])=>landPathV1(root,root,path,limits)===path&&landLiveHashV1(root,path)===expected);
 }catch{return false;}
}
