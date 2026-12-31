import {randomUUID} from "node:crypto";
import {decodeProtobufV1,REAPI_V1} from "../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../🗄️content/🟦️.ts";
import {schedulerDrainBothV1,schedulerDrainTextV1,schedulerDrainTimeV1,schedulerClassOfActionV1,schedulerFleetRunOfActionV1,schedulerHeldClassV1,schedulerOpenedClassV1,schedulerOpeningOfMarkV1,schedulerLentUntilV1,type SchedulerDrainV1,type SchedulerDrainsV1} from "./🚰️drain/🟦️.ts";
import {SchedulerDrainPassesV1,schedulerDrainPassTakenV1,schedulerDrainPassTextV1,type SchedulerDrainPassLedgerV1} from "./🚰️drain/🎟️pass/🟦️.ts";
import {placementReplacedV1,placementAnyCandidateV1,placementFreeInMillisecondsV1,placementWidthV1,placementChargeMegabytesV1,placementHasHeadroomV1,placementIdleCountV1,placementCompatibleV1,placementIdleElsewhereV1,placementBookedMegabytesV1,placementKeyV1,placementNeedWhyV1,placementRequiredV1,planDispatchV1,RemoteExecutionLoadTableV1,type PlacementOperationV1,type PlacementRunV1,type PlacementWorkerV1} from "./⚖️placement/🟦️.ts";
import type {RemoteExecutionLoadReportV1,RemoteExecutionWorkerStateV1} from "../🌡️load/🟦️.ts";
import {remoteExecutionWorkerWhyV1} from "../🌡️load/🔎️why/🟦️.ts";
import {remoteExecutionNeedGateOfV1,remoteExecutionNeedMegabytesV1,remoteExecutionNeedMomentaryV1,REMOTE_EXECUTION_NEED_POLICY_V1} from "../🌡️load/🧮️need/🟦️.ts";
import {remoteExecutionCoordinatorV1,REMOTE_EXECUTION_ADMISSION_POLICY_V1} from "../🌡️load/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../🌡️host-capacity/🎛️control/🟦️.ts";
import {OFFLOAD_PREPARATION_FULL_V1,OFFLOAD_REFUSAL_PREFIX_V1,schedulerPreparationFailureV1,offloadShownV1,type OffloadFailurePhaseV1,type SchedulingRefusalV1} from "../🚀️offload/🩺️failure/🟦️.ts";
import {OFFLOAD_POLICY_V1} from "../🚀️offload/📐️policy/🟦️.ts";
import retainedRustTransport from "../../🦀️test-rust/📸️retained/🚚️transport/🔣️.json" with {type:"json"};
import {REMOTE_OPERATION_POLICY_V1,REMOTE_OPERATION_PROPERTY_V1} from "../🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts";
import {CHECKOUT_TEST_POLICY_V1} from "../🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import type {SchedulerJournalRowV1} from "./📓️journal/🟦️.ts";
import type {CounterGroupsV1,CounterLedgerV1} from "../../📈️counter-ledger/🟦️.ts";
import {cachedResultCompleteV1} from "./🧾️cached-result/🟦️.ts";
import {OperationInputLeasesV1} from "./🔐️input-leases/🟦️.ts";
import {DemandLedgerV1,remoteDemandOfV1} from "./📣️demand/🟦️.ts";
import {placementStandingPinClauseV1,placementStandingTextV1,placementStandingV1,type PlacementStandingV1} from "./⚖️placement/🗣️standing/🟦️.ts";
import {BehindWorkersV1} from "./🧊️cooldown/🐌️behind/🟦️.ts";
import {FailingWorkersV1} from "./🧊️cooldown/💥️failing/🟦️.ts";
import {RefusalCooldownsV1,remoteExecutionWorkKindV1,type RefusalCooldownPolicyV1} from "./🧊️cooldown/🟦️.ts";
import type {RemoteExecutionPolicyV1} from "../🟦️.ts";
import {sleepUnlessAborted,withDeadline} from "../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

/** ⏱️ The longest one action may run. A checkout-carried request (a remote operation or a test file) carries the budget its requester was admitted for, so it is bounded only by the most the remote-operation policy admits plus the margin every such request adds; every other action (a compile unit, a foreign client) is bounded by the server's `maximumActionSeconds`.
 * @see ../🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json
 * @see ./🧪️tests/⏱️action-ceiling/🟦️.ts */
export function remoteExecutionActionCeilingSecondsV1(platform:readonly Readonly<{name:string;value:string}>[],maximumActionSeconds:number):number{
 return platform.some(row=>row.name===CHECKOUT_TEST_POLICY_V1.property.format)?Math.max(maximumActionSeconds,REMOTE_OPERATION_POLICY_V1.budget.maximumSeconds+CHECKOUT_TEST_POLICY_V1.timeouts.marginSeconds):maximumActionSeconds;
}

const withoutWhyV1=(state:RemoteExecutionWorkerStateV1):Omit<RemoteExecutionWorkerStateV1,"why">=>{const {why:_why,...rest}=state;return rest;};
import {readRemoteExecutionPolicyV1,type RemoteExecutionDemandReportV1,type RemoteExecutionDemandV1,remoteExecutionAvoidV1,remoteExecutionControlV1,remoteExecutionPeakMegabytesV1,remoteExecutionDigestV1,remoteExecutionMatchPropertiesV1,remoteExecutionPlatformKeyV1,remoteExecutionPlatformMatchesV1,type RemoteExecutionDigestV1,type RemoteExecutionRefusalV1,type RemoteExecutionHeartbeatAnswerV1,type RemoteExecutionLinkedFinalV1,type RemoteExecutionPollAnswerV1,type RemoteExecutionPropertyV1,type RemoteExecutionTaskResultV1,type RemoteExecutionTaskStatusV1,type RemoteExecutionTaskV1,type RemoteExecutionWorkerRegisteredV1,type RemoteExecutionWorkerRegistrationV1} from "../🟦️.ts";

/** 🎞️ The stages an operation passes through, in the protocol's own words. */
export type RemoteExecutionStageV1="CACHE_CHECK"|"QUEUED"|"EXECUTING"|"COMPLETED";

/** 🧾️ What a finished operation carries: the status, the serialized ActionResult when there is one, and whether it came from the action cache. */
export type RemoteExecutionOutcomeV1=Readonly<{status:RemoteExecutionTaskStatusV1;actionResult:Uint8Array|null;cached:boolean;worker:string;retryAfterMs?:number;failurePhase?:OffloadFailurePhaseV1;refusal?:SchedulingRefusalV1}>;

/** 📸️ An immutable view of one operation. */
export type RemoteExecutionSnapshotV1=Readonly<{name:string;instance:string;action:RemoteExecutionDigestV1;stage:RemoteExecutionStageV1;outcome?:RemoteExecutionOutcomeV1;refusals?:readonly SchedulingRefusalV1[]}>;

/** 📣️ Something worth logging. */
export type RemoteExecutionSchedulerEventV1=Readonly<{stage:"submitted"|"cached"|"assigned"|"completed"|"retried"|"worker-joined"|"worker-left"|"worker-lost"|"worker-replaced"|"unmatched"|"refused"|"declined"|"restored"|"fleet-run"|"passed";detail:string}>;

/** ⚙️ Bounds of the scheduler; all durations are seconds. */
export type RemoteExecutionSchedulerOptionsV1=Readonly<{content:RemoteExecutionContentV1;drains?:SchedulerDrainsV1;passes?:SchedulerDrainPassLedgerV1;unmatchedSeconds:number;lingerSeconds:number;operationLingerSeconds?:number;busyLeaseFactor?:number;leaseSeconds:number;maximumAttempts:number;defaultActionSeconds:number;maximumActionSeconds:number;maximumPreparing?:number;maximumQueued:number;completedReplay?:CompletedReplayPolicyV1;resultPublication?:ResultPublicationPolicyV1;heartbeatSeconds:number;pollSeconds:number;loadExpireSeconds:number;refusalCooldownSeconds:number;refusalMaximumSeconds?:number;refusalRevalidateSeconds?:number;refusalFactor?:number;replicaWaitSeconds?:number;refusalScopes?:RefusalCooldownPolicyV1["scopes"];keepAliveSeconds?:number;cancelGraceSeconds?:number;stuckSeconds?:number;chargeRampSeconds?:number;resumeGraceSeconds?:number;inputLeaseRenewSeconds?:number;restore?:readonly SchedulerJournalRowV1[];ledger?:CounterLedgerV1;onChange?:()=>void;cache:Readonly<{url:string;relative:boolean}>;language:"en"|"de"|"none";sweepMilliseconds?:number;now?:()=>number;onEvent?:(event:RemoteExecutionSchedulerEventV1)=>void}>;

type CompletedReplayPolicyV1=RemoteExecutionPolicyV1["server"]["completedReplay"];
type CompletedReplayEntryV1=Readonly<{snapshot:RemoteExecutionSnapshotV1;expiresAt:number;bytes:number;owner?:string}>;
type ResultPublicationPolicyV1=RemoteExecutionPolicyV1["server"]["resultPublication"];

const retainedRustOperationV1=(platform:readonly RemoteExecutionPropertyV1[]):boolean=>platform.some(row=>row.name===retainedRustTransport.property);
const refusalOfV1=(stage:SchedulingRefusalV1["stage"],predicate:string,facts:Readonly<Pick<SchedulingRefusalV1,"worker"|"measured"|"needed"|"said">>,stated?:boolean):SchedulingRefusalV1=>({stage,predicate,momentary:stated===true||predicate==="open"||(REMOTE_OPERATION_POLICY_V1.waiting[stage] as readonly string[]).includes(predicate),...facts});
const amountsOfV1=(megabytes:RemoteExecutionTaskResultV1["refusalMegabytes"]):Readonly<{measured?:number;needed?:number}>=>megabytes===undefined||!Number.isSafeInteger(megabytes.measured)||!Number.isSafeInteger(megabytes.needed)||megabytes.measured<0||megabytes.needed<0?{}:{measured:megabytes.measured,needed:megabytes.needed};
/** 🔁️ How often the pause before a request asks a worker again doubles, from `replicaWaitSeconds` on; the last reasons a queued request keeps and shows. */
const HOLD_DOUBLINGS=3,LAST_REFUSALS=32;
/** 🏷️ The class the drain marks judge an operation by. */
const heldClassOf=(operation:Readonly<{platform:readonly Readonly<{name:string;value:string}>[]}>):string|undefined=>schedulerClassOfActionV1(operation.platform,gateOf(operation));
const gateOf=(operation:Readonly<{platform:readonly Readonly<{name:string;value:string}>[]}>)=>remoteExecutionNeedGateOfV1(operation.platform);

type Operation={
 id:string;instance:string;action:RemoteExecutionDigestV1;key:string;platform:RemoteExecutionPropertyV1[];timeoutSeconds:number;stage:RemoteExecutionStageV1;version:number;createdAt:number;queuedAt:number;
 attempt:number;failures:number;tried:Set<string>;requester?:string;peakMegabytes?:number;submittedBy?:string;offload:boolean;declined?:true;doNotCache?:true;worker?:string;startedAt?:number;outcome?:RemoteExecutionOutcomeV1;subscribers:Set<()=>void>;holds?:Map<string,Readonly<{untilMs:number;count:number;code:string|undefined}>>;lastRefusals?:Map<string,SchedulingRefusalV1>;cancelRequested:boolean;adopted?:true;cancelRequestedAt?:number;passDigest?:string;lingerTimer?:ReturnType<typeof setTimeout>;restored?:true;restoredWorker?:Readonly<{name:string;origin:string}>;
};

type Worker={
 id:string;registration:RemoteExecutionWorkerRegistrationV1;lastSeen:number;running:Set<string>;usage:Map<string,number>;cancel:Set<string>;announced:Set<string>;waiter?:(answer:RemoteExecutionPollAnswerV1)=>void;draining:boolean;refused:number;
};

/** ⏳️ How long the answer "another machine is idle" holds for the machine that was told: its next units are queued instead of declined while the headroom that was promised may have been taken by someone else in between (the queue limit of the requester still bounds the wait). */
const RESERVATION_SECONDS=20;

/** 🤲️ A worker as the scheduler reads it: `lent` while its mark is lent open, `leaving` while a newer process of its origin replaces it. */
type SchedulerWorkerViewV1=PlacementWorkerV1&Readonly<{lent?:true;leaving?:true}>;

/** 🤲️ Whether a lent machine takes this operation: a compile unit or a plain action, never one with a gate class (tests, type checks), a checkout test or a remote operation. */
const plainActionV1=(operation:Readonly<{platform:readonly RemoteExecutionPropertyV1[]}>):boolean=>heldClassOf(operation)===undefined&&remoteExecutionWorkKindV1(operation.platform)==="unit";

/** 🤲️ A lent worker as such an action sees it, its mark lifted; one that also leaves by itself stays shut, every other is the same object. */
const lentViewV1=(worker:SchedulerWorkerViewV1):SchedulerWorkerViewV1=>{
 if(worker.lent===undefined||worker.leaving===true)return worker;
 const {drained:_,lent:__,...rest}=worker;
 return {...rest,draining:false};
};

