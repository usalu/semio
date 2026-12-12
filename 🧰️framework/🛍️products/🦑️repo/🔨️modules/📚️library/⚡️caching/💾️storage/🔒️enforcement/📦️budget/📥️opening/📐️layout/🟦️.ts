import{machinePathV1}from"../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import{repositoryCacheBudgetV1}from"../../🟦️.ts";
import type{NativeStoragePolicyV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
/** 🗄️ The funded parent policy of the machine state: the whole `state` image, whose declared artifact budget leaves exactly the persistent state charge (a law of the budget tests). The machine state never shares an image with recomputable artifacts, so every recomputable image stays retirable whole.
 * @see ../../🔣️policy.json */
export function stateChargePolicyV1(workspace:string,root:string):NativeStoragePolicyV1{const declaration=repositoryCacheBudgetV1(workspace).partitions.state;return Object.freeze({version:1,root,leaseDirectory:machinePathV1(workspace,".cache/b/l/m/data"),capacityBytes:declaration.capacityBytes,maximumWorkspaceBytes:declaration.filesystemBytes,maximumArtifactBytes:declaration.maximumArtifactBytes});}
