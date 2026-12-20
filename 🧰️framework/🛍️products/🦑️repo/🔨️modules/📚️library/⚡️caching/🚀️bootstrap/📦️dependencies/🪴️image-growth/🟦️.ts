import {resolve,sep} from "node:path";
import {concurrentEventV1,concurrentGrowthV1,concurrentProtocolV1,concurrentTextV1} from "../🚦️concurrent/🟦️.ts";
import {concurrentFreeBytesV1} from "../🚦️concurrent/💾️storage/🟦️.ts";
import {javascriptDependencyConcurrencyReportV1,withJavascriptDependencyStorageV1,type JavascriptDependencyBuildWaitV1} from "../💾️storage/🟦️.ts";
import {withRepositoryCacheStoreQueuedMaintenanceV1,type RepositoryCacheStoreV1} from "../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {repositoryCacheOrdinaryMaintenanceV1} from "../../../💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {sampleRepositoryHostFloorV1} from "../../../💾️storage/🔒️enforcement/📦️budget/🛡️floor/🟦️.ts";
import {nativePartitionOfV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {growNativeDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {writeOwnedCommandOutputV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/📥️capture/🟦️.ts";
import {resolveLanguageV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

/** 🫗️ Is what a full dependencies image refused: the scope, the bytes the next generation needs with its margin and the bytes that were free. */
export type JavascriptDependencyAdmissionRefusalV1=Readonly<{scope:string;neededBytes:number;freeBytes:number;partition?:string}>;

/** 🪨️ Finds the refusal of a full dependencies image anywhere in an error chain (the error, its causes and the members of an aggregate): the producer's admission refusal, or the typed capacity refusal of the directory partition meter (it names the partition, its cap and the measured bytes; the bytes still needed are what the measured and the requested bytes exceed the cap by); undefined for every other failure.
 * @see ./🧪️tests/🟦️.ts */
export function javascriptDependencyAdmissionRefusalV1(error:unknown,depth:number=0):JavascriptDependencyAdmissionRefusalV1|undefined{
 if(depth>8||error===null||typeof error!=="object")return undefined;
 const row=error as {purpose?:unknown;scope?:unknown;neededBytes?:unknown;freeBytes?:unknown;cause?:unknown;errors?:unknown;name?:unknown;partition?:unknown;capacityBytes?:unknown;measuredBytes?:unknown;requestBytes?:unknown};
 if(row.name==="NativeDirectoryCapacityExceeded"&&typeof row.partition==="string"&&Number.isSafeInteger(row.capacityBytes)&&Number.isSafeInteger(row.measuredBytes)&&Number.isSafeInteger(row.requestBytes)){
  const freeBytes=Math.max(0,(row.capacityBytes as number)-(row.measuredBytes as number)),deficit=Math.max(1,(row.measuredBytes as number)+(row.requestBytes as number)-(row.capacityBytes as number));
  return Object.freeze({scope:".",neededBytes:freeBytes+deficit,freeBytes,partition:row.partition});
 }
 if(row.purpose==="dependency-admission-refusal"&&typeof row.scope==="string"&&Number.isSafeInteger(row.neededBytes)&&Number.isSafeInteger(row.freeBytes))return Object.freeze({scope:row.scope,neededBytes:row.neededBytes as number,freeBytes:row.freeBytes as number});
 for(const next of [row.cause,...Array.isArray(row.errors)?row.errors:[]]){const found=javascriptDependencyAdmissionRefusalV1(next,depth+1);if(found)return found;}
 return undefined;
}

/** 🪴️ Raises the declared capacity of a full dependencies image by whole schema-declared steps while the host keeps its free-disk floor, under the whole-image exclusive removal-only maintenance (an image whose measured tree is over its cap is the very case that needs the growth, so the opening must not be refused for it; queued behind the readers that are open, and never inside a store frame, because the anchor of the partition changes identity); true when the image now holds more, false (after a bilingual notice naming why) when it cannot grow: not a directory partition, the declared maximum reached, or the host would fall below its floor. Cancellation is honored until the anchor is replaced.
 * @see ../🚦️concurrent/🧪️tests/growth.test.ts */
async function growJavascriptDependencyImageV1(workspace:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,refusal:JavascriptDependencyAdmissionRefusalV1,language?:string):Promise<boolean>{
 const tongue=language??resolveLanguageV1(concurrentProtocolV1.languages,[],process.env).language,report=javascriptDependencyConcurrencyReportV1(phaseControl,tongue),mebibytes=(bytes:number)=>Math.floor(bytes/1048576);
 const notice=(name:string,values:Readonly<Record<string,number>>)=>writeOwnedCommandOutputV1(process.stderr,concurrentTextV1(tongue,name,values)+"\n",phaseControl);
 try{
  return await withRepositoryCacheStoreQueuedMaintenanceV1(resolve(workspace),"dependencies",invocation,phaseControl,repositoryCacheOrdinaryMaintenanceV1(),async(store:RepositoryCacheStoreV1,control:ResourceLeaseControl)=>{
   const partition=nativePartitionOfV1(store.root),free=await concurrentFreeBytesV1(store.root);
   if(partition!==undefined&&refusal.partition!==undefined&&!(refusal.partition===partition.root||refusal.partition.startsWith(partition.root+sep)||refusal.partition.startsWith(partition.directory+sep)))return false;
   if(partition===undefined){await notice("growthRefusedUnsupported",{needed:mebibytes(refusal.neededBytes),free:mebibytes(free)});return false;}
   const host=sampleRepositoryHostFloorV1(partition.directory);
   if(host===undefined)return false;
   const plan=concurrentGrowthV1({capacityBytes:partition.maximumPhysicalBytes,freeBytes:free,requiredBytes:refusal.neededBytes,hostFreeBytes:host.freeBytes,hostFloorBytes:host.floorBytes});
   if(plan.kind==="none"){
    if(plan.reason==="not-needed")return true;
    await(plan.reason==="maximum"?notice("growthRefusedMaximum",{from:mebibytes(partition.maximumPhysicalBytes),to:mebibytes(concurrentProtocolV1.admission.growth.maximumBytes),needed:mebibytes(refusal.neededBytes),free:mebibytes(free)}):notice("growthRefusedHost",{to:mebibytes(host.floorBytes),free:mebibytes(host.freeBytes),needed:mebibytes(refusal.neededBytes)}));
    return false;
   }
   await report(concurrentEventV1({event:"growing",scope:refusal.scope,neededBytes:refusal.neededBytes,freeBytes:free,capacityBytes:plan.fromBytes,toBytes:plan.toBytes}));
   growNativeDirectoryV1(partition.directory,plan.toBytes,{signal:control.signal,progress:(done,total)=>{void control.publish({resource:"dependencies:grow:"+done+"/"+total,mode:"exclusive",elapsedMs:0});},audit:row=>{
    void writeOwnedCommandOutputV1(process.stderr,"[DATA] Store dependency image receipt reconciled "+JSON.stringify({version:1,purpose:"current-dependency-image-receipt-reconciliation",...row})+"\n"+concurrentTextV1(tongue,"receiptReconciled",{reason:row.fields.join(", "),from:mebibytes(row.anchorMaximumBytes)})+"\n",control);
   }});
   await report(concurrentEventV1({event:"grown",scope:refusal.scope,capacityBytes:plan.fromBytes,toBytes:plan.toBytes}));
   return true;
  },"removal-only");
 }catch(error){
  phaseControl.signal.throwIfAborted();
  await writeOwnedCommandOutputV1(process.stderr,"[DATA] Store dependency image growth failed "+JSON.stringify({version:1,purpose:"current-dependency-image-growth-failure",message:String((error as Error)?.message??error).slice(0,300)})+"\n",phaseControl);
  return false;
 }
}

/** 🌿️ Runs `withJavascriptDependencyStorageV1` and, when the full image refused the build after every unpinned generation was released, grows the image by a bounded step (see `growJavascriptDependencyImageV1`) and runs the build once more; any other failure, a refusal that cannot be cured and a second refusal are the original error. `body` must be safe to run again.
 * @see ../🚦️concurrent/🧪️tests/growth.test.ts */
export async function withGrowableJavascriptDependencyStorageV1<T>(workspace:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,body:(store:RepositoryCacheStoreV1,control:ResourceLeaseControl)=>Promise<T>,wait:JavascriptDependencyBuildWaitV1={}):Promise<T|undefined>{
 try{return await withJavascriptDependencyStorageV1(workspace,invocation,phaseControl,body,wait);}
 catch(error){
  const refusal=javascriptDependencyAdmissionRefusalV1(error);
  if(refusal===undefined||!await growJavascriptDependencyImageV1(workspace,invocation,phaseControl,refusal,wait.language))throw error;
  return withJavascriptDependencyStorageV1(workspace,invocation,phaseControl,body,wait);
 }
}
