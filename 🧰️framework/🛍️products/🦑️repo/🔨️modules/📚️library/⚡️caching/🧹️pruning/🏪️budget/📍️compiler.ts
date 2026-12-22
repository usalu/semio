import {resolve} from "node:path";
import {repositoryCompilerHostV1} from "../../💾️storage/🔒️enforcement/🏗️compiler/📍️layout/🟦️.ts";
import {repositoryRegisteredDarwinCompilerPlacementV1,withAdoptedDarwinCompilerChildV1} from "../../💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/⚓️active.ts";
import {openRepositoryCachePartitionV1} from "../../💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🟦️.ts";
import {callerMachineRootV1,callerMachineWorkspaceV1} from "../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type {NativeImageStorageV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";

/** 📍️ Holds the already registered compiler child, or the ordinary existing partition, throughout maintenance. */
export async function withExistingMaintenanceCompilerImageV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,body:(image:NativeImageStorageV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const host=repositoryCompilerHostV1(resolve(callerMachineRootV1(invocation.capabilities)),resolve(callerMachineWorkspaceV1(invocation.capabilities,workspace)));
 if(process.platform==="darwin"){
  const placement=await repositoryRegisteredDarwinCompilerPlacementV1(host,control);
  if(placement)return withAdoptedDarwinCompilerChildV1(placement,invocation,control,body);
 }
 const image=await openRepositoryCachePartitionV1(host,"rust",control);
 try{return await body(image,control);}finally{await image.close();}
}
