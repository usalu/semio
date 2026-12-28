import {GRPC_CODES_V1} from "../../📡️wire/🚪️grpc/🟦️.ts";
import {RemoteExecutionContentErrorV1} from "../../🗄️content/🟦️.ts";
import {decodeProtobufV1,encodeProtobufV1,REAPI_V1} from "../../📡️wire/📦️protobuf/🟦️.ts";
import type {OffloadDigestV1} from "../📜️action/🟦️.ts";
import type {OffloadReasonV1} from "../📐️policy/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

/** 🩺️ The prefix with which a worker authors the refusal of an action by its own policy: the protocol's marker for the one `FAILED_PRECONDITION` that no other machine will answer differently. The worker writes it and the client reads it from this one definition. */
export const OFFLOAD_REFUSAL_PREFIX_V1="Action refused by the worker policy";

/** 🩺️ The prefix of the status that names a blob the store lacks (`FAILED_PRECONDITION`, REAPI `MISSING`): the scheduler and the worker write it, the client reads it from this one definition. */
export const OFFLOAD_MISSING_PREFIX_V1="Missing blob ";

/** 🩺️ The message of the status with which the scheduler pushes back when every preparation slot is taken (`RESOURCE_EXHAUSTED`): a moment of back pressure that the requester waits out and submits again, never a reason to compile on its own machine. The scheduler writes it and the client reads it from this one definition. */
export const OFFLOAD_PREPARATION_FULL_V1="Execution preparation is full";

/** 🩺️ The blobs a status names as missing: every `MISSING` violation of its `PreconditionFailure` detail (`blobs/<hash>/<size>`), else the one blob of the message. Empty when the status names none. */
export function offloadMissingBlobsV1(status:Readonly<{message?:unknown;details?:unknown}>):readonly OffloadDigestV1[]{
 const found=new Map<string,OffloadDigestV1>(),add=(hash:string,size:string):void=>{found.set(hash,{hash,size_bytes:Number(size)});};
 for(const detail of Array.isArray(status.details)?status.details as {type_url?:string;value?:Uint8Array}[]:[]){
  if(detail.type_url?.endsWith(REAPI_V1.preconditionFailure)!==true||detail.value===undefined)continue;
  try{for(const row of decodeProtobufV1(REAPI_V1.preconditionFailure,detail.value).violations as {type:string;subject:string}[]){const parts=/^blobs\/([0-9a-f]{64})\/([0-9]{1,15})$/u.exec(row.subject);if(row.type==="MISSING"&&parts!==null)add(parts[1]!,parts[2]!);}}catch{}
 }
 const text=new RegExp("^"+OFFLOAD_MISSING_PREFIX_V1+"([0-9a-f]{64})/([0-9]{1,15})","u").exec(String(status.message??""));
 if(found.size===0&&text!==null)add(text[1]!,text[2]!);
 return [...found.values()];
}

const PREPARATION_V1=schema.definitions.SchedulerPreparation.const,PREPARATION_TYPE_V1="type.googleapis.com/"+REAPI_V1.errorInfo;

/** 🧭 The known failing phase of an action the execution service received. */
export type OffloadFailurePhaseV1="scheduler-preparation";

/** 🗓️ Reports a scheduler-owned fault raised before the action entered the queue. */
export function schedulerPreparationFailureV1(error:unknown):Readonly<{phase:OffloadFailurePhaseV1;message:string}>{
 return {phase:"scheduler-preparation",message:PREPARATION_V1.messagePrefix+(error instanceof Error?error.message:String(error))};
}

/** 📤 Encodes the closed scheduler phase as a standard status detail. */
export function schedulerPreparationDetailV1(phase:OffloadFailurePhaseV1):Readonly<{type_url:string;value:Uint8Array<ArrayBuffer>}>{
 if(phase!==PREPARATION_V1.phase)throw refuseBuildV1("invalid","remote-execution.unknown-execution-failure-phase");
 return {type_url:PREPARATION_TYPE_V1,value:encodeProtobufV1(REAPI_V1.errorInfo,{reason:PREPARATION_V1.reason,domain:PREPARATION_V1.domain})};
}

