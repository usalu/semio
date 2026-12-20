import {randomBytes} from "node:crypto";
import {nativeStorageSiblingDirectoryV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🟦️.ts";
import {readNativeStorageReservationPolicyV1,type NativeStorageReservationV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import type {NativeImageStorageV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import {acquireQueuedResourceLease,captureResourceLeaseWriterProofV1,type ResourceLeaseControl} from "../../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/🟦️.ts";
import {bindDarwinHostCommitmentV1,requireDarwinHostCommitmentV1,type DarwinHostCommitmentV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🟦️.ts";
import {requireRepositoryCacheStoreV1,withRepositoryCacheStoreFundedChildStorageV1,type RepositoryCacheStoreV1} from "../../../../📦️budget/📥️opening/🏪️store/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../../../📦️budget/📥️opening/🟦️.ts";
import {repositoryPartitionBaseDirectoryV1} from "../../../../📦️budget/🟦️.ts";
import {DARWIN_RUST_COMPILER_SUBSTRATE_V1 as protocol} from "../../🟦️.ts";
import {verifyFundedDarwinCompilerMountV1} from "../../🔗️mount/✅️funded.ts";
import {requireDarwinRustBirthAuthorityV1} from "../🎟️authority.ts";
import {stageFundedDarwinRustCompilerSubstrateBirthV1} from "../🟦️.ts";
import {createFundedDarwinCompilerBirthPortV1} from "../🎛️owner.ts";
import {DARWIN_RUST_SUBSTRATE_RECEIPT_V1 as receipt} from "../🧾️receipt/🟦️.ts";

type ChildSetupV1=Readonly<{parent:RepositoryCacheStoreV1;invocation:ScriptInvocation;control:ResourceLeaseControl;childKey:string;filesystemBytes:number;commitment:DarwinHostCommitmentV1}>;

/** 🔗️ Joins parent funding, the original Rust writer and the physically verified mounted child under one setup scope. */
export async function withFundedDarwinCompilerChildSetupV1<T>(input:ChildSetupV1,body:(mounted:NativeImageStorageV1,reservation:NativeStorageReservationV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const {parent,invocation,control,filesystemBytes,childKey,commitment}=input;
 const workspace=requireDarwinRustBirthAuthorityV1(invocation,control);
 requireRepositoryCacheStoreV1(parent,workspace,"darwinCompilerParent");
 if(!Number.isSafeInteger(filesystemBytes)||filesystemBytes<=0||filesystemBytes%protocol.allocationUnitBytes!==0)throw Error("Exact Darwin compiler child filesystem required");
 const parentDirectory=repositoryPartitionBaseDirectoryV1(workspace,"darwinCompilerParent"),directory=nativeStorageSiblingDirectoryV1(parentDirectory,childKey);
 const maximumPhysicalBytes=filesystemBytes+protocol.allocationUnitBytes;
 requireDarwinHostCommitmentV1(commitment,directory,maximumPhysicalBytes,control);
 const leaseDirectory=repositoryLeaseDirectoryV1(workspace),resource=protocol.resourcePrefix+repositoryPartitionBaseDirectoryV1(workspace,protocol.partition);
 const started=performance.now(),progress=(stage:string)=>control.publish({resource:"compiler-child:"+stage,mode:"exclusive",elapsedMs:performance.now()-started});
 await progress("writer-wait");
 const lease=await acquireQueuedResourceLease({directory:leaseDirectory,resource,mode:"exclusive",owner:randomBytes(16).toString("hex"),control,signal:control.signal});
 try{
  await progress("funding");
  const rustWriter=captureResourceLeaseWriterProofV1(lease,leaseDirectory,resource,control);
  const policy=readNativeStorageReservationPolicyV1(parent.storage,parent.control);
  let staged:Awaited<ReturnType<typeof stageFundedDarwinRustCompilerSubstrateBirthV1>>|undefined;
  const opening={directory,leaseDirectory,filesystemBytes,maximumPhysicalBytes,control};
  return await withRepositoryCacheStoreFundedChildStorageV1(parent,opening,{owner:receipt.owner,metadataBytes:receipt.metadataBytes,policySha256:receipt.policySha256,policy,invocation},async (mounted,reservation,actual)=>{
   await progress("binding");
   await bindDarwinHostCommitmentV1(commitment,mounted,{...opening,control:actual});
   return body(mounted,reservation,actual);
  },{
   stage:async authority=>{
    await progress("staging");
    requireDarwinHostCommitmentV1(commitment,directory,maximumPhysicalBytes,authority.control);
    authority.check();
    staged=await stageFundedDarwinRustCompilerSubstrateBirthV1(invocation,authority.control,rustWriter,authority.reservation,authority.issuance,authority.writer,createFundedDarwinCompilerBirthPortV1(commitment,authority.check));
    authority.check();
    return {receiptSha256:staged.observation.receiptSha256};
   },
   verifyMounted:async authority=>{
    await progress("verifying");
    requireDarwinHostCommitmentV1(commitment,directory,maximumPhysicalBytes,authority.control);
    if(!staged||authority.observation.receiptSha256!==staged.observation.receiptSha256||authority.observation.backingIdentity!==staged.observation.backingIdentity)throw Error("Original staged Darwin compiler backing required");
    authority.check();
    const verified=await verifyFundedDarwinCompilerMountV1(invocation,authority.control,rustWriter,authority.reservation,authority.issuance,authority.writer,staged.staged.intent);
    if(verified.image!==authority.observation.image||verified.mountPoint!==authority.observation.root||verified.volumeDevice!==authority.observation.device)throw Error("Native and compiler mount witnesses disagree");
    authority.check();
   }
  });
 }finally{lease.release();}
}
