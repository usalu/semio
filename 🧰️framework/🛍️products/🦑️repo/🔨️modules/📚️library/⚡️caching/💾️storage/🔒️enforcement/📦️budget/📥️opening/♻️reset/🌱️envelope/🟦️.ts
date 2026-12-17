import {join} from "node:path";
import {randomBytes} from "node:crypto";
import {nativeFreeSpaceSyncV1,nativePartitionOfV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {growNativeDirectoryV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/📈️grow/🟦️.ts";
import {readNativeDirectoryAnchorFileV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {NATIVE_IMAGE_RELIEF_V1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪫️relief/🟦️.ts";
import {acquireQueuedResourceLease,checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../../../../../🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
import {envelopeCapBytesV1,envelopeDemandBytesV1,planEnvelopeEvictionV1,planEnvelopeGrowthV1} from "../../../../../../🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/🟦️.ts";
import {reclaimUnitStorageV1} from "../../../../../../🦀️cargo/🗃️unit-cache/🧹️gc/🟦️.ts";
import {laneMessageV1,unitCacheRootV1} from "../../../../../../🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../🟦️.ts";
import {repositoryEnvelopeAcceptedV1,type RepositoryCachePartitionIdV1} from "../../../🟦️.ts";

/** 🌱️ What holding a declared envelope answered: `grown` (the capacity was raised while no command held the image), `evicted` (the fill was brought down, nothing needed raising), `held` (commands still held the image for the whole bounded wait, nothing was raised), `skipped` (not a directory partition, no evidence or no growth the host and its share allow). */
export type DirectoryEnvelopeOutcomeV1="grown"|"evicted"|"held"|"skipped";
/** 🔌️ What the envelope touches, replaceable by a test: the exclusive lease of the image (`undefined` when it stayed held), the free and total bytes of the host volume, the eviction of at least `needBytes` of the least recently used units (answers the bytes freed), whether the budget still reads a closed declaration at a target capacity, and the report line. */
export type DirectoryEnvelopePortsV1=Readonly<{lease():Promise<Readonly<{release():void}>|undefined>;hostFreeBytes():number|undefined;hostTotalBytes():number|undefined;evict(needBytes:number):Promise<number>;accepts(targetBytes:number):boolean;report(line:string):void}>;

/** 🌱️ Holds a directory partition to its declared envelope at a moment no command writes into it (the start of a run): a fill that reached the high mark of the envelope is first brought down to the low mark by the least recently used crate units and incremental sessions (`planEnvelopeEvictionV1`: the envelope is what the image may hold, so it is enforced and not followed; an image declared above its host share is held to the share, because a declared capacity cannot shrink), then, only for what the largest crate set seen still lacks (`envelopeDemandBytesV1`), the envelope is raised (`planEnvelopeGrowthV1`: never beyond its share of the host volume, never below the host floor, and only to a capacity the budget still reads). The anchor and the receipt the commands that hold the image pinned change here, so the exclusive lease is the only safe moment: a command that still holds the image would end with "receipt changed", which is why the compile admission itself never grows it. A repeat adds nothing.
 * @see ../../../../../🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/🟦️.ts
 * @see ../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/📈️grow/🟦️.ts */
export async function growDirectoryEnvelopeV1(input:Readonly<{directory:string;language:"en"|"de";ports:DirectoryEnvelopePortsV1;signal?:AbortSignal}>):Promise<DirectoryEnvelopeOutcomeV1>{
 const mount=join(input.directory,"m");if(nativePartitionOfV1(mount)===undefined)return "skipped";
 const GIB=1024**3,gib=(bytes:number)=>(bytes/GIB).toFixed(1),rules=UNIT_CACHE_POLICY_V1.growth,cacheRoot=unitCacheRootV1(mount),anchor=readNativeDirectoryAnchorFileV1(input.directory),envelopeBytes=anchor.maximumPhysicalBytes,image=input.directory;
 const used=()=>{const free=nativeFreeSpaceSyncV1(mount);return free===undefined?undefined:Math.max(0,envelopeBytes-free.availableBytes);};
 const hostTotalBytes=input.ports.hostTotalBytes(),capBytes=hostTotalBytes===undefined?envelopeBytes:envelopeCapBytesV1(hostTotalBytes,rules.envelopeHostShareBasisPoints,rules.envelopeAlignBytes);
 let evicted=0;const usedBefore=used();
 if(usedBefore!==undefined){
  const eviction=planEnvelopeEvictionV1({envelopeBytes,capBytes,usedBytes:usedBefore,aboveBasisPoints:rules.envelopeEvictAboveBasisPoints,toBasisPoints:rules.envelopeEvictToBasisPoints});
  if(eviction.verdict==="evict"){
   try{evicted=await input.ports.evict(eviction.needBytes);}catch{input.signal?.throwIfAborted();}
   input.ports.report(laneMessageV1("envelopeEvicted",{image,usedGib:gib(usedBefore),volumeGib:gib(Math.min(envelopeBytes,capBytes)),abovePercent:rules.envelopeEvictAboveBasisPoints/100,toPercent:rules.envelopeEvictToBasisPoints/100,freedGib:gib(evicted)},input.language));
  }
 }
 const free=nativeFreeSpaceSyncV1(mount),usedBytes=used(),hostFreeBytes=input.ports.hostFreeBytes(),demandBytes=envelopeDemandBytesV1(cacheRoot,envelopeBytes),rest=evicted>0?"evicted" as const:"skipped" as const;
 if(demandBytes===0||free===undefined||usedBytes===undefined||hostFreeBytes===undefined||hostTotalBytes===undefined)return rest;
 const step=planEnvelopeGrowthV1({envelopeBytes,usedBytes,shortfallBytes:demandBytes,hostFreeBytes,hostTotalBytes,hostKeepBytes:NATIVE_IMAGE_RELIEF_V1.hardHostFreeBytes,hostShareBasisPoints:rules.envelopeHostShareBasisPoints,alignBytes:rules.envelopeAlignBytes});
 if(step.verdict!=="grow"||!input.ports.accepts(step.targetBytes)){
  if(step.verdict==="refuse"&&capBytes<=envelopeBytes+rules.envelopeAlignBytes)input.ports.report(laneMessageV1("envelopeCapped",{image,volumeGib:gib(envelopeBytes),capGib:gib(capBytes),sharePercent:rules.envelopeHostShareBasisPoints/100,hostTotalGib:gib(hostTotalBytes)},input.language));
  return rest;
 }
 const held=await input.ports.lease();if(held===undefined)return rest==="evicted"?"evicted":"held";
 try{
  input.signal?.throwIfAborted();
  growNativeDirectoryV1(input.directory,step.targetBytes,{...input.signal===undefined?{}:{signal:input.signal}});
  input.ports.report(laneMessageV1("envelopeGrown",{image,volumeGib:gib(envelopeBytes),freeGib:gib(free.availableBytes),demandGib:gib(demandBytes),addedGib:gib(step.addedBytes),targetGib:gib(step.targetBytes),hostGib:gib(hostFreeBytes),keepGib:gib(NATIVE_IMAGE_RELIEF_V1.hardHostFreeBytes)},input.language));
  return "grown";
 }finally{held.release();}
}

/** 🪂️ The real ports of {@link growDirectoryEnvelopeV1} for the image of a partition of a workspace: a queued exclusive lease of `native-fixed-image:<directory>` that waits (bounded, cancellable) for the commands that hold it and lets later ones queue behind it, the free and total bytes of the host volume beside the image, the eviction through the unit collector (`reclaimUnitStorageV1`, lock-aware, so it only takes what no running compiler holds), the budget's own judgement of a target capacity and stderr for the report. */
export function directoryEnvelopePortsV1(workspace:string,partition:RepositoryCachePartitionIdV1,directory:string,control:ResourceLeaseControl,waitMilliseconds:number):DirectoryEnvelopePortsV1{
 return Object.freeze({
  lease:async()=>{try{return await acquireQueuedResourceLease({directory:repositoryLeaseDirectoryV1(workspace),resource:"native-fixed-image:"+directory,mode:"exclusive",owner:randomBytes(12).toString("hex"),signal:control.signal,control,timeoutMs:waitMilliseconds,yielding:false});}catch{checkResourceLeaseControl(control);return undefined;}},
  hostFreeBytes:()=>nativeFreeSpaceSyncV1(join(directory,".."))?.availableBytes,
  hostTotalBytes:()=>nativeFreeSpaceSyncV1(join(directory,".."))?.totalBytes,
  evict:needBytes=>reclaimUnitStorageV1(join(directory,"m"),needBytes,{signal:control.signal}),
  accepts:targetBytes=>repositoryEnvelopeAcceptedV1(workspace,partition,targetBytes),
  report:line=>{process.stderr.write(line+"\n");}
 });
}