/** 🚰️ A drain mark as the worker state of the fleet table shows it: the sentences are its own, the code is the closed one for a worker the scheduler holds back, which every reader of the table knows. */
const drainWhyV1=(mark:SchedulerDrainV1,lentUntilMs:number|undefined)=>{const variables={until:schedulerDrainTimeV1(mark.untilMs),reason:mark.reason},said=(language:"en"|"de"):string=>{const text=schedulerDrainTextV1(language,"drained",variables)+(lentUntilMs===undefined?"":schedulerDrainTextV1(language,"lentTaken",{until:schedulerDrainTimeV1(lentUntilMs)}));return text.length>400?`${text.slice(0,399)}…`:text;};return {code:"cooling-down" as const,en:said("en"),de:said("de")};};

/** 📏️ How many finished runs of a class the scheduler keeps to predict when a running one ends, and how few it needs before it predicts at all. */
const DURATION_SAMPLES=32,DURATION_MINIMUM=3;
const OK:RemoteExecutionTaskStatusV1={code:0,message:""},DECLINED:RemoteExecutionTaskStatusV1={code:8,message:"No other machine has headroom: run the action locally"},FAILED_BACK=(why:string):RemoteExecutionTaskStatusV1=>({code:14,message:`${why}; run the action locally`}),MISSING=(...digests:RemoteExecutionDigestV1[]):RemoteExecutionTaskStatusV1=>({code:9,message:`Missing blob ${digests[0]!.hash}/${digests[0]!.size}${digests.length>1?` and ${digests.length-1} more`:""}`,missing:digests});

/** 🗓️ The scheduler: deduplicates identical actions, answers from the action cache, queues actions, hands each to the least loaded compatible long-polling worker that has headroom (see `⚖️placement`), tracks leases and heartbeats, reschedules lost work once on another worker and then fails it back to the requester (a worker that no longer holds an action, left, was lost or misses its heartbeats), repeats every waiting operation to its clients as a keep-alive, cancels abandoned work (a cancellation the worker does not acknowledge in time frees the operation, a client that joins an operation under cancellation revokes it), ends operations on an operator's word, keeps the live load table of the fleet and counters. Pure logic over a content store; transports are separate. */
export class RemoteExecutionSchedulerV1{
 private readonly operations=new Map<string,Operation>();
 private readonly completed=new Map<string,CompletedReplayEntryV1>();
 private readonly completedReplay:CompletedReplayPolicyV1;
 private completedBytes=0;
 private readonly publishing=new Map<string,Readonly<{data:Uint8Array;cancel:AbortController;done:Promise<void>}>>();
 private readonly resultPublication:ResultPublicationPolicyV1;
 private publishingBytes=0;
 private readonly byKey=new Map<string,Operation>();
 private readonly queue:Operation[]=[];
 private readonly demand:DemandLedgerV1;
 private readonly workers=new Map<string,Worker>();
 private readonly reserved=new Map<string,number>();
 private readonly fleetRuns=new Map<string,Map<string,number>>();private readonly unplaced=new Map<string,number>();private readonly behind:BehindWorkersV1;private readonly failing:FailingWorkersV1;private readonly counters={queued:0,executing:0,completed:0,cached:0,failed:0,cancelled:0,retried:0,deduplicated:0,refused:0,offloadRejected:0,cancelledQueued:0,cancelledExecuting:0,workersReused:0,sweepStalls:0,restored:0,resumed:0};
 private readonly pendingRestore=new Set<Operation>();
 private readonly preparing=new Map<Operation,AbortController>();
 private readonly maximumPreparing:number;
 private readonly inputs:OperationInputLeasesV1;
 private readonly passes:SchedulerDrainPassesV1;
 private readonly unleased=new Set<Operation>();
 private renewing=false;
 private closed=false;
 private holdUntil=0;
 private readonly waits:number[]=[];
 private readonly durations=new Map<string,number[]>();
 private lastTick=0;
 readonly load:RemoteExecutionLoadTableV1;
 private readonly clock:()=>number;
 private timer?:ReturnType<typeof setInterval>;
 readonly startedAt:string;

 readonly options:RemoteExecutionSchedulerOptionsV1;private readonly cooldowns:RefusalCooldownsV1;private readonly keepAliveMilliseconds:number;private readonly cancelGraceMilliseconds:number;private readonly stuckMilliseconds:number;private readonly chargeRampMilliseconds:number;private readonly resumeGraceMilliseconds:number;private readonly operationLingerMilliseconds:number;private readonly busyLeaseFactor:number; constructor(options:RemoteExecutionSchedulerOptionsV1){this.options=options;
  const server=readRemoteExecutionPolicyV1().server;this.operationLingerMilliseconds=(options.operationLingerSeconds??server.operationLingerSeconds)*1000;this.busyLeaseFactor=options.busyLeaseFactor??server.busyLeaseFactor;this.keepAliveMilliseconds=(options.keepAliveSeconds??server.keepAliveSeconds)*1000;this.cancelGraceMilliseconds=(options.cancelGraceSeconds??server.cancelGraceSeconds)*1000;this.stuckMilliseconds=(options.stuckSeconds??server.stuckSeconds)*1000;this.chargeRampMilliseconds=(options.chargeRampSeconds??server.chargeRampSeconds)*1000;this.resumeGraceMilliseconds=(options.resumeGraceSeconds??server.resumeGraceSeconds)*1000;
  this.clock=options.now??Date.now;this.behind=new BehindWorkersV1(this.clock);this.failing=new FailingWorkersV1(this.clock);this.cooldowns=new RefusalCooldownsV1({baseSeconds:options.refusalCooldownSeconds,maximumSeconds:options.refusalMaximumSeconds??server.refusalMaximumSeconds,factor:options.refusalFactor??server.refusalFactor,replicaWaitSeconds:options.replicaWaitSeconds??server.replicaWaitSeconds,revalidateSeconds:options.refusalRevalidateSeconds??server.refusalRevalidateSeconds,kindMaximumSeconds:server.refusalKindMaximumSeconds,scopes:options.refusalScopes??server.refusalScopes as RefusalCooldownPolicyV1["scopes"]},this.clock);this.startedAt=new Date(this.clock()).toISOString();this.load=new RemoteExecutionLoadTableV1(options.loadExpireSeconds*1000,this.clock);this.inputs=new OperationInputLeasesV1(options.content,(options.inputLeaseRenewSeconds??server.inputLeaseRenewSeconds)*1000,this.clock);
  this.maximumPreparing=options.maximumPreparing??server.maximumPreparing;
  this.passes=new SchedulerDrainPassesV1({ledger:options.passes,marks:nowMs=>options.drains?.(nowMs),leaving:id=>this.workers.get(id)?.draining===true,running:()=>new Set([...this.operations.values()].filter(operation=>operation.stage==="EXECUTING").map(operation=>operation.id)),now:this.clock});
  this.demand=new DemandLedgerV1(server.demandWindowSeconds*1000,server.demandMaximumEntries);
  this.completedReplay=options.completedReplay??server.completedReplay;
  this.resultPublication=options.resultPublication??server.resultPublication;
  const every=options.sweepMilliseconds??1000;
  this.lastTick=this.clock();
  options.ledger?.bind(()=>this.persistent());
  if(every>0){this.timer=setInterval(()=>{this.tick(every);},every);this.timer.unref();}
  if(options.restore!==undefined)this.restore(options.restore);
 }

 /** 🫀️ One beat of the sweep timer: when the timer came back much later than its interval, this process was stalled (the machine is starved), the heartbeats of the workers wait unread in the socket queue and their last-seen marks are stale through no fault of theirs, so that beat judges no worker and only counts the stall; the next beat judges on fresh marks. */
 tick(every:number):void{const now=this.clock(),stalled=now-this.lastTick>every*5;this.lastTick=now;if(stalled)this.counters.sweepStalls++;this.sweep(stalled);}

 private emit(stage:RemoteExecutionSchedulerEventV1["stage"],detail:string):void{this.options.onEvent?.({stage,detail});}
 private touch(operation:Operation):void{operation.version++;for(const wake of operation.subscribers)wake();this.options.onChange?.();}
 private snapshot(operation:Operation):RemoteExecutionSnapshotV1{return Object.freeze({name:`operations/${operation.id}`,instance:operation.instance,action:operation.action,stage:operation.stage,...(operation.outcome?{outcome:operation.outcome}:operation.lastRefusals===undefined?{}:{refusals:[...operation.lastRefusals.values()]})});}
 private label(operation:Operation):string{return `${operation.action.hash.slice(0,12)}/${operation.action.size}`;}

 private evictCompleted(id:string,entry:CompletedReplayEntryV1):void{
  this.completed.delete(id);
  this.completedBytes-=entry.bytes;
 }

 private completedSnapshot(id:string):RemoteExecutionSnapshotV1|undefined{
  const entry=this.completed.get(id);
  if(entry===undefined)return undefined;
  if(entry.expiresAt>this.clock())return entry.snapshot;
  this.evictCompleted(id,entry);
 }

 private retainCompleted(operation:Operation,outcome:RemoteExecutionOutcomeV1):void{
  const {status,actionResult,worker}=outcome;
  const bytes=128+2*(operation.id.length+operation.instance.length+operation.action.hash.length+status.message.length+worker.length)
   +(outcome.refusal===undefined?0:2*JSON.stringify(outcome.refusal).length)+(status.missing?.reduce((total,digest)=>total+64+2*digest.hash.length,0)??0)+(actionResult?.byteLength??0);
  const {maximumEntries,maximumBytes,seconds}=this.completedReplay;
  if(bytes>maximumBytes)return;
  for(const [id,entry] of this.completed){
   if(this.completed.size<maximumEntries&&this.completedBytes+bytes<=maximumBytes)break;
   this.evictCompleted(id,entry);
  }
  const snapshot=this.snapshot(operation);
  const compact=actionResult!==null&&actionResult.buffer.byteLength!==actionResult.byteLength
   ?Object.freeze({...snapshot,outcome:{...outcome,actionResult:new Uint8Array(actionResult)}}):snapshot;
  this.completed.set(operation.id,{snapshot:compact,expiresAt:this.clock()+seconds*1000,bytes,...retainedRustOperationV1(operation.platform)&&operation.submittedBy!==undefined?{owner:operation.submittedBy}:{}});
  this.completedBytes+=bytes;
 }

 private publishResult(operation:Operation,data:Uint8Array):void{
  const {key,instance,action:{hash}}=operation,{maximumConcurrent,maximumBytes,seconds}=this.resultPublication;
  const bytes=data.buffer.byteLength;
  if(this.closed||this.publishing.has(key)||this.publishing.size>=maximumConcurrent||this.publishingBytes+bytes>maximumBytes)return;
  const cancel=new AbortController();
  const done=Promise.resolve().then(()=>withDeadline(seconds*1000,cancel.signal,signal=>{
   signal.throwIfAborted();
   return this.options.content.writeActionResult(instance,hash,data,signal);
  })).catch(()=>undefined).finally(()=>{this.publishing.delete(key);this.publishingBytes-=bytes;});
  this.publishing.set(key,{data,cancel,done});
  this.publishingBytes+=bytes;
 }

 /** 📥️ Reads the action cache: a result whose write has been admitted and is still in progress, else a stored one whose outputs are all still in the content store. */
 async readActionResult(instance:string,hash:string,signal:AbortSignal):Promise<Uint8Array|undefined>{
  signal.throwIfAborted();
  const publishing=this.publishing.get(`${instance}|${hash}`)?.data;
  if(publishing)return publishing;
  const stored=await this.options.content.readActionResult(instance,hash,signal);
  return stored&&await cachedResultCompleteV1(this.options.content,instance,stored,signal)?stored:undefined;
 }

 /** 🙅️ Ends an operation that no machine may or can take now: it counts as declined (`offloadRejected`) and never as failed, so `failed` tells of work that went wrong. */
 private decline(operation:Operation,outcome:RemoteExecutionOutcomeV1):void{operation.declined=true;this.finish(operation,outcome);}

 private finish(operation:Operation,outcome:RemoteExecutionOutcomeV1):void{
  if(operation.stage==="COMPLETED")return;
  operation.stage="COMPLETED";operation.outcome=outcome;this.preparing.get(operation)?.abort();this.inputs.release(operation.id);
  const index=this.queue.indexOf(operation);if(index>=0)this.queue.splice(index,1);
  if(operation.worker){this.workers.get(operation.worker)?.running.delete(`${operation.id}.${operation.attempt}`);}
  if(operation.lingerTimer){clearTimeout(operation.lingerTimer);delete operation.lingerTimer;}
  this.pendingRestore.delete(operation);
  this.byKey.delete(operation.key);
  this.operations.delete(operation.id);
  if(!this.closed)this.retainCompleted(operation,outcome);
  if(outcome.cached)this.counters.cached++;
  else if(outcome.status.code===0)this.counters.completed++;
  else if(outcome.status.code===1)this.counters.cancelled++;
  else if(operation.declined===true)this.counters.offloadRejected++;
  else this.counters.failed++;
  if(operation.startedAt!==undefined&&!outcome.cached&&outcome.status.code===0){const key=gateOf(operation)??"action",rows=this.durations.get(key)??[];rows.push(Math.max(0,this.clock()-operation.startedAt));if(rows.length>DURATION_SAMPLES)rows.shift();this.durations.set(key,rows);}
  this.emit("completed",`${this.label(operation)} code ${outcome.status.code}${outcome.cached?" cached":""}`);
  this.touch(operation);
  this.dispatch();
 }

