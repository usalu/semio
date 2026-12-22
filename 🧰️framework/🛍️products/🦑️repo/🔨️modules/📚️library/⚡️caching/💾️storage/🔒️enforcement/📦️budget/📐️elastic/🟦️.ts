import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {basename,dirname,join} from "node:path";
import {nativeImageReclaimDueV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/♻️reclaim/🟦️.ts";
import {NATIVE_IMAGE_SHARD_V1,nativeImageShardCapBytesV1,nativeImageVolumeBytesV1,nativeImageVolumeScaledBytesV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import {nativeFreeSpaceSyncV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {nativeStorageMountedAtV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts";
import {nativeImageSparseAdmissionBytesV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts";
import {repositoryHostFloorBytesV1} from "../🛡️floor/🟦️.ts";
import { refuseCachingV1 } from "../../../../📖️texts/🟦️.ts";

/** 🔄️ The partitions whose image is sized elastically when it is created (`elastic` of the policy). */
export type ElasticPartitionIdV1="graph"|"products"|"rust";
/** 📐️ The elastic sizing rule of an image (`elastic.<partition>` of the policy). */
export type ElasticRuleV1=Readonly<{needBytes:number;floorBytes:number;headroomPercent:number;hostFreeReservePercent:number;growHostFreeFloorBytes:number;growHostFreeFloorPercent:number;alignBytes:number;maximumBytes:number;minimumBytes:number;reclaimFloorBytes:number;reclaimRatioPercent:number;reclaimTightHostFreeBytes:number;automatic:boolean;pressureFreeBytes:number}>;
/** 🧱️ The most bytes one image may be born or grown with on a platform: the measured limit up to which the platform returns freed blocks of a mounted image to the host (macOS unmaps APFS containers only up to 2^35 bytes), `Infinity` for a platform without a limit. An image above it can never give blocks back, so no sizing rule may produce one. Pure and language-agnostic. @see ../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🧬️schema/🔣️.json */
export function imageCapBytesV1(platform:string=process.platform,volumeBytes?:number):number{return nativeImageShardCapBytesV1(platform,volumeBytes===undefined?undefined:{volumeBytes})||Infinity;}
/** 🌱️ The most bytes a mounted image may be stretched to: the cap its platform returns freed blocks from, or, where the shard protocol declares `hostGrowth`, the host-derived ceiling (never above the image maximum the volume allows). A born image never exceeds `imageCapBytesV1`; only the in-place stretch may pass it.
 * @see ../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🧬️schema/🔣️.json */
export function imageGrowCapBytesV1(platform:string=process.platform,volumeBytes?:number):number{const base=imageCapBytesV1(platform,volumeBytes);return Number.isFinite(base)?Math.max(base,Math.min(NATIVE_IMAGE_SHARD_V1.volume.hostGrowth.imageMaximumBytes,nativeImageVolumeScaledBytesV1(NATIVE_IMAGE_SHARD_V1.volume.imageMaximum,volumeBytes))):base;}
/** 🏋️ Whether a live image was born above the cap of its platform (it can never return freed blocks and is retired at the next quiescent moment once it is bloated). Pure and language-agnostic. */
export function imageOversizeV1(receiptBytes:number|null|"missing",platform:string=process.platform,volumeBytes?:number):boolean{return typeof receiptBytes==="number"&&receiptBytes>imageCapBytesV1(platform,volumeBytes);}
/** 📏️ The working set a worker's scan of a cache partition measured (`partitions.json` of the fleet store): the bytes its files hold without the backing file of the image itself, which the scan counts too. */
export function workingSetBytesV1(scan:Readonly<{bytes:number;backingBytes:number}>):number{return Math.max(0,scan.bytes-scan.backingBytes);}
/** 🧩️ How many images of at most `capBytes` hold a measured working set, and how large each is: as many as keep every image below the high-water mark (`highWaterBasisPoints`) of the cap, each sized so its share of the working set fills at most the high-water mark of it, aligned up, within the minimum and the aligned cap; refused when the host cannot hold the working set (sparse images cost only what is written) within its free bytes less the host floor (`nativeImageHostFloorBytesV1`, the share of the volume the host keeps free). Pure and language-agnostic.
 * @see ../🧬️schema/🔣️.json */
export function imageShardPlanV1(input:Readonly<{workingSetBytes:number;capBytes:number;alignBytes:number;minimumBytes:number;highWaterBasisPoints:number;hostFreeBytes:number;hostFloorBytes:number}>):Readonly<{shards:number;perShardBytes:number;totalBytes:number}|{refused:"host-free"}>{
 const cap=Math.floor(input.capBytes/input.alignBytes)*input.alignBytes,usable=Math.floor(cap*input.highWaterBasisPoints/10000),room=Math.max(0,input.hostFreeBytes-input.hostFloorBytes);
 if(input.workingSetBytes>room)return{refused:"host-free"};
 const shards=Math.max(1,Math.ceil(input.workingSetBytes/usable)),share=Math.ceil(input.workingSetBytes/shards),want=Math.ceil(Math.ceil(share*10000/input.highWaterBasisPoints)/input.alignBytes)*input.alignBytes,perShardBytes=Math.min(cap,Math.max(input.minimumBytes,want));
 return{shards,perShardBytes,totalBytes:shards*perShardBytes};
}
/** 🖼️ Sizes a new image from its working set and the host: need times headroom, capped by the rule's maximum and by what the host volume may give (its free bytes minus the reserve), aligned down, never below the given minimum (the rule's `minimumBytes`, not the declared capacity: a host with less free space than the declared capacity still gets an image that fits). */
export function elasticCapacityV1(rule:ElasticRuleV1,minimumBytes:number,hostFreeBytes:number,volumeBytes?:number):number{
 const wanted=Math.ceil(rule.needBytes*(100+rule.headroomPercent)/100),ceiling=Math.min(rule.maximumBytes,imageCapBytesV1(process.platform,volumeBytes),Math.floor(hostFreeBytes*(100-rule.hostFreeReservePercent)/100)),target=Math.min(wanted,Math.max(ceiling,minimumBytes));
 return Math.max(minimumBytes,Math.floor(target/rule.alignBytes)*rule.alignBytes);
}
/** 🧮️ The smallest image a host of `hostFreeBytes` is born with for a rule: the rule's `minimumBytes` cut down to the share the host may give (`100 - hostFreeReservePercent` of its free bytes, aligned down to the rule's alignment), but never below the rule's `floorBytes`, the smallest image that still works (a compile needs its workspaces): the shares of all partitions add up to less than the host (see `hostSharePercentV1`) unless a floor needs more, and a host that cannot give the floor is refused up front (`requireImageFitsHostV1`) instead of getting an image that exhausts its storage mid-command. */
export function elasticMinimumV1(rule:Pick<ElasticRuleV1,"alignBytes"|"hostFreeReservePercent"|"floorBytes">,minimumBytes:number,hostFreeBytes:number):number{
 const share=Math.floor(hostFreeBytes*(100-rule.hostFreeReservePercent)/100);
 return Math.max(rule.floorBytes,Math.min(minimumBytes,Math.floor(share/rule.alignBytes)*rule.alignBytes));
}
/** 🥧️ The share of the host's free bytes one partition may be born with: an elastic one gets `100 - hostFreeReservePercent`, a fixed one its declared `hostSharePercent`; the shares of all partitions of the policy add up to at most 90 so that the images born one after the other can never promise more than the host has. */
export function hostSharePercentV1(policy:Readonly<{partitions:Readonly<Record<string,Readonly<{hostSharePercent?:number}>>>;elastic?:Readonly<Record<string,Pick<ElasticRuleV1,"hostFreeReservePercent">>>}>,partition:string):number{
 const rule=policy.elastic?.[partition];
 return rule?100-rule.hostFreeReservePercent:policy.partitions[partition]?.hostSharePercent??0;
}
/** 📏️ The capacity a new fixed image gets: its declared capacity, cut down to the share of the host's free bytes (aligned down to whole MiB) but never below the declared need (aligned up to whole MiB: a share that cannot hold what the partition is declared to need is no sizing), never below 64 MiB or the declaration when that is smaller. */
export function hostShareCapacityV1(declaredBytes:number,hostSharePercent:number,hostFreeBytes:number,needBytes:number=0):number{
 const share=Math.floor(hostFreeBytes*hostSharePercent/100/1048576)*1048576,need=Math.ceil(needBytes/1048576)*1048576;
 return Math.max(Math.min(declaredBytes,67108864),Math.min(declaredBytes,Math.max(share,need)));
}
/** 🌗️ The plan of a cache image on a host: the declared capacity cut down to `sharePercent` of the free bytes above the host floor (aligned down to whole MiB), or degraded when that share is below the minimum the cache needs to be of use; a degraded plan names the minimum (never above the declaration) and the cache is built without. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️plan.py */
export function hostSharePlanV1(input:Readonly<{declaredBytes:number;sharePercent:number;hostFreeBytes:number;hostFloorBytes:number;minimumBytes:number}>):Readonly<{kind:"sized"|"degraded";bytes:number}>{
 const room=Math.max(0,input.hostFreeBytes-input.hostFloorBytes),share=Math.floor(room*input.sharePercent/100/1048576)*1048576,minimum=Math.ceil(input.minimumBytes/1048576)*1048576;
 return share<minimum?Object.freeze({kind:"degraded" as const,bytes:Math.min(input.declaredBytes,minimum)}):Object.freeze({kind:"sized" as const,bytes:Math.min(input.declaredBytes,share)});
}
/** 🧾️ The smallest capacity the cache image of a partition needs per host platform (`minimumBytes` of the policy), with the host floor of the volume (the policy's own minimum floor while the volume is unknown), or undefined for a partition whose image is not optional. */
export function partitionMinimumV1(policy:Readonly<{partitions:Readonly<Record<string,Readonly<{minimumBytes?:Readonly<Record<string,number>>}&Record<string,unknown>>>>}>,partition:string,volumeBytes?:number,platform:string=process.platform):Readonly<{minimumBytes:number;hostFloorBytes:number}>|undefined{
 const minimumBytes=policy.partitions[partition]?.minimumBytes?.[platform];
 return minimumBytes===undefined?undefined:Object.freeze({minimumBytes,hostFloorBytes:repositoryHostFloorBytesV1(volumeBytes??0)});
}
/** 🥣️ Whether the cache image of a partition that is not born yet cannot be given by the host (its plan is degraded): the build then runs without the image. */
export function partitionDegradedV1(directory:string,declaredBytes:number,hostSharePercent:number|undefined,minimum:ReturnType<typeof partitionMinimumV1>):boolean{
 if(!minimum||hostSharePercent===undefined||readImageReceiptBytesV1(directory)!=="missing")return false;
 const host=hostFreeForSizingV1(directory);
 return host!==undefined&&hostSharePlanV1({declaredBytes,sharePercent:hostSharePercent,hostFreeBytes:host.availableBytes,hostFloorBytes:minimum.hostFloorBytes,minimumBytes:minimum.minimumBytes}).kind==="degraded";
}
/** 🥣️ The typed bilingual notice of a cache image the host cannot spare: the build continues without the image (direct, unbacked lane) and is degraded; nothing was created. */
export class ImageDegradedErrorV1 extends Error{
 readonly code="image-degraded" as const;readonly partition:string;readonly minimumBytes:number;readonly hostFreeBytes:number;readonly en:string;readonly de:string;
 constructor(partition:string,minimumBytes:number,hostFreeBytes:number){
  const need=Math.ceil(minimumBytes/1048576),free=Math.floor(hostFreeBytes/1048576),en=`The host cannot spare the "${partition}" cache image (at least ${need} MiB above the host floor; ${free} MiB free): the build runs without the image and is degraded. Free disk space (for example with "repo cache gc") to get the cache back.`,de=`Der Wirt kann das Cache-Abbild "${partition}" nicht entbehren (mindestens ${need} MiB über dem Wirtsboden; ${free} MiB frei): der Build läuft ohne Abbild und ist eingeschränkt. Speicherplatz freigeben (zum Beispiel mit "repo cache gc"), um den Cache zurückzubekommen.`;
  super(en+" | "+de);this.name="ImageDegradedErrorV1";this.partition=partition;this.minimumBytes=minimumBytes;this.hostFreeBytes=hostFreeBytes;this.en=en;this.de=de;
 }
}
const noticedDegradedImagesV1=new Set<string>();
/** 🛤️ Runs `backed` (the work that needs the cache image) and, when the host cannot spare the image (`ImageDegradedErrorV1`), prints its bilingual notice once per partition and continues with `direct` (the direct, unbacked lane that creates no image); every other error propagates. `notice` writes one line and `noticed` is the set of partitions already announced.
 * @see ImageDegradedErrorV1 */
export async function withImageDegradedDirectLaneV1<T>(backed:()=>Promise<T>,direct:()=>Promise<T>,notice:(line:string)=>void=line=>{process.stderr.write(line+"\n");},noticed:Set<string>=noticedDegradedImagesV1):Promise<T>{
 try{return await backed();}catch(error){
  if(!(error instanceof ImageDegradedErrorV1))throw error;
  if(!noticed.has(error.partition)){noticed.add(error.partition);notice(error.en+" / "+error.de);}
  return direct();
 }
}
/** 🪶️ The capacity a new image is born with on a host that holds only `hostFreeBytes`: `hdiutil resize` refuses any size beyond the free bytes of the host volume although the backing stays sparse (`nativeImageSparseAdmissionBytesV1`), so a declaration the host cannot hold is cut down to the free bytes less the initial extent (aligned down to whole MiB), never below 64 MiB or the declaration when that is smaller. Pure and language-agnostic.
 * @see ../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts */
export function hostFitCapacityV1(capacityBytes:number,hostFreeBytes:number):number{
 const room=Math.floor(Math.max(0,hostFreeBytes-nativeImageSparseAdmissionBytesV1(0))/1048576)*1048576;
 return Math.max(Math.min(capacityBytes,67108864),Math.min(capacityBytes,room));
}
/** 🧾️ The bytes the image of a partition must at least have to be of use: an elastic rule's `floorBytes`, else the declared `needBytes` of the host platform (the capacity that holds what its writers need, ledger share included), else 0. */
export function partitionNeedBytesV1(policy:Readonly<{partitions:Readonly<Record<string,Readonly<{needBytes?:Readonly<Record<string,number>>}&Record<string,unknown>>>>;elastic?:Readonly<Record<string,Pick<ElasticRuleV1,"floorBytes">>>}>,partition:string,platform:string=process.platform):number{
 return policy.elastic?.[partition]?.floorBytes??policy.partitions[partition]?.needBytes?.[platform]??0;
}
/** 🚫️ The typed bilingual refusal of an image the host cannot hold: it names the partition, what it needs and what the host has free, so that a short disk is told as such before any image is born instead of surfacing later as an exhausted storage. */
export class ImageDoesNotFitHostErrorV1 extends Error{
 readonly code="image-does-not-fit-host" as const;readonly partition:string;readonly requiredBytes:number;readonly hostFreeBytes:number;readonly en:string;readonly de:string;
 constructor(partition:string,requiredBytes:number,hostFreeBytes:number){
  const need=Math.ceil(requiredBytes/1048576),free=Math.floor(hostFreeBytes/1048576),en=`The "${partition}" cache image needs ${need} MiB but the host volume has only ${free} MiB free. Free disk space (for example with "repo cache gc") and run the command again; nothing was created.`,de=`Das Cache-Abbild "${partition}" braucht ${need} MiB, das Wirtsvolumen hat aber nur ${free} MiB frei. Speicherplatz freigeben (zum Beispiel mit "repo cache gc") und den Befehl erneut ausführen; es wurde nichts angelegt.`;
  super(en+" | "+de);this.name="ImageDoesNotFitHostErrorV1";this.partition=partition;this.requiredBytes=requiredBytes;this.hostFreeBytes=hostFreeBytes;this.en=en;this.de=de;
 }
}
/** 🌱️ Whether a born image smaller than its floor is to be recreated now: its receipt pins fewer bytes than the floor and the host can give the floor once the image's own host allocation (returned by its removal) is counted; an image the host cannot regrow is left alone and refused only where a compile needs it (`requireImageAtFloorV1`). */
export function elasticBelowFloorDueV1(receipt:ReturnType<typeof readImageReceiptBytesV1>,floorBytes:number,hostFreeBytes:number,allocatedBytes:number):boolean{
 return typeof receipt==="number"&&receipt<floorBytes&&hostFreeBytes+allocatedBytes>=floorBytes;
}
/** 🚫️ The typed bilingual refusal of a born image that is smaller than the floor its partition needs (an image born before the floor was declared, or under a pinned host): a compile in it would charge more than the image holds and end as an exhausted storage, so it is told as what it is, together with the remedy. */
export class ImageBelowFloorErrorV1 extends Error{
 readonly code="image-below-floor" as const;readonly partition:string;readonly capacityBytes:number;readonly floorBytes:number;readonly en:string;readonly de:string;
 constructor(partition:string,capacityBytes:number,floorBytes:number){
  const have=Math.floor(capacityBytes/1048576),need=Math.ceil(floorBytes/1048576),en=`The "${partition}" cache image holds ${have} MiB but at least ${need} MiB are needed. Free disk space and run "repo cache gc"; the image is recreated at its declared size by the next regrow, or remove it while no command runs.`,de=`Das Cache-Abbild "${partition}" fasst ${have} MiB, mindestens ${need} MiB sind nötig. Speicherplatz freigeben und "repo cache gc" ausführen; das Abbild wird beim nächsten Neuaufbau in der deklarierten Grösse neu angelegt, oder es wird entfernt, solange kein Befehl läuft.`;
  super(en+" | "+de);this.name="ImageBelowFloorErrorV1";this.partition=partition;this.capacityBytes=capacityBytes;this.floorBytes=floorBytes;this.en=en;this.de=de;
 }
}
/** 🧱️ Requires the capacity of a born image to reach the floor of its partition (a partition without a floor passes). */
export function requireImageAtFloorV1(partition:string,capacityBytes:number,floorBytes:number):void{
 if(floorBytes>0&&capacityBytes<floorBytes)throw new ImageBelowFloorErrorV1(partition,capacityBytes,floorBytes);
}
/** 🛑️ Refuses an image that is not born yet when the honest free bytes of its host volume cannot hold what the partition needs plus the initial extent a creation admits; an image that exists, or a partition without a declared need, is never refused here. */
export function requireImageFitsHostV1(partition:string,receipt:ReturnType<typeof readImageReceiptBytesV1>,requiredBytes:number,hostFreeBytes:number|undefined):void{
 const admission=nativeImageSparseAdmissionBytesV1(requiredBytes);
 if(receipt==="missing"&&hostFreeBytes!==undefined&&hostFreeBytes<admission)throw new ImageDoesNotFitHostErrorV1(partition,admission,hostFreeBytes);
}
/** 🧾️ The size an image receipt pins: a whole number of MiB of at least 32 MiB, else null for an unreadable or malformed receipt; `missing` marks an image that is not born yet. */
export function readImageReceiptBytesV1(directory:string):number|null|"missing"{
 try{
  const bytes=(JSON.parse(readFileSync(join(directory,"image.json"),"utf8")) as {maximumPhysicalBytes?:unknown}).maximumPhysicalBytes;
  return Number.isSafeInteger(bytes)&&(bytes as number)%1048576===0&&(bytes as number)>=33554432?bytes as number:null;
 }catch(error){return (error as NodeJS.ErrnoException)?.code==="ENOENT"?"missing":null;}
}
/** 🏔️ The largest size an existing image may grow to: the host's free bytes plus the image's own host allocation, less the larger of the absolute floor `growHostFreeFloorBytes` and `growHostFreeFloorPercent` of that sum (the host keeps that much free even when the image fills up), never above the rule's maximum. Pure and language-agnostic. */
export function elasticGrowthCeilingV1(rule:Pick<ElasticRuleV1,"growHostFreeFloorBytes"|"growHostFreeFloorPercent"|"maximumBytes">,hostFreeBytes:number,allocatedBytes:number=0,volumeBytes?:number):number{
 const total=hostFreeBytes+allocatedBytes,kept=Math.max(rule.growHostFreeFloorBytes,Math.floor(total*rule.growHostFreeFloorPercent/100));
 return Math.min(rule.maximumBytes,imageCapBytesV1(process.platform,volumeBytes),Math.max(0,total-kept));
}
/** 📈️ The size a pressed image grows to: half again its capacity (at least the next alignment step), never above the growth ceiling (`elasticGrowthCeilingV1`); a capacity that cannot grow answers itself. The same size serves the in-place growth of a mounted-out image and the birth of a recreated one. */
export function elasticGrowthV1(rule:ElasticRuleV1,capacityBytes:number,hostFreeBytes:number,allocatedBytes:number=0,volumeBytes?:number):number{
 const ceiling=elasticGrowthCeilingV1(rule,hostFreeBytes,allocatedBytes,volumeBytes),wanted=Math.ceil(capacityBytes*3/2/rule.alignBytes)*rule.alignBytes,target=Math.floor(Math.min(wanted,ceiling)/rule.alignBytes)*rule.alignBytes;
 return Math.max(capacityBytes,target);
}
/** 🧷️ Where the grown size of an elastic image waits for the next image (the control storage beside the images, one file for every partition): the reset removes the image directory together with its receipt, so the size must live outside it. */
export function elasticGrowthFileV1(directory:string):string{return join(dirname(directory),"c","elastic-growth.json");}
/** 📖️ The grown size recorded for the partition of `directory`, or 0. */
export function readElasticGrowthV1(directory:string):number{
 try{const bytes=(JSON.parse(readFileSync(elasticGrowthFileV1(directory),"utf8")) as Record<string,unknown>)[basename(directory)];return Number.isSafeInteger(bytes)&&(bytes as number)>0?bytes as number:0;}catch{return 0;}
}
/** 📝️ Records the grown size of the partition of `directory` for its next image. */
export function writeElasticGrowthV1(directory:string,bytes:number):void{
 const file=elasticGrowthFileV1(directory);let rows:Record<string,unknown>={};
 try{rows=JSON.parse(readFileSync(file,"utf8"));}catch{}
 mkdirSync(dirname(file),{recursive:true});writeFileSync(file,JSON.stringify({...rows,[basename(directory)]:bytes}));
}
let pinnedHostFreeBytesV1:number|undefined,pinnedVolumeBytesV1:number|undefined;
/** 📌️ Pins the host free bytes every image still to be born is sized from (`undefined` restores the live host volume), so a deterministic caller such as a private test repository sizes images independently of the disk and load of the host it runs on; images already born keep their receipt. */
export function pinHostFreeBytesForSizingV1(bytes:number|undefined):void{
 if(bytes!==undefined&&!(Number.isSafeInteger(bytes)&&bytes>0))throw refuseCachingV1("invalid","storage.positive-pinned-host-free-bytes-required");
 pinnedHostFreeBytesV1=bytes;
}
/** 📌️ Pins the volume size the image caps are scaled to (`undefined` restores the measured volume, which stays unscaled while the host free bytes are pinned), so a deterministic caller sizes images independently of the volume it runs on. */
export function pinVolumeBytesForSizingV1(bytes:number|undefined):void{
 if(bytes!==undefined&&!(Number.isSafeInteger(bytes)&&bytes>0))throw refuseCachingV1("invalid","storage.positive-pinned-host-free-bytes-required");
 pinnedVolumeBytesV1=bytes;
}
/** 💽️ The size of the volume that holds the partitions, which scales the image caps: the pinned bytes, else the live volume, unscaled (`undefined`) while the host free bytes are pinned or the volume cannot be measured. */
export function volumeForSizingV1(directory:string):number|undefined{
 return pinnedVolumeBytesV1??(pinnedHostFreeBytesV1===undefined?nativeImageVolumeBytesV1(dirname(directory)):undefined);
}
/** 🌡️ The host free bytes a new image is sized from: the pinned bytes, else the live volume that holds the partitions (answered by the nearest existing ancestor while `.cache/b` is not created yet, which is exactly when every unborn image is sized), or undefined when it cannot be measured. */
export function hostFreeForSizingV1(directory:string):{availableBytes:number}|undefined{
 return pinnedHostFreeBytesV1===undefined?nativeFreeSpaceSyncV1(dirname(directory),{nearest:true}):{availableBytes:pinnedHostFreeBytesV1};
}
/** 🪪️ The capacity of an elastic image: the one its receipt pins (never clamped to the rule's maximum nor snapped up to the declared minimum: a published image keeps its exact envelope, also when it exceeds the image cap, until a governed recreation births its successor) when an image exists, else the elastic size a new image would get, raised to the grown size a pressed predecessor recorded as far as the host allows; an unreadable receipt keeps the declared capacity. */
export function effectiveCapacityV1(directory:string,minimumBytes:number,rule:ElasticRuleV1):number{
 const receipt=readImageReceiptBytesV1(directory);
 if(receipt===null)return minimumBytes;
 if(receipt!=="missing")return receipt;
 const host=hostFreeForSizingV1(directory);if(!host)return minimumBytes;
 const volume=volumeForSizingV1(directory),base=elasticCapacityV1(rule,elasticMinimumV1(rule,minimumBytes,host.availableBytes),host.availableBytes,volume),grown=readElasticGrowthV1(directory);
 return Math.max(base,Math.min(grown,rule.maximumBytes,imageCapBytesV1(process.platform,volume),Math.floor(elasticGrowthCeilingV1(rule,host.availableBytes,0,volume)/rule.alignBytes)*rule.alignBytes));
}
/** 📌️ The capacity of a partition without an elastic rule: the one its receipt pins when an image exists and fits the declared capacity (an image keeps the size it was born with, larger or smaller than the declaration, and a changed declaration takes effect only through the explicit reset that births a new image), else (a partition with a `minimum`) the plan of `hostSharePlanV1`, else the declared capacity cut down to the host share of a fixed partition (`hostSharePercent`) and to what the host can hold (`hostFitCapacityV1`) when the image is not born yet; an unreadable receipt keeps the declared capacity. */
export function pinnedCapacityV1(directory:string,declaredBytes:number,hostSharePercent?:number,needBytes:number=0,minimum?:ReturnType<typeof partitionMinimumV1>):number{
 const receipt=readImageReceiptBytesV1(directory);
 if(typeof receipt==="number")return receipt;
 const born=receipt==="missing"?Math.floor(Math.min(declaredBytes,nativeStorageMountedAtV1(directory)?imageCapBytesV1(process.platform,volumeForSizingV1(directory)):Infinity)/1048576)*1048576:declaredBytes;
 if(receipt!=="missing")return born;
 const host=hostFreeForSizingV1(directory);
 if(!host)return born;
 if(minimum&&hostSharePercent!==undefined)return hostFitCapacityV1(hostSharePlanV1({declaredBytes:born,sharePercent:hostSharePercent,hostFreeBytes:host.availableBytes,hostFloorBytes:minimum.hostFloorBytes,minimumBytes:minimum.minimumBytes}).bytes,host.availableBytes);
 return hostFitCapacityV1(hostSharePercent===undefined?born:hostShareCapacityV1(born,hostSharePercent,host.availableBytes,needBytes),host.availableBytes);
}

/** 🧲️ Whether an image holds host blocks it no longer uses: the host allocation is compared with the bytes used inside (at least the ratio and at least the floor, an eighth of the floor while the host volume is nearly full). The decision is the framework's `nativeImageReclaimDueV1`; the rule only carries the three numbers. */
export function elasticBloatedV1(rule:Pick<ElasticRuleV1,"reclaimFloorBytes"|"reclaimRatioPercent"|"reclaimTightHostFreeBytes">,allocatedBytes:number,usedBytes:number,hostFreeBytes:number):boolean{
 return nativeImageReclaimDueV1(rule,allocatedBytes,usedBytes,hostFreeBytes);
}