/** 📥 Reads an explicitly attributed scheduler phase from an unavailable execution status. */
export function offloadPreparationOfStatusV1(status:Readonly<{code:number;message?:string;details?:unknown}>):Readonly<{phase:OffloadFailurePhaseV1;detail:string}>|undefined{
 if(status.code!==GRPC_CODES_V1.UNAVAILABLE||!Array.isArray(status.details))return undefined;
 for(const detail of status.details){
  if(detail?.type_url!==PREPARATION_TYPE_V1||!(detail.value instanceof Uint8Array))continue;
  try{
   const marker=decodeProtobufV1(REAPI_V1.errorInfo,detail.value);
   if(marker.domain!==PREPARATION_V1.domain||marker.reason!==PREPARATION_V1.reason)continue;
   const message=status.message??"";
   return {phase:"scheduler-preparation",detail:message.startsWith(PREPARATION_V1.messagePrefix)?message.slice(PREPARATION_V1.messagePrefix.length):message};
  }catch{}
 }
 return undefined;
}

const CARRIER_V1=schema.definitions.SchedulingRefusalCarrier.const,SHAPE_V1=schema.definitions.SchedulingRefusal.properties;

/** 🎫️ Why an action was not taken, as the side that decided it states it (`SchedulingRefusal`).
 * @see ./🧬️schema/🔣️.json */
export type SchedulingRefusalV1=Readonly<{stage:"excluded"|"refused";predicate:string;momentary:boolean;worker?:string;measured?:number;needed?:number;said?:string}>;

/** ✂️ A text bounded for display: at most `maximumCharacters`, the cut marked with `…`. */
export function offloadShownV1(text:string,maximumCharacters:number):string{return text.length<=maximumCharacters?text:text.slice(0,maximumCharacters-1).trimEnd()+"…";}

/** 📨️ Encodes the reason of a scheduling refusal as a standard status detail.
 * @see ./🧬️schema/🔣️.json `SchedulingRefusalCarrier` */
export function schedulingRefusalDetailV1(refusal:SchedulingRefusalV1):Readonly<{type_url:string;value:Uint8Array<ArrayBuffer>}>{
 const metadata=Object.entries(refusal).flatMap(([key,value])=>value===undefined?[]:[{key,value:String(value)}]);
 return {type_url:PREPARATION_TYPE_V1,value:encodeProtobufV1(REAPI_V1.errorInfo,{reason:CARRIER_V1.reason,domain:CARRIER_V1.domain,metadata})};
}

/** 📬️ Reads the reason of a scheduling refusal from the details of a status, never from its message; `undefined` when the status states none or states one outside the schema. */
export function offloadRefusalOfStatusV1(status:Readonly<{details?:unknown}>):SchedulingRefusalV1|undefined{
 for(const detail of Array.isArray(status.details)?status.details as {type_url?:string;value?:unknown}[]:[]){
  if(detail?.type_url!==PREPARATION_TYPE_V1||!(detail.value instanceof Uint8Array))continue;
  try{
   const info=decodeProtobufV1(REAPI_V1.errorInfo,detail.value);
   if(info.domain!==CARRIER_V1.domain||info.reason!==CARRIER_V1.reason)continue;
   const found=new Map((info.metadata as {key:string;value:string}[]).map(row=>[row.key,row.value])),stage=found.get("stage"),predicate=found.get("predicate"),momentary=found.get("momentary"),worker=found.get("worker"),said=found.get("said");
   if(!(SHAPE_V1.stage.enum as readonly string[]).includes(stage??"")||!(SHAPE_V1.predicate.enum as readonly string[]).includes(predicate??"")||momentary!=="true"&&momentary!=="false")return undefined;
   const amounts:{measured?:number;needed?:number}={};
   for(const key of ["measured","needed"] as const){const text=found.get(key);if(text!==undefined&&/^\d{1,15}$/u.test(text))amounts[key]=Number(text);}
   return {stage:stage as SchedulingRefusalV1["stage"],predicate:predicate!,momentary:momentary==="true",...worker!==undefined&&new RegExp(SHAPE_V1.worker.pattern,"u").test(worker)?{worker}:{},...amounts,...said===undefined||said===""?{}:{said:offloadShownV1(said,SHAPE_V1.said.maxLength)}};
  }catch{}
 }
 return undefined;
}

