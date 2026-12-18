import {lstatSync,mkdirSync,realpathSync} from "node:fs";
import {dirname} from "node:path";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/🟦️.ts";
import {nativePlatformExistingImageCustodyPublishedV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {withDarwinHostCommitmentV1,withRecoveredDarwinHostCommitmentV1,type DarwinHostCommitmentV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🟦️.ts";
import {repositoryCacheBudgetV1,requireRepositoryCachePartitionV1} from "../../../📦️budget/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../../📦️budget/📥️opening/🟦️.ts";
import {sampleRepositoryHostFloorV1} from "../../../📦️budget/🛡️floor/🟦️.ts";
import {withRepositoryHostFundedDarwinCompilerParentStoreV1,type RepositoryCacheStoreV1} from "../../../📦️budget/📥️opening/🏪️store/🟦️.ts";
import {requireDarwinRustBirthAuthorityV1} from "./🎟️authority.ts";

function requireCompilerFenceDirectory(path:string,privateFence:boolean):void{
 const entry=lstatSync(path,{bigint:true});
 if(!entry.isDirectory()||entry.isSymbolicLink()||realpathSync(path)!==path||entry.uid!==BigInt(process.getuid?.()??-1)||
    (privateFence?(entry.mode&0o7777n)!==0o700n:(entry.mode&0o022n)!==0n))throw Error("Canonical account-owned Darwin compiler fence required");
}

/** 🪺️ Retains the setup-owned Darwin compiler Store inside the exact durable host admission. */
export function withDarwinCompilerParentSetupV1<T>(invocation:ScriptInvocation,control:ResourceLeaseControl,body:(parent:RepositoryCacheStoreV1,actual:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const workspace=requireDarwinRustBirthAuthorityV1(invocation,control);
 const declaration=requireRepositoryCachePartitionV1(repositoryCacheBudgetV1(workspace),"darwinCompilerParent");
 const fence=dirname(declaration.directory),namespace=dirname(fence);
 const check=()=>checkResourceLeaseControl(control);
 check();requireCompilerFenceDirectory(dirname(namespace),false);
 for(const directory of [namespace,fence]){
  check();
  try{mkdirSync(directory,{mode:0o700});}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;}
  requireCompilerFenceDirectory(directory,directory===fence);
 }
 check();
 const floor=sampleRepositoryHostFloorV1(fence);
 if(!floor)throw Error("Darwin compiler host floor could not be measured");
 const open=(commitment:DarwinHostCommitmentV1,actual:ResourceLeaseControl)=>
  withRepositoryHostFundedDarwinCompilerParentStoreV1(invocation,actual,commitment,body);
 if(lstatSync(declaration.directory,{throwIfNoEntry:false})!==undefined&&nativePlatformExistingImageCustodyPublishedV1(repositoryLeaseDirectoryV1(workspace),declaration.directory)){
  return withRecoveredDarwinHostCommitmentV1({targetAncestor:fence,options:{directory:declaration.directory,leaseDirectory:repositoryLeaseDirectoryV1(workspace),filesystemBytes:declaration.filesystemBytes,maximumPhysicalBytes:declaration.capacityBytes,control}},open);
 }
 return withDarwinHostCommitmentV1({targetAncestor:fence,target:declaration.directory,bytes:declaration.capacityBytes,minimumFreeBytes:floor.floorBytes,control},open);
}
