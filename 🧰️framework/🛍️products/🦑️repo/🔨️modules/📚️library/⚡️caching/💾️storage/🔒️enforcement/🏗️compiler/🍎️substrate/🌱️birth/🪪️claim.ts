import {join} from "node:path";
import {acceptResourceLeaseCleanupV1,captureResourceLeaseWriterProofV1,checkResourceLeaseControl,requireAcceptedResourceLeaseRetainedBodyV1,requireResourceLeaseWriterProofV1,resourceLeasePathV1,type ResourceLease,type ResourceLeaseControl,type ResourceLeaseWriterProofV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {readIssuedScriptProcessEnvelopeV1,requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1,withAcceptedPhysicalCleanupV1,type ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {readNativeStorageReservationPolicyV1,type NativeStorageReservationV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {requireFundedDarwinCompilerGeometryV1} from "../📍️layout/🟦️.ts";
import {projectFundedDarwinCompilerPlacementV1} from "../📍️layout/🪙️funded.ts";
import {captureFundedDarwinSubstrateReceiptV1} from "./🧾️receipt/🟦️.ts";
import {DARWIN_RUST_COMPILER_SUBSTRATE_V1 as purpose} from "../🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {isCompilerLaneDemandV1,isToolsSetupAllV1} from "../../../../../../🏗️build/🧰️tool-setup/🎯️role-scope/🟦️.ts";
import {repositoryStrictStorageV1} from "../../../🟦️.ts";

declare const claimBrand:unique symbol;
/** 🪪️ Retains the exact detached funded candidate under an accepted Native cleanup body. */
export type FundedDarwinStagedNativeClaimV1=Readonly<{readonly [claimBrand]:true}>;
type Facts=Readonly<{allocation:string;image:string;mountPoint:string;compilerDirectory:string;intent:string;backingIdentity:string;receiptSha256:string}>;
type Scope=Readonly<{facts:Facts;check:()=>Promise<void>}>;
const claims=new WeakMap<FundedDarwinStagedNativeClaimV1,Scope>();
function stagedSelection(invocation:ScriptInvocation,control:ResourceLeaseControl,reservation:NativeStorageReservationV1,issuance:ResourceLeaseControl,substrateLease:ResourceLease,leaseControl:ResourceLeaseControl){
 requireIssuedResourceControlInvocationV1(control,invocation);requireIssuedResourceControlInvocationV1(leaseControl,invocation);requireIssuedResourceControlRefinementV1(issuance,control);requireIssuedResourceControlRefinementV1(leaseControl,control);
 const authority=readNativeCallerAuthorityV1(readIssuedScriptProcessEnvelopeV1(invocation).capabilities);if(process.platform!==purpose.platform||authority.role!=="build-orchestration"||!("arguments" in authority.original)||!((words=>isToolsSetupAllV1(words)||isCompilerLaneDemandV1(words))(authority.original.arguments[0]==="repo"?authority.original.arguments.slice(1):authority.original.arguments)))throw Error("Exact Darwin Rust partition setup authority required");
 const child=reservation.allocation.child;if(!child)throw Error("Exact funded compiler child required");const policy=readNativeStorageReservationPolicyV1(reservation,issuance),declaration=repositoryStrictStorageV1(authority.repositoryRoot);
 if(policy.leaseDirectory!==declaration.leaseDirectory)throw Error("Original funded compiler declaration required");
 requireFundedDarwinCompilerGeometryV1(child,declaration,purpose.allocationUnitBytes);
 const resource=purpose.resourcePrefix+child.directory,binding={directory:policy.leaseDirectory,resource,path:resourceLeasePathV1(policy.leaseDirectory,resource)},proof=captureResourceLeaseWriterProofV1(substrateLease,policy.leaseDirectory,resource,leaseControl);requireResourceLeaseWriterProofV1(proof,binding,control);
 const rustResource=purpose.resourcePrefix+declaration.directory;
 const rustBinding={directory:policy.leaseDirectory,resource:rustResource,path:resourceLeasePathV1(policy.leaseDirectory,rustResource)};
 return {child,policy,resource,binding,proof,rustBinding};
}

/** 🚧️ Refuses a new staged image until the exact Native adoption owner exists. */
export async function requireFundedDarwinNativeBirthPreflightV1(invocation:ScriptInvocation,control:ResourceLeaseControl,rustWriter:ResourceLeaseWriterProofV1,reservation:NativeStorageReservationV1,issuance:ResourceLeaseControl,substrateLease:ResourceLease):Promise<void>{
 const {proof,rustBinding}=stagedSelection(invocation,control,reservation,issuance,substrateLease,control);
 await projectFundedDarwinCompilerPlacementV1(invocation,reservation,issuance,control,proof);
 requireResourceLeaseWriterProofV1(rustWriter,rustBinding,control);
 throw Error("Native funded staged adoption backend unavailable");
}

/** 🔎️ Rechecks the live staged receipt, allocation and both original writers. */
export async function requireFundedDarwinStagedNativeClaimV1(claim:FundedDarwinStagedNativeClaimV1):Promise<Facts>{
 const scope=claims.get(claim);if(!scope)throw Error("Live accepted staged Native claim required");await scope.check();if(claims.get(claim)!==scope)throw Error("Retired staged Native claim");return scope.facts;
}

/** 🛟️ Accepts exact cleanup and retains the actual sibling lease before lending a detached funded candidate. */
export async function withFundedDarwinStagedNativeClaimV1<T>(invocation:ScriptInvocation,control:ResourceLeaseControl,rustWriter:ResourceLeaseWriterProofV1,reservation:NativeStorageReservationV1,issuance:ResourceLeaseControl,substrateLease:ResourceLease,leaseControl:ResourceLeaseControl,intent:string,body:(claim:FundedDarwinStagedNativeClaimV1)=>Promise<T>):Promise<T>{
 if(typeof body!=="function"||!/^[a-f0-9]{64}$/u.test(intent))throw Error("Exact staged Native claim request required");const {child,policy,resource,binding,proof,rustBinding}=stagedSelection(invocation,control,reservation,issuance,substrateLease,leaseControl);
 return withAcceptedPhysicalCleanupV1(control,{version:1,kind:"native-image",resource,reserveMilliseconds:10000},async(enrollment,actual)=>{
  const loan=acceptResourceLeaseCleanupV1(substrateLease,policy.leaseDirectory,resource,leaseControl,actual,enrollment),placement=await projectFundedDarwinCompilerPlacementV1(invocation,reservation,issuance,actual,proof),request={directory:child.directory,purpose:purpose.purpose,intent};
  const retained=()=>{checkResourceLeaseControl(actual);requireResourceLeaseWriterProofV1(proof,binding,actual);requireResourceLeaseWriterProofV1(rustWriter,rustBinding,actual);requireAcceptedResourceLeaseRetainedBodyV1(loan,enrollment,{directory:policy.leaseDirectory,resource,mode:"exclusive"},actual,actual);};
  retained();const original=await captureFundedDarwinSubstrateReceiptV1(reservation,issuance,actual,proof,request);retained();
  if(original.allocation!==placement.allocation)throw Error("Original staged Native allocation changed");
  const facts=Object.freeze({allocation:placement.allocation,image:join(child.directory,"fixed.dmg"),mountPoint:placement.mountPoint,compilerDirectory:placement.compilerDirectory,intent,backingIdentity:original.backingIdentity,receiptSha256:original.receiptSha256});
  const claim=Object.freeze({}) as FundedDarwinStagedNativeClaimV1,scope:Scope={facts,check:async()=>{retained();const current=await captureFundedDarwinSubstrateReceiptV1(reservation,issuance,actual,proof,request);retained();if(JSON.stringify(current)!==JSON.stringify(original))throw Error("Original staged Native receipt changed");}};claims.set(claim,scope);
  try{const result=await body(claim);await requireFundedDarwinStagedNativeClaimV1(claim);return result;}finally{claims.delete(claim);}
 });
}
