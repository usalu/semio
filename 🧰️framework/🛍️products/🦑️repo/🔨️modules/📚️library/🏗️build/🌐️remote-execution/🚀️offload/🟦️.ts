import {fleetStoreRefusalV1,fleetStoreRefusedV1,rememberFleetStoreRefusalV1} from "./🈵️store-refusal/🟦️.ts";
import {appendFileSync,mkdirSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {createHash,randomBytes} from "node:crypto";
import {dirname,join,resolve} from "node:path";
import {fleetCacheRootV1,refreshFleetCacheFactsV1,remoteCacheFetchV1,resolveRemoteCacheV1} from "../../🌐️remote-cache/🛰️fleet/🟦️.ts";
import {isSealedFetchFailureV1,sealedFetchFailureOfV1,type SealedFetchFailureV1} from "../../🌐️remote-cache/🔐️sealed/🟦️.ts";
import {fleetHeadersV1,loadFleetSignerV1} from "../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {httpRemoteExecutionContentV1,outageTolerantRemoteExecutionContentV1,type RemoteExecutionContentV1} from "../🗄️content/🟦️.ts";
import {readRemoteExecutionPolicyV1,remoteExecutionHostPropertiesV1,remoteExecutionMatchPropertiesV1,type RemoteExecutionPropertyV1} from "../🟦️.ts";
import {buildOffloadActionV1,offloadPlatformV1,shipOffloadActionV1,parseRustcIdentityV1,type OffloadToolchainV1} from "./📜️action/🟦️.ts";
import {executeOffloadV1,offloadExecuteBudgetMillisecondsV1,readOffloadOutputsV1,runBoundedOffloadPhaseV1,writeOffloadOutputsV1,OffloadOutputCustodyErrorV1,type OffloadOutputsV1,type OffloadStageV1} from "./🔌️client/🟦️.ts";
import {classifyOffloadExitV1,classifyOffloadInfrastructureV1,offloadIncompleteDetailV1,offloadPinRelocatableV1,offloadReasonOfErrorV1,OFFLOAD_RETRY_V1} from "./🩺️failure/🟦️.ts";
import {explainRemoteExecutionEndpointAbsenceV1,resolveRemoteExecutionEndpointV1} from "../🧭️endpoint/🟦️.ts";
import {offloadRealTextV1} from "./🗺️paths/🟦️.ts";
import {availableParallelism,loadavg} from "node:os";
import {OFFLOAD_POLICY_V1,offloadProbeMillisecondsV1,offloadOfferBudgetV1,offloadActionSecondsV1,offloadDeadlineMillisecondsV1,offloadEmitKindsV1,offloadUnitLongDeadlineV1,offloadQueueWaitMillisecondsV1,offloadCrateTypesOfV1,offloadLinksNativelyV1,offloadPeakMegabytesV1,offloadPinV1,offloadTextV1,offloadTextsV1,type OffloadReasonV1} from "./📐️policy/🟦️.ts";
import {remoteExecutionOriginV1} from "../🌡️load/🟦️.ts";
import {ADMISSION_POLICY_V1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";
import {bumpOffloadCountersV1,offloadCountersDirectoryV1} from "./📊️counters/🟦️.ts";
import {announceUnitWaitV1,openWorkerHasRoomV1,unitWaitClockV1,unitWaitForWorkerMillisecondsV1,UNIT_WAIT_NO_ROOM_V1,type UnitWaitClockV1} from "./⏳️unit-wait/🟦️.ts";
import {recordUnitWaitV1} from "./⏳️unit-wait/📒️record/🟦️.ts";
import {countOffloadMemoisedV1,planOffloadMemoisedV1,recallOffloadVerdictV1} from "./🧠️verdicts/🟦️.ts";
import {awaitBeyondHostV1} from "./🚛️beyond-host/🟦️.ts";
export {expectedLocalWaitMillisecondsV1} from "./🚛️beyond-host/🟦️.ts";
import {offloadAtLeastMegabytesV1,offloadTravelPeakV1} from "./⚖️travel-peak/🟦️.ts";
import {writeUnitPeakAtLeastV1} from "./🚦️admission/🟦️.ts";
import {unitNativeFinalCostKeyV1,unitNativeRemoteCostKeyV1,unitPeakKeyV1,unitProfileKeyV1} from "./🪪️profile/🟦️.ts";
import {readRemoteFinalCostV1,recordRemoteFinalCostV1} from "./⏱️remote-cost/🟦️.ts";
import {eligibleFleetWorkersV1,workspaceRootFromV1,fleetQueueV1,fleetWorkersV1,offloadDeclaredThreadsV1,offloadOverheadSampleV1,readOffloadMemoV1,readUnitCostV1,readUnitExpenseV1,readUnitPeakV1,writeOffloadMemoV1,writeOffloadOverheadV1,writeUnitCostV1,writeUnitPeakV1} from "./🚦️admission/🟦️.ts";
import type {FleetQueueWaitV1,FleetWorkerV1} from "./🚦️admission/🟦️.ts";
import {offloadLinkerIdentityV1,offloadSdkIdentityV1,offloadSysrootV1,rustcVersionTextV1} from "./🧰️toolchain/🟦️.ts";
import {COMMAND_POLICY_V1,commandProgramV1,commandTextsV1,commandToolPeakMegabytesV1,commandToolPropertyV1,commandToolSourceV1} from "./🧰️command/📐️policy/🟦️.ts";
import {sleepUnlessAborted,withDeadline} from "../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

export {offloadModeV1,offloadPinV1,offloadSettingV1,offloadTextsV1,OFFLOAD_POLICY_V1} from "./📐️policy/🟦️.ts";
export {localUnitPeakMegabytesV1,localUnitAdmissionV1,sharedUnitAdmissionV1,slotQueueMillisecondsV1,worthARoundTripV1,offloadOverheadSampleV1,readOffloadOverheadV1,writeOffloadOverheadV1,readUnitCostV1,writeUnitCostV1,offloadDeclaredThreadsV1,readUnitPeakV1,readUnitPeaksV1,writeUnitPeakV1,readFamilyPeakV1,readFamilyCostV1,readUnitExpenseV1,awaitFleetFitV1,fleetIdleSlotsV1,fleetIdleMemoV1,offloadFanOutJobsV1,offloadGateV1,finalPreviewMegabytesV1,fleetQueueV1} from "./🚦️admission/🟦️.ts";
export {unitTooSmallToSendV1} from "./⏳️unit-wait/🟦️.ts";
export {countSmallUnitKeptV1} from "./⏳️unit-wait/📒️record/🟦️.ts";
export {beginFleetFirstUnitV1,fleetFirstUnitV1} from "./🥇️fleet-first/🟦️.ts";
export {unitPeakKeyV1,unitProfileArgumentsV1,unitProfileIdentityV1,unitProfileKeyV1} from "./🪪️profile/🟦️.ts";
export {detectWorkerRustcV1} from "./🧰️toolchain/🟦️.ts";
export {COMMAND_POLICY_V1,commandProgramV1,commandToolKeyV1,commandToolPropertyV1} from "./🧰️command/📐️policy/🟦️.ts";

const policy=OFFLOAD_POLICY_V1;
type Environment=Readonly<Record<string,string|undefined>>;
/** 🏁️ How an offload attempt ended: the compiler's answer, or the reason the unit compiles here. */
export type OffloadOutcomeV1=Readonly<{kind:"done";status:number;stdout:string;stderr:string;origin:string;milliseconds:number;cached:boolean}>|Readonly<{kind:"local";reason:OffloadReasonV1;detail:string;memoised?:true;worker?:string;exitCode?:number}>;
/** 🔌️ Seams for tests: the content store and the endpoint a test cluster runs on, a shorter upload time limit, and the execution, the clock, the voice and the workspace of the records of a wait. */
export type OffloadPortsV1=Readonly<{content?:RemoteExecutionContentV1;endpoint?:string;token?:string;instance?:string;cacheEndpoint?:string;uploadMilliseconds?:number;probeMilliseconds?:number;workers?:Readonly<{own:string;workers:readonly FleetWorkerV1[];queueWait?:FleetQueueWaitV1}>;execute?:typeof executeOffloadV1;clock?:UnitWaitClockV1;say?:(line:string)=>void;waits?:string}>;

/** 📒️ Appends one decision to the machine's offload log (`x/offload.jsonl` of the unit cache) and its human progress lines (`x/offload.progress`, English and German). */
export function emitOffloadEventV1(root:string,event:Readonly<{lane?:string;kind:"offload-run"|"offload-declined"|"offload-failed"|"offload-local-fallback"|"offload-reuploaded"|"offload-retried";crate:string;key:string|null;origin?:string;reason?:OffloadReasonV1;detail?:string;milliseconds:number;phaseMilliseconds?:Readonly<{plan:number;upload?:number;execute?:number;download?:number}>;waitedMs?:number;bytesShipped?:number;bytesUploaded?:number;bytesReturned?:number;progress?:string}>):void{
 try{
  const directory=join(root,"x"),{progress,...recorded}=event;mkdirSync(directory,{recursive:true});
  appendFileSync(join(directory,"offload.jsonl"),JSON.stringify({version:1,atMs:Date.now(),pid:process.pid,waitedMs:0,...recorded})+"\n");
  const both=(key:string):string=>(["en","de"] as const).map(language=>offloadTextV1(language,key,{crate:event.crate,reason:offloadTextV1(language,"reason."+event.reason)})).join("\n");
  const text=progress!==undefined?progress:event.kind==="offload-run"?offloadTextsV1("offloaded",{crate:event.crate,origin:event.origin??"",milliseconds:Math.round(event.milliseconds)}):both(event.kind==="offload-declined"?"declined":"fallback");
  appendFileSync(join(directory,"offload.progress"),text+"\n");
 }catch{}
}

/** 📣️ Appends the stage an offloaded unit reached (waiting for a machine, compiling there) to the machine's human progress lines (`x/offload.progress`, English and German). */
export function emitOffloadStageV1(root:string,crate:string,stage:OffloadStageV1):void{
 if(stage!=="QUEUED"&&stage!=="EXECUTING")return;
 try{const directory=join(root,"x");mkdirSync(directory,{recursive:true});appendFileSync(join(directory,"offload.progress"),offloadTextsV1(stage==="QUEUED"?"stage.queued":"stage.executing",{crate})+"\n");}catch{}
}

/** 📣️ Appends one human progress line (already in both languages) to the machine's offload progress file. */
export function emitOffloadProgressV1(root:string,text:string):void{
 try{const directory=join(root,"x");mkdirSync(directory,{recursive:true});appendFileSync(join(directory,"offload.progress"),text+"\n");}catch{}
}

/** 🔁️ Records that blobs the store had lost between the existence check and the fetch were sent again and the same action ran once more (event `offload-reuploaded`, with the English and German progress line): the round, how many blobs the failure named, how many were sent and their bytes. */
function emitOffloadReuploadV1(root:string,lane:string|undefined,crate:string,key:string|null,started:number,row:Readonly<{round:number;named:number;blobs:number;bytes:number}>):void{
 emitOffloadEventV1(root,{...lane?{lane}:{},kind:"offload-reuploaded",crate,key,detail:`round ${row.round}: ${row.named} blobs named missing, ${row.blobs} sent again, ${row.bytes} bytes`,milliseconds:Date.now()-started,bytesUploaded:row.bytes,progress:offloadTextsV1("reuploaded",{crate,round:row.round,blobs:row.blobs,bytes:row.bytes})});
}

/** 🧾️ The bookkeeping of one offload attempt, the same for a rustc unit and a command: the clock, the time marks and byte counts of its phases, the local answer with its reason and the settling of an outcome (event line, progress line, machine counters). `describe` renders the progress line of a kind in both languages; without it the line is the rustc unit's. */
export function offloadRecorderV1(input:Readonly<{root:string;lane?:string;crate:string;key:string|null;environment:Environment;describe?:(kind:"offloaded"|"declined"|"fallback",variables:Readonly<Record<string,string|number>>)=>string;defer?:(given:OffloadOutcomeV1)=>boolean}>){
 const marks:number[]=[],bytes:{shipped?:number;uploaded?:number;returned?:number;worker?:string}={},started=Date.now(),{environment}=input,pin=offloadPinV1(environment),local=(reason:OffloadReasonV1,detail=""):OffloadOutcomeV1=>({kind:"local",reason,detail});
 const pinned=new Set<OffloadReasonV1>(["no-idle-machine","no-compatible-worker","queue-timeout","infrastructure","incomplete-inputs","remote-failed-local-redo","worker-policy","path-dependent-output","unreadable-input","inputs-too-large","no-endpoint","no-credential","toolchain-missing"]);
 const line=(kind:"offloaded"|"declined"|"fallback",variables:Readonly<Record<string,string|number>>):string|undefined=>input.describe?.(kind,variables);
 const settle=(given:OffloadOutcomeV1,origin?:string):OffloadOutcomeV1=>{
  if(given.kind==="local"&&input.defer?.(given)===true)return given;
  const cause=pin!==undefined&&given.kind==="local"&&pinned.has(given.reason)?given.reason:undefined;
  const outcome:OffloadOutcomeV1=cause!==undefined?{kind:"local",reason:"pin-failed",detail:`${pin}: ${given.kind==="local"?given.reason:"done"}${given.kind!=="local"||given.detail===""?"":` ${given.detail}`}`}:given;
  if(outcome.kind==="local"&&outcome.memoised===true){const base=environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT||fleetCacheRootV1(environment);if(base!==undefined)countOffloadMemoisedV1(offloadCountersDirectoryV1(base));return outcome;}
  if(outcome.kind==="local"&&outcome.reason!=="cancelled"&&!(outcome.reason==="no-endpoint"&&pin===undefined)){
   const declined=outcome.reason==="no-idle-machine"||outcome.reason==="no-compatible-worker"||outcome.reason==="queue-timeout"||outcome.reason==="not-portable"||outcome.reason==="unmapped-path"||outcome.reason==="inputs-too-large"||outcome.reason==="no-endpoint"||outcome.reason==="no-credential",reason=offloadTextsV1("reason."+outcome.reason).split("\n")[0]!,progress=line(declined?"declined":"fallback",{crate:input.crate,reason});
   const now=Date.now(),elapsed=(start:number,end=now)=>Math.max(0,end-start);
   const phaseMilliseconds={
    plan:elapsed(started,marks[0]??now),
    ...marks[0]===undefined?{}:{upload:elapsed(marks[0],marks[1]??now)},
    ...marks[1]===undefined?{}:{execute:elapsed(marks[1],marks[2]??now)},
    ...marks[2]===undefined?{}:{download:elapsed(marks[2])}
   };
   emitOffloadEventV1(input.root,{...input.lane?{lane:input.lane}:{},kind:declined?"offload-declined":"offload-local-fallback",crate:input.crate,key:input.key,reason:outcome.reason,detail:outcome.detail.slice(0,200),milliseconds:elapsed(started),phaseMilliseconds,...progress===undefined?{}:{progress}});
  }
  const workspace_=environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT||fleetCacheRootV1(environment);
  if(workspace_!==undefined)bumpOffloadCountersV1(workspace_,outcome.kind==="done"?{out:1}:outcome.reason==="no-idle-machine"||outcome.reason==="no-compatible-worker"||outcome.reason==="queue-timeout"?{refused:1}:outcome.reason==="infrastructure"||outcome.reason==="incomplete-inputs"||outcome.reason==="path-dependent-output"||outcome.reason==="worker-policy"||outcome.reason==="pin-failed"?{fellBack:1}:{},outcome.kind==="local"&&outcome.reason!=="cancelled"?cause??outcome.reason:undefined);
  if(workspace_!==undefined&&outcome.kind==="local"&&((cause??outcome.reason)==="infrastructure"||(cause??outcome.reason)==="queue-timeout")){const innerDetail=given.kind==="local"?given.detail:"",found=/^deadline\b/u.test(innerDetail)?"deadline":innerDetail==="operation lost"?"operation-lost":/^silent\b/u.test(innerDetail)?"silent":innerDetail==="requeue"?"requeue":undefined;if(found!==undefined)bumpOffloadCountersV1(workspace_,{},found);}
  if(outcome.kind==="done"){
   const shown=origin??outcome.origin,progress=line("offloaded",{crate:input.crate,origin:shown,milliseconds:Math.round(outcome.milliseconds)});
   emitOffloadEventV1(input.root,{...input.lane?{lane:input.lane}:{},kind:"offload-run",crate:input.crate,key:input.key,origin:shown,milliseconds:outcome.milliseconds,...bytes.shipped!==undefined?{bytesShipped:bytes.shipped,bytesUploaded:bytes.uploaded??0,bytesReturned:bytes.returned??0}:{},...marks.length>=3?{detail:`plan ${marks[0]!-started} ms, upload ${marks[1]!-marks[0]!} ms, queue and execute ${marks[2]!-marks[1]!} ms, download and write ${Date.now()-marks[2]!} ms${bytes.worker===undefined?"":", "+bytes.worker}`}:{},...progress===undefined?{}:{progress}});
  }
  return outcome;
 };
 return Object.freeze({marks,bytes,started,local,settle});
}

/** 🚫️ Records that a unit never reaches the fleet before an attempt starts (its kind is compiled here, or it is cheaper than a round trip): the counter of its reason and, for a refusal the build's owner may want to see, the `offload-declined` event with its English and German line. Never throws. */
export function declineOffloadV1(root:string,environment:Environment,input:Readonly<{lane?:string;crate:string;key:string|null;reason:OffloadReasonV1;detail?:string;silent?:boolean}>):void{
 const workspace=environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT||fleetCacheRootV1(environment)||workspaceRootFromV1(root);
 if(workspace!==undefined)bumpOffloadCountersV1(workspace,{},input.reason,input.detail);
 if(input.silent!==true)emitOffloadEventV1(root,{...input.lane?{lane:input.lane}:{},kind:"offload-declined",crate:input.crate,key:input.key,reason:input.reason,detail:(input.detail??"").slice(0,200),milliseconds:0});
}

/** 🔗️ What every offload attempt needs before it plans anything: the scheduler endpoint, the cache store with its instance and token, the bearer token of the execution call (`executionToken`: none when the endpoint is the one the fleet facts publish and this machine signs with its own `submit` identity, which the scheduler accepts where an operator token of the cache is refused as `Unauthorized`), and the checkout the machine's facts live in. */
export type OffloadSessionV1=Readonly<{endpoint:string;content:RemoteExecutionContentV1;instance:string;token:string|undefined;executionToken:string|undefined;executionAuth?:"fleet-submit";storeRefused?:()=>void;workspace:string|undefined}>;

type CacheHealthRefusalV1=Readonly<{kind:"connection"|"timeout"}|{kind:"http";status:number;retryAfterSeconds?:number;sealedFailure?:SealedFetchFailureV1}>;
type SessionRefusalV1=Readonly<{decline:OffloadReasonV1;detail:string;storeFull?:true;health?:CacheHealthRefusalV1}>;

function cacheHealthStatusV1(status:unknown):status is number{
 return typeof status==="number"&&Number.isInteger(status)&&status>=100&&status<=599;
}

function cacheHealthMemoV1(value:unknown):CacheHealthRefusalV1|undefined{
 if(!value||typeof value!=="object"||!("kind" in value))return undefined;
 if(value.kind==="connection"||value.kind==="timeout")return{kind:value.kind};
 if(value.kind==="http"&&"status" in value&&cacheHealthStatusV1(value.status)){
  const retry="retryAfterSeconds" in value&&typeof value.retryAfterSeconds==="number"?value.retryAfterSeconds:undefined;
  const sealedFailure=value.status>=400&&"sealedFailure" in value&&isSealedFetchFailureV1(value.sealedFailure)?value.sealedFailure:undefined;
  return{kind:"http",status:value.status,...retry!==undefined&&Number.isInteger(retry)&&retry>=1&&retry*1000<=policy.limits.contentRetryAfterCapMilliseconds?{retryAfterSeconds:retry}:{},...sealedFailure===undefined?{}:{sealedFailure}};
 }
 return undefined;
}

/** 💬️ Renders only the bounded status number or the kind of failed health exchange. */
export function cacheHealthTextV1(language:"en"|"de",refusal:CacheHealthRefusalV1):string{
 const status=offloadTextV1(language,"cache-health."+refusal.kind,refusal.kind==="http"?{status:refusal.status}:{});
 const text=refusal.kind==="http"&&refusal.sealedFailure!==undefined?status+" ("+offloadTextV1(language,"cache-health.sealed."+refusal.sealedFailure)+")":status;
 return refusal.kind==="http"&&refusal.retryAfterSeconds!==undefined?text+"; "+offloadTextV1(language,"cache-health.retry",{seconds:refusal.retryAfterSeconds}):text;
}

/** 🩺️ Probes the physical cache health route without buffering its body; a 503 means the cache answers but is busy, so the probe asks again after the retry-after it names (else `cacheHealthRetryMilliseconds`) until its deadline, and only then reports it. With `retryUnreachable` (the cache answered lately, so a refused or silent connection is a restart in progress and not a dead host) it asks again the same way after a refused connection or a silent one, until the deadline. A request that is silent for `cacheHealthAttemptMilliseconds` gets a second one beside it and stays open, so a cache that answers later than that is still heard; whatever is open ends with the verdict. */
export async function probeCacheHealthV1(endpoint:string,signal:AbortSignal,milliseconds:number,transport:typeof fetch=fetch,options:Readonly<{retryUnreachable?:boolean;retryMilliseconds?:number;attemptMilliseconds?:number}>={}):Promise<"healthy"|"cancelled"|CacheHealthRefusalV1>{
 const deadline=performance.now()+milliseconds;
 let busy:{status:number;retryAfterSeconds?:number;sealedFailure?:SealedFetchFailureV1}|undefined;
 const checked=await runBoundedOffloadPhaseV1(async probe=>{
  const attemptMilliseconds=options.attemptMilliseconds??policy.limits.cacheHealthAttemptMilliseconds,ended=new AbortController(),end=():void=>ended.abort();
  probe.addEventListener("abort",end,{once:true});
  type Attempt={status:number;retryAfterSeconds?:number;sealedFailure?:SealedFetchFailureV1;silent?:true}|undefined;
  const open=new Map<number,Promise<Readonly<{key:number;answer:Attempt}>>>();let asked=0;
  const ask=async():Promise<Attempt>=>{
   try{
    const response=await transport(endpoint.replace(/\/+$/u,"")+"/healthz",{signal:ended.signal});
    void response.body?.cancel().catch(()=>{});
    const raw=response.headers.get("retry-after"),seconds=raw!==null&&/^[0-9]{1,9}$/u.test(raw)?Number(raw):0,sealedFailure=sealedFetchFailureOfV1(response);
    return {status:response.status,...seconds>=1&&seconds*1000<=policy.limits.contentRetryAfterCapMilliseconds?{retryAfterSeconds:seconds}:{},...sealedFailure===undefined?{}:{sealedFailure}};
   }catch{return undefined;}
  };
  const request=async():Promise<Attempt>=>{
   const key=asked++;open.set(key,ask().then(answer=>({key,answer})));
   const patience=new AbortController(),over=sleepUnlessAborted(attemptMilliseconds,AbortSignal.any([probe,patience.signal])).then(()=>undefined);
   try{
    for(;;){
     const first=await Promise.race([over,...open.values()]);
     if(first===undefined)return probe.aborted?undefined:{status:0,silent:true};
     open.delete(first.key);if(first.answer!==undefined||open.size===0)return first.answer;
    }
   }finally{patience.abort();}
  };
  try{
   let last:Attempt=await request();
   for(;;){
    const silent=last?.silent===true;
    if(last!==undefined&&!silent&&last.status===503)busy=last;
    if(!silent&&last?.status!==503&&!(last===undefined&&options.retryUnreachable===true))return last;
    const delay=silent?0:last?.retryAfterSeconds===undefined?options.retryMilliseconds??policy.limits.cacheHealthRetryMilliseconds:last.retryAfterSeconds*1000;
    if(probe.aborted||performance.now()+delay>=deadline)return last;
    await sleepUnlessAborted(delay,probe);
    if(probe.aborted||performance.now()>=deadline)return last;
    last=await request();
   }
  }finally{probe.removeEventListener("abort",end);end();}
 },{cancelled:signal,milliseconds});
 if(signal.aborted||checked.kind==="cancelled")return "cancelled";
 if(checked.kind==="timeout")return busy===undefined?{kind:"timeout"}:{kind:"http",...busy};
 if(checked.value?.silent===true)return busy===undefined?{kind:"timeout"}:{kind:"http",...busy};
 if(checked.value?.status===200)return "healthy";
 return checked.value&&cacheHealthStatusV1(checked.value.status)?{kind:"http",...checked.value}:{kind:"connection"};
}

/** 🔌️ Opens the session of one offload attempt: names the endpoint and the credentials, honours the decline memo of the last seconds and checks that the cache store answers (remembered for 15 seconds). The explicit workspace is a fallback after the environment and is independent of the memo root. A decline is answered as its reason and detail; nothing throws for a missing fleet. */
export async function openOffloadSessionV1(input:Readonly<{root:string;workspace?:string;environment:Environment;ports?:OffloadPortsV1;queue?:boolean;linked?:boolean;signal?:AbortSignal}>):Promise<OffloadSessionV1|SessionRefusalV1>{
 const {environment,ports,signal}=input,workspace=environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT||fleetCacheRootV1(environment)||input.workspace;
 if(signal?.aborted)return{decline:"cancelled",detail:""};
 const resolveEndpoint=()=>ports?.endpoint===undefined?resolveRemoteExecutionEndpointV1({environment,...workspace===undefined?{}:{root:workspace}}):{endpoint:ports.endpoint,endpointFrom:"environment" as const};
 let resolved=resolveEndpoint();
 if(!resolved?.endpoint&&workspace!==undefined){await refreshFleetCacheFactsV1({root:workspace,ttlMilliseconds:5000});resolved=resolveEndpoint();}
 if(signal?.aborted)return{decline:"cancelled",detail:""};
 const endpoint=resolved?.endpoint;
 if(!endpoint)return{decline:"no-endpoint",detail:explainRemoteExecutionEndpointAbsenceV1({environment,...workspace===undefined?{}:{root:workspace}})};
 const readCache=()=>{const cache=ports?.content&&ports.token!==undefined?undefined:resolveRemoteCacheV1(environment,workspace===undefined?{}:{root:workspace});return{cache,token:ports?.token??cache?.token,cacheEndpoint:ports?.cacheEndpoint??cache?.contract.endpoint,instance:ports?.instance??cache?.contract.instance};};
 let {cache,token,cacheEndpoint,instance}=readCache();
 if(!ports?.content&&(!cacheEndpoint||!instance)&&workspace!==undefined){await refreshFleetCacheFactsV1({root:workspace,ttlMilliseconds:5000});({cache,token,cacheEndpoint,instance}=readCache());}
 if(signal?.aborted)return{decline:"cancelled",detail:""};
 if(!ports?.content&&(!cacheEndpoint||!instance))return{decline:"no-endpoint",detail:`cache contract incomplete: endpoint ${cacheEndpoint??"-"}, instance ${instance??"-"}`};
 if(cacheEndpoint!==undefined&&instance!==undefined&&fleetStoreRefusedV1(input.root,cacheEndpoint,instance,policy.limits.storeFullMemoMilliseconds))return{decline:"infrastructure",detail:"Content store answered 507 (memo)",storeFull:true};
 const declined=input.queue===true?undefined:readOffloadMemoV1<{atMs:number;reason?:OffloadReasonV1;detail?:string;health?:unknown;cache?:string}>(input.root,"declined",Date.now(),policy.limits.declineMemoMilliseconds);
 const cacheKey=()=>createHash("sha256").update(cacheEndpoint??"").digest("hex");
 if(declined?.health!==undefined){
  const health=cacheHealthMemoV1(declined.health);
  if(health&&!ports?.content&&declined.cache===cacheKey())return{decline:"infrastructure",detail:"memo "+cacheHealthTextV1("en",health),health};
 }else if(declined&&!(input.linked===true&&(declined.reason==="queue-timeout"||declined.reason==="no-idle-machine"||declined.reason==="worker-policy")))return{decline:declined.reason??"no-idle-machine",detail:`memo${declined.detail?` ${declined.detail}`:""}`};
 const transport=cache===undefined?fetch:remoteCacheFetchV1({...environment,...cache.environment,...workspace===undefined?{}:{SEMIO_WORKSPACE_ROOT:workspace}},{shortLived:true,...workspace===undefined?{}:{root:workspace}});
 if(!ports?.content&&readOffloadMemoV1<{atMs:number;endpoint:string}>(input.root,"reachable",Date.now(),policy.limits.reachableMemoMilliseconds)?.endpoint!==cacheEndpoint){
  const probe=()=>probeCacheHealthV1(cacheEndpoint!,signal??new AbortController().signal,ports?.probeMilliseconds??offloadProbeMillisecondsV1(loadavg()[0]!/Math.max(1,availableParallelism())),cache===undefined?fetch:remoteCacheFetchV1({...environment,...cache.environment,...workspace===undefined?{}:{SEMIO_WORKSPACE_ROOT:workspace}},{retryRefused:false,shortLived:true,maximumResponseBytes:policy.limits.cacheHealthMaximumBytes,...workspace===undefined?{}:{root:workspace}}),{retryUnreachable:readOffloadMemoV1<{atMs:number;endpoint:string}>(input.root,"reachable",Date.now(),policy.limits.cacheRestartKnownMilliseconds)?.endpoint===cacheEndpoint});
  let health=await probe();
  if(typeof health==="object"&&health.kind==="http"&&health.status===401&&workspace!==undefined&&!ports?.content){
   await refreshFleetCacheFactsV1({root:workspace,force:true});({cache,token,cacheEndpoint,instance}=readCache());
   if(cacheEndpoint!==undefined)health=await probe();
  }
  if(health==="cancelled")return{decline:"cancelled",detail:""};
  if(health!=="healthy"){
   const detail=cacheHealthTextV1("en",health);
   writeOffloadMemoV1(input.root,"declined",{atMs:Date.now(),reason:"infrastructure",health,cache:cacheKey()});
   return{decline:"infrastructure",detail,health};
  }
  writeOffloadMemoV1(input.root,"reachable",{atMs:Date.now(),endpoint:cacheEndpoint!});
 }
 const content=ports?.content??httpRemoteExecutionContentV1({endpoint:cacheEndpoint!,onWriteRefused:namespace=>rememberFleetStoreRefusalV1(input.root,cacheEndpoint!,namespace),token,fetch:transport,timeoutSeconds:Math.ceil(policy.timeouts.requestMilliseconds/1000),retries:policy.limits.contentRetries,retryAfterCapMilliseconds:policy.limits.contentRetryAfterCapMilliseconds,retryWindowMilliseconds:policy.limits.contentRetryWindowMilliseconds});
 const signs=ports?.token===undefined&&resolved?.endpointFrom==="fleet-facts"&&workspace!==undefined&&loadFleetSignerV1(workspace,"submit")!==undefined;
 const storeRefused=():void=>{if(cacheEndpoint!==undefined)rememberFleetStoreRefusalV1(input.root,cacheEndpoint,instance!);};
 return{endpoint,content,storeRefused,instance:instance!,token,executionToken:signs?undefined:token,...signs?{executionAuth:"fleet-submit"}:{},workspace};
}

/** ⏳️ The store of an optional upload rides through brief outages but immediately yields a definitive full-store or lasting busy refusal to local compilation. */
const patientUpload=(content:RemoteExecutionContentV1):RemoteExecutionContentV1=>{const outage=readRemoteExecutionPolicyV1().worker.outage;return outageTolerantRemoteExecutionContentV1(content,{...outage,seconds:Math.min(outage.seconds,30),retryStoreFull:false,retryBusy:false});};

/** 🚀️ Hands one rustc unit to another machine. Local first is the caller's rule (it calls this only when the gate offers the unit: in `distribute` mode every unit worth a round trip, in `pin` mode every unit); this builds the hermetic action, retains its job token while it waits, and answers either the compiler's own result translated into the requester's paths (exit status, streams byte for byte, output files written into the real output directory) or the reason the unit compiles here. Never throws: any fault is a reason. The result is NOT stored in the caches here: the caller publishes it like a local compilation, under the unit key it computed, so the entry exists exactly once. */
export async function offloadRustcUnitV1(input:Readonly<{args:readonly string[];environment:Environment;cwd:string;recorded?:readonly string[];root:string;lane?:string;crate:string;key:string;compiler:readonly string[];digest?:(path:string)=>string|null;signal?:AbortSignal;onStage?:(stage:OffloadStageV1)=>void;acceptOutputs?:(names:readonly string[],stdout:string,stderr:string)=>boolean;ports?:OffloadPortsV1;peakMegabytes?:number;queue?:boolean;beyondHost?:Readonly<{report:(text:string)=>void;budget?:boolean;localWaitMilliseconds?:()=>number|undefined|Promise<number|undefined>}>}>):Promise<OffloadOutcomeV1>{
 const beyond=input.beyondHost;
 if(beyond===undefined)return offloadRustcAttemptV1(input);
 return awaitBeyondHostV1<OffloadOutcomeV1>({crate:input.crate,...input.signal?{signal:input.signal}:{},report:beyond.report,...beyond.budget===undefined?{}:{budget:beyond.budget},...beyond.localWaitMilliseconds===undefined?{}:{localWaitMilliseconds:beyond.localWaitMilliseconds},attempt:async remaining=>{
  const own=new AbortController(),forward=()=>own.abort();let unclaimed=false;
  const timer=setTimeout(()=>{unclaimed=true;own.abort();},remaining);
  if(input.signal?.aborted===true)own.abort();else input.signal?.addEventListener("abort",forward,{once:true});
  try{
   const outcome=await offloadRustcAttemptV1({...input,signal:own.signal,queue:true,queueMilliseconds:remaining,onStage:stage=>{if(stage==="EXECUTING")clearTimeout(timer);input.onStage?.(stage);}});
   return unclaimed&&outcome.kind==="local"&&outcome.reason==="cancelled"?{kind:"local" as const,reason:"queue-timeout" as const,detail:"unclaimed"}:outcome;
  }finally{clearTimeout(timer);input.signal?.removeEventListener("abort",forward);}
 },queue:async()=>{const row=await fleetQueueV1(input.environment);return row;}});
}

/** 🩹️ The workers this machine found unhealthy lately (their compiler could not be run: exit 126 or 127), remembered for `unhealthyMilliseconds` so that no unit of this machine is offered to them meanwhile. */
function unhealthyWorkersV1(root:string):readonly string[]{
 try{return Object.keys(readOffloadMemoV1<{atMs:number;workers:Readonly<Record<string,number>>}>(root,"unhealthy",Date.now(),OFFLOAD_RETRY_V1.unhealthyMilliseconds)?.workers??{});}catch{return [];}
}

/** 🩹️ Remembers a worker as unhealthy (its entry lives `unhealthyMilliseconds`, the memo is rewritten with the entries still alive). Never throws. */
export function markOffloadWorkerUnhealthyV1(root:string,worker:string,now:number=Date.now()):void{
 try{
  const before=readOffloadMemoV1<{atMs:number;workers:Readonly<Record<string,number>>}>(root,"unhealthy",now,OFFLOAD_RETRY_V1.unhealthyMilliseconds)?.workers??{};
  const alive=Object.fromEntries(Object.entries(before).filter(([,at])=>now-at<OFFLOAD_RETRY_V1.unhealthyMilliseconds));
  writeOffloadMemoV1(root,"unhealthy",{atMs:now,workers:{...alive,[worker]:now}});
 }catch{}
}

/** 🔁️ One offload of a rustc unit with its second chances: an infrastructure failure that is no verdict about the unit (the worker was restarted or lost the operation, the compiler was killed from outside, the shell could not run it) and a failed pin are offered to another worker (the failed one is named in `semio-avoid`, a worker whose shell could not run the compiler is remembered as unhealthy) for at most `maximumRounds` rounds in all, and only then does the unit compile here with the reason of its last round. */
async function offloadRustcAttemptV1(input:Parameters<typeof offloadRustcUnitV1>[0]&Readonly<{queueMilliseconds?:number}>):Promise<OffloadOutcomeV1>{
 const wait:UnitWaitTallyV1={waitedMs:0},began=(input.ports?.clock??unitWaitClockV1).now(),outcome=await offloadRustcRoundsV1({...input,wait});
 if(wait.limitMs!==undefined&&(outcome.kind==="done"||outcome.reason!=="cancelled")){
  const environment=input.environment,workspace=input.ports===undefined?environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT||fleetCacheRootV1(environment):input.ports.waits,now=(input.ports?.clock??unitWaitClockV1).now(),home=readUnitCostV1(input.root,input.crate);
  if(workspace!==undefined)recordUnitWaitV1(workspace,{atMs:now,crate:input.crate,way:outcome.kind==="done"?"worker":"home",waitedMs:Math.round(wait.waitedMs),limitMs:wait.limitMs,...home===undefined?{}:{homeMs:Math.round(home)},...outcome.kind==="done"?{workerMs:Math.round(now-began)}:{reason:outcome.detail===UNIT_WAIT_NO_ROOM_V1?"no-room":outcome.reason}});
 }
 return outcome;
}

/** ⏳️ What the rounds of one unit share about its wait for a worker: the time spent in queues so far and the limit of the unit; no limit when the wait of the unit is ruled elsewhere (pinned, fleet only, beyond this machine) or it was not offered with a wait. */
type UnitWaitTallyV1={waitedMs:number;limitMs?:number};

async function offloadRustcRoundsV1(input:Parameters<typeof offloadRustcUnitV1>[0]&Readonly<{queueMilliseconds?:number;wait:UnitWaitTallyV1}>):Promise<OffloadOutcomeV1>{
 const avoid=new Set<string>(unhealthyWorkersV1(input.root));let environment=input.environment;
 for(let round=1;;round++){
  const last=round>=OFFLOAD_RETRY_V1.maximumRounds,state:{next?:Readonly<{worker?:string;cause:string;unhealthy:boolean;unpin:boolean}>}={};
  const defer=(given:OffloadOutcomeV1):boolean=>{
   if(last||given.kind!=="local"||given.memoised===true||given.detail.startsWith("memo"))return false;
   const pin=offloadPinV1(environment),verdict=given.reason==="infrastructure"?classifyOffloadInfrastructureV1({...given.exitCode===undefined?{}:{exitCode:given.exitCode},detail:given.detail}):undefined,again=verdict!==undefined&&verdict.action!=="local",relocate=pin!==undefined&&offloadPinRelocatableV1(given.reason);
   if(!again&&!relocate)return false;
   const worker=given.worker??(relocate?pin:undefined);
   state.next={...worker===undefined?{}:{worker},cause:verdict!==undefined&&verdict.cause!=="other"?verdict.cause:given.reason,unhealthy:verdict?.action==="mark-unhealthy",unpin:pin!==undefined};
   return true;
  };
  const outcome=await offloadRustcAttemptOnceV1({...input,environment,avoid:[...avoid],defer,...round>1?{queue:true}:{}});
  const next=state.next;
  if(next===undefined)return outcome;
  if(next.worker!==undefined)avoid.add(next.worker);
  if(next.unhealthy&&next.worker!==undefined)markOffloadWorkerUnhealthyV1(input.root,next.worker);
  if(next.unpin)environment={...environment,[OFFLOAD_POLICY_V1.mode.environment]:"distribute"};
  emitOffloadEventV1(input.root,{...input.lane?{lane:input.lane}:{},kind:"offload-retried",crate:input.crate,key:input.key,detail:`round ${round}: ${next.cause} on ${next.worker??"-"}${next.unpin?", pin lifted":""}`,milliseconds:0,progress:offloadTextsV1("retried",{crate:input.crate,cause:next.cause,worker:next.worker??"-",round})});
  if(input.signal?.aborted===true)return {kind:"local",reason:"cancelled",detail:""};
 }
}

/** 🚀️ One attempt of {@link offloadRustcUnitV1} (`queueMilliseconds` overrides how long the unit may queue, `avoid` names the workers it is not offered to, `defer` may take an outcome back before it is counted so that the next round can try again). */
async function offloadRustcAttemptOnceV1(input:Parameters<typeof offloadRustcUnitV1>[0]&Readonly<{wait:UnitWaitTallyV1;queueMilliseconds?:number;avoid?:readonly string[];defer?:(given:OffloadOutcomeV1)=>boolean}>):Promise<OffloadOutcomeV1>{
 const {environment,cwd,ports}=input,pin=offloadPinV1(environment),queue=input.queue===true||pin!==undefined,{marks,bytes,started,local,settle}=offloadRecorderV1({root:input.root,...input.lane?{lane:input.lane}:{},crate:input.crate,key:input.key,environment,...input.defer===undefined?{}:{defer:input.defer}});
 let installed=false;
 const ruled=queue&&pin===undefined&&input.queueMilliseconds===undefined&&input.beyondHost===undefined&&environment[ADMISSION_POLICY_V1.placementEnvironment]!=="fleet-only",clock=ports?.clock??unitWaitClockV1;
 try{
  const cancelled=input.signal??new AbortController().signal;
  const localCost=readUnitCostV1(input.root,input.crate);
  if(ruled)input.wait.limitMs=unitWaitForWorkerMillisecondsV1(localCost);
  const offerBudget=offloadOfferBudgetV1(localCost,pin!==undefined||input.beyondHost!==undefined);
  const prepare=async(signal:AbortSignal)=>{
   const text=rustcVersionTextV1(input.root,input.compiler,environment),toolchainParsed=text===undefined?undefined:parseRustcIdentityV1(text);
   if(!toolchainParsed)return {outcome:local("toolchain-missing")};
   const verdictRoot=environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT||fleetCacheRootV1(environment)||workspaceRootFromV1(input.root),verdictDirectory=verdictRoot===undefined?undefined:join(dirname(offloadCountersDirectoryV1(verdictRoot)),OFFLOAD_POLICY_V1.verdicts.directory),memoInput={args:input.args,environment,cwd,directory:verdictDirectory,...input.recorded?{recorded:input.recorded}:{}};
   const remembered=recallOffloadVerdictV1(memoInput);
   if(remembered!==undefined)return {outcome:{kind:"local" as const,reason:remembered.declined,detail:remembered.detail,memoised:true as const}};
   const plan=planOffloadMemoisedV1(memoInput);
   if("declined" in plan)return {outcome:local(plan.declined,plan.detail)};
   const types=offloadCrateTypesOfV1(plan.arguments),linked=offloadPeakMegabytesV1(types,plan.target)>0;
   const session=await openOffloadSessionV1({root:input.root,environment,queue,linked,signal,...ports?{ports}:{}});
   if("decline" in session)return {outcome:local(session.decline,session.detail)};
   const {endpoint,content,storeRefused,instance,executionToken,workspace}=session;
   const countRoot=environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT||fleetCacheRootV1(environment);
   if(countRoot!==undefined)for(const kind of plan.mapped??[])bumpOffloadCountersV1(countRoot,{},"path-mapped",kind);
   const toolchain:OffloadToolchainV1={...toolchainParsed,targets:[]};
   const sdk=offloadLinksNativelyV1(offloadCrateTypesOfV1(plan.arguments),plan.target)?offloadSdkIdentityV1(environment):undefined;
   if(sdk===undefined&&offloadLinksNativelyV1(offloadCrateTypesOfV1(plan.arguments),plan.target)&&process.platform==="darwin")return {outcome:local("not-portable","the SDK of this link is unknown")};
   const sysroot=linked?offloadSysrootV1(input.root,input.compiler,environment):undefined,linker=sysroot===undefined?undefined:offloadLinkerIdentityV1(sysroot,input.root);
   if(linked&&linker===undefined)return {outcome:local("not-portable","the linkers of this compiler are unknown")};
   const profile=unitProfileKeyV1(input.args),evidence=unitPeakKeyV1(input.crate,profile),learned=readUnitPeakV1(input.root,evidence,offloadDeclaredThreadsV1(linked)),sized=input.peakMegabytes===undefined?offloadTravelPeakV1({root:input.root,crate:input.crate,profile,types,target:plan.target,args:input.args,environment}):{megabytes:input.peakMegabytes,source:"measured" as const},peak=sized.megabytes,platform=offloadPlatformV1(remoteExecutionHostPropertiesV1(),toolchain,plan.target,(workspace===undefined?undefined:remoteExecutionOriginV1(workspace,environment)),peak,{queue,...pin===undefined?{}:{pin},...input.avoid===undefined||input.avoid.length===0?{}:{avoid:input.avoid},...sdk===undefined?{}:{sdk},...linker===undefined?{}:{linker}});
   const fleet=ports?.workers??(ports?.endpoint!==undefined?undefined:await fleetWorkersV1(environment,input.root));
   if(fleet!==undefined){const fit=eligibleFleetWorkersV1(fleet,remoteExecutionMatchPropertiesV1(platform));if(fit.eligible===0)return {outcome:local("no-compatible-worker",`none of ${fit.total} workers advertises ${fit.unmet.length>0?fit.unmet.join(", "):"all of it together"}`)};}
   if(ruled&&fleet!==undefined&&!openWorkerHasRoomV1(fleet,remoteExecutionMatchPropertiesV1(platform)))return {outcome:local("no-idle-machine",UNIT_WAIT_NO_ROOM_V1)};
   const waitMs=ruled?Math.max(0,input.wait.limitMs!-input.wait.waitedMs):input.queueMilliseconds??(pin!==undefined?policy.timeouts.pinQueueMilliseconds:queue?offloadQueueWaitMillisecondsV1(fleet?.queueWait):0);
   marks.push(Date.now());
   const phase=await runBoundedOffloadPhaseV1(signal=>buildOffloadActionV1({plan,content:patientUpload(content),instance,platform,signal,...input.digest?{digest:input.digest}:{}}),{cancelled:signal,milliseconds:ports?.uploadMilliseconds??policy.timeouts.uploadMilliseconds,discard:value=>{if(!("declined" in value))void value.release().catch(()=>{});}});
   if(phase.kind==="timeout")return {outcome:local("infrastructure","upload")};
   if(phase.kind==="cancelled")return {outcome:local("cancelled")};
   const built=phase.value;
   if("declined" in built)return {outcome:local(built.declined,built.detail)};
   if(ruled&&waitMs===0){void built.release();return {outcome:local("queue-timeout","queue")};}
   return {built,plan,linked,evidence,learned,peak,source:sized.source,types,waitMs,endpoint,content,storeRefused,instance,executionToken,workspace};
  };
  const offer=offerBudget===undefined?{kind:"done" as const,value:await prepare(cancelled)}:await runBoundedOffloadPhaseV1(prepare,{
   cancelled,milliseconds:offerBudget,discard:late=>{if(late.built)void late.built.release().catch(()=>{});}
  });
  if(offer.kind==="cancelled")return local("cancelled");
  if(offer.kind==="timeout")return settle(local("infrastructure","offer preparation"));
  if(offer.value.outcome)return settle(offer.value.outcome);
  const {built,plan,linked,evidence,learned,peak,source,types,waitMs,endpoint,content,storeRefused,instance,executionToken,workspace}=offer.value;
  marks.push(Date.now());bytes.shipped=built.bytes;bytes.uploaded=built.uploaded;
  let execution,seen:OffloadStageV1|undefined;
  let queuedAt:number|undefined,queuedMilliseconds=0,quiet:(()=>void)|undefined;
  const unqueue=():void=>{if(queuedAt!==undefined){queuedMilliseconds+=clock.now()-queuedAt;queuedAt=undefined;}quiet?.();quiet=undefined;};
  const staged=(stage:OffloadStageV1):void=>{if(stage===seen)return;unqueue();if(stage==="QUEUED"){queuedAt=clock.now();if(ruled)quiet=announceUnitWaitV1({root:input.root,...input.lane?{lane:input.lane}:{},limitMilliseconds:Math.max(0,waitMs-queuedMilliseconds),clock,say:ports?.say??(line=>{process.stderr.write(`[unit-cache] ${line}\n`);})});}seen=stage;emitOffloadStageV1(input.root,input.crate,stage);try{input.onStage?.(stage);}catch{}};
  const outage=readRemoteExecutionPolicyV1().worker.outage,patience=linked?outage.seconds*1000:0;
  const emit=offloadEmitKindsV1(input.args);
  const longDeadline=offloadUnitLongDeadlineV1(types,plan.target,environment.CARGO_PRIMARY_PACKAGE!==undefined,emit);
  const primary=environment.CARGO_PRIMARY_PACKAGE!==undefined,finalCostKey=unitNativeFinalCostKeyV1(input.crate,input.args,primary),remoteCostKey=unitNativeRemoteCostKeyV1(input.crate,input.args,primary),deadlineCost=remoteCostKey===undefined?localCost:readRemoteFinalCostV1(input.root,remoteCostKey);
  try{execution=await (ports?.execute??executeOffloadV1)({deadlineMilliseconds:offloadDeadlineMillisecondsV1(deadlineCost,longDeadline,offloadPeakMegabytesV1(types,plan.target)>0&&(emit.length===0||emit.includes("link"))),executeMilliseconds:offloadExecuteBudgetMillisecondsV1(offloadActionSecondsV1(types,plan.target))+waitMs+patience,...queue?{queueMilliseconds:waitMs}:{},...ruled?{waitingMilliseconds:waitMs}:{},endpoint,token:executionToken,...(workspace===undefined||executionToken!==undefined?{}:{sign:(method,content)=>fleetHeadersV1(workspace,"submit","execution","POST",`http://x/${method}`,content)}),instance,action:built.digest,signal:cancelled,onStage:staged,repair:(missing,signal)=>built.repair(missing,signal),onRepair:row=>emitOffloadReuploadV1(input.root,input.lane,input.crate,input.key,started,row),rideThroughMilliseconds:Math.max(policy.timeouts.rideThroughMilliseconds,patience)});}
  finally{unqueue();input.wait.waitedMs+=queuedMilliseconds;void built.release();}
  if(execution.kind==="declined"){
   if(fleetStoreRefusalV1(execution.detail)){storeRefused?.();return settle(local("infrastructure",execution.detail));}
   if(!queue&&!linked&&(execution.reason==="no-idle-machine"||execution.reason==="queue-timeout"||execution.reason==="worker-policy"))writeOffloadMemoV1(input.root,"declined",{atMs:Date.now(),reason:execution.reason,detail:execution.detail.slice(0,120)});
   if((execution.reason==="queue-timeout"||execution.reason==="no-idle-machine")&&peak>=policy.peak.travel.predictedMaximumMegabytes)process.stderr.write(offloadTextsV1("travelPeak.noRoom",{crate:input.crate,megabytes:peak,source})+"\n");
   return settle(local(execution.reason,execution.detail));
  }
  const fetched=linked?outageTolerantRemoteExecutionContentV1(content,outage):content;
  return await withDeadline(policy.timeouts.downloadMilliseconds+patience,cancelled,async downloading=>{
  marks.push(Date.now());
  const outputs=await readOffloadOutputsV1(fetched,instance,execution.actionResult,policy.virtual.out,[policy.virtual.root],downloading);
  bytes.returned=[...outputs.directory.values()].reduce((sum,file)=>sum+file.digest.size_bytes,0)+outputs.stdout.length+outputs.stderr.length;
  const phases=outputs.phases;
  if(phases!==undefined)bytes.worker=`worker fetch ${phases.fetchMilliseconds} ms, run ${phases.executeMilliseconds} ms, upload ${phases.uploadMilliseconds} ms, away from it ${Math.max(0,marks[2]!-marks[1]!-phases.workerMilliseconds)} ms${outputs.threads===undefined?"":`, ${outputs.threads} codegen threads`}`;
  const root_=Buffer.from(outputs.files.get(policy.virtual.root)??new Uint8Array(0)).toString("utf8")||undefined,translate=(bytes:Buffer):string=>offloadRealTextV1(bytes.toString("utf8"),plan.mappings,root_,cwd);
  const stdout=translate(outputs.stdout),stderr=translate(outputs.stderr);
  if(outputs.exitCode!==0){
   const verdict=classifyOffloadExitV1({exitCode:outputs.exitCode,stderr}),kind=verdict.kind;
   if(kind==="incomplete-inputs")return settle(local("incomplete-inputs",offloadIncompleteDetailV1(stderr)));
   if(verdict.kind==="environmental")return settle(local("remote-failed-local-redo",`${verdict.class} on ${execution.origin}, exit ${outputs.exitCode}: ${offloadIncompleteDetailV1(stderr)}`));
   if(kind==="infrastructure"){
    const taught=outputs.exitCode===policy.peak.killedExit?offloadAtLeastMegabytesV1(peak,outputs.peakMegabytes):undefined;
    if(taught!==undefined){writeUnitPeakAtLeastV1(input.root,evidence,taught,offloadDeclaredThreadsV1(linked));return settle({...local("infrastructure",`exit ${outputs.exitCode}: killed on ${execution.origin} with ${peak} MB placed, now ${taught} MB`),worker:execution.origin,exitCode:outputs.exitCode} as OffloadOutcomeV1);}
    return settle({...local("infrastructure",`exit ${outputs.exitCode}`),worker:execution.origin,exitCode:outputs.exitCode} as OffloadOutcomeV1);
   }
   return settle({kind:"done",status:outputs.exitCode,stdout,stderr,origin:execution.origin,milliseconds:Date.now()-started,cached:execution.cached});
  }
  if(input.acceptOutputs&&!input.acceptOutputs([...outputs.directory.keys()],stdout,stderr))return settle(local("infrastructure","incomplete remote output"));
  if(outputs.peakMegabytes!==undefined)writeUnitPeakV1(input.root,evidence,outputs.peakMegabytes,outputs.threads??1,false,true);
  if(phases!==undefined)writeOffloadOverheadV1(input.root,offloadOverheadSampleV1({totalMilliseconds:Date.now()-started,executeMilliseconds:phases.executeMilliseconds,queuedMilliseconds}));
  if(phases!==undefined&&phases.executeMilliseconds>0){writeUnitCostV1(input.root,input.crate,phases.executeMilliseconds);if(finalCostKey!==undefined)writeUnitCostV1(input.root,finalCostKey,phases.executeMilliseconds);}
  const outDir=resolve(cwd,plan.outDir),marker=root_===undefined?undefined:Buffer.from(root_);
  try{
   await writeOffloadOutputsV1(fetched,instance,outputs,outDir,(name,bytes)=>{
    if(name.endsWith(".d"))return Buffer.from(translate(bytes));
    if(marker!==undefined&&bytes.includes(marker))throw Object.assign(Error("path-dependent"),{offload:"path-dependent-output",file:name});
    return bytes;
   },downloading);
   installed=true;
  }catch(error){
   if(error instanceof OffloadOutputCustodyErrorV1)throw error;
   if((error as {offload?:string}).offload==="path-dependent-output"){const file=(error as {file?:string}).file??"";return settle(local("path-dependent-output",`${file.slice(-60)}: ${root_??""}`));}
   return settle(local(offloadReasonOfErrorV1(error),String((error as Error)?.message??error).slice(0,120)));
  }
  recordRemoteFinalCostV1(input.root,remoteCostKey,phases,execution.cached);
  return settle({kind:"done",status:0,stdout,stderr,origin:execution.origin,milliseconds:Date.now()-started,cached:execution.cached});
  });
 }catch(error){
  if(error instanceof OffloadOutputCustodyErrorV1)throw error;
  if(installed)throw new OffloadOutputCustodyErrorV1("Remote outputs installed but completion failed",{cause:error});
  if(input.signal?.aborted)return local("cancelled");
  return settle(local(offloadReasonOfErrorV1(error),String((error as Error)?.message??error).slice(0,120)));
 }
}

/** 🏷️ The platform properties of an offloaded command: the machine kind of the requester, the scheduler's control properties (`semio-offload=if-idle`, `semio-origin`, and for a step with a predicted peak `semio-peak-mb`), the command format and, for a tool the worker resolves itself, the property that names the tool and its digest, so only a machine that owns exactly that tool is chosen. Sorted, so equal commands are equal actions. */
export function offloadCommandPlatformV1(host:readonly RemoteExecutionPropertyV1[],tool:Readonly<{name:string;digest:string}>,origin:string|undefined,peakMegabytes:number=0):readonly RemoteExecutionPropertyV1[]{
 const p=policy.property,c=COMMAND_POLICY_V1.property,rows=[...host,{name:p.offload,value:p.offloadValue},{name:c.format,value:c.formatValue},...commandToolSourceV1(tool.name)==="resolved"?[commandToolPropertyV1(tool.name,tool.digest)]:[],...origin?[{name:p.origin,value:origin}]:[],...peakMegabytes>0?[{name:p.peak,value:String(Math.ceil(peakMegabytes))}]:[]];
 return rows.sort((left,right)=>left.name<right.name?-1:left.name>right.name?1:0);
}

/** 🛠️ One non-rustc build step to run on another machine: the allow-listed tool (name, the sha-256 of its file and, for a shipped tool, the real file to send), its arguments with `@root/<relative path>` for every path, the input files (relative path in the worker's private root, real file), the output files (`out/<name>`, the real file the result is written to) and the output directories (`out/<name>`, the real directory every file the tool wrote below it is written to; a directory the tool left empty or absent is a missing output). */
export type OffloadCommandInputV1=Readonly<{
 tool:Readonly<{name:string;digest:string;file?:string}>;arguments:readonly string[];inputs:ReadonlyMap<string,string>;outputs:ReadonlyMap<string,string>;directories?:ReadonlyMap<string,string>;variables?:readonly (readonly [string,string])[];
 root:string;environment:Environment;lane?:string;label:string;key:string|null;seconds?:number;predictedMilliseconds?:number;peakMegabytes?:number;digest?:(path:string)=>string|null;signal?:AbortSignal;onStage?:(stage:OffloadStageV1)=>void;ports?:OffloadPortsV1;
}>;

/** 🚀️ Hands one non-rustc build step to another machine and writes its declared outputs where a local run would: the same plan, headroom check, placement, progress, cancel, timeouts and decline memo as the rustc unit offload (one session, one recorder, one shipping path, one execution and ride-through client), and the same promise: it never throws and never leaves a half-written output; every fault, a refusal of the worker, a missing output or a non-zero exit of the tool is a reason to run the step here, where its own diagnostics are produced. The caller publishes the result under its own key, so the entry exists once. */
export async function offloadCommandV1(input:OffloadCommandInputV1):Promise<OffloadOutcomeV1>{
 const {environment,ports}=input,directories=input.directories??new Map<string,string>(),describe=(kind:"offloaded"|"declined"|"fallback",variables:Readonly<Record<string,string|number>>):string=>commandTextsV1(kind,variables);
 const {marks,bytes,started,local,settle}=offloadRecorderV1({root:input.root,...input.lane?{lane:input.lane}:{},crate:input.label,key:input.key,environment,describe});
 try{
  if(commandToolSourceV1(input.tool.name)===undefined)return settle(local("not-portable",`tool ${input.tool.name}`));
  const shipped=commandToolSourceV1(input.tool.name)==="shipped";
  if(shipped&&input.tool.file===undefined)return settle(local("not-portable","shipped tool without file"));
  const limits=COMMAND_POLICY_V1.limits;
  if(input.outputs.size+directories.size>limits.maximumOutputFiles)return settle(local("not-portable","too many outputs"));
  if(input.inputs.size>limits.maximumInputFiles)return settle(local("inputs-too-large",`${input.inputs.size} files`));
  const session=await openOffloadSessionV1({root:input.root,environment,...input.signal?{signal:input.signal}:{},...ports?{ports}:{}});
  if("decline" in session)return settle(local(session.decline,session.detail));
  const {endpoint,content,instance,executionToken,workspace}=session,files=new Map(input.inputs),executable=new Set<string>();
  if(shipped){const path=`${COMMAND_POLICY_V1.root.tool}/${input.tool.name}`;files.set(path,input.tool.file!);executable.add(path);}
  const peak=input.peakMegabytes??commandToolPeakMegabytesV1(input.tool.name),platform=offloadCommandPlatformV1(remoteExecutionHostPropertiesV1(),input.tool,workspace===undefined?undefined:remoteExecutionOriginV1(workspace,environment),peak),cancelled=input.signal??new AbortController().signal,seconds=input.seconds??COMMAND_POLICY_V1.timeouts.actionSeconds;
  marks.push(Date.now());
  const phase=await runBoundedOffloadPhaseV1(signal=>shipOffloadActionV1({spec:{files,executable,arguments:[commandProgramV1(input.tool.name,input.tool.digest),...input.arguments],environment:[...input.variables??[]].sort(([left],[right])=>left<right?-1:1),outputPaths:[...input.outputs.keys(),...directories.keys()].sort(),seconds},content:patientUpload(content),instance,platform,signal,...input.digest?{digest:input.digest}:{}}),{cancelled,milliseconds:ports?.uploadMilliseconds??COMMAND_POLICY_V1.timeouts.uploadMilliseconds,discard:value=>{if(!("declined" in value))void value.release().catch(()=>{});}});
  if(phase.kind==="timeout")return settle(local("infrastructure","upload"));
  if(phase.kind==="cancelled")return local("cancelled");
  const built=phase.value;
  if("declined" in built)return settle(local(built.declined,built.detail));
  marks.push(Date.now());bytes.shipped=built.bytes;bytes.uploaded=built.uploaded;
  let execution,seen:OffloadStageV1|undefined;
  const staged=(stage:OffloadStageV1):void=>{
   if(stage===seen)return;seen=stage;
   if(stage==="QUEUED"||stage==="EXECUTING")emitOffloadProgressV1(input.root,commandTextsV1(stage==="QUEUED"?"stage.queued":"stage.executing",{crate:input.label}));
   try{input.onStage?.(stage);}catch{}
  };
  try{execution=await executeOffloadV1({deadlineMilliseconds:offloadDeadlineMillisecondsV1(input.predictedMilliseconds??readUnitCostV1(input.root,input.label),peak>0),executeMilliseconds:offloadExecuteBudgetMillisecondsV1(seconds),endpoint,token:executionToken,...(workspace===undefined||executionToken!==undefined?{}:{sign:(method,body)=>fleetHeadersV1(workspace,"submit","execution","POST",`http://x/${method}`,body)}),instance,action:built.digest,signal:cancelled,onStage:staged,repair:(missing,signal)=>built.repair(missing,signal),onRepair:row=>emitOffloadReuploadV1(input.root,input.lane,input.label,input.key,started,row),rideThroughMilliseconds:peak>0?Math.max(policy.timeouts.rideThroughMilliseconds,readRemoteExecutionPolicyV1().worker.outage.seconds*1000):policy.timeouts.rideThroughMilliseconds});}
  finally{void built.release();}
  if(execution.kind==="declined"){
   if(fleetStoreRefusalV1(execution.detail)){session.storeRefused?.();return settle(local("infrastructure",execution.detail));}
   if(peak<=0&&(execution.reason==="no-idle-machine"||execution.reason==="queue-timeout"||execution.reason==="worker-policy"))writeOffloadMemoV1(input.root,"declined",{atMs:Date.now(),reason:execution.reason,detail:execution.detail.slice(0,120)});
   return settle(local(execution.reason,execution.detail));
  }
  return await withDeadline(COMMAND_POLICY_V1.timeouts.downloadMilliseconds,cancelled,async downloading=>{
  marks.push(Date.now());
  const outputs=await readOffloadOutputsV1(content,instance,execution.actionResult,"",[...input.outputs.keys()],downloading);
  bytes.returned=[...outputs.files.values()].reduce((sum,file)=>sum+file.length,0)+outputs.stdout.length+outputs.stderr.length;
  if(outputs.exitCode!==0)return settle(local("incomplete-inputs",`exit ${outputs.exitCode}`));
  for(const name of input.outputs.keys())if(!outputs.files.has(name))return settle(local("incomplete-inputs",`output ${name} missing`));
  const trees=new Map<string,OffloadOutputsV1>();
  for(const name of directories.keys()){
   const tree=await readOffloadOutputsV1(content,instance,execution.actionResult,name,[],downloading);
   if(tree.directory.size===0)return settle(local("incomplete-inputs",`output ${name} missing`));
   trees.set(name,tree);
  }
  const written:string[]=[],landed:string[]=[];
  try{
   for(const [name,destination] of directories){
    const staging=`${destination}.${randomBytes(4).toString("hex")}.tmp`;
    try{
     await writeOffloadOutputsV1(content,instance,trees.get(name)!,staging,(_name,bytes)=>bytes,downloading);
     mkdirSync(destination,{recursive:true});
     for(const entry of readdirSync(staging)){const target=join(destination,entry);rmSync(target,{recursive:true,force:true});renameSync(join(staging,entry),target);landed.push(target);}
    }finally{rmSync(staging,{recursive:true,force:true});}
   }
   for(const [name,destination] of input.outputs){
    const temporary=`${destination}.${randomBytes(4).toString("hex")}.tmp`;
    mkdirSync(dirname(destination),{recursive:true});
    try{writeFileSync(temporary,outputs.files.get(name)!);rmSync(destination,{force:true});renameSync(temporary,destination);written.push(destination);}catch(error){rmSync(temporary,{force:true});throw error;}
   }
  }catch(error){
   for(const path of written)rmSync(path,{force:true});
   for(const path of landed)rmSync(path,{recursive:true,force:true});
   return settle(local(offloadReasonOfErrorV1(error),String((error as Error)?.message??error).slice(0,120)));
  }
  return settle({kind:"done",status:0,stdout:outputs.stdout.toString("utf8"),stderr:outputs.stderr.toString("utf8"),origin:execution.origin,milliseconds:Date.now()-started,cached:execution.cached});
  });
 }catch(error){
  if(input.signal?.aborted)return local("cancelled");
  return settle(local(offloadReasonOfErrorV1(error),String((error as Error)?.message??error).slice(0,120)));
 }
}