 private async prepare(operation:Operation,skipCache:boolean,signal:AbortSignal):Promise<void>{
  try{
   const bytes=await this.options.content.read(operation.instance,operation.action,signal);
   signal.throwIfAborted();
   if(!bytes)return this.finish(operation,{status:MISSING(operation.action),actionResult:null,cached:false,worker:""});
   const action=decodeProtobufV1(REAPI_V1.action,bytes);
   let platform:{name:string;value:string}[]=action.platform?.properties??[];
   if(platform.length===0&&action.command_digest){
    const commandDigest=remoteExecutionDigestV1(action.command_digest.hash,action.command_digest.size_bytes),command=await this.options.content.read(operation.instance,commandDigest,signal);
    signal.throwIfAborted();
    if(!command)return this.finish(operation,{status:MISSING(commandDigest),actionResult:null,cached:false,worker:""});
    platform=decodeProtobufV1(REAPI_V1.command,command).platform?.properties??[];
   }
   const taken=schedulerDrainPassTakenV1(platform);if(taken.digest!==undefined)operation.passDigest=taken.digest;
   operation.platform=taken.platform;operation.key=`${operation.instance}|${operation.action.hash}`;
   const requester=remoteExecutionControlV1(operation.platform,"semio-origin");
   const retainedRust=retainedRustOperationV1(operation.platform);
   if(retainedRust&&(operation.submittedBy===undefined||requester!==operation.submittedBy||action.do_not_cache!==true))return this.finish(operation,{status:{code:7,message:"Authenticated origin and non-cacheable action required for retained Rust"},actionResult:null,cached:false,worker:""});
   if(action.do_not_cache===true)operation.doNotCache=true;
   if(operation.submittedBy!==undefined&&requester!==undefined&&requester!==operation.submittedBy)return this.finish(operation,{status:{code:7,message:"The origin property differs from the authenticated submitter"},actionResult:null,cached:false,worker:""});
   if(requester!==undefined)operation.requester=requester;
   else if(operation.submittedBy!==undefined&&remoteExecutionControlV1(operation.platform,"semio-offload")!==undefined)operation.requester=operation.submittedBy;
   operation.offload=remoteExecutionControlV1(operation.platform,"semio-offload")==="if-idle";operation.peakMegabytes=remoteExecutionPeakMegabytesV1(operation.platform);{const klass=gateOf(operation);if(klass!==undefined)operation.peakMegabytes=remoteExecutionNeedMegabytesV1(klass,operation.peakMegabytes);}
   const seconds=action.timeout?Math.ceil(Number(action.timeout.seconds)+Number(action.timeout.nanos)/1e9):0;
   operation.timeoutSeconds=seconds>0?Math.min(seconds,remoteExecutionActionCeilingSecondsV1(operation.platform,this.options.maximumActionSeconds)):Math.min(this.options.defaultActionSeconds,this.options.maximumActionSeconds);
   if(!skipCache&&!operation.doNotCache){
    const cached=await this.readActionResult(operation.instance,operation.action.hash,signal).catch(()=>undefined);
    signal.throwIfAborted();
    if(cached){
     try{decodeProtobufV1(REAPI_V1.actionResult,cached);this.emit("cached",this.label(operation));return this.finish(operation,{status:OK,actionResult:cached,cached:true,worker:""});}catch{}
    }
   }
   if(operation.stage!=="CACHE_CHECK")return;
   const now=this.clock();
   this.countFleetRun(operation);if(this.declinedByDrain(operation))return;
   if(operation.offload&&(this.reserved.get(operation.requester??"")??0)<=now){
    const view=this.view(operation),workers=this.viewsFor(operation),idle=placementIdleCountV1(view,workers,this.load,now);
    if(idle.candidates===0){
     const standing=placementStandingV1(view,workers,this.load,now),pinned=standing.pin,excluded=placementStandingPinClauseV1(standing);
     const counts=`${standing.workers} workers, ${standing.compatible} compatible${pinned===undefined?"":` (pinned to ${pinned})`}, ${standing.headroom} with headroom, ${idle.candidates} eligible${excluded===undefined?"":`; ${excluded}`}`;
     const why=this.declinedWhy(operation,standing),retryAfterMs=placementFreeInMillisecondsV1(view,workers,this.load,now,worker=>this.runsOf(worker.id));
     if(operation.requester!==undefined)this.demand.record(operation.requester,operation.action.hash,now,pinned);
     const row=pinned===undefined?undefined:standing.rows.find(item=>item.key===pinned),refusal=pinned===undefined?undefined:refusalOfV1("excluded",row?.state??"open",{worker:pinned,...row?.have!==undefined&&row.need!==undefined?{measured:row.have,needed:row.need}:{}});
     this.emit("declined",`${this.label(operation)}: ${counts}, requester ${operation.requester??"unknown"}${why}`);
     return this.decline(operation,{status:{...DECLINED,message:`No compatible worker can accept this action (${counts})${why}`},actionResult:null,cached:false,worker:"",...retryAfterMs===undefined?{}:{retryAfterMs:Math.round(retryAfterMs)},...refusal===undefined?{}:{refusal}});
    }
   }
   if(operation.requester!==undefined&&!placementAnyCandidateV1(this.view(operation,false),this.viewsFor(operation),this.load))return this.finish(operation,{status:FAILED_BACK("No other machine can take the action"),actionResult:null,cached:false,worker:""});
   if(operation.requester!==undefined)this.load.count(operation.requester,"offloadedOut");
   const inputOwner=operation.id;
   const absent=await this.inputs.hold(inputOwner,operation.instance,operation.action,bytes,signal);
   if(signal.aborted||operation.stage!=="CACHE_CHECK"){this.inputs.release(inputOwner);return;}
   if(absent.length>0){this.emit("refused",`${this.label(operation)}: ${absent.length} input blobs missing`);return this.finish(operation,{status:MISSING(...absent),actionResult:null,cached:false,worker:""});}
   if(this.queue.length>=this.options.maximumQueued)return this.finish(operation,{status:{code:8,message:"Execution queue is full"},actionResult:null,cached:false,worker:""});
   if(operation.requester!==undefined)this.demand.settle(operation.requester,this.pinOf(operation));
   operation.stage="QUEUED";operation.queuedAt=this.clock();this.queue.push(operation);this.counters.queued++;this.touch(operation);this.dispatch();
  }catch(error){
   if(signal.aborted)return;
   const failure=schedulerPreparationFailureV1(error);this.finish(operation,{status:{code:14,message:failure.message},actionResult:null,cached:false,worker:"",failurePhase:failure.phase});
  }
 }

 /** 🚰️ The drain mark of the worker `key` that holds now (see `🚰️drain`). */
 private drainOf(key:string):SchedulerDrainV1|undefined{return this.options.drains?.(this.clock()).get(key);}

 /** 🤲️ Until when the mark of the worker `key` is lent open now, `undefined` while it holds. */
 private lentUntil(key:string):number|undefined{const drains=this.options.drains?.(this.clock());return drains===undefined?undefined:schedulerLentUntilV1(drains,key);}

 /** 🤲️ The workers as this action sees them: a lent mark is lifted for a compile unit or a plain action (`lentViewV1`), any mark for the job whose pass names the machine (`🚰️drain/🎟️pass`). */
 private viewsFor(operation:Operation):readonly PlacementWorkerV1[]{const views=this.views();return plainActionV1(operation)?views.map(lentViewV1):views.map(worker=>this.passes.view(operation,worker));}
 /** 🎟️ The machine whose mark the pass of this operation lifts now. */
 private passedPin(operation:Operation):string|undefined{const found=operation.passDigest===undefined?undefined:this.views().find(worker=>this.passes.view(operation,worker)!==worker);return found===undefined?undefined:placementKeyV1(found);}

 /** 🚪️ Whether a held class may still go to a machine: it is opened there, the machine is registered and takes work (or the job has a pass for it), and the job is tied to no other. */
 private openedFor(klass:string|undefined,pin:string|undefined,passed:string|undefined):boolean{
  return [...this.workers.values()].some(({registration:{origin}})=>(pin===undefined||pin===origin)&&(origin===passed||this.drainOf(origin)===undefined)&&this.drainOf(schedulerOpenedClassV1(klass,origin)??"")!==undefined);
 }

 /** 🔢️ Counts and logs a fleet run once when it arrives: its kind, who asked and for which machine, and the held class it is let through. */
 private countFleetRun(operation:Operation):void{
  const run=schedulerFleetRunOfActionV1(operation.platform);
  if(run===undefined)return;
  const from=operation.requester??"unknown",kinds=this.fleetRuns.get(from)??new Map<string,number>(),held=run.counted===undefined?undefined:this.drainOf(schedulerHeldClassV1(run.counted)??"");
  this.fleetRuns.set(from,kinds.set(run.kind,(kinds.get(run.kind)??0)+1));
  this.emit("fleet-run",`${this.label(operation)}: ${run.kind}, requester ${from}, for ${this.pinOf(operation)??"any machine"}${held===undefined?"":`; ${run.counted} is held back, this run is only counted / ${run.counted} ist gesperrt, dieser Lauf wird nur gezählt`}`);
 }

 /** 🚪️ The machines a held class is opened on now, those that take no work at all left out. */
 private openOrigins(klass:string):readonly string[]{return [...this.options.drains?.(this.clock()).keys()??[]].flatMap(mark=>{const row=schedulerOpeningOfMarkV1(mark);return row?.klass===klass&&this.drainOf(row.origin)===undefined?[row.origin]:[];}).sort();}

 /** 🚰️ Work of a class held back from every worker, and work tied to a drained worker (a compile unit or a plain action only while its mark is not lent open), is told so at once, with the end and the reason of the mark; `true` when the operation ended so. What a worker already runs is not looked at here and finishes. */
 private declinedByDrain(operation:Operation):boolean{
  const klass=heldClassOf(operation),name=schedulerHeldClassV1(klass),hold=name===undefined?undefined:this.drainOf(name),passed=this.passedPin(operation);
  if(hold!==undefined&&!this.openedFor(klass,this.pinOf(operation),passed)){
   const open=this.openOrigins(klass!),why=schedulerDrainBothV1(open.length===0?"held":"heldOpen",{klass:klass!,until:schedulerDrainTimeV1(hold.untilMs),reason:hold.reason,open:open.join(", ")});
   this.emit("declined",`${this.label(operation)}: ${why}, requester ${operation.requester??"unknown"}`);
   this.decline(operation,{status:{...DECLINED,message:why},actionResult:null,cached:false,worker:"",refusal:refusalOfV1("excluded","drained",{said:why})});
   return true;
  }
  const pin=this.pinOf(operation),drain=pin===undefined||pin===passed?undefined:this.drainOf(pin);
  if(pin===undefined||drain===undefined||plainActionV1(operation)&&this.lentUntil(pin)!==undefined)return false;
  const variables={until:schedulerDrainTimeV1(drain.untilMs),reason:drain.reason},why=schedulerDrainBothV1("drained",variables);
  this.emit("declined",`${this.label(operation)}: ${pin} ${why}, requester ${operation.requester??"unknown"}`);
  this.decline(operation,{status:{...DECLINED,message:`No compatible worker can accept this action (pinned to ${pin}; ${pin} excluded by drained): ${why}`},actionResult:null,cached:false,worker:"",refusal:refusalOfV1("excluded","drained",{worker:pin,said:why})});
  return true;
 }

 /** 🚰️ A queued job that any worker may take keeps waiting while every compatible worker is drained, and its requester reads that in the reasons of the operation, with the earliest end; the rows leave with the marks. */
 private statingDrains(operation:Operation):void{
  if(this.options.drains===undefined)return;
  const view=this.view(operation,false),required=placementRequiredV1(view.platform,view.requester===undefined?undefined:this.load.get(view.requester)),fit=this.viewsFor(operation).filter(worker=>placementCompatibleV1(view,worker,required,this.clock()));
  const marks=fit.length>0&&fit.every(worker=>worker.drained!==undefined)?fit.map(worker=>[placementKeyV1(worker),worker.drained!] as const):[],earliest=Math.min(...marks.map(([,mark])=>mark.untilMs));
  const wanted=new Map(marks.map(([key,mark])=>{const variables={earliest:schedulerDrainTimeV1(earliest),until:schedulerDrainTimeV1(mark.untilMs),reason:mark.reason};return [key,schedulerDrainBothV1("allDrained",variables)] as const;}));
  const last=operation.lastRefusals??new Map<string,SchedulingRefusalV1>(),stale=[...last].filter(([key,row])=>row.predicate==="drained"&&!wanted.has(key)),fresh=[...wanted].filter(([key,said])=>last.get(key)?.said!==said);
  if(stale.length===0&&fresh.length===0)return;
  for(const [key] of stale)last.delete(key);
  for(const [key,said] of fresh)last.set(key,refusalOfV1("excluded","drained",{worker:key,said},true));
  operation.lastRefusals=last;
  if(fresh.length>0)this.emit("declined",`${this.label(operation)} waits: ${fresh[0]![1]}`);
  this.touch(operation);
 }

