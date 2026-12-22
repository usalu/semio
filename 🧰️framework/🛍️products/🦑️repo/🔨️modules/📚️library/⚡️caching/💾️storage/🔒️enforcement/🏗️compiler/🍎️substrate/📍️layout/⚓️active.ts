import {randomBytes} from "node:crypto";
import {lstatSync} from "node:fs";
import {dirname,join} from "node:path";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {acquireQueuedResourceLease,checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {nativeStorageFundedChildChargeV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌱️birth/🟦️.ts";
import {nativeStorageMappingResourceV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔒️mapping/🟦️.ts";
import {nativeImageRootV1,nativePlatformExistingImageCustodyPublishedV1,withNativePlatformRecoveredMountedChildOfReadV1,type NativeImageStorageV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {requireDarwinHostCommitmentV1,withRecoveredDarwinHostCommitmentV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🟦️.ts";
import {probeNativeDirectoryCaseSensitivityV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {LANE_PLACEMENT_POLICY_V1} from "../../../../../🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🟦️.ts";
import {repositoryCacheBudgetV1,requireRepositoryCachePartitionV1} from "../../../📦️budget/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../../📦️budget/📥️opening/🟦️.ts";
import {repositoryStrictStorageV1} from "../../../🟦️.ts";
import {DARWIN_RUST_COMPILER_SUBSTRATE_V1 as protocol} from "../🟦️.ts";
import {isRepoErrorV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {darwinCompilerLaneGeometryV1,darwinCompilerParentFundsLaneV1,pinnedDarwinCompilerChildGeometryV1,darwinFundedCompilerChildDirectoryV1,darwinFundedCompilerChildKeyV1} from "./🟦️.ts";
import {recordCompilerImageCustodyV1} from "./🏷️custody.ts";
import {refuseCachingV1} from "../../../../../📖️texts/🟦️.ts";
import {DARWIN_RUST_SUBSTRATE_RECEIPT_V1 as receipt} from "../🌱️birth/🧾️receipt/🟦️.ts";

type EnvelopeV1=Readonly<{directory:string;leaseDirectory:string;filesystemBytes:number;maximumPhysicalBytes:number}>;
type PlacementV1=Readonly<{parent:EnvelopeV1;child:EnvelopeV1;childKey:string;fence:string;root:string;maximumWorkspaceBytes:number;maximumArtifactBytes:number}>;

type GeometryV1=Readonly<{filesystemBytes:number;maximumPhysicalBytes:number}>;
const charged=(child:Readonly<{maximumPhysicalBytes:number}>)=>nativeStorageFundedChildChargeV1({version:1,maximumPhysicalBytes:child.maximumPhysicalBytes,metadataBytes:receipt.metadataBytes});

function sizedChildGeometryV1(held:ReturnType<typeof requireRepositoryCachePartitionV1>,strict:ReturnType<typeof repositoryStrictStorageV1>):GeometryV1|undefined{
 const base={minimumBirthBytes:LANE_PLACEMENT_POLICY_V1.minimumBirthBytes,containerOverheadBytes:LANE_PLACEMENT_POLICY_V1.fit.containerOverheadBytes};
 return darwinCompilerLaneGeometryV1(strict,{...base,componentBuildBytes:protocol.componentBuildBytes},protocol.allocationUnitBytes,child=>darwinCompilerParentFundsLaneV1(held.filesystemBytes,charged(child),held.maximumArtifactBytes));
}

/** 📐️ The lane the policy quotes now for the funded child, whatever size a committed child was born with: the size a rebirth gives it (`undefined` when no valid lane fits).
 * @see ./🟦️.ts */
export function repositorySizedDarwinCompilerChildGeometryV1(workspace:string):GeometryV1|undefined{
 return sizedChildGeometryV1(requireRepositoryCachePartitionV1(repositoryCacheBudgetV1(workspace),"darwinCompilerParent"),repositoryStrictStorageV1(workspace));
}

/** 📍️ Quotes one deterministic, bounded compiler lane from the authored workspace and per-lane allocation policies. */
export function repositoryFundedDarwinCompilerPlacementV1(workspace:string):PlacementV1{
 const budget=repositoryCacheBudgetV1(workspace),held=requireRepositoryCachePartitionV1(budget,"darwinCompilerParent");
 const leaseDirectory=repositoryLeaseDirectoryV1(workspace),strict=repositoryStrictStorageV1(workspace),unit=protocol.allocationUnitBytes;
 const childKey=darwinFundedCompilerChildKeyV1(held.directory),directory=darwinFundedCompilerChildDirectoryV1(held.directory);
 const lane=pinnedDarwinCompilerChildGeometryV1(directory,receipt.receipt,strict,unit)??sizedChildGeometryV1(held,strict);
 if(!lane)throw refuseCachingV1("invalid","storage.darwin-compiler-lane-does-not-fit-pinned-image",{capacity:Math.floor(held.filesystemBytes/1048576),need:Math.ceil((strict.maximumWorkspaceBytes+LANE_PLACEMENT_POLICY_V1.minimumBirthBytes+LANE_PLACEMENT_POLICY_V1.fit.containerOverheadBytes+unit)/1048576)});
 const {filesystemBytes,maximumPhysicalBytes}=lane,charge=charged(lane);
 if(!darwinCompilerParentFundsLaneV1(held.filesystemBytes,charge,held.maximumArtifactBytes))throw refuseCachingV1("invalid","storage.darwin-compiler-lane-does-not-fit-pinned-image",{capacity:Math.floor(held.filesystemBytes/1048576),need:Math.ceil((charge+held.maximumArtifactBytes)/1048576)});
 return Object.freeze({parent:Object.freeze({directory:held.directory,leaseDirectory,filesystemBytes:held.filesystemBytes,maximumPhysicalBytes:held.capacityBytes}),
  child:Object.freeze({directory,leaseDirectory,filesystemBytes,maximumPhysicalBytes}),childKey,fence:dirname(held.directory),root:join(directory,"m"),maximumWorkspaceBytes:strict.maximumWorkspaceBytes,maximumArtifactBytes:strict.maximumArtifactBytes});
}

/** 🪫️ The quoted lane, or `undefined` when the pinned envelope cannot hold one (the declared refusal of {@link repositoryFundedDarwinCompilerPlacementV1}): the stage then leaves the decision to the ordinary case-sensitivity check instead of failing as an internal error. Any other fault propagates. */
export function repositoryQuotedDarwinCompilerPlacementV1(workspace:string):PlacementV1|undefined{
 try{return repositoryFundedDarwinCompilerPlacementV1(workspace);}catch(error){if(isRepoErrorV1(error)&&error.key==="caching.storage.darwin-compiler-lane-does-not-fit-pinned-image")return undefined;throw error;}
}

/** 🧲️ The funded lane to adopt: none when the parent cannot fund the quoted lane or the lane was never born and committed. This is the very judgement of the single entrance that adopts it ({@link repositoryRegisteredDarwinCompilerPlacementV1}), which publishes again the idle-retired custody rows of a committed lane; a lane directory that merely exists (an interrupted or abandoned birth) is not adoptable, so a caller that decides before any admitted work never expects a lane the compiler store then does not adopt (it would open the original partition and refuse inside the admitted scope, where no fallback can follow).
 * @see ./🪙️funded.ts
 * @see ../🧪️tests/adoptable.json */
export function repositoryAdoptableDarwinCompilerPlacementV1(workspace:string,quote:(workspace:string)=>PlacementV1=repositoryFundedDarwinCompilerPlacementV1,committed:(placement:PlacementV1)=>boolean=repositoryCommittedDarwinCompilerLaneV1):PlacementV1|undefined{
 let placement:PlacementV1;try{placement=quote(workspace);}catch{return undefined;}
 return committed(placement)?placement:undefined;
}

/** 🔎️ Discovers the exact candidate without making its pathname an authorization: the lane is present only when its directory exists and the lease databases that adopting it reads existing-only were published, because an adoption that finds none is refused inside the admitted command and cannot be continued from. */
export function repositoryFundedDarwinCompilerPresentV1(placement:PlacementV1):boolean{
 return lstatSync(placement.child.directory,{throwIfNoEntry:false})!==undefined&&[placement.parent,placement.child].every(envelope=>nativePlatformExistingImageCustodyPublishedV1(envelope.leaseDirectory,envelope.directory));
}

/** 🪢️ Retains both original host commitments and the parent’s committed child for a fresh compiler command. */
export function withAdoptedDarwinCompilerChildV1<T>(placement:PlacementV1,invocation:ScriptInvocation,control:ResourceLeaseControl,body:(mounted:NativeImageStorageV1,actual:ResourceLeaseControl)=>Promise<T>,mode:"compiler"|"preflight"="compiler"):Promise<T>{
 requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(control);
 const {parent,child,fence,root}=placement;
 return withRecoveredDarwinHostCommitmentV1({targetAncestor:fence,options:{...parent,control}},(parentProof,parentControl,parentRead)=>
  withRecoveredDarwinHostCommitmentV1({targetAncestor:fence,options:{...child,control:parentControl}},(childProof,childControl,childRead)=>
   withNativePlatformRecoveredMountedChildOfReadV1(parentRead,{...child,control:childControl},async(mounted,actual)=>{
    const recheck=async()=>{
     requireDarwinHostCommitmentV1(parentProof,parent.directory,parent.maximumPhysicalBytes,actual);
     requireDarwinHostCommitmentV1(childProof,child.directory,child.maximumPhysicalBytes,actual);
     if(mounted.root!==root||mounted.root!==childRead.root||mounted.image!==childRead.image)throw Error("Exact adopted Darwin compiler mount required");
     await childRead.recheck(actual);await mounted.recheck(actual);
    };
    await recheck();
    if(mode==="compiler"&&!probeNativeDirectoryCaseSensitivityV1(mounted.root))throw Error("Case-sensitive compiler mount required");
    await recheck();const value=await body(mounted,actual);await recheck();return value;
   })));
}

/** 📒️ Recognizes the on-disk files of a completed birth. Adoption still verifies the mounts and journals. */
export function repositoryCommittedDarwinCompilerLaneV1(placement:PlacementV1,exists?:(path:string)=>boolean):boolean{
 const {parent,child}=placement;
 const files=[join(parent.directory,"image.json"),join(parent.directory,"fixed.dmg"),join(child.directory,"image.json"),join(child.directory,"fixed.dmg"),join(child.directory,receipt.receipt)];
 if(exists)return files.every(exists);
 if(![parent.directory,child.directory].every(directory=>lstatSync(directory,{throwIfNoEntry:false})?.isDirectory()===true))return false;
 return files.every(path=>{
  const file=lstatSync(path,{throwIfNoEntry:false});
  return file?.isFile()===true&&file.nlink===1;
 });
}

/** 🪧️ Publishes again the lease rows of the custody of one image directory (its image guard and its mapping, each tried shared and released at once), unless both exist already. Creates nothing but the rows; returns whether any was missing. */
export async function publishCompilerImageCustodyRowsV1(envelope:Pick<EnvelopeV1,"directory"|"leaseDirectory">,control:ResourceLeaseControl):Promise<boolean>{
 if(nativePlatformExistingImageCustodyPublishedV1(envelope.leaseDirectory,envelope.directory))return false;
 for(const resource of ["native-fixed-image:"+envelope.directory,nativeStorageMappingResourceV1(nativeImageRootV1(envelope.directory))]){
  checkResourceLeaseControl(control);
  const lease=await acquireQueuedResourceLease({directory:envelope.leaseDirectory,resource,mode:"shared",owner:randomBytes(16).toString("hex"),control,signal:control.signal});
  lease.release();
 }
 return true;
}

/** 🪪️ Publishes again the lease rows of the custody of a committed lane and records that custody durably in both image directories (the record outlives the sweep, the rows do not): the rows of an idle resource are retired by the lease sweep (a minute under pressure), but adopting the lane reads them existing-only inside an admitted command that cannot continue after a refusal. Creates nothing but the rows; returns whether any was missing.
 * @see ../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/♻️retirement/🟦️.ts */
export async function reregisterDarwinCompilerLaneCustodyV1(placement:PlacementV1,control:ResourceLeaseControl):Promise<boolean>{
 let missing=false;
 for(const envelope of [placement.parent,placement.child]){
  recordCompilerImageCustodyV1(envelope.directory);
  if(await publishCompilerImageCustodyRowsV1(envelope,control))missing=true;
 }
 return missing;
}

/** 🧲️ The lane to adopt after publishing again the idle-retired lease rows of its custody: the single entrance of every command that adopts the lane, so a lane that was born and committed is adoptable whenever a command starts, however long it idled. */
export async function repositoryRegisteredDarwinCompilerPlacementV1(workspace:string,control:ResourceLeaseControl):Promise<PlacementV1|undefined>{
 let placement:PlacementV1;try{placement=repositoryFundedDarwinCompilerPlacementV1(workspace);}catch{return undefined;}
 if(!repositoryCommittedDarwinCompilerLaneV1(placement))return undefined;
 await reregisterDarwinCompilerLaneCustodyV1(placement,control);
 return repositoryFundedDarwinCompilerPresentV1(placement)?placement:undefined;
}
