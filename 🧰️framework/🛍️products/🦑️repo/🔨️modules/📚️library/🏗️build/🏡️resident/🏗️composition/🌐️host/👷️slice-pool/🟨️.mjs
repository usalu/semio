/** 👷 A bounded pool of slice workers for the host service: loading a graph slice (membership, facts, re-inference of the stale owners) is long synchronous work, so it runs in its own process (never a thread: a thread busy in synchronous work cannot be stopped) and the service's event loop keeps answering status and cached plans. At most `maximum` loads run at once, loads of one workspace root run one after the other (they share one fact store), a load runs under the collector target of a graph child (`graphChildHeapBytesV1`), not the larger one of the resident service it inherits: its garbage, not its data, was most of its resident size (7.7 GB resident for a live set of 0.5 GB), and a load that large leaves the capacity gate no memory for the farm workers that would shorten it; a load is cancellable (its process group gets SIGINT, then SIGKILL after 2 s, from the service main thread) and reports a heartbeat so a client sees progress.
 * @see ../../../🏛️service/🌐️host/🟨️.mjs */
import {createProcessWorkerV1,errorOfMessageV1,workerCauseV1} from "./🧵️process/🟨️.mjs";
import {GRAPH_MEMORY_POLICY_V1} from "../../../../🧠️memory/🟨️.mjs";
import {GRAPH_CUT_POLICY_V1,graphCutAfterV1,graphCutEnvironmentV1,graphCutLearnedV1,graphCutStartLevelV1,graphCutV1} from "../../../../🧠️memory/✂️cut/🟨️.mjs";
import {SLICE_RECYCLE_POLICY_V1,sliceRecycleEnvironmentV1,sliceRecycleHeapMegabytesV1,sliceRecycleReplacementV1} from "../../../../🧠️memory/♻️recycle/🟨️.mjs";
import {graphChildEnvironmentV1} from "../../../../🧠️memory/🐏️child-environment/🟨️.mjs";
import {LEASE_OWNER_ENVIRONMENT_V1} from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🗂️registry/🟦️.ts";
import {READY_SLICE_REPORT_POLICY_V1,SLICE_REPORT_SAMPLE_MILLISECONDS_V1} from "../../../../🧠️memory/📋️slice-report/🏷️owner/🟦️.ts";
import {hostProfileV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪞️profile/🟦️.ts";
import {createOwnedPauseV1} from "../../../../../../../../../🔨️modules/🏃️process/🪓️termination/🚦️guard/🟦️.ts";
import {createProcessHoldsV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⏯️resume/🟦️.ts";
import {HostCapacityRefusedV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
/** 🚪️ The refusals of the capacity gate that say how much the host can give: the pool cuts to fit `values.capacity` (or `values.reach` for a growth) and never reads the text. */
const HOST_FIT_REFUSALS_V1=new Set(["memoryNeverFits","memoryUnreachable","growthExceedsHost"]);
const offeredOfRefusalV1=failure=>{if(!(failure instanceof HostCapacityRefusedV1)||!HOST_FIT_REFUSALS_V1.has(failure.refusal))return 0;const offered=Number(failure.refusal==="growthExceedsHost"?failure.values.reach:failure.values.capacity);return Number.isFinite(offered)&&offered>0?offered:0;};
import {HOST_POLICY_V1,renderBothV1} from "../../../📨️protocol/🎚️policy/🟨️.mjs";
import formatStampSchema from "../../../../🧷️format-stamps/🧬️schema/🔣️.json" with {type:"json"};

/** ⏳ What a slice worker says first when it ends because a source a peer just edited imports a module that is not there yet: the replica has not settled, so the restart is waited for (bounded by the settle budget) and never counted as the same deterministic failure. */
const UNSETTLED_PREFIX_V1=formatStampSchema.$defs.Protocol.const.loadFailure.unsettledPrefix;
/** 🧊️ The start of the cause of a worker whose source facts a repeated inference could not refresh; a load that ends this way the declared number of times in a row is started once more (the worker refreshes those facts in a targeted way) before it is refused.
 * @see ../../../../👁️observation/🟨️.mjs `staleSourceFactsErrorV1` */
const STALE_FACTS_PREFIX_V1="Stale source facts that a repeated inference cannot refresh";
import {buildGraphScopeKeyV1,buildInvocationGraphSelectionV1} from "../../../../🕸️graph/🚪️admission/🟦️.ts";
import {buildGraphSelectionCoversV1,coalesceBuildGraphSelectionsV1} from "../../../../🕸️graph/🚪️admission/🧺️coalesce/🟦️.ts";
import {planGuardVerdictV1,sliceAdmissionV1,sliceBookingV1,sliceCeilingMegabytesV1,sliceClosureMegabytesV1,sliceUnmeasuredBookingV1,sliceShrinkKeepV1,sliceWarmBookingV1,sliceShrinkVerdictV1,SLICE_WARM_SCOPE_SUFFIX_V1,sliceLeanMegabytesV1,sliceCutBookingV1,sliceMeasuredFloorV1,sliceLimitPolicyV1,slicePlanCeilingMegabytesV1,sliceRunAloneV1} from "./🧱️limit/🟨️.mjs";
import {createOverBudgetWarnWatchV1,createPressureWatchV1,hostPressureLevelV1} from "./🌡️pressure/🟨️.mjs";
import {sliceSilentV1} from "./🔕️quiet/🟨️.mjs";
import {awaitImplementationQuietV1,quietBudgetV1,implementationDriftPathsV1,implementationPathShownV1,implementationStampsV1,missingImportOfV1,missingModuleOfV1,liveMissingModuleOfV1,missingUnderV1,awaitMissingImportV1,lastChangeOfV1} from "./🔕️quiet/🟨️.mjs";
import {RETENTION_POLICY_V1,reservationWatchV1} from "../../../../🧠️memory/🪫️retention/🟨️.mjs";
import {awaitHostWardenCalmV1,claimHostWardenSubjectV1,hostWardenHoldsProcessV1,readHostWardenStateV1,releaseHostWardenClaimV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {SLICE_JOB_VARIABLE_V1,createReaperV1,deadServiceRowV1,listProcessesV1,sliceJobTokenV1} from "./🧹️reap/🟨️.mjs";
import {snapshotKeyV1,snapshotWorkerV1} from "../../../../📸️snapshot/📌️read/🟦️.ts";
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";

/** 🔑 The identity of a slice load: loads with the same root, arguments, tool and graph policy produce the same slice, so they are one load. */
/** 🚦 The urgency of a slice load (0 is most urgent, 5 when a client names none): the pool serves the most urgent waiter first, equal urgency in arrival order. */
export const slicePriorityV1=priority=>Number.isInteger(priority)&&priority>=0&&priority<=9?priority:5;

export const shareKeyV1=request=>JSON.stringify([String(request.root),request.arguments??null,request.tool??null,request.graphPolicy??null,request.grant??null,request.owner??null,snapshotKeyV1(request.snapshot)]);

/** 📣️ Reports only the capacity evidence that caused a cut. */
export function sliceCutProgressV1(error,used,budget,measured){
 const offered=Number(error?.offeredMegabytes),needed=Number(error?.neededMegabytes),current=Number(measured??error?.currentMegabytes),limit=Number(error?.limitMegabytes);
 if(offered>0&&needed>0)return{key:"cut-offered",used,budget,kind:String(needed),limit:offered};
 if(current>0&&limit>0)return{key:"cut-grant",used,budget,kind:String(current),limit};
 return{key:"cut-unmeasured",used,budget};
}

/** 🪪️ The environment of the script process of one slice load: the environment of the service without any client grant or lease owner (the service is shared, so it never carries a token), and with the lease owner of the requesting client when the request names one, so whoever reaps by that token stops its own work and nothing else. A pure function.
 * @see ../../../🧪️tests/🪪️request-owner/🟦️.ts */
export function sliceWorkerEnvironmentV1(base,request){
 const environment={...base};
 delete environment[READY_SLICE_REPORT_POLICY_V1.grantEnvironment];delete environment[LEASE_OWNER_ENVIRONMENT_V1];
 if(typeof request?.owner==="string"&&request.owner!=="")environment[LEASE_OWNER_ENVIRONMENT_V1]=request.owner;
 return environment;
}

export const predecessorWorkAdvancedV1=(before,after)=>Number.isSafeInteger(before?.pid)&&before.pid>1&&Number.isSafeInteger(before.startMs)&&before.startMs>0&&typeof before.instance==="string"&&/^[0-9a-f]{16}$/u.test(before.instance)&&Number.isSafeInteger(before.workSequence)&&before.workSequence>=0&&after?.pid===before.pid&&after.startMs===before.startMs&&after.instance===before.instance&&Number.isSafeInteger(after.workSequence)&&after.workSequence>before.workSequence;

export function createSlicePoolV1({workerUrl,watchdog=HOST_POLICY_V1.sliceWatchdog,alive=worker=>typeof worker.alive==="function"?worker.alive():true,maximum=2,silence=HOST_POLICY_V1.sliceSilence,heartbeatMilliseconds=2000,admits=undefined,budgetMegabytes=Infinity,marginMegabytes=0,elasticity={},headroom=()=>({limitBytes:Infinity,currentBytes:process.memoryUsage().rss}),sampleMilliseconds=1000,note=()=>undefined,captured=undefined,createWorker=(url,data,env)=>createProcessWorkerV1(url,data,env,{...graceMilliseconds===undefined?{}:{graceMilliseconds},...captured===undefined?{}:{captured}}),pressure=()=>createPressureWatchV1(),limiter,learned={read:()=>0,write:()=>undefined},predecessor=()=>undefined,predecessorBoundMilliseconds=Infinity,reserve,observe,unlearnedMegabytes=0,hostMegabytes=hostProfileV1().totalMegabytes,graceMilliseconds,claimRefreshMilliseconds=60000,listProcesses=listProcessesV1,reaper=createReaperV1(graceMilliseconds===undefined?{}:{graceMilliseconds}),planGuard=HOST_POLICY_V1.slicePlanGuard,restartPolicy={backoffMilliseconds:HOST_POLICY_V1.sliceRestartBackoffMilliseconds,settleMilliseconds:HOST_POLICY_V1.sliceRestartSettleMilliseconds,progressMilliseconds:HOST_POLICY_V1.sliceRestartProgressMilliseconds,totalMaximum:HOST_POLICY_V1.sliceRestartTotalMaximum,sameCauseMaximum:HOST_POLICY_V1.sliceRestartSameCauseMaximum},quietPolicy={milliseconds:HOST_POLICY_V1.sliceRestartQuietMilliseconds,maximumMilliseconds:HOST_POLICY_V1.sliceRestartQuietMaximumMilliseconds,totalMaximumMilliseconds:HOST_POLICY_V1.sliceRestartQuietTotalMaximumMilliseconds,floorMilliseconds:HOST_POLICY_V1.sliceRestartQuietFloorMilliseconds},implementationStamps=implementationStampsV1,missingImportWait=awaitMissingImportV1,lastChange=lastChangeOfV1,wallNow=()=>Date.now(),cutPolicy=GRAPH_CUT_POLICY_V1,growth=HOST_POLICY_V1.sliceGrantGrowth,runAlone=HOST_POLICY_V1.sliceRunAlone,coalesce=HOST_POLICY_V1.sliceCoalesce,claims={claim:claimHostWardenSubjectV1,release:releaseHostWardenClaimV1},wardenHolds=pid=>hostWardenHoldsProcessV1(pid),recycle=SLICE_RECYCLE_POLICY_V1,retention=RETENTION_POLICY_V1,wardenHold=()=>{if(reserve===undefined)return undefined;try{const state=readHostWardenStateV1();return state?.hold===true?{level:state.level,trigger:state.trigger}:undefined;}catch{return undefined;}},hostPressure=()=>hostPressureLevelV1(),report=line=>{try{process.stderr.write(line+"\n");}catch{}},now=()=>performance.now(),awaitCalm=(signal,line)=>reserve===undefined?Promise.resolve(0):awaitHostWardenCalmV1({operation:"restart",...signal===undefined?{}:{signal},report:line}),planLimitMegabytes=hostMegabytes>0&&hostMegabytes<GRAPH_MEMORY_POLICY_V1.serveHostMegabytes&&process.env.SEMIO_GRAPH_PLAN_LIMIT_MB!=="off"?sliceCeilingMegabytesV1({hostMegabytes,hostCapBasisPoints:elasticity.hostCapBasisPoints,maximumMegabytes:elasticity.maximumMegabytes}):Infinity}){
 const maximumNow=typeof maximum==="function"?()=>{let largestMegabytes=0,heldMegabytes=0;for(const row of running.values()){largestMegabytes=Math.max(largestMegabytes,Number(row.grantedMegabytes)||0);heldMegabytes+=Number(row.treePeakMegabytes)||0;}return Math.max(1,Math.floor(Number(maximum({largestMegabytes,heldMegabytes}))||1));}:()=>maximum;
 if(typeof maximum!=="function"&&(!Number.isSafeInteger(maximum)||maximum<1))throw refuseBuildV1("invalid","resident.positive-worker-maximum-required");
 if(!Number.isFinite(marginMegabytes)||marginMegabytes<0||!(budgetMegabytes>=0))throw refuseBuildV1("invalid","resident.finite-memory-margin-and-budget-required");
 const maximumReadmissions=Math.max(1,growth.maximum);
 const waiting=[],occupants=new Set(),counters={started:0,completed:0,failed:0,cancelled:0,overBudget:0,overGrant:0,pressured:0,grown:0,bookedSmaller:0,shrunk:0,joined:0,merged:0,split:0};
 const closureSizes=new Map();
 const learnedPeak=(scope,kind)=>Math.min(learned.read(scope,kind,scope.endsWith(SLICE_WARM_SCOPE_SUFFIX_V1)),sliceCeilingMegabytesV1({hostMegabytes,hostCapBasisPoints:elasticity.hostCapBasisPoints,maximumMegabytes:elasticity.maximumMegabytes}));
 let handing,aloneBy,active=0,pending=0,sequence=0,recent=[],learnedLevel;const sharing=new Map();const running=new Map(),loads=new Map(),stale=deadServiceRowV1(),reaping=new Set();
 const scopeOf=load=>({pids:load.pids,match:row=>row.token===load.token||process.platform==="win32"&&running.size===0&&row.ppid===process.pid&&!load.baseline.has(row.pid)});
 const reaped=load=>{const scope=scopeOf(load),task=reaper.reap({...scope,match:row=>scope.match(row)||stale(row)}).catch(()=>0).finally(()=>reaping.delete(task));reaping.add(task);return task;};
 const sweepAtExit=()=>{for(const load of loads.values())reaper.killNow(scopeOf(load));reaper.killNow({match:stale});};
 process.once("exit",sweepAtExit);
 void reaper.reap({match:stale}).catch(()=>0);
 let pumpTimer;
 const stopPump=()=>{if(pumpTimer!==undefined){clearInterval(pumpTimer);pumpTimer=undefined;}};
 function pump(){
  while(waiting.length>0&&(admits!==undefined||active<maximumNow())){
   let at=-1;for(let index=0;index<waiting.length;index++)if(waiting[index].fits()&&(at<0||waiting[index].rank()<waiting[at].rank()))at=index;
   if(at<0)break;
   waiting.splice(at,1)[0].resolve();
  }
  if(waiting.length===0)stopPump();
 }
 const roomForWorker=(signal,rank=()=>5,fits)=>new Promise((resolve,reject)=>{
  signal?.throwIfAborted();
  const entry={rank,fits,resolve:()=>{signal?.removeEventListener("abort",entry.abort);resolve();},abort:()=>{const at=waiting.indexOf(entry);if(at>=0)waiting.splice(at,1);if(waiting.length===0)stopPump();reject(signal.reason);}};
  signal?.addEventListener("abort",entry.abort,{once:true});
  waiting.push(entry);pump();
  if(waiting.length>0&&(typeof maximum==="function"||admits!==undefined)&&pumpTimer===undefined){pumpTimer=setInterval(pump,sampleMilliseconds);pumpTimer.unref?.();}
 });
 const reserving=async(megabytes,minimumMegabytes,signal,onProgress,reduced=false,extra={},via=reserve,zeroIsDenial=false)=>{
  const started=performance.now();
  let wait,announced=false;
  const say=granted=>{
   if(signal?.aborted)return;
   announced=true;note();
   try{onProgress?.(Math.round(performance.now()-started),{phase:"reservation",reservation:{requested:megabytes,...granted!==undefined?{granted}:wait!==undefined?{wait}:{}}},granted!==undefined);}catch{}
  };
  const beat=setInterval(say,heartbeatMilliseconds);beat.unref?.();
  try{
   const result=await via({megabytes,minimumMegabytes,...extra,signal,onWait:facts=>{wait=facts;}}),size=typeof result==='number'?result:result?.megabytes;
   if((announced||wait!==undefined||reduced||size<megabytes)&&Number.isSafeInteger(size)&&!(zeroIsDenial&&size===0))say(size);
   return result;
  }finally{clearInterval(beat);}
 };
 const runningFits=needMegabytes=>{let runningMegabytes=0,heldMegabytes=0;for(const row of running.values()){runningMegabytes+=Math.max(Number(row.grantedMegabytes)||0,Number(row.treePeakMegabytes)||0);heldMegabytes+=Number(row.treePeakMegabytes)||0;}return admits({runningLoads:active,runningMegabytes,heldMegabytes,needMegabytes});};
 const release=state=>{occupants.delete(state);active--;pump();};
 const waitForWorker=(signal,rank,fits,onProgress)=>holding(roomForWorker(signal,rank,fits),undefined,onProgress,()=>({key:"queued-pool",used:active,budget:maximumNow(),limit:waiting.length,kind:occupiedPhase()}));
 const occupiedPhase=()=>{const phases=new Set([...occupants].map(row=>row.phase));return phases.size===1?[...phases][0]:phases.size>1?"mixed":"starting";};
 /** ⏳ Keeps a queued load audible: while it waits for the load ahead or for a free worker it reports a heartbeat decision to its client, and leaves the wait when the client goes away. */
 const holding=(wait,signal,onProgress,decision)=>{
  const started=performance.now(),beat=onProgress===undefined?undefined:setInterval(()=>{note();const row=decision();onProgress(Math.round(performance.now()-started),{phase:"queue",done:row.done??0,total:row.total??0,running:[],decision:row},false);},heartbeatMilliseconds);beat?.unref?.();
  const gate=signal===undefined?wait:new Promise((resolve,reject)=>{if(signal.aborted){reject(signal.reason);return;}const abort=()=>reject(signal.reason);signal.addEventListener("abort",abort,{once:true});wait.then(resolve,reject).finally(()=>signal.removeEventListener("abort",abort));});
  return gate.finally(()=>clearInterval(beat));
 };
 /** ⏱️ Waits for `promise` at most the watchdog bound: a process that never reports its end must not hold a slot. */
 const bounded=promise=>new Promise(resolve=>{const timer=setTimeout(resolve,watchdog.goneBoundMilliseconds);timer.unref?.();Promise.resolve(promise).then(resolve,resolve).finally(()=>clearTimeout(timer));});
 const runWorker=(request,memoryScope,signal,onProgress,limit,reservation,waveBasisPoints=10000,cut=graphCutV1(0,cutPolicy),outcome={},wantsReport=()=>false,carried=undefined,aloneRun=undefined,retryFloorMegabytes=0)=>new Promise((resolve,reject)=>{
  const bound=snapshotWorkerV1(request,sliceWorkerEnvironmentV1(process.env,request)),environment=bound.environment;
  if(reservation?.megabytes>0&&environment.SEMIO_HOST_CAPACITY!=="off"){
   const{budgetEnvironment,minimumBudgetMegabytes,grantShare}=GRAPH_MEMORY_POLICY_V1;
   const managed=Math.max(minimumBudgetMegabytes,Math.floor(Math.max(reservation.megabytes,aloneRun?.wantedMegabytes??0)*grantShare)),configured=Number(environment[budgetEnvironment]);
   if(environment[budgetEnvironment]===undefined||Number.isFinite(configured)&&configured>managed)environment[budgetEnvironment]=String(managed);
  }
  counters.started++;const index=++sequence,token=sliceJobTokenV1(process.pid,index),load={token,pids:new Set(),baseline:new Set(process.platform==="win32"?listProcesses().filter(row=>row.ppid===process.pid).map(row=>row.pid):[])},worker=createWorker(workerUrl,{...bound.data,heartbeatMilliseconds},{...environment,SEMIO_SLICE_WAVE_BASIS_POINTS:String(waveBasisPoints),...graphChildEnvironmentV1(),...graphCutEnvironmentV1(cut,cutPolicy),...recycle===null?{}:sliceRecycleEnvironmentV1(carried,recycle,hostMegabytes,{grantMegabytes:reservation?.megabytes}),...Number.isFinite(planLimitMegabytes)?{[GRAPH_MEMORY_POLICY_V1.planCeilingEnvironment]:String(Math.floor(planLimitMegabytes))}:{},[HOST_POLICY_V1.memoryPurge.environmentVariable]:String(HOST_POLICY_V1.memoryPurge.delayMilliseconds),[SLICE_JOB_VARIABLE_V1]:token}),started=now(),entry={index,sample:undefined};running.set(index,entry);loads.set(token,load);outcome.started=true;outcome.spawned?.();
  let settled=false,vanished=false;
  const finish=(done,value)=>{if(settled)return;settled=true;if(holding!==undefined||parked||growing){holding=undefined;parked=false;pauses.liftAll();}try{if(worker.pid!==undefined)claims.release(worker.pid);}catch{}outcome.peakMegabytes=entry.peakMegabytes??0;const learnedMegabytes=done===resolve||value?.code==='memory-budget'?entry.peakMegabytes:entry.treePeakMegabytes;try{if(learnedMegabytes&&!entry.cancelled&&value?.code!=="plan-cut"&&value?.code!=="slice-recycle")learned.write(Math.round(learnedMegabytes*(value?.code==='memory-budget'||value?.code==='plan-grant'?(elasticity.learnedGrowthBasisPoints??10000)/10000:1)),memoryScope,memoryKindOf(request));}catch{}running.delete(index);if(entry.sample!==undefined)recent=[{index,sample:entry.sample},...recent].slice(0,maximumNow());clearInterval(beat);clearInterval(guard);signal?.removeEventListener("abort",abort);const gone=bounded(vanished?undefined:Promise.resolve().then(()=>worker.terminate?.())).then(()=>reaped(load)).then(()=>limit?.release()).catch(()=>undefined).finally(()=>{loads.delete(token);reservation?.release();});outcome.gone=gone;if(done===reject&&value!==null&&typeof value==="object"){try{Object.defineProperty(value,"gone",{value:gone,enumerable:false,configurable:true});}catch{}}done(value);};
  const abort=()=>{counters.cancelled++;entry.cancelled=true;finish(reject,signal.reason??new Error("cancelled"));};
  let settling;
  const ceilingMegabytes=hostMegabytes>0?Math.max(Math.floor(hostMegabytes*planGuard.ceilingBasisPoints/10000),planLimitMegabytes):Infinity;
  let denials=0,parked=false,growing=false,stalled=false,unfunded=false,grownMegabytes=0,shrunkMegabytes=0,shrinking=false,shrinks=0,reservationState,growths=0,deniedAt,holding,heldMilliseconds=0;
  const granted=()=>(Number(reservation?.megabytes)||0)+grownMegabytes-shrunkMegabytes;
  const bookableMegabytes=hostMegabytes>0?Math.min(sliceCeilingMegabytesV1({hostMegabytes,hostCapBasisPoints:elasticity.hostCapBasisPoints,maximumMegabytes:elasticity.maximumMegabytes}),hostMegabytes-planGuard.reserveMegabytes):Infinity;
  let claimedAt=now();const loadStartedAt=claimedAt;
  const claim=stopped=>{claimedAt=now();entry.grantedMegabytes=granted();try{if(worker.pid!==undefined&&granted()>0&&environment.SEMIO_HOST_CAPACITY!=="off")claims.claim(worker.pid,{grantMegabytes:granted(),stopped,owner:"slice-pool"});}catch{}};
  claim(false);
  let owned;
  const pause=signalName=>{try{if(typeof worker.suspend==="function"&&signalName==="SIGSTOP")worker.suspend();else if(typeof worker.resume==="function"&&signalName==="SIGCONT")worker.resume();else if(worker.pid!==undefined){owned??=createOwnedPauseV1(worker.pid,"slice-pool pause");if(signalName==="SIGSTOP")owned.stop();else owned.resume();}}catch{}};
  const pauses=createProcessHoldsV1({stop:()=>pause("SIGSTOP"),resume:()=>pause("SIGCONT"),foreign:()=>{try{return worker.pid!==undefined&&wardenHolds(worker.pid);}catch{return false;}}});
  const unpark=()=>{if(!parked)return;parked=false;pauses.lift("parked");claim(false);};
  const lacksFunding=(megabytes,reason,extra={})=>Object.assign(new Error(Object.values(renderBothV1("host-slice-grant-unfundable",{peak:Math.round(megabytes),cap:Math.round(granted()),reason})).join("\n")),{code:"plan-grant-unfundable",currentMegabytes:Math.round(megabytes),limitMegabytes:Math.round(granted()),...extra});
  const grow=megabytes=>{
   if(growing)return;
   growing=true;growths++;counters.grown++;
   const plainScope=memoryScope.replace(SLICE_WARM_SCOPE_SUFFIX_V1,""),standing=Math.ceil(sliceWarmBookingV1({coldMegabytes:learnedPeak(plainScope,memoryKindOf(request)),warmMegabytes:learnedPeak(plainScope+SLICE_WARM_SCOPE_SUFFIX_V1,memoryKindOf(request))}).measuredMegabytes*(growth.standingBasisPoints??0)/10000)-granted(),wanted=Math.max(growth.minimumMegabytes,Math.ceil(megabytes*growth.headroomBasisPoints/10000-granted()),standing),ask=Math.min(wanted,Math.max(0,Math.floor(ceilingMegabytes-granted())));
   if(!(ask>0)){growing=false;return;}
   const over=megabytes>granted(),lapsed=refuseBuildV1("failed","resident.growth-wait-expired");stalled=over;claim(over);if(over)pauses.hold("growth");
   const waiting=new AbortController(),follow=()=>waiting.abort(signal.reason),expire=setTimeout(()=>waiting.abort(lapsed),growth.waitMilliseconds??Infinity);signal?.addEventListener("abort",follow,{once:true});
   void Promise.race([reserving(ask,Math.min(growth.minimumMegabytes,ask),waiting.signal,onProgress===undefined?undefined:(milliseconds,detail,observed)=>onProgress(milliseconds,{...detail,workerPid:worker.pid},observed),false,reservation?.queuedSinceMs===undefined?{}:{queuedSinceMs:reservation.queuedSinceMs},reservation.grow,true),new Promise((_resolve,fail)=>waiting.signal.addEventListener("abort",()=>fail(waiting.signal.reason),{once:true}))]).then(added=>{if(settled)return;if(Number(added)>0)grownMegabytes+=Number(added);else{deniedAt=now();denials++;}},failure=>{if(settled)return;deniedAt=now();denials++;const reach=offeredOfRefusalV1(failure);if(failure===lapsed){unfunded=true;if(over&&aloneRun===undefined){finish(reject,lacksFunding(megabytes,"the host could not fund the growth within its wait bound",{neededMegabytes:Math.round(megabytes)}));return;}}if(reach>0&&aloneRun===undefined)finish(reject,Object.assign(new Error(Object.values(renderBothV1("host-slice-grant-unfundable",{peak:Math.round(megabytes),cap:Math.round(reach),reason:"the host cannot give the growth this load asks"})).join("\n")),{code:"plan-grant-unfundable",currentMegabytes:Math.round(megabytes),limitMegabytes:Math.round(granted()),offeredMegabytes:reach,neededMegabytes:Math.round(megabytes)}));}).finally(()=>{clearTimeout(expire);signal?.removeEventListener("abort",follow);if(over)pauses.lift("growth");stalled=false;claim(false);growing=false;});
  };
  const holdFor=()=>Math.max(0,(planGuard.holdMilliseconds??0)-heldMilliseconds);
  const say=(key,values)=>{const lines=renderBothV1(key,values);for(const language of ["en","de"])report(lines[language]);};
  const resumeHeld=reason=>{const spent=now()-holding.at;heldMilliseconds+=spent;holding=undefined;pauses.lift("plan");claim(false);say("host-graph-plan-resumed",{seconds:Math.round(spent/1000),reason});};
  const retentionPolicy=retention!==null&&retryFloorMegabytes>retention.floorMegabytes?{...retention,floorMegabytes:retryFloorMegabytes}:retention;
  const relieve=megabytes=>{
   if(shrinking||growing||holding!==undefined||retentionPolicy===null||typeof reservation?.shrink!=="function")return;
   const look=reservationWatchV1(reservationState,{grantedMegabytes:granted(),observedMegabytes:megabytes,nowMs:now(),shrinks},retentionPolicy);
   reservationState=look.state;
   if(look.keepMegabytes===undefined)return;
   const keep=sliceShrinkKeepV1({keepMegabytes:look.keepMegabytes,learnedPeakMegabytes:learnedPeak(memoryScope.replace(SLICE_WARM_SCOPE_SUFFIX_V1,""),memoryKindOf(request)),grantedMegabytes:granted(),minimumGivenMegabytes:retentionPolicy.minimumGivenMegabytes,capMegabytes:bookableMegabytes,elapsedMilliseconds:now()-loadStartedAt,preludeMilliseconds:retentionPolicy.preludeMilliseconds});
   if(keep===undefined)return;
   shrinking=true;
   void Promise.resolve(reservation.shrink(keep)).then(given=>{if(!settled&&given>0){shrunkMegabytes+=given;shrinks++;counters.shrunk++;claim(false);}},()=>undefined).finally(()=>{shrinking=false;});
  };
  const warning=createOverBudgetWarnWatchV1({now,seconds:HOST_POLICY_V1.memoryPressure.warnOverSeconds,reserveBasisPoints:HOST_POLICY_V1.memoryPressure.warnOverReserveBasisPoints});
  const judge=megabytes=>{
   if(settled)return;
   if(process.platform==="darwin"){const available=headroom().availableBytes,warningResult=warning.sample({pressure:hostPressure(),treeMegabytes:megabytes,limitMegabytes:granted()>0?Math.min(planLimitMegabytes,granted()):planLimitMegabytes,availableMegabytes:available===undefined?undefined:available/1048576,reserveMegabytes:planGuard.reserveMegabytes});if(warningResult.tripped){counters.pressured++;finish(reject,Object.assign(refuseBuildV1("failed","resident.slice-load-stalled-by-memory-pressure"),{code:"memory-pressure",kind:"warn-over",...warningResult}));return;}}
   if(growing&&stalled)return;
   relieve(megabytes);
   if(unfunded&&!growing&&megabytes>granted()&&aloneRun===undefined){counters.overGrant++;finish(reject,lacksFunding(megabytes,"the host cannot fund the growth this load needs",{neededMegabytes:Math.round(megabytes)}));return;}
   {const verdict=sliceShrinkVerdictV1({needMegabytes:megabytes,reachableMegabytes:hostMegabytes>0?Math.min(sliceCeilingMegabytesV1({hostMegabytes,hostCapBasisPoints:elasticity.hostCapBasisPoints,maximumMegabytes:Infinity}),hostMegabytes-planGuard.reserveMegabytes):Infinity,headroomBasisPoints:10000,level:cut.level,levels:cutPolicy.levels});
    if(verdict.shrink&&megabytes>granted()&&megabytes<=planLimitMegabytes){counters.overGrant++;finish(reject,Object.assign(new Error(Object.values(renderBothV1("host-slice-grant-unfundable",{peak:Math.round(megabytes),cap:Math.round(granted()),reason:"measured need above what the host can give tracked work"})).join("\n")),{code:"plan-grant-unfundable",currentMegabytes:Math.round(megabytes),limitMegabytes:Math.round(granted()),shrinkLevel:verdict.level}));return;}}
   if(parked&&(deniedAt===undefined||now()-deniedAt>=(growth.cooldownMilliseconds??0)||!(megabytes>granted()*(growth.overGrantBasisPoints??11500)/10000)))unpark();
   if(holding!==undefined){
    const free=headroom().availableBytes,roomy=free!==undefined&&free/1048576>=planGuard.reserveMegabytes&&hostPressure()!=="critical";
    if(roomy)resumeHeld("memory");else if(now()-holding.at>=holdFor())resumeHeld("bound");else return;
   }
   if(reserve!==undefined&&reservation!==undefined&&Number.isFinite(Number(reservation.megabytes))&&typeof reservation.grow==="function"&&growths<growth.maximum&&(deniedAt===undefined||now()-deniedAt>=(growth.cooldownMilliseconds??0))&&megabytes>granted()*growth.triggerBasisPoints/10000&&megabytes<=ceilingMegabytes){grow(megabytes);return;}
   if(reserve!==undefined&&reservation!==undefined&&typeof reservation.grow==="function"&&growth.maximum>0&&environment.SEMIO_HOST_CAPACITY!=="off"&&Number.isFinite(Number(reservation.megabytes))&&granted()>0&&denials<(growth.patientDenials??0)&&megabytes>granted()*(growth.overGrantBasisPoints??11500)/10000&&megabytes<=planLimitMegabytes&&!(aloneRun!==undefined&&megabytes<=aloneRun.ceilingMegabytes)){if(deniedAt!==undefined&&now()-deniedAt<(growth.cooldownMilliseconds??0)){if(!parked){parked=true;claim(true);pauses.hold("parked");}return;}parked=false;grow(megabytes);return;}
   if(reservation!==undefined&&typeof reservation.grow==="function"&&environment.SEMIO_HOST_CAPACITY!=="off"&&Number.isFinite(Number(reservation.megabytes))&&granted()>0&&granted()<bookableMegabytes&&(megabytes>granted()*(growth.overGrantBasisPoints??11500)/10000||megabytes>granted()&&megabytes<=bookableMegabytes&&megabytes*(elasticity.measuredBookingBasisPoints??11500)/10000>bookableMegabytes)&&!(aloneRun!==undefined&&megabytes<=aloneRun.ceilingMegabytes)){counters.overGrant++;finish(reject,Object.assign(refuseBuildV1("failed","resident.slice-load-grew-past-the-memory-it"),{code:"plan-grant",reason:"grant",currentMegabytes:Math.round(megabytes),limitMegabytes:Math.round(granted())}));return;}
   const answered=settling!==undefined&&(settling.answered||performance.now()-settling.at>=planGuard.settleWaitMilliseconds),stage=entry.stage??detail?.phase??"?";
   if(settling!==undefined&&!answered&&megabytes<=ceilingMegabytes)return;
   if(answered&&!settling.said){settling.said=true;const lines=renderBothV1("host-graph-plan-settled",{stage,from:settling.from,to:Math.round(megabytes)});for(const language of ["en","de"])report(lines[language]);}
   const available=headroom().availableBytes,availableMegabytes=available===undefined?undefined:Math.round(available/1048576),done=worker.send===undefined||answered,over=megabytes>planLimitMegabytes&&megabytes<=ceilingMegabytes&&done;
   const verdict=planGuardVerdictV1({treeMegabytes:megabytes,limitMegabytes:planLimitMegabytes,ceilingMegabytes,availableMegabytes,reserveMegabytes:planGuard.reserveMegabytes,pressure:over?hostPressure():undefined,settled:done});
   if(verdict.action==="settle"){settling={at:performance.now(),from:Math.round(megabytes),answered:false,said:false};if(!worker.send({type:"settle"}))settling.answered=true;return;}
   if(verdict.action==="refuse"&&verdict.reason==="memory"&&holdFor()>0&&worker.pid!==undefined){holding={at:now()};claim(true);pauses.hold("plan");say("host-graph-plan-held",{megabytes:Math.round(megabytes),limit:Math.round(planLimitMegabytes),available:availableMegabytes,reserve:planGuard.reserveMegabytes,seconds:Math.round(holdFor()/1000)});return;}
   if(verdict.action==="refuse"){counters.overBudget++;const cutTo=graphCutAfterV1({level:cut.level,treeMegabytes:megabytes,limitMegabytes:planLimitMegabytes},cutPolicy);if(cutTo!==undefined){finish(reject,Object.assign(refuseBuildV1("failed","resident.slice-load-is-cut-smaller"),{code:"plan-cut",cutTo,reason:verdict.reason,currentMegabytes:Math.round(megabytes),limitMegabytes:Math.round(planLimitMegabytes)}));return;}finish(reject,Object.assign(refuseBuildV1("failed","resident.slice-load-grew-past-the-memory-a"),{code:"plan-memory",cutLevel:cut.level,reason:verdict.reason,stage,operation:entry.operation??detail?.phase??"?",currentMegabytes:Math.round(megabytes),limitMegabytes:Math.round(planLimitMegabytes),availableMegabytes,reserveMegabytes:planGuard.reserveMegabytes,sample:entry.sample}));}
  };
  let treeSamplePending=false;
  const sampleTree=pid=>{
   treeSamplePending=true;
   void Promise.resolve().then(()=>settled?null:observe(pid)).then(megabytes=>{
    treeSamplePending=false;
    if(settled||!Number.isFinite(megabytes))return;
    if(megabytes>(entry.treePeakMegabytes??0))entry.treePeakMegabytes=megabytes;
    if(megabytes>(entry.peakMegabytes??0))entry.peakMegabytes=megabytes;
    judge(megabytes);
   },()=>{treeSamplePending=false;});
  };
  let deadSince;
  /** 🪦 The worker process is gone and no exit event came: its slot is reclaimed and the load is requeued as after a kill from outside (the memo of the load stays in its turn). */
  const lost=()=>{counters.failed++;vanished=true;const ran=Math.round(now()-started);say("host-slice-worker-lost",{pid:worker.pid,seconds:Math.round(ran/1000)});finish(reject,Object.assign(refuseBuildV1("failed","resident.slice-worker-vanished-without-an-exit-event",{pid:String(worker.pid)}),{exit:null,code:"slice-killed",signal:"vanished",currentMegabytes:entry.treePeakMegabytes,limitMegabytes:granted(),restart:true,ranMilliseconds:ran,workerCause:"killed by vanished from outside (resource-transient)",drift:[]}));};
  let heardAt=now();
  /** 🤐️ The worker is alive but has reported nothing for the silence bound: it is ended and its load queued once more, as after a lost worker, with one fixed cause so a worker that is silent every time ends the load as `slice-worker-failing`. */
  const silent=()=>{counters.failed++;const ran=Math.round(now()-started);say("host-slice-worker-silent",{pid:worker.pid,seconds:Math.round((now()-heardAt)/1000),limit:Math.round(silence.milliseconds/1000)});finish(reject,Object.assign(refuseBuildV1("failed","resident.slice-worker-silent",{pid:String(worker.pid)}),{exit:null,code:"slice-silent",signal:"silent",restart:true,ranMilliseconds:ran,workerCause:"silent: no report within the silence bound",drift:[]}));};
  const watchSilence=()=>{if(settled||silence===null||silence===undefined)return;if(parked||growing||holding!==undefined)heardAt=now();else if(sliceSilentV1({observedMs:heardAt,nowMs:now(),limitMilliseconds:silence.milliseconds}))silent();};
  const watchLife=()=>{if(settled||worker.pid===undefined)return;let living=true;try{living=alive(worker);}catch{}if(living){deadSince=undefined;return;}deadSince??=now();if(now()-deadSince>=watchdog.deadMilliseconds)lost();};
  let detail,inference,workerObserved=false,lastReportAt=-Infinity;const startedAt=wallNow();entry.status=()=>({pid:worker.pid,startedAt,...inference===undefined?{}:{inference},phase:typeof detail?.phase==="string"?detail.phase.slice(0,128):"worker",...Number.isSafeInteger(detail?.done)&&detail.done>=0?{done:detail.done}:{},...Number.isSafeInteger(detail?.total)&&detail.total>=0?{total:detail.total}:{}});const watch=pressure(),base=headroom().currentBytes,beat=setInterval(()=>{
   note();const observed=workerObserved;workerObserved=false;onProgress?.(Math.round(performance.now()-started),detail===undefined||worker.pid===undefined?detail:{...detail,workerPid:worker.pid},observed);
   if(wantsReport()&&now()-lastReportAt>=SLICE_REPORT_SAMPLE_MILLISECONDS_V1)worker.send?.({type:"slice-report"});
  },heartbeatMilliseconds),guard=setInterval(()=>{watchLife();watchSilence();pauses.reconcile();if(parked&&!growing&&(deniedAt===undefined||now()-deniedAt>=(growth.cooldownMilliseconds??0)))unpark();if(!settled&&now()-claimedAt>=claimRefreshMilliseconds)claim(growing||holding!==undefined);if(worker.pid!==undefined&&observe!==undefined&&!treeSamplePending)sampleTree(worker.pid);const verdict=watch.sample();if(verdict.tripped){counters.pressured++;finish(reject,Object.assign(refuseBuildV1("failed","resident.slice-load-stalled-by-memory-pressure"),{code:"memory-pressure",kind:verdict.kind,value:verdict.value,limit:verdict.limit,seconds:verdict.seconds}));return;}const{limitBytes,currentBytes}=headroom(),grown=Math.round((currentBytes-base)/1048576),current=Math.round(currentBytes/1048576),peak=(entry.peakMegabytes=Math.max(entry.peakMegabytes??0,grown)),limit=limitBytes===Infinity?Infinity:Math.round(limitBytes/1048576);if(grown>budgetMegabytes||current+marginMegabytes>limit){counters.overBudget++;finish(reject,Object.assign(refuseBuildV1("failed","resident.slice-load-would-cross-the-memory-limit"),{code:"memory-budget",currentMegabytes:current,limitMegabytes:limit===Infinity?budgetMegabytes:limit,marginMegabytes,grownMegabytes:grown}));}},sampleMilliseconds);beat.unref?.();guard.unref?.();
  signal?.addEventListener("abort",abort,{once:true});
  if(reservation&&worker.pid!==undefined)reservation.attach(worker.pid);
  if(limit){void limit.attach(worker.pid).catch(()=>undefined);limit.onBreach(breach=>{counters.overBudget++;entry.peakMegabytes=Math.max(entry.peakMegabytes??0,breach.limitMegabytes);finish(reject,Object.assign(refuseBuildV1("failed","resident.slice-load-overran-its-memory-limit"),{code:"memory-budget",currentMegabytes:breach.peakMegabytes,limitMegabytes:breach.limitMegabytes,marginMegabytes,grownMegabytes:breach.peakMegabytes}));});}
  worker.on("message",message=>{
   heardAt=now();
   if(message?.type==="slice-report"){
    if(!settled&&wantsReport()&&typeof message.report==="string"&&Buffer.byteLength(message.report)<=READY_SLICE_REPORT_POLICY_V1.fileBytes){lastReportAt=now();onProgress?.(0,{sliceReport:message.report});}
    return;
   }
   if(message?.type==="inference-status"){const keys=["active","longestSeconds","listed","looks","present","fetched","stale","incomplete","miss","fault","inferredListed"],value=message.inference;if(value===null){inference=undefined;return;}if(value&&keys.every(key=>Number.isSafeInteger(value[key])&&value[key]>=0))inference=Object.fromEntries(keys.map(key=>[key,value[key]]));return;}
   if(message?.type==="semantic-progress"){if(!settled)onProgress?.(Math.round(performance.now()-started),{...(detail??{phase:"worker",done:0,total:0}),workerPid:worker.pid,semantic:true},true);return;}
   if(message?.type==="recycle"){note();finish(reject,Object.assign(refuseBuildV1("failed","resident.slice-worker-recycled-at-a-pass-boundary"),{code:"slice-recycle",recycle:message.state}));return;}
   note();if(message?.type==="child"&&Number.isSafeInteger(message.pid)){load.pids.add(message.pid);return;}
   if(message?.type==="progress"&&message.decision?.key==="round"){workerObserved=true;onProgress?.(0,{phase:message.phase,done:message.done,total:message.total,running:[],decision:message.decision},true);return;}
   if(message?.type==="progress"){workerObserved=true;detail={phase:message.phase,done:message.done,total:message.total,...message.step===true?{step:true}:{},...message.leaseWait===undefined?{}:{leaseWait:message.leaseWait},...message.running===undefined?{}:{running:message.running,...message.decision===undefined?{}:{decision:message.decision}}};return;}
   if(message?.type==="settled"){if(settling!==undefined)settling.answered=true;return;}
   if(message?.type==="stage"){entry.stage=String(message.stage);entry.operation=String(message.operation??message.stage);return;}
   if(message?.type==="memory"){entry.sample={heapMb:message.heapMb,extraMb:message.extraMb,objectCount:message.objectCount,objectTypes:message.objectTypes,at:Date.now()};return;}
   if(message?.type==="done"){counters.completed++;try{const projects=Object.keys(message.graph?.projects??{}).length;if(projects>0)closureSizes.set(memoryScope.replace(SLICE_WARM_SCOPE_SUFFIX_V1,""),projects);}catch{}finish(resolve,{graph:message.graph,...message.generationPin===undefined?{}:{generationPin:message.generationPin},...message.stats===undefined?{}:{stats:message.stats}});}
   else if(message?.type==="error"){const error=errorOfMessageV1(message),cutTo=error.key==="build.graph.plan-too-heavy"?graphCutAfterV1({level:cut.level,treeMegabytes:Number(error.values?.megabytes),limitMegabytes:Number(error.values?.limit)},cutPolicy):undefined;if(cutTo!==undefined){counters.overBudget++;finish(reject,Object.assign(refuseBuildV1("failed","resident.slice-plan-is-cut-smaller"),{code:"plan-cut",cutTo,reason:"stage",currentMegabytes:Number(error.values?.megabytes)||0,limitMegabytes:Number(error.values?.limit)||0}));}else{counters.failed++;finish(reject,error);}}
  });
  worker.on("error",error=>{counters.failed++;finish(reject,error);});
   worker.on("exit",(code,signal)=>{
    if(settled)return;
    counters.failed++;
    const killed=code===null&&typeof signal==="string"&&signal!=="",missingReply=code===0;
    const tail=typeof worker.stderrTail==="function"?worker.stderrTail():"",ranMilliseconds=Math.round(now()-started);
    report("[slice-exit] "+JSON.stringify({pid:worker.pid,code,signal:signal??null,ranMilliseconds,treePeakMegabytes:Math.round(entry.treePeakMegabytes??0),grantedMegabytes:Math.round(granted()),tail:String(tail).slice(-600)}));
    const workerCause=killed?"killed by "+signal+" from outside (resource-transient)":missingReply?"exited without a terminal reply":tail===""?"":workerCauseV1(tail);
    finish(reject,Object.assign(refuseBuildV1("failed","resident.slice-worker-exited-with-code",{code:String(code),value:String((killed?" (killed by "+signal+")":""))}),{
     exit:code,...killed?{code:"slice-killed",signal,currentMegabytes:entry.treePeakMegabytes,limitMegabytes:granted()}:{},
     restart:killed||missingReply||code===HOST_POLICY_V1.sliceRestartExitCode,ranMilliseconds,workerCause,drift:missingReply?[]:implementationDriftPathsV1(tail),
    }));
   });
 });
 const execute=async(request,{signal,onProgress,wantsReport,rank,spawned}={})=>{
  const turn=(async()=>{
   const slotState={phase:"starting"};let ownsSlot=false,queuedSince,alone,announcedAlone=false,cuts=0,killsAtLevel=new Map(),regrants=0,peakSeen=0,capSeen=0,readmitMegabytes=0,heavyHandoffs=0,recycles=0,carried,totalRestarts=0,quietSpent=0,churnSince,streak=0,lastCause="",sameCause=0;const drifted=new Set(),refreshed=new Set(),expiredBookings=new Set();
   const releaseSlot=()=>{if(ownsSlot){if(aloneBy===me)aloneBy=undefined;ownsSlot=false;release(slotState);}};
   let level=learnedLevel??Math.min(cutPolicy.levels,graphCutStartLevelV1({limitMegabytes:planLimitMegabytes},cutPolicy));const startLevel=level;let carriedLevel=level,fitCut=false;
   const reachableMegabytes=hostMegabytes>0?Math.min(sliceCeilingMegabytesV1({hostMegabytes,hostCapBasisPoints:elasticity.hostCapBasisPoints,maximumMegabytes:Infinity}),hostMegabytes-planGuard.reserveMegabytes):Infinity,floorOf=peak=>sliceMeasuredFloorV1({measuredMegabytes:peak,basisPoints:elasticity.measuredBookingBasisPoints??11500,reachableMegabytes});
   const cutDeeper=error=>{cuts++;const before=level;if(error?.coldCut===true||Number(error?.offeredMegabytes)>0||carried!==undefined)fitCut=true;if(Number(error?.offeredMegabytes)>0)peakSeen=Math.max(peakSeen,Math.ceil(Number(error.currentMegabytes)||0));if(Number(error?.shrinkLevel)>before)peakSeen=Math.max(peakSeen,Math.ceil(Number(error.currentMegabytes)/2**(Number(error.shrinkLevel)-before)));const offered=Number(error?.offeredMegabytes),needed=Number(error?.neededMegabytes),steps=offered>0&&needed>offered?Math.ceil(Math.log2(needed/offered)):1;level=Math.min(cutPolicy.levels,Math.max(level+Math.max(1,steps),Number(error?.shrinkLevel)||0));if(fitCut&&!(Number(error?.shrinkLevel)>before)&&level>before){peakSeen=sliceCutBookingV1({megabytes:peakSeen,level,from:before});readmitMegabytes=floorOf(peakSeen);}else readmitMegabytes=Math.max(readmitMegabytes,floorOf(peakSeen));if(level>before){note();onProgress?.(0,{phase:"reservation",done:0,total:0,running:[],decision:sliceCutProgressV1(error,level,cutPolicy.levels)});}};
   const me=Symbol("slice-run-alone"),beat=decision=>{note();onProgress?.(0,{phase:"reservation",done:0,total:0,running:[],decision},false);return new Promise(done=>{const finish=()=>{clearTimeout(timer);signal?.removeEventListener("abort",finish);done();},timer=setTimeout(finish,heartbeatMilliseconds);signal?.addEventListener("abort",finish,{once:true});}).then(()=>signal?.throwIfAborted());};
   const goAlone=()=>{
    if(alone!==undefined||!(peakSeen>0)||level<cutPolicy.levels||runAlone===undefined||signal?.aborted)return false;
    const verdict=sliceRunAloneV1({peakMegabytes:peakSeen,hostMegabytes,runningLoads:0,...runAlone});
    if(!verdict.alone)return false;
    alone=verdict;regrants=0;
    return true;
   };
   let importSpent=0;
   try{for(let restarts=0;;restarts++){
   signal?.throwIfAborted();
   if(handing!==undefined)throw handing;
   for(let older=predecessor(),previous,waitedSince=Date.now();older!==undefined&&handing===undefined&&Date.now()-waitedSince<predecessorBoundMilliseconds;older=predecessor()){
    const observed=predecessorWorkAdvancedV1(previous,older);
    if(previous?.pid!==older.pid||previous?.startMs!==older.startMs||previous?.instance!==older.instance||observed||previous?.workSequence===undefined)previous=older;
    note();onProgress?.(0,{phase:"reservation",done:0,total:0,running:[],decision:{key:"predecessor",used:older.pid,budget:older.busy,kind:String(older.pid),limit:older.busy}},observed);
    await new Promise(done=>{const finish=()=>{clearTimeout(timer);signal?.removeEventListener("abort",finish);done();},timer=setTimeout(finish,heartbeatMilliseconds);signal?.addEventListener("abort",finish,{once:true});});
    signal?.throwIfAborted();
   }
   if(handing!==undefined)throw handing;
   for(let held=wardenHold(),waitedSince=performance.now();held!==undefined&&handing===undefined&&(held.level==="danger"||request.grant===undefined);held=wardenHold()){
    note();onProgress?.(0,{phase:"reservation",done:0,total:0,running:[],decision:{key:"warden-held",used:Math.round((performance.now()-waitedSince)/1000),budget:0,kind:held.level,cause:held.trigger}},false);
    await new Promise(done=>{const finish=()=>{clearTimeout(timer);signal?.removeEventListener("abort",finish);done();},timer=setTimeout(finish,heartbeatMilliseconds);signal?.addEventListener("abort",finish,{once:true});});
    signal?.throwIfAborted();
   }
   for(;aloneBy!==undefined&&aloneBy!==me&&handing===undefined;)await beat({key:"alone-waiting",used:running.size,budget:0,kind:"",limit:0});
   if(handing!==undefined)throw handing;
   const askedPeak=learnedPeak(memoryScopeOf(request),memoryKindOf(request)),needMegabytes=Math.max(askedPeak>0?Math.ceil(askedPeak*(elasticity.measuredBookingBasisPoints??11500)/10000):unlearnedMegabytes,elasticity.minimumMegabytes??0);
   const fits=()=>alone!==undefined?active===0:admits===undefined?active<maximumNow():active<maximumNow()&&runningFits(needMegabytes);
   if(!fits())await waitForWorker(signal,rank,fits,onProgress);
   signal?.throwIfAborted();
   if(handing!==undefined)throw handing;
   if(!fits()||aloneBy!==undefined&&aloneBy!==me){restarts--;continue;}
   let reservation,limit;
   const needed=peak=>Math.ceil(peak*10000/(growth.overGrantBasisPoints??11500)),unfundable=(reason,fit={})=>Object.assign(new Error(Object.values(peakSeen>0?renderBothV1("host-slice-grant-unfundable",{peak:peakSeen,cap:capSeen,reason}):renderBothV1("host-slice-grant-unmeasured",{reason})).join("\n")),{code:"plan-grant-unfundable",currentMegabytes:peakSeen,limitMegabytes:capSeen,...fit}),refused=failure=>{const ceiling=runAlone===undefined?0:sliceRunAloneV1({peakMegabytes:peakSeen,hostMegabytes,runningLoads:0,...runAlone}).ceilingMegabytes;if(!(peakSeen>ceiling))return failure;capSeen=ceiling;return unfundable("measured need above the "+ceiling+" MB the host can give even alone");};
   const grant=request.grant,own=grant===undefined?{}:{parentGrant:grant},scope=memoryScopeOf(request),booking=sliceRecycleReplacementV1({carried:carried===undefined?undefined:{...carried,heapMegabytes:sliceCutBookingV1({megabytes:carried.heapMegabytes,level:fitCut?level:carriedLevel,from:carriedLevel})},booking:sliceWarmBookingV1({coldMegabytes:sliceCutBookingV1({megabytes:learnedPeak(scope,memoryKindOf(request)),level:fitCut?level:startLevel,from:startLevel}),warmMegabytes:carried===undefined?learnedPeak(scope+SLICE_WARM_SCOPE_SUFFIX_V1,memoryKindOf(request)):0})},recycle??SLICE_RECYCLE_POLICY_V1),measuredPeak=booking.measuredMegabytes;
   queuedSince??=wallNow();
   try{
    const room=headroom(),policy=limiter===undefined?undefined:sliceLimitPolicyV1(room,marginMegabytes,{...elasticity,hostMegabytes,planCeilingMegabytes:slicePlanCeilingMegabytesV1({hostMegabytes,ceilingBasisPoints:planGuard.ceilingBasisPoints,planLimitMegabytes})},measuredPeak);
    const{wantedMegabytes:booked,minimumMegabytes:uncutMinimum}=sliceBookingV1({declaredMegabytes:policy?.memoryMegabytes,learnedMegabytes:measuredPeak>0?Math.ceil(measuredPeak*(elasticity.measuredBookingBasisPoints??11500)/10000):elasticity.unmeasuredMegabytes!==undefined?sliceUnmeasuredBookingV1({unmeasuredMegabytes:sliceClosureMegabytesV1({projects:request.closureProjects??closureSizes.get(scope),baseMegabytes:elasticity.closureBaseMegabytes,megabytesPerProject:elasticity.megabytesPerProject,floorMegabytes:elasticity.hostFloorMegabytes,fallbackMegabytes:elasticity.unmeasuredMegabytes}),availableMegabytes:room.availableBytes===undefined?undefined:room.availableBytes/1048576,floorMegabytes:elasticity.hostFloorMegabytes,reserveMegabytes:planGuard.reserveMegabytes,shareBasisPoints:elasticity.hostShareBasisPoints}):hostMegabytes>0?Math.floor(hostMegabytes*planGuard.ceilingBasisPoints/10000):0,unlearnedMegabytes,maximumMegabytes:elasticity.maximumMegabytes,hostMegabytes,hostCapBasisPoints:elasticity.hostCapBasisPoints,minimumMegabytes:elasticity.minimumMegabytes,serviceLeftMegabytes:policy===undefined&&Number.isFinite(room.limitBytes)?Math.floor((room.limitBytes-room.currentBytes)/1048576)-marginMegabytes:Infinity,measuredMegabytes:alone===undefined?peakSeen:0,measuredBasisPoints:elasticity.measuredBookingBasisPoints??11500});
    const minimumMegabytes=sliceCutBookingV1({megabytes:uncutMinimum,level:fitCut?level:startLevel,from:startLevel,floorMegabytes:elasticity.oneOwnerMegabytes??0});
    const available=headroom().availableBytes,admission=minimumMegabytes>0||elasticity.hostShareBasisPoints===undefined?{megabytes:booked,reduced:false,waveBasisPoints:10000}:sliceAdmissionV1({requestedMegabytes:booked,availableMegabytes:available===undefined?undefined:available/1048576,floorMegabytes:elasticity.hostFloorMegabytes,shareBasisPoints:elasticity.hostShareBasisPoints});
    const demanded=Math.min(readmitMegabytes,Math.max(sliceCeilingMegabytesV1({hostMegabytes,hostCapBasisPoints:elasticity.hostCapBasisPoints,maximumMegabytes:elasticity.maximumMegabytes}),0)||readmitMegabytes),askedMegabytes=Math.max(admission.megabytes,demanded,alone?.wantedMegabytes??0);
    const lean=sliceLeanMegabytesV1({bookedMegabytes:admission.megabytes,floorMegabytes:elasticity.minimumMegabytes??0,leanBasisPoints:elasticity.leanBasisPoints});
    const retryFloor=alone===undefined?Math.min(askedMegabytes,reachableMegabytes,Math.max(demanded,floorOf(peakSeen),booking.floorMegabytes)):0;
    const reserveBooking=async(initialLean=false)=>{
     signal?.throwIfAborted();
     const wanted=initialLean?admission.megabytes:askedMegabytes,minimum=initialLean?lean:Math.max(minimumMegabytes,retryFloor),booking=JSON.stringify([scope,grant,wanted,minimum,retryFloor,admission.reduced]);
     if(alone===undefined&&expiredBookings.has(booking))throw unfundable("capacity wait expired");
     const window=growth.admissionWaitMilliseconds??growth.waitMilliseconds??Infinity,waiting=new AbortController(),expired=Symbol("expired"),follow=()=>waiting.abort(signal.reason);
     let reports=0;
     const announce=()=>{
      const seconds=Math.round(window/1000),lines=renderBothV1("host-slice-owners-alone-granting",{seconds,used:++reports});
      for(const language of ["en","de"])report(lines[language]);
      note();onProgress?.(0,{phase:"reservation",done:0,total:0,running:[],decision:{key:"alone-granting",used:reports,budget:seconds,kind:String(peakSeen),limit:capSeen}},false);
     };
     const expiry=alone===undefined&&(peakSeen>0||carried!==undefined||level<cutPolicy.levels)&&Number.isFinite(window)?setTimeout(()=>waiting.abort(expired),window):undefined;
     const progress=alone!==undefined&&Number.isFinite(window)?setInterval(announce,window):undefined;
     progress?.unref?.();
     signal?.addEventListener("abort",follow,{once:true});
     const recovery=initialLean?{floorMegabytes:Math.min(elasticity.minimumMegabytes??0,lean)}:retryFloor>0?{floorMegabytes:retryFloor,...grant!==undefined&&Number.isFinite(window)?{nestedWaitMilliseconds:window}:{}}:{};
     try{return await reserving(wanted,minimum,waiting.signal,onProgress,admission.reduced,{...own,queuedSinceMs:queuedSince,...recovery});}
     catch(failure){
      signal?.throwIfAborted();
      const timedOut=waiting.signal.reason===expired,coldCut=timedOut&&peakSeen===0&&carried===undefined;
      if(initialLean&&!timedOut){counters.bookedSmaller++;return reserveBooking();}
      if(timedOut&&!coldCut)expiredBookings.add(booking);
      throw peakSeen>0||carried!==undefined||alone===undefined&&(timedOut||offeredOfRefusalV1(failure)>0)?unfundable(timedOut?"capacity wait expired":String(failure?.message??failure),{offeredMegabytes:offeredOfRefusalV1(failure),neededMegabytes:minimum,...coldCut?{coldCut:true}:{}}):failure;
     }
     finally{clearInterval(progress);clearTimeout(expiry);signal?.removeEventListener("abort",follow);}
    };
    reservation=reserve===undefined||!(booked>0)?undefined:await reserveBooking(alone===undefined&&retryFloor===0&&measuredPeak>0&&!fitCut);
    if(retryFloor>0&&reservation!==undefined&&!(Number(reservation.megabytes)>=retryFloor))throw unfundable("granted "+Math.round(Number(reservation.megabytes))+" MB");
    if(reservation!==undefined)reservation=Object.freeze({...reservation,queuedSinceMs:queuedSince});
    signal?.throwIfAborted();
    if(handing!==undefined)throw handing;
    if(!fits()||aloneBy!==undefined&&aloneBy!==me||request.grant!==grant||memoryScopeOf(request)!==scope){
     reservation?.release();
     restarts--;
     continue;
    }
    if(alone!==undefined)aloneBy=me;
    slotState.phase="starting";active++;occupants.add(slotState);ownsSlot=true;
    limit=policy===undefined?undefined:await limiter.create(policy,"slice-"+(sequence+1)).catch(()=>undefined);
    signal?.throwIfAborted();
    if(handing!==undefined)throw handing;
    if(aloneBy!==undefined&&aloneBy!==me||request.grant!==grant||memoryScopeOf(request)!==scope){
     reservation?.release();
     reservation=undefined;
     if(limit!==undefined)await Promise.resolve().then(()=>limit.release()).catch(()=>undefined);
     releaseSlot();
     restarts--;
     continue;
    }
    if(alone!==undefined&&!announcedAlone){
     announcedAlone=true;
    const lines=renderBothV1("host-slice-run-alone",{peak:peakSeen,cap:capSeen,ceiling:alone.ceilingMegabytes});for(const language of ["en","de"])report(lines[language]);
    note();onProgress?.(0,{phase:"reservation",done:0,total:0,running:[],decision:{key:"alone",used:peakSeen,budget:alone.ceilingMegabytes,kind:String(peakSeen),limit:capSeen}});
    }
    const granted=Number(reservation?.megabytes),waveBasisPoints=Number.isFinite(granted)&&granted>0?Math.min(admission.waveBasisPoints,Math.max(500,Math.floor(granted*10000/booked))):admission.waveBasisPoints;
    slotState.phase="worker";
    queuedSince=undefined;
    const cut=graphCutV1(level,cutPolicy),outcome={spawned},work=runWorker(request,booking.warm?scope+SLICE_WARM_SCOPE_SUFFIX_V1:scope,signal,onProgress,limit,reservation,Math.min(waveBasisPoints,cut.waveBasisPoints),cut,outcome,wantsReport,carried,alone,retryFloor);
    if(outcome.started){expiredBookings.clear();reservation=undefined;limit=undefined;}
    const answer=await work.finally(()=>outcome.gone);
    learnedLevel=graphCutLearnedV1({level,peakMegabytes:outcome.peakMegabytes??0,limitMegabytes:planLimitMegabytes},cutPolicy);
    return answer;
   }catch(error){
    slotState.phase="starting";
    if(limit!==undefined)await Promise.resolve().then(()=>limit.release()).catch(()=>undefined);
    reservation?.release();
    await error?.gone;
    releaseSlot();
    if(error?.code==="plan-grant-unfundable"&&!signal?.aborted){
     if(level<cutPolicy.levels){cutDeeper(error);restarts--;continue;}
     const measured=Math.ceil(Number(error.currentMegabytes)||0);
     if(measured>0){peakSeen=Math.max(peakSeen,measured);capSeen=Math.round(Number(error.limitMegabytes)||capSeen);}
     if(goAlone()){restarts--;continue;}
     if(alone===undefined&&runAlone!==undefined)throw refused(error);
    }
    if(error?.code==="plan-grant"&&!signal?.aborted){regrants++;peakSeen=Math.max(peakSeen,Math.ceil(Number(error.currentMegabytes)||0));capSeen=Math.round(Number(error.limitMegabytes)||0);if(regrants>maximumReadmissions||needed(peakSeen)>sliceCeilingMegabytesV1({hostMegabytes,hostCapBasisPoints:elasticity.hostCapBasisPoints,maximumMegabytes:elasticity.maximumMegabytes})){const failure=unfundable(regrants>maximumReadmissions?"admitted "+regrants+" times":"above the host cap");if(level<cutPolicy.levels&&Number(failure.currentMegabytes)>0){cutDeeper(failure);restarts--;continue;}if(goAlone()){restarts--;continue;}throw refused(failure);}readmitMegabytes=Math.max(readmitMegabytes,Math.ceil(Number(error.currentMegabytes||0)*growth.headroomBasisPoints/10000));restarts--;note();onProgress?.(0,{phase:"reservation",done:0,total:0,running:[],decision:{key:"readmitted",used:regrants,budget:maximumReadmissions,kind:String(error.currentMegabytes),limit:error.limitMegabytes}});continue;}
    if(error?.code==="plan-cut"&&!signal?.aborted){cuts++;if(cuts>=growth.cutsBeforeReadmit)readmitMegabytes=Math.max(readmitMegabytes,Math.ceil(Number(error.currentMegabytes||0)*growth.headroomBasisPoints/10000));level=error.cutTo;restarts--;note();onProgress?.(0,{phase:"reservation",done:0,total:0,running:[],decision:{key:"cut",used:level,budget:cutPolicy.levels,kind:String(error.currentMegabytes),limit:error.limitMegabytes}});continue;}
    if(error?.code==="slice-recycle"&&recycle!==null&&!signal?.aborted&&recycles<recycle.maximumRecycles){recycles++;carried=error.recycle;carriedLevel=level;restarts--;note();onProgress?.(0,{phase:"reservation",done:0,total:0,running:[],decision:{key:"recycled",used:recycles,budget:recycle.maximumRecycles,kind:String(carried?.heapMegabytes??""),limit:carried?.limitMegabytes||sliceRecycleHeapMegabytesV1(hostMegabytes,recycle)}});continue;}
    if(error?.key==="build.graph.owner-too-heavy"&&!signal?.aborted&&Number(error.values?.producers)!==0&&heavyHandoffs<cutPolicy.heavyHandoffs){heavyHandoffs++;restarts--;note();onProgress?.(0,{phase:"reservation",done:0,total:0,running:[],decision:{key:"handoff",used:heavyHandoffs,budget:cutPolicy.heavyHandoffs,kind:String(error.values?.named??"")}});continue;}
    const recoveredHost=()=>{
     if(error?.code!=="slice-killed")return false;
     const peak=Number(error.currentMegabytes)||0,grant=Number(error.limitMegabytes)||0;
     if(grant>0&&peak>grant)return false;
     const free=headroom().availableBytes;
     return free!==undefined&&free/1048576>=Math.max(planGuard.reserveMegabytes,peak)&&hostPressure()==="normal";
    };
    const killedAgain=error?.code==="slice-killed"&&!signal?.aborted&&level<cutPolicy.levels&&(killsAtLevel.set(level,(killsAtLevel.get(level)??0)+1),killsAtLevel.get(level)>=cutPolicy.killsBeforeCut);
    const squeezed=((error?.code==="memory-budget"||error?.code==="memory-pressure"||error?.code==="slice-killed")&&!signal?.aborted&&!recoveredHost()?graphCutAfterV1({level,treeMegabytes:Number(error.currentMegabytes),limitMegabytes:Number(error.limitMegabytes)},cutPolicy):undefined)??(killedAgain?level+1:undefined);
    if(squeezed!==undefined){
     const killedWithinGrant=error.code==="slice-killed"&&Number(error.limitMegabytes)>0&&Number(error.currentMegabytes)<=Number(error.limitMegabytes);
     cuts++;if(!killedWithinGrant&&cuts>=growth.cutsBeforeReadmit)readmitMegabytes=Math.max(readmitMegabytes,Math.ceil(Number(error.currentMegabytes||0)*growth.headroomBasisPoints/10000));
     level=squeezed;
     const evidence=sliceCutProgressV1(error,level,cutPolicy.levels);
     const decision=error.code==="slice-killed"&&!(Number(error.currentMegabytes)>Number(error.limitMegabytes))
      ?{...evidence,key:"killed",kind:String(error.currentMegabytes??""),limit:error.limitMegabytes??0}
      :evidence.key==="cut-grant"?{...evidence,key:"cut"}:evidence;
     restarts--;note();onProgress?.(0,{phase:"reservation",done:0,total:0,running:[],decision});continue;}
    if(error?.restart!==true||signal?.aborted)throw error;
    totalRestarts++;
    const lasted=error.ranMilliseconds>=restartPolicy.progressMilliseconds;
    const cause=String(error.workerCause??""),found=missingImportOfV1(cause)??missingModuleOfV1(cause),frozenRoot=request.snapshot?.root;
     const imported=found===undefined||frozenRoot===undefined?found:missingUnderV1(found,frozenRoot,request.root)??found,behind=imported!==found;
     const missing=imported??liveMissingModuleOfV1(cause,request.root,frozenRoot),unsettled=cause.includes(UNSETTLED_PREFIX_V1)||imported!==undefined;
     sameCause=unsettled||error.code==="slice-killed"?0:cause!==""&&cause===lastCause?sameCause+1:cause!==""?1:0;lastCause=cause;
    if(sameCause>=(restartPolicy.sameCauseMaximum??Infinity)&&cause.includes(STALE_FACTS_PREFIX_V1)&&!refreshed.has(cause)){refreshed.add(cause);sameCause=0;}
    if(cause!==""&&sameCause>=(restartPolicy.sameCauseMaximum??Infinity))throw Object.assign(new Error(Object.values(renderBothV1("host-slice-worker-failing",{count:sameCause,exit:error.exit,cause})).join("\n")),{code:"slice-worker-failing",cause,count:sameCause,exit:error.exit});
    if(lasted){churnSince=now();streak=0;}
    churnSince??=now()-(error.ranMilliseconds??0);
    const settleWaited=now()-churnSince;
    if(!lasted&&settleWaited>=restartPolicy.settleMilliseconds||totalRestarts>restartPolicy.totalMaximum)throw Object.assign(new Error(Object.values(renderBothV1("host-slice-restarts",{restarts:totalRestarts,exit:error.exit})).join("\n")),{code:"slice-restarts",restarts:totalRestarts,exit:error.exit});
    const pause=restartPolicy.backoffMilliseconds[Math.min(streak++,restartPolicy.backoffMilliseconds.length-1)],decision={key:error.code==="slice-killed"?"restarted-resource":cause===""?"restarted":"restarted-cause",used:Math.round(settleWaited/1000),budget:Math.round(restartPolicy.settleMilliseconds/1000),kind:String(error.signal??error.exit),limit:Math.round(pause/1000),...cause===""?{}:{cause}};
    await awaitCalm(signal,report);
    signal?.throwIfAborted();
    if(missing!==undefined){
     const fromImporter=missing.importer!==undefined,importer=implementationPathShownV1(request.root,missing.importer),target=implementationPathShownV1(request.root,missing.target),budget=Math.max(0,restartPolicy.settleMilliseconds-importSpent);
     const arrival=await missingImportWait({missing,policy:{milliseconds:quietPolicy.milliseconds,maximumMilliseconds:budget},heartbeatMilliseconds,signal,announce:(quietFor,elapsed)=>{note();onProgress?.(0,{phase:"reservation",done:0,total:0,running:[],decision:{key:fromImporter?"import-waiting":"module-waiting",used:Math.floor((importSpent+elapsed)/1000),budget:Math.round(restartPolicy.settleMilliseconds/1000),kind:importer,limit:Math.round(quietPolicy.milliseconds/1000),cause:target}},elapsed===0);}});
     signal?.throwIfAborted();
     importSpent+=arrival.waited;
     if(arrival.waited>0){churnSince=now();streak=0;}
     if(behind&&(arrival.outcome==="landed"||arrival.outcome==="gone"))throw Object.assign(new Error(Object.values(renderBothV1("host-slice-snapshot-stale",{importer,missing:target})).join("\n")),{code:"slice-snapshot-stale",fields:{importer,missing:target},cause});
     if(arrival.outcome==="settled"||arrival.outcome==="exhausted"||arrival.outcome==="unavailable"){
      const waited=Math.round(importSpent/1000);
      if(!fromImporter){
       const key="host-slice-module-missing",fields={missing:target,waited};
       throw Object.assign(new Error(Object.values(renderBothV1(key,fields)).join("\n")),{code:"slice-import-missing",key,fields,target:missing.target,cause});
      }
      const changed=lastChange(missing.importer),fields={importer,missing:target,waited,at:changed.at??"",author:changed.author??""};
      throw Object.assign(new Error(Object.values(renderBothV1(changed.author===undefined?"host-slice-import-missing-unattributed":"host-slice-import-missing",fields)).join("\n")),{code:"slice-import-missing",key:changed.author===undefined?"host-slice-import-missing-unattributed":"host-slice-import-missing",fields,importer:missing.importer,target:missing.target,cause});
     }
    }
    for(const path of error.drift??[])drifted.add(path);
    if(drifted.size>0&&!signal?.aborted){
     const settlePolicy=quietBudgetV1(quietPolicy,quietSpent);
     const waited=await awaitImplementationQuietV1({paths:drifted,policy:settlePolicy,heartbeatMilliseconds,signal,stamps:implementationStamps,now:wallNow,announce:(verdict,elapsed)=>{note();onProgress?.(0,{phase:"reservation",done:0,total:0,running:[],decision:{key:"settling",used:Math.floor(verdict.quietForMilliseconds/1000),budget:Math.round(quietPolicy.milliseconds/1000),kind:String(error.exit),limit:Math.round(quietPolicy.maximumMilliseconds/1000),cause:implementationPathShownV1(request.root,verdict.newestPath)}},elapsed===0);}});
     signal?.throwIfAborted();
     quietSpent+=waited;
     if(waited>0)churnSince=now();
    }
    for(let waited=0;waited<pause&&!signal?.aborted;waited+=heartbeatMilliseconds){
     note();onProgress?.(0,{phase:"reservation",done:0,total:0,running:[],decision},waited===0);
     await new Promise(done=>{
      if(signal?.aborted){done();return;}
      const finish=()=>{clearTimeout(timer);signal?.removeEventListener("abort",finish);done();};
      const timer=setTimeout(finish,Math.min(heartbeatMilliseconds,pause-waited));
      signal?.addEventListener("abort",finish,{once:true});
     });
    }
   }
   }}finally{releaseSlot();}
  })();
  return turn;
 };

 /** 🤝 Runs a slice load once for every client that asks for the same slice: a client joins a load of its root, tool and graph policy whose selection already holds its own (the queued or running load, same tasks from any invocation, whatever its flags and capacity grant), and a client whose tasks differ joins a load that has not started its worker yet, which then reads the union of the tasks (the pool is the only place that sees four lanes ask at once: one worker and one booking serve all of them instead of one each). A load gathers for `gatherMilliseconds` before it asks for admission so that lanes started together arrive together. A client sees the progress (a late one gets the last row at once) and the answer; one that leaves only leaves, the load is stopped (processes reaped, slot released) when the last client has left. A merged load that fails is read again per client, so one bad selection never refuses the others.
  * @see ../../../../🕸️graph/🚪️admission/🧺️coalesce/🟦️.ts */
 const selectionOf=request=>{if(!Array.isArray(request.arguments))return undefined;try{return buildInvocationGraphSelectionV1(request.arguments);}catch{return undefined;}};
 /** 🎯️ The selection kind whose measured peaks an unmeasured scope of that kind books (`tasks`, `owners`, ...); whole-workspace reads (and requests without a readable selection) have none and keep their workspace history. */
 const memoryKindOf=request=>{const selection=request.selection??selectionOf(request);return selection===undefined||selection.kind==="all"?undefined:String(selection.kind);};
 /** 🎯️ The learned memory scope of the exact admitted selection. Whole-workspace reads retain their workspace history. */
 const memoryScopeOf=request=>{
  const selection=request.selection??selectionOf(request);
  return selection===undefined||selection.kind==="all"?String(request.root):JSON.stringify([String(request.root),request.tool??null,request.graphPolicy??null,buildGraphScopeKeyV1(selection)]);
 };
 const baseOf=request=>JSON.stringify([String(request.root),request.tool??null,request.graphPolicy??null,request.owner??null,snapshotKeyV1(request.snapshot)]);
 const gather=(milliseconds,signal)=>milliseconds>0?new Promise(resolve=>{const timer=setTimeout(done,milliseconds);function done(){clearTimeout(timer);signal.removeEventListener("abort",done);resolve();}signal.addEventListener("abort",done,{once:true});}):Promise.resolve();
 let groups=0;
 const share=async(request,{signal,onProgress,wantsReport,solo=false}={})=>{
  signal?.throwIfAborted();
  const selection=selectionOf(request),base=baseOf(request),key=shareKeyV1(request);
  let load;
  for(const group of sharing.values()){
   if(selection===undefined?group.selection===undefined&&group.key===key:group.base===base&&group.selection!==undefined&&buildGraphSelectionCoversV1(group.selection,selection)){load=group;counters.joined++;break;}
  }
  if(load===undefined&&selection!==undefined&&!solo)for(const group of sharing.values()){
   if(!group.open||group.base!==base||group.selection===undefined)continue;
   const union=coalesceBuildGraphSelectionsV1(group.selection,selection,coalesce.maximumTasks);
   if(union===undefined)continue;
   group.selection=union;group.request.selection=union;group.merged=true;counters.merged++;
   load=group;break;
  }
  if(load!==undefined){load.grants.add(request.grant);if(load.grants.size>1||request.grant===undefined)delete load.request.grant;}
  if(load===undefined){
   const controller=new AbortController(),clients=new Set(),id=++groups,mine={id,key,base,selection,request:{...request},grants:new Set([request.grant]),open:true,merged:false,clients,controller,last:undefined,priority:slicePriorityV1(request.priority)};
   const lead=(milliseconds,detail,observed)=>{
    if(detail?.sliceReport!==undefined){for(const client of clients)if(client.wantsReport?.())client.onProgress?.(milliseconds,detail);return;}
    mine.last=[milliseconds,detail];for(const client of[...clients])client.onProgress?.(milliseconds,detail,observed);
   };
   mine.promise=gather(selection?.kind==="tasks"?coalesce.gatherMilliseconds:0,controller.signal).then(()=>execute(mine.request,{rank:()=>mine.priority,signal:controller.signal,onProgress:lead,wantsReport:()=>[...clients].some(client=>client.wantsReport?.()),spawned:()=>{mine.open=false;}}));
   pending++;
   const clear=()=>{pending--;if(sharing.get(id)===mine)sharing.delete(id);};
   mine.promise.then(clear,clear);sharing.set(id,mine);load=mine;
  }
  return new Promise((resolve,reject)=>{
   const client={onProgress,wantsReport};load.priority=Math.min(load.priority,slicePriorityV1(request.priority));
   const leave=()=>{
    load.clients.delete(client);
    const reason=signal.reason??new Error("cancelled");
    if(load.clients.size>0){reject(reason);return;}
    if(sharing.get(load.id)===load)sharing.delete(load.id);
    load.controller.abort(reason);
    load.promise.then(()=>reject(reason),()=>reject(reason));
   };
   load.clients.add(client);
   signal?.addEventListener("abort",leave,{once:true});
   if(load.last!==undefined)onProgress?.(...load.last,false);
   load.promise.then(resolve,error=>{
    if(load.merged&&!signal?.aborted&&!load.controller.signal.aborted){counters.split++;resolve(share(request,{signal,onProgress,wantsReport,solo:true}));return;}
    reject(error);
   }).finally(()=>signal?.removeEventListener("abort",leave));
  });
 };
 return Object.freeze({
  run:share,
  stats(){return{active,queued:pending-active,...counters};},
  workers(){return [...running.values()].map(entry=>entry.status?.()).filter(row=>Number.isSafeInteger(row?.pid)&&row.pid>0).slice(0,64);},
  memory(now=Date.now()){const row=(index,sample,live)=>({index,heapMb:sample.heapMb,extraMb:sample.extraMb,objectCount:sample.objectCount,objectTypes:sample.objectTypes,ageMilliseconds:Math.max(0,now-sample.at),running:live}),live=[...running.values()].filter(entry=>entry.sample!==undefined).map(entry=>row(entry.index,entry.sample,true));return[...live,...recent.filter(entry=>!running.has(entry.index)).map(entry=>row(entry.index,entry.sample,false))].slice(0,maximumNow());},
  busy(){return pending;},
  /** 🥇 Hands the loads whose worker has not started over to the generation that follows (their clients get `error`) and stops this pool from starting another worker, a restart included; a running worker finishes. */
  handover(error){handing=error;for(const group of sharing.values())if(group.open)group.controller.abort(error);},
  /** 🛑 Waits for the reaping of every finished load and kills what a load left behind. */
  async close(){await Promise.all([...reaping]);sweepAtExit();process.off("exit",sweepAtExit);},
 });
}
