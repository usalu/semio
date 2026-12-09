import {existsSync,statSync} from "node:fs";
import {dirname,join} from "node:path";
import {measureVolumeV1} from "../🟦️.ts";
import {nativeImageAvailabilityCorrectionMillisecondsV1,nativeImageContainerFreeBytesSyncV1,nativeImageEffectiveAvailableBytesV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/⚖️availability/🟦️.ts";
import {nativeFreeSpaceSyncV1,nativeImageBackingFilenameV1,nativeImageRootV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const;
/** 📐️ The authored policy of the image headroom (the floor, the estimate and the writable rules); the ledger, the lease and the admission are native.
 * @see ./🧬️schema/🔣️.json
 * @see ../../../../../../🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🏦️headroom/🦀️.rs */
export const HEADROOM_POLICY_V1=policy;

/** 🛟️ The free bytes that are never promised away: the floor share of the image, at least the minimum. */
export function headroomFloorBytesV1(volumeBytes:number,rules:Pick<typeof policy,"floorBasisPoints"|"floorMinimumBytes">=policy):number{return Math.max(rules.floorMinimumBytes,Math.floor(volumeBytes*rules.floorBasisPoints/10000));}

/** 🏗️ The room an image must keep for admission to ever succeed: the floor that is never promised away plus the largest reservation one command may ask for (the maximum share of the image), so a command always fits once the content stays below the image minus this. */
export function headroomReserveBytesV1(volumeBytes:number,rules:Pick<typeof policy,"floorBasisPoints"|"floorMinimumBytes"|"maximumShareBasisPoints">=policy):number{return headroomFloorBytesV1(volumeBytes,rules)+Math.floor(volumeBytes*rules.maximumShareBasisPoints/10000);}


/** 🧮️ What one finished command is recorded as having written: the growth of its own lane, or the growth of the image's used bytes when that is larger, no other measured writer was admitted meanwhile and the command was short enough (`trustedImageDeltaMilliseconds`) that writers outside the ledger (cache restores, collectors, other tools) cannot have filled the image in its window; a longer command is learned by its lane alone. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️.py */
export function headroomSampleBytesV1(facts:Readonly<{laneGrownBytes:number;usedBeforeBytes:number|null;usedAfterBytes:number|null;exclusive:boolean;wallMs:number}>,rules:Pick<typeof policy,"estimate">=policy):number{
 const trusted=facts.exclusive&&facts.wallMs<=rules.estimate.trustedImageDeltaMilliseconds&&facts.usedBeforeBytes!==null&&facts.usedAfterBytes!==null;
 return Math.max(0,facts.laneGrownBytes,trusted?facts.usedAfterBytes!-facts.usedBeforeBytes!:0);
}


/** 🩺️ How the stale free space of a mounted image is corrected: the free bytes of the APFS container behind the mount and of the host volume that holds the image file, both `undefined` when unknown (not an image, not macOS). */
export type HeadroomAvailabilityPortsV1=Readonly<{container?:(mount:string)=>number|undefined;host?:(directory:string)=>number|undefined;now?:()=>number}>;

/** 🧲️ The mount point of the image a cache root lives in and the directory that holds its backing file, `undefined` when the root is not inside a mounted image. */
export function headroomImageMountV1(root:string):Readonly<{mount:string;directory:string}>|undefined{
 for(let at=root,parent=dirname(at);parent!==at;at=parent,parent=dirname(at))try{if(existsSync(join(parent,nativeImageBackingFilenameV1()))&&nativeImageRootV1(parent)===at)return Object.freeze({mount:at,directory:parent});}catch{}
 return undefined;
}

/** 🪞️ Wraps a volume measurement so that it sees the space a mounted image can really take: an APFS volume samples the available space of the host when it mounts and never refreshes it, so the free bytes it reports can lag far behind. The correction of `nativeImageEffectiveAvailableBytesV1` (container free capped by host free) is probed at most once per correction window and root and added to every measurement inside the window; the free bytes never exceed the volume. @see https://ss64.com/mac/diskutil.html */
export function createEffectiveMeasureV1(base:typeof measureVolumeV1=measureVolumeV1,ports:HeadroomAvailabilityPortsV1={}):typeof measureVolumeV1{
 const now=ports.now??Date.now,container=ports.container??nativeImageContainerFreeBytesSyncV1,host=ports.host??((directory:string)=>nativeFreeSpaceSyncV1(directory)?.availableBytes),corrections=new Map<string,{bytes:number;until:number}>();
 return(root,capacityBytes)=>{
  const facts=base(root,capacityBytes);if(facts.unmeasured)return facts;
  const at=now();let row=corrections.get(root);
  if(row===undefined||at>=row.until){
   const image=headroomImageMountV1(root),containerFree=image===undefined?undefined:container(image.mount),effective=nativeImageEffectiveAvailableBytesV1(facts.freeBytes,containerFree,containerFree===undefined||image===undefined?undefined:host(image.directory));
   row={bytes:Math.max(0,effective-facts.freeBytes),until:at+nativeImageAvailabilityCorrectionMillisecondsV1};corrections.set(root,row);
  }
  return row.bytes===0?facts:Object.freeze({volumeBytes:facts.volumeBytes,freeBytes:Math.min(facts.volumeBytes,facts.freeBytes+row.bytes)});
 };
}

/** 💾️ The bytes a command can write into a mounted image: the image's own free bytes, capped by the host only where the backing file must still grow. The file already holds `hostAllocatedBytes`, of which the image uses `imageUsedBytes`; the remainder is written without taking a host byte, so only the rest draws on the host's free bytes. A fixed, preallocated image holds every block it will ever need (its remainder is its whole free space) and is never capped by the host; an unknown allocation is judged as a sparse file that holds nothing spare. Pure and language-agnostic.
 * @see ./🧪️tests/🐍️.py */
export function headroomWritableBytesV1(facts:Readonly<{imageFreeBytes:number;imageUsedBytes:number;hostFreeBytes:number;hostAllocatedBytes?:number}>):number{
 const spare=facts.hostAllocatedBytes===undefined?0:Math.max(0,facts.hostAllocatedBytes-facts.imageUsedBytes);
 return Math.min(facts.imageFreeBytes,facts.hostFreeBytes+spare);
}

/** 🧭️ Wraps a volume measurement so that it never promises more than the image can take: the writable bytes of {@link headroomWritableBytesV1} of the image that holds the cache root (its free bytes, capped by the host only for the growth of its sparse backing file). A fixed image keeps its whole free space whatever the host has left; an image that is not mounted is measured as it is. */
export function createHonestMeasureV1(base:typeof measureVolumeV1=createEffectiveMeasureV1(),ports:Readonly<{host?:(directory:string)=>number|undefined;allocated?:(file:string)=>number|undefined}>={}):typeof measureVolumeV1{
 const host=ports.host??((directory:string)=>nativeFreeSpaceSyncV1(directory)?.availableBytes),allocated=ports.allocated??((file:string)=>{try{return statSync(file).blocks*512;}catch{return undefined;}});
 return(root,capacityBytes)=>{
  const facts=base(root,capacityBytes);if(facts.unmeasured)return facts;
  const image=headroomImageMountV1(root),hostFree=image===undefined?undefined:host(image.directory);
  if(image===undefined||hostFree===undefined)return facts;
  const writable=headroomWritableBytesV1({imageFreeBytes:facts.freeBytes,imageUsedBytes:Math.max(0,facts.volumeBytes-facts.freeBytes),hostFreeBytes:hostFree,hostAllocatedBytes:allocated(join(image.directory,nativeImageBackingFilenameV1()))});
  return writable>=facts.freeBytes?facts:Object.freeze({volumeBytes:facts.volumeBytes,freeBytes:writable});
 };
}


