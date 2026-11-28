import{machinePathV1}from"../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {join,resolve} from "node:path";
import {requireMaterializedPathV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import policy from "./m46.json" with {type:"json"};
import schema from "./m73.json" with {type:"json"};
import budget from "./m30.json" with {type:"json"};
import {effectiveCapacityV1} from "./m28.ts";

/** 🗜️ Resolves the backing envelope and lease directory that fixes the sole queue catalog; the capacity is the one the rust image was created with (its receipt) or, for a new image, the elastic size the budget policy gives it. */
export interface RepositoryStrictStorageV1 {readonly version:1;readonly directory:string;readonly leaseDirectory:string;readonly capacityBytes:number;readonly filesystemBytes:number;readonly maximumWorkspaceBytes:number;readonly maximumArtifactBytes:number;readonly sourceBoundary:Readonly<{version:1;maxSourceBytes:number;maxSourceFiles:number;maxActiveLines:number}>}
/** 📏️ Admits the authored fixed backing, preserving headroom independently from cache eviction. */
export function repositoryStrictStorageV1(workspace:string):RepositoryStrictStorageV1{
 const authored=policy.storage.strictStorage,boundary=policy.storage.sourceBoundary,errors=[...validateJsonSchemaSubset(schema.properties.storage.properties.strictStorage,authored),...validateJsonSchemaSubset(schema.properties.storage.properties.sourceBoundary,boundary)];if(errors.length)throw Error("Invalid repository strict storage: "+errors.join("; "));
 const root=resolve(workspace),directory=requireMaterializedPathV1(machinePathV1(root,...authored.directory.split("/"))),leaseDirectory=requireMaterializedPathV1(machinePathV1(root,".cache/b/l/m/data")),capacityBytes=effectiveCapacityV1(directory,budget.elastic.rust),filesystemBytes=capacityBytes-1048576;if(capacityBytes%1048576!==0||authored.maximumWorkspaceBytes>filesystemBytes||authored.maximumArtifactBytes>filesystemBytes)throw Error("Repository strict storage envelope exceeds physical capacity");return Object.freeze({...authored,version:1,directory,leaseDirectory,capacityBytes,filesystemBytes,sourceBoundary:Object.freeze({...boundary,version:1 as const})});
}
