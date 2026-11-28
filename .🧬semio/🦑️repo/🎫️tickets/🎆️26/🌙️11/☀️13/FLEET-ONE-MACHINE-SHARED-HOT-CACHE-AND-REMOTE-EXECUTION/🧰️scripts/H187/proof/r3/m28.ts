import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {basename,dirname,join} from "node:path";
import {nativeImageReclaimDueV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/♻️reclaim/🟦️.ts";
import {nativeImageShardCapBytesV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import {nativeFreeSpaceSyncV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {hostBudgetBirthBytesV1,hostBudgetImageCapBytesV1} from "./m24.ts";

/** 🔄️ The partitions whose image is sized elastically when it is created (`elastic` of the policy). */
export type ElasticPartitionIdV1="graph"|"products"|"rust";
/** 📐️ The elastic sizing rule of an image (`elastic.<partition>` of the policy). */
export type ElasticRuleV1=Readonly<{needBytes:number;floorBytes:number;headroomPercent:number;hostFreeReservePercent:number;growHostFreeFloorBytes:number;growHostFreeFloorPercent:number;alignBytes:number;reclaimFloorBytes:number;reclaimRatioPercent:number;reclaimTightHostFreeBytes:number;automatic:boolean;pressureFreeBytes:number}>;
/** 🧱️ The most bytes one image may be born or grown with on a platform: the measured limit up to which the platform returns freed blocks of a mounted image to the host (macOS unmaps APFS containers only up to 2^35 bytes), `Infinity` for a platform without a limit. An image above it can never give blocks back, so no sizing rule may produce one. Pure and language-agnostic. @see ../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🧬️schema/🔣️.json */
export function imageCapBytesV1(platform:string=process.platform):number{return nativeImageShardCapBytesV1(platform)||Infinity;}
/** 🏋️ Whether a live image was born above the cap of its platform (it can never return freed blocks and is retired at the next quiescent moment once it is bloated). Pure and language-agnostic. */
export function imageOversizeV1(receiptBytes:number|null|"missing",platform:string=process.platform):boolean{return typeof receiptBytes==="number"&&receiptBytes>imageCapBytesV1(platform);}
/** 📏️ The working set a worker's scan of a cache partition measured (`partitions.json` of the fleet store): the bytes its files hold without the backing file of the image itself, which the scan counts too. */
export function workingSetBytesV1(scan:Readonly<{bytes:number;backingBytes:number}>):number{return Math.max(0,scan.bytes-scan.backingBytes);}
/** 🧩️ How many images of at most `capBytes` hold a measured working set, and how large each is: as many as keep every image below the high-water mark (`highWaterBasisPoints`) of the cap, each sized so its share of the working set fills at most the high-water mark of it, aligned up, within the minimum and the aligned cap; refused when the host cannot hold the working set (sparse images cost only what is written) within its free bytes less the reserve. Pure and language-agnostic.
 * @see ../🧬️schema/🔣️.json */
export function imageShardPlanV1(input:Readonly<{workingSetBytes:number;capBytes:number;alignBytes:number;minimumBytes:number;highWaterBasisPoints:number;hostFreeBytes:number;hostFreeReservePercent:number}>):Readonly<{shards:number;perShardBytes:number;totalBytes:number}|{refused:"host-free"}>{
 const cap=Math.floor(input.capBytes/input.alignBytes)*input.alignBytes,usable=Math.floor(cap*input.highWaterBasisPoints/10000),room=Math.floor(input.hostFreeBytes*input.hostFreeReservePercent/100);
 if(input.workingSetBytes>room)return{refused:"host-free"};
 const shards=Math.max(1,Math.ceil(input.workingSetBytes/usable)),share=Math.ceil(input.workingSetBytes/shards),want=Math.ceil(Math.ceil(share*10000/input.highWaterBasisPoints)/input.alignBytes)*input.alignBytes,perShardBytes=Math.min(cap,Math.max(input.minimumBytes,want));
 return{shards,perShardBytes,totalBytes:shards*perShardBytes};
}
/** 🖼️ Sizes a new image from its working set and the host: need times headroom, capped by the platform's image cap, by the planned cap of the host cache budget (`capBytes`, `Infinity` without a plan) and by what the host volume may give (its free bytes less the reserve share), aligned down, never below the rule's floor (the smallest image that still works). Pure and language-agnostic. */
export function elasticCapacityV1(rule:ElasticRuleV1,hostFreeBytes:number,capBytes:number=Infinity):number{
 const wanted=Math.ceil(rule.needBytes*(100+rule.headroomPercent)/100),ceiling=Math.min(imageCapBytesV1(),capBytes,Math.floor(hostFreeBytes*(100-rule.hostFreeReservePercent)/100)),target=Math.min(wanted,Math.max(ceiling,rule.floorBytes));
 return Math.max(rule.floorBytes,Math.floor(target/rule.alignBytes)*rule.alignBytes);
}
/** 🧾️ The bytes the image of a partition must at least have to be of use: an elastic rule's `floorBytes`, else the declared `needBytes` of the host platform (the capacity that holds what its writers need, ledger share included), else 0. */
export function partitionNeedBytesV1(policy:Readonly<{partitions:Readonly<Record<string,Readonly<{needBytes?:Readonly<Record<string,number>>}>>>;elastic?:Readonly<Record<string,Pick<ElasticRuleV1,"floorBytes">>>}>,partition:string,platform:string=process.platform):number{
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
/** 🛑️ Refuses an image that is not born yet when the honest free bytes of its host volume cannot hold what the partition needs; an image that exists, or a partition without a declared need, is never refused here. */
export function requireImageFitsHostV1(partition:string,receipt:ReturnType<typeof readImageReceiptBytesV1>,requiredBytes:number,hostFreeBytes:number|undefined):void{
 if(receipt==="missing"&&hostFreeBytes!==undefined&&hostFreeBytes<requiredBytes)throw new ImageDoesNotFitHostErrorV1(partition,requiredBytes,hostFreeBytes);
}
/** 🧾️ The size an image receipt pins: a whole number of MiB of at least 32 MiB, else null for an unreadable or malformed receipt; `missing` marks an image that is not born yet. */
export function readImageReceiptBytesV1(directory:string):number|null|"missing"{
 try{
  const bytes=(JSON.parse(readFileSync(join(directory,"image.json"),"utf8")) as {maximumPhysicalBytes?:unknown}).maximumPhysicalBytes;
  return Number.isSafeInteger(bytes)&&(bytes as number)%1048576===0&&(bytes as number)>=33554432?bytes as number:null;
 }catch(error){return (error as NodeJS.ErrnoException)?.code==="ENOENT"?"missing":null;}
}
/** 🏔️ The largest size an existing image may grow to: the host's free bytes plus the image's own host allocation, less the larger of the absolute floor `growHostFreeFloorBytes` and `growHostFreeFloorPercent` of that sum (the host keeps that much free even when the image fills up), never above the platform's image cap nor the planned cap of the host cache budget (`capBytes`). Pure and language-agnostic. */
export function elasticGrowthCeilingV1(rule:Pick<ElasticRuleV1,"growHostFreeFloorBytes"|"growHostFreeFloorPercent">,hostFreeBytes:number,allocatedBytes:number=0,capBytes:number=Infinity):number{
 const total=hostFreeBytes+allocatedBytes,kept=Math.max(rule.growHostFreeFloorBytes,Math.floor(total*rule.growHostFreeFloorPercent/100));
 return Math.min(imageCapBytesV1(),capBytes,Math.max(0,total-kept));
}
/** 📈️ The size a pressed image grows to: half again its capacity (at least the next alignment step), never above the growth ceiling (`elasticGrowthCeilingV1`); a capacity that cannot grow answers itself. The same size serves the in-place growth of a mounted-out image and the birth of a recreated one. */
export function elasticGrowthV1(rule:ElasticRuleV1,capacityBytes:number,hostFreeBytes:number,allocatedBytes:number=0,capBytes:number=Infinity):number{
 const ceiling=elasticGrowthCeilingV1(rule,hostFreeBytes,allocatedBytes,capBytes),wanted=Math.ceil(capacityBytes*3/2/rule.alignBytes)*rule.alignBytes,target=Math.floor(Math.min(wanted,ceiling)/rule.alignBytes)*rule.alignBytes;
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
let pinnedHostFreeBytesV1:number|undefined;
/** 📌️ Pins the host free bytes every image still to be born is sized from (`undefined` restores the live host volume), so a deterministic caller such as a private test repository sizes images independently of the disk and load of the host it runs on; images already born keep their receipt. */
export function pinHostFreeBytesForSizingV1(bytes:number|undefined):void{
 if(bytes!==undefined&&!(Number.isSafeInteger(bytes)&&bytes>0))throw Error("Positive pinned host free bytes required");
 pinnedHostFreeBytesV1=bytes;
}
/** 🌡️ The host free bytes a new image is sized from: the pinned bytes, else the live volume that holds the partitions, or undefined when it cannot be measured. */
export function hostFreeForSizingV1(directory:string):{availableBytes:number}|undefined{
 return pinnedHostFreeBytesV1===undefined?nativeFreeSpaceSyncV1(dirname(directory)):{availableBytes:pinnedHostFreeBytesV1};
}
/** 🏦️ The most one image of a directory may be born or grown with under the host cache budget: the largest planned shard, at least the floor of the rule; `Infinity` without a (fresh) plan. */
export function plannedImageCapBytesV1(directory:string,floorBytes:number=0,alignBytes:number=1):number{
 const cap=hostBudgetImageCapBytesV1(dirname(directory),basename(directory));
 return cap===Infinity?Infinity:Math.max(floorBytes,Math.floor(cap/alignBytes)*alignBytes);
}
/** 🌱️ The capacity a new elastic image is born with (no receipt is read): the elastic size under the plan of the host cache budget, raised to the grown size a pressed predecessor recorded as far as the host and the plan allow. */
export function elasticBornCapacityV1(directory:string,rule:ElasticRuleV1):number{
 const host=hostFreeForSizingV1(directory),cap=plannedImageCapBytesV1(directory,rule.floorBytes,rule.alignBytes);
 if(!host)return elasticCapacityV1(rule,Infinity,cap);
 const base=elasticCapacityV1(rule,host.availableBytes,cap),grown=readElasticGrowthV1(directory);
 return Math.max(base,Math.min(grown,Math.floor(elasticGrowthCeilingV1(rule,host.availableBytes,0,cap)/rule.alignBytes)*rule.alignBytes));
}
/** 🪪️ The capacity of an elastic image: the one its receipt pins when an image exists (never clamped: a published image keeps its exact envelope, also when it exceeds the image cap, until a governed recreation births its successor), else the size a new one is born with (`elasticBornCapacityV1`); an unreadable receipt counts as no image. */
export function effectiveCapacityV1(directory:string,rule:ElasticRuleV1):number{
 const receipt=readImageReceiptBytesV1(directory);
 return typeof receipt==="number"?receipt:elasticBornCapacityV1(directory,rule);
}
/** 🌱️ The capacity a new image of a partition without an elastic rule is born with (no receipt is read): what the host cache budget gives a new image of its purpose (`hostBudgetBirthBytesV1`: the planned share, never below `needBytes`), within the platform's image cap and aligned down to whole MiB. */
export function pinnedBornCapacityV1(directory:string,needBytes:number=0):number{
 return Math.floor(Math.min(hostBudgetBirthBytesV1(dirname(directory),basename(directory),needBytes),imageCapBytesV1())/1048576)*1048576;
}
/** 📌️ The capacity of a partition without an elastic rule: the one its receipt pins when an image exists (an image keeps the size it was born with and a changed plan takes effect only through the explicit reset that births a new image), else the size a new one is born with (`pinnedBornCapacityV1`); an unreadable receipt counts as no image. */
export function pinnedCapacityV1(directory:string,needBytes:number=0):number{
 const receipt=readImageReceiptBytesV1(directory);
 return typeof receipt==="number"?receipt:pinnedBornCapacityV1(directory,needBytes);
}

/** 🧲️ Whether an image holds host blocks it no longer uses: the host allocation is compared with the bytes used inside (at least the ratio and at least the floor, an eighth of the floor while the host volume is nearly full). The decision is the framework's `nativeImageReclaimDueV1`; the rule only carries the three numbers. */
export function elasticBloatedV1(rule:Pick<ElasticRuleV1,"reclaimFloorBytes"|"reclaimRatioPercent"|"reclaimTightHostFreeBytes">,allocatedBytes:number,usedBytes:number,hostFreeBytes:number):boolean{
 return nativeImageReclaimDueV1(rule,allocatedBytes,usedBytes,hostFreeBytes);
}
