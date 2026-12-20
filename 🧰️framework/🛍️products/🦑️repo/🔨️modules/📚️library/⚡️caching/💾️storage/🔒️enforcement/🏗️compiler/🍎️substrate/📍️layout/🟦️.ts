import {createHash} from "node:crypto";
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

/** 🧮️ Quotes the compiler lane: the workspace plus the birth floor and the container overhead, whole allocation units, and one unit of physical headroom; `undefined` when no valid lane fits the declared envelope.
 * @see ./🧪️tests/lane.json */
export function darwinCompilerLaneGeometryV1(
 budget:Readonly<{declaredCapacityBytes:number;maximumWorkspaceBytes:number;maximumArtifactBytes:number}>,
 policy:Readonly<{minimumBirthBytes:number;containerOverheadBytes:number}>,
 unit:number,
):Readonly<{filesystemBytes:number;maximumPhysicalBytes:number}>|undefined{
 const filesystemBytes=Math.ceil((budget.maximumWorkspaceBytes+policy.minimumBirthBytes+policy.containerOverheadBytes)/unit)*unit,child={filesystemBytes,maximumPhysicalBytes:filesystemBytes+unit};
 try{requireFundedDarwinCompilerGeometryV1(child,budget,unit);}catch{return undefined;}
 return Object.freeze(child);
}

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
