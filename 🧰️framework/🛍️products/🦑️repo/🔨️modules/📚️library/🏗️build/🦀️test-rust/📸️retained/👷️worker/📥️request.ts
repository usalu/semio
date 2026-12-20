import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {verifyFleetDocumentV1,type FleetRegistryV1} from "../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import type {CheckoutExecutionPlatformV1,CheckoutTestCutV1} from "../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import {readRetainedRustSelectorV1,type RetainedRustSelectorV1} from "../🟦️.ts";

export const RETAINED_RUST_WORKER_SUBMISSION_MAXIMUM_V1=64*1024;
export const RETAINED_RUST_WORKER_REQUEST_LABEL_V1="retained-rust-worker-request-v1";

export type RetainedRustWorkerRequestV1=Readonly<{
 version:1;kind:"retained-rust-worker";submitter:string;worker:string;nonce:string;issuedAtMs:number;expiresAtMs:number;budgetSeconds:number;
 platform:CheckoutExecutionPlatformV1;language:"en"|"de";compilerGeneration:string;implementationDigest:string;cut:CheckoutTestCutV1;selector:RetainedRustSelectorV1;
}>;

/** 🖥️ Names the supported native worker platform without accepting transported host flags. */
export function retainedRustNativePlatformV1():CheckoutExecutionPlatformV1{
 const {platform,arch}=process;
 if((platform!=="darwin"&&platform!=="linux"&&platform!=="win32")||(arch!=="arm64"&&arch!=="x64"))throw Error("Supported retained Rust worker platform required");
 return `${platform}-${arch}`;
}

export function retainedRustSelectorMaterialV1(selector:RetainedRustSelectorV1):string{
 return JSON.stringify([selector.digest,selector.manifest,selector.package,selector.target.kind,selector.target.kind==="test"?selector.target.name:null,selector.filter]);
}

/** 📃️ Canonicalizes a closed named-worker request for the fleet submit document role. */
export function retainedRustWorkerRequestTextV1(request:RetainedRustWorkerRequestV1):string{
 if(validateJsonSchemaSubset(schema.definitions.RetainedWorkerRequest,request,schema).length||
  Object.keys(request.cut).some(origin=>!/^[A-Za-z0-9][A-Za-z0-9._-]{0,63}(?![\s\S])/u.test(origin)))throw Error("Closed retained Rust worker request required");
 const {version,kind,submitter,worker,nonce,issuedAtMs,expiresAtMs,budgetSeconds,platform,language,compilerGeneration,implementationDigest,cut,selector}=request;
 return JSON.stringify([version,kind,submitter,worker,nonce,issuedAtMs,expiresAtMs,budgetSeconds,platform,language,compilerGeneration,implementationDigest,
  Object.keys(cut).sort().map(origin=>[origin,cut[origin]!.segment,cut[origin]!.bytes]),retainedRustSelectorMaterialV1(selector)]);
}

/** 🪪️ Checks a submitter’s signature and freezes the exact request before handing it to the worker. */
export async function readSignedRetainedRustWorkerRequestV1(value:unknown,expect:Readonly<{worker:string;platform:CheckoutExecutionPlatformV1;now:number;maximumMilliseconds:number}>,registry:FleetRegistryV1):Promise<RetainedRustWorkerRequestV1>{
 if(validateJsonSchemaSubset(schema.definitions.RetainedWorkerSubmission,value,schema).length)throw Error("Closed signed retained Rust worker submission required");
 const {request:row,signature}=value as {request:RetainedRustWorkerRequestV1;signature:string};
 const request=Object.freeze({...row,selector:readRetainedRustSelectorV1(row.selector),
  cut:Object.freeze(Object.fromEntries(Object.entries(row.cut).map(([origin,point])=>[origin,Object.freeze({...point})])))});
 const text=retainedRustWorkerRequestTextV1(request),lifetime=request.expiresAtMs-request.issuedAtMs;
 if(request.worker!==expect.worker||request.platform!==expect.platform||!Number.isSafeInteger(expect.now)||
  request.issuedAtMs>expect.now||request.expiresAtMs<=expect.now||lifetime>expect.maximumMilliseconds||request.budgetSeconds*1000>expect.maximumMilliseconds)throw Error("Current named retained Rust worker request required");
 if(!await verifyFleetDocumentV1(registry,request.submitter,"submit",RETAINED_RUST_WORKER_REQUEST_LABEL_V1,text,signature))throw Error("Authenticated retained Rust submitter required");
 return request;
}