/** 🩺️ What a non-OK status of the execution service means for the requester: the reason the unit compiles here and whether the same action may be submitted again (only a lost transport). Classified by the gRPC code, never by compiler text. */
export function classifyOffloadStatusV1(status:Readonly<{code:number;message?:string}>):Readonly<{reason:OffloadReasonV1;transient:boolean}>{
 if(status.code===GRPC_CODES_V1.RESOURCE_EXHAUSTED)return {reason:"no-idle-machine",transient:false};
 if(status.code===GRPC_CODES_V1.FAILED_PRECONDITION)return {reason:(status.message??"").startsWith(OFFLOAD_REFUSAL_PREFIX_V1)?"worker-policy":(status.message??"").startsWith(OFFLOAD_MISSING_PREFIX_V1)?"incomplete-inputs":"no-idle-machine",transient:false};
 return {reason:"infrastructure",transient:status.code===GRPC_CODES_V1.UNAVAILABLE};
}

/** 🔐️ The reason a failed offload step falls back: a content store that answers 401 or 403 (typed `status`, never message text) refuses this machine's credential, which no pause repairs, so it is `no-credential` and the unit compiles here at once; any other failure is `infrastructure` and may be offered again inside the claim window. */
export function offloadReasonOfErrorV1(error:unknown):OffloadReasonV1{
 return error instanceof RemoteExecutionContentErrorV1&&(error.status===401||error.status===403)?"no-credential":"infrastructure";
}

const FAILURE_V1=schema.definitions.Failure.const,INCOMPLETE_INPUT_CODES=new Set<string>(FAILURE_V1.codes),CLASSES_V1=FAILURE_V1.classes.map(row=>({name:row.name,codes:new Set<string>(row.codes),patterns:row.patterns.map(pattern=>new RegExp(pattern,"u"))}));

/** 🩺️ What a non-zero compiler exit means for the requester: `compile-result` (ordinary diagnostics about the crate's own code: the build's verdict, handed over byte for byte and never compiled twice), `incomplete-inputs` (a diagnostic code that names a missing input), `environmental` (the failure looks like something the other machine lacked: no error diagnostic at all, a missing-crate or unreadable-file error, a linker error, a crash, a full disk; `class` names it, see `./🧬️schema/🔣️.json`) or `infrastructure` (the shell could not run the compiler, exit 126 or 127, or the compiler was killed: exit above 128 or negative). Only environmental and incomplete failures are compiled once more here. */
export function classifyOffloadExitV1(input:Readonly<{exitCode:number;stderr:string}>):Readonly<{kind:"compile-result"|"incomplete-inputs"|"infrastructure"}|{kind:"environmental";class:string}>{
 if(FAILURE_V1.notRunnable.includes(input.exitCode)||input.exitCode>FAILURE_V1.signalAbove||input.exitCode<0)return {kind:"infrastructure"};
 const codes:string[]=[];let diagnosed=false;
 for(const line of input.stderr.split("\n")){
  if(!line.startsWith("{"))continue;
  try{const row=JSON.parse(line) as {level?:unknown;code?:{code?:unknown}|null};if(typeof row.level==="string"&&row.level.startsWith("error"))diagnosed=true;const code=row.code?.code;if(typeof code==="string")codes.push(code);}catch{}
 }
 if(codes.some(code=>INCOMPLETE_INPUT_CODES.has(code)))return {kind:"incomplete-inputs"};
 for(const row of CLASSES_V1)if(codes.some(code=>row.codes.has(code))||row.patterns.some(pattern=>pattern.test(input.stderr)))return {kind:"environmental",class:row.name};
 return diagnosed?{kind:"compile-result"}:{kind:"environmental",class:FAILURE_V1.noDiagnostic};
}

