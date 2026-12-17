import {join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {nativeDirectoryProtocolV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {requireNativePlatformImageBindingV1,type NativeImageStorageV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type {RepositoryStrictStorageV1} from "../../🟦️.ts";
import {repositoryPartitionBaseDirectoryV1} from "../../📦️budget/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../📦️budget/📥️opening/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🍎️ Names the canonical Darwin Rust compiler substrate and its directory reservation contract. */
export const DARWIN_RUST_COMPILER_SUBSTRATE_V1=Object.freeze(schema.definitions.Protocol.const);
const protocol=DARWIN_RUST_COMPILER_SUBSTRATE_V1;

type RustReservationV1=Pick<RepositoryStrictStorageV1,"directory"|"leaseDirectory"|"filesystemBytes"|"capacityBytes">;

/** 🧷️ Requires live Native custody matching the original compiler reservation and observed directory case mode.
 * @see ./🧬️schema/🔣️.json */
export function requireDarwinRustCompilerSubstrateV1(workspace:string,image:NativeImageStorageV1,control:ResourceLeaseControl,caseMode:string,reservation:RustReservationV1):void{
 const {directory,leaseDirectory,filesystemBytes,capacityBytes:maximumPhysicalBytes}=reservation,layout=nativeDirectoryProtocolV1();
 const bound={version:protocol.version,purpose:protocol.purpose,partition:protocol.partition,caseMode,workspace,directory,leaseDirectory,
  root:image.root,anchor:image.image,leaseResource:protocol.resourcePrefix+directory,filesystemBytes,maximumPhysicalBytes};
 if(validateJsonSchemaSubset(schema.definitions.Binding,bound,schema).length
  ||directory!==repositoryPartitionBaseDirectoryV1(workspace,protocol.partition)||leaseDirectory!==repositoryLeaseDirectoryV1(workspace)
  ||bound.root!==join(directory,layout.root)||bound.anchor!==join(directory,layout.anchor)
  ||image.filesystemBytes!==filesystemBytes||image.maximumPhysicalBytes!==maximumPhysicalBytes
  ||filesystemBytes%protocol.allocationUnitBytes!==0||maximumPhysicalBytes-filesystemBytes!==protocol.allocationUnitBytes)
  throw Error("Exact Darwin Rust compiler substrate binding required");
 requireNativePlatformImageBindingV1(image,control,{directory,leaseDirectory,filesystemBytes,maximumPhysicalBytes});
}