 /** 📌️ The machine an operation is pinned to (the value of its pin property), `undefined` when any compatible worker may take it. */
 private pinOf(operation:Operation):string|undefined{return operation.platform.find(row=>row.name===OFFLOAD_POLICY_V1.property.pin)?.value;}

 /** 📣️ What wants the worker `workerId` now: the operations queued that it may take, the ones pinned to it and the operations declined for lack of room within the window (`Demand` of the schema); `undefined` when nothing does. The answer of its heartbeat carries it, so the automation of a ready worker yields to remote operations instead of holding the room the scheduler counts.
  * @see ./📣️demand/🟦️.ts */
 demandOf(workerId:string):RemoteExecutionDemandV1|undefined{
  const worker=this.workers.get(workerId);
  if(worker===undefined||lentViewV1(this.workerView(worker)).drained!==undefined)return undefined;
  const now=this.clock(),origin=worker.registration.origin,marked=this.workerView(worker),mine=lentViewV1(marked);
  const queued=this.queue.filter(operation=>operation.stage==="QUEUED").map(operation=>({...operation.requester===undefined?{}:{requester:operation.requester},...this.pinOf(operation)===undefined?{}:{pin:this.pinOf(operation)!},eligible:(marked.lent===undefined||plainActionV1(operation))&&placementStandingV1(this.view(operation,false),[mine],this.load,now).rows.some(row=>row.key===placementKeyV1(mine)&&row.state!=="platform"&&row.state!=="requester"&&row.state!=="tried"&&row.state!=="absent"&&row.state!=="reserved")?[origin]:[]}));
  const counts=remoteDemandOfV1(origin,{nowMs:now,windowMilliseconds:this.demand.window,declined:remoteExecutionCoordinatorV1(origin)?[]:this.demand.live(now),queued});
  return counts.queued+counts.pinned+counts.declined===0?undefined:Object.freeze({version:1 as const,...counts,windowSeconds:Math.round(this.demand.window/1000)});
 }

 /** 📣️ Takes a requester's report that an operation of it found no room (it asked the load table and no worker had the memory): it counts as declined demand for the window, once per requester and operation. */
 reportDemand(report:RemoteExecutionDemandReportV1):void{this.demand.record(report.requester,report.operation,this.clock(),report.pin);}

 /** 📌️ Whether the operation is bound to one machine (its platform names the pin): it waits for that machine and never moves. */
 private pinned(operation:Operation):boolean{return operation.platform.some(row=>row.name===OFFLOAD_POLICY_V1.property.pin);}

 /** ⏳️ How long an operation without a subscriber keeps running: a remote operation (a build of minutes to hours) rides out a scheduler hand-over or a load stall of its requester for `operationLingerSeconds`, a one-unit offload for `lingerSeconds`. */
 private lingerOf(operation:Operation):number{return operation.platform.some(row=>row.name===REMOTE_OPERATION_PROPERTY_V1)?Math.max(this.operationLingerMilliseconds,this.options.lingerSeconds*1000):this.options.lingerSeconds*1000;}

 private attach(operation:Operation,wake:()=>void):void{
  operation.subscribers.add(wake);
  if(operation.lingerTimer){clearTimeout(operation.lingerTimer);delete operation.lingerTimer;}
  if(operation.cancelRequested&&operation.stage==="EXECUTING"){
   operation.cancelRequested=false;delete operation.cancelRequestedAt;
   if(operation.worker)this.workers.get(operation.worker)?.cancel.delete(`${operation.id}.${operation.attempt}`);
  }
 }

 private detach(operation:Operation,wake:()=>void):void{
  operation.subscribers.delete(wake);
  if(operation.subscribers.size>0||operation.stage==="COMPLETED"||this.closed)return;
  operation.lingerTimer=setTimeout(()=>{this.cancel(operation);},this.lingerOf(operation));
  operation.lingerTimer.unref();
 }

 /** 🙈️ Counts, for an operation that leaves the queue without a machine, how every machine stood at that moment: a machine with room that has no open poll counts as `not-asking` under its name, any other by its standing (`placementStandingV1`). */
 private countUnplaced(operation:Operation):void{
  const asking=new Set([...this.workers.values()].filter(worker=>worker.waiter!==undefined).map(worker=>placementKeyV1({origin:worker.registration.origin,name:worker.registration.name})));
  for(const row of placementStandingV1(this.view(operation),this.viewsFor(operation),this.load,this.clock()).rows){
   const why=row.state!=="open"?row.state:asking.has(row.key)?"open":`${row.key} not-asking`;
   this.unplaced.set(why,(this.unplaced.get(why)??0)+1);
  }
 }

 /** 🙈️ Why operations left the queue without a machine, machine by operation, the most frequent reasons first (see {@link countUnplaced}). */
 unplacedWhy(maximum:number=8):string{return [...this.unplaced].sort((left,right)=>right[1]-left[1]).slice(0,maximum).map(([why,count])=>`${why} ${count}`).join(", ");}

 private cancel(operation:Operation):void{
  if(operation.stage==="COMPLETED"||operation.subscribers.size>0)return;
  if(operation.stage==="EXECUTING")this.counters.cancelledExecuting++;else{this.counters.cancelledQueued++;if(operation.stage==="QUEUED")this.countUnplaced(operation);}
  if(operation.stage==="EXECUTING"&&operation.worker){
   const worker=this.workers.get(operation.worker);
   if(worker){operation.cancelRequested=true;worker.cancel.add(`${operation.id}.${operation.attempt}`);operation.cancelRequestedAt=this.clock();worker.waiter?.({version:1,task:null,cancel:[...worker.cancel],known:true});delete worker.waiter;return;}
  }
  this.finish(operation,{status:{code:1,message:"Cancelled: no client waits for the result"},actionResult:null,cached:false,worker:operation.worker??""});
 }

 private async *watch(operation:Operation,signal:AbortSignal):AsyncGenerator<RemoteExecutionSnapshotV1>{
  let wake:()=>void=()=>{},seen=-1,beat=false;
  const changed=():void=>{wake();},aborted=():void=>{wake();};
  this.attach(operation,changed);
  signal.addEventListener("abort",aborted,{once:true});
  try{
   for(;;){
    if(operation.version!==seen||beat){seen=operation.version;beat=false;const shown=this.snapshot(operation);yield shown;if(shown.stage==="COMPLETED")return;}
    if(signal.aborted||this.closed)return;
    let timer:ReturnType<typeof setTimeout>|undefined;
    await new Promise<void>(resolve=>{wake=resolve;timer=setTimeout(()=>{beat=true;resolve();},this.keepAliveMilliseconds);if(operation.version!==seen||signal.aborted)resolve();});
    clearTimeout(timer);
   }
  }finally{signal.removeEventListener("abort",aborted);this.detach(operation,changed);}
 }

 /** 🚀️ Submits an action (or joins the identical one already in flight) and streams its operation snapshots until it completes or the caller goes away. */
 execute(request:Readonly<{instance:string;action:RemoteExecutionDigestV1;skipCacheLookup:boolean;submittedBy?:string}>,signal:AbortSignal):AsyncGenerator<RemoteExecutionSnapshotV1>{
  if(this.closed)return this.rejected(request,FAILED_BACK("Execution scheduler is closed"));
  const key=`${request.instance}|${request.action.hash}`,existing=this.byKey.get(key);
  if(existing&&existing.stage!=="COMPLETED"){
   if(existing.submittedBy!==request.submittedBy&&(existing.stage==="CACHE_CHECK"||existing.adopted===true||retainedRustOperationV1(existing.platform)))return this.rejected(request,{code:7,message:"An active action belongs to another authenticated submitter"});
   this.counters.deduplicated++;return this.watch(existing,signal);
  }
  if(this.preparing.size>=this.maximumPreparing){
   this.counters.failed++;
   return this.rejected(request,{code:8,message:OFFLOAD_PREPARATION_FULL_V1});
  }
  const operation:Operation={id:randomUUID(),instance:request.instance,action:request.action,key,platform:[],timeoutSeconds:this.options.defaultActionSeconds,stage:"CACHE_CHECK",version:0,createdAt:this.clock(),queuedAt:this.clock(),attempt:1,failures:0,tried:new Set(),offload:false,subscribers:new Set(),cancelRequested:false,...(request.submittedBy===undefined?{}:{submittedBy:request.submittedBy})};
  const preparation=new AbortController();
  this.preparing.set(operation,preparation);
  this.operations.set(operation.id,operation);this.byKey.set(key,operation);this.emit("submitted",this.label(operation));
  const watching=this.watch(operation,signal);
  void this.prepare(operation,request.skipCacheLookup,preparation.signal).finally(()=>{this.preparing.delete(operation);});
  return watching;
 }

 private rejected(request:Readonly<{instance:string;action:RemoteExecutionDigestV1}>,status:RemoteExecutionTaskStatusV1):AsyncGenerator<RemoteExecutionSnapshotV1>{
  return this.one({name:`operations/${randomUUID()}`,instance:request.instance,action:request.action,stage:"COMPLETED",outcome:{status,actionResult:null,cached:false,worker:""}});
 }

 private async *one(snapshot:RemoteExecutionSnapshotV1):AsyncGenerator<RemoteExecutionSnapshotV1>{yield snapshot;}