/** 🩺️ What a compiler said when an input of the action was missing, for the event that explains the fall-back: the `message` of the first structured diagnostic (with the first source file it names), else its first line; at most `headCharacters`. */
export function offloadIncompleteDetailV1(stderr:string):string{
 for(const line of stderr.split("\n")){
  if(!line.startsWith("{"))continue;
  try{const row=JSON.parse(line) as {message?:unknown;spans?:{file_name?:unknown}[]};if(typeof row.message==="string"){const file=row.spans?.find(span=>typeof span.file_name==="string")?.file_name;return(row.message+(typeof file==="string"?` (${file})`:"")).slice(0,240);}}catch{}
 }
 return(stderr.split("\n")[0]??"").slice(0,240);
}

const RETRY_V1=FAILURE_V1.retry;

/** 🩺️ Why an infrastructure failure happened: `worker-killed` (the compiler was killed from outside: warden or kernel, exit 137 or -9, 143 or -15), `worker-restart` (the worker or the scheduler lost the operation: it was restarted, replaced or fell silent), `not-runnable` (the shell of the worker could not run the compiler: exit 126 or 127) or `other` (a cause that is the unit's own or unknown). */
export type OffloadInfrastructureCauseV1="worker-killed"|"worker-restart"|"not-runnable"|"other";

/** 🩺️ What the requester does about it: `retry-elsewhere` (offer the unit to another worker), `mark-unhealthy` (the same, and remember the worker as unhealthy) or `local` (compile the unit here). */
export type OffloadInfrastructureActionV1="retry-elsewhere"|"mark-unhealthy"|"local";

/** 🩺️ Classifies an infrastructure failure by its cause, never by compiler text: the exit status of the remote compiler when it ran, else the scheduler's own words for a lost operation (`lostDetails`). */
export function classifyOffloadInfrastructureV1(input:Readonly<{exitCode?:number;detail?:string}>):Readonly<{cause:OffloadInfrastructureCauseV1;action:OffloadInfrastructureActionV1}>{
 if(input.exitCode!==undefined){
  if(FAILURE_V1.notRunnable.includes(input.exitCode))return {cause:"not-runnable",action:"mark-unhealthy"};
  if(RETRY_V1.killedExits.includes(input.exitCode))return {cause:"worker-killed",action:"retry-elsewhere"};
  return {cause:"other",action:"local"};
 }
 const detail=input.detail??"";
 return RETRY_V1.lostDetails.some(prefix=>detail===prefix||detail.startsWith(prefix+" "))?{cause:"worker-restart",action:"retry-elsewhere"}:{cause:"other",action:"local"};
}

/** 📌️ Whether a unit that failed on its pinned machine for this reason may be offered to any eligible worker instead of compiling here: the pinned machine's own state (no room, none compatible, the queue, infrastructure, an environmental failure) says nothing about the others; a refusal by policy, missing inputs, a path-dependent output or a missing credential would be the same everywhere. */
export const offloadPinRelocatableV1=(reason:OffloadReasonV1):boolean=>RETRY_V1.relocatable.includes(reason);

/** 🔁️ The numbers of the retry: how many rounds one unit gets in all (the first and the retries) and how long a worker stays unhealthy. */
export const OFFLOAD_RETRY_V1=Object.freeze({maximumRounds:RETRY_V1.maximumRounds,unhealthyMilliseconds:RETRY_V1.unhealthyMilliseconds});
