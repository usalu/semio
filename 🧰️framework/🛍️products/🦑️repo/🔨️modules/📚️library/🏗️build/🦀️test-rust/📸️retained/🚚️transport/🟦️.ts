import policy from "./🔣️.json" with {type:"json"};
import {OFFLOAD_POLICY_V1} from "../../../🌐️remote-execution/🚀️offload/📐️policy/🟦️.ts";
import {checkoutExecutionHostV1,type CheckoutExecutionPlatformV1} from "../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import type {RemoteExecutionPropertyV1} from "../../../🌐️remote-execution/🟦️.ts";
import type {OffloadActionSpecV1} from "../../../🌐️remote-execution/🚀️offload/📜️action/🟦️.ts";
import estimate from "../../🔣️.json" with {type:"json"};
import {RETAINED_RUST_WORKER_SUBMISSION_MAXIMUM_V1,retainedRustWorkerRequestTextV1,type RetainedRustWorkerRequestV1} from "../👷️worker/📥️request.ts";

export const RETAINED_RUST_TRANSPORT_POLICY_V1=Object.freeze({...policy});
export const RETAINED_RUST_TRANSPORT_MEMORY_V1=estimate.estimate.limitMegabytes;

export function retainedRustProgramIsV1(program:unknown):boolean{
 return program===policy.program;
}

export function retainedRustCapabilityRequestedV1(properties:readonly RemoteExecutionPropertyV1[]):boolean{
 return properties.some(row=>row.name===policy.property);
}

type Command=Readonly<{arguments:readonly unknown[];environment_variables:readonly unknown[];output_files:readonly unknown[];output_directories:readonly unknown[];output_paths:readonly unknown[];working_directory:string}>;
type File=Readonly<{name:string;digest?:{hash:string;size_bytes:number};is_executable?:boolean}>;
type Directory=Readonly<{files:readonly File[];directories:readonly unknown[];symlinks:readonly unknown[]}>;

/** 🔒️ Admits only the dedicated non-cacheable action with its fixed program and worker pin. */
export function retainedRustActionTargetV1(command:Command,properties:readonly RemoteExecutionPropertyV1[],noCache:unknown):Readonly<{worker:string;submitter:string}>|undefined{
 const markers=properties.filter(row=>row.name===policy.property),targets=properties.filter(row=>row.name===OFFLOAD_POLICY_V1.property.pin),origins=properties.filter(row=>row.name===OFFLOAD_POLICY_V1.property.origin);
 if(noCache!==true||markers.length!==1||markers[0]!.value!==policy.value||targets.length!==1||origins.length!==1||!/^[A-Za-z0-9][A-Za-z0-9._-]{0,63}(?![\s\S])/u.test(origins[0]!.value)||
  !/^[A-Za-z0-9][A-Za-z0-9._-]{0,63}(?![\s\S])/u.test(targets[0]!.value)||command.arguments.length!==1||
  !retainedRustProgramIsV1(command.arguments[0])||command.working_directory!==""||command.environment_variables.length!==0||
  command.output_files.length!==0||command.output_directories.length!==0||command.output_paths.length!==0)return undefined;
 return {worker:targets[0]!.value,submitter:origins[0]!.value};
}

/** 📦️ Refuses trees other than the one bounded, nonexecutable signed submission. */
export function retainedRustActionInputV1(value:unknown):boolean{
 const directory=value as Partial<Directory>|null;
 if(!Array.isArray(directory?.files)||!Array.isArray(directory.directories)||!Array.isArray(directory.symlinks))return false;
 const file=directory.files[0],digest=file?.digest;
 return directory.files.length===1&&directory.directories.length===0&&directory.symlinks.length===0&&file?.name===policy.requestFile&&
  file.is_executable!==true&&!!digest&&Number.isSafeInteger(digest.size_bytes)&&digest.size_bytes>0&&
  digest.size_bytes<=RETAINED_RUST_WORKER_SUBMISSION_MAXIMUM_V1&&/^[a-f0-9]{64}(?![\s\S])/u.test(digest.hash);
}

/** 🚚️ Declares one scheduler action for the already signed retained Rust submission. */
export function retainedRustActionSpecV1(request:RetainedRustWorkerRequestV1,submissionFile:string):Readonly<{spec:OffloadActionSpecV1;platform:readonly RemoteExecutionPropertyV1[]}>{
 retainedRustWorkerRequestTextV1(request);
 const p=OFFLOAD_POLICY_V1.property,platform=[...checkoutExecutionHostV1(request.platform as CheckoutExecutionPlatformV1),
  {name:p.offload,value:p.queueValue},{name:p.pin,value:request.worker},{name:p.origin,value:request.submitter},
  {name:p.peak,value:String(RETAINED_RUST_TRANSPORT_MEMORY_V1)},{name:policy.property,value:policy.value}];
 return {spec:{files:new Map([[policy.requestFile,submissionFile]]),arguments:[policy.program],environment:[],outputPaths:[],seconds:request.budgetSeconds,noCache:true},platform};
}
