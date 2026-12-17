import {existsSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {repositoryCacheBudgetV1} from "../📦️budget/🟦️.ts";
import {repositoryLeaseDirectoryV1,withExistingRepositoryLeaseNamespaceV1,withExistingRepositoryStrictCommandLeasesV1} from "../📦️budget/📥️opening/🟦️.ts";
import {repositoryStrictStorageV1} from "../🟦️.ts";
import {repositoryCompilerHostV1} from "./📍️layout/🟦️.ts";
import {callerMachineRootV1,callerMachineWorkspaceV1,readNativeCallerAuthorityV1} from "../../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {nativePlatformExistingImageCustodyPublishedV1,nativePlatformExistingImageReadBackendV1,withNativePlatformExistingImageReadV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {nativeDirectoryCaseModeV1,nativeDirectoryProtocolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {observeNativeDirectoryStateV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {DARWIN_RUST_COMPILER_SUBSTRATE_V1} from "./🍎️substrate/🟦️.ts";
import {repositoryFundedDarwinCompilerPlacementV1,repositoryFundedDarwinCompilerPresentV1,withAdoptedDarwinCompilerChildV1} from "./🍎️substrate/📍️layout/⚓️active.ts";
import {nativeStorageMountedAtV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts";
import {nativeImageMountedCaseSensitiveV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/⚖️availability/🟦️.ts";

function possiblyAttached(directory:string):boolean{
 try{return existsSync(join(directory,"image.json"))&&(nativeStorageMountedAtV1(directory)||observeNativeDirectoryStateV1(directory)==="attached");}catch{return false;}
}

/** 🔎️ Refuses an already published case-folding compiler before toolchain preparation, under its original existing-only lease. */
export async function observeExistingRepositoryCompilerV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,required=false):Promise<"sensitive"|"fold-safe"|undefined>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 checkResourceLeaseControl(control);
 if(process.platform!==DARWIN_RUST_COMPILER_SUBSTRATE_V1.platform)return;
 const host=repositoryCompilerHostV1(resolve(callerMachineRootV1(invocation.capabilities)),resolve(callerMachineWorkspaceV1(invocation.capabilities,workspace)));
 if(host!==resolve(workspace)){if(required)throw Error("Existing Darwin compiler custody required");return;}
 if(host===readNativeCallerAuthorityV1(invocation.capabilities).repositoryRoot){
  const placement=repositoryFundedDarwinCompilerPlacementV1(host);
  if(repositoryFundedDarwinCompilerPresentV1(placement)){
   const checked=await withExistingRepositoryStrictCommandLeasesV1(host,invocation,control,()=>withAdoptedDarwinCompilerChildV1(placement,invocation,control,async(image,actual)=>{return await nativeImageMountedCaseSensitiveV1(image.root,actual.signal)?"sensitive" as const:"fold-safe" as const;},"preflight"),true);
   if(checked===undefined)throw Error("Original mounted compiler command lease required");
   return checked;
  }
 }
 const declaration=repositoryStrictStorageV1(host),leases=repositoryCacheBudgetV1(host).partitions.leases;
 if(!possiblyAttached(leases.directory)||!possiblyAttached(declaration.directory)||!nativePlatformExistingImageCustodyPublishedV1(repositoryLeaseDirectoryV1(host),declaration.directory)){if(required)throw Error("Existing Darwin compiler custody required");return;}
 const mode=await withExistingRepositoryStrictCommandLeasesV1(host,invocation,control,()=>withExistingRepositoryLeaseNamespaceV1(host,control,leaseDirectory=>withNativePlatformExistingImageReadV1({directory:declaration.directory,leaseDirectory,filesystemBytes:declaration.filesystemBytes,maximumPhysicalBytes:declaration.capacityBytes,control,existingLeaseOnly:true},async read=>{
  if(read.root!==join(declaration.directory,nativeDirectoryProtocolV1().root)||dirname(read.image)!==declaration.directory)throw Error("Original compiler image required");
  await read.recheck(control);const backend=nativePlatformExistingImageReadBackendV1(read,control);const observed=backend===DARWIN_RUST_COMPILER_SUBSTRATE_V1.directoryBackend?nativeDirectoryCaseModeV1(dirname(read.image)):backend===DARWIN_RUST_COMPILER_SUBSTRATE_V1.mountedBackend?(await nativeImageMountedCaseSensitiveV1(read.root,control.signal)?"sensitive":"fold-safe"):undefined;if(observed===undefined)throw Error(nativeDirectoryProtocolV1().refusals.caseInsensitive);await read.recheck(control);return observed;
 })),true);
 checkResourceLeaseControl(control);
 if(required&&mode===undefined)throw Error("Existing Darwin compiler custody required");
 return mode;
}

/** 🔎️ Refuses an existing case-folding compiler under its original custody. */
export async function preflightExistingRepositoryCompilerV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,required=false):Promise<void>{
 const mode=await observeExistingRepositoryCompilerV1(workspace,invocation,control,required);
 if(mode!==undefined&&mode!==DARWIN_RUST_COMPILER_SUBSTRATE_V1.caseMode)throw Error(nativeDirectoryProtocolV1().refusals.caseInsensitive);
}

/** 🪪️ Requires actual existing Darwin compiler custody before declaring remote readiness. */
export async function requireExistingRepositoryCompilerV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<void>{
 return preflightExistingRepositoryCompilerV1(workspace,invocation,control,true);
}
