import {readLiveHostGrantV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {admitPlannedBuildCapacityV1,BUILD_HOST_CAPACITY_POLICY_V1} from "../../../🌡️host-capacity/🟦️.ts";

/** 🔒️ Lets an admitted task wait for the dependency image under its planning grant. The readiness lease ends before the fair execution upgrade. The command still opens the image under its own custody. */
export async function admitPlannedTaskExecutionV1(workspace:string,control:ResourceLeaseControl,needsDependencies=false,environment:NodeJS.ProcessEnv=process.env):Promise<void>{
 const id=environment.SEMIO_HOST_CAPACITY_GRANT;
 if(needsDependencies&&id!==undefined&&readLiveHostGrantV1(environment,id,BUILD_HOST_CAPACITY_POLICY_V1)?.quiet===true){
  const {repositoryCachePartitionDirectoryV1,repositoryLeaseDirectoryV1}=await import("../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts");
  const {withNativeImageSharedReadV1}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤲️shared-read/🟦️.ts");
  await withNativeImageSharedReadV1({imageDirectory:repositoryCachePartitionDirectoryV1(workspace,"dependencies"),leaseDirectory:repositoryLeaseDirectoryV1(workspace),signal:control.signal,control},()=>undefined);
 }
 await admitPlannedBuildCapacityV1(control,environment);
}
