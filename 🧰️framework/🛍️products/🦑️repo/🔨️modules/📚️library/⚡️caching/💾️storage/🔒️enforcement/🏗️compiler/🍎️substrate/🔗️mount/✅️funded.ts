import {requireFundedDarwinCompilerGeometryV1} from "../📍️layout/🟦️.ts";
import {projectFundedDarwinCompilerPlacementV1} from "../📍️layout/🪙️funded.ts";
import {join} from "node:path";
import {requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1,readIssuedScriptProcessEnvelopeV1,type ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,requireResourceLeaseWriterProofV1,resourceLeasePathV1,type ResourceLeaseControl,type ResourceLeaseWriterProofV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {readNativeStorageReservationPolicyV1,withNativeStorageReadCustodyV1,type NativeStorageReservationV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {probeNativeDirectoryCaseSensitivityV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {repositoryStrictStorageV1} from "../../../🟦️.ts";
import {readPartitionReceiptBytesV1} from "../../../📦️budget/📌️receipt/🟦️.ts";
import {DARWIN_RUST_COMPILER_SUBSTRATE_V1 as purpose} from "../🟦️.ts";
import {captureFundedDarwinSubstrateReceiptV1} from "../🌱️birth/🧾️receipt/🟦️.ts";
import birth from "../🌱️birth/🧬️schema/🔣️.json" with {type:"json"};
import {readDarwinCompilerMountV1,type DarwinCompilerMountObservationV1} from "./🟦️.ts";

/** 🔎️ Observes one funded mounted compiler candidate while its original writers and allocation remain live. */
export async function verifyFundedDarwinCompilerMountV1(invocation:ScriptInvocation,control:ResourceLeaseControl,rustWriter:ResourceLeaseWriterProofV1,reservation:NativeStorageReservationV1,issuance:ResourceLeaseControl,substrateWriter:ResourceLeaseWriterProofV1,intent:string):Promise<DarwinCompilerMountObservationV1>{
 requireIssuedResourceControlInvocationV1(control,invocation);requireIssuedResourceControlRefinementV1(issuance,control);
 if(process.platform!==purpose.platform)throw Error("Original Darwin compiler owner required");
 const authority=readNativeCallerAuthorityV1(readIssuedScriptProcessEnvelopeV1(invocation).capabilities),declaration=repositoryStrictStorageV1(authority.repositoryRoot),child=reservation.allocation.child,policy=readNativeStorageReservationPolicyV1(reservation,issuance);
 if(!child||policy.leaseDirectory!==declaration.leaseDirectory)throw Error("Exact dedicated funded compiler placement required");
 const binding=(directory:string)=>{const resource=purpose.resourcePrefix+directory;return{directory:policy.leaseDirectory,resource,path:resourceLeasePathV1(policy.leaseDirectory,resource)};},rustBinding=binding(declaration.directory),substrateBinding=binding(child.directory);
 const check=()=>{checkResourceLeaseControl(control);requireResourceLeaseWriterProofV1(rustWriter,rustBinding,control);requireResourceLeaseWriterProofV1(substrateWriter,substrateBinding,control);};
 check();const {allocation,mountPoint,compilerDirectory}=await projectFundedDarwinCompilerPlacementV1(invocation,reservation,issuance,control,substrateWriter);check();
 const receiptRequest={directory:child.directory,purpose:purpose.purpose,intent},request={version:1 as const,image:join(child.directory,birth.definitions.Protocol.const.backing),mountPoint};
 requireFundedDarwinCompilerGeometryV1(child,declaration,purpose.allocationUnitBytes);
 const original=await captureFundedDarwinSubstrateReceiptV1(reservation,issuance,control,substrateWriter,receiptRequest,"mounted");check();
 if(original.allocation!==allocation)throw Error("Original funded compiler allocation changed");
 const observed=await withNativeStorageReadCustodyV1(reservation,control,2,async recheck=>{
  await recheck();check();const first=await readDarwinCompilerMountV1(request,invocation,control);check();
  if(!probeNativeDirectoryCaseSensitivityV1(request.mountPoint))throw Error("Case-sensitive compiler mount required");
  check();const published=readPartitionReceiptBytesV1(compilerDirectory);
  if(published!=="missing"&&published!==child.maximumPhysicalBytes)throw Error("Exact dedicated funded compiler geometry required");
  const second=await readDarwinCompilerMountV1(request,invocation,control);check();
  if(JSON.stringify(first)!==JSON.stringify(second)||readPartitionReceiptBytesV1(compilerDirectory)!==published)throw Error("Funded compiler mount changed during case verification");
  await recheck();check();return second;
 });
 check();const after=await captureFundedDarwinSubstrateReceiptV1(reservation,issuance,control,substrateWriter,receiptRequest,"mounted");check();
 if(JSON.stringify(original)!==JSON.stringify(after))throw Error("Original funded compiler receipt changed during mount verification");return observed;
}
