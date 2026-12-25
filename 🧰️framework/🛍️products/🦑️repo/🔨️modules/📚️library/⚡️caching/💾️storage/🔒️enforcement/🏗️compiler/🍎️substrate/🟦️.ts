import {join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {nativeDirectoryProtocolV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {nativePlatformImageBackendV1,requireNativePlatformImageBindingV1,type NativeImageStorageV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {nativeImageRootV1,nativeImageBackingFilenameV1 as nativeStorageBackingFilenameV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type {RepositoryStrictStorageV1} from "../../🟦️.ts";
import {repositoryPartitionBaseDirectoryV1} from "../../📦️budget/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../📦️budget/📥️opening/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧱️ Refuses a declared partition that is not the Rust budget partition. */
function rustPartitionV1(value:string):"rust"{if(value!=="rust")throw Error("Darwin Rust compiler substrate partition required");return value;}

/** 🍎️ Names the canonical Darwin Rust compiler substrate and its directory reservation contract. */
export const DARWIN_RUST_COMPILER_SUBSTRATE_V1=Object.freeze({...schema.definitions.Protocol.const,partition:rustPartitionV1(schema.definitions.Protocol.const.partition)});
const protocol=DARWIN_RUST_COMPILER_SUBSTRATE_V1;

/** 🧭️ Names what to run when no funded compiler lane stands on a case-insensitive Darwin host, in both languages.
 * @see ./🧬️schema/🔣️.json */
export const DARWIN_COMPILER_LANE_HINT_V1=Object.freeze(schema.definitions.LaneHint.const);

/** 📦️ Narrows the substrate's declared partition to its budget partition id. */
export const DARWIN_RUST_COMPILER_PARTITION_V1=protocol.partition;

type RustReservationV1=Pick<RepositoryStrictStorageV1,"directory"|"leaseDirectory"|"filesystemBytes"|"capacityBytes">;

/** 🧷️ Requires live Native custody matching the original compiler reservation and observed directory case mode.
 * @see ./🧬️schema/🔣️.json */
export function requireDarwinRustCompilerSubstrateV1(workspace:string,image:NativeImageStorageV1,control:ResourceLeaseControl,caseMode:string,reservation:RustReservationV1):void{
 const {directory,leaseDirectory,filesystemBytes,capacityBytes:maximumPhysicalBytes}=reservation,backend=nativePlatformImageBackendV1(image);
 const bound={version:protocol.version,purpose:protocol.purpose,partition:protocol.partition,backend,caseMode,workspace,directory,leaseDirectory,
  root:image.root,anchor:image.image,leaseResource:protocol.resourcePrefix+directory,filesystemBytes,maximumPhysicalBytes};
 if(validateJsonSchemaSubset(schema.definitions.Binding,bound,schema).length
  ||directory!==repositoryPartitionBaseDirectoryV1(workspace,DARWIN_RUST_COMPILER_PARTITION_V1)||leaseDirectory!==repositoryLeaseDirectoryV1(workspace)
  ||bound.root!==nativeImageRootV1(directory)||bound.anchor!==join(directory,nativeStorageBackingFilenameV1(backend))
  ||image.filesystemBytes!==filesystemBytes||image.maximumPhysicalBytes!==maximumPhysicalBytes
  ||filesystemBytes%protocol.allocationUnitBytes!==0||maximumPhysicalBytes-filesystemBytes!==protocol.allocationUnitBytes)
  throw Error("Exact Darwin Rust compiler substrate binding required");
 requireNativePlatformImageBindingV1(image,control,{directory,leaseDirectory,filesystemBytes,maximumPhysicalBytes});
}

/** 🪞️ Admits an observed partition case mode only when it is the substrate's declared case mode: a fold-safe directory is refused before any compile starts, because no fold guard covers compiler output names.
 * @see ./🧬️schema/🔣️.json */
export function admitDarwinRustCompilerCaseModeV1(caseMode:string):"sensitive"{
 if(caseMode!==protocol.caseMode)throw Error(nativeDirectoryProtocolV1().refusals.caseInsensitive);
 return caseMode as "sensitive";
}
