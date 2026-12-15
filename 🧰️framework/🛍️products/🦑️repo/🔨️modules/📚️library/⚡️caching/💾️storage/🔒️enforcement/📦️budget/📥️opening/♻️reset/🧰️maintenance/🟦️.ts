import{retireRepositoryProductLaneV1,type ProductLaneRetirementReasonV1}from"../🎯️lane/🟦️.ts";
import{requireNativeStorageRootCapabilityV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🛂️root-capability/🟦️.ts";
import {nativeImageVolumeUsedBytesSyncV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/⚖️availability/🟦️.ts";
import {type ImageRecoveryVolumeV1} from "../🧭️volume/🟦️.ts";
import{nativeRecomputableRetirementVerdictAtV1,nativeRecomputableRetirementPendingV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🧹️whole/🟦️.ts";
import{nativeImageRootV1,openExistingNativePlatformImageV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import nativeStorageSchema from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️json/🟦️.ts";
import nativeMountSchema from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/📂️mount/🧬️schema/🔣️json/🟦️.ts";
import {randomBytes} from "node:crypto";
import {readNativeImageRetirementFileV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🟦️.ts";
import {formatStampLanguagesV1} from "../../../../../../../🏗️build/🧷️format-stamps/🟨️.mjs";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,withRequestedIssuedResourceControlV1,type ScriptInvocation} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {acquireResourceLease,acquireQueuedResourceLease,captureResourceLeaseWriterProofV1,requireResourceLeaseWriterProofV1,resourceLeasePathV1,checkResourceLeaseControl,ResourceLeaseTimeoutErrorV1,type ResourceLeaseControl} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {captureOwnedCommandV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import {nativeImageInventoryV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📥️information/🟦️.ts";
import {captureNativeImageBackingAncestryV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/📂️mount/🟦️.ts";
import {nativeImageLinkedV1,requireNativeImagePublicationSettledV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {readNativeImageAncestryV1,requireNativeImageAncestryBindingV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🥾️boot/🟦️.ts";
import {callerOriginalRootV1} from "../../../../../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../🟦️.ts";
import {repositoryCacheBudgetV1,repositoryPartitionReclaimRuleV1,repositoryPartitionGrowthRecordV1,repositoryPartitionGrowthTargetV1,repositoryPartitionReclaimDueV1,repositoryRustReclaimWaitDueV1,repositoryPartitionRegrowDueV1,type RepositoryCachePartitionIdV1} from "../../../🟦️.ts";
import {createNativeImageReclaimPortV1,nativeImageReclaimMechanismV1,reclaimNativeImageV1,type NativeImageReclaimOutcomeV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/♻️reclaim/🟦️.ts";
import {formatDiskBytesV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/💽️disk/🟦️.ts";
import {NATIVE_IMAGE_KICK_V1,createNativeImageKickPortV1,kickNativeImageV1,nativeImageKickDueV1,nativeImageKickBackoffUntilV1,nativeImageKickIneffectiveTextV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/👟️kick/🟦️.ts";
import {NATIVE_IMAGE_SHARD_V1,createNativeImageShardDarwinLifecycleV1,dismantleNativeImageShardsV1,measureNativeImageShardV1,nativeImageShardFoldV1,nativeImageShardLayoutsV1,nativeImageShardSupportedV1,readNativeImageShardLedgerV1,reclaimNativeImageShardsV1,requireNativeImageShardRuleV1,type NativeImageShardLayoutV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import {nativeImageGrowCeilingBytesV1,nativeImageRotatableV1,nativeImageRotationBlockerV1,type NativeImageJournalVerdictV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔄️rotation/🟦️.ts";
import {createNativeImageDarwinGrowPortV1,growNativeImageV1,nativeImageGrownReceiptV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📈️grow/🟦️.ts";
import {COMPONENT_STORAGE_GATE_POLICY_V1,storageGrowDecisionV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🟦️.ts";
import {relayoutRepositoryPartitionV1,type RepositoryRelayoutOutcomeV1} from "../../../🧩️images/🟦️.ts";
import cachePolicy from "../../../🔣️policy.json" with {type:"json"};
import {existsSync,lstatSync,statSync,readFileSync,writeFileSync,renameSync} from "node:fs";
import {nativeStatfsSyncV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {join} from "node:path";
import {carryBeforeRetirementV1,inactivePublicationProtocolV1 as protocol,resetInactiveRepositoryCacheNamespaceV1,resetRepositoryCacheNamespaceV1} from "../🟦️.ts";
import {imageSlack,imageRecoverySkipReasonV1,isImageRecoveryStillDueV1,type ImageReclaimSkipReasonV1,type ImageRecoveryMeasurementV1} from "../🧭️volume/🟦️.ts";
import { refuseCachingV1 } from "../../../../../../📖️texts/🟦️.ts";

/** ⏭️ The one next step of an elastic recreation: an interrupted retirement is always resumed first (nothing may open the image while its terminal record exists), otherwise only a pressed image whose journal admits whole retirement is reset, a pressed image that does not (persistent state, foreign or incomplete charges) is declined, everything else is skipped. */
export function planElasticRegrowV1(row:Readonly<{record:boolean;due:boolean;verdict:string}>):"resume"|"skip"|"decline"|"reset"{return row.record?"resume":!row.due?"skip":nativeImageRotatableV1(row.verdict as NativeImageJournalVerdictV1)?"reset":"decline";}
/** 🌱️ What one elastic regrow answered: `retired` (an interrupted retirement was resumed or the image was retired; the next opener creates it at the elastic size), `held` (a command holds the image mapped: the exclusive non-waiting try ended silently), `journal` (the journal does not admit whole retirement, or the retirement failed), `linked` (a live link of the checkout points into the image, as the root `node_modules` into the dependencies image: its retirement would be refused and close the process admission, so it is never entered), `skipped` (not due). */
export type ElasticRegrowOutcomeV1="retired"|"grown"|"held"|"journal"|"linked"|"skipped";
/** 🧾️ Renders a bounded, single-line growth refusal with its underlying causes. */
export function formatRustImageGrowthDiagnosticV1(phase:string,reason:string,error?:unknown,details?:Readonly<Record<string,number|string>>):string{
 const causes=(value:unknown):string[]=>value instanceof AggregateError?[value.message,...value.errors.slice(0,4).flatMap(causes)]:value instanceof Error?[value.message]:typeof value==="string"?[value]:[];
 const text=causes(error).join(" | ").replace(/[\s\p{C}]+/gu," ").trim().slice(0,512);
 return JSON.stringify({version:1,kind:"repository-cache-grow-diagnostic",phase,reason,...details===undefined?{}:{details},...text?{error:text}:{}});
}
/** 🎚️ Issues the adapter's bounded signal through the same Original before capturing an image command. */
export function repositoryImageCommandRunnerV1(control:ResourceLeaseControl,directory:string,output:Readonly<{maximumBytes:number;maximumLines:number}>){
 return (program:string,args:readonly string[],signal?:AbortSignal)=>withRequestedIssuedResourceControlV1(control,0,
  actual=>captureOwnedCommandV1(program,args,directory,{control:actual,output}),signal);
}

function repositoryImageCommandPortsV1(control:ResourceLeaseControl,directory:string,output:Readonly<{maximumBytes:number;maximumLines:number}>){
 const run=repositoryImageCommandRunnerV1(control,directory,output);
 let settled=Promise.resolve();
 const retain=(work:Promise<string>)=>{settled=work.then(()=>{},()=>{});return work;};
 return {
  run:(program:string,args:readonly string[],signal?:AbortSignal)=>retain(run(program,args,signal)),
  cleanupRun:async(program:string,args:readonly string[],signal?:AbortSignal)=>{
   await settled;
   return retain(captureOwnedCommandV1(program,args,directory,{...signal===undefined?{}:{signal},output}));
  },
  settle:()=>settled,
 };
}

/** 📏️ The most bytes the backing of this elastic image may be stretched to right now: the cap its platform returns freed blocks from, raised to the host-derived ceiling only while its journal admits whole retirement (an image the rotation could never retire must not grow beyond what unmaps). A journal that cannot be read counts as not retirable.
 * @see ../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔄️rotation/🟦️.ts */
export function elasticStretchCeilingBytesV1(directory:string,receipt:Readonly<Record<string,unknown>>):number{
 let volumeBytes:number|undefined;try{const host=nativeStatfsSyncV1(directory);volumeBytes=host.blocks*host.bsize;}catch{}
 const capacity=typeof receipt.maximumPhysicalBytes==="number"?receipt.maximumPhysicalBytes:0;
 return nativeImageGrowCeilingBytesV1(process.platform,nativeRecomputableRetirementVerdictAtV1(nativeImageRootV1(directory),capacity),volumeBytes);
}
/** 📈️ Stretches the detached backing of an elastic image and commits its receipt under the exclusive image lease; a target above `elasticStretchCeilingBytesV1` is refused before anything is detached, so no caller can grow an image past the unmap limit. */
async function stretchElasticImageV1(control:ResourceLeaseControl,directory:string,receipt:Record<string,unknown>,filesystemBytes:number,progress?:(done:number)=>void):Promise<void>{
 if(filesystemBytes+1048576>elasticStretchCeilingBytesV1(directory,receipt))throw Error("Image growth above the cap its platform returns freed blocks from is refused / Das Wachstum eines Images über die Grenze, ab der die Plattform freie Blöcke zurückgibt, wird abgelehnt");
 const image=join(directory,"fixed.dmg"),receiptPath=join(directory,"image.json");
 const commands=repositoryImageCommandPortsV1(control,directory,{maximumBytes:1048576,maximumLines:32768});
 const port=createNativeImageDarwinGrowPortV1({image,cwd:directory,mountPoint:nativeImageRootV1(directory),...commands,signal:control.signal});
 try{
  await growNativeImageV1(port,{check:()=>checkResourceLeaseControl(control),backingBytes:()=>lstatSync(image).size,progress:done=>progress?.(done)},filesystemBytes);
 }finally{await commands.settle();}
 progress?.(4);
 const temporary=receiptPath+".grow";writeFileSync(temporary,JSON.stringify(nativeImageGrownReceiptV1(receipt,filesystemBytes)),{mode:0o600});renameSync(temporary,receiptPath);
}
/** 🛡️ Keeps the Rust growth policy’s host floor, scaled to the measured backing volume. */
export function repositoryRustGrowthReserveV1(hostTotalBytes:number):number|undefined{
 const {growHostFreeFloorBytes,growHostFreeFloorPercent}=cachePolicy.elastic.rust;
 return Number.isSafeInteger(hostTotalBytes)&&hostTotalBytes>0?Math.max(growHostFreeFloorBytes,Math.ceil(hostTotalBytes*growHostFreeFloorPercent/100)):undefined;
}
/** 📈️ Stretches a pressed elastic image in place (macOS: detach, `hdiutil resize` of the sparse backing, attach, receipt rewritten) under one exclusive non-waiting lease, so the stored data survives; `false` when the platform has no in-place growth, the image cannot grow, a command holds it or the stretch failed (the caller then falls back to the recreation). @see ../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📈️grow/🟦️.ts */
export async function growElasticImageInPlaceV1(workspace:string,control:ResourceLeaseControl,partition:"graph"|"rust"|"products",directory:string,minimumFreeBytes?:number):Promise<boolean|"held">{
 requireNativeStorageRootCapabilityV1(workspace,"grow-image");
 let phase="preflight";
 const report=(reason:string,error?:unknown,details?:Readonly<Record<string,number|string>>)=>{if(minimumFreeBytes!==undefined)console.error(formatRustImageGrowthDiagnosticV1(phase,reason,error,details));};
 if(process.platform!=="darwin"){report("platform");return false;}
 const target=minimumFreeBytes===undefined?repositoryPartitionGrowthTargetV1(workspace,partition):0,image=join(directory,"fixed.dmg"),receiptPath=join(directory,"image.json");
 if((minimumFreeBytes===undefined&&target===0)||!existsSync(image)){report("image-unavailable");return false;}
 let lease:Awaited<ReturnType<typeof acquireResourceLease>>;
 phase="lease";
 try{lease=await acquireResourceLease({directory:repositoryLeaseDirectoryV1(workspace),resource:"native-fixed-image:"+directory,mode:"exclusive",signal:control.signal,control,timeoutMs:0});}catch(error){checkResourceLeaseControl(control);report("held",error);return "held";}
 try{
  phase="receipt";
  const receipt=JSON.parse(readFileSync(receiptPath,"utf8")) as Record<string,unknown>,mount=nativeImageRootV1(directory);
  if(typeof receipt.filesystemBytes!=="number"){report("invalid-receipt");return false;}
  let filesystemBytes=target-1048576;
  if(minimumFreeBytes!==undefined){
   phase="measurement";
   if(partition!=="rust"||!Number.isSafeInteger(minimumFreeBytes)||minimumFreeBytes<=0||statSync(mount).dev===statSync(directory).dev){report("invalid-mount-or-request");return false;}
   const owned=nativeStatfsSyncV1(mount),host=nativeStatfsSyncV1(directory),needBytes=minimumFreeBytes-owned.bavail*owned.bsize;
   if(needBytes<=0)return true;
   const {growAlignBytes,growInitialBytes}=COMPONENT_STORAGE_GATE_POLICY_V1,hostReserveBytes=repositoryRustGrowthReserveV1(host.blocks*host.bsize);
   if(hostReserveBytes===undefined){report("invalid-host-capacity");return false;}
   const growth=storageGrowDecisionV1({needBytes,running:0,imageBytes:receipt.filesystemBytes,hostFreeBytes:host.bavail*host.bsize,hostReserveBytes,alignBytes:growAlignBytes,initialBytes:growInitialBytes});
   if(growth.kind!=="grow"){report(growth.kind,undefined,{needBytes,hostFreeBytes:host.bavail*host.bsize,hostReserveBytes});return false;}
   if(growth.targetBytes+1048576>cachePolicy.elastic.rust.maximumBytes){report("maximum-image-size",undefined,{needBytes,targetBytes:growth.targetBytes,maximumBytes:cachePolicy.elastic.rust.maximumBytes});return false;}
   filesystemBytes=growth.targetBytes;
   const ceilingBytes=elasticStretchCeilingBytesV1(directory,receipt);if(filesystemBytes+1048576>ceilingBytes){report("at-cap",undefined,{targetBytes:filesystemBytes+1048576,ceilingBytes});return false;}
  }
  if(filesystemBytes<=receipt.filesystemBytes){report("no-growth");return false;}
  phase="inventory";
  await stretchElasticImageV1(control,directory,receipt,filesystemBytes,done=>{phase=["inventory","resize","attach","verification","receipt-commit"][done]??phase;});
  return true;
 }catch(error){checkResourceLeaseControl(control);report("exception",error);return false;}
 finally{lease.release();}
}
/** 🪂️ Stretches an elastic image to a planned size once running commands release it: it waits (queued, bounded, cancellable) for the exclusive image lease instead of refusing, then grows in place; `true` when the image holds the target afterwards, `"held"` when the bounded wait elapsed, `false` when the platform cannot grow in place or the stretch failed. @see ../🟦️.ts */
export async function growElasticImageToV1(workspace:string,control:ResourceLeaseControl,directory:string,filesystemBytes:number,waitMilliseconds:number):Promise<boolean|"held">{
 requireNativeStorageRootCapabilityV1(workspace,"grow-image");
 if(process.platform!=="darwin"||!existsSync(join(directory,"fixed.dmg")))return false;
 let lease:Awaited<ReturnType<typeof acquireResourceLease>>;
 try{lease=await acquireQueuedResourceLease({directory:repositoryLeaseDirectoryV1(workspace),resource:"native-fixed-image:"+directory,mode:"exclusive",owner:randomBytes(12).toString("hex"),signal:control.signal,control,timeoutMs:waitMilliseconds,yielding:false});}catch{checkResourceLeaseControl(control);return "held";}
 try{
  const receipt=JSON.parse(readFileSync(join(directory,"image.json"),"utf8")) as Record<string,unknown>;
  if(typeof receipt.filesystemBytes!=="number")return false;
  if(receipt.filesystemBytes>=filesystemBytes)return true;
  await stretchElasticImageV1(control,directory,receipt,filesystemBytes);
  return true;
 }catch{checkResourceLeaseControl(control);return false;}
 finally{lease.release();}
}
/** 🧰️ Satisfies a pass's measured minimum in the quiescent Rust image using in-place growth. */
export function recoverRepositoryRustPassStorageV1(invocation:ScriptInvocation,control:ResourceLeaseControl,minimumFreeBytes:number):Promise<boolean|"held">{
 requireIssuedResourceControlInvocationV1(control,invocation);
 const workspace=requireNativeStorageRootCapabilityV1(callerOriginalRootV1(invocation.capabilities),"reset-partition").root,directory=repositoryCacheBudgetV1(workspace).partitions.rust.directory;
 return growElasticImageInPlaceV1(workspace,control,"rust",directory,minimumFreeBytes);
}
/** 🌱️ Recreates an elastic image (the graph, compiler or products image) at the first quiescent moment, or - with `drainMilliseconds` - by the queued exclusive turn of the retirement itself, which closes the queue so running commands finish and later ones wait behind it (no probe releases it first, so no later holder is admitted between the drain and the retirement), and otherwise: it resumes an interrupted retirement, or - only when the journal admits whole retirement - after a cheap precheck (an image that is `pressed` by the volume, or whose size and pressure from the image receipt and its mounted free space make it due) makes one non-waiting exclusive try that any holder ends silently (`held`), then the yielding reset; the next opener creates the image at the elastic size. A refusal inside the reset would close the whole process admission, so a journal that cannot be retired never enters it. It never fails the caller. */
export async function regrowElasticImageOutcomeV1(invocation:ScriptInvocation,control:ResourceLeaseControl,partition:"graph"|"rust"|"products"|"dependencies",pressed:boolean=false,recovery?:ImageRecoveryVolumeV1,drainMilliseconds:number=0):Promise<ElasticRegrowOutcomeV1>{
 try{
  requireIssuedResourceControlInvocationV1(control,invocation);const workspace=requireNativeStorageRootCapabilityV1(callerOriginalRootV1(invocation.capabilities),"reset-partition").root,declaration=repositoryCacheBudgetV1(workspace).partitions[partition],directory=declaration.directory;
  const record=nativeRecomputableRetirementPendingV1(directory);
  if(!record&&imageSlack.servingProfiles.includes(partition))return "skipped";
  if(recovery){
   if(process.platform!=="darwin"||!pressed)throw refuseCachingV1("invalid","storage.pressed-darwin-image-recovery-required");
   const result=await resetRepositoryCacheNamespaceV1(invocation,control,partition,recovery);
   return result.retiredImages===1?"retired":result.disposition??"skipped";
  }
  const verdict=nativeRecomputableRetirementVerdictAtV1(nativeImageRootV1(directory),declaration.capacityBytes);
  const due=pressed||repositoryPartitionRegrowDueV1(workspace,partition),plan=planElasticRegrowV1({record,due,verdict});
  if(plan==="skip")return "skipped";
  if(plan==="decline"){if(due)console.error("Image "+partition+" cannot be rotated while its journal is "+verdict+"; unblock it with: "+nativeImageRotationBlockerV1(verdict as NativeImageJournalVerdictV1)+" / Image "+partition+" kann nicht rotiert werden, solange sein Journal "+verdict+" lautet; freigeben mit: "+nativeImageRotationBlockerV1(verdict as NativeImageJournalVerdictV1));return "journal";}
  if(plan==="reset"&&nativeImageLinkedV1(directory))return "linked";
  if(plan==="reset"&&partition!=="dependencies"){const grown=await growElasticImageInPlaceV1(workspace,control,partition,directory);if(grown==="held")return "held";if(grown)return "grown";}
  if(plan==="reset"&&partition!=="dependencies")repositoryPartitionGrowthRecordV1(workspace,partition);
  if(plan==="reset"&&drainMilliseconds===0){try{(await acquireResourceLease({directory:repositoryLeaseDirectoryV1(workspace),resource:"native-fixed-image:"+directory,mode:"exclusive",signal:control.signal,control,timeoutMs:0})).release();}catch{checkResourceLeaseControl(control);return "held";}}
  await resetInactiveRepositoryCacheNamespaceV1(invocation,control,partition,drainMilliseconds>0);return "retired";
 }catch(error){checkResourceLeaseControl(control);return error instanceof Error&&error.message.startsWith("Resource lease timed out: native-")?"held":"journal";}
}
/** 🌱️ The boolean form of the regrow for callers that only ask whether an image was retired or resumed. */
export async function regrowElasticImageIfQuiescentV1(invocation:ScriptInvocation,control:ResourceLeaseControl,partition:"graph"|"rust"|"products"):Promise<boolean>{return ["retired","grown"].includes(await regrowElasticImageOutcomeV1(invocation,control,partition));}
/** 🧾️ The measured reason this nonwaiting reclaim could not complete. */

type ImageReclaimReceiptV1=Readonly<{version:1;kind:"repository-cache-reclaim";partition:RepositoryCachePartitionIdV1}&(
 {outcome:"skipped";reason:ImageReclaimSkipReasonV1;detail?:string;beforeBytes:0;afterBytes:0;settled:false}|
 {outcome:"reclaimed"}&NativeImageReclaimOutcomeV1)>;

/** 🧾️ Why an online return of freed blocks did not run, named by its cause and never by a guess about compilers. */
export type ImageKickRefusalV1="kick-oversize"|"kick-backoff"|"kick-ineffective"|"kick-unavailable";

/** 🔎️ The cause of an online return that gave nothing back, in the order of what can be done about it: an image above the size macOS unmaps (`maximumEffectiveContainerBytes` of the kick protocol: 32 GiB) can never return blocks in place, however often it is tried; then a kick that is still in its back-off after an ineffective one; then a kick that just ran and returned nothing; otherwise the platform, the mount or the lease did not allow it. Pure and language-agnostic. */
export function imageKickRefusalV1(input:Readonly<{imageBytes:number|undefined;backoffUntilMs:number|undefined;nowMs:number;effective:boolean|undefined;unmapLimitBytes:number}>):ImageKickRefusalV1{
 if(input.imageBytes!==undefined&&input.imageBytes>input.unmapLimitBytes)return "kick-oversize";
 if(input.backoffUntilMs!==undefined&&input.backoffUntilMs>input.nowMs)return "kick-backoff";
 return input.effective===false?"kick-ineffective":"kick-unavailable";
}

/** 💬️ The bilingual detail of a refused online return. */
export function imageKickRefusalTextV1(reason:ImageKickRefusalV1):string{
 return {
  "kick-oversize":"the image is larger than 32 GiB, the size up to which macOS returns freed blocks of a mounted image; only a whole retirement or a smaller image gives its host space back / das Image ist größer als 32 GiB, der Größe, bis zu der macOS freie Blöcke eines eingehängten Images zurückgibt; nur eine vollständige Entfernung oder ein kleineres Image gibt den Host-Platz zurück",
  "kick-backoff":"the last in-place return gave nothing back and is not repeated for an hour / die letzte direkte Rückgabe brachte nichts und wird eine Stunde lang nicht wiederholt",
  "kick-ineffective":"the in-place return ran and gave nothing back / die direkte Rückgabe lief und brachte nichts zurück",
  "kick-unavailable":"the in-place return is not possible now (platform, mount or a lease held by another cycle) / die direkte Rückgabe ist jetzt nicht möglich (Plattform, Einhängung oder eine Lease eines anderen Zyklus)"
 }[reason];
}

/** 👟️ Returns the freed blocks of a mounted image to the host while builds still hold it: where the platform can (macOS sibling volume, Linux `fstrim`) the kick runs under a nonwaiting shared lease, so it never overlaps an exclusive detach cycle and never waits for a build. A Windows image, an image that is not mounted, a held lease, a failure or a kick that reduced nothing answer `undefined` and the caller falls back to the exclusive cycle. @see ../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/👟️kick/🟦️.ts */
async function kickRepositoryImageOnlineV1(given:Readonly<{directory:string;image:string;leaseDirectory:string;resource:string;control:ResourceLeaseControl;progress?:(done:number,total:number)=>void}>):Promise<NativeImageReclaimOutcomeV1|Readonly<{refusal:ImageKickRefusalV1}>>{
 const unavailable={refusal:"kick-unavailable"} as const,sizeOf=():number|undefined=>{try{return statSync(given.image).size;}catch{return undefined;}},refused=(effective:boolean|undefined)=>({refusal:imageKickRefusalV1({imageBytes:sizeOf(),backoffUntilMs:ineffectiveKickUntilV1.get(given.image),nowMs:Date.now(),effective,unmapLimitBytes:NATIVE_IMAGE_KICK_V1.maximumEffectiveContainerBytes})} as const);
 const mount=nativeImageRootV1(given.directory);
 try{const root=lstatSync(mount),parent=lstatSync(given.directory);if(!root.isDirectory()||root.isSymbolicLink()||root.dev===parent.dev)return unavailable;}catch{return unavailable;}
 const output={maximumBytes:1048576,maximumLines:32768},port=existsSync(given.image)?createNativeImageKickPortV1(process.platform,{image:given.image,mountPoint:mount,run:repositoryImageCommandRunnerV1(given.control,given.directory,output),cleanupRun:(program,args,signal?:AbortSignal)=>captureOwnedCommandV1(program,args,given.directory,{...signal===undefined?{}:{signal},output})}):null;
 if(port===null)return unavailable;
 if(imageKickRefusalV1({imageBytes:sizeOf(),backoffUntilMs:ineffectiveKickUntilV1.get(given.image),nowMs:Date.now(),effective:undefined,unmapLimitBytes:NATIVE_IMAGE_KICK_V1.maximumEffectiveContainerBytes})!=="kick-unavailable")return refused(undefined);
 let lease:Awaited<ReturnType<typeof acquireResourceLease>>;
 try{lease=await acquireResourceLease({directory:given.leaseDirectory,resource:given.resource,mode:"shared",signal:given.control.signal,control:given.control,timeoutMs:0});}catch{checkResourceLeaseControl(given.control);return unavailable;}
 try{const result=await kickNativeImageV1(port,{check:()=>checkResourceLeaseControl(given.control),...given.progress===undefined?{}:{progress:given.progress}});
  if(result.effective)ineffectiveKickUntilV1.delete(given.image);else ineffectiveKickUntilV1.set(given.image,nativeImageKickBackoffUntilV1(Date.now()));
  if(!result.effective){const values={image:given.image,returned:formatDiskBytesV1(result.canaryReturnedBytes??0),written:formatDiskBytesV1(result.canaryBytes??0)};process.stderr.write(nativeImageKickIneffectiveTextV1("en",values)+"\n"+nativeImageKickIneffectiveTextV1("de",values)+"\n");}
  return result.effective?{beforeBytes:result.beforeBytes,afterBytes:result.afterBytes,settled:result.settled}:refused(false);}
 catch{checkResourceLeaseControl(given.control);return unavailable;}
 finally{lease.release();}
}

/** 🚚️ Gives every sub-area of a split partition its own image and moves the files of the home image into it, at the one moment nothing uses the partition: the exclusive whole-partition lease is taken without waiting, so a running build (which holds it shared) is never touched and the call answers `busy`; a stopped or refused run is resumed by the next one. A partition that is not split answers `disabled`. @see ../../🧩️images/🟦️.ts */
export async function relayoutRepositoryPartitionIfQuiescentV1(invocation:ScriptInvocation,control:ResourceLeaseControl,partition:RepositoryCachePartitionIdV1,progress?:(done:number,total:number)=>void):Promise<RepositoryRelayoutOutcomeV1>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 const workspace=requireNativeStorageRootCapabilityV1(callerOriginalRootV1(invocation.capabilities),"reset-partition").root,declared=repositoryCacheBudgetV1(workspace).partitions[partition],shards=declared.imageShards;
 if(!shards?.enabled||!nativeImageShardSupportedV1(process.platform))return{status:"disabled",steps:[],movedBytes:0};
 const directory=declared.directory,leaseDirectory=repositoryLeaseDirectoryV1(workspace),output={maximumBytes:1048576,maximumLines:32768};
 let lease:Awaited<ReturnType<typeof acquireResourceLease>>;
 try{lease=await acquireResourceLease({directory:leaseDirectory,resource:"native-fixed-image:"+directory,mode:"exclusive",signal:control.signal,control,timeoutMs:0});}catch{checkResourceLeaseControl(control);return{status:"busy",steps:[],movedBytes:0};}
 try{
  const check=()=>checkResourceLeaseControl(control),lifecycle=createNativeImageShardDarwinLifecycleV1({run:repositoryImageCommandRunnerV1(control,directory,output),check});
  const lock=async<T>(body:()=>Promise<T>)=>{const ledger=await acquireResourceLease({directory:leaseDirectory,resource:NATIVE_IMAGE_SHARD_V1.ledgerLockResource+directory,mode:"exclusive",signal:control.signal,control,timeoutMs:NATIVE_IMAGE_SHARD_V1.commandMilliseconds});try{return await body();}finally{ledger.release();}};
  return await relayoutRepositoryPartitionV1({directory,rule:requireNativeImageShardRuleV1(shards),platform:process.platform,lifecycle,lock,hostFreeBytes:()=>{const row=nativeStatfsSyncV1(directory);return row.bavail*row.bsize;},reserveBytes:cachePolicy.elastic.rust.pressureFreeBytes,now:Date.now,check,...progress===undefined?{}:{progress}});
 }finally{lease.release();}
}
/** 🧹️ Retires every shard of a sharded partition whole (after a queued exclusive turn of at most `waitMilliseconds` when asked, else one nonwaiting try) so its home image can be retired in its turn (a capsule with live shards or shard entries is no disposable image): the exclusive whole-partition lease is taken without waiting, so a running build (it holds the partition shared) is never touched and the call answers `busy`; each shard is retired under its own exclusive lease taken without waiting and a busy mount is never forced, so a shard in use stays and ends the pass as `partial`. A partition that is not split answers `disabled`. @see ../../🧩️images/🟦️.ts */
export async function dismantleRepositoryPartitionShardsIfQuiescentV1(invocation:ScriptInvocation,control:ResourceLeaseControl,partition:RepositoryCachePartitionIdV1,waitMilliseconds:number=0):Promise<Readonly<{status:"disabled"|"busy"|"partial"|"done";retired:readonly string[]}>>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 const workspace=requireNativeStorageRootCapabilityV1(callerOriginalRootV1(invocation.capabilities),"reset-partition").root,declared=repositoryCacheBudgetV1(workspace).partitions[partition],shards=declared.imageShards;
 if(!shards?.enabled||!nativeImageShardSupportedV1(process.platform))return{status:"disabled",retired:[]};
 const directory=declared.directory,leaseDirectory=repositoryLeaseDirectoryV1(workspace),output={maximumBytes:1048576,maximumLines:32768},exclusive=(resource:string,timeoutMs:number)=>acquireResourceLease({directory:leaseDirectory,resource,mode:"exclusive",signal:control.signal,control,timeoutMs});
 let lease:Awaited<ReturnType<typeof acquireResourceLease>>;
 try{lease=waitMilliseconds>0?await acquireQueuedResourceLease({directory:leaseDirectory,resource:"native-fixed-image:"+directory,mode:"exclusive",owner:randomBytes(12).toString("hex"),signal:control.signal,control,timeoutMs:waitMilliseconds,yielding:false}):await exclusive("native-fixed-image:"+directory,0);}catch(error){checkResourceLeaseControl(control);if(!/timed out/iu.test(String((error as Error)?.message)))throw error;return{status:"busy",retired:[]};}
 try{
  const check=()=>checkResourceLeaseControl(control),real=createNativeImageShardDarwinLifecycleV1({run:repositoryImageCommandRunnerV1(control,directory,output),check});
  const lifecycle={...real,async retire(layout:NativeImageShardLayoutV1){const own=await exclusive(layout.leaseResource,0);try{await real.retire(layout);}finally{own.release();}}} as typeof real;
  const lock=async<T>(body:()=>Promise<T>)=>{const ledger=await exclusive(NATIVE_IMAGE_SHARD_V1.ledgerLockResource+directory,NATIVE_IMAGE_SHARD_V1.commandMilliseconds);try{return await body();}finally{ledger.release();}};
  carryBeforeRetirementV1(partition,directory,nativeImageRootV1(directory));
  const done=await dismantleNativeImageShardsV1({directory,now:Date.now,lifecycle,lock,check});
  return{status:done.clean?"done":"partial",retired:done.retired};
 }finally{lease.release();}
}
const shardKickedAtV1=new Map<string,number>(),ineffectiveKickUntilV1=new Map<string,number>();
/** 🧩️ Returns the freed blocks of every image of a sharded partition (the home image and one image per key) while builds still hold them: each due image is kicked under its own nonwaiting shared lease, so an exclusive cycle of one image never blocks the others, an image that fails or whose lease is held is skipped, and the answer adds up over the kicked images. `undefined` when no image gave blocks back and the caller falls back to the exclusive cycle. @see ../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts */
async function kickRepositoryShardsOnlineV1(given:Readonly<{directory:string;rule:NonNullable<ReturnType<typeof repositoryCacheBudgetV1>["partitions"][RepositoryCachePartitionIdV1]["imageShards"]>;reclaimRule:Parameters<typeof nativeImageKickDueV1>[0];leaseDirectory:string;control:ResourceLeaseControl;progress?:(done:number,total:number)=>void}>):Promise<NativeImageReclaimOutcomeV1|undefined>{
 const output={maximumBytes:1048576,maximumLines:32768},layouts=nativeImageShardLayoutsV1(given.directory,nativeImageShardFoldV1(readNativeImageShardLedgerV1(given.directory))).filter(layout=>existsSync(layout.image));
 const outcome=await reclaimNativeImageShardsV1({layouts,rule:given.reclaimRule,hooks:{check:()=>checkResourceLeaseControl(given.control),...given.progress===undefined?{}:{progress:given.progress}},ports:{
  measure:layout=>{const row=measureNativeImageShardV1(layout);return row&&{allocatedBytes:row.allocatedBytes,usedBytes:row.usedBytes,hostFreeBytes:row.hostFreeBytes,sinceLastKickMilliseconds:Date.now()-(shardKickedAtV1.get(layout.image)??0)};},
  lease:async layout=>{try{const lease=await acquireResourceLease({directory:given.leaseDirectory,resource:layout.leaseResource,mode:"shared",signal:given.control.signal,control:given.control,timeoutMs:0});return()=>lease.release();}catch{checkResourceLeaseControl(given.control);return undefined;}},
  port:layout=>createNativeImageKickPortV1(process.platform,{image:layout.image,mountPoint:layout.mountPoint,run:repositoryImageCommandRunnerV1(given.control,layout.directory,output),cleanupRun:(program,args,signal?:AbortSignal)=>captureOwnedCommandV1(program,args,layout.directory,{...signal===undefined?{}:{signal},output})}),
  backedOff:layout=>(ineffectiveKickUntilV1.get(layout.image)??0)>Date.now(),
  kicked:(layout,outcome)=>{shardKickedAtV1.set(layout.image,Date.now());if(outcome.effective)ineffectiveKickUntilV1.delete(layout.image);else ineffectiveKickUntilV1.set(layout.image,nativeImageKickBackoffUntilV1(Date.now()));}
 }});
 for(const row of outcome.rows)if(row.status==="kicked"&&row.outcome&&!row.outcome.effective){const values={image:layouts.find(layout=>layout.id===row.id)!.image,returned:formatDiskBytesV1(row.outcome.canaryReturnedBytes??0),written:formatDiskBytesV1(row.outcome.canaryBytes??0)};process.stderr.write(nativeImageKickIneffectiveTextV1("en",values)+"\n"+nativeImageKickIneffectiveTextV1("de",values)+"\n");}
 return outcome.effective?{beforeBytes:outcome.beforeBytes,afterBytes:outcome.afterBytes,settled:outcome.settled}:undefined;
}

/** ♻️ Returns the host blocks an idle, bloated image holds without recreating it. With `onlineOnly` (a compiler runs below the image) only the online return of freed blocks runs, under the shared lease and without moving, detaching or recreating anything; whatever it cannot return stays for the next quiet moment (`compiler-active`). One exclusive nonwaiting lease guards the cycle. Routine reclaim uses the partition bloat rule, and automatic reclaim rechecks pressure and slack under that lease. */
export async function reclaimImageIfQuiescentV1(invocation:ScriptInvocation,control:ResourceLeaseControl,partition:RepositoryCachePartitionIdV1,progress?:(done:number,total:number)=>void,recovery?:ImageRecoveryVolumeV1,options?:Readonly<{onlineOnly?:boolean}>):Promise<ImageReclaimReceiptV1>{
 const receipt={version:1,kind:"repository-cache-reclaim",partition} as const;
 const skip=(reason:ImageReclaimSkipReasonV1,detail?:string)=>({...receipt,outcome:"skipped",reason,...detail===undefined?{}:{detail},beforeBytes:0,afterBytes:0,settled:false} as const);
 const mechanism=nativeImageReclaimMechanismV1(process.platform);if(mechanism===null)return skip("platform");
 let failure:ImageReclaimSkipReasonV1="inspection-failed";
 try{
  requireIssuedResourceControlInvocationV1(control,invocation);const workspace=requireNativeStorageRootCapabilityV1(callerOriginalRootV1(invocation.capabilities),"reset-partition").root,directory=repositoryCacheBudgetV1(workspace).partitions[partition].directory;
  checkResourceLeaseControl(control);
  if(nativeRecomputableRetirementPendingV1(directory))return skip("retirement-pending");
  if(options?.onlineOnly!==true&&!recovery&&repositoryCacheBudgetV1(workspace).partitions[partition].imageShards?.enabled)try{await relayoutRepositoryPartitionIfQuiescentV1(invocation,control,partition);}catch{checkResourceLeaseControl(control);}
  if(recovery?!imageSlack.reclaimProfiles.includes(partition):!repositoryPartitionReclaimDueV1(workspace,partition))return skip(recovery?"recovery-profile":"not-due");
  const leaseDirectory=repositoryLeaseDirectoryV1(workspace),resource="native-fixed-image:"+directory;
  const shards=repositoryCacheBudgetV1(workspace).partitions[partition].imageShards;
  const online=shards?.enabled?await kickRepositoryShardsOnlineV1({directory,rule:shards,reclaimRule:repositoryPartitionReclaimRuleV1(partition),leaseDirectory,control,progress}):await kickRepositoryImageOnlineV1({directory,image:join(directory,mechanism.imageName),leaseDirectory,resource,control,progress});
  checkResourceLeaseControl(control);
  if(online!==undefined&&!("refusal" in online))return {...receipt,outcome:"reclaimed",...online};
  if(options?.onlineOnly===true)return online===undefined?skip("compiler-active"):skip(online.refusal,imageKickRefusalTextV1(online.refusal));
  if(imageSlack.servingProfiles.includes(partition))return skip("serving-store");
  failure="lease-failed";
  const lease=await acquireResourceLease({directory:leaseDirectory,resource,mode:"exclusive",signal:control.signal,control,timeoutMs:0});
  try{
   failure="inspection-failed";
   checkResourceLeaseControl(control);
   if(nativeRecomputableRetirementPendingV1(directory))return skip("retirement-pending");
   const image=join(directory,mechanism.imageName);
   if(recovery){
    const root=nativeImageRootV1(directory),backing=lstatSync(image,{throwIfNoEntry:false}),parent=lstatSync(directory),mount=lstatSync(root);
    if(!backing?.isFile()||backing.isSymbolicLink()||backing.nlink!==1||backing.dev!==parent.dev||!parent.isDirectory()||parent.isSymbolicLink()||!mount.isDirectory()||mount.isSymbolicLink()||mount.dev===parent.dev)return skip("backing-unavailable");
    const host=nativeStatfsSyncV1(directory),usedBytes=nativeImageVolumeUsedBytesSyncV1(root,nativeStatfsSyncV1(root));
    if(usedBytes===undefined)return skip("measurement-unavailable");
    const reason=imageRecoverySkipReasonV1({
     device:backing.dev,mountDevice:mount.dev,availableBytes:host.bavail*host.bsize,totalBytes:host.blocks*host.bsize,
     allocatedBytes:backing.blocks*512,usedBytes,
    },recovery);
    if(reason!==undefined)return skip(reason);
   }
   const port=existsSync(image)?createNativeImageReclaimPortV1(process.platform,{image,cwd:directory,mountPoint:nativeImageRootV1(directory),quiescent:true,run:repositoryImageCommandRunnerV1(control,directory,{maximumBytes:1048576,maximumLines:32768}),cleanupRun:(program,args,signal?:AbortSignal)=>captureOwnedCommandV1(program,args,directory,{...signal===undefined?{}:{signal},output:{maximumBytes:1048576,maximumLines:32768}})}):null;
   if(port===null)return skip("backing-unavailable");
   failure="reclaim-failed";
   const result=await reclaimNativeImageV1(port,{check:()=>checkResourceLeaseControl(control),progress});
   checkResourceLeaseControl(control);
   return {...receipt,outcome:"reclaimed",...result};
  }finally{
   try{lease.release();}catch(error){failure="lease-release-failed";throw error;}
  }
 }catch(error){
  checkResourceLeaseControl(control);
  return skip(failure==="lease-failed"&&error instanceof ResourceLeaseTimeoutErrorV1?"lease-timeout":failure,error instanceof Error?error.message.slice(0,400):String(error).slice(0,400));
 }
}

/** 🛂️ Accepts one exact published backing and measures whether its mounted filesystem is worth returning host blocks from. */
function captureRepositoryRustReclaimV1(directory:string,image:string,root:string,declared:Readonly<{filesystemBytes:number;capacityBytes:number}>){
 const ancestry=captureNativeImageBackingAncestryV1(directory),backing=lstatSync(image,{bigint:true}),dir=lstatSync(directory,{bigint:true}),mount=lstatSync(root,{bigint:true});
 const receiptPath=join(directory,protocol.receipt),receipt=readNativeImageRetirementFileV1(receiptPath,protocol.maximumReceiptBytes),published=JSON.parse(receipt.bytes.toString());
 if(validateJsonSchemaSubset(nativeStorageSchema.definitions.ImageReceipt,published,nativeStorageSchema,[nativeMountSchema]).length||published.filesystemBytes!==declared.filesystemBytes||published.maximumPhysicalBytes>declared.capacityBytes||backing.dev!==dir.dev||backing.ino!==BigInt(published.ino)||backing.size!==BigInt(published.size)||!mount.isDirectory()||mount.isSymbolicLink()||mount.dev===dir.dev)throw refuseCachingV1("invalid","storage.original-mounted-rust-image-required");
 requireNativeImageAncestryBindingV1({published:published.ancestry,current:readNativeImageAncestryV1(directory)});
 const check=()=>{
  ancestry();requireNativeImagePublicationSettledV1(directory);
  const current=lstatSync(image,{bigint:true});
  if(!current.isFile()||current.isSymbolicLink()||current.nlink!==1n||current.dev!==backing.dev||current.ino!==backing.ino||current.size!==backing.size||readNativeImageRetirementFileV1(receiptPath,protocol.maximumReceiptBytes).stamp!==receipt.stamp||nativeRecomputableRetirementPendingV1(directory))throw refuseCachingV1("failed","storage.original-rust-backing-or-publication-changed");
  return current;
 };
 const due=()=>{
  const current=check(),mounted=lstatSync(root,{bigint:true}),host=nativeStatfsSyncV1(directory),volume=nativeStatfsSyncV1(root);
  const usedBytes=nativeImageVolumeUsedBytesSyncV1(root,volume);
  return mounted.isDirectory()&&!mounted.isSymbolicLink()&&mounted.dev===mount.dev&&mounted.ino===mount.ino&&mounted.mode===mount.mode
    &&repositoryRustReclaimWaitDueV1({hostFreeBytes:host.bavail*host.bsize,hostTotalBytes:host.blocks*host.bsize,
     mountedFreeBytes:volume.bavail*volume.bsize,allocatedBytes:Number(current.blocks*512n),usedBytes});
 };
 return {check,due};
}

/** 🗺️ Holds the current mapping to this one backed mount before starting any reclaim effect. */
function requireRepositoryRustReclaimMappingV1(information:Record<string,unknown>,image:string,root:string):void{
 const rows=information.images;
 if(!Array.isArray(rows)||rows.length>1024)throw refuseCachingV1("invalid","storage.complete-bounded-rust-image-inventory-required");
 const entries=rows.filter(row=>row?.["image-path"]===image),mounts=rows.flatMap(row=>Array.isArray(row?.["system-entities"])?row["system-entities"].filter((entity:Record<string,unknown>)=>entity?.["mount-point"]===root):[]);
 const entities=entries[0]?.["system-entities"];
 if(entries.length!==1||!Array.isArray(entities)||mounts.length!==1||!entities.includes(mounts[0])
  ||entities.some(entity=>entity?.["mount-point"]!==undefined&&entity["mount-point"]!==root)
  ||typeof entities[0]?.["dev-entry"]!=="string"||!/^\/dev\/disk[0-9]+$/u.test(entities[0]["dev-entry"]))throw refuseCachingV1("invalid","storage.exact-original-rust-image-mapping-required");
}

type RustReclaimWaitReasonV1="platform"|"backing-unavailable"|"not-due"|"opportunity-ended"|"lease-timeout"|"lease-failed"|"reclaim-failed";
type RustReclaimPhaseV1="backing-inspection"|"lease-acquisition"|"writer-proof"|"backing-recheck"|"inventory"|"mapping"|"detach"|"attach"|"allocation"|"reclaim"|"cleanup-inventory"|"cleanup-detach"|"cleanup-attach"|"cleanup-scratch"|"lease-release";

/** 🧾️ Keeps each localized notice single-line and bounded while preserving the native command's trailing diagnostic. */
function renderRustReclaimWaitFailureV1(phase:RustReclaimPhaseV1,error:unknown):string{
 const {maximumDiagnosticCharacters:limit,failureNotice}=schema.$defs.RustReclaimWait.const;
 const message=error instanceof Error?error.message:typeof error==="string"?error:"";
 const half=Math.floor((limit-3)/2),bounded=message.length<=limit?message:message.slice(0,half)+" … "+message.slice(-half);
 const reason=bounded.replace(/[\s\p{C}]+/gu," ").trim()||"—";
 return formatStampLanguagesV1(process.env).map(language=>failureNotice[language as keyof typeof failureNotice].replace("{phase}",()=>phase).replace("{reason}",()=>reason)).join("\n");
}

/** ⏳️ Gives the exact existing Rust image a brief operator-only exclusive turn while disk pressure and eligibility hold. */
export async function reclaimRepositoryRustImageWithWaitV1(invocation:ScriptInvocation,control:ResourceLeaseControl,progress?:(done:number,total:number)=>void){
 requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(control);
 const receipt={version:1,kind:"repository-cache-reclaim-wait",partition:"rust"} as const;
 const skip=(reason:RustReclaimWaitReasonV1)=>({...receipt,outcome:"skipped",reason,beforeBytes:0,afterBytes:0,settled:false} as const);
 const mechanism=nativeImageReclaimMechanismV1(process.platform);
 if(process.platform!=="darwin"||mechanism===null)return skip("platform");
 const ended=refuseCachingV1("failed","storage.rust-reclaim-opportunity-ended");
 let failure:RustReclaimWaitReasonV1="backing-unavailable",phase:RustReclaimPhaseV1="backing-inspection";
 const details:{phase:RustReclaimPhaseV1;error:unknown}[]=[];
 const record=(at:RustReclaimPhaseV1,error:unknown)=>{
  const limit=schema.$defs.RustReclaimWait.const.maximumDiagnosticFailures;
  for(const cause of error instanceof AggregateError?error.errors.slice(0,limit):[error]){
   if(cause!==ended&&details.length<limit&&!details.some(row=>Object.is(row.error,cause)))details.push({phase:at,error:cause});
  }
 };
 const observe=async<T>(at:RustReclaimPhaseV1,step:()=>Promise<T>):Promise<T>=>{
  try{return await step();}catch(error){record(at,error);throw error;}
 };
 try{
  const{partition,maximumWaitMilliseconds}=schema.$defs.RustReclaimWait.const;
  if(partition!==receipt.partition)throw refuseCachingV1("invalid","storage.rust-reclaim-partition-must-match-the-receipt");
  const workspace=requireNativeStorageRootCapabilityV1(callerOriginalRootV1(invocation.capabilities),"reset-partition").root,declared=repositoryCacheBudgetV1(workspace).partitions[partition];
  const{directory}=declared,image=join(directory,mechanism.imageName),root=nativeImageRootV1(directory),held=captureRepositoryRustReclaimV1(directory,image,root,declared);
  if(!held.due())return skip("not-due");
  failure="lease-failed";phase="lease-acquisition";
  const leaseDirectory=repositoryLeaseDirectoryV1(workspace),resource="native-fixed-image:"+directory,path=resourceLeasePathV1(leaseDirectory,resource);
  const lease=await acquireQueuedResourceLease({directory:leaseDirectory,resource,mode:"exclusive",owner:randomBytes(12).toString("hex"),signal:control.signal,control,timeoutMs:maximumWaitMilliseconds,yielding:false,onWait:()=>{if(!held.due())throw ended;}});
  failure="reclaim-failed";phase="writer-proof";
  const protocol=schema.$defs.InactivePublicationProtocol.const,commands=repositoryImageCommandPortsV1(control,directory,{maximumBytes:protocol.maximumInformationBytes,maximumLines:protocol.maximumInformationLines});
  try{
   const proof=captureResourceLeaseWriterProofV1(lease,leaseDirectory,resource,control);
   const check=()=>{
    checkResourceLeaseControl(control);
    try{requireResourceLeaseWriterProofV1(proof,{directory:leaseDirectory,resource,path},control);}catch(error){record("writer-proof",error);throw error;}
    try{held.check();}catch(error){record("backing-recheck",error);throw error;}
   };
   phase="backing-recheck";
   check();if(!held.due())return skip("opportunity-ended");
   phase="reclaim";
   let mappingChecked=false;
   const port=createNativeImageReclaimPortV1(process.platform,{image,cwd:directory,mountPoint:root,run:async(program,args,signal?:AbortSignal)=>{
    check();
    if(!mappingChecked&&(program!==mechanism.detachProgram||args.length!==2||args[0]!=="info"||args[1]!=="-plist"))throw refuseCachingV1("invalid","storage.rust-image-device-must-be-observed-before");
    const value=await commands.run(program,args,signal);
    check();
    if(!mappingChecked){
     const information=nativeImageInventoryV1(value);
     try{requireRepositoryRustReclaimMappingV1(information,image,root);}catch(error){record("mapping",error);throw error;}
     if(!held.due())throw ended;
     mappingChecked=true;
    }
    return value;
   },cleanupRun:commands.cleanupRun});
   if(port===null)throw refuseCachingV1("failed","storage.native-rust-reclaim-port-unavailable");
   return {...receipt,outcome:"reclaimed" as const,...await reclaimNativeImageV1({
    ...port,
    attachedDevice:cleanup=>observe(cleanup?"cleanup-inventory":"inventory",()=>port.attachedDevice(cleanup)),
    detach:(device,cleanup)=>observe(cleanup?"cleanup-detach":"detach",()=>port.detach(device,cleanup)),
    attach:phase=>observe(phase===undefined?"attach":"cleanup-attach",()=>port.attach(phase)),
    allocatedBytes:()=>{try{return port.allocatedBytes();}catch(error){record("allocation",error);throw error;}},
    dispose:()=>{try{port.dispose();}catch(error){record("cleanup-scratch",error);throw error;}},
   },{check,progress})};
  }catch(error){record(phase,error);throw error;}
  finally{await commands.settle();try{lease.release();}catch(error){record("lease-release",error);throw error;}}
 }catch(error){
  checkResourceLeaseControl(control);
  if(error===ended)return skip("opportunity-ended");
  if(failure==="lease-failed"&&error instanceof ResourceLeaseTimeoutErrorV1)return skip("lease-timeout");
  record(phase,error);
  for(const detail of details)console.error(renderRustReclaimWaitFailureV1(detail.phase,detail.error));
  return skip(failure);
 }
}

/** ⏳️ Whether the automatic Rust retirement is deferred: only while no recomputable retirement is pending, the image is mounted and the host still has at least the floor of free bytes (an unknown free amount never defers).
 * @see ./🧪️tests/🟦️.ts */
export function deferAutomaticRustRetirementV1(row:Readonly<{pending:boolean;mounted:boolean;free:number|null;floor:number}>):boolean{return !row.pending&&row.mounted&&row.free!==null&&row.free>=row.floor;}

/** ⏳️ Whether the Rust image may keep its task regrow instead of retiring: its retirement is not pending, the actual issued image mounts and, after a recheck of that receiver (closed in every case), the host still has the pressure-free bytes the policy names.
 * @see ./🧪️tests/🟦️.ts */
export async function deferUsableRustTaskRegrowV1(invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<boolean>{
 requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(control);
 const workspace=requireNativeStorageRootCapabilityV1(callerOriginalRootV1(invocation.capabilities),"reset-partition").root,declaration=repositoryCacheBudgetV1(workspace).partitions.rust,directory=declaration.directory;
 if(nativeRecomputableRetirementPendingV1(directory))return false;
 let image:Awaited<ReturnType<typeof openExistingNativePlatformImageV1>>;
 try{image=await openExistingNativePlatformImageV1({directory,leaseDirectory:repositoryLeaseDirectoryV1(workspace),filesystemBytes:declaration.filesystemBytes,maximumPhysicalBytes:declaration.capacityBytes,control},"mounted");}catch{return false;}
 try{await image.recheck();const host=nativeStatfsSyncV1(image.root);return deferAutomaticRustRetirementV1({pending:false,mounted:true,free:host.bavail*host.bsize,floor:cachePolicy.elastic.rust.pressureFreeBytes});}
 finally{await image.close();}
}

/** 🎯️ Retires one exact idle home-image product lane under whole-image custody. */
export async function retireRepositoryProductLaneIfQuiescentV1(invocation:ScriptInvocation,control:ResourceLeaseControl,id:string,report?:(reason:ProductLaneRetirementReasonV1,detail?:string)=>void):Promise<"removed"|"held"|"refused">{
 requireIssuedResourceControlInvocationV1(control,invocation);const workspace=requireNativeStorageRootCapabilityV1(callerOriginalRootV1(invocation.capabilities),"reset-partition").root,directory=repositoryCacheBudgetV1(workspace).partitions.rust.directory;
 let lease:Awaited<ReturnType<typeof acquireResourceLease>>;try{lease=await acquireResourceLease({directory:repositoryLeaseDirectoryV1(workspace),resource:"native-fixed-image:"+directory,mode:schema.$defs.ProductLaneRetirement.const.imageLeaseMode as "shared",signal:control.signal,control,timeoutMs:0});}catch{checkResourceLeaseControl(control);report?.("image-lease");return"held";}
 try{checkResourceLeaseControl(control);if(nativeRecomputableRetirementPendingV1(directory)){report?.("identity");return"refused";}const root=nativeImageRootV1(directory);if(process.platform==="darwin"&&statSync(root).dev===statSync(directory).dev){report?.("identity");return"refused";}return retireRepositoryProductLaneV1(root,id,()=>checkResourceLeaseControl(control),report);}finally{lease.release();}
}
