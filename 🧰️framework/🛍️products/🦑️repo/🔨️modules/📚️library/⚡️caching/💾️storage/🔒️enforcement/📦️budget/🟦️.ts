import {nativeImageVolumeUsedBytesSyncV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/⚖️availability/🟦️.ts";
import {nativeImageRotationDrainMillisecondsV1,nativeImageRotationV1,type NativeImageRotationV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔄️rotation/🟦️.ts";
import {nativeImageBudgetBytesV1,nativeImageBudgetNowBytesV1,nativeImageShardCapBytesV1,nativeImageShardFoldV1,nativeImageShardLayoutsV1,readNativeImageShardLedgerV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import{machinePathV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {readdirSync,statSync,statfsSync} from "node:fs";
import {totalmem} from "node:os";
import {dirname,join,resolve} from "node:path";
import {volumeForSizingV1,pinVolumeBytesForSizingV1,effectiveCapacityV1,imageCapBytesV1,imageGrowCapBytesV1,imageOversizeV1,elasticBelowFloorDueV1,elasticBloatedV1,elasticCapacityV1,elasticGrowthV1,elasticMinimumV1,hostFreeForSizingV1,hostShareCapacityV1,hostSharePercentV1,partitionNeedBytesV1,pinnedCapacityV1,readImageReceiptBytesV1,requireImageFitsHostV1,writeElasticGrowthV1,type ElasticPartitionIdV1,type ElasticRuleV1} from "./📐️elastic/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {requireMaterializedPathV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {nativeImageUsableBytesV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📏️capacity/🟦️.ts";
import {elasticHeadroomPlanV1,type ElasticHeadroomPlanV1} from "./📐️elastic/🚦️headroom/🟦️.ts";
import {repositoryStrictStorageV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import policy from "./🔣️policy.json" with {type:"json"};

/** 📦️ Identifies the complete closed set of managed generated-storage owners. */
export type RepositoryCachePartitionIdV1="rust"|"tools"|"graph"|"dependencies"|"products"|"state"|"diagnostics"|"nx"|"leases";
/** 🗜️ Declares physical funding, the payload bytes left after filesystem overhead, and independent logical publication observation limits. */
export interface RepositoryCachePartitionV1 {readonly directory:string;readonly capacityBytes:number;readonly filesystemBytes:number;readonly maximumArtifactBytes:number;readonly maximumArtifactBytesAuthored:boolean;readonly maximumLogicalBytes:number;readonly usableBytes:number;readonly hostSharePercent?:number;readonly needBytes?:Readonly<Record<string,number>>;readonly imageShards?:Readonly<{enabled:boolean;maximumImageBytes?:number;headroomPercent:number;hostFreeReservePercent?:number;volumeBytes?:number;roots:readonly Readonly<{prefix:string;pattern:string;needBytes:number}>[]}>}
/** 📏️ Accounts all fixed backing envelopes plus their finite bootstrap-control allowance. */
export interface RepositoryCacheBudgetV1 {readonly version:1;readonly maximumBytes:number;readonly maximumControlBytes:number;readonly partitionBytes:number;readonly headroomBytes:number;readonly partitions:Readonly<Record<RepositoryCachePartitionIdV1,RepositoryCachePartitionV1>>}
/** 🧱️ The declaration as its schema judges an existing image: a partition of one image whose published receipt exceeds the image cap is judged at the cap, because the cap bounds the images the policy births, never the published envelope of an image already born (it keeps working until its governed recreation). */
function withoutExistingImageOversizeV1(value:unknown):unknown{
 const declaration=value as {partitions?:Record<string,{capacityBytes?:number;imageShards?:{enabled?:boolean}}>},cap=schema.$defs.imageCap.const.maximumImageBytes;
 if(!declaration||typeof declaration!=="object"||!declaration.partitions||typeof declaration.partitions!=="object")return value;
 return {...declaration,partitions:Object.fromEntries(Object.entries(declaration.partitions).map(([id,row])=>[id,row&&typeof row==="object"&&typeof row.capacityBytes==="number"&&!row.imageShards?.enabled?{...row,capacityBytes:Math.min(row.capacityBytes,cap)}:row]))};
}
/** 🧱️ The partitions whose declared capacity exceeds the most one image may have on the platform and the volume (the platform maximum lowered by the volume-scaled `imageMaximum`) and that declare no enabled image shards: such a partition would be one image above the limit its platform returns freed blocks from, so evicting inside it never gives host bytes back. Pure.
 * @see ./🧪️tests/🧩️shards/🟦️.ts */
export function repositoryPartitionsOverImageCapV1(platform:string,volumeBytes?:number):readonly RepositoryCachePartitionIdV1[]{
 const cap=nativeImageShardCapBytesV1(platform,volumeBytes===undefined?{}:{volumeBytes});
 return(Object.keys(policy.partitions) as RepositoryCachePartitionIdV1[]).filter(id=>{const row=policy.partitions[id] as {capacityBytes:number;imageShards?:{enabled?:boolean}};return cap>0&&row.capacityBytes>cap&&row.imageShards?.enabled!==true;});
}
/** 🔒️ The partitions the authored policy marks `essential`: every read needs their published image, and any other partition keeps its authored capacity when its image is missing. */
export function essentialRepositoryCachePartitionsV1(policy:{readonly partitions:Readonly<Record<string,{readonly essential?:boolean}>>}):readonly RepositoryCachePartitionIdV1[]{return Object.entries(policy.partitions).filter(([,row])=>row.essential===true).map(([id])=>id as RepositoryCachePartitionIdV1);}
/** 📋️ Validates the entire partition ledger before any physical provisioning or cache write. */
export function readRepositoryCacheBudgetV1(value:unknown,existing:boolean=false):RepositoryCacheBudgetV1{
 if(validateJsonSchemaSubset(schema,existing?withoutExistingImageOversizeV1(value):value).length)throw Error("Closed repository cache partition declaration required");
 const declaration=value as {version:1;maximumBytes:number;maximumControlBytes:number;partitions:Record<RepositoryCachePartitionIdV1,{directory:string;capacityBytes:number;maximumArtifactBytes?:number;maximumLogicalBytes:number;hostSharePercent?:number;needBytes?:Record<string,number>;imageShards?:RepositoryCachePartitionV1["imageShards"]}>},partitions={} as Record<RepositoryCachePartitionIdV1,RepositoryCachePartitionV1>,overhead=schema.$defs.filesystemOverhead.const,paths:string[]=[];let partitionBytes=0;
 for(const[id,partition]of Object.entries(declaration.partitions)){
  const directory=partition.directory,path=directory.toLowerCase();
  if(directory.startsWith("/")||/[\\:\u0000-\u001f]/u.test(directory)||directory.split("/").some(part=>!part||part==="."||part==="..")||partition.capacityBytes%1048576!==0)throw Error("Aligned physical cache partition and relative directory required");
  if(paths.some(previous=>previous===path||previous.startsWith(path+"/")||path.startsWith(previous+"/")))throw Error("Cache partition directories must be disjoint");
  if(path===".cache/b/c"||path.startsWith(".cache/b/c/")||".cache/b/c".startsWith(path+"/"))throw Error("Cache partition overlaps finite bootstrap control storage");
  paths.push(path);partitionBytes+=partition.capacityBytes;if(partition.maximumArtifactBytes!==undefined&&partition.maximumArtifactBytes>partition.capacityBytes-1048576)throw Error("Artifact charge must fit its partition filesystem");const usableBytes=nativeImageUsableBytesV1(partition.capacityBytes-1048576);if(partition.capacityBytes<=overhead.tinyCapacityBytes&&partition.maximumLogicalBytes>usableBytes)throw Error("Tiny cache partition logical limit must fit its filesystem after overhead");partitions[id as RepositoryCachePartitionIdV1]=Object.freeze({...partition,usableBytes,filesystemBytes:partition.capacityBytes-1048576,maximumArtifactBytes:partition.maximumArtifactBytes??partition.capacityBytes-1048576,maximumArtifactBytesAuthored:partition.maximumArtifactBytes!==undefined});
 }
 const headroomBytes=declaration.maximumBytes-partitionBytes-declaration.maximumControlBytes;if(headroomBytes<0)throw Error("Cache partition reservations exceed repository maximum");
 return Object.freeze({version:1,maximumBytes:declaration.maximumBytes,maximumControlBytes:declaration.maximumControlBytes,partitionBytes,headroomBytes,partitions:Object.freeze(partitions)});
}
/** 🚦️ Declares the one bounded queued whole-image maintenance wait that ordinary commands use instead of refusing concurrent invocations; callers start it before taking their own shared pin on that partition because later readers queue behind it. */
export function repositoryCacheOrdinaryMaintenanceV1():Readonly<{version:1;mode:"queued";maximumWaitMilliseconds:number}>{const row=schema.$defs.ordinaryMaintenance.const;return Object.freeze({version:1 as const,mode:"queued" as const,maximumWaitMilliseconds:row.maximumWaitMilliseconds});}
export {volumeForSizingV1,pinVolumeBytesForSizingV1,effectiveCapacityV1,imageCapBytesV1,imageGrowCapBytesV1,imageOversizeV1,elasticBelowFloorDueV1,elasticBloatedV1,elasticCapacityV1,elasticGrowthV1,elasticMinimumV1,hostShareCapacityV1,hostSharePercentV1,ImageBelowFloorErrorV1,ImageDoesNotFitHostErrorV1,partitionNeedBytesV1,pinHostFreeBytesForSizingV1,pinnedCapacityV1,requireImageAtFloorV1,requireImageFitsHostV1,writeElasticGrowthV1,type ElasticPartitionIdV1,type ElasticRuleV1} from "./📐️elastic/🟦️.ts";
/** 🧾️ The bytes the image of a partition must at least have to be of use on this host (see `partitionNeedBytesV1`). */
export function repositoryPartitionNeedBytesV1(partition:RepositoryCachePartitionIdV1):number{return partitionNeedBytesV1(policy as never,partition);}
/** 🛑️ Refuses, before anything is created, a partition whose image is not born yet when the honest free bytes of the host volume cannot hold its declared need (an elastic image its floor, a fixed one its need with the ledger share); a born image is never refused here, so the commands that free space still open it. */
export function requireRepositoryPartitionFitsHostV1(workspace:string,partition:RepositoryCachePartitionIdV1):void{
 const required=repositoryPartitionNeedBytesV1(partition);if(!required)return;
 const directory=machinePathV1(requireMaterializedPathV1(resolve(workspace)),policy.partitions[partition].directory);
 requireImageFitsHostV1(partition,readImageReceiptBytesV1(directory),required,hostFreeForSizingV1(directory)?.availableBytes);
}
/** 🧭️ How a caller opens the image of a partition: `create` births an image that is not there yet (builds), `existing` only opens a born one and refuses with `RepositoryCacheImageAbsentErrorV1` before anything is allocated (collection and status, which have nothing to collect in an image that does not exist). */
export type RepositoryCacheOpenModeV1="create"|"existing";
/** 🫥️ An `existing` open met a partition whose image is not born: there is nothing to read or collect, and nothing was created. */
export class RepositoryCacheImageAbsentErrorV1 extends Error{readonly partition:string;constructor(partition:string){super("Repository cache image "+partition+" is not born; an existing-only open creates nothing");this.partition=partition;this.name="RepositoryCacheImageAbsentErrorV1";}}
/** 🐣️ Whether the image of a partition is born (its receipt exists); the collectors ask this before they touch a partition, so a wiped state root is only read, never provisioned. */
export function repositoryPartitionBornV1(workspace:string,partition:RepositoryCachePartitionIdV1):boolean{
 return readImageReceiptBytesV1(machinePathV1(requireMaterializedPathV1(resolve(workspace)),policy.partitions[partition].directory))!=="missing";
}
/** 🧱️ The stable generation-0 base directory of a partition, the one authored paths name while a later generation is open.
 * @see ./📂️paths/🟦️.ts */
export function repositoryPartitionBaseDirectoryV1(workspace:string,partition:RepositoryCachePartitionIdV1):string{
 return machinePathV1(requireMaterializedPathV1(resolve(workspace)),policy.partitions[partition].directory);
}
/** 🏋️ Whether the image of a partition was born above the cap of its platform (macOS returns freed blocks of a mounted APFS image only up to 2^35 bytes), so it can never give back its slack and is to be retired whole at the first quiescent moment and born again within the cap; any partition, elastic or fixed, a missing or unreadable receipt is not oversize. */
export function repositoryPartitionOversizeV1(workspace:string,partition:RepositoryCachePartitionIdV1):boolean{
 try{const directory=machinePathV1(requireMaterializedPathV1(resolve(workspace)),policy.partitions[partition].directory);const receipt=readImageReceiptBytesV1(directory),volume=volumeForSizingV1(directory);return imageOversizeV1(receipt,process.platform,volume)&&typeof receipt==="number"&&receipt>imageGrowCapBytesV1(process.platform,volume);}catch{return false;}
}
/** 🧮️ The images to retire whole so the rest fits the budget: the largest candidate first (ties by name) until the allocated bytes of all images are at most the budget. Pure and language-agnostic. */
export function imageBudgetRetireV1<P extends string>(rows:readonly Readonly<{partition:P;bytes:number}>[],candidates:readonly P[],budgetBytes:number):readonly P[]{
 const retire:P[]=[];let left=rows.reduce((sum,row)=>sum+row.bytes,0);
 for(const row of rows.filter(row=>candidates.includes(row.partition)).sort((a,b)=>b.bytes-a.bytes||(a.partition<b.partition?-1:1))){if(left<=budgetBytes)break;retire.push(row.partition);left-=row.bytes;}
 return retire;
}
/** 🧮️ The host bytes the images of every partition hold together (the allocated blocks of each backing file, the shards included) against the budget the volume allows them right now (`nativeImageBudgetNowBytesV1`: the share of the volume less the swap reserve of the host's memory, lowered to what the volume still holds beside the images and its floor, so a volume below its soft watermark names the images to retire before it fills), and the partitions to retire whole, largest first, until the rest fits: a fixed or sharded image is retired whole by the idle collection, which is the only way its host blocks come back. Only the partitions of `candidates` are proposed; the others are counted. */
export function repositoryImageBudgetV1(workspace:string,candidates:readonly RepositoryCachePartitionIdV1[]):Readonly<{budgetBytes:number;allocatedBytes:number;retire:readonly RepositoryCachePartitionIdV1[]}>{
 const root=requireMaterializedPathV1(resolve(workspace)),held=(directory:string):number=>{let bytes=0;const add=(file:string):void=>{try{bytes+=statSync(file).blocks*512;}catch{}};add(join(directory,"fixed.dmg"));try{for(const id of readdirSync(join(directory,"s")))add(join(directory,"s",id,"fixed.dmg"));}catch{}return bytes;};
 const rows=(Object.keys(policy.partitions) as RepositoryCachePartitionIdV1[]).map(partition=>({partition,bytes:held(machinePathV1(root,policy.partitions[partition].directory))})),volume=volumeForSizingV1(machinePathV1(root,policy.partitions.rust.directory)),allocatedBytes=rows.reduce((sum,row)=>sum+row.bytes,0),free=hostFreeForSizingV1(machinePathV1(root,policy.partitions.rust.directory))?.availableBytes,budgetBytes=free===undefined?nativeImageBudgetBytesV1(volume,totalmem()):nativeImageBudgetNowBytesV1(volume,{ramBytes:totalmem(),allocatedBytes,hostFreeBytes:free}),retire:RepositoryCachePartitionIdV1[]=[];
 if(volume===undefined)return Object.freeze({budgetBytes,allocatedBytes,retire});
 return Object.freeze({budgetBytes,allocatedBytes,retire:imageBudgetRetireV1(rows,candidates,budgetBytes)});
}
/** 🔄️ How the host blocks of one image of a partition come back (`nativeImageRotationV1`): its declared capacity, the host allocation of its backing, the bytes used inside and the free bytes of the host volume against `hostReserveBytes`; an image that is not attached, has no readable receipt or cannot be measured is kept. A sharded partition is judged by its home image, because the shards are born within the cap. @see ../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔄️rotation/🟦️.ts */
export function repositoryPartitionRotationV1(workspace:string,partition:RepositoryCachePartitionIdV1,hostReserveBytes:number,platform:string=process.platform):NativeImageRotationV1{
 try{
  const directory=machinePathV1(requireMaterializedPathV1(resolve(workspace)),policy.partitions[partition].directory),mount=join(directory,"m"),capacityBytes=readImageReceiptBytesV1(directory);
  if(typeof capacityBytes!=="number"||statSync(mount).dev===statSync(directory).dev)return "keep";
  const host=statfsSync(dirname(directory)),usedBytes=nativeImageVolumeUsedBytesSyncV1(mount,statfsSync(mount));
  return nativeImageRotationV1(platform,{capacityBytes,allocatedBytes:statSync(join(directory,"fixed.dmg")).blocks*512,...usedBytes===undefined?{}:{usedBytes},hostFreeBytes:host.bavail*host.bsize,hostReserveBytes});
 }catch{return "keep";}
}
/** ⏳️ The bound in milliseconds of the queued exclusive turn that retires an oversize image of a partition now: the drain bound while the host is below its reserve and the retirement returns blocks, else 0 (one nonwaiting try that any holder ends). */
export function repositoryPartitionDrainMillisecondsV1(workspace:string,partition:RepositoryCachePartitionIdV1,hostReserveBytes:number):number{
 return nativeImageRotationDrainMillisecondsV1(repositoryPartitionRotationV1(workspace,partition,hostReserveBytes));
}
/** 🌱️ Whether an image should be recreated now: its image was born above the cap its platform can return blocks from (`repositoryPartitionOversizeV1`, any partition: the layout invariant is not negotiable and bloat is no condition), or its elastic rule is automatic and the mounted image is smaller than the rule's floor (a compile cannot work in it) and the host can give the floor, or the mounted image has less free space than the pressure floor and the elastic size the host allows exceeds its capacity. Bloat is never a reason: it is reclaimed in place. */
export function repositoryPartitionRegrowDueV1(workspace:string,partition:ElasticPartitionIdV1|"dependencies"):boolean{
 if(repositoryPartitionOversizeV1(workspace,partition))return true;
 const rule=policy.elastic?.[partition as ElasticPartitionIdV1];if(!rule?.automatic)return false;
 try{const declared=policy.partitions[partition],directory=machinePathV1(requireMaterializedPathV1(resolve(workspace)),declared.directory),mount=join(directory,"m"),image=statfsSync(mount);if(statSync(mount).dev===statSync(directory).dev)return false;const host=statfsSync(dirname(directory)),receipt=readImageReceiptBytesV1(directory);if(elasticBelowFloorDueV1(receipt,rule.floorBytes,host.bavail*host.bsize,statSync(join(directory,"fixed.dmg")).blocks*512))return true;if(image.bavail*image.bsize>=rule.pressureFreeBytes)return false;const capacity=effectiveCapacityV1(directory,rule.minimumBytes,rule);return elasticGrowthV1(rule,capacity,host.bavail*host.bsize,statSync(join(directory,"fixed.dmg")).blocks*512,volumeForSizingV1(directory))>capacity;}catch{return false;}
}
/** 🔁️ Whether a partition is elastic: it has a rule in `elastic` of the policy, so its image can regrow in place and its charge receipt must follow it when the image opens. The rule table owns this list; no caller keeps one of its own (the opening of `products` skipped the settle when it was an id list of graph and rust, and its receipt stayed 1 GiB behind the image for four weeks, so every collector admission of its areas was refused with `original-cache-charge-disagrees-with-global-policy`). */
/** 🔁️ The elastic partitions in the order of the rule table. */
export const repositoryElasticPartitionsV1=Object.freeze(Object.keys(policy.elastic) as ElasticPartitionIdV1[]);
export const repositoryPartitionElasticV1=(partition:string):partition is ElasticPartitionIdV1=>Object.hasOwn(policy.elastic,partition);
/** ♻️ The bloat rule of a partition: its elastic rule when it has one, else the policy's common `reclaim` rule. */
export function repositoryPartitionReclaimRuleV1(partition:RepositoryCachePartitionIdV1):Readonly<{reclaimFloorBytes:number;reclaimRatioPercent:number;reclaimTightHostFreeBytes:number}>{
 return (policy.elastic as Record<string,ElasticRuleV1>|undefined)?.[partition]??policy.reclaim;
}
/** 🧲️ Qualifies an operator Rust reclaim under host pressure or mounted write pressure with material backing slack. */
export function repositoryRustReclaimWaitDueV1({hostFreeBytes,hostTotalBytes,mountedFreeBytes,allocatedBytes,usedBytes}:Readonly<{hostFreeBytes:number;hostTotalBytes:number;mountedFreeBytes:number;allocatedBytes:number;usedBytes:number|undefined}>):boolean{
 if(usedBytes===undefined)return false;
 const rule=policy.elastic.rust;
 return (hostFreeBytes<Math.min(hostTotalBytes,rule.reclaimTightHostFreeBytes)&&elasticBloatedV1(rule,allocatedBytes,usedBytes,hostFreeBytes))
  ||(mountedFreeBytes<rule.pressureFreeBytes&&allocatedBytes-usedBytes>=rule.reclaimFloorBytes);
}
/** 🧲️ Whether a mounted image of a partition holds host blocks it no longer uses (host allocation of its file against the bytes used inside by the partition's bloat rule): the one image, or any image of a sharded partition; an image that is not mounted cannot say what it uses and is not due. */
export function repositoryPartitionReclaimDueV1(workspace:string,partition:RepositoryCachePartitionIdV1):boolean{
 try{
  const declared=policy.partitions[partition],directory=machinePathV1(requireMaterializedPathV1(resolve(workspace)),declared.directory),mount=join(directory,"m");
  if(statSync(mount).dev===statSync(directory).dev)return false;
  const rule=repositoryPartitionReclaimRuleV1(partition),host=statfsSync(dirname(directory)),shards=(declared as {imageShards?:RepositoryCachePartitionV1["imageShards"]}).imageShards;
  const bloated=(image:string,at:string)=>{try{if(statSync(at).dev===statSync(dirname(at)).dev)return false;const used=nativeImageVolumeUsedBytesSyncV1(at,statfsSync(at));return used!==undefined&&elasticBloatedV1(rule,statSync(image).blocks*512,used,host.bavail*host.bsize);}catch{return false;}};
  return shards?.enabled?nativeImageShardLayoutsV1(directory,nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory))).some(layout=>bloated(layout.image,layout.mountPoint)):bloated(join(directory,"fixed.dmg"),mount);
 }catch{return false;}
}
/** 📏️ The size a pressed elastic partition grows to (`elasticGrowthV1` from its capacity, the host free bytes and the host allocation of its image), or 0 when its image is not pressed, the rule is not automatic or it cannot grow. */
export function repositoryPartitionGrowthTargetV1(workspace:string,partition:ElasticPartitionIdV1):number{
 const rule=policy.elastic?.[partition];if(!rule?.automatic)return 0;
 try{const declared=policy.partitions[partition],directory=machinePathV1(requireMaterializedPathV1(resolve(workspace)),declared.directory),image=statfsSync(join(directory,"m"));if(image.bavail*image.bsize>=rule.pressureFreeBytes)return 0;const host=statfsSync(dirname(directory)),capacity=effectiveCapacityV1(directory,rule.minimumBytes,rule),grown=elasticGrowthV1(rule,capacity,host.bavail*host.bsize,statSync(join(directory,"fixed.dmg")).blocks*512,volumeForSizingV1(directory));return grown>capacity?grown:0;}catch{return 0;}
}
/** 🛗️ Plans the free bytes a gate requires of the mounted image of an elastic partition against the live host (its free bytes, the host allocation of the image and its receipt), so every gate asks the one question: admit, grow to a target, or refuse because the host cannot give the space or the image maximum is reached. @see ./📐️elastic/🚦️headroom/🟦️.ts */
export function repositoryPartitionHeadroomPlanV1(workspace:string,partition:ElasticPartitionIdV1,availableBytes:number,requiredBytes:number):ElasticHeadroomPlanV1{
 const rule=policy.elastic[partition] as ElasticRuleV1,directory=machinePathV1(requireMaterializedPathV1(resolve(workspace)),policy.partitions[partition].directory),receipt=readImageReceiptBytesV1(directory);
 let hostFreeBytes:number|undefined,allocatedBytes=0;
 try{const host=statfsSync(dirname(directory));hostFreeBytes=host.bavail*host.bsize;allocatedBytes=statSync(join(directory,"fixed.dmg")).blocks*512;}catch{}
 if(typeof receipt!=="number")return Object.freeze({kind:"refuse",reason:"image-unknown",needBytes:Math.max(0,requiredBytes-availableBytes),hostFreeBytes,imageMaximumBytes:rule.maximumBytes});
 return elasticHeadroomPlanV1(rule,{availableBytes,requiredBytes,imageBytes:receipt-1048576,hostFreeBytes,allocatedBytes,volumeBytes:volumeForSizingV1(directory)});
}
/** 📝️ Records the size the next image of a pressed elastic partition is born with (the image that is about to be recreated has less free space than the pressure floor), so the recreation grows instead of repeating the same size; answers the recorded bytes, or 0 when the image is not pressed or cannot grow. */
export function repositoryPartitionGrowthRecordV1(workspace:string,partition:ElasticPartitionIdV1):number{
 const grown=repositoryPartitionGrowthTargetV1(workspace,partition);if(grown===0)return 0;
 try{const directory=machinePathV1(requireMaterializedPathV1(resolve(workspace)),policy.partitions[partition].directory);writeElasticGrowthV1(directory,grown);return grown;}catch{return 0;}
}
/** 🧭️ Resolves one finite repository budget without substituting an ordinary filesystem for admission; every partition keeps the capacity its image was born with (a changed policy target applies only to the next image born by the explicit reset), and a new elastic one is sized from need and host; a receipt whose capacity the budget schema refuses on its own (too small, corrupt or foreign) is ignored for that partition instead of failing the budget of every command. */
export function repositoryCacheBudgetV1(workspace:string):RepositoryCacheBudgetV1&{readonly controlDirectory:string}{
 const root=requireMaterializedPathV1(resolve(workspace));let maximumBytes=policy.maximumBytes;const partitions:Record<string,unknown>={...policy.partitions};
 for(const[id,declared]of Object.entries(policy.partitions) as [keyof typeof policy.partitions,{directory:string;capacityBytes:number;maximumLogicalBytes:number}][]){
  const rule=(policy.elastic as Record<string,ElasticRuleV1>|undefined)?.[id],capacity=rule?effectiveCapacityV1(machinePathV1(root,declared.directory),rule.minimumBytes,rule):pinnedCapacityV1(machinePathV1(root,declared.directory),declared.capacityBytes,(declared as {hostSharePercent?:number}).hostSharePercent,partitionNeedBytesV1(policy as never,id));
  if(capacity!==declared.capacityBytes){
   const logical=Math.min(declared.maximumLogicalBytes+capacity-declared.capacityBytes,capacity-1048576),artifact=(declared as {maximumArtifactBytes?:number}).maximumArtifactBytes,candidate={...declared,capacityBytes:capacity,maximumLogicalBytes:logical,...artifact===undefined?{}:{maximumArtifactBytes:Math.min(artifact,capacity-1048576)}};
   try{readRepositoryCacheBudgetV1({...policy,maximumBytes:policy.maximumBytes+capacity-declared.capacityBytes,partitions:{...policy.partitions,[id]:candidate}},true);maximumBytes+=capacity-declared.capacityBytes;partitions[id]=candidate;}catch{}
  }
 }
 const imageShardsOf=(partition:{directory:string;imageShards?:RepositoryCachePartitionV1["imageShards"]}):{imageShards?:RepositoryCachePartitionV1["imageShards"]}=>{const volumeBytes=partition.imageShards===undefined?undefined:volumeForSizingV1(machinePathV1(root,partition.directory));return volumeBytes===undefined||partition.imageShards===undefined?{}:{imageShards:{...partition.imageShards,volumeBytes}};},budget=readRepositoryCacheBudgetV1(maximumBytes===policy.maximumBytes?policy:{...policy,maximumBytes,partitions},true),resolved=Object.fromEntries(Object.entries(budget.partitions).map(([id,partition])=>[id,Object.freeze({...partition,directory:requireMaterializedPathV1(machinePathV1(root,partition.directory)),...imageShardsOf(partition)})])) as Record<RepositoryCachePartitionIdV1,RepositoryCachePartitionV1>,rust=repositoryStrictStorageV1(root);
 if(resolved.rust.directory!==rust.directory||resolved.rust.capacityBytes!==rust.capacityBytes||resolved.rust.filesystemBytes!==rust.filesystemBytes)throw Error("Rust cache envelope disagrees with repository total budget");
 return Object.freeze({...budget,partitions:Object.freeze(resolved),controlDirectory:requireMaterializedPathV1(machinePathV1(root,".cache/b/c"))});
}
