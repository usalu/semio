import {isAbsolute,join,resolve} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {NATIVE_STORAGE_SIBLING_V1,nativeStorageSiblingMountOfV1,nativeStorageSiblingParentDirectoryV1,requireNativeStorageSiblingV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🟦️.ts";
import {nativeImageUsableBytesV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📏️capacity/🟦️.ts";
import schema from "./🧬️schema.json" with {type:"json"};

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

/** 📏️ Bounds a funded compiler image by the original partition allocation policy. */
export function requireFundedDarwinCompilerGeometryV1(
 child:Readonly<{filesystemBytes:number;maximumPhysicalBytes:number}>,
 budget:Readonly<{capacityBytes:number;maximumWorkspaceBytes:number;maximumArtifactBytes:number}>,
 unit:number,
):void{
 const {filesystemBytes,maximumPhysicalBytes}=child;
 const payloadBytes=budget.maximumWorkspaceBytes+budget.maximumArtifactBytes;
 if(!Number.isSafeInteger(filesystemBytes)||filesystemBytes<=0||filesystemBytes%unit!==0
  ||maximumPhysicalBytes-filesystemBytes!==unit||maximumPhysicalBytes>budget.capacityBytes
  ||filesystemBytes<payloadBytes||nativeImageUsableBytesV1(filesystemBytes)<payloadBytes)
  throw Error("Exact dedicated funded compiler geometry required");
}
