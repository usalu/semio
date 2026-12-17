import {randomBytes} from "node:crypto";
import {acquireResourceLeaseNamespaceGuardV1} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/📦️namespace/🚧️fence/🟦️.ts";
import {readLiveHostGrantV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {acquireQueuedResourceLease,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {admitPlannedBuildCapacityV1,BUILD_HOST_CAPACITY_POLICY_V1} from "../../../🌡️host-capacity/🟦️.ts";

/** 🔒️ Lets an admitted task wait for the dependency image under its planning grant. The readiness lease ends before the fair execution upgrade. The command still opens the image under its own custody. */
export async function admitPlannedTaskExecutionV1(workspace:string,control:ResourceLeaseControl,needsDependencies=false,environment:NodeJS.ProcessEnv=process.env):Promise<void>{
 const id=environment.SEMIO_HOST_CAPACITY_GRANT;
 if(needsDependencies&&id!==undefined&&readLiveHostGrantV1(environment,id,BUILD_HOST_CAPACITY_POLICY_V1)?.quiet===true){
  const {repositoryCacheControlDirectoryV1,repositoryPartitionBaseDirectoryV1}=await import("../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts");
  const {repositoryLeaseDirectoryV1}=await import("../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts");
  const {nativeDirectorySharedReadResourceV1,withNativeDirectorySharedReadV1}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🤲️shared-read/🟦️.ts");
  const partition=repositoryPartitionBaseDirectoryV1(workspace,"leases"),directory=repositoryCacheControlDirectoryV1(workspace);
  const guard=await acquireResourceLeaseNamespaceGuardV1({directory,partition},()=>acquireQueuedResourceLease({
   directory,resource:nativeDirectorySharedReadResourceV1(partition),mode:"shared",owner:randomBytes(16).toString("base64url"),sharedCohort:true,signal:control.signal,control,maximumDatabaseBytes:16384,
  }));
  try{
   await withNativeDirectorySharedReadV1({imageDirectory:repositoryPartitionBaseDirectoryV1(workspace,"dependencies"),leaseDirectory:repositoryLeaseDirectoryV1(workspace),signal:control.signal,control},()=>undefined);
  }finally{guard.release();}
 }
 await admitPlannedBuildCapacityV1(control,environment);
}
