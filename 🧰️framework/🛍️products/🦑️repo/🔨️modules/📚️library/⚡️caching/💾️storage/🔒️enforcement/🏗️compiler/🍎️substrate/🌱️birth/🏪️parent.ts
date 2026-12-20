import {lstatSync,mkdirSync,realpathSync} from "node:fs";
import {dirname} from "node:path";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/🟦️.ts";
import {withDarwinHostCommitmentV1,withRecoveredDarwinHostCommitmentV1,type DarwinHostCommitmentV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🟦️.ts";
import type {NativeExistingImageReadV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {nativePlatformExistingImageCustodyPublishedV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {repositoryCacheBudgetV1,requireRepositoryCachePartitionV1} from "../../../📦️budget/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../../📦️budget/📥️opening/🟦️.ts";
import {sampleRepositoryHostFloorV1} from "../../../📦️budget/🛡️floor/🟦️.ts";
import {withRepositoryHostFundedDarwinCompilerParentStoreV1,type RepositoryCacheStoreV1} from "../../../📦️budget/📥️opening/🏪️store/🟦️.ts";
import {requireDarwinRustBirthAuthorityV1} from "./🎟️authority.ts";
import {compilerImageCustodyRecordedV1,recordCompilerImageCustodyV1} from "../📍️layout/🏷️custody.ts";
import {publishCompilerImageCustodyRowsV1} from "../📍️layout/⚓️active.ts";
import {compilerImageCommittedV1,compilerLeftoverAdoptableV1,retireDeadCompilerBirthV1} from "./♻️retire/💀️birth.ts";
import {compilerImageGeometryMatchesV1,compilerImageVerifiedHealthyV1,compilerImageMountedV1} from "./♻️retire/🩻️image.ts";
import {sharedCompilerParentCandidateV1,trySharedCompilerParentV1} from "./🏪️parent-selection.ts";

function requireCompilerFenceDirectory(path:string,privateFence:boolean):void{
 const entry=lstatSync(path,{bigint:true});
 if(!entry.isDirectory()||entry.isSymbolicLink()||realpathSync(path)!==path||entry.uid!==BigInt(process.getuid?.()??-1)||
    (privateFence?(entry.mode&0o7777n)!==0o700n:(entry.mode&0o022n)!==0n))throw Error(`Canonical account-owned Darwin compiler fence required: ${path} must be a real directory of this account with ${privateFence?"mode 0700":"no group or world write"} (found mode ${(entry.mode&0o7777n).toString(8)}, uid ${entry.uid})`);
}

/** 🪺️ Retains the setup-owned Darwin compiler Store inside the exact durable host admission. */
export async function withDarwinCompilerParentSetupV1<T>(invocation:ScriptInvocation,control:ResourceLeaseControl,body:(parent:RepositoryCacheStoreV1,actual:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const started=performance.now(),progress=(resource:string)=>control.publish({resource:"compiler-parent:"+resource,mode:"shared",elapsedMs:performance.now()-started});
 const workspace=requireDarwinRustBirthAuthorityV1(invocation,control);
 const declaration=requireRepositoryCachePartitionV1(repositoryCacheBudgetV1(workspace),"darwinCompilerParent");
 const fence=dirname(declaration.directory),namespace=dirname(fence),base=dirname(namespace);
 const check=()=>checkResourceLeaseControl(control);
 check();requireCompilerFenceDirectory(dirname(base),false);
 for(const directory of [base,namespace,fence]){
  check();
  try{mkdirSync(directory,{mode:0o700});}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;}
  requireCompilerFenceDirectory(directory,directory===fence);
 }
 check();
 const floor=sampleRepositoryHostFloorV1(fence);
 if(!floor)throw Error("Darwin compiler host floor could not be measured");
 const open=async(commitment:DarwinHostCommitmentV1,actual:ResourceLeaseControl)=>{
  await progress("store-opening");
  return withRepositoryHostFundedDarwinCompilerParentStoreV1(invocation,actual,commitment,async(parent,owned)=>{await progress("store-opened");return body(parent,owned);});
 };
 const leaseDirectory=repositoryLeaseDirectoryV1(workspace),declared={filesystemBytes:declaration.filesystemBytes,maximumPhysicalBytes:declaration.capacityBytes};
 const facts=()=>({mounted:compilerImageMountedV1(declaration.directory),published:compilerImageCustodyRecordedV1(declaration.directory)&&nativePlatformExistingImageCustodyPublishedV1(leaseDirectory,declaration.directory),committed:compilerImageCommittedV1(declaration.directory),geometry:compilerImageGeometryMatchesV1(declaration.directory,declared)});
 const shared=await trySharedCompilerParentV1<T,{commitment:DarwinHostCommitmentV1;actual:ResourceLeaseControl;read:NativeExistingImageReadV1}>(facts(),run=>withRecoveredDarwinHostCommitmentV1({targetAncestor:fence,options:{directory:declaration.directory,leaseDirectory,...declared,control}},(commitment,actual,read)=>run({commitment,actual,read})),async({actual,read})=>{
  await read.recheck(actual);
  const valid=sharedCompilerParentCandidateV1({...facts(),healthy:await compilerImageVerifiedHealthyV1(declaration.directory,actual)});
  await read.recheck(actual);
  return valid;
 },({commitment,actual})=>open(commitment,actual));
 if(shared.selected)return shared.value;
 await progress("checking-leftover");
 const adoptable=lstatSync(declaration.directory,{throwIfNoEntry:false})!==undefined&&await compilerLeftoverAdoptableV1(declaration.directory,leaseDirectory,control,declared);
 if(adoptable){
  recordCompilerImageCustodyV1(declaration.directory);
  await progress("publishing-custody");
  await publishCompilerImageCustodyRowsV1({directory:declaration.directory,leaseDirectory},control);
  await progress("recovering-commitment");
  return withRecoveredDarwinHostCommitmentV1({targetAncestor:fence,options:{directory:declaration.directory,leaseDirectory,filesystemBytes:declaration.filesystemBytes,maximumPhysicalBytes:declaration.capacityBytes,control}},open);
 }
 await progress("acquiring-commitment");
 return withDarwinHostCommitmentV1({targetAncestor:fence,target:declaration.directory,bytes:declaration.capacityBytes,minimumFreeBytes:floor.floorBytes,control,leftover:target=>retireDeadCompilerBirthV1(target,leaseDirectory,control,declared)},open);
}
