import {createHash} from "node:crypto";
import {lstatSync} from "node:fs";
import {dirname,join} from "node:path";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {nativeStorageSiblingDirectoryV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🟦️.ts";
import {nativeStorageFundedChildChargeV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌱️birth/🟦️.ts";
import {nativeImageUsableBytesV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📏️capacity/🟦️.ts";
import {nativePlatformExistingImageCustodyPublishedV1,withNativePlatformRecoveredMountedChildOfReadV1,type NativeImageStorageV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {requireDarwinHostCommitmentV1,withRecoveredDarwinHostCommitmentV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🟦️.ts";
import {probeNativeDirectoryCaseSensitivityV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {LANE_PLACEMENT_POLICY_V1} from "../../../../../🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🟦️.ts";
import {repositoryCacheBudgetV1,requireRepositoryCachePartitionV1} from "../../../📦️budget/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../../📦️budget/📥️opening/🟦️.ts";
import {repositoryStrictStorageV1} from "../../../🟦️.ts";
import {DARWIN_RUST_COMPILER_SUBSTRATE_V1 as protocol} from "../🟦️.ts";
import {requireFundedDarwinCompilerGeometryV1} from "./🟦️.ts";
import {DARWIN_RUST_SUBSTRATE_RECEIPT_V1 as receipt} from "../🌱️birth/🧾️receipt/🟦️.ts";

type EnvelopeV1=Readonly<{directory:string;leaseDirectory:string;filesystemBytes:number;maximumPhysicalBytes:number}>;
type PlacementV1=Readonly<{parent:EnvelopeV1;child:EnvelopeV1;childKey:string;fence:string;root:string;maximumWorkspaceBytes:number;maximumArtifactBytes:number}>;

/** 📍️ Quotes one deterministic, bounded compiler lane from the authored workspace and per-lane allocation policies. */
export function repositoryFundedDarwinCompilerPlacementV1(workspace:string):PlacementV1{
 const budget=repositoryCacheBudgetV1(workspace),held=requireRepositoryCachePartitionV1(budget,"darwinCompilerParent");
 const leaseDirectory=repositoryLeaseDirectoryV1(workspace),strict=repositoryStrictStorageV1(workspace),unit=protocol.allocationUnitBytes;
 const floor=strict.maximumWorkspaceBytes+LANE_PLACEMENT_POLICY_V1.minimumBirthBytes+LANE_PLACEMENT_POLICY_V1.fit.containerOverheadBytes;
 const filesystemBytes=Math.ceil(floor/unit)*unit,maximumPhysicalBytes=filesystemBytes+unit;
 const childKey=createHash("sha256").update("darwin-compiler-substrate\0").update(held.directory).digest("hex").slice(0,40);
 const directory=nativeStorageSiblingDirectoryV1(held.directory,childKey);
 requireFundedDarwinCompilerGeometryV1({filesystemBytes,maximumPhysicalBytes},strict,unit);
 const charge=nativeStorageFundedChildChargeV1({version:1,maximumPhysicalBytes,metadataBytes:receipt.metadataBytes});
 if(nativeImageUsableBytesV1(held.filesystemBytes)<charge+held.maximumArtifactBytes)throw Error("Original Darwin compiler parent cannot fund the quoted lane");
 return Object.freeze({parent:Object.freeze({directory:held.directory,leaseDirectory,filesystemBytes:held.filesystemBytes,maximumPhysicalBytes:held.capacityBytes}),
  child:Object.freeze({directory,leaseDirectory,filesystemBytes,maximumPhysicalBytes}),childKey,fence:dirname(held.directory),root:join(directory,"m"),maximumWorkspaceBytes:strict.maximumWorkspaceBytes,maximumArtifactBytes:strict.maximumArtifactBytes});
}

/** 🧲️ The funded lane to adopt: none when the parent cannot fund the quoted lane or the lane was never born.
 * @see ./🪙️funded.ts */
export function repositoryAdoptableDarwinCompilerPlacementV1(workspace:string):PlacementV1|undefined{
 let placement:PlacementV1;try{placement=repositoryFundedDarwinCompilerPlacementV1(workspace);}catch{return undefined;}
 return repositoryFundedDarwinCompilerPresentV1(placement)?placement:undefined;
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
