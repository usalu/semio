import{machinePathV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {rustPartitionPlacementV1} from "./📦️budget/📂️paths/📍️placement.ts";
import {join,resolve} from "node:path";
import {requireMaterializedPathV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import policy from "../../🔣️policy.json" with {type:"json"};
import type {CargoSourceBoundaryPolicyV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {partitionMinimumV1,partitionNeedBytesV1,pinnedCapacityV1,volumeForSizingV1} from "./📦️budget/📐️elastic/🟦️.ts";
import budgetPolicy from "./📦️budget/🔣️policy.json" with {type:"json"};
import { refuseCachingV1 } from "../../📖️texts/🟦️.ts";

/** 🗜️ Resolves the backing envelope and lease directory that fixes the sole queue catalog; the capacity is the one the rust partition was created with (its receipt) or, for a new partition, the declared one. */
export interface RepositoryStrictStorageV1 {readonly version:1;readonly directory:string;readonly leaseDirectory:string;readonly capacityBytes:number;readonly declaredCapacityBytes:number;readonly filesystemBytes:number;readonly maximumWorkspaceBytes:number;readonly maximumArtifactBytes:number;readonly sourceBoundary:CargoSourceBoundaryPolicyV1}
/** 🎯️ Reads the repository's exact native artifact compiler Source envelopes. */
export function repositoryCargoArtifactSourceBoundaryV1():CargoSourceBoundaryPolicyV1 {
 const boundary=policy.storage.sourceBoundary,errors=validateJsonSchemaSubset(schema.properties.storage.properties.sourceBoundary,boundary);
 if(errors.length)throw Error("Invalid repository Cargo Source boundary: "+errors.join("; "));
 return Object.freeze({...boundary,version:1});
}
/** 📏️ Admits the authored fixed backing, preserving headroom independently from cache eviction. */
export function repositoryStrictStorageV1(workspace:string):RepositoryStrictStorageV1{
 const authored=policy.storage.strictStorage,{unitLimits:_,...boundary}=repositoryCargoArtifactSourceBoundaryV1(),errors=validateJsonSchemaSubset(schema.properties.storage.properties.strictStorage,authored);if(errors.length)throw Error("Invalid repository strict storage: "+errors.join("; "));
 if(authored.filesystemBytes%1048576!==0||authored.capacityBytes<authored.filesystemBytes+1048576||authored.maximumWorkspaceBytes>authored.filesystemBytes||authored.maximumArtifactBytes>authored.filesystemBytes)throw refuseCachingV1("invalid","storage.repository-strict-storage-envelope-exceeds-physical-capa");
 const root=resolve(workspace),directory=requireMaterializedPathV1(rustPartitionPlacementV1()??machinePathV1(root,...authored.directory.split("/"))),leaseDirectory=requireMaterializedPathV1(machinePathV1(root,".cache/b/l/m/data")),capacityBytes=pinnedCapacityV1(directory,authored.capacityBytes,budgetPolicy.partitions.rust.hostSharePercent,partitionNeedBytesV1(budgetPolicy as never,"rust"),partitionMinimumV1(budgetPolicy as never,"rust",volumeForSizingV1(directory)));return Object.freeze({...authored,version:1,directory,leaseDirectory,capacityBytes,declaredCapacityBytes:authored.capacityBytes,filesystemBytes:authored.filesystemBytes+capacityBytes-authored.capacityBytes,sourceBoundary:Object.freeze({...boundary,version:1 as const})});
}
