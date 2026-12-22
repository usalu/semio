import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {isAbsolute,join,resolve} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {NATIVE_STORAGE_SIBLING_V1,nativeStorageSiblingDirectoryV1,nativeStorageSiblingMountOfV1,nativeStorageSiblingParentDirectoryV1,requireNativeStorageSiblingV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🟦️.ts";
import {nativeImageUsableBytesV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📏️capacity/🟦️.ts";
import schema from "./🧬️schema.json" with {type:"json"};
import substrate from "../🧬️schema/🔣️.json" with {type:"json"};

type LayoutV1=Readonly<{version:1;parentRoot:string;childDirectory:string;compilerDirectory:string}>;
/** 📍️ Requires the compiler partition beneath the exact funded sibling mount the Native creator owns. */
export function requireDarwinFundedCompilerLayoutV1(value:unknown):void{
 if(validateJsonSchemaSubset(schema,value,schema).length)throw Error("Closed funded compiler layout required");
 const {parentRoot,childDirectory,compilerDirectory}=value as LayoutV1;
 if([parentRoot,childDirectory,compilerDirectory].some(path=>!isAbsolute(path)||resolve(path)!==path||path.includes("\0")))throw Error("Canonical funded compiler layout required");
 requireNativeStorageSiblingV1(nativeStorageSiblingParentDirectoryV1(parentRoot),childDirectory);
 const mount=join(childDirectory,NATIVE_STORAGE_SIBLING_V1.mountDirectory);
 if(!nativeStorageSiblingMountOfV1(parentRoot,mount)||compilerDirectory!==join(mount,"r"))throw Error("Compiler directory must belong to its funded Native mount");
}

/** 📏️ Bounds a funded compiler image by the declared (host-independent) capacity of the original partition: the pinned capacity of a host-fitted or older receipt never decides a lane that its own parent funds. */
export function requireFundedDarwinCompilerGeometryV1(
 child:Readonly<{filesystemBytes:number;maximumPhysicalBytes:number}>,
 budget:Readonly<{declaredCapacityBytes:number;maximumWorkspaceBytes:number;maximumArtifactBytes:number}>,
 unit:number,
):void{
 const {filesystemBytes,maximumPhysicalBytes}=child;
 const payloadBytes=budget.maximumWorkspaceBytes+budget.maximumArtifactBytes;
 if(!Number.isSafeInteger(filesystemBytes)||filesystemBytes<=0||filesystemBytes%unit!==0
  ||maximumPhysicalBytes-filesystemBytes!==unit||maximumPhysicalBytes>budget.declaredCapacityBytes
  ||filesystemBytes<payloadBytes||nativeImageUsableBytesV1(filesystemBytes)<payloadBytes)
  throw Error("Exact dedicated funded compiler geometry required");
}

/** 🧮️ Quotes the compiler lane: the workspace plus the birth floor and the container overhead, whole allocation units, and one unit of physical headroom; `undefined` when no valid lane fits the declared envelope. With `componentBuildBytes` the lane also keeps the room of the largest component build (what it still writes plus the storage reserve the gate keeps), so a funded child is born sized for it instead of refusing the first component build that meets a warm unit cache; `funds` bounds that room by what the parent can fund, down to the base lane that is always quoted, so a smaller parent yields the smaller lane and never a refusal the base lane would not have had.
 * @see ./🧪️tests/lane.json */
export function darwinCompilerLaneGeometryV1(
 budget:Readonly<{declaredCapacityBytes:number;maximumWorkspaceBytes:number;maximumArtifactBytes:number}>,
 policy:Readonly<{minimumBirthBytes:number;containerOverheadBytes:number;componentBuildBytes?:number}>,
 unit:number,
 funds:(child:Readonly<{filesystemBytes:number;maximumPhysicalBytes:number}>)=>boolean=()=>true,
):Readonly<{filesystemBytes:number;maximumPhysicalBytes:number}>|undefined{
 const units=(bytes:number)=>Math.ceil(bytes/unit),quote=(count:number)=>({filesystemBytes:count*unit,maximumPhysicalBytes:(count+1)*unit});
 const base=units(budget.maximumWorkspaceBytes+policy.minimumBirthBytes+policy.containerOverheadBytes),want=Math.max(base,units(budget.maximumWorkspaceBytes+policy.minimumBirthBytes+policy.containerOverheadBytes+(policy.componentBuildBytes??0)));
 try{requireFundedDarwinCompilerGeometryV1(quote(base),budget,unit);}catch{return undefined;}
 let low=base,high=want;
 while(low<high){const middle=Math.ceil((low+high)/2),child=quote(middle);let valid=funds(child);if(valid)try{requireFundedDarwinCompilerGeometryV1(child,budget,unit);}catch{valid=false;}if(valid)low=middle;else high=middle-1;}
 return Object.freeze(quote(low));
}

/** 📌️ The geometry a committed funded child was born with (its own `image.json` beside its receipt), `undefined` for a child that is not committed or whose record is no valid geometry: a child keeps the size it was funded with, whatever the policy quotes later, because its commitments, its mount and its parent charge are pinned to exactly that size.
 * @see ./🧪️tests/pinned.json */
export function pinnedDarwinCompilerChildGeometryV1(
 directory:string,
 receiptName:string,
 budget:Readonly<{declaredCapacityBytes:number;maximumWorkspaceBytes:number;maximumArtifactBytes:number}>,
 unit:number,
 read:(path:string)=>string|undefined=path=>{try{return readFileSync(path,"utf8");}catch{return undefined;}},
):Readonly<{filesystemBytes:number;maximumPhysicalBytes:number}>|undefined{
 if(read(join(directory,receiptName))===undefined)return undefined;
 try{
  const {filesystemBytes,maximumPhysicalBytes}=JSON.parse(read(join(directory,"image.json"))??"") as Record<string,unknown>,child={filesystemBytes:filesystemBytes as number,maximumPhysicalBytes:maximumPhysicalBytes as number};
  requireFundedDarwinCompilerGeometryV1(child,budget,unit);
  return Object.freeze(child);
 }catch{return undefined;}
}

/** 📉️ Whether a funded child is smaller than the lane the policy quotes now: its size has to be funded anew while it is idle, because an image cannot be stretched in place (APFS resizes only detached images and every commitment of the child is pinned to its size). Pure and language-agnostic.
 * @see ./🧪️tests/pinned.json */
export function darwinCompilerChildUndersizedV1(pinnedFilesystemBytes:number,quotedFilesystemBytes:number):boolean{return pinnedFilesystemBytes<quotedFilesystemBytes;}

/** 🏪️ Whether the usable bytes of the original compiler parent fund the charge of the quoted lane and the parent's own artifacts; the parent keeps the size its receipt pinned, which may be smaller than its declaration.
 * @see ./🧪️tests/parent.json */
export function darwinCompilerParentFundsLaneV1(parentFilesystemBytes:number,chargeBytes:number,parentArtifactBytes:number):boolean{
 return nativeImageUsableBytesV1(parentFilesystemBytes)>=chargeBytes+parentArtifactBytes;
}

/** 🔑️ The key of the funded compiler child of one parent image directory: the first `childKeyCharacters` hex characters of the SHA-256 of the substrate domain, a NUL and the parent directory. Pure and language-agnostic; the Rust twin of the cache status derives the same key.
 * @see ../🧬️schema/🔣️.json
 * @see ../../../../../../🧾️ledger/🧪️tests/🧫️fixtures/funded-lane.json */
export function darwinFundedCompilerChildKeyV1(parentDirectory:string):string{
 const {childKeyDomain,childKeyCharacters}=substrate.definitions.Protocol.const;
 return createHash("sha256").update(childKeyDomain+"\0").update(parentDirectory).digest("hex").slice(0,childKeyCharacters);
}

/** 🏠️ The host-level sibling directory `<parent>-<key>` of the funded compiler child of one parent image directory (its mounted root is `<directory>/m`, the compiler store of the lane).
 * @see ./⚓️active.ts */
export function darwinFundedCompilerChildDirectoryV1(parentDirectory:string):string{return nativeStorageSiblingDirectoryV1(parentDirectory,darwinFundedCompilerChildKeyV1(parentDirectory));}