 /** 🔁️ Re-attaches to a known operation (`WaitExecution`). */
 wait(name:string,signal:AbortSignal,principal?:string):AsyncGenerator<RemoteExecutionSnapshotV1>|undefined{
  const id=name.replace(/^operations\//u,""),operation=this.operations.get(id);
  if(operation!==undefined){
   if(operation.submittedBy!==principal&&(operation.stage==="CACHE_CHECK"||retainedRustOperationV1(operation.platform)))return undefined;
   return this.watch(operation,signal);
  }
  const owner=this.completed.get(id)?.owner;
  if(owner!==undefined&&owner!==principal)return undefined;
  const completed=this.completedSnapshot(id);
  return completed===undefined?undefined:this.one(completed);
 }

 /** 📓️ The operations that are not finished, as the journal keeps them (see `📓️journal`): queued ones and executing ones with the machine that runs them. An operation still being prepared (cache check) is not kept: its requester submits it again. */
 journal():readonly SchedulerJournalRowV1[]{
  const rows:SchedulerJournalRowV1[]=[];
  for(const operation of this.operations.values()){
   if(operation.stage!=="QUEUED"&&operation.stage!=="EXECUTING")continue;
   const worker=operation.worker===undefined?operation.restoredWorker:(()=>{const found=this.workers.get(operation.worker!);return found===undefined?undefined:{name:found.registration.name,origin:found.registration.origin};})();
   rows.push({id:operation.id,instance:operation.instance,action:operation.action,platform:operation.platform,timeoutSeconds:operation.timeoutSeconds,stage:operation.stage,attempt:operation.attempt,failures:operation.failures,offload:operation.offload,...operation.doNotCache?{doNotCache:true}:{},...operation.requester===undefined?{}:{requester:operation.requester},...operation.submittedBy===undefined?{}:{submittedBy:operation.submittedBy},...operation.peakMegabytes===undefined?{}:{peakMegabytes:operation.peakMegabytes},...operation.stage==="EXECUTING"&&operation.startedAt!==undefined?{runningMilliseconds:Math.max(0,this.clock()-operation.startedAt)}:{},...worker===undefined?{}:{worker}});
  }
  return rows;
 }

 private handoff:Promise<void>|undefined;

 /** 🤝️ Tells the scheduler that the process it replaces is about to hand over its final operation table (see `📓️journal`): until `until` settles, a requester that asks for an operation by a name this scheduler does not know yet may wait for the table instead of being told that the operation is lost. */
 expectHandoff(until:Promise<unknown>):void{
  const mine=until.then(()=>undefined,()=>undefined).finally(()=>{if(this.handoff===mine)this.handoff=undefined;});
  this.handoff=mine;
 }

 /** 🤝️ The wait for the final table of the replaced process, `undefined` when none is expected. */
 handoffPending():Promise<void>|undefined{return this.handoff;}

 /** ♻️ Takes the operation table of the process this scheduler replaces: every row is known again under its own name (a requester that re-attaches by name, or submits the same action again, joins it), an executing one waits for its worker (the worker registers again with the task it kept running; nothing is placed on that machine meanwhile, for at most `resumeGraceSeconds`; every other machine takes work at once, and a machine that returns without the task gives it back to the queue at once, and an action whose worker never returns is queued then), a queued one waits for its requester (it is cancelled after the linger time when nobody comes back). */
 restore(rows:readonly SchedulerJournalRowV1[]):number{
  const now=this.clock();let count=0;
  for(const row of rows){
   const key=`${row.instance}|${row.action.hash}`;
   if(this.byKey.has(key)||this.operations.has(row.id)||this.completedSnapshot(row.id)!==undefined)continue;
   const operation:Operation={id:row.id,instance:row.instance,action:row.action,key,platform:row.platform.map(property=>({name:property.name,value:property.value})),timeoutSeconds:row.timeoutSeconds,stage:row.stage,version:0,createdAt:now,queuedAt:now,attempt:row.attempt,failures:row.failures,tried:new Set(),offload:row.offload,subscribers:new Set(),cancelRequested:false,...row.doNotCache===true||retainedRustOperationV1(row.platform)?{doNotCache:true}:{},...row.requester===undefined?{}:{requester:row.requester},...row.submittedBy===undefined?{}:{submittedBy:row.submittedBy},...row.peakMegabytes===undefined?{}:{peakMegabytes:row.peakMegabytes}};
   if(row.stage==="EXECUTING"){operation.restored=true;operation.startedAt=now-(row.runningMilliseconds??0);if(row.worker!==undefined)operation.restoredWorker=row.worker;this.pendingRestore.add(operation);}
   else this.queue.push(operation);
   this.operations.set(operation.id,operation);this.byKey.set(key,operation);this.unleased.add(operation);
   operation.lingerTimer=setTimeout(()=>{this.cancel(operation);},this.lingerOf(operation)+this.resumeGraceMilliseconds);operation.lingerTimer.unref();
   this.counters.restored++;count++;
  }
  if(this.pendingRestore.size>0)this.holdUntil=now+this.resumeGraceMilliseconds;
  if(count>0)this.emit("restored",`${count} operation${count===1?"":"s"} from the journal, ${this.pendingRestore.size} waiting for their workers`);
  return count;
 }

 /** 👷️ Registers a worker. */
 register(registration:RemoteExecutionWorkerRegistrationV1):RemoteExecutionWorkerRegisteredV1{
  const known=[...this.workers.values()].find(worker=>worker.registration.name===registration.name&&worker.registration.origin===registration.origin);
  if(known){known.registration=registration;known.lastSeen=this.clock();this.counters.workersReused++;this.dispatch();return this.registered(known.id);}
  for(const older of [...this.workers.values()])if(older.registration.origin===registration.origin&&older.registration.name!==registration.name&&registration.startedMs!==undefined&&(older.registration.startedMs===undefined||older.registration.startedMs<registration.startedMs)){if(placementReplacedV1({running:older.running.size,lastSeenMs:older.lastSeen},this.clock())==="drain")older.draining=true;else this.drop(older,"worker-replaced");}
  const id=randomUUID();
  this.workers.set(id,{id,registration,lastSeen:this.clock(),running:new Set(),usage:new Map(),cancel:new Set(),announced:new Set(),draining:false,refused:0});
  for(const row of registration.resumed??[]){
   const dot=row.task.lastIndexOf("."),oldId=row.task.slice(0,dot),attempt=Number(row.task.slice(dot+1)),key=`${row.instance}|${row.action.hash}`,existing=this.byKey.get(key);
   const restored=this.operations.get(oldId);
   if(restored?.restored===true&&restored.stage==="EXECUTING"){
    if(retainedRustOperationV1(restored.platform)&&(restored.restoredWorker?.name!==registration.name||restored.restoredWorker?.origin!==registration.origin||restored.attempt!==attempt||restored.instance!==row.instance||restored.action.hash!==row.action.hash||restored.action.size!==row.action.size))continue;
    delete restored.restored;delete restored.restoredWorker;this.pendingRestore.delete(restored);restored.worker=id;restored.attempt=attempt;this.workers.get(id)!.running.add(row.task);this.counters.resumed++;this.emit("assigned",`${this.label(restored)} resumed on ${registration.name}`);this.touch(restored);continue;}
   if(existing&&(existing.stage==="EXECUTING"||existing.stage==="CACHE_CHECK"&&existing.submittedBy!==undefined||retainedRustOperationV1(existing.platform))||this.operations.has(oldId)||this.completedSnapshot(oldId)!==undefined)continue;
   if(existing){
    const index=this.queue.indexOf(existing);if(index>=0)this.queue.splice(index,1);
    this.preparing.get(existing)?.abort();
    this.inputs.move(existing.id,oldId);
    this.operations.delete(existing.id);existing.id=oldId;existing.attempt=attempt;existing.stage="EXECUTING";existing.worker=id;existing.startedAt=this.clock();if(existing.platform.length===0)existing.adopted=true;
    this.operations.set(oldId,existing);this.workers.get(id)!.running.add(row.task);this.touch(existing);
    this.emit("assigned",`${this.label(existing)} adopted from ${registration.name}`);continue;
   }
   const operation:Operation={id:oldId,instance:row.instance,action:row.action,key,platform:[],timeoutSeconds:this.options.defaultActionSeconds,stage:"EXECUTING",version:0,createdAt:this.clock(),queuedAt:this.clock(),attempt,failures:0,tried:new Set(),offload:false,subscribers:new Set(),cancelRequested:false,adopted:true,worker:id,startedAt:this.clock()};
   this.operations.set(oldId,operation);this.byKey.set(key,operation);this.unleased.add(operation);this.workers.get(id)!.running.add(row.task);
   operation.lingerTimer=setTimeout(()=>{this.cancel(operation);},this.lingerOf(operation));operation.lingerTimer.unref();
   this.emit("submitted",`${this.label(operation)} adopted from ${registration.name}`);
  }
  for(const operation of [...this.pendingRestore])if(operation.restoredWorker?.name===registration.name&&operation.restoredWorker.origin===registration.origin){this.pendingRestore.delete(operation);delete operation.restored;delete operation.restoredWorker;this.requeue(operation,"Its worker returned without the task",false);}
  this.emit("worker-joined",`${registration.name} ${registration.platform} x${registration.concurrency} ${registration.confinement==="full"?registration.sandbox:"unconfined"}`);
  this.dispatch();
  return this.registered(id);
 }

 /** 🪪️ The answer to a registration: a machine that registers again under the same name and origin (its heartbeat or its poll was told "unknown", or two of its loops raced) keeps its one entry and its id instead of leaving an orphan entry that nothing heartbeats and the lease then reports as lost. */
 private registered(id:string):RemoteExecutionWorkerRegisteredV1{
  this.passes.seen([...this.workers.values()].map(worker=>worker.registration));
  return {version:1,id,heartbeatSeconds:this.options.heartbeatSeconds,pollSeconds:this.options.pollSeconds,leaseSeconds:this.options.leaseSeconds,cache:this.options.cache,language:this.options.language};
 }

 /** 🏁️ Ends a drain: a worker replaced by a newer process of its origin that runs nothing any more leaves the roster (`worker-replaced`), so one origin never keeps two live registrations once its older process has finished. It stays while a cancellation is not yet told to it: an ended operation leaves the running set before the next heartbeat carries the cancel. */
 private retireDrained(worker:Worker):void{
  if(worker.draining&&worker.running.size===0&&worker.cancel.size===0&&this.workers.get(worker.id)===worker)this.drop(worker,"worker-replaced");
 }

 /** 👋️ Removes a worker; whatever it still runs is requeued. */
 deregister(workerId:string):void{
  const worker=this.workers.get(workerId);
  if(!worker)return;
  this.drop(worker,"worker-left");
 }

 private drop(worker:Worker,stage:"worker-left"|"worker-lost"|"worker-replaced"):void{
  this.workers.delete(worker.id);this.cooldowns.forget(placementKeyV1(this.workerView(worker)));this.behind.forget(placementKeyV1(this.workerView(worker)));this.failing.forget(placementKeyV1(this.workerView(worker)));
  worker.waiter?.({version:1,task:null,cancel:[],known:false});delete worker.waiter;
  this.emit(stage,worker.registration.name);
  for(const id of worker.running){
   const operation=this.operations.get(id.split(".")[0]!);
   if(operation&&operation.stage==="EXECUTING"&&`${operation.id}.${operation.attempt}`===id){operation.tried.add(placementKeyV1(this.workerView(worker)));this.requeue(operation,`Worker ${worker.registration.name} ${stage==="worker-replaced"?"was replaced by a restart":"left"}`,stage==="worker-lost");}
  }
  this.dispatch();
 }

 private workerView(worker:Worker):SchedulerWorkerViewV1{
  return {id:worker.id,name:worker.registration.name,origin:worker.registration.origin,properties:worker.registration.properties,concurrency:worker.registration.concurrency,running:worker.running.size,waiting:worker.waiter!==undefined,draining:worker.draining,...this.drained(worker),...this.cooled(worker),committedMegabytes:this.committedMegabytes(worker)};
 }
 /** 🚰️ A drain mark as the placement reads it: the worker is draining for a cause of its own, which neither drops it nor ends when it registers anew. */
 private drained(worker:Worker):Readonly<{draining?:true;leaving?:true;lent?:true;drained?:NonNullable<PlacementWorkerV1["drained"]>}>{
  const key=placementKeyV1({origin:worker.registration.origin,name:worker.registration.name}),mark=this.drainOf(key);
  return mark===undefined?{}:{draining:true,...worker.draining?{leaving:true as const}:{},...this.lentUntil(key)===undefined?{}:{lent:true as const},drained:{untilMs:mark.untilMs,reason:mark.reason}};
 }
 /** 🧊️ The refusal cool-downs of a worker as the placement reads them: the end of the worker-wide ones and the memory-class ones. */
 private cooled(worker:Worker):Pick<PlacementWorkerV1,"refusedUntilMs"|"cooldowns">{
  const rows=this.cooldowns.active(placementKeyV1({origin:worker.registration.origin,name:worker.registration.name}));
  return {refusedUntilMs:Math.max(0,...rows.filter(row=>row.scope==="worker").map(row=>row.untilMs)),cooldowns:rows.filter(row=>row.scope==="class").map(row=>({untilMs:row.untilMs,peakMegabytes:row.peakMegabytes}))};
 }
 /** ⏱️ The typical run time of a class of actions in milliseconds (the median of its last finished runs), `undefined` before enough runs finished. */
 private expectedMilliseconds(key:string):number|undefined{
  const rows=[...this.durations.get(key)??[]].sort((left,right)=>left-right);
  return rows.length<DURATION_MINIMUM?undefined:rows[Math.floor(rows.length/2)];
 }
 /** 🏃️ The actions a worker runs now for the prediction of when it frees room. */
 private runsOf(id:string):readonly PlacementRunV1[]{
  const worker=this.workers.get(id),now=this.clock();
  if(worker===undefined)return [];
  return [...worker.running].flatMap(task=>{
   const operation=this.operations.get(task.slice(0,task.lastIndexOf(".")));
   return operation===undefined?[]:[{megabytes:worker.usage.get(task)??operation.peakMegabytes??0,elapsedMs:Math.max(0,now-(operation.startedAt??now)),expectedMs:this.expectedMilliseconds(gateOf(operation)??"action")}];
  });
 }
 /** 🧷️ The workers a held class stays away from: all it is not opened on. */
 private heldFor(klass:string|undefined):readonly string[]{
  const name=schedulerHeldClassV1(klass);
  if(name===undefined||this.drainOf(name)===undefined)return [];
  return [...this.workers.values()].filter(({registration:{origin}})=>this.drainOf(schedulerOpenedClassV1(klass,origin)!)===undefined).map(worker=>placementKeyV1({origin:worker.registration.origin,name:worker.registration.name}));
 }
 private views():readonly SchedulerWorkerViewV1[]{return [...this.workers.values()].map(worker=>this.workerView(worker));}
 private view(operation:Operation,held:boolean=true):PlacementOperationV1{
  const now=this.clock(),holding=held?[...operation.holds??[]].filter(([key,hold])=>now<hold.untilMs&&hold.code===this.load.get(key)?.report.code).map(([key])=>key):[],asked=remoteExecutionAvoidV1(operation.platform),avoided=asked.length===0?[]:[...this.workers.values()].filter(worker=>asked.includes(worker.registration.name)||asked.includes(worker.registration.origin)).map(worker=>placementKeyV1({origin:worker.registration.origin,name:worker.registration.name}));
  return {id:operation.id,platform:operation.platform,tried:new Set([...operation.requester===undefined||this.pinned(operation)?[]:operation.tried,...holding,...held&&operation.requester!==undefined&&!this.pinned(operation)?this.behind.held(operation.requester,key=>this.load.get(key)?.report.code):[],...avoided,...this.heldFor(heldClassOf(operation)),...held&&!this.pinned(operation)?this.failing.held():[],...held?this.shunning(remoteExecutionWorkKindV1(operation.platform)):[]]),requester:operation.requester,submittedBy:operation.submittedBy,peakMegabytes:operation.peakMegabytes??0,...gateOf(operation)===undefined?{}:{needClass:gateOf(operation)!}};
 }
 /** 🚷️ The workers cooled down for this kind of work. */
 private shunning(kind:string):readonly string[]{
  return [...this.workers.values()].map(worker=>placementKeyV1({origin:worker.registration.origin,name:worker.registration.name})).filter(key=>this.cooldowns.shunned(key,kind));
 }
 /** 🧊️ Keeps a request off a worker that refused it because of the request itself (its replica was behind, its copy of the file differed). A momentary refusal never ends the asking: the worker is asked again once its reported code generation changed, else after a pause that starts at the replica wait and doubles `HOLD_DOUBLINGS` times; any other refusal is for good the second time. */
 private hold(operation:Operation,key:string,momentary:boolean):void{
  const holds=operation.holds??=new Map(),count=(holds.get(key)?.count??0)+1;
  if(!momentary&&count>=2){operation.tried.add(key);holds.delete(key);return;}
  holds.set(key,{untilMs:this.clock()+this.cooldowns.policy.replicaWaitSeconds*1000*2**Math.min(count-1,HOLD_DOUBLINGS),count,code:this.load.get(key)?.report.code});
 }
 /** 🗣️ Why the gate action cannot be placed now: every registered worker with its reason in English and German (workers of one reason named together), whether its platform, its identity, a pin or its room excludes it (`placementStandingV1`); nothing for an action that is no gate action. The counts before it say how many workers are compatible with the pin left out. */
 private declinedWhy(operation:Operation,standing:PlacementStandingV1):string{
  return gateOf(operation)===undefined?"":placementStandingTextV1(standing);
 }
 /** 💾️ What the actions this scheduler placed on a worker still cost beyond the free memory its machine reports (`placementChargeMegabytesV1`: each running action once, never twice). */
 private committedMegabytes(worker:Worker):number{
  const reportAtMs=this.load.get(worker.registration.origin)?.receivedAtMs;let sum=0;
  for(const task of worker.running){
   const operation=this.operations.get(task.slice(0,task.lastIndexOf(".")));
   sum+=placementChargeMegabytesV1({declaredMegabytes:operation===undefined?0:placementBookedMegabytesV1(operation.peakMegabytes),measuredMegabytes:worker.usage.get(task),startedAtMs:operation?.startedAt??0,...operation!==undefined&&gateOf(operation)!==undefined?{startingBasisPoints:REMOTE_EXECUTION_NEED_POLICY_V1.charge.startingBasisPoints}:{}},reportAtMs,this.chargeRampMilliseconds);
  }
  return sum;
 }

 private requeue(operation:Operation,reason:string,failure:boolean):void{
  const name=operation.worker??"";
  if(operation.worker)this.workers.get(operation.worker)?.running.delete(`${operation.id}.${operation.attempt}`);
  if(operation.cancelRequested)return this.finish(operation,{status:{code:1,message:"Cancelled"},actionResult:null,cached:false,worker:name});
  if(retainedRustOperationV1(operation.platform))return this.finish(operation,{status:{code:14,message:reason},actionResult:null,cached:false,worker:name});
  if(operation.adopted===true)return this.finish(operation,{status:FAILED_BACK(reason),actionResult:null,cached:false,worker:name});
  if(failure&&++operation.failures>=this.options.maximumAttempts)return this.finish(operation,{status:FAILED_BACK(`${reason}; gave up after ${operation.failures} attempt${operation.failures===1?"":"s"}`),actionResult:null,cached:false,worker:name});
  if(operation.requester!==undefined&&!this.pinned(operation)&&!placementAnyCandidateV1(this.view(operation,false),this.viewsFor(operation),this.load))return this.finish(operation,{status:FAILED_BACK(`${reason} and no other machine can take the action${operation.lastRefusals===undefined?"":` (last reason per worker: ${[...operation.lastRefusals.values()].map(row=>`${row.worker} ${row.predicate}`).join(", ")})`}`),actionResult:null,cached:false,worker:name});
  operation.attempt++;operation.stage="QUEUED";delete operation.worker;delete operation.startedAt;operation.queuedAt=this.clock();this.queue.unshift(operation);this.counters.retried++;
  this.emit("retried",`${this.label(operation)}: ${reason}`);this.touch(operation);
 }

 /** ♻️ Whether a machine still owes the restored table an answer: an executing operation of the replaced process was bound to it and has not come back (with its task) before the grace ended, so nothing else is placed on that machine meanwhile. Every other machine takes work at once: one action whose worker never returns must not freeze the placement of the whole fleet (it did: a hand-over with one missing worker left 30 requesters without an answer for a minute, and they compiled here). */
 private holdsRestored(registration:Readonly<{name:string;origin:string}>):boolean{
  if(this.pendingRestore.size===0||this.clock()>=this.holdUntil)return false;
  for(const operation of this.pendingRestore)if(operation.restoredWorker?.name===registration.name&&operation.restoredWorker.origin===registration.origin)return true;
  return false;
 }

 private dispatch():void{
  const views=this.views(),lent=views.flatMap(worker=>worker.lent===undefined?[]:[placementKeyV1(worker)]);
  const asked=(operation:Operation)=>{const view=this.view(operation);return lent.length===0||plainActionV1(operation)||this.passedPin(operation)!==undefined?view:{...view,tried:new Set([...view.tried,...lent])};};
  const plan=this.passes.plan(this.queue.filter(operation=>operation.lingerTimer===undefined),views,asked,(queue,workers)=>planDispatchV1(queue,workers.map(lentViewV1),this.load,this.clock()));
  for(const step of plan){
   const operation=this.operations.get(step.operation),worker=this.workers.get(step.worker);
   if(!operation||!worker||!worker.waiter||this.holdsRestored(worker.registration))continue;
   const origin=placementKeyV1({origin:worker.registration.origin,name:worker.registration.name}),pass=step.pass===true?this.passes.use(operation,origin):undefined;
   if(step.pass===true&&pass===undefined)continue;
   this.queue.splice(this.queue.indexOf(operation),1);
   const task:RemoteExecutionTaskV1={id:`${operation.id}.${operation.attempt}`,instance:operation.instance,action:operation.action,timeoutSeconds:operation.timeoutSeconds,attempt:operation.attempt,...operation.peakMegabytes?{peakMegabytes:operation.peakMegabytes}:{},...gateOf(operation)===undefined?{}:{needClass:gateOf(operation)!}};
   const waited=this.clock()-operation.queuedAt;this.waits.push(waited);if(this.waits.length>512)this.waits.shift();
   for(const [key,row] of operation.lastRefusals??[])if(row.predicate==="drained")operation.lastRefusals!.delete(key);
   operation.stage="EXECUTING";operation.worker=worker.id;operation.startedAt=this.clock();this.counters.executing++;worker.running.add(task.id);this.load.count(worker.registration.origin,"offloadedIn");
   this.emit("assigned",`${this.label(operation)} -> ${worker.registration.name}`);
   if(pass!==undefined){const variables={job:operation.id,origin,by:pass.setBy,reason:pass.reason};this.emit("passed",`${schedulerDrainPassTextV1("en","passed",variables)} / ${schedulerDrainPassTextV1("de","passed",variables)}`);}
   this.touch(operation);
   const answer=worker.waiter;delete worker.waiter;answer({version:1,task,cancel:[...worker.cancel],known:true});
  }
 }

 /** 📥️ A worker's long poll: answers with a task as soon as one matches, with the tasks to cancel, or with nothing after `waitMilliseconds`. */
 poll(workerId:string,waitMilliseconds:number,signal:AbortSignal):Promise<RemoteExecutionPollAnswerV1>{
  const worker=this.workers.get(workerId);
  if(!worker)return Promise.resolve({version:1,task:null,cancel:[],known:false});
  worker.lastSeen=this.clock();
  const fresh=[...worker.cancel].filter(id=>!worker.announced.has(id));
  if(fresh.length>0){for(const id of fresh)worker.announced.add(id);return Promise.resolve({version:1,task:null,cancel:[...worker.cancel],known:true});}
  worker.waiter?.({version:1,task:null,cancel:[],known:true});
  return new Promise(resolve=>{
   let timer:ReturnType<typeof setTimeout>|undefined;
   const settle=(answer:RemoteExecutionPollAnswerV1):void=>{if(timer)clearTimeout(timer);signal.removeEventListener("abort",onAbort);if(worker.waiter===settle)delete worker.waiter;resolve(answer);},
    onAbort=():void=>{settle({version:1,task:null,cancel:[],known:this.workers.has(workerId)});};
   worker.waiter=settle;timer=setTimeout(()=>{worker.lastSeen=this.clock();settle({version:1,task:null,cancel:[...worker.cancel],known:this.workers.has(workerId)});},waitMilliseconds);
   signal.addEventListener("abort",onAbort,{once:true});
   this.dispatch();
  });
 }

 /** 💓️ Marks a worker alive and tells it which of its tasks to abandon: those marked for cancellation, and those the scheduler no longer holds as running on it (ended, or queued again, while the worker was forgotten or before it registered again). */
 heartbeat(workerId:string,running:readonly string[],usage?:readonly Readonly<{task:string;megabytes:number}>[]):RemoteExecutionHeartbeatAnswerV1{
  const worker=this.workers.get(workerId);
  if(!worker)return {version:1,known:false,cancel:[]};
  worker.lastSeen=this.clock();worker.usage=new Map((usage??[]).filter(row=>running.includes(row.task)).map(row=>[row.task,row.megabytes]));
  for(const id of [...worker.running])if(!running.includes(id)){
   const operation=this.operations.get(id.split(".")[0]!);
   if(!operation||operation.stage!=="EXECUTING"||`${operation.id}.${operation.attempt}`!==id){worker.running.delete(id);continue;}
   if(this.clock()-(operation.startedAt??0)>this.options.leaseSeconds*1000){operation.tried.add(placementKeyV1(this.workerView(worker)));this.requeue(operation,"Worker no longer runs the task",true);}
  }
  const demand=this.demandOf(workerId),answer={version:1 as const,known:true,cancel:running.filter(id=>worker.cancel.has(id)||!this.holds(workerId,id)),...demand===undefined?{}:{demand}};
  for(const id of [...worker.cancel])if(!running.includes(id)){worker.cancel.delete(id);worker.announced.delete(id);}
  this.retireDrained(worker);
  return answer;
 }

 /** 🤝️ Whether the report of this task by this worker could still be taken; a restored operation waits for its worker and is left alone. */
 private holds(workerId:string,taskId:string):boolean{
  const operation=this.operations.get(taskId.split(".")[0]!);
  return operation!==undefined&&operation.stage==="EXECUTING"&&`${operation.id}.${operation.attempt}`===taskId&&(operation.restored===true||operation.worker===workerId);
 }

 /** 💬️ A worker's own refusal message as the closed decline carries it: one line without quotes and control characters, at most `limits.maximumRefusalMessageCharacters` characters, a cut marked with `…`; empty when nothing is left.
  * @see ../🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json */
 private static said(message:string):string{return offloadShownV1(message.replace(/[\u0000-\u001f\u007f-\u009f"]+/gu," ").replace(/\s+/gu," ").trim(),REMOTE_OPERATION_POLICY_V1.limits.maximumRefusalMessageCharacters);}

 /** 🗣️ The decline of an operation whose worker refused it after it was accepted: a pinned operation names the standing counts and the predicate of the refusal with the measured and the needed megabytes and the worker's own message in the closed form that the requester reads (`<origin> refused by <predicate>: <measured> of <needed> MB saying "<message>"`), any other keeps the worker's own message.
  * @see ../🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json */
 private refusedMessage(operation:Operation,name:string,result:RemoteExecutionTaskResultV1):string{
  const view=this.view(operation),workers=this.viewsFor(operation),now=this.clock(),standing=placementStandingV1(view,workers,this.load,now),pinned=standing.pin;
  if(pinned===undefined||result.refusal===undefined||result.refusal===null)return `${DECLINED.message} (${name}: ${result.status.message})`;
  const megabytes=result.refusalMegabytes,amounts=megabytes===undefined||!Number.isSafeInteger(megabytes.measured)||!Number.isSafeInteger(megabytes.needed)||megabytes.measured<0||megabytes.needed<0?"":`: ${megabytes.measured} of ${megabytes.needed} MB`;
  const said=RemoteExecutionSchedulerV1.said(result.status.message);
  return `No compatible worker can accept this action (${standing.workers} workers, ${standing.compatible} compatible (pinned to ${pinned}), ${standing.headroom} with headroom, ${placementIdleCountV1(view,workers,this.load,now).candidates} eligible; ${pinned} refused by ${result.refusal}${amounts}${said===""?"":` saying "${said}"`})`;
 }

 /** 🚪️ The end of an operation that no machine takes after a worker refused it: the decline for people and, when the worker named its cause, the typed reason the requester decides by. */
 private declinedByWorker(operation:Operation,origin:string,name:string,result:RemoteExecutionTaskResultV1):RemoteExecutionOutcomeV1{
  const said=RemoteExecutionSchedulerV1.said(result.status.message);
  const refusal=result.refusal===undefined||result.refusal===null?undefined:refusalOfV1("refused",result.refusal,{worker:this.pinOf(operation)??origin,...amountsOfV1(result.refusalMegabytes),...said===""?{}:{said}},result.momentary);
  return {status:{...DECLINED,message:this.refusedMessage(operation,name,result)},actionResult:null,cached:false,worker:name,...refusal===undefined?{}:{refusal}};
 }

 /** 🏁️ Takes a worker's report of a task. */
 report(workerId:string,taskId:string,result:RemoteExecutionTaskResultV1):boolean{
  const worker=this.workers.get(workerId),operation=this.operations.get(taskId.split(".")[0]!);
  if(worker){worker.lastSeen=this.clock();worker.running.delete(taskId);worker.cancel.delete(taskId);worker.announced.delete(taskId);this.retireDrained(worker);}
  if(!operation||operation.stage!=="EXECUTING"||`${operation.id}.${operation.attempt}`!==taskId||operation.worker!==workerId)return false;
  if(worker&&result.outcome==="completed"&&operation.requester!==undefined)this.behind.succeed(placementKeyV1({origin:worker.registration.origin,name:worker.registration.name}),operation.requester);
  if(worker&&result.outcome==="completed")this.failing.succeed(placementKeyV1(this.workerView(worker)));
  if(worker&&result.outcome==="completed")this.cooldowns.succeed(placementKeyV1({origin:worker.registration.origin,name:worker.registration.name}),remoteExecutionWorkKindV1(operation.platform));
  const bytes=result.actionResult===null?null:new Uint8Array(Buffer.from(result.actionResult,"base64")),name=worker?.registration.name??"";
  if(result.outcome==="refused"){
   const cause=result.refusal??"load",said=RemoteExecutionSchedulerV1.said(result.status.message),key=worker===undefined?undefined:placementKeyV1({origin:worker.registration.origin,name:worker.registration.name}),momentary=gateOf(operation)!==undefined&&remoteExecutionNeedMomentaryV1(cause),cooled=key===undefined?undefined:this.cooldowns.refuse(key,cause,placementBookedMegabytesV1(operation.peakMegabytes),momentary,remoteExecutionWorkKindV1(operation.platform));
   const passes=result.refusal===undefined||result.refusal===null?true:refusalOfV1("refused",cause,{},result.momentary).momentary;
   if(worker&&result.refusal){const origin=worker.registration.origin,last=operation.lastRefusals??=new Map();last.delete(origin);last.set(origin,refusalOfV1("refused",result.refusal,{worker:origin,...amountsOfV1(result.refusalMegabytes)},result.momentary));if(last.size>LAST_REFUSALS)last.delete(last.keys().next().value!);}
   if(worker){worker.refused++;this.load.count(worker.registration.origin,"refused");if(cooled?.scope==="worker")this.load.refuse(worker.registration.origin);if(momentary)this.load.refuseGate(worker.registration.origin,cause);}
   this.counters.refused++;this.emit("refused",`${this.label(operation)} by ${name}: ${result.refusal??"headroom"}${said===""?"":` (${said})`}, asked ${placementBookedMegabytesV1(operation.peakMegabytes)} MB${cooled===undefined?"":`, cool-down ${Math.round((cooled.untilMs-this.clock())/1000)}s (${cooled.scope}, ${cooled.streak} in a row)`}`);
   if(key!==undefined&&operation.requester!==undefined&&!this.pinned(operation))this.behind.refuse(key,operation.requester,cause,this.load.get(key)?.report.code);
   if(worker&&key!==undefined&&cooled===undefined){
    this.hold(operation,key,passes);
    if(!operation.platform.some(row=>row.name===OFFLOAD_POLICY_V1.property.pin)&&placementAnyCandidateV1(this.view(operation,false),this.viewsFor(operation),this.load))this.requeue(operation,`Worker ${name} refused the action (${cause}), asking again in ${this.cooldowns.policy.replicaWaitSeconds}s`,false);
    else if(operation.offload){this.decline(operation,this.declinedByWorker(operation,worker?.registration.origin??name,name,result));}
    else this.requeue(operation,`Worker ${name} refused the action`,false);
    return true;
   }
   if(operation.offload){
    if(worker)operation.tried.add(placementKeyV1(this.workerView(worker)));
    if(placementIdleElsewhereV1(this.view(operation),this.viewsFor(operation),this.load,this.clock()))this.requeue(operation,`Worker ${name} refused the action, another machine has headroom`,false);
    else{this.decline(operation,this.declinedByWorker(operation,worker?.registration.origin??name,name,result));}
   }
   else this.requeue(operation,`Worker ${name} refused the action`,false);
   return true;
  }
  if(result.outcome==="cancelled"){if(operation.cancelRequested)this.finish(operation,{status:{code:1,message:"Cancelled"},actionResult:null,cached:false,worker:name});else{if(worker)operation.tried.add(placementKeyV1(this.workerView(worker)));this.requeue(operation,"Worker abandoned the task",false);}return true;}
  if(result.outcome==="failed"){
   const pause=worker===undefined?undefined:this.failing.fail(placementKeyV1(this.workerView(worker)),result.status.code,this.workers.size);
   if(pause!==undefined)this.emit("declined",`${name} fails one job after the other (${RemoteExecutionSchedulerV1.said(result.status.message)}), it gets no job for ${pause} s / ${name} scheitert an einem Auftrag nach dem anderen und bekommt ${pause} s lang keinen`);
   const policy=result.status.code===9&&operation.requester!==undefined&&result.status.message.startsWith(OFFLOAD_REFUSAL_PREFIX_V1);
   if(([10,14].includes(result.status.code)||policy)&&operation.failures+1<this.options.maximumAttempts){if(worker)operation.tried.add(placementKeyV1(this.workerView(worker)));this.requeue(operation,result.status.message,true);}
   else this.finish(operation,{status:result.status,actionResult:null,cached:false,worker:name});
   return true;
  }
  if(bytes===null){this.finish(operation,{status:{code:13,message:"Worker reported success without a result"},actionResult:null,cached:false,worker:name});return true;}
  let cacheable=false;
  try{cacheable=decodeProtobufV1(REAPI_V1.actionResult,bytes).exit_code===0;}catch{this.finish(operation,{status:{code:13,message:"Worker returned a malformed result"},actionResult:null,cached:false,worker:name});return true;}
  if(cacheable&&!operation.doNotCache&&operation.adopted!==true)this.publishResult(operation,bytes);
  this.finish(operation,{status:OK,actionResult:bytes,cached:false,worker:name});
  return true;
 }

 /** 🧹️ Applies timeouts: dead workers, tasks beyond their deadline, actions no worker can ever run. */
 sweep(grace=false):void{
  const now=this.clock(),lease=this.options.leaseSeconds*1000;
  for(const [id,entry] of this.completed)if(entry.expiresAt<=now)this.evictCompleted(id,entry);
  for(const [requester,until] of this.reserved)if(until<=now)this.reserved.delete(requester);
  for(const worker of [...this.workers.values()])this.retireDrained(worker);
  for(const worker of grace?[]:[...this.workers.values()])if(now-worker.lastSeen>(worker.running.size>0?lease*this.busyLeaseFactor:worker.waiter?lease*3:lease))this.drop(worker,"worker-lost");
  if(this.pendingRestore.size>0&&now>=this.holdUntil)for(const operation of [...this.pendingRestore]){this.pendingRestore.delete(operation);delete operation.restored;delete operation.restoredWorker;this.requeue(operation,"Its worker did not return after the scheduler restarted",false);}
  for(const operation of this.operations.values()){
   if(operation.stage==="EXECUTING"&&operation.startedAt!==undefined&&now-operation.startedAt>(operation.timeoutSeconds*1000+lease)){
    const worker=operation.worker?this.workers.get(operation.worker):undefined;worker?.cancel.add(`${operation.id}.${operation.attempt}`);
    if(operation.failures+1>=this.options.maximumAttempts)this.finish(operation,{status:{code:4,message:`Action exceeded its timeout of ${operation.timeoutSeconds}s`},actionResult:null,cached:false,worker:worker?.registration.name??""});
    else{if(worker)operation.tried.add(placementKeyV1(this.workerView(worker)));this.requeue(operation,`Action exceeded its deadline on ${worker?.registration.name??"its worker"}`,true);}
   }
   if(operation.stage==="EXECUTING"&&operation.startedAt!==undefined){
    const worker=operation.worker?this.workers.get(operation.worker):undefined,task=`${operation.id}.${operation.attempt}`;
    if(operation.cancelRequested&&operation.cancelRequestedAt!==undefined&&now-operation.cancelRequestedAt>this.cancelGraceMilliseconds){worker?.running.delete(task);this.finish(operation,{status:{code:1,message:"Cancelled: the worker did not acknowledge in time"},actionResult:null,cached:false,worker:worker?.registration.name??""});continue;}
    if((worker===undefined||!worker.running.has(task))&&now-operation.startedAt>lease&&!grace&&operation.restored!==true){if(worker)operation.tried.add(placementKeyV1(this.workerView(worker)));this.requeue(operation,"The worker of the action no longer holds it",true);continue;}
   }
   if(operation.stage==="QUEUED"){if(this.declinedByDrain(operation))continue;if(!this.pinned(operation))this.statingDrains(operation);}
   if(operation.stage==="QUEUED"&&now-operation.queuedAt>this.options.unmatchedSeconds*1000&&!placementAnyCandidateV1(this.view(operation,false),this.viewsFor(operation),this.load)){
    this.emit("unmatched",`${this.label(operation)}: ${remoteExecutionPlatformKeyV1(remoteExecutionMatchPropertiesV1(operation.platform))}`);
    this.finish(operation,{refusal:refusalOfV1("excluded","platform",{}),status:{code:9,message:`No worker offers the platform ${remoteExecutionPlatformKeyV1(remoteExecutionMatchPropertiesV1(operation.platform))||"(any)"}; ${this.workers.size} worker(s) are registered`},actionResult:null,cached:false,worker:""});
   }
  }
  this.renewInputs(now);
  this.dispatch();
 }

 /** 🔐️ Renews the lease on the inputs of the operation whose lease is oldest (one at a time, so renewals never stampede the store), first of an operation this process took over from the one it replaces and holds no lease of yet: it takes the lease again under the same name, so it is renewed and ends with the operation instead of running out in the middle of it or outliving it, also when the operation ended meanwhile; a queued operation whose blobs the store lost although they were leased is answered with all of them, so its requester sends them again at once instead of waiting for the worker to fail. */
 private renewInputs(now:number):void{
  if(this.renewing)return;
  const [taken]=this.unleased,id=taken?.id??this.inputs.due(now)[0];if(id===undefined)return;
  const operation=taken??this.operations.get(id);
  if(operation===undefined||taken===undefined&&operation.stage==="COMPLETED"){this.inputs.release(id);return;}
  this.renewing=true;if(taken!==undefined)this.unleased.delete(taken);
  void (taken===undefined?this.inputs.renew(id):this.retake(taken)).then(absent=>{if(absent.length>0&&operation.stage==="QUEUED"){this.emit("refused",`${this.label(operation)}: ${absent.length} input blobs lost while queued`);this.finish(operation,{status:MISSING(...absent),actionResult:null,cached:false,worker:""});}}).catch(()=>undefined).finally(()=>{this.renewing=false;});
 }

 /** 🤲️ Takes the lease of an operation of the replaced process again and answers the blobs the store lacks; it is ended at once when the operation is over by then. */
 private async retake(operation:Operation):Promise<readonly RemoteExecutionDigestV1[]>{
  const {id,instance,action}=operation,bytes=await this.options.content.read(instance,action);
  if(bytes===undefined)return [action];
  const absent=await this.inputs.hold(id,instance,action,bytes);
  this.inputs.move(id,operation.id);
  if(operation.stage==="COMPLETED")this.inputs.release(operation.id);
  return absent;
 }

 /** 🛑️ Ends operations on an operator's word and tells their waiting clients to run the action locally (status `CANCELLED`, so no retry): one operation by its id or by at least 8 characters of its id or action digest, or `all-stuck`, every unfinished operation older than `stuckSeconds` (counted from its start, or from its queueing). A worker that still runs one is told to stop it. Answers what was ended. */
 abort(target:string):readonly Readonly<{id:string;action:string;stage:"QUEUED"|"EXECUTING";worker:string|null;elapsedSeconds:number}>[]{
  const now=this.clock(),named=target.length>=8?target:"",ended:{id:string;action:string;stage:"QUEUED"|"EXECUTING";worker:string|null;elapsedSeconds:number}[]=[];
  for(const operation of [...this.operations.values()]){
   if(operation.stage==="COMPLETED")continue;
   const age=now-(operation.startedAt??operation.queuedAt);
   if(target==="all-stuck"?age<=this.stuckMilliseconds:!(operation.id===target||(named!==""&&(operation.id.startsWith(named)||operation.action.hash.startsWith(named)))))continue;
   const worker=operation.worker?this.workers.get(operation.worker):undefined,task=`${operation.id}.${operation.attempt}`;
   ended.push({id:operation.id,action:operation.action.hash.slice(0,12),stage:operation.stage as "QUEUED"|"EXECUTING",worker:worker?.registration.origin??null,elapsedSeconds:Math.max(0,Math.round(age/1000))});
   if(worker&&operation.stage==="EXECUTING")worker.cancel.add(task);
   this.finish(operation,{status:{code:1,message:"Cancelled by an operator; run the action locally"},actionResult:null,cached:false,worker:worker?.registration.name??""});
   worker?.waiter?.({version:1,task:null,cancel:[...worker.cancel],known:true});if(worker)delete worker.waiter;
  }
  return ended;
 }

 /** 🧮️ The counts of this run that the ledger keeps over restarts (see `📈️counter-ledger`): the monotonic scheduler counters (`submitted` and `assigned` are the counts `queued` and `executing` of `status()` before they are replaced by the gauges) and, per machine, `offload.<origin>` with its offloaded in, offloaded out and refused counts and `fleet-run.<origin>` with the fleet runs it sent by the kind of the operation. */
 private persistent():CounterGroupsV1{
  const {queued:submitted,executing:assigned,...rest}=this.counters;
  return {scheduler:{...rest,submitted,assigned},...Object.fromEntries([...this.fleetRuns].map(([origin,kinds])=>[`fleet-run.${origin}`,Object.fromEntries(kinds)])),...this.load.counts()};
 }

 /** 📈️ The cumulative counts: the ledger of earlier runs plus this run, or this run alone without a ledger. */
 cumulative():CounterGroupsV1{return this.options.ledger?.total()??this.persistent();}

 /** 📊️ A secret-free view of the scheduler for `GET /status`. */
 status():Readonly<{counters:Record<string,number>;workers:readonly Record<string,unknown>[];platforms:readonly {key:string;queued:number;workers:number}[];queued:number;running:number}>{
  const now=this.clock(),totals=this.cumulative(),platforms=new Map<string,{key:string;queued:number;workers:number}>();
  const row=(key:string)=>{let found=platforms.get(key);if(!found){found={key,queued:0,workers:0};platforms.set(key,found);}return found;};
  for(const operation of this.queue)row(remoteExecutionPlatformKeyV1(remoteExecutionMatchPropertiesV1(operation.platform))).queued++;
  const workers=[...this.workers.values()].map(worker=>{
   for(const key of new Set([...platforms.keys()].filter(key=>remoteExecutionPlatformMatchesV1(key===""?[]:key.split(";").map(part=>({name:part.slice(0,part.indexOf("=")),value:part.slice(part.indexOf("=")+1)})),worker.registration.properties))))row(key).workers++;
   const entry=this.load.get(worker.registration.origin);
   return {id:worker.id,name:worker.registration.name,host:worker.registration.host,platform:worker.registration.platform,properties:worker.registration.properties,concurrency:worker.registration.concurrency,running:worker.running.size,sandbox:worker.registration.sandbox,lastSeenSeconds:Math.max(0,Math.round((now-worker.lastSeen)/1000)),draining:lentViewV1(this.workerView(worker)).draining,origin:worker.registration.origin,confinement:worker.registration.confinement,network:worker.registration.network,headroom:placementHasHeadroomV1(lentViewV1(this.workerView(worker)),entry,now),offloadedIn:totals[`offload.${worker.registration.origin}`]?.offloadedIn??entry?.offloadedIn??0,refused:worker.refused};
  });
  let running=0;for(const worker of this.workers.values())running+=worker.running.size;
  return {counters:{...this.counters,...this.waitStats(),queued:this.queue.length,executing:running},workers,platforms:[...platforms.values()],queued:this.queue.length,running};
 }

 /** 📏️ How long the actions that were placed waited in the queue: the last 512 assignments, as the number of samples and the median, the 90th percentile and the maximum in milliseconds (the measure the queue limit of the requesters is sized from). */
 private waitStats():Readonly<{queueWaitSamples:number;queueWaitP50Milliseconds:number;queueWaitP90Milliseconds:number;queueWaitMaxMilliseconds:number}>{
  const sorted=[...this.waits].sort((left,right)=>left-right),at=(share:number):number=>sorted.length===0?0:sorted[Math.min(sorted.length-1,Math.floor(sorted.length*share))]!;
  return {queueWaitSamples:sorted.length,queueWaitP50Milliseconds:at(0.5),queueWaitP90Milliseconds:at(0.9),queueWaitMaxMilliseconds:sorted.at(-1)??0};
 }

 /** 🔢️ How the workers stand for a unit of `requester` (of `peakMegabytes` when it is sized: workers without the free memory for it are not candidates and their slots count whole multiples of the peak) right now, by the very counting the submission check uses, for the action format of this version: what the build door asks before it admits cargo without a grant. */
 idleFor(requester:string,peakMegabytes:number=0,link?:RemoteExecutionLinkedFinalV1):ReturnType<typeof placementIdleCountV1>{
  const property=OFFLOAD_POLICY_V1.property;
  const platform:RemoteExecutionPropertyV1[]=[{name:property.format,value:property.formatValue}];
  if(link)platform.push({name:property.targetPrefix+link.target,value:"1"},{name:property.linker,value:link.linker});
  const standing=placementIdleCountV1({id:"idle-probe",platform,tried:new Set(this.shunning("unit")),requester,peakMegabytes},this.views().map(lentViewV1),this.load,this.clock());
  if(standing.candidates>0)this.reserved.set(requester,this.clock()+RESERVATION_SECONDS*1000);
  return standing;
 }

 /** 📩️ Takes the load report of a machine into the live table and gives the queue a chance to use the new headroom. */
 acceptLoad(report:RemoteExecutionLoadReportV1):void{
  this.load.accept(report);
  for(const worker of this.workers.values())if(worker.registration.origin===report.origin)this.cooldowns.revalidate(placementKeyV1({origin:worker.registration.origin,name:worker.registration.name}),{admitted:report.headroom&&report.worker.state!=="refusing",freeMegabytes:report.freeMegabytes});
  this.dispatch();
 }

 /** 💥️ The pause of a worker that fails every job, as a cool-down of the whole worker (`not-ready`), so the status shows it with its seconds and rounds. */
 private failingRow(key:string){const pause=this.failing.pause(key);return pause===undefined?[]:[{cause:"not-ready" as const,scope:"worker" as const,untilMs:pause.untilMs,streak:pause.round,peakMegabytes:0}];}

 /** 🪑️ Whether the scheduler can give a worker an action now, by the very test the placement uses: `idle` (it waits, a slot is free, not draining), `claimable` (idle and no cool-down or headroom check stops an action of the default size), its free slots and the active refusal cool-downs by cause. */
 private claim(worker:Worker,entry:ReturnType<RemoteExecutionLoadTableV1["get"]>,now:number){
  const view=lentViewV1(this.workerView(worker)),slots=Math.max(0,worker.registration.concurrency-worker.running.size),idle=worker.waiter!==undefined&&!view.draining&&slots>0;
  return {idle,claimable:idle&&this.failing.pause(placementKeyV1(view))===undefined&&placementHasHeadroomV1(view,entry,now),slots,width:placementWidthV1(view,entry,entry?.report.need?.learned?.["test-file"]??BUILD_HOST_CAPACITY_POLICY_V1.kinds.test.megabytes,REMOTE_EXECUTION_ADMISSION_POLICY_V1.loadPerCoreCeilingPermille),cooldowns:[...this.failingRow(placementKeyV1(view)),...this.cooldowns.active(placementKeyV1(view))].map(row=>({cause:row.cause,scope:row.scope,secondsLeft:Math.max(0,Math.ceil((row.untilMs-now)/1000)),streak:row.streak,peakMegabytes:row.peakMegabytes}))};
 }

 /** 🔢️ The refusals answered per cause (of one worker, else of all), the rows of `refusals` in the fleet load; an empty list when none came. */
 private refusalRows(worker?:string):readonly Readonly<{cause:RemoteExecutionRefusalV1;count:number}>[]{return Object.entries(this.cooldowns.counts(worker)).map(([cause,count])=>({cause:cause as RemoteExecutionRefusalV1,count})).sort((left,right)=>left.cause<right.cause?-1:1);}

 /** 🌍️ The live table of the fleet (`FleetLoad` of the schema): one row per machine that reported within the expiry, and the actions the scheduler holds. */
 fleetLoad():Readonly<Record<string,unknown>>{
  const now=this.clock(),totals=this.cumulative(),workers=new Map([...this.workers.values()].map(worker=>[worker.registration.origin,worker]));
  const machines=this.load.all().map(entry=>{
   const report=entry.report,worker=workers.get(report.origin),state=worker===undefined?{...report.worker,state:"absent" as const,running:0,why:report.worker.state==="absent"&&report.worker.why!==undefined?report.worker.why:remoteExecutionWorkerWhyV1("not-registered")}:{...(report.worker.state==="refusing"?report.worker:withoutWhyV1(report.worker)),running:worker.running.size,concurrency:worker.registration.concurrency,sandbox:worker.registration.sandbox,confinement:worker.registration.confinement,network:worker.registration.network,state:report.worker.state==="refusing"||this.cooldowns.blocking(placementKeyV1({origin:worker.registration.origin,name:worker.registration.name}),0).length>0?"refusing" as const:worker.running.size>0?"busy" as const:"idle" as const};
   const claim=worker===undefined?undefined:this.claim(worker,entry,now),cooling=claim?.cooldowns??[],mark=this.drainOf(report.origin),lent=mark===undefined?undefined:this.lentUntil(report.origin);
   return {origin:report.origin,platform:report.platform,capacity:report.capacity,running:report.running,queued:report.queued,pressure:report.pressure,freeMegabytes:report.freeMegabytes,...report.need===undefined?{}:{availableMegabytes:report.need.availableMegabytes},load:report.load,headroom:report.headroom,ageSeconds:Math.max(0,Math.round((now-entry.receivedAtMs)/1000)),worker:mark!==undefined?{...state,state:state.state==="absent"||lent!==undefined?state.state:state.running>0?"busy" as const:"refusing" as const,why:drainWhyV1(mark,lent)}:claim!==undefined&&claim.idle&&!claim.claimable&&cooling.length>0?{...state,why:remoteExecutionWorkerWhyV1("cooling-down",cooling.map(row=>`${row.cause} ${row.secondsLeft}s, ${row.streak} in a row, ${row.scope}`).join("; "))}:state,...claim===undefined?{}:{claim},offloadedIn:totals[`offload.${report.origin}`]?.offloadedIn??entry.offloadedIn,offloadedOut:totals[`offload.${report.origin}`]?.offloadedOut??entry.offloadedOut,refused:totals[`offload.${report.origin}`]?.refused??entry.refused,counters:report.counters,refusals:this.refusalRows(placementKeyV1({origin:report.origin,name:worker?.registration.name??report.origin}))};
  });
  const owner=(id:string|undefined)=>id===undefined?null:this.workers.get(id)?.registration.origin??null;
  const tasks=[...this.operations.values()].filter(operation=>operation.stage==="QUEUED"||operation.stage==="EXECUTING").map(operation=>({id:operation.id,action:operation.action.hash.slice(0,12),stage:operation.stage as "QUEUED"|"EXECUTING",worker:owner(operation.worker),requester:operation.requester??null,elapsedSeconds:Math.max(0,Math.round((now-(operation.startedAt??operation.queuedAt))/1000))}));
  const view=this.status();
  return {version:1,service:"semio-remote-execution",wallMs:now,expireSeconds:this.options.loadExpireSeconds,machines,refusals:this.refusalRows(),tasks,queued:view.queued,executing:view.running,counters:view.counters};
 }

 private stopAccepting():void{
  if(this.closed)return;
  if(this.timer)clearInterval(this.timer);
  this.closed=true;
  this.completed.clear();this.completedBytes=0;this.reserved.clear();
  for(const preparation of this.preparing.values())preparation.abort();
  for(const operation of this.operations.values()){if(operation.lingerTimer)clearTimeout(operation.lingerTimer);for(const wake of operation.subscribers)wake();}
  for(const worker of this.workers.values()){worker.waiter?.({version:1,task:null,cancel:[],known:false});delete worker.waiter;}
 }

 /** 🛑️ Ends operation streams and cancels outstanding cache publications. */
 close():void{
  this.stopAccepting();
  for(const publication of this.publishing.values())publication.cancel.abort();
 }

 /** 🚪️ Stops accepting work and drains admitted cache publications before the serving process closes its backing store. */
 async shutdown():Promise<void>{
  this.stopAccepting();
  if(this.publishing.size===0)return;
  const drained=new AbortController();
  try{
   const writes=Promise.all([...this.publishing.values()].map(row=>row.done));
   await Promise.race([writes,sleepUnlessAborted(this.resultPublication.seconds*1000,drained.signal)]);
  }finally{drained.abort();this.close();}
 }
}
