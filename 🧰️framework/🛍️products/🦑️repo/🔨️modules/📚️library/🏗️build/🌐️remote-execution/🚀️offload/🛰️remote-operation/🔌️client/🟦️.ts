import {launcherFleetReaderV1} from "../../../../🚢️fleet-status/📥️readers/🦀️native/🟦️.ts";
import {localToolSourcesV1} from "../../🔬️checkout-test/🧷️tool-sources/🟦️.ts";
import {setTimeout,clearTimeout} from "node:timers";
import {randomBytes} from "node:crypto";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {availableParallelism,loadavg,tmpdir} from "node:os";
import {join} from "node:path";
import {fleetHeadersV1} from "../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import type {RemoteExecutionPropertyV1} from "../../../🟦️.ts";
import {schedulerDrainPassCarriedV1} from "../../../🗓️scheduler/🚰️drain/🎟️pass/🟦️.ts";
import {RemoteExecutionContentErrorV1} from "../../../🗄️content/🟦️.ts";
import {remoteExecutionOriginV1} from "../../../🌡️load/🟦️.ts";
import {OFFLOAD_POLICY_V1,offloadStatusMillisecondsV1} from "../../📐️policy/🟦️.ts";
import {shipOffloadActionV1} from "../../📜️action/🟦️.ts";
import {executeOffloadV1,offloadExecuteBudgetMillisecondsV1,readOffloadOutputsV1,runBoundedOffloadPhaseV1} from "../../🔌️client/🟦️.ts";
import {cacheHealthTextV1,openOffloadSessionV1,type OffloadSessionV1} from "../../🟦️.ts";
import {FLEET_STORE_FULL_REASON_V1} from "../../🈵️store-refusal/🟦️.ts";
import {CHECKOUT_TEST_POLICY_V1,checkoutExecutionHostV1,type CheckoutExecutionPlatformV1,checkoutTestChunkKeyV1,checkoutTestLogNoticeV1,checkoutTestOverlayInputV1,checkoutTestPlatformV1,checkoutTestProgramV1} from "../../🔬️checkout-test/📐️policy/🟦️.ts";
import {checkoutContentRecoveryV1,followCheckoutTestChunksV1,type CheckoutTestPortsV1} from "../../🔬️checkout-test/🔌️client/🟦️.ts";
import {CheckoutReplicaObservationErrorV1,checkoutPollReadV1,fleetCheckoutReplicaV1} from "../../🔬️checkout-test/🧭️replica/🟦️.ts";
import {adoptRemoteGenerationV1,type RemoteAdoptPortV1} from "../🧲️adopt/🟦️.ts";
import {createRemoteProgressV1,REMOTE_OPERATION_POLICY_V1 as policy,REMOTE_OPERATION_PROPERTY_V1,remoteFaultOfLineV1,remoteFaultV1,remoteOperationTextV1,remoteOperationProblemV1,remoteOperationTableV1,remoteBudgetV1,resolveRemoteOperationV1,type RemoteAdoptionV1,type RemoteArgumentValueV1,type RemoteFaultV1,type RemoteOperationRequestV1,type RemoteOperationResultV1,type RemoteProgressV1,type RemoteTargetV1} from "../📐️policy/🟦️.ts";
import {remoteImplementationFloorWantedV1,remoteOperationUsableMegabytesV1} from "../📐️policy/🟦️.ts";
import {localImplementationV1} from "../🪜️implementation-floor/🟦️.ts";
import {remotePinsOfV1} from "../📌️pins/🟦️.ts";
import {machinePathV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {remoteWorkerVerifiedLockPinsCurrentV1,remoteWorkerVerifiedLockPinsV1,remoteWorkspaceLockCurrentV1,type RemoteLockEnsureV1} from "../📌️pins/🔒️lock/🟦️.ts";
import {remoteClosureOfAsyncV1} from "../📌️pins/🧮️closure/🟦️.ts";
import {remoteMeasuredRecordV1} from "../📏️measured/🟦️.ts";
import {fetchRemoteArtifactsV1} from "../📦️artifacts/🟦️.ts";
import {CARRIED_SOURCE_OPERATION_V1,CARRIED_SOURCE_POLICY_V1,carriedDigestIsV1,CarriedSourceErrorV1,type CarriedSourceRequestV1} from "../🧳️carried-source/🟦️.ts";
import {renewCarriedSourceV1,sendCarriedSourceV1,type CarriedSendProgressV1} from "../🧳️carried-source/📤️send/🟦️.ts";
import {nativePlacementV1,placementRegistrationsV1,resolveWorkerNameV1,retainedPlacementV1,workerNamesTextV1,type PlacementRequestV1} from "../🎯️placement/🟦️.ts";
import {nativeRemoteRankingV1} from "../🎯️placement/🏅️ranking/🟦️.ts";
import {withDeadline} from "../../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import {offloadShownV1,type OffloadFailurePhaseV1,type SchedulingRefusalV1} from "../../🩺️failure/🟦️.ts";
import {countOffloadUnstatedRefusalV1} from "../../📊️counters/🟦️.ts";
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";
import {REPLICA_CUT_POLICY_V1,replicaCutPathV1} from "../../../../../../🤝️shared-worktree/🔁️replica/✂️live-cut/🟦️.ts";

/** 🧮️ One worker the selection may consider: unknown capabilities or headroom are not held against it (the worker decides authoritatively and refuses when it cannot). */
export type RemoteCandidateV1=Readonly<{origin:string;capabilities?:readonly string[];headroomMegabytes?:number;loadPreferred?:boolean}>;

/** 🎯️ Picks the workers to ask, in order. A named worker is asked alone (and only when it is among the Ready ones); `any` takes the Ready workers that are not known to lack the capability or the headroom, the most headroom first, never one that is claimed by another request of this run. Pure. */
export function selectRemoteWorkersV1(target:RemoteTargetV1,ready:readonly RemoteCandidateV1[],claimed:ReadonlySet<string>=new Set()):readonly string[]{
 if(target.kind==="worker")return ready.some(row=>row.origin===target.name)&&!claimed.has(target.name)?[target.name]:[];
 return ready.filter(row=>!claimed.has(row.origin)&&(row.capabilities===undefined||row.capabilities.includes(target.capability))&&(row.headroomMegabytes===undefined||row.headroomMegabytes>=target.headroomMegabytes)).sort((left,right)=>Number(right.loadPreferred===true)-Number(left.loadPreferred===true)||(right.headroomMegabytes??0)-(left.headroomMegabytes??0)||(left.origin<right.origin?-1:1)).map(row=>row.origin).slice(0,CHECKOUT_TEST_POLICY_V1.limits.maximumCandidates);
}

export type FleetLoadPreferenceV1=Readonly<{expireSeconds:number;machines:readonly Readonly<{origin:string;headroom:boolean;ageSeconds:number;worker:Readonly<{state:string}>;freeMegabytes?:number;availableMegabytes?:number}>[]}>;

/** 🧮️ The room the scheduler judges a remote operation by on one machine, in megabytes: nothing while the machine reports no headroom or no free physical memory (a worker of an older generation sends none), else the smaller of the free memory of its capacity ledger and its physical memory above the operation reserve; `undefined` when the row is stale or lacks the figure, so a machine is never excluded on a guess. The same figure `placementOperationRoomV1` decides with. Pure.
 * @see ../../../🗓️scheduler/⚖️placement/🟦️.ts */
export function remoteRoomMegabytesV1(row:FleetLoadPreferenceV1["machines"][number],expireSeconds:number):number|undefined{
 if(!(row.ageSeconds>=0&&row.ageSeconds<=expireSeconds))return undefined;
 if(row.headroom===false)return 0;
 if(row.freeMegabytes===undefined)return undefined;
 return Math.min(row.freeMegabytes,remoteOperationUsableMegabytesV1(row.availableMegabytes??0));
}

/** 🚦️ Prefers fresh idle workers with scheduler headroom; a worker the scheduler marks absent (it computes that when it answers, so the age of the row does not matter) is no candidate. */
export async function rankRemoteWorkersByLoadV1(ready:readonly RemoteCandidateV1[],read:()=>Promise<FleetLoadPreferenceV1|undefined>):Promise<readonly RemoteCandidateV1[]>{
 if(ready.length<2)return ready;
 let timer:ReturnType<typeof setTimeout>|undefined;
 try{
  const table=await Promise.race([read(),new Promise<undefined>(resolve=>{timer=setTimeout(()=>resolve(undefined),1000);})]);
  if(table===undefined||!Number.isFinite(table.expireSeconds)||table.expireSeconds<=0)return ready;
  const absent=new Set(table.machines.filter(row=>row.worker.state==="absent").map(row=>row.origin)),present=ready.filter(row=>!absent.has(row.origin));
  const preferred=new Set(table.machines.filter(row=>row.headroom===true&&row.worker.state==="idle"&&row.ageSeconds>=0&&row.ageSeconds<=table.expireSeconds).map(row=>row.origin));
  const room=new Map(table.machines.flatMap(row=>{const megabytes=remoteRoomMegabytesV1(row,table.expireSeconds);return megabytes===undefined?[]:[[row.origin,megabytes] as const];}));
  return present.map(row=>{const known=room.get(row.origin),headroomMegabytes=known===undefined?row.headroomMegabytes:Math.min(known,row.headroomMegabytes??known);return{...row,...preferred.has(row.origin)?{loadPreferred:true}:{},...headroomMegabytes===undefined?{}:{headroomMegabytes}};});
 }catch{return ready;}finally{if(timer!==undefined)clearTimeout(timer);}
}

const RETRY_V1=new Set(["no-capability","no-headroom","not-ready","behind","base"]);
const CUT_SAY_MILLISECONDS_V1=10_000;

/** 🧭️ How one worker turned the operation away: the predicate that excluded the pinned worker before it was asked (`excluded`) or that it named when it refused after accepting (`refused`, with the worker's own words), with the measured and needed megabytes when memory decided, and whether the reason passes by itself (`momentary`) or not (`permanent`). `open` is a pinned worker that stood open and was taken, `unstated` a refusal whose sender stated no reason. `text` is what the scheduler said, for people only. */
export type RemoteDeclineV1=Readonly<{worker:string;text:string;stage:"excluded"|"refused"|"open"|"unstated";predicate:string;kind:"momentary"|"permanent";measured?:number;needed?:number;message?:string}>;

/** 🔬️ The decline of one asked worker, decided by the typed reason of the refusal alone and never by a text; a refusal without a reason is momentary (the waiting of the job stays bounded), never final. Pure.
 * @see ../../🩺️failure/🧬️schema/🔣️.json `SchedulingRefusal` */
export function remoteDeclineOfV1(refusal:SchedulingRefusalV1|undefined,asked:string,text:string):RemoteDeclineV1{
 if(refusal===undefined)return {worker:asked,text,stage:"unstated",predicate:"unstated",kind:"momentary"};
 const open=refusal.predicate==="open";
 return {worker:refusal.worker??asked,text,stage:open?"open":refusal.stage,predicate:open?"busy":refusal.predicate,kind:refusal.momentary?"momentary":"permanent",...refusal.measured===undefined||refusal.needed===undefined?{}:{measured:refusal.measured,needed:refusal.needed},...refusal.said===undefined?{}:{message:refusal.said}};
}

/** 🕰️ The age in seconds of the position this replica last wrote, `undefined` when there is no record to read; for the line a waiting requester shows, never for a decision. */
function replicaCutAgeSecondsV1(root:string,now:number):number|undefined{
 try{const written=(JSON.parse(readFileSync(replicaCutPathV1(root),"utf8")) as {wallMs?:unknown}).wallMs;return typeof written==="number"&&written<=now?Math.floor((now-written)/1000):undefined;}catch{return undefined;}
}

/** 🏁️ How a remote operation ended: done on a worker (with the structured result, bounded output tails and, for a sealed generation, the adopted digest), or a typed bilingual fault. */
export type RemoteOperationOutcomeV1=Readonly<{kind:"done";worker:string;result:RemoteOperationResultV1;seconds:number;adopted?:Readonly<{generation:number;digest:string}>;written?:readonly string[]}>|Readonly<{kind:"fault";fault:RemoteFaultV1;worker?:string}>;

/** 🔌️ The seams of one run: those of the checkout test (fake scheduler, store, clock, replica) plus the adoption of a sealed generation. */
export type RemoteOperationPortsV1=CheckoutTestPortsV1&Readonly<{demand?:(report:import("../../../🟦️.ts").RemoteExecutionDemandReportV1)=>Promise<unknown>;nativeVerify?:(origin:string,text:string,signature:string)=>Promise<boolean>;processVerify?:(origin:string,text:string,signature:string)=>Promise<boolean>;adopt?:RemoteAdoptPortV1;candidates?:(platform?:CheckoutExecutionPlatformV1)=>Promise<readonly RemoteCandidateV1[]>;load?:()=>Promise<FleetLoadPreferenceV1|undefined>;table?:ReturnType<typeof remoteOperationTableV1>;fleetWorkers?:typeof import("../../🚦️admission/🟦️.ts").fleetWorkersV1;fetchArtifacts?:typeof fetchRemoteArtifactsV1;sendSource?:typeof sendCarriedSourceV1;renewSource?:typeof renewCarriedSourceV1;lock?:RemoteLockEnsureV1}>;

/** 🎯️ The requested worker or automatic placement with an optional minimum of its own. */
export type RemotePlacementTargetV1=Extract<RemoteTargetV1,{kind:"worker"}>|Readonly<{kind:"any";capability:string;headroomMegabytes?:number}>;

/** 🚀️ Runs one catalogue operation on a fleet worker: resolves it against the catalogue first (a refused operation or argument never leaves this machine), ships the request as the one input file of the checkout test action pinned to one worker at a time (with the capability as platform property), follows the live output (progress with rate and eta to `onProgress`), cancels the worker's process tree when the signal aborts (the scheduler cancels the action, the worker stops its recorded pids), and answers the structured result or a typed fault; a result that names a sealed generation is adopted by its digest through `ports.adopt`. */
export async function runRemoteOperationV1(input:Readonly<{root:string;memoRoot:string;environment:Readonly<Record<string,string|undefined>>;id:string;arguments:Readonly<Record<string,RemoteArgumentValueV1>>;target:RemotePlacementTargetV1;workerVerifyLock?:true;platform?:CheckoutExecutionPlatformV1;nativeSource?:import("../📐️policy/🟦️.ts").RemoteNativeSourceRequestV1;retainedSource?:import("../📐️policy/🟦️.ts").RemoteRetainedSourceRequestV1;source?:string;onSource?:(progress:CarriedSendProgressV1)=>void;output?:string;budget:Readonly<{seconds:number;memoryMegabytes:number}>;language:"en"|"de";overlay?:Readonly<{entries:RemoteOperationRequestV1["overlay"];bytes:ReadonlyMap<string,Uint8Array>}>;signal?:AbortSignal;claim?:Set<string>;onOutput?:(text:string,worker:string)=>void;onLogUploadRefused?:(notice:string,worker:string)=>void;onProgress?:(progress:RemoteProgressV1,worker:string)=>void;onAccepted?:(worker:string)=>void;onPhase?:(phase:string)=>void;onInfrastructureFailure?:(phase?:OffloadFailurePhaseV1)=>void;onDeclined?:(worker:string,category:string,detail?:Readonly<{phase:"upload"|"execution";reason:string;faultCode?:string;decline?:RemoteDeclineV1}>)=>void;onCutWait?:(seconds:number,leftSeconds:number)=>void;onWaiting?:(declines:readonly RemoteDeclineV1[],seconds:number,others:Readonly<Record<"en"|"de",string>>)=>void;ports?:RemoteOperationPortsV1}>):Promise<RemoteOperationOutcomeV1>{
 const ports=input.ports??{},cancelled=input.signal??new AbortController().signal,fault=(code:string,variables:Record<string,string|number>={},spoken?:Parameters<typeof remoteFaultV1>[2]):RemoteOperationOutcomeV1=>({kind:"fault",fault:remoteFaultV1(code,variables,spoken)});
 const resolved=resolveRemoteOperationV1(ports.table??remoteOperationTableV1(),input.id,input.arguments);
 if(!resolved.ok)return{kind:"fault",fault:resolved.fault};
 if(input.workerVerifyLock&&input.id!==policy.pins.lock.workerVerification.operation)return fault("refused-argument",{operation:input.id,detail:policy.pins.lock.workerVerification.flag});
 const outputs=new Set(resolved.row.spec.arguments.filter(item=>item.kind==="output").map(item=>item.name)),shipped=Object.fromEntries(Object.entries(input.arguments).filter(([name])=>!outputs.has(name)));
 const nativePaths=input.arguments.paths,nativeFile=Array.isArray(nativePaths)&&nativePaths.length===1?nativePaths[0]:typeof nativePaths==="string"?nativePaths:undefined;
 if(input.nativeSource&&(remoteOperationProblemV1("NativeSourceRequest",input.nativeSource)||input.id!=="test-file"||input.arguments.json!==true||nativeFile===undefined||input.overlay!==undefined||input.platform!==`${input.nativeSource.platform}-${input.nativeSource.arch}`))return fault("refused-argument",{operation:input.id,detail:"one matching local native source test required"});
 if(input.retainedSource&&(remoteOperationProblemV1("RetainedSourceRequest",input.retainedSource)||input.id!=="dev process-matrix"||input.nativeSource!==undefined||input.overlay!==undefined))return fault("refused-argument",{operation:input.id,detail:"one exact retained Process matrix cut required"});
 if(input.id==="dev process-matrix"&&input.retainedSource===undefined)return fault("refused-argument",{operation:input.id,detail:"one exact retained Process matrix cut required"});
 if((input.id===CARRIED_SOURCE_OPERATION_V1)!==(input.source!==undefined)||input.source!==undefined&&input.overlay!==undefined)return fault("refused-argument",{operation:input.id,detail:"source"});
 if(cancelled.aborted)return fault("cancelled",{operation:input.id});
 try{
  const enter=(phase:string):void=>input.onPhase?.(phase);
  const budget=remoteBudgetV1(resolved.row,input.budget);
  let target:RemoteTargetV1=input.target.kind==="worker"?input.target:
   {...input.target,headroomMegabytes:Math.max(input.target.headroomMegabytes??0,budget.memoryMegabytes)};
  enter("cut");
  const reader=launcherFleetReaderV1(input.environment);
  if(ports.replica===undefined&&target.kind==="worker"&&reader===undefined)return fault("unavailable",{detail:"launcher-bound fleet reader unavailable"});
  const replica=ports.replica??fleetCheckoutReplicaV1(input.root,undefined,reader,checkoutPollReadV1(input.root,input.environment));
  if(replica===undefined)return fault("unavailable",{detail:"no fleet"});
  const clock=ports.now??Date.now,pause=ports.sleep??((milliseconds:number,signal:AbortSignal)=>new Promise<void>(done=>{const end=()=>{clearTimeout(timer);signal.removeEventListener("abort",end);done();},timer=setTimeout(end,milliseconds);signal.addEventListener("abort",end,{once:true});}));
  let cut=input.source===undefined?await replica.cut(cancelled):{},cutWaitedMilliseconds=0;
  for(let began=clock(),until=began+budget.seconds*1000,said=-Infinity;cut===undefined&&!cancelled.aborted&&clock()<until;cut=await replica.cut(cancelled),cutWaitedMilliseconds=clock()-began){
   const now=clock();
   if(now-said>=CUT_SAY_MILLISECONDS_V1){said=now;input.onCutWait?.(replicaCutAgeSecondsV1(input.root,now)??Math.floor((now-began)/1000),Math.ceil((until-now)/1000));}
   await pause(REPLICA_CUT_POLICY_V1.heartbeatMilliseconds,cancelled);
  }
  if(cancelled.aborted)return fault("cancelled",{operation:input.id});
  if(cut===undefined)return fault("no-cut",{worker:target.kind==="worker"?target.name:"any",origin:replica.origin,file:replicaCutPathV1(input.root)});
  const decide=(request:PlacementRequestV1)=>reader===undefined?retainedPlacementV1(request):nativePlacementV1(reader,request,cancelled);
  let platform=input.platform;
  enter("placement");
  if(platform===undefined&&target.kind==="worker"){
   const selected=target.name,observation=await runBoundedOffloadPhaseV1(async signal=>{
    const read=ports.fleetWorkers??(await import("../../🚦️admission/🟦️.ts")).fleetWorkersV1;
    return read({...input.environment,SEMIO_WORKSPACE_ROOT:input.root},input.memoRoot,{signal});
   },{cancelled,milliseconds:offloadStatusMillisecondsV1(loadavg()[0]!/Math.max(1,availableParallelism()))});
   if(observation.kind==="cancelled")return fault("cancelled",{operation:input.id});
   const stored=await replica.roster?.(cancelled).catch(()=>[])??[],roster=[...new Set([...observation.kind==="done"&&observation.value?observation.value.workers.map(row=>row.origin):[],...stored])],resolved=resolveWorkerNameV1(selected,roster);
   if(resolved===null&&roster.length>0)return fault("worker-unknown",{worker:selected},{en:{names:"; "+workerNamesTextV1(roster,"en")},de:{names:"; "+workerNamesTextV1(roster,"de")}});
   if(resolved!==null&&resolved!==selected)target={kind:"worker",name:resolved};
   const observed=observation.kind==="timeout"?{state:"timeout" as const}:!observation.value?{state:"missing" as const}:placementRegistrationsV1(resolved??selected,observation.value.workers);
   const resolution=await decide({kind:"platform",observation:observed});
   if("fault" in resolution)return fault(resolution.fault,{worker:selected});
   if(!("platform" in resolution))throw refuseBuildV1("invalid","remote-execution.named-placement-platform-required");
   platform=resolution.platform;
  }
  const wanted=target.kind==="any"?target.capability:resolved.row.spec.capability;
  const refusedWhy=async(where:CheckoutExecutionPlatformV1|undefined,selected?:string):Promise<Readonly<{en:{why:string};de:{why:string}}>>=>{try{const why=await replica.refused?.(where,cancelled,selected,wanted);return{en:{why:why?.en??""},de:{why:why?.de??""}};}catch{return{en:{why:""},de:{why:""}};}};
   const namedWhy=async(where:CheckoutExecutionPlatformV1|undefined,worker:string,setup:Readonly<{ready:boolean;detail?:string}>|undefined)=>{
    const why=await refusedWhy(where,worker);
    if(why.en.why!=="")return why;
    const observed=setup===undefined?"-":`${setup.ready}, ${setup.detail??"-"}`;
    return{en:{why:remoteOperationTextV1("en","why.named-silent",{worker,setup:observed})},de:{why:remoteOperationTextV1("de","why.named-silent",{worker,setup:observed})}};
   };
   const waitedInVain=async(accepted=false,waitedOn:readonly SchedulingRefusalV1[]=[]):Promise<RemoteOperationOutcomeV1>=>{
    if(accepted)return fault("unavailable",{},{en:{detail:remoteOperationTextV1("en","why.accepted-queue",{})},de:{detail:remoteOperationTextV1("de","why.accepted-queue",{})}});
    const why=await refusedWhy(platform),last=new Map([...turned.filter(row=>row.worker!=="any").map(row=>[row.worker,row.stage==="unstated"?undefined:row.predicate] as const),...waitedOn.map(row=>[row.worker??"?",row.predicate] as const)]);
    const reasons=(language:"en"|"de")=>[...last].map(([worker,predicate])=>`${worker} ${predicate??remoteOperationTextV1(language,"why.unstated",{})}`).join(", ");
    const spoken=(language:"en"|"de")=>({detail:remoteOperationTextV1(language,"why.queue",{seconds:budget.seconds})+(last.size===0?"":remoteOperationTextV1(language,"why.queue-reasons",{reasons:reasons(language)}))+(why[language].why===""?"":remoteOperationTextV1(language,"why.queue-others",why[language]))});
    return fault("unavailable",{},{en:spoken("en"),de:spoken("de")});
   };
   const host=checkoutExecutionHostV1(platform);
   let workers:readonly string[],gone:readonly string[]=[];
   if(target.kind==="worker"){
    const worker=target.name;
    const setup=ports.candidates===undefined&&worker!==replica.origin?await replica.namedSetup?.({origin:worker,capability:wanted,platform},cancelled):undefined;
    const ready=ports.candidates===undefined
     ?worker!==replica.origin&&setup?.ready===true
     :(await ports.candidates(platform)).some(row=>row.origin===worker);
    const placement=await decide({kind:"placement",ready,claimed:input.claim?.has(worker)??false});
   if("fault" in placement)return fault(placement.fault,{worker},placement.fault==="worker-checkout-unavailable"?setup!==undefined&&!setup.ready&&setup.detail?{en:{why:": "+setup.detail},de:{why:": "+setup.detail}}:await namedWhy(platform,worker,setup):undefined);
   if(!("selected" in placement))throw refuseBuildV1("invalid","remote-execution.named-placement-decision-required");
   workers=[worker];
   }else{
    const ready:readonly RemoteCandidateV1[]=ports.candidates===undefined?(await replica.peers?.(platform,cancelled,undefined,wanted)??[]).map(origin=>({origin})):await ports.candidates(platform);
    const readLoad=ports.load??(ports.candidates===undefined?async()=>{const {readRemoteExecutionFleetLoadV1}=await import("../../../🚢️status/🟦️.ts");return (await readRemoteExecutionFleetLoadV1({root:input.root,environment:input.environment,signal:cancelled,timeoutMilliseconds:1000}))?.table;}:undefined);
    if(cancelled.aborted)return fault("cancelled",{operation:input.id});
    if(ready.length===0)return fault("worker-checkout-unavailable",{worker:platform??process.platform+"-"+process.arch},await refusedWhy(platform));
   const ranked=readLoad===undefined?ready:await rankRemoteWorkersByLoadV1(ready,readLoad);
   gone=ready.filter(row=>!ranked.some(kept=>kept.origin===row.origin)).map(row=>row.origin);
   const native=reader===undefined?undefined:await nativeRemoteRankingV1(reader,target,ranked,input.claim,cancelled);
   if(cancelled.aborted)return fault("cancelled",{operation:input.id});
   workers=native??selectRemoteWorkersV1(target,ranked,input.claim);
   if(workers.length===0&&(ranked.length>0||gone.length===0)){
    const need=target.headroomMegabytes;
    const short=ranked.filter(row=>row.headroomMegabytes!==undefined&&row.headroomMegabytes<need&&!(input.claim?.has(row.origin)??false)).sort((left,right)=>(right.headroomMegabytes??0)-(left.headroomMegabytes??0)||(left.origin<right.origin?-1:1));
    if(short.length>0&&short.length===ranked.filter(row=>!(input.claim?.has(row.origin)??false)).length){void(ports.demand?.({version:1,requester:replica.origin,operation:`${input.id}:${process.pid}`,megabytes:need})??import("../../../🚢️status/🟦️.ts").then(module=>module.reportRemoteExecutionDemandV1({root:input.root,environment:input.environment,signal:cancelled},{version:1,requester:replica.origin,operation:`${input.id}:${process.pid}`,megabytes:need}))).catch(()=>undefined);const rows=(short.slice(0,6).map(row=>`${row.origin} ${row.headroomMegabytes}`).join(", ")),more=short.length>6?` +${short.length-6}`:"";return fault("unavailable",{detail:rows},{en:{detail:remoteOperationTextV1("en","why.no-room",{need,rows:rows+more})},de:{detail:remoteOperationTextV1("de","why.no-room",{need,rows:rows+more})}});}
    return fault("unavailable",{detail:target.capability});
   }
  }
  if(cancelled.aborted)return fault("cancelled",{operation:input.id});
  enter("session");
  const session=await (ports.openSession??openOffloadSessionV1)({root:input.memoRoot,workspace:input.root,environment:input.environment,signal:cancelled});
  if("decline" in session){
   if(session.decline==="cancelled")return fault("cancelled",{operation:input.id});
   if(session.storeFull)return fault(FLEET_STORE_FULL_REASON_V1,{detail:session.detail});
   const {health}=session;
   if(!health)return fault("unavailable",{detail:session.detail});
   const text=(language:"en"|"de")=>remoteOperationTextV1(language,"fault.unavailable",{detail:cacheHealthTextV1(language,health)});
   return {kind:"fault",fault:{code:"unavailable",en:text("en"),de:text("de")}};
  }
  const {endpoint,content,instance,executionToken,workspace}=session as OffloadSessionV1,origin=workspace===undefined?replica.origin:remoteExecutionOriginV1(workspace,input.environment),seconds=input.budget.seconds+CHECKOUT_TEST_POLICY_V1.timeouts.marginSeconds;
  let last:RemoteOperationOutcomeV1=fault("unavailable",{detail:"no worker"});
  const floor=remoteImplementationFloorWantedV1(input.id)?localImplementationV1(input.root,input.environment):undefined,toolSources=localToolSourcesV1(input.root,resolved.argv,input.environment);
  enter("preparation");
  const overlaid=new Set(input.overlay?.entries?.map(row=>row.path));
  let pins:NonNullable<RemoteOperationRequestV1["pins"]>;
  if(input.workerVerifyLock){
   try{pins=await remoteWorkerVerifiedLockPinsV1(input.root,input.id,shipped,input.environment,cancelled);}
   catch(error){cancelled.throwIfAborted();return fault("failed",{operation:input.id,code:"lock",tail:String(error).slice(-500)});}
   if(pins.some(pin=>overlaid.has(pin.path)))return fault("refused-overlay",{detail:policy.pins.lock.workerVerification.flag});
  }else{
   const lock=await remoteWorkspaceLockCurrentV1(input.root,input.id,shipped,input.environment,cancelled,ports.lock);
   if(lock.kind==="refused")return fault("failed",{operation:input.id,code:"lock",tail:lock.detail});
   pins=remotePinsOfV1(input.root,input.id,shipped).filter(pin=>!overlaid.has(pin.path));
  }
  const closure=await remoteClosureOfAsyncV1(input.root,input.id,shipped,machinePathV1(input.root,".cache",...policy.pins.closure.directory.split("/")),cancelled);
  let carriedSource:CarriedSourceRequestV1|undefined;
  if(input.source!==undefined)try{enter("upload");const seams={ledger:machinePathV1(input.root,".cache",...CARRIED_SOURCE_POLICY_V1.sent.directory.split("/")),content,instance,signal:AbortSignal.any([cancelled,AbortSignal.timeout(CARRIED_SOURCE_POLICY_V1.timeouts.uploadMilliseconds)])};carriedSource=carriedDigestIsV1(input.source)?await (ports.renewSource??renewCarriedSourceV1)({manifest:input.source,...seams}):await (ports.sendSource??sendCarriedSourceV1)({source:input.source,...seams,...input.onSource===undefined?{}:{onProgress:input.onSource}});}catch(error){if(error instanceof CarriedSourceErrorV1)return fault("refused-argument",{operation:input.id,detail:error.message.slice(0,300)});throw error;}
  const turned:RemoteDeclineV1[]=gone.map(worker=>({worker,text:worker,stage:"excluded",predicate:"absent",kind:"permanent"}));let otherwise=false;
  const passing=(row:RemoteDeclineV1):boolean=>row.kind==="momentary"||row.predicate==="absent"||target.kind==="any"&&row.predicate==="drained";
  for(const pin of target.kind==="any"?[...workers,undefined]:workers){
   if(cancelled.aborted)return fault("cancelled",{operation:input.id});
   const asked=pin??"any",waitMs=pin===undefined||target.kind==="worker"?Math.max(1,budget.seconds*1000-cutWaitedMilliseconds):0;
  if(pin===undefined){
   if(otherwise||!turned.some(passing)||turned.some(row=>row.kind==="permanent"&&row.stage==="refused"))break;
   const others=await refusedWhy(platform);
   if(cancelled.aborted)return fault("cancelled",{operation:input.id});
   input.onWaiting?.(turned.filter(passing),budget.seconds,{en:others.en.why,de:others.de.why});
  }
  if(pin!==undefined&&input.claim?.has(pin)){
    if(target.kind!=="worker")continue;
    const placement=await decide({kind:"placement",ready:true,claimed:true});
    if("fault" in placement)return fault(placement.fault,{worker:pin});
    throw refuseBuildV1("invalid","remote-execution.claimed-worker-must-be-refused");
   }
   if(pin!==undefined)input.claim?.add(pin);
   try{
    if(input.workerVerifyLock)try{remoteWorkerVerifiedLockPinsCurrentV1(input.root,pins);}
    catch(error){return fault("failed",{operation:input.id,code:"lock",tail:String(error).slice(-500)});}
    const request:RemoteOperationRequestV1={version:1,kind:"operation",nonce:randomBytes(16).toString("hex"),operation:{id:input.id,arguments:shipped},target:target,cut,language:input.language,budget:input.budget,...input.nativeSource===undefined?{}:{nativeSource:input.nativeSource},...input.retainedSource===undefined?{}:{retainedSource:input.retainedSource},...carriedSource===undefined?{}:{carriedSource},...input.overlay?.entries===undefined?{}:{overlay:input.overlay.entries},...floor===undefined?{}:{implementationFloor:floor},...toolSources===undefined?{}:{toolSources},...pins.length===0?{}:{pins},...closure===undefined?{}:{closure}},problem=remoteOperationProblemV1("Request",request);
    if(problem!==undefined)return fault("refused-argument",{operation:input.id,detail:problem.slice(0,120)});
    const text=JSON.stringify(request);
    if(Buffer.byteLength(text)>policy.limits.maximumRequestBytes)return fault("refused-argument",{operation:input.id,detail:"size"});
    const staging=mkdtempSync(join(tmpdir(),"semio-remote-operation-"));
    try{
     const files=new Map<string,string>([[CHECKOUT_TEST_POLICY_V1.request.path,join(staging,"request.json")]]);
     writeFileSync(join(staging,"request.json"),text);
     for(const [after,bytes] of input.overlay?.bytes??[]){const path=join(staging,after);writeFileSync(path,bytes);files.set(checkoutTestOverlayInputV1(after),path);}
     const capability:RemoteExecutionPropertyV1={name:REMOTE_OPERATION_PROPERTY_V1,value:resolved.row.spec.capability},platform=[...checkoutTestPlatformV1(host,origin,pin,undefined,undefined,pin===undefined),capability,{name:OFFLOAD_POLICY_V1.property.peak,value:String(budget.memoryMegabytes)}].sort((left,right)=>left.name<right.name?-1:left.name>right.name?1:0);
     let uploadStage:string|undefined;
     enter("upload");
     const phase=await runBoundedOffloadPhaseV1(signal=>(ports.ship??shipOffloadActionV1)({onStage:stage=>{uploadStage=stage;},spec:{files,arguments:[checkoutTestProgramV1()],environment:[],outputPaths:[],seconds},content:checkoutContentRecoveryV1(content,ports.now,ports.sleep,{retryStoreFull:input.id==="test-file"}),instance,platform:schedulerDrainPassCarriedV1(platform,input.environment,pin),signal}),{cancelled,milliseconds:CHECKOUT_TEST_POLICY_V1.timeouts.uploadMilliseconds,discard:value=>{if(!("declined" in value))void value.release().catch(()=>{});}});
     if(phase.kind==="cancelled")return fault("cancelled",{operation:input.id});
     if(phase.kind==="timeout"){
      input.onDeclined?.(asked,"upload-timeout",uploadStage===undefined?undefined:{phase:"upload",reason:uploadStage});
      return fault("upload-timeout",{seconds:CHECKOUT_TEST_POLICY_V1.timeouts.uploadMilliseconds/1000});
     }
     if("declined" in phase.value){otherwise=true;input.onDeclined?.(asked,"refused",{phase:"upload",reason:phase.value.declined});last=fault("unavailable",{detail:phase.value.detail});continue;}
     const built=phase.value,progress=createRemoteProgressV1(ports.now??Date.now);
     let execution,executingObserved=false,following:ReturnType<typeof followCheckoutTestChunksV1>|undefined;
     const begin=():void=>{
      if(following||cancelled.aborted)return;
      following=followCheckoutTestChunksV1({nonce:request.nonce,read:(hash,signal)=>(ports.readChunk??((key,abort)=>content.readActionResult(instance,key,abort)))(hash,signal),onText:(piece,worker)=>{input.onOutput?.(piece,worker);const latest=progress.push(piece);if(latest!==undefined)input.onProgress?.(latest,worker);},signal:cancelled,pollMilliseconds:CHECKOUT_TEST_POLICY_V1.stream.pollMilliseconds},target.kind==="worker"?reader:undefined);
      if(pin!==undefined)input.onAccepted?.(pin);
     };
     enter("execution");
     try{
      execution=await (ports.execute??executeOffloadV1)({retrySilentAttach:true,requeueMilliseconds:OFFLOAD_POLICY_V1.timeouts.operationRequeueMilliseconds,rideThroughMilliseconds:OFFLOAD_POLICY_V1.timeouts.operationRideThroughMilliseconds,deadlineMilliseconds:seconds*1000+waitMs,executeMilliseconds:offloadExecuteBudgetMillisecondsV1(seconds)+waitMs,...waitMs>0?{queueMilliseconds:waitMs,waitingMilliseconds:waitMs}:{},endpoint,token:executionToken,...(workspace===undefined||executionToken!==undefined?{}:{sign:(method:string,body:string)=>fleetHeadersV1(workspace,"submit","execution","POST",`http://x/${method}`,body)}),instance,action:built.digest,signal:cancelled,onStage:stage=>{if(stage==="EXECUTING"){executingObserved=true;begin();}},repair:(missing,signal)=>built.repair(missing,signal)});
     }finally{void built.release();await following?.stop();}
     if(execution.kind==="declined"){
      if(cancelled.aborted||execution.reason==="cancelled")return fault("cancelled",{operation:input.id});
      if(execution.phase==="scheduler-preparation"){otherwise=true;input.onInfrastructureFailure?.(execution.phase);last=fault(execution.phase,{detail:offloadShownV1(execution.detail,200)});continue;}
      const typed=remoteFaultOfLineV1(execution.detail);
      if(execution.reason==="no-idle-machine"){
       const decline=remoteDeclineOfV1(execution.refusal,asked,execution.detail);turned.push(decline);
       if(decline.stage==="unstated")countOffloadUnstatedRefusalV1(input.root);
       input.onDeclined?.(asked,typed!==undefined&&RETRY_V1.has(typed.code)?typed.code:"refused",{phase:"execution",reason:execution.reason,...typed===undefined?{}:{faultCode:typed.code},decline});
       last=typed===undefined?fault("unavailable",{detail:offloadShownV1(execution.detail,800)}):{kind:"fault",fault:typed,worker:asked};continue;
      }
      if(typed!==undefined){const passes=typed.code==="no-headroom"?"headroom":typed.code==="behind"?"replica-behind":undefined;if(passes===undefined)otherwise=true;else turned.push({worker:asked,text:execution.detail,stage:"refused",predicate:passes,kind:"momentary"});input.onDeclined?.(asked,RETRY_V1.has(typed.code)?typed.code:"refused",{phase:"execution",reason:execution.reason,faultCode:typed.code});last={kind:"fault",fault:typed,worker:asked};if(RETRY_V1.has(typed.code))continue;return last;}
      if(execution.reason==="infrastructure"){turned.push({worker:asked,text:execution.detail,stage:"refused",predicate:"infrastructure",kind:"momentary"});input.onInfrastructureFailure?.();last=fault("infrastructure",{detail:offloadShownV1(execution.detail,200)});continue;}
      if(execution.reason==="queue-timeout")turned.push({worker:asked,text:execution.detail,stage:"excluded",predicate:"queue",kind:"momentary"});else otherwise=true;
      input.onDeclined?.(asked,"refused",{phase:"execution",reason:execution.reason});last=execution.reason==="queue-timeout"&&(waitMs>0||executingObserved)?await waitedInVain(executingObserved&&execution.waitedOn===undefined,execution.waitedOn):fault("unavailable",{detail:offloadShownV1(execution.detail,800)});continue;
     }
     enter("download");
     const outputs=await withDeadline(CHECKOUT_TEST_POLICY_V1.timeouts.downloadMilliseconds,cancelled,downloading=>(ports.read??readOffloadOutputsV1)(content,instance,execution.actionResult,"",[],downloading));
     enter("verification");
     if(outputs.stdout.length>policy.limits.maximumResultBytes)return{kind:"fault",fault:remoteFaultV1("too-large",{maximum:policy.limits.maximumResultBytes}),worker:asked};
     let parsed:unknown;
     try{parsed=JSON.parse(outputs.stdout.toString("utf8"));}catch{return fault("failed",{operation:input.id,code:outputs.exitCode,tail:outputs.stderr.toString("utf8").slice(-300)});}
     const invalid=remoteOperationProblemV1("Result",parsed);
     if(invalid!==undefined)return fault("failed",{operation:input.id,code:outputs.exitCode,tail:invalid.slice(0,200)});
     const result=parsed as RemoteOperationResultV1;
     if((pin!==undefined&&result.origin!==pin)||result.operation!==input.id)return fault("result-identity",{operation:input.id});
      if(pin===undefined)input.onAccepted?.(result.origin);
     if(result.fault?.code==="no-result"){
      otherwise=true;input.onDeclined?.(result.origin,"no-result",{phase:"execution",reason:"no-result",faultCode:"no-result"});last={kind:"fault",fault:result.fault,worker:result.origin};continue;
     }
     if(result.fault!==undefined){
      if(input.source!==undefined&&input.output!==undefined&&result.artifacts!==undefined&&result.artifacts.length>0)await (ports.fetchArtifacts??fetchRemoteArtifactsV1)({artifacts:result.artifacts,content,instance,output:input.output,signal:cancelled}).catch(()=>[]);
      return{kind:"fault",fault:result.fault,worker:result.origin};
     }
     remoteMeasuredRecordV1({root:input.root,memoRoot:input.memoRoot,id:input.id,arguments:input.arguments,exitCode:outputs.exitCode,...outputs.peakMegabytes===undefined?{}:{peakMegabytes:outputs.peakMegabytes}});
     if(input.nativeSource){try{
      if(outputs.exitCode!==0||!result.nativeSignature)throw refuseBuildV1("invalid","remote-execution.signed-successful-action-required");
      const {verifyNativeSourceOutcomeV1}=await import("../🧾️native-source/🟦️.ts"),evidence=verifyNativeSourceOutcomeV1(input.nativeSource,request.nonce,nativeFile!,result),{nativeSourceSignatureTextV1,NATIVE_SOURCE_SIGNATURE_LABEL_V1}=await import("../🧾️native-source/🔏️signature/🟦️.ts"),text=nativeSourceSignatureTextV1(result.origin,result.operation,evidence);
      let verified:boolean;
      if(ports.nativeVerify)verified=await ports.nativeVerify(result.origin,text,result.nativeSignature);
      else{const {readFleetMachineV1,createFleetRegistryV1,fleetIdentityDirectoryV1,verifyFleetDocumentV1}=await import("../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"),{fleetStoreRootV1}=await import("../../../../🌐️remote-cache/🛰️fleet/🟦️.ts"),machine=readFleetMachineV1(input.root),store=input.environment.SEMIO_FLEET_STORE_ROOT??fleetStoreRootV1(input.root);if(!machine||!store)throw refuseBuildV1("invalid","remote-execution.registered-fleet-verifier-required");const registry=createFleetRegistryV1({storeRoot:store,group:machine.group,pinsPath:join(fleetIdentityDirectoryV1(input.root),"pins-native-source.json")});verified=await verifyFleetDocumentV1(registry,result.origin,"worker",NATIVE_SOURCE_SIGNATURE_LABEL_V1,text,result.nativeSignature);}
      if(!verified)throw refuseBuildV1("invalid","remote-execution.worker-signature-differs");
     }catch{return fault("result-identity",{operation:input.id});}}
     if(input.retainedSource&&outputs.exitCode===0){try{
      const {verifyProcessMatrixWorkerOutcomeV1,PROCESS_MATRIX_SIGNATURE_LABEL_V1}=await import("../🧾️process-matrix/🟦️.ts");
      const verify=ports.processVerify??(async(origin:string,text:string,signature:string)=>{const {readFleetMachineV1,createFleetRegistryV1,fleetIdentityDirectoryV1,verifyFleetDocumentV1}=await import("../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"),{fleetStoreRootV1}=await import("../../../../🌐️remote-cache/🛰️fleet/🟦️.ts"),machine=readFleetMachineV1(input.root),store=input.environment.SEMIO_FLEET_STORE_ROOT??fleetStoreRootV1(input.root);if(!machine||!store)throw refuseBuildV1("invalid","remote-execution.registered-fleet-verifier-required");return verifyFleetDocumentV1(createFleetRegistryV1({storeRoot:store,group:machine.group,pinsPath:join(fleetIdentityDirectoryV1(input.root),"pins-process-matrix.json")}),origin,"worker",PROCESS_MATRIX_SIGNATURE_LABEL_V1,text,signature);});
      await verifyProcessMatrixWorkerOutcomeV1(request,result.origin,result,verify);
     }catch{return fault("result-identity",{operation:input.id});}}
     let written:readonly string[]|undefined;
     if(result.artifacts!==undefined&&result.artifacts.length>0&&input.output!==undefined){
      enter("artifacts");
      try{written=await (ports.fetchArtifacts??fetchRemoteArtifactsV1)({artifacts:result.artifacts,content,instance,output:input.output,signal:cancelled});}
      catch(error){if(cancelled.aborted)return fault("cancelled",{operation:input.id});return{kind:"fault",fault:remoteFaultV1("artifact",{detail:String((error as Error)?.message??error).slice(0,200)}),worker:result.origin};}
     }
     const notice=checkoutTestLogNoticeV1(execution.actionResult.execution_metadata,input.language);
     if(notice!=="")input.onLogUploadRefused?.(notice,result.origin);
     enter("adoption");
     const adopted=await adoptIfNamedV1(result.adoption,ports.adopt,cancelled);
     if(adopted!==undefined&&"fault" in adopted)return{kind:"fault",fault:adopted.fault,worker:result.origin};
     return{kind:"done",worker:result.origin,result,seconds:result.seconds,...adopted===undefined?{}:{adopted},...written===undefined?{}:{written}};
    }finally{rmSync(staging,{recursive:true,force:true});}
   }finally{if(pin!==undefined)input.claim?.delete(pin);}
  }
  return last;
 }catch(error){
  if(cancelled.aborted)return fault("cancelled",{operation:input.id});
  if(error instanceof CheckoutReplicaObservationErrorV1){
   const code="unavailable";
   return {kind:"fault",fault:{code,en:remoteOperationTextV1("en","fault."+code,{detail:error.en}),de:remoteOperationTextV1("de","fault."+code,{detail:error.de})}};
  }
  const full=error instanceof RemoteExecutionContentErrorV1&&error.status===507;
  const code=full?FLEET_STORE_FULL_REASON_V1:"unavailable",limit=full?policy.limits.maximumTailCharacters:200;
  if(error instanceof RemoteExecutionContentErrorV1&&error.refusal&&error.status!==undefined){
   const {address,reason}=error.refusal,status=error.status;
   const text=(language:"en"|"de")=>{
    const summary=remoteOperationTextV1(language,"detail.content-http",{status,address});
    return remoteOperationTextV1(language,"fault."+code,{detail:(reason?summary+": "+reason:summary).slice(0,limit)});
   };
   return {kind:"fault",fault:{code,en:text("en"),de:text("de")}};
  }
  return fault(code,{detail:String((error as Error)?.message??error).slice(0,limit)});
 }
}

async function adoptIfNamedV1(adoption:RemoteAdoptionV1|undefined,port:RemoteAdoptPortV1|undefined,signal:AbortSignal):Promise<Readonly<{generation:number;digest:string}>|Readonly<{fault:RemoteFaultV1}>|undefined>{
 if(adoption===undefined||port===undefined)return undefined;
 const outcome=await adoptRemoteGenerationV1({adoption,port,signal});
 return outcome.ok?{generation:outcome.generation,digest:outcome.digest}:{fault:outcome.fault};
}
