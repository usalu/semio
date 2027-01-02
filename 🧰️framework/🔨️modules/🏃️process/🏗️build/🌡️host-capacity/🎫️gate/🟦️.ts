import steps from "./🔣️steps.json" with {type:"json"};
import {sendRecordedSignalV1} from "../../../🪓️termination/🟦️.ts";
import {withResidentGrantTreesV1} from "./🫙️resident/🟦️.ts";
import {requireDirectoryCapacityWriterV1} from "./📋️rows/🟦️.ts";
import{machinePathV1}from"../../🏠️machine-state/🟦️.ts";
import {ConcurrentEditErrorV1,concurrentEditOfV1,concurrentEditV1,filesystemBusyErrorV1,retryOnConcurrentEditSyncV1,retryOnConcurrentEditV1,type ChurnOptionsV1} from "../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";

import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {createHash,randomBytes} from "node:crypto";
import {observedTreeTotalsV1,type ObservedTreeV1} from "../📏️decision/👁️observation/🟦️.ts";
import {appendFileSync,existsSync,mkdirSync,readdirSync,readFileSync,renameSync,rmdirSync,rmSync,statSync,unlinkSync,utimesSync,writeFileSync} from "node:fs";
import {physicalLockBackendV1} from "../../../🔒️leases/📁️physical/🟦️.ts";
import {homedir,uptime} from "node:os";
import {isAbsolute,join} from "node:path";
import {beginAdmissionWaitV1,liveChildPidsV1,onScriptProcessWaitEdgeV1,scriptProcessWaitEpisodeV1} from "../../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import {checkResourceLeaseControl,requireMaterializedPathV1,type ResourceLeaseControl} from "../../../🔒️leases/🎛️control/🟦️.ts";
import {hostAncestorOverrideV1,reclaimHostGrantV1,hostEnvironmentPriorityV1,hostStageRequestV1,hostStageAncestryV1,decideHostHandoverV1,describeHostBlockersV1,hostBlockersV1,hostBootAnchorV1,hostUnderPressureV1,type HostBootAnchorV1,describeHostHandoverRefusalV1,describeHostReasonV1,evaluateHostCapacityV1,withUnmanagedHostV1,followHostGrantPlanV1,formatHostCapacityV1,hostCapacityErrorV1,isCurrentHostGrantV1,isHostCapacityV1,planHostCapacityV1,requireHostCapacityV1,resolveHostCapacityLanguageV1,softHostReasonV1,hostWaitDeadlineMillisecondsV1,hostRequestNeverFitsV1,hostAncestorDeadlockV1,hostNestedLeaseV1,resolveHostWaitDeadlockV1,type HostCapacityPolicyV1,type HostEvaluationV1,type HostGrantV1,type HostGrowthSettleV1,type HostHandoverV1,type HostPlanV1,type HostRequestV1,type HostSampleV1,type HostWaiterV1,type HostDecisionV1,unsatisfiableHostRequestV1} from "../📏️decision/🟦️.ts";
import {currentHostProbeV1,observeTreeMegabytesV1,readHostSampleV1,type HostSampleRecordV1} from "../📡️sampling/🟦️.ts";
import {blockerKeyV1,describeForeignHostGrantV1,describeHostHolderCommandV1,hostAdmissionOfV1,hostHeavyWaiterV1,hostQueueWaitedLineV1,hostRegrowMegabytesV1,hostWaitNoticeV1,retainsHostReservationV1,type HostWaitNoticeStateV1} from "../📏️decision/🟦️.ts";
import {hostLeastMegabytesV1,hostPossibleMegabytesV1,hostRequestUnreachableV1,hostUnreachableSinceV1,resolveHostHoldAndWaitV1} from "../⛓️hold-and-wait/🟦️.ts";
import type {HostReasonV1} from "../📏️decision/🟦️.ts";
import {hostShapeLimitMegabytesV1,reshapeHostRequestV1} from "../🧶️reshape/🟦️.ts";
import {defaultCurrentDecisionPortsV1,evaluateCurrentHostCapacityV1} from "./🔁️current-decision/🟦️.ts";
import {hostGrantMayServeV1,hostLadderClassV1,planHostClassPreemptionV1,requireHostGrantV1,resumeHostClassPauseV1,splitHostGrantLadderV1,type HostLadderGrantV1} from "../🧗️ladder/🟦️.ts";
import {committedHostMegabytesV1,hostChargeViewV1,hostFloorMegabytesV1} from "../📏️decision/🟦️.ts";
const decisionPorts=defaultCurrentDecisionPortsV1();
import {systemAncestryV1,WINDOWS_PROCESS_LISTING_V1} from "../../../🪪️agent-sessions/🧭️ancestry/🟦️.ts";
import {processIdentityOfV1,processPidExistsV1,type ProcessStartReadV1} from "../../../🔖️identity/🟦️.ts";
import {hostDeclarationKeyV1} from "../🪞️profile/🟦️.ts";
import {HOST_PHASES_V1,hostPhaseSegmentsV1,type HostPhaseTransitionV1,type HostPhaseV1} from "../🪜️phases/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import ledger from "./🧬️schema/ledger.json" with {type:"json"};
import {decideLaneAdmissionV1,hostLaneRowV1} from "../🛤️lanes/🚪️admission/🟦️.ts";
import {describeLaneV1} from "../🛤️lanes/🟦️.ts";
import {HOST_WARDEN_POLICY_V1,formatHostWardenHoldV1,formatHostWardenHoldersV1,hostWardenHoldsV1,type HostWardenStateV1} from "../🛡️warden/🟦️.ts";
import {currentHostOrphanWatchV1} from "./👻️orphan/🟦️.ts";
import type {HostQueuePortV1} from "./🚶️outside/🟦️.ts";
import {absentV1,alive,holderStartV1,requesterOfV1,currentSample,hostBootAtV1,hostGrantBootAtV1,hostCapacityDirectoryV1,modified,names,prepare,readGrants,readJson,readWaiters,remove,stageJsonV1,writeJson,type HostCapacityStatusV1,hostGrantBootFactsV1} from "./📖️status/🟦️.ts";
export {hostBootAtV1,hostCapacityDirectoryV1,readHostCapacityStatusV1,type HostCapacityStatusV1} from "./📖️status/🟦️.ts";

const protocol=schema.definitions.Protocol.const,limits=schema.definitions.Limits.const;

/** 🆔️ Mints one unguessable request id. */
export function newHostCapacityIdV1():string{return randomBytes(16).toString("base64url");}

/** 🎟️ What an admitted operation holds and the environment its children inherit. */
export type HostCapacityHandleV1=Readonly<{id:string;jobs:number;cpu:number;reservedMegabytes:number;plan:HostPlanV1;inherited:boolean;adopted:boolean;bypassed:boolean;environment:Readonly<Record<string,string>>;grow?:HostGrantGrowV1;shrink?:HostGrantShrinkV1;serve?:HostGrantServeV1;rebuild?:HostGrantRebuildV1;preempted?:AbortSignal}>;

/** 🌿️ Grows the reservation of a held grant in place, in the fair queue and never as a second grant: `megabytes` is the memory asked on top of what the grant reserves now, `minimumMegabytes` the least extra that is worth taking (what the free memory covers at least is taken, as a reduced upgrade); answers the megabytes added, rejects when the signal aborts or the grant ended. Calls of one grant run one after the other. */
export type HostGrantGrowV1=(ask:Readonly<{megabytes:number;minimumMegabytes?:number;signal?:AbortSignal;queuedSinceMs?:number}>)=>Promise<number>;

/** 🍽️ Declares that the build of a resident service (operation `interactive-service`) is over and it only serves: from `memory.serving.afterMilliseconds` later the ledger charges what the service measurably holds plus the serving headroom instead of its build reservation, so waiting builds fit beside it. Answers whether the declaration was taken (`false` for a grant that ended, is lent, is no service or serves already). */
export type HostGrantServeV1=()=>Promise<boolean>;

/** 🔨️ Takes the build memory of a serving service back before a rebuild starts: waits in the fair queue until the host carries the whole reservation again (the in-place growth of a decayed grant), then ends the serving charge; answers whether the service was serving, rejects when the signal aborts. */
export type HostGrantRebuildV1=(signal?:AbortSignal)=>Promise<boolean>;

/** 🪫️ Gives the part of a held reservation above `megabytes` back to the machine while the body runs (the grant row is rewritten with the smaller reservation at once, so builds that wait fit beside it); answers the megabytes given back, `0` when the grant ended, is lent or already holds no more than `megabytes`. The reservation grows again through `grow`.
 * @see ../🧪️tests/🪫️shrink-grant/🟦️.ts */
export type HostGrantShrinkV1=(megabytes:number)=>Promise<number>;

import {realHostScheduleV1} from "./⏱️schedule/🟦️.ts";
import type {HostCapacityOptionsV1,HostScheduleV1,HostCapacityPortsV1,HostCapacityWaitV1,HostLedgerPrimitivesV1,HostProcessIdentityV1} from "./📋️contract/🟦️.ts";
import {followAbort} from "../../../../⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import { refuseProcessV1 } from "../../../📖️texts/🟦️.ts";
export {realHostScheduleV1};
export type {HostCapacityOptionsV1,HostCapacityPortsV1,HostScheduleV1,HostCapacityWaitV1,HostLedgerPrimitivesV1,HostProcessIdentityV1,HostRunV1} from "./📋️contract/🟦️.ts";

/** 📥️ Reads the plan an enclosing grant carried into the environment, or undefined when the process runs under none. */
export function readHostCapacityPlanV1(environment:Readonly<Record<string,string|undefined>>):HostPlanV1|undefined{
 const text=environment[protocol.planEnvironment];
 if(text===undefined||text==="")return undefined;
 let value:unknown;try{value=JSON.parse(text);}catch{throw hostCapacityErrorV1("planRequired",{},environment);}
 return requireHostCapacityV1<HostPlanV1>("Plan",value);
}

/** 🔭️ Reads the plan an enclosing grant carried into the environment, followed to the grant row as it is now (`followHostGrantPlanV1`): a process started before its run grew or partly grew sees the jobs, cores and job memory the grant holds now; the carried plan when the row cannot be read, undefined when the process runs under no grant. */
export function readLiveHostCapacityPlanV1(environment:Readonly<Record<string,string|undefined>>):HostPlanV1|undefined{
 const plan=readHostCapacityPlanV1(environment);
 if(plan===undefined)return undefined;
 const row=readJson(grantPath(hostCapacityDirectoryV1(environment),plan.id));
 return isHostCapacityV1("Grant",row)?followHostGrantPlanV1(plan,row as HostGrantV1):plan;
}

/** 🧾️ The memory of the grant an enclosing run holds above its fixed block, as the ledger books it now (`reservedMegabytes` less the plan's `fixedMegabytes`, never below zero): what the jobs of the run may really hold, against which a build sizes its parallel compiler processes; undefined when the process runs under no grant, the row cannot be read or the grant is quiet (it holds a small placeholder until it grows). */
export function readLiveHostCapacityJobMegabytesV1(environment:Readonly<Record<string,string|undefined>>):number|undefined{
 const plan=readHostCapacityPlanV1(environment);
 if(plan===undefined)return undefined;
 const row=readJson(grantPath(hostCapacityDirectoryV1(environment),plan.id));
 return isHostCapacityV1("Grant",row)&&(row as HostGrantV1).quiet!==true?Math.max(0,(row as HostGrantV1).reservedMegabytes-plan.fixedMegabytes):undefined;
}

/** 🔎️ Reads the grant row `id` as the live grant it is (its holder runs, it is of this boot and fresh), undefined when the id is malformed, the row is gone or stale: how a nested request finds the grant it runs in. */
export function readLiveHostGrantV1(environment:Readonly<Record<string,string|undefined>>,id:string,policy:HostCapacityPolicyV1):HostGrantV1|undefined{
 if(!new RegExp(schema.definitions.Grant.properties.id.pattern,"u").test(id))return undefined;
 const directory=hostCapacityDirectoryV1(environment),path=grantPath(directory,id),row=readJson(path),at=realHostScheduleV1.now();
 return isHostCapacityV1("Grant",row)&&isCurrentHostGrantV1({grant:row,expectedId:id,pidAlive:alive((row as HostGrantV1).pid,(row as HostGrantV1).startMs),nowMs:at,...hostGrantBootFactsV1(row as HostGrantV1,hostBootAtV1(directory,at)),modifiedAtMs:modified(path)},policy)?row as HostGrantV1:undefined;
}

/** 🧾️ Reads actual same-id ledger reservation DATA; the larger tool envelope never attests resident capacity. */
export function readLiveHostCapacityReservationV1(environment:Readonly<Record<string,string|undefined>>,policy:HostCapacityPolicyV1):Readonly<Pick<HostGrantV1,"id"|"jobs"|"cpu"|"reservedMegabytes"|"retainReservation">>|undefined{const plan=readHostCapacityPlanV1(environment);if(!plan)return undefined;const directory=hostCapacityDirectoryV1(environment),path=grantPath(directory,plan.id);const row=readJson(path);if(!isHostCapacityV1("Grant",row))return undefined;const grant=row as HostGrantV1,at=realHostScheduleV1.now(),boot=hostBootAtV1(directory,at);if(!isCurrentHostGrantV1({grant,expectedId:plan.id,pidAlive:alive(grant.pid,grant.startMs),nowMs:at,bootAtMs:boot,modifiedAtMs:modified(path)},policy)||grant.lentSinceMs!==undefined)return undefined;return requireHostCapacityV1("Reservation",Object.freeze({id:grant.id,jobs:grant.jobs,cpu:grant.cpu,reservedMegabytes:grant.quiet?0:grant.reservedMegabytes,...retainsHostReservationV1(grant)?{retainReservation:true}:{}}));}

const ladderPath=(directory:string,id:string)=>join(directory,"grants",`${id}${protocol.ladderSuffix}`);
const grantPath=(directory:string,id:string)=>join(directory,"grants",`${id}.json`);
/** 📄️ The file of one grant, for the process that offers it to its own replacement. */
export const hostGrantFileV1=grantPath;
/** 🔎️ The file of the grant a handover names; a name that is none leads to no file. */
const offeredPath=(directory:string,offered:string):string=>grantPath(directory,offered.slice(0,offered.indexOf(".")).replace(/[^A-Za-z0-9_-]/gu,""));
/** 🔌️ The port a command that may wait outside has hung up in this process, if any. Only its type is imported: this module runs on every start, also on a machine the folder `🚶️outside` has not reached yet, and without a port it works as if that folder did not exist. */
const queuePortV1=():HostQueuePortV1|undefined=>(globalThis as unknown as Record<symbol,HostQueuePortV1|undefined>)[Symbol.for("semio.hostQueueOutside.v1")];
/** ✅️ Says that this text asks the port: a command goes outside only when every part it needs says so, because files reach a machine one by one.
 * @see ../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🔄️restart/🟦️.ts `letWaitOutsideV1` asks */
export const WAITS_OUTSIDE_V1=true;
const attachedPath=(directory:string,id:string)=>join(directory,"grants",`${id}.attached`);
const readAttached=(path:string):number[]=>{try{return readFileSync(path,"utf8").split("\n").map(Number).filter(pid=>Number.isSafeInteger(pid)&&pid>0);}catch(error){if(absentV1(error))return [];throw error;}};
/** 📎️ Lets a process attach a process it started outside its own tree (a persistent build server is not a descendant of the run that uses it) to the grant its environment carries, so the heartbeat counts the memory of the attached tree too and the learned peak of the operation includes it; false when the environment carries no grant. */
export function attachHostCapacityProcessV1(environment:Readonly<Record<string,string|undefined>>,pid:number):boolean{
 const id=environment[protocol.grantEnvironment];if(!id||!Number.isSafeInteger(pid)||pid<1)return false;
 const path=attachedPath(hostCapacityDirectoryV1(environment),id),pids=readAttached(path);
 if(!pids.includes(pid)){mkdirSync(join(path,".."),{recursive:true});const temporary=`${path}.${process.pid}.tmp`;writeFileSync(temporary,[...pids,pid].join("\n")+"\n");renameSync(temporary,path);}
 return true;
}
/** 📎️ Verifies that a live retained graph grant currently observes the named process. */
export function verifyHostCapacityAttachmentV1(environment:Readonly<Record<string,string|undefined>>,id:string,pid:number,policy:HostCapacityPolicyV1,minimumMegabytes:number):boolean{
 if(!Number.isSafeInteger(pid)||pid<1||!Number.isSafeInteger(minimumMegabytes)||minimumMegabytes<1)return false;
 const usable=(grant:HostGrantV1|undefined)=>grant!==undefined&&grant.operation==="graph-plan"&&grant.quiet!==true&&grant.lentSinceMs===undefined&&grant.reservedMegabytes>=minimumMegabytes&&retainsHostReservationV1(grant);
 return usable(readLiveHostGrantV1(environment,id,policy))&&readAttached(attachedPath(hostCapacityDirectoryV1(environment),id)).includes(pid)&&usable(readLiveHostGrantV1(environment,id,policy));
}
/** 🗒️ The file a run leaves beside its grant to say that work has to run now (see `requestHostCapacityUpgradeV1`). */
export const hostUpgradePathV1=(directory:string,id:string):string=>join(directory,"grants",`${id}${protocol.upgradeSuffix}`);
/** 📣️ The file a run leaves beside its grant to say how much memory its work needs (see `declareHostCapacityNeedV1`). */
/** ⛓️ The marker of a grant that was preempted to break a hold-and-wait: the gate that resolved it writes it next to the grant, the holder sees it, tells its body through `preempted` of its handle, and ends its child processes after `Protocol.preemptGraceMilliseconds` (itself after twice that) when the body is still running. */
export const hostPreemptPathV1=(directory:string,id:string):string=>join(directory,"grants",`${id}${protocol.preemptSuffix}`);
/** 🧗️ What a higher class wrote into the marker of a grant it takes back (`action` pause or cancel, the `class` that asked, the request `by` that asked); a marker of the hold-and-wait names only `holders`. */
export type HostPreemptMarkV1=Readonly<{atMs?:number;by?:string;holders?:string;action?:"pause"|"cancel";class?:string}>;
const readPreemptMarkV1=(directory:string,id:string):HostPreemptMarkV1|undefined=>{const row=readJson(hostPreemptPathV1(directory,id)) as HostPreemptMarkV1|undefined;return row!==null&&typeof row==="object"?row:undefined;};
export const hostNeedPathV1=(directory:string,id:string):string=>join(directory,"grants",`${id}${protocol.needSuffix}`);
const readNeed=(path:string):number|undefined=>{try{const value=Number(readFileSync(path,"utf8").trim());return Number.isSafeInteger(value)&&value>0?value:undefined;}catch{return undefined;}};
/** 📣️ Lets any process of a run say how many megabytes its work needs, even when its grant holds less and the work is refused: the holder reads the largest declaration when the run ends and the learned estimates count it as what the class needs (`hostRunAfterNeedV1`); false when the environment carries no live grant. */
export function declareHostCapacityNeedV1(environment:Readonly<Record<string,string|undefined>>,megabytes:number):boolean{
 const id=environment[protocol.grantEnvironment];
 if(!id||!Number.isSafeInteger(megabytes)||megabytes<=0||!new RegExp(schema.definitions.Grant.properties.id.pattern,"u").test(id))return false;
 const path=hostNeedPathV1(hostCapacityDirectoryV1(environment),id);
 try{mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,String(Math.max(megabytes,readNeed(path)??0)));return true;}catch{return false;}
}
type HostGrantPublicationV1=Pick<ChurnOptionsV1,"signal"|"sleep">&Readonly<{platform?:string;check?:()=>void;replace?:typeof renameSync}>;
/** 🔖️ Publishes the format first and the grant second, retrying Windows sharing conflicts while the original ledger holder remains current and uncancelled. */
export async function writeGrantV1(directory:string,grant:HostGrantV1,options:HostGrantPublicationV1):Promise<void>{
 requireDirectoryCapacityWriterV1(directory);
  const {row,ladder}=splitHostGrantLadderV1(grant);
 const rows=[...ladder===undefined?[]:[[ladderPath(directory,grant.id),ladder] as const],[formatPath(directory,grant.id),{format:protocol.grantFormat}] as const,[grantPath(directory,grant.id),row] as const];
 for(const [path,value] of rows){
  options.signal?.throwIfAborted();
  const temporary=stageJsonV1(path,value);
  let busy:unknown;
  try{await retryOnConcurrentEditV1("read",async()=>{
   options.check?.();
   try{(options.replace??renameSync)(temporary,path);}
   catch(error){if(!filesystemBusyErrorV1(error,options.platform))throw error;busy=error;throw concurrentEditV1("busy",path);}
  },{signal:options.signal,sleep:options.sleep,retryable:error=>error instanceof ConcurrentEditErrorV1&&error.reason==="busy"});}
  catch(error){
   try{remove(temporary);}catch{}
   if(busy!==undefined&&error instanceof ConcurrentEditErrorV1&&error.reason==="busy")throw busy;throw error;
  }
 }
 if(ladder===undefined){options.signal?.throwIfAborted();options.check?.();remove(ladderPath(directory,grant.id));}
}
/** 🧹️ The files of the grants directory that belong to no grant any more: `<id>.<suffix>` whose `<id>.json` row is gone and that are older than `graceMilliseconds` (a younger one may belong to a grant being written). A holder that died without its cleanup (a killed run, a crash) leaves them for weeks. Pure; shared vector with the Rust ledger.
 * @see ../🧪️tests/🧹️stray-grant-files/🔣️.json */
export function strayHostGrantFilesV1(names:readonly string[],ageOf:(name:string)=>number|undefined,graceMilliseconds:number):readonly string[]{
 const idPattern=new RegExp(schema.definitions.Grant.properties.id.pattern,"u"),live=new Set(names.filter(name=>name.endsWith(".json")).map(name=>name.slice(0,-5)));
 return names.filter(name=>{
  const dot=name.indexOf(".");
  if(dot<=0||name.endsWith(".json")||name.endsWith(".tmp"))return false;
  const id=name.slice(0,dot);
  return idPattern.test(id)&&!live.has(id)&&(ageOf(name)??-Infinity)>=graceMilliseconds;
 }).sort();
}
/** 🧹️ Removes the stray files of {@link strayHostGrantFilesV1} from the grants directory and returns their names. */
export function sweepStrayHostGrantFilesV1(directory:string,graceMilliseconds:number,nowMs:number):readonly string[]{
 const folder=join(directory,"grants");let names:string[];try{names=readdirSync(folder);}catch{return[];}
 const stray=strayHostGrantFilesV1(names,name=>{try{return nowMs-statSync(join(folder,name)).mtimeMs;}catch{return undefined;}},graceMilliseconds),removed:string[]=[];
 for(const name of stray)try{rmSync(join(folder,name),{recursive:true,force:true});removed.push(name);}catch{}
 return removed;
}
const formatPath=(directory:string,id:string)=>join(directory,"grants",`${id}${protocol.formatSuffix}`);
const statsPath=(directory:string,id:string)=>join(directory,"grants",`${id}.stats`);
/** 🔔️ The marker a process of a grant writes to ask its holder for `serve` (the build is over, the grant now only serves) or `rebuild` (take the build memory back before a rebuild starts): `<id>.serve` and `<id>.rebuild` in the grants directory. The holder removes the marker once the request is done, so the asker waits until it is gone.
 * @see HostGrantServeV1 */
export const hostGrantControlPathV1=(directory:string,id:string,kind:"serve"|"rebuild")=>join(directory,"grants",`${id}${kind==="serve"?protocol.serveSuffix:protocol.rebuildSuffix}`);
const phasesPath=(directory:string,id:string)=>join(directory,"grants",`${id}${protocol.phasesSuffix}`);
/** 🚏️ Lets any process of a run say which phase the run enters (assembly, plan, rebuild, execution): one line `<phase> <milliseconds>` appended to the grant's phase file, which the holder reads within a second; false when the environment carries no live grant, the switch of a nested invocation is off (an inherited grant belongs to the invocation that holds it; the holder itself when it re-enters the gate and the process it re-executes itself into, its direct child, continue that very invocation and keeps the switch on, so the plan of a captured run is learned) or the phase is unknown. */
export function markHostCapacityPhaseV1(environment:Readonly<Record<string,string|undefined>>,phase:HostPhaseV1,now:()=>number=realHostScheduleV1.now):boolean{
 const id=environment[protocol.grantEnvironment];
 if(!id||environment[protocol.marksEnvironment]==="off"||!(HOST_PHASES_V1 as readonly string[]).includes(phase)||!new RegExp(schema.definitions.Grant.properties.id.pattern,"u").test(id))return false;
 try{const directory=hostCapacityDirectoryV1(environment);if(!existsSync(grantPath(directory,id)))return false;appendFileSync(phasesPath(directory,id),`${phase} ${now()}\n`);return true;}catch{return false;}
}
const waitMarkerPath=(directory:string,id:string,pid:number)=>join(directory,"grants",`${id}${protocol.waitSuffix}${pid}`);
/** 🕰️ The start time of a process as `ps` prints it (`lstart`), the identity that tells a process from a later one that reuses its pid; undefined when the process is gone or the table cannot be read. Linux reads `/proc` without a spawn; the own start never changes and is read once, the start of another process is remembered `startCacheMilliseconds` so a poll never forks `ps` twice for one pid. */
const startCache=new Map<number,{start:string|undefined;at:number}>();
export function processStartV1(pid:number,now:()=>number=realHostScheduleV1.now):string|undefined{
 const cached=startCache.get(pid),at=now();
 if(cached&&(pid===process.pid&&cached.start!==undefined||at-cached.at<protocol.startCacheMilliseconds))return cached.start;
 let start:string|undefined;
 try{
  if(process.platform==="linux")start=systemAncestryV1("linux",pid,1)[0]?.started;
  else{const result=spawnSync(process.platform==="win32"?"powershell.exe":"ps",process.platform==="win32"?["-NoLogo","-NoProfile","-Command",`(Get-Process -Id ${pid}).StartTime.ToUniversalTime().ToString('o')`]:["-o","lstart=","-p",String(pid)],{encoding:"utf8",timeout:limits.commandTimeoutMilliseconds,windowsHide:true,env:{...process.env,TZ:"UTC",LC_ALL:"C"}}),text=(result.stdout??"").trim();start=result.status===0&&text?text:undefined;}
 }catch{start=undefined;}
 if(startCache.size>=protocol.maximumWaitMarkers*4)startCache.clear();
 startCache.set(pid,{start,at});return start;
}
const sameProcess=(pid:number,start:string):boolean=>processStartV1(pid)===start;
type HostRebuildRequestV1=Readonly<{id:string;pid:number;start:string;askedAtMs:number;scope:string;holderPid:number;holderStart:string;holderBootAtMs:number;holderAdmittedAtMs:number}>;
type HostRebuildRefusalV1=Readonly<{request:HostRebuildRequestV1;minimum:number;total:number;floor:number;capacity:number}>;
const rebuildRequestsPath=(directory:string,id:string,scope:string):string=>join(directory,"grants",`${id}.rebuild.${scope}`);
const rebuildReceiptPath=(path:string):string=>path+".receipt";
const rebuildRequestMatches=(request:HostRebuildRequestV1,holder:HostGrantV1):boolean=>request.scope===holder.rebuildScope&&request.holderPid===holder.pid&&request.holderBootAtMs===holder.bootAtMs&&request.holderAdmittedAtMs===holder.admittedAtMs&&alive(holder.pid)&&sameProcess(holder.pid,request.holderStart);
function readRebuildRequest(path:string,holder:HostGrantV1):HostRebuildRequestV1|undefined{
 const row=readJson(path);if(!isHostCapacityV1("RebuildRequest",row))return undefined;
 const request=row as HostRebuildRequestV1;return rebuildRequestMatches(request,holder)&&alive(request.pid)&&sameProcess(request.pid,request.start)?request:undefined;
}

/** 🔎️ Checks the live issuer and holder births of an existing queued rebuild before an observer may pause its own watchdog. */
export function ownsQueuedHostRebuildV1(directory:string,grant:HostGrantV1,waiter:HostWaiterV1,owns:(pid:number,start:string)=>boolean):boolean{
 if(waiter.upgrade!==true||waiter.rebuild===undefined||waiter.rebuild!==grant.rebuildScope||waiter.pid!==grant.pid||waiter.request.id!==grant.id||grant.rebuildBookedAtMs!==undefined)return false;
 if(!ownsHostRebuildAskV1(directory,grant,waiter.arrivedAtMs,owns))return false;
 const current=readJson(queuePath(directory,waiter.arrivedAtMs,grant.id));
 return isHostCapacityV1("Waiter",current)&&JSON.stringify(current)===JSON.stringify(waiter);
}

/** 🪪️ Resolves the exact still-live rebuild request under the holder and issuer birth checks. */
export function ownsHostRebuildAskV1(directory:string,grant:HostGrantV1,askedAtMs:number,owns:(pid:number,start:string)=>boolean):boolean{
 if(grant.rebuildScope===undefined)return false;
 const folder=rebuildRequestsPath(directory,grant.id,grant.rebuildScope);
 let names:string[];try{names=readdirSync(folder);}catch(error){if(absentV1(error))return false;throw error;}
 for(const name of names.filter(name=>/^[A-Za-z0-9_-]{8,32}$/u.test(name)).slice(0,protocol.maximumWaitMarkers)){
  const path=join(folder,name),request=readRebuildRequest(path,grant);
  if(request?.id!==name||request.askedAtMs!==askedAtMs||isHostCapacityV1("RebuildRefusal",readJson(rebuildReceiptPath(path)))||!owns(request.pid,request.start)||!owns(request.holderPid,request.holderStart))continue;
  const current=readJson(grantPath(directory,grant.id));
  if(isHostCapacityV1("Grant",current)){
   const held=current as HostGrantV1;
   if(held.id===grant.id&&held.rebuildScope===grant.rebuildScope&&held.pid===grant.pid&&held.bootAtMs===grant.bootAtMs&&held.admittedAtMs===grant.admittedAtMs&&held.rebuildBookedAtMs===grant.rebuildBookedAtMs)return true;
  }
 }
 return false;
}

/** 🎟️ The megabytes the grant of this process holds for its booked rebuild right now (what the gate granted, which may be less than the rebuild asked for), so the farm of the graph build can be planned against it; undefined without a booked rebuild.
 * @see requestHostRebuildCapacityV1 */
export function readHostRebuildGrantMegabytesV1(environment:Readonly<Record<string,string|undefined>>):number|undefined{
 const id=environment[protocol.grantEnvironment];
 if(!id||!new RegExp(schema.definitions.Grant.properties.id.pattern,"u").test(id))return undefined;
 const row=readJson(grantPath(hostCapacityDirectoryV1(environment),id));
 return isHostCapacityV1("Grant",row)&&(row as HostGrantV1).rebuildBookedAtMs!==undefined?(row as HostGrantV1).reservedMegabytes:undefined;
}

/** 🏗️ Waits for an exact funded rebuild scope and returns its release after graph custody closes. */
export async function requestHostRebuildCapacityV1(environment:Readonly<Record<string,string|undefined>>,control:ResourceLeaseControl,reuse?:()=>Promise<boolean>,purpose?:"compiler-growth",schedule:HostScheduleV1=realHostScheduleV1):Promise<(()=>void)|undefined>{
 const id=environment[protocol.grantEnvironment];
 if(!id||environment[protocol.marksEnvironment]==="off"&&purpose!=="compiler-growth"||!new RegExp(schema.definitions.Grant.properties.id.pattern,"u").test(id))return undefined;
 if(purpose==="compiler-growth"&&readHostCapacityPlanV1(environment)?.id!==id)return undefined;
 checkResourceLeaseControl(control);
 const directory=hostCapacityDirectoryV1(environment),row=grantPath(directory,id),first=readJson(row)as HostGrantV1|undefined;
 if(!isHostCapacityV1("Grant",first)||first?.rebuildScope===undefined)return undefined;
 const start=processStartV1(process.pid),holderStart=processStartV1(first.pid);if(start===undefined||holderStart===undefined)throw hostCapacityErrorV1("planRequired",{},environment);
 const request=Object.freeze({id:newHostCapacityIdV1(),pid:process.pid,start,askedAtMs:schedule.now(),scope:first.rebuildScope,holderPid:first.pid,holderStart,holderBootAtMs:first.bootAtMs,holderAdmittedAtMs:first.admittedAtMs}),folder=rebuildRequestsPath(directory,id,request.scope),path=join(folder,request.id),receipt=rebuildReceiptPath(path),wire=JSON.stringify(request);
 const leave=beginAdmissionWaitV1();let retained=false;
 const release=()=>{process.removeListener("exit",release);try{remove(path);}finally{remove(receipt);}};
 try{
  mkdirSync(folder,{recursive:true});writeJson(path,requireHostCapacityV1<HostRebuildRequestV1>("RebuildRequest",request));
  for(;;){
   const budget=checkResourceLeaseControl(control),current=readJson(row)as HostGrantV1|undefined;
   if(!isHostCapacityV1("Grant",current)||current===undefined||!rebuildRequestMatches(request,current))throw hostCapacityErrorV1("planRequired",{},environment);
   const evidence=readJson(receipt);
   if(isHostCapacityV1("RebuildRefusal",evidence)){
    const{request:refused,minimum,total,floor,capacity}=evidence as HostRebuildRefusalV1;
    if(JSON.stringify(refused)===wire)throw hostCapacityErrorV1("memoryNeverFits",{operation:first.operation,minimum,total,floor,capacity,needed:minimum+floor},environment);
   }
   if(current.lentSinceMs===undefined&&current.rebuildBookedAtMs!==undefined&&JSON.stringify(evidence)===wire){retained=true;process.once("exit",release);return release;}
   if(reuse!==undefined&&await reuse()){checkResourceLeaseControl(control);return undefined;}
   try{await schedule.delay(Math.max(1,Math.min(protocol.upgradePollMilliseconds,budget??Infinity)),control.signal);}catch(error){throw control.signal.aborted?control.signal.reason:error;}
  }
 }finally{try{if(!retained)release();}finally{leave();}}
}
/** 🪢️ The ids of the processes above `first` (its parent chain), read once; empty where the platform cannot tell. */
const stageDescentV1=new Map<string,boolean>();
/** 🧬️ Whether the process `pid` descends from a ready-supervisor stage (see `hostStageAncestryV1`), read once per process identity; false where the platform cannot tell. */
const descendsFromStageV1=(pid:number,startMs:number|undefined):boolean=>{
 const key=`${pid}:${startMs??""}`,known=stageDescentV1.get(key);
 if(known!==undefined)return known;
 let found=false;try{found=hostStageAncestryV1(systemAncestryV1(process.platform,pid,32).map(row=>row.command));}catch{}
 if(stageDescentV1.size>=1024)stageDescentV1.clear();
 stageDescentV1.set(key,found);return found;
};
const ancestorPidsV1=(first:number):ReadonlySet<number>=>{try{return new Set(systemAncestryV1(process.platform,first,32).map(row=>row.pid).concat(first));}catch{return new Set([first]);}};
/** 🛌️ Publishes that THIS process waits (in a lease, claim, headroom or capacity queue) to the grant its environment carries: one marker file `<grant>.wait.<pid>` holding the start of the wait episode, removed `waitReleaseGapMilliseconds` after the wait ends so the polls of one queue do not flicker. The holder of the grant reads the markers to see that its whole process tree only waits and lends the reservation (see `holdHostGrantV1`): a run whose child sits at an inner gate no longer idles on memory other runs need. Returns the function that unbinds the process; false-y environment (no grant) binds nothing. */
export function bindHostCapacityWaitMarkerV1(environment:Readonly<Record<string,string|undefined>>=process.env,pid:number=process.pid,schedule:HostScheduleV1=realHostScheduleV1):()=>void{
 const id=environment[protocol.grantEnvironment];
 if(!id||!new RegExp(schema.definitions.Grant.properties.id.pattern,"u").test(id))return()=>undefined;
 let release:(()=>void)|undefined,directory:string;try{directory=hostCapacityDirectoryV1(environment);}catch{return()=>undefined;}
 const path=waitMarkerPath(directory,id,pid);let written:number|undefined;
 const drop=()=>{written=undefined;try{unlinkSync(path);}catch{}};
 const off=onScriptProcessWaitEdgeV1((waiting,since)=>{
  if(release){release();release=undefined;}
  if(waiting){
   if(written===since)return;
   try{const start=processStartV1(pid);if(start&&existsSync(grantPath(directory,id))){const temporary=`${path}.${randomBytes(4).toString("hex")}.tmp`;writeFileSync(temporary,JSON.stringify({since,start,startMs:holderStartV1(pid).startMs}));renameSync(temporary,path);written=since;}}catch{}
   return;
  }
  release=schedule.after(drop,protocol.waitReleaseGapMilliseconds);
 });
 process.once("exit",drop);
 return()=>{off();release?.();drop();process.removeListener("exit",drop);};
}
/** 👀️ The processes that currently wait under one grant and since when (start of their wait episode). A marker names the pid AND the start time of its process: the marker of a killed process (no exit handler ran) never counts a later process that reuses the pid. */
export function readHostCapacityWaitMarkersV1(directory:string,id:string,alive:(pid:number,start:string)=>boolean=sameProcess):ReadonlyMap<number,number>{
 const found=new Map<number,number>(),prefix=`${id}${protocol.waitSuffix}`;
 let names:string[]=[];try{names=readdirSync(join(directory,"grants")).filter(file=>file.startsWith(prefix)&&!file.endsWith(".tmp")).slice(0,protocol.maximumWaitMarkers);}catch{return found;}
 for(const name of names){
  try{
   const pid=Number(name.slice(prefix.length)),row=JSON.parse(readFileSync(join(directory,"grants",name),"utf8")) as {since?:unknown;start?:unknown};
   if(Number.isSafeInteger(pid)&&pid>0&&typeof row.since==="number"&&Number.isFinite(row.since)&&typeof row.start==="string"&&alive(pid,row.start))found.set(pid,row.since);
  }catch{}
 }
 return found;
}
/** 🌳️ The child lists of the live process table (`pid -> direct children`); undefined when the table cannot be read, so nothing is ever lent on a guess. The listing process that this call spawns is no member of the table: it is a running child of the caller that declares no wait, and it would keep every holder from ever seeing its tree wait. */
export function processChildrenTableV1():ReadonlyMap<number,readonly number[]>|undefined{
 const table=new Map<number,number[]>(),add=(pid:number,parent:number)=>{if(Number.isSafeInteger(pid)&&Number.isSafeInteger(parent))(table.get(parent)??table.set(parent,[]).get(parent)!).push(pid);};
 try{
  if(process.platform==="linux"){
   for(const name of readdirSync("/proc"))if(/^\d+$/u.test(name))try{const stat=readFileSync(`/proc/${name}/stat`,"utf8"),rest=stat.slice(stat.lastIndexOf(")")+2).split(" ");add(Number(name),Number(rest[1]));}catch{}
   return table;
  }
  if(process.platform==="win32"){
   const result=spawnSync("powershell.exe",["-NoLogo","-NoProfile","-NonInteractive","-Command",WINDOWS_PROCESS_LISTING_V1],{encoding:"utf8",timeout:10000,windowsHide:true,maxBuffer:33554432});if(result.status!==0)return undefined;
   const rows=JSON.parse(result.stdout) as unknown,list=Array.isArray(rows)?rows:[rows];for(const row of list as {pid?:number;ppid?:number}[])if(row.pid!==result.pid)add(row.pid!,row.ppid!);
   return table;
  }
  const result=spawnSync("ps",["-axo","pid=,ppid="],{encoding:"utf8",timeout:limits.commandTimeoutMilliseconds,env:{...process.env,LC_ALL:"C"}});if(result.status!==0)return undefined;
  for(const line of result.stdout.split("\n")){const [pid,parent]=line.trim().split(/\s+/u).map(Number);if(pid!==result.pid)add(pid!,parent!);}
  return table;
 }catch{return undefined;}
}
/** 🛌️ Whether the whole process tree below the grant holder only waits, and since when (0 when it does not). A process waits when it published a wait marker itself or when it has children and every one of them waits: the wrapper that merely awaits its waiting child declares no wait of its own and still counts. A holder without children is not decided here (its own wait episode covers it). */
export function hostTreeWaitsV1(children:ReadonlyMap<number,readonly number[]>|undefined,root:number,markers:ReadonlyMap<number,number>):number{
 if(children===undefined)return 0;const direct=children.get(root)??[];if(direct.length===0)return 0;
 const since=(pid:number,depth:number):number=>{
  if(depth>64)return 0;const own=markers.get(pid),kids=children.get(pid)??[];
  if(kids.length===0)return own??0;
  let earliest=own??Infinity;for(const kid of kids){const value=since(kid,depth+1);if(value===0)return 0;earliest=Math.min(earliest,value);}return earliest;
 };
 let earliest=Infinity;for(const kid of direct){const value=since(kid,0);if(value===0)return 0;earliest=Math.min(earliest,value);}return earliest;
}
/** 🫳️ What the holder of a grant does with its reservation at one poll: `lend` it (the whole tree of the holder waits in declared waits, or a non-retained holder has no child at all), `resume` it (the wait ended, or a lent holder that has children or retains its reservation sees a running tree) or `keep` the state. Pure and shared with the Rust holder, `childless` is asked only when the rule needs it because reading the children costs a process listing.
 * @see ../🧪️tests/🫳️holder-lend/🐍️oracle/🐍️.py */
export type HostHolderLendFactsV1=Readonly<{lent:boolean;retained:boolean;own:number;treeSince:number;at:number;sinceMs:number;lendAfterMs:number;rebuildBooked:boolean}>;
export function hostHolderLendActionV1(facts:HostHolderLendFactsV1,childless:()=>boolean):"lend"|"resume"|"keep"{
 if(facts.rebuildBooked)return"keep";
 const waits=facts.treeSince>0,episode=Math.max(facts.own,waits?Math.max(1,facts.at-facts.treeSince):0);
 if(facts.lent){
  if(episode===0)return"resume";
  return!waits&&(facts.retained||!childless())?"resume":"keep";
 }
 if(Math.min(episode,facts.sinceMs)<facts.lendAfterMs)return"keep";
 return waits||!facts.retained&&childless()?"lend":"keep";
}
const queuePath=(directory:string,arrivedAtMs:number,id:string)=>join(directory,"queue",`${String(arrivedAtMs).padStart(15,"0")}-${id}.json`);


/** 🔒️ Takes the machine-wide ledger lock (a directory with an owner file) once: `false` when another process holds it, when the lock was lost to a stale-lock breaker between creation and the owner write (the caller simply asks again), or after this call broke a lock whose owner is gone or too old; a stale verdict is acted on only while the owner text is still the one it was based on, so a breaker never removes the lock a newer taker just wrote. `afterCreate` lets a law pause between creation and the owner write. */
const lockOwners=new Map<string,string>(),lockKey=(lock:string,pid:number):string=>lock+"\n"+pid,ownerText=(lock:string):string|undefined=>{try{return readFileSync(join(lock,ledger.const.writerOwnerFile),"utf8");}catch{return undefined;}};
const lockOwnerPattern=new RegExp(schema.definitions.LockOwner.pattern,"u");
/** 🪪️ Decodes the schema-owned lock holder without interpreting malformed owner text as a process. */
export function parseHostLockOwnerV1(text:string):Readonly<{pid:number;atMs:number}>|undefined{
 const parts=text.split(":");
 if(!lockOwnerPattern.test(text))return undefined;const pid=Number(parts[0]),atMs=Number(parts[1]);
 return Number.isSafeInteger(pid)&&pid>0&&Number.isSafeInteger(atMs)&&atMs>=0?{pid,atMs}:undefined;
}
/** 🔏️ Checks that the gate still publishes the exact writer token this process acquired. */
function holdsLock(directory:string,pid:number):boolean{const lock=join(directory,ledger.const.writerDirectory),mine=lockOwners.get(lockKey(lock,pid));return mine!==undefined&&ownerText(lock)===mine;}
/** 🧪️ Narrow removal and retry ports for the fenced lock-release laws. */
export type HostLockReleasePortsV1=Readonly<{remove?:(path:string)=>void;retry?:ChurnOptionsV1}>;
/** 🔂️ Retry only a known busy lock removal and recheck its exact owner before every attempt. */
function removeLock(lock:string,expected:string,ports:HostLockReleasePortsV1={}):void{
 retryOnConcurrentEditSyncV1("read",()=>{if((ownerText(lock)??"")!==expected)return;try{(ports.remove??(path=>rmSync(path,{recursive:true,force:true})))(lock);}catch(error){if((error as NodeJS.ErrnoException).code==="EBUSY")throw concurrentEditV1("busy",lock);throw error;}},ports.retry);
}
/** 🔓️ Gives the gate lock back only while it is still the one `pid` took (see `holdsLock`), so a holder whose lock was broken never removes the lock of the peer that holds it now. */
function releaseLock(directory:string,pid:number,ports:HostLockReleasePortsV1={}):void{const lock=join(directory,ledger.const.writerDirectory),key=lockKey(lock,pid),mine=lockOwners.get(key);try{if(mine!==undefined)removeLock(lock,mine,ports);}finally{lockOwners.delete(key);}}
/** 🔏️ Binds a publication to the original lock token even if the same process later reacquires the lock. */
export function captureHostGrantFenceV1(directory:string,pid:number):Readonly<{holds:()=>boolean;release:()=>void}>{
 const lock=join(directory,ledger.const.writerDirectory),key=lockKey(lock,pid),acquired=lockOwners.get(key);
 const same=()=>acquired!==undefined&&lockOwners.get(key)===acquired;
 return {holds:()=>same()&&ownerText(lock)===acquired,release:()=>{if(same())releaseLock(directory,pid);}};
}
/** 🔐️ Narrow creation and bounded retry ports for atomic lock acquisition laws. */
export type HostLockAcquirePortsV1=Readonly<{create?:(path:string)=>void;retry?:ChurnOptionsV1}>;
function removeEmptyWriter(lock:string):void{
 try{rmdirSync(lock);}catch(error){if(!["ENOENT","ENOTEMPTY","EEXIST"].includes((error as NodeJS.ErrnoException).code??""))throw error;}
}
function reclaimDeadWriter(lock:string,expected:string):void{
 const path=join(lock,ledger.const.writerOwnerFile),backend=physicalLockBackendV1();
 try{
  backend.retain(path);
  if(ownerText(lock)!==expected||!backend.tryLock("exclusive"))return;
  backend.verify();unlinkSync(path);
 }catch(error){if(ownerText(lock)===expected)throw error;return;}finally{backend.close();}
 removeEmptyWriter(lock);
}
function takeLock(directory:string,now:number,_policy:HostCapacityPolicyV1,pid:number,afterCreate?:()=>void,ports:HostLockAcquirePortsV1={}):boolean{
 requireDirectoryCapacityWriterV1(directory);
 const lock=join(directory,ledger.const.writerDirectory);
 try{retryOnConcurrentEditSyncV1("read",()=>{try{(ports.create??(path=>mkdirSync(path,{mode:0o700})))(lock);}catch(error){if(["EPERM","EBUSY"].includes((error as NodeJS.ErrnoException).code??""))throw concurrentEditV1("busy",lock);throw error;}},ports.retry);}
 catch(error){
  if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;
  let text="";try{text=readFileSync(join(lock,ledger.const.writerOwnerFile),"utf8");}catch{}
  const owner=parseHostLockOwnerV1(text);
  if(owner&&!processPidExistsV1(owner.pid))reclaimDeadWriter(lock,text);
  if(!text&&now-modified(lock)>ledger.const.writerOwnerGraceMilliseconds)removeEmptyWriter(lock);
  return false;
 }
 afterCreate?.();
 try{const text=`${pid}:${now}:${newHostCapacityIdV1()}`;writeFileSync(join(lock,ledger.const.writerOwnerFile),text,{flag:"wx"});lockOwners.set(lockKey(lock,pid),text);return true;}
 catch(error){if(LOST_LOCK_OWNER_CODES.includes((error as NodeJS.ErrnoException).code??""))return false;throw error;}
}
/** 🏁️ A peer that broke the lock as stale removes the directory between our `mkdir` and the owner write: the open then fails with ENOENT, EEXIST, or (APFS, directory mid-removal) EINVAL, and every one of them means this attempt lost the lock. */
const LOST_LOCK_OWNER_CODES:readonly string[]=["ENOENT","EEXIST","EINVAL"];
/** 🧷️ The ledger lock primitive for laws that need to pause inside it. */
export const takeHostLockV1=takeLock;
/** 🗝️ The fenced release of the ledger lock (`releaseLock`), for laws. */
export const releaseHostLockV1=releaseLock;
/** 🧿️ The ownership check of the ledger lock (`holdsLock`), for laws. */
export const holdsHostLockV1=holdsLock;


/** 🪧️ The grant rows (gate directory and id) of other formats this process already told the reader about: each is announced once per process, however many admissions it makes or waits it goes through. */
const announcedForeignV1=new Set<string>();

const repositoryRootV1=fileURLToPath(import.meta.url).split(/[\\/]🧰️framework[\\/]/u)[0]!;

/** 🪪️ The announcement of one stand-in with the process that holds it: its number, start time and shortened command line, read from the process table after the ledger lock is released so no other admission waits for it. */
function foreignGrantLineV1(language:"en"|"de",row:HostGrantV1):string{
 const command=row.pid>0?systemAncestryV1(process.platform,row.pid,1)[0]?.command??"":"",start=row.startMs>0?row.startMs:row.pid>0?processIdentityOfV1(row.pid)?.startMs:undefined;
 return formatHostCapacityV1(language,"foreignGrant",{id:row.id,pid:row.pid>0?row.pid:"?",started:start===undefined?"?":new Date(start).toISOString().slice(0,19)+"Z",command:describeHostHolderCommandV1(command,repositoryRootV1,homedir()),reserved:row.reservedMegabytes,...describeForeignHostGrantV1(language,row.foreign!)});
}

/** 🚧️ The state of the host warden when it holds the request back (the level is not calm and the request is heavy), else null: no new heavy work starts while the host memory is tight or critical. A state that cannot be read never holds. */
function heldByWardenV1(read:()=>HostWardenStateV1|null,request:HostRequestV1,nowMs:number):HostWardenStateV1|null{
 try{
  const state=read(),need=request.minimumMegabytes??request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes;
  return state!==null&&hostWardenHoldsV1(HOST_WARDEN_POLICY_V1,state,need,nowMs,request.operation)?state:null;
 }catch{return null;}
}

/** ⏳️ The progress line of a waiting request: physical room, the tighter managed limit when it applies, the shortage and its blockers.
 * @see ../🧪️tests/🧾️blockers/🟦️.ts */
export function hostWaitingLineV1(language:"en"|"de",request:HostRequestV1,host:HostSampleV1,evaluation:HostEvaluationV1,running:number,seconds:number,policy:HostCapacityPolicyV1,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],nowMs:number,capture?:(facts:HostCapacityWaitV1)=>void,effectiveReason?:HostCapacityWaitV1["reason"]):string{
 const cap=Math.max(0,host.totalMegabytes-evaluation.floorMegabytes),position=evaluation.decisions.findIndex(row=>row.id===request.id),mine=evaluation.decisions[position]!,before=evaluation.decisions.slice(0,position),taken=before.reduce((sum,row)=>sum+row.reservedMegabytes,0),spare=evaluation.headroomMegabytes-taken,booked=Math.min(request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes,cap),minimum=Math.min(request.minimumMegabytes??booked,booked),least=Math.min(request.floorMegabytes??minimum,minimum),arrival=request.queuedSinceMs??waiters.find(row=>row.request.id===request.id)?.arrivedAtMs??nowMs,relaxed=least<minimum&&(evaluation.reachableMegabytes<minimum||nowMs-arrival>=Math.max(policy.wait.headOfLineMilliseconds??60000,request.expectedMilliseconds??0)),whole=Math.min(request.fixedMegabytes+request.preferredJobs*request.perJobMegabytes,cap),need=hostHeavyWaiterV1(policy,cap,{request},evaluation.reachableMegabytes)?whole:relaxed?least:minimum;
 const reason=effectiveReason??mine.reason as HostCapacityWaitV1["reason"];
 if(["fits","reduced","override","shrunk","lent","backfilled"].includes(reason))throw refuseProcessV1("failed","build.waiting-line-requires-a-wait-reason");
 const budget=evaluation.binding==="budget"?formatHostCapacityV1(language,"waitingBudget",{megabytes:host.availableMegabytes-(evaluation.laneMegabytes??0)-(evaluation.chargedMegabytes??0)-evaluation.floorMegabytes-evaluation.unrealizedMegabytes-evaluation.headroomMegabytes}):"";
 capture?.(Object.freeze({reason,waitedSeconds:Math.max(0,seconds),active:running,queued:waiters.length,spareMegabytes:Math.max(0,Math.floor(spare)),floorMegabytes:evaluation.floorMegabytes,minimumMegabytes:need}));
 return formatHostCapacityV1(language,"waiting",{seconds,operation:request.operation,reason:describeHostReasonV1(language,reason as Exclude<HostReasonV1,"fits"|"reduced"|"override"|"shrunk"|"lent"|"backfilled">),need,spare,available:host.availableMegabytes,held:evaluation.unrealizedMegabytes,taken,lane:evaluation.laneMegabytes?formatHostCapacityV1(language,"waitingLane",{megabytes:evaluation.laneMegabytes}):"",charge:evaluation.chargedMegabytes?formatHostCapacityV1(language,"waitingCharge",{megabytes:evaluation.chargedMegabytes}):"",budget,short:(mine.reason==="memory"&&need>spare?formatHostCapacityV1(language,"waitingShort",{megabytes:need-spare}):"")+(mine.reason==="memory"&&least>evaluation.reachableMegabytes?formatHostCapacityV1(language,"waitingUnreachable",{reachable:Math.max(0,Math.floor(evaluation.reachableMegabytes))}):""),floor:evaluation.floorMegabytes,load:host.load===null?"n/a":host.load,running,ahead:position,behind:describeHostBlockersV1(language,hostBlockersV1(policy,ledger,waiters,evaluation,request.id,nowMs))});
}

/** 🎚️ The booking of a levelled grant (`level` of the options, the resident MCP servers): what it was admitted with until its measurement settles (`memory.elastic.warmupMilliseconds` and `minimumObservations`), then what its tree holds plus the margin, never over the admitted booking; a policy without elastic reservations levels nothing. Pure.
 * @see ../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🧪️tests/🎚️level/🐍️.py */
export function levelledHostMegabytesV1(policy:HostCapacityPolicyV1,marginMegabytes:number,facts:Readonly<{bookedMegabytes:number;observedMegabytes:number;observations:number;ageMilliseconds:number}>):number{
 const rules=policy.memory.elastic;
 if(rules===undefined||facts.observedMegabytes<=0||facts.observations<rules.minimumObservations||facts.ageMilliseconds<rules.warmupMilliseconds)return facts.bookedMegabytes;
 return Math.min(facts.bookedMegabytes,Math.ceil(facts.observedMegabytes)+marginMegabytes);
}

/** 🚪️ Admits one operation against the whole machine and runs its body under the grant: it waits in a fair machine-wide queue with progress lines and cancellation, reserves memory and cores while the body runs and always gives them back. A nested invocation runs its body under an inherited grant at once, with the plan the holder carried and its jobs and cores (for a quiet grant those of the full request, never the quiet row's single job: a forecast changes what a run reserves, never what it may use); it never grows a quiet grant itself, an executor of the run asks when work has to run (`requestHostCapacityUpgradeV1`).
 * A request that carries `queuedSinceMs` queues at that time (at most `queuedSinceMaximumMilliseconds` back), keeping the place of an earlier admission of the same caller.
 * In a command that may wait outside (`queuePortV1`), a request that is alone in its process leaves the queue after the declared time, and a small program takes its place; while a grant brought back from there lies ready for a later request, an earlier one that fits into it works inside it, as a nested command does, because it is booked and idle. An alternate admission may return a continuation on a waiting progress tick. The gate removes its waiter before calling that continuation. With `immediate` the request never waits: a verdict other than admit (or a hold of the warden) removes its waiter and throws the refusal `hostCapacityNotAdmittedV1` recognises, so idle work leaves the queue to real builds. */
export async function withHostCapacityV1<T>(options:HostCapacityOptionsV1,body:(handle:HostCapacityHandleV1)=>Promise<T>,alternate?:(signal:AbortSignal)=>Promise<(()=>Promise<T>)|undefined>):Promise<T>{
 const port=queuePortV1(),end=port?.enter();
 try{return await admitHostRequestV1(options,body,alternate,port);}finally{end?.();}
}

/** 🎫️ One request from its first look at the machine to the end of its body. */
async function admitHostRequestV1<T>(options:HostCapacityOptionsV1,body:(handle:HostCapacityHandleV1)=>Promise<T>,alternate:((signal:AbortSignal)=>Promise<(()=>Promise<T>)|undefined>)|undefined,port:HostQueuePortV1|undefined):Promise<T>{
 const ledgerSchedule=options.schedule??realHostScheduleV1;
 const environment=options.environment??process.env;
 let request=requireHostCapacityV1<HostRequestV1>("Request",port?.place(environment,options.request)??options.request);
 const policy=options.policy,language=resolveHostCapacityLanguageV1(environment),said=options.write??(line=>process.stderr.write(line+"\n")),write=options.step===undefined?said:(line:string)=>said(`${line} ${steps.texts[options.step!][language]}`),now=options.now??realHostScheduleV1.now,pid=options.pid??process.pid;
 if(options.upgrade!==undefined)requireHostCapacityV1<HostRequestV1>("Request",options.upgrade);
 if(request.quiet===true&&(options.upgrade===undefined||options.upgrade.id!==request.id||options.upgrade.quiet===true))throw hostCapacityErrorV1("quietUpgradeRequired",{},environment);
 if(!policy.enabled||environment[protocol.switchEnvironment]==="off"){
  if(policy.enabled)write(formatHostCapacityV1(language,"bypassed",{switch:protocol.switchEnvironment}));
  const sizing=request.quiet===true?options.upgrade!:request,plan=planHostCapacityV1(policy,{totalMegabytes:1048576},sizing,sizing.preferredJobs);
  return body(Object.freeze({id:request.id,jobs:plan.jobs,cpu:plan.cpu,reservedMegabytes:0,plan,inherited:false,adopted:false,bypassed:true,environment:Object.freeze({})}));
 }
 const wardenModule=options.directory===undefined?await import("../🛡️warden/🔁️loop/🟦️.ts").catch(()=>undefined):undefined;
 if(wardenModule!==undefined)try{wardenModule.ensureHostWardenV1();}catch{}
 const wardenState=options.warden??(wardenModule===undefined?undefined:()=>wardenModule.readHostWardenStateV1());
 const inheritedId=environment[protocol.grantEnvironment];
 if(inheritedId!==undefined&&!new RegExp(schema.definitions.Grant.properties.id.pattern,"u").test(inheritedId))throw hostCapacityErrorV1("inheritedIdentifier",{},environment);
 requireDirectoryCapacityWriterV1(options.directory);
 const directory=prepare(options.directory);
 requireDirectoryCapacityWriterV1(directory);
 const inheritedPath=inheritedId?grantPath(directory,inheritedId):undefined,inherited=inheritedPath?readJson(inheritedPath):undefined,at=now();
 if(request.exclusiveKey===undefined&&inheritedPath&&isCurrentHostGrantV1({grant:inherited,expectedId:inheritedId,pidAlive:isHostCapacityV1("Grant",inherited)&&alive((inherited as HostGrantV1).pid,(inherited as HostGrantV1).startMs),nowMs:at,...isHostCapacityV1("Grant",inherited)?hostGrantBootFactsV1(inherited as HostGrantV1,hostBootAtV1(directory,at)):{bootAtMs:hostBootAtV1(directory,at)},modifiedAtMs:modified(inheritedPath)},policy)){
  const grant=inherited as HostGrantV1,carried=readHostCapacityPlanV1(environment),plan=carried?.id===grant.id?followHostGrantPlanV1(carried,grant):requireHostCapacityV1<HostPlanV1>("Plan",{version:1,id:grant.id,jobs:grant.jobs,cpu:grant.cpu,memoryMegabytes:grant.reservedMegabytes,fixedMegabytes:0,floorMegabytes:0});
  return body(Object.freeze({id:grant.id,jobs:plan.jobs,cpu:plan.cpu,reservedMegabytes:grant.reservedMegabytes,plan,inherited:true,adopted:false,bypassed:false,environment:Object.freeze({[protocol.grantEnvironment]:grant.id,[protocol.planEnvironment]:JSON.stringify(plan),[protocol.marksEnvironment]:grant.pid===pid||grant.pid===(options.ppid??process.ppid)?"on":"off"})}));
 }
 const offered=environment[protocol.handoverEnvironment];
 const ready=port===undefined||offered===undefined?undefined:readJson(offeredPath(directory,offered)) as HostGrantV1|undefined,later=ready!==undefined&&port!.later(environment,ready,request);
 if(later&&inheritedId===undefined&&hostLeastMegabytesV1(policy,request)<=ready!.reservedMegabytes)return admitHostRequestV1({...options,environment:{...environment,[protocol.grantEnvironment]:ready!.id}},body,alternate,port);
 if(request.exclusiveKey===undefined&&offered!==undefined&&!later){const claimed=await(await import("./🤝️handover/🟦️.ts")).claimHostGrantHandoverV1(custody(ledgerSchedule),options,directory,offered,request,language,now,pid);if(claimed){port?.spend(options.request,request,true);return holdHostGrantV1(options,claimed,undefined,request,directory,pid,body);}}
 const late=port?.spend(options.request,request,false)===true;
 const requester=requesterOfV1(environment),requesterGone=()=>requester!==undefined&&!alive(requester.pid,requester.startMs);
 if(requesterGone())throw hostCapacityErrorV1("abandoned",{},environment);
 if(names(directory,"queue",{retry:{signal:options.control.signal}}).length>=policy.wait.maximumWaiters
  &&readWaiters(directory,now(),policy,options.control.signal,false).length>=policy.wait.maximumWaiters)throw Error(schema.definitions.Messages.const[language].errors.queueFull);
 if(options.session!==undefined&&readWaiters(directory,now(),policy,options.control.signal,false).filter(row=>row.session===options.session!.address).length>=policy.wait.maximumWaitersPerSession)throw hostCapacityErrorV1("queueSessionFull",{limit:policy.wait.maximumWaitersPerSession},environment);
  const queuedAtMs=now(),arrivedAtMs=request.queuedSinceMs!==undefined&&request.queuedSinceMs<=queuedAtMs?Math.max(request.queuedSinceMs,queuedAtMs-protocol.queuedSinceMaximumMilliseconds):queuedAtMs,waiterPath=queuePath(directory,arrivedAtMs,request.id),inheritedToken=environment[protocol.inheritEnvironment],recorded=hostStageRequestV1(request,{descends:(options.descends??descendsFromStageV1)(pid,holderStartV1(pid).startMs),explicit:hostEnvironmentPriorityV1(environment)}),inheritedRequest:HostRequestV1=inheritedToken!==undefined&&/^[A-Za-z0-9._:-]{1,128}$/u.test(inheritedToken)?Object.freeze({...recorded,inherit:inheritedToken}):recorded,record:HostWaiterV1={request:inheritedRequest,arrivedAtMs,pid,...holderStartV1(pid),...options.session===undefined?{}:{session:options.session.address,weight:options.session.weight},...requester===undefined?{}:{requester}};
 writeJson(waiterPath,record);
 const original=request,originalAsked=record.request,hardMegabytes=policy.estimates.minimumMegabytes,reshapes=options.upgrade===undefined&&original.quiet!==true&&original.elastic!==true;
 let degradedMegabytes:number|undefined,shapeKey="";
 let noticed:HostWaitNoticeStateV1|undefined,grant:HostGrantV1|undefined,admittedHost:HostSampleV1|undefined,lastProgress=-Infinity,continuation:(()=>Promise<T>)|undefined,lastWait:HostDecisionV1["reason"]|undefined;
 let unreachableSince:number|undefined,preemptNoticeAt=-Infinity,laneSaidAt=-Infinity;
 const pausedForMe=new Set<string>();
 const endAdmissionWait=beginAdmissionWaitV1(),plain=port!==undefined&&alternate===undefined&&options.immediate!==true&&options.upgrade===undefined&&options.parentGrant===undefined&&inheritedId===undefined&&original.quiet!==true&&original.exclusiveKey===undefined&&pid===process.pid&&!later&&!late;
 let ancestry:ReadonlySet<number>|undefined,nested:ReturnType<typeof hostNestedLeaseV1>;
 const treeOf=new Map<number,readonly number[]>(),ancestryOf=options.ancestryOf??((first:number):ReadonlySet<number>=>new Set([...ancestorPidsV1(first)].filter(row=>row!==first))),treeOfPid=(pid:number):readonly number[]=>{let row=treeOf.get(pid);if(row===undefined){row=[...ancestryOf(pid)];treeOf.set(pid,row);}return row;};
 const ancestorsOf=(ledger:readonly HostGrantV1[])=>{
  const parentPid=options.ppid??(pid===process.pid?process.ppid:undefined);ancestry??=parentPid===undefined?new Set():ancestorPidsV1(parentPid);
  return ledger.filter(row=>row.id!==request.id&&(row.id===options.parentGrant||row.id===inheritedId||ancestry!.has(row.pid)));
 };
 try{
  while(!grant){
   checkResourceLeaseControl(options.control);
   if(requesterGone())throw hostCapacityErrorV1("abandoned",{},environment);
   const host=await currentSample(directory,policy,options.control,options,environment);
   if(reshapes){
    const limit=hostShapeLimitMegabytesV1(policy,host),bound=degradedMegabytes===undefined?limit:Math.min(limit,degradedMegabytes),shaped=reshapeHostRequestV1(original,bound,hardMegabytes);
    if(shaped===undefined&&degradedMegabytes===undefined){const minimum=hostLeastMegabytesV1(policy,original),floor=hostFloorMegabytesV1(policy,host);throw hostCapacityErrorV1("memoryNeverFits",{operation:request.operation,minimum,total:host.totalMegabytes,floor,capacity:limit,needed:hardMegabytes+floor},environment);}
    const key=JSON.stringify(shaped??null);
    if(shaped!==undefined&&key!==shapeKey){shapeKey=key;request=shaped;(record as {request:HostRequestV1}).request=reshapeHostRequestV1(originalAsked,bound,hardMegabytes)??originalAsked;writeJson(waiterPath,record);}
   }
   try{utimesSync(waiterPath,new Date(),new Date());}catch{}
   let progressAt:number|undefined,waitFacts:HostCapacityWaitV1|undefined;
   const held=wardenState===undefined?null:heldByWardenV1(wardenState,request,now());
   if(held!==null){
    if(options.immediate===true)throw notAdmittedAtOnceV1(request.operation,"warden",environment);
    if(now()-lastProgress>=policy.wait.progressMilliseconds){
     lastProgress=now();progressAt=lastProgress;
     const notice=hostWaitNoticeV1(noticed,{reason:"warden",blockers:held.level+":"+JSON.stringify(held.trigger??null),pastDeadline:false,nowMs:lastProgress});
     if(notice!=="none"){write(formatHostWardenHoldV1(language,request.operation,held));noticed={reason:"warden",blockers:held.level+":"+JSON.stringify(held.trigger??null),pastDeadline:false,writtenAtMs:lastProgress};}
    }
   }else if(takeLock(directory,now(),policy,pid)){
    const fence=captureHostGrantFenceV1(directory,pid),strangers:HostGrantV1[]=[];
    try{
     options.beforeAdmissionRosterRead?.();
     const at=now(),ledger=withResidentGrantTreesV1(readGrants(directory,at,policy,undefined,options.control.signal));
     const waiters=readWaiters(directory,at,policy,options.control.signal);
     for(const row of ledger)if(row.foreign!==undefined&&!announcedForeignV1.has(directory+"\u0000"+row.id)){announcedForeignV1.add(directory+"\u0000"+row.id);strangers.push(row);}
     if(!waiters.some(row=>row.request.id===request.id)){writeJson(waiterPath,record);waiters.push(record);}
     const frozen=ledger.map(row=>readPreemptMarkV1(directory,row.id)?.action==="pause"?{...row,cpu:0}:row),evaluation=await evaluateCurrentHostCapacityV1({policy,host:withUnmanagedHostV1(host,frozen),ledger:frozen,waiters,nowMs:at},options.decision??decisionPorts),found=evaluation.decisions.find(row=>row.id===request.id)!;
     const drained=Math.min(host.availableMegabytes+observedTreeTotalsV1(ledger.filter(row=>row.lentSinceMs===undefined&&row.nestedIn===undefined),row=>row.reservedMegabytes),host.totalMegabytes)-evaluation.floorMegabytes,asked=Math.min(request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes,Math.max(0,host.totalMegabytes-evaluation.floorMegabytes));
     const lone=found.verdict==="wait"&&found.reason==="memory"&&evaluation.decisions.every(row=>row.verdict==="wait")&&evaluation.decisions[0]!.id===request.id&&unsatisfiableHostRequestV1(policy,{waitedMilliseconds:at-arrivedAtMs,roomMegabytes:evaluation.headroomMegabytes,drainedMegabytes:drained,needMegabytes:asked,minimumMegabytes:request.minimumMegabytes??0,admitted:0,replaced:false,quiet:request.quiet===true,elastic:request.elastic===true,pause:softHostReasonV1(policy,host)});
     const stall=host.pressure==="critical"&&host.counters==="partial"?{kind:"none" as const}:resolveHostHoldAndWaitV1(policy,{ledger,waiters,decisions:evaluation.decisions,spareMegabytes:evaluation.headroomMegabytes,nowMs:at});
     let mine:HostDecisionV1=lone?Object.freeze({id:request.id,verdict:"admit",jobs:request.minimumJobs,reservedMegabytes:Math.min(asked,Math.floor(evaluation.headroomMegabytes)),reason:"reduced"}):found;
     if(stall.kind==="preempt"&&mine.verdict==="wait"){
      const holders=stall.holders.join(", ");
      for(const victim of stall.victims)if(!existsSync(hostPreemptPathV1(directory,victim)))writeJson(hostPreemptPathV1(directory,victim),{atMs:at,by:request.id,holders});
      if(at-preemptNoticeAt>=policy.wait.progressMilliseconds){preemptNoticeAt=at;write(formatHostCapacityV1(language,"preempting",{count:stall.holders.length,seconds:Math.round(stall.waitedMilliseconds/1000),holders,victim:stall.victims.map(id=>ledger.find(row=>row.id===id)?.label??id).join(", "),released:stall.releasedMegabytes}));}
     }
     const asking=mine.verdict==="wait"&&stall.kind!=="preempt"&&(mine.reason==="memory"||mine.reason==="load")?hostLadderClassV1(waiters.find(row=>row.request.id===request.id)?.request.priority??request.priority):undefined;
     const taken=asking===undefined||policy.wait.classPreempt===undefined?undefined:planHostClassPreemptionV1(policy.wait.classPreempt,{spareMegabytes:Math.max(0,Math.floor(evaluation.headroomMegabytes)),needMegabytes:request.minimumMegabytes??request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes,missingCores:mine.reason==="load"?request.minimumJobs*request.cpuPerJob:0,class:asking,waitedMilliseconds:at-arrivedAtMs,grants:ledger.filter(row=>row.lentSinceMs===undefined&&row.nestedIn===undefined&&row.id!==request.id).map((row):HostLadderGrantV1=>({id:row.id,class:hostLadderClassV1(row.priority??(row.operation==="command"?"batch":"interactive"))??"batch",pausable:row.pausable===true&&process.platform!=="win32",paused:readPreemptMarkV1(directory,row.id)?.action==="pause",admittedAtMs:row.admittedAtMs,chargedMegabytes:Math.floor(committedHostMegabytesV1(policy,row,at)),cpu:row.cpu}))});
     if(taken?.kind==="preempt"){
      const names=(action:"pause"|"cancel")=>taken.victims.filter(victim=>victim.action===action).map(victim=>ledger.find(row=>row.id===victim.id)?.label??victim.id);
      for(const victim of taken.victims)if(!existsSync(hostPreemptPathV1(directory,victim.id))){writeJson(hostPreemptPathV1(directory,victim.id),{atMs:at,by:request.id,holders:request.label??request.operation,action:victim.action,class:asking});if(victim.action==="pause")pausedForMe.add(victim.id);}
      if(at-preemptNoticeAt>=policy.wait.progressMilliseconds){
       preemptNoticeAt=at;
       const cancelled=names("cancel"),paused=names("pause");
       if(cancelled.length>0)write(formatHostCapacityV1(language,"preemptingClass",{class:asking!,seconds:Math.round((at-arrivedAtMs)/1000),need:request.minimumMegabytes??request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes,reason:mine.reason,victims:cancelled.join(", "),released:taken.releasedMegabytes}));
       if(paused.length>0)write(formatHostCapacityV1(language,"pausingClass",{class:asking!,seconds:Math.round((at-arrivedAtMs)/1000),cores:request.minimumJobs*request.cpuPerJob,reason:mine.reason,victims:paused.join(", "),limit:Math.round(policy.wait.classPreempt!.pauseMaximumMilliseconds/1000)}));
      }
     }
     const reach=hostPossibleMegabytesV1(policy,host,ledger.filter(row=>row.nestedIn===undefined)),least=hostHeavyWaiterV1(policy,Math.max(0,host.totalMegabytes-evaluation.floorMegabytes),{request},evaluation.reachableMegabytes)?Math.max(hostLeastMegabytesV1(policy,request),request.fixedMegabytes+request.preferredJobs*request.perJobMegabytes):hostLeastMegabytesV1(policy,request);
     unreachableSince=request.quiet===true||request.elastic===true||options.upgrade!==undefined?undefined:hostUnreachableSinceV1(unreachableSince,{leastMegabytes:least,possibleMegabytes:reach.possibleMegabytes,nowMs:at});
     if(record.unreachableSinceMs!==unreachableSince){const mutable=record as {unreachableSinceMs?:number};if(unreachableSince===undefined)delete mutable.unreachableSinceMs;else mutable.unreachableSinceMs=unreachableSince;writeJson(waiterPath,record);}
     const wanted=Math.max(hostLeastMegabytesV1(policy,original),original.fixedMegabytes+original.preferredJobs*original.perJobMegabytes);
     if(degradedMegabytes!==undefined&&reach.possibleMegabytes>=wanted)degradedMegabytes=undefined;
     if(reshapes&&mine.verdict==="wait"&&hostRequestUnreachableV1(policy,unreachableSince,at)&&reach.possibleMegabytes>=hardMegabytes&&degradedMegabytes!==reach.possibleMegabytes){degradedMegabytes=reach.possibleMegabytes;unreachableSince=undefined;write(formatHostCapacityV1(language,"unsatisfiable",{operation:request.operation,seconds:Math.round((at-arrivedAtMs)/1000),reserved:reach.possibleMegabytes,asked:wanted,available:reach.possibleMegabytes,floor:reach.floorMegabytes}));{const mutable=record as {unreachableSinceMs?:number};delete mutable.unreachableSinceMs;writeJson(waiterPath,record);}}
     else if(!reshapes&&mine.verdict==="wait"&&hostRequestUnreachableV1(policy,unreachableSince,at)){const names=formatHostWardenHoldersV1(wardenState?.()??null);throw hostCapacityErrorV1(names===""?"memoryUnreachable":"memoryUnreachableNamed",{holders:names,operation:request.operation,minimum:least,possible:reach.possibleMegabytes,floor:reach.floorMegabytes,total:host.totalMegabytes,foreign:reach.foreignMegabytes,needed:least+reach.floorMegabytes,seconds:Math.round((at-unreachableSince!)/1000)},environment);}
     if(mine.verdict==="wait"&&(mine.reason==="never"||mine.reason==="starved"||hostRequestNeverFitsV1(policy,host,request))){
      const total=host.totalMegabytes,floor=evaluation.floorMegabytes,minimum=request.minimumMegabytes??request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes;
      const held=mine.reason==="starved"&&ledger.some(row=>row.id!==request.id&&row.lentSinceMs===undefined);
      throw hostCapacityErrorV1(mine.reason!=="starved"?"memoryNeverFits":held?"memoryWaitedOut":"memoryStarved",{operation:request.operation,minimum,total,floor,capacity:Math.floor(Math.max(0,total-floor)*policy.memory.budgetBasisPoints/10000),needed:minimum+floor,spare:Math.max(0,evaluation.headroomMegabytes),seconds:Math.round((at-arrivedAtMs)/1000),...held?{holders:describeHostBlockersV1(language,hostBlockersV1(policy,ledger,waiters,evaluation,request.id,at))}:{}},environment);
     }
     nested=undefined;
     if(mine.verdict==="wait"&&(mine.reason==="memory"||mine.reason==="queue-order")&&request.exclusiveKey===undefined){
      const lender=hostNestedLeaseV1(policy,{request,ancestors:ancestorsOf(ledger),ledger});
      if(lender!==undefined){nested=lender;mine=Object.freeze({id:request.id,verdict:"admit",jobs:lender.jobs,reservedMegabytes:lender.megabytes,reason:"fits"});}
     }
     if(mine.verdict==="wait"){
      const limit=hostWaitDeadlineMillisecondsV1(policy,request.priority);
      if(at-arrivedAtMs>=limit){
       const stuck=resolveHostWaitDeadlockV1({nowMs:at,limitMilliseconds:limit,ledger,waiters:waiters.map(row=>({id:row.request.id,arrivedAtMs:row.arrivedAtMs,ancestry:treeOfPid(row.pid)}))});
       if(stuck.kind==="refuse"&&stuck.victim===request.id)throw hostCapacityErrorV1("capacityDeadlock",{operation:request.operation,seconds:Math.round(stuck.waitedMilliseconds/1000),limit:Math.round(limit/1000),holders:stuck.holders.join(", ")},environment);
      }
      const ancestors=ancestorsOf(ledger);
      if(ancestors.length>0){
       const minimum=request.minimumMegabytes??request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes,held=ancestors.filter(row=>row.lentSinceMs===undefined).reduce((sum,row)=>sum+row.reservedMegabytes,0);
       const verdict=hostAncestorDeadlockV1(policy,{totalMegabytes:host.totalMegabytes,floorMegabytes:evaluation.floorMegabytes,minimumMegabytes:minimum,ancestors:ancestors.length,ancestorMegabytes:held});
       if(verdict.deadlocked)throw hostCapacityErrorV1("ancestorHolds",{operation:request.operation,minimum,holders:ancestors.map(row=>row.label??row.operation).join(", "),held,possible:verdict.possibleMegabytes,seconds:Math.round((at-arrivedAtMs)/1000),needed:minimum},environment);
      }
      const live=ledger.filter(row=>row.id!==request.id&&row.lentSinceMs===undefined),kin=live.filter(row=>ancestors.includes(row)||row.pid===pid).length,need=hostLeastMegabytesV1(policy,request);
      if(mine.reason==="memory"&&hostAncestorOverrideV1(policy,{kin,foreignRunning:live.length-kin,waitedMilliseconds:at-arrivedAtMs,needMegabytes:need,headroomMegabytes:evaluation.headroomMegabytes,soft:softHostReasonV1(policy,host)!==undefined,quiet:request.quiet===true,elastic:request.elastic===true}))mine=Object.freeze({id:request.id,verdict:"admit",jobs:request.minimumJobs,reservedMegabytes:need,reason:"override"});
     }
     const heavy=hostHeavyWaiterV1(policy,Math.max(0,host.totalMegabytes-evaluation.floorMegabytes),{request},evaluation.reachableMegabytes);
     if(mine.verdict==="admit"&&nested===undefined&&heavy&&(mine.jobs<request.preferredJobs||mine.reservedMegabytes<request.fixedMegabytes+request.preferredJobs*request.perJobMegabytes||ledger.some(row=>row.id!==request.id&&row.heavy===true&&row.lentSinceMs===undefined)))mine=Object.freeze({id:request.id,verdict:"wait",jobs:0,reservedMegabytes:0,reason:"queue-order"});
     let laneDeferred=false;
     if(mine.verdict==="admit"&&nested===undefined&&(mine.reason==="fits"||mine.reason==="reduced")){
      const ancestorRows=new Set(ancestorsOf(ledger)),charges=hostChargeViewV1(policy,host,ledger,at);
      const lane=decideLaneAdmissionV1({operation:request.operation,priority:request.priority,...request.label===undefined?{}:{label:request.label},rows:ledger.filter(row=>!ancestorRows.has(row)).map(row=>hostLaneRowV1(row,charges)),waiters:waiters.map(row=>({request:row.request,arrivedAtMs:row.arrivedAtMs})),requestId:request.id,nowMs:at,needMegabytes:least,wantedMegabytes:mine.reservedMegabytes,budgetMegabytes:Math.floor(Math.max(0,host.totalMegabytes-evaluation.floorMegabytes)*policy.memory.budgetBasisPoints/10000),waitedMilliseconds:at-arrivedAtMs});
      if(lane.ask.runningTotal>0&&lane.decision.verdict==="wait"){
       laneDeferred=true;mine=Object.freeze({...mine,verdict:"wait",reason:"queue-order"});
       if(at-laneSaidAt>=policy.wait.progressMilliseconds){laneSaidAt=at;write("[capacity] "+describeLaneV1(language,request.operation,lane.ask,lane.decision));}
      }
     }
     if(options.immediate===true&&mine.verdict==="wait")throw notAdmittedAtOnceV1(request.operation,describeHostReasonV1(language,mine.reason as Exclude<HostDecisionV1["reason"],"fits"|"reduced"|"override"|"shrunk"|"lent"|"backfilled">),environment);
     const before=lastWait;if(mine.verdict==="wait")lastWait=mine.reason;
     if(mine.verdict==="admit"){
      if(!fence.holds())continue;
      const offeredGrant:HostGrantV1={...requireHostCapacityV1<HostGrantV1>("Grant",{id:request.id,operation:request.operation,...request.exclusiveKey===undefined?{}:{exclusiveKey:request.exclusiveKey},jobs:mine.jobs,cpu:mine.jobs*request.cpuPerJob,reservedMegabytes:mine.reservedMegabytes,admittedAtMs:at,observedMegabytes:null,...request.durationMilliseconds===undefined?{}:{durationMilliseconds:request.durationMilliseconds},pid,...holderStartV1(pid),bootAtMs:hostGrantBootAtV1(directory,at),checkout:process.cwd(),...options.session===undefined?{}:{session:options.session.address},...request.label===undefined?{}:{label:request.label},...nested===undefined?{}:{nestedIn:nested.ancestor},...request.holder===undefined||mine.reason!=="lent"?{}:{holder:request.holder},...request.rampMilliseconds===undefined?{}:{rampMilliseconds:request.rampMilliseconds},...request.rampSlot===undefined?{}:{rampSlot:request.rampSlot},...request.curveMegabytes===undefined?{}:{curveMegabytes:request.curveMegabytes},...request.unitPeakMegabytes===undefined?{}:{unitPeakMegabytes:request.unitPeakMegabytes},...request.expectedMilliseconds===undefined?{}:{expectedMilliseconds:request.expectedMilliseconds},...request.quiet===true?{quiet:true}:{},arrivedAtMs,...request.retainReservation===true?{retainReservation:true}:{},priority:request.priority==="speculative"||request.priority==="background"||request.priority==="tooling"?"batch":request.priority,...request.operation==="graph-plan"&&request.fixedMegabytes+request.preferredJobs*request.perJobMegabytes>mine.reservedMegabytes?{wantedMegabytes:request.fixedMegabytes+request.preferredJobs*request.perJobMegabytes}:{},...mine.trace===undefined?{}:{admission:hostAdmissionOfV1(mine.reason,mine.trace,host.availableMegabytes)}}),...request.pausable===true?{pausable:true}:{},...heavy?{heavy:true}:{},...request.priority==="speculative"?{priority:"speculative" as const}:{}};
      await writeGrantV1(directory,offeredGrant,{signal:options.control.signal,check:()=>{
       checkResourceLeaseControl(options.control);if(!fence.holds())throw refuseProcessV1("failed","build.host-grant-writer-lost-ledger-custody");
      }});
      grant=offeredGrant;remove(waiterPath);admittedHost=host;
      const seconds=Math.round((at-arrivedAtMs)/1000),queuedLine=hostQueueWaitedLineV1(language,request.operation,at-arrivedAtMs,policy.wait.progressMilliseconds);
      if(queuedLine!==undefined)write(queuedLine);
      if(lone)write(formatHostCapacityV1(language,"unsatisfiable",{operation:request.operation,seconds,reserved:mine.reservedMegabytes,asked,available:Math.max(0,drained),floor:evaluation.floorMegabytes}));
      else if(mine.reason==="override")write(formatHostCapacityV1(language,"override",{operation:request.operation,seconds,reason:describeHostReasonV1(language,softHostReasonV1(policy,host)??"load")}));
      else if(mine.reason==="lent")write(formatHostCapacityV1(language,"lent",{operation:request.operation,holder:ledger.find(row=>row.id===request.holder)?.label??request.holder??"",jobs:mine.jobs,reserved:mine.reservedMegabytes}));
      else if(mine.reason==="shrunk"||(mine.reason==="light-lane"&&request.minimumMegabytes!==undefined&&mine.reservedMegabytes<request.fixedMegabytes+mine.jobs*request.perJobMegabytes)){
       const stopped=before!==undefined&&before!=="memory"&&before!=="queue-order"&&before!=="never"&&before!=="starved"&&at-arrivedAtMs>=hostWaitDeadlineMillisecondsV1(policy,request.priority),values={operation:request.operation,reserved:mine.reservedMegabytes,wanted:request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes,spare:Math.max(0,evaluation.headroomMegabytes),floor:evaluation.floorMegabytes,minimum:request.minimumMegabytes??0};
       write(stopped?formatHostCapacityV1(language,"shrunkStopped",{...values,seconds:Math.round((at-arrivedAtMs)/1000),limit:Math.round(hostWaitDeadlineMillisecondsV1(policy,request.priority)/1000),reason:describeHostReasonV1(language,before as Exclude<HostDecisionV1["reason"],"fits"|"reduced"|"override"|"shrunk"|"lent"|"backfilled">)}):formatHostCapacityV1(language,"shrunk",values));
      }
      else if(mine.reason==="backfilled"&&request.durationMilliseconds===undefined&&policy.wait.backfill?.coldDelayMilliseconds!==undefined)write(formatHostCapacityV1(language,"backfilledCold",{operation:request.operation,jobs:mine.jobs,reserved:mine.reservedMegabytes,seconds:Math.round((request.priorDurationMilliseconds??policy.wait.backfill.assumedDurationMilliseconds??0)/1000),limit:Math.round(policy.wait.backfill.coldDelayMilliseconds/1000)}));
      else if(mine.reason==="backfilled")write(formatHostCapacityV1(language,"backfilled",{operation:request.operation,jobs:mine.jobs,reserved:mine.reservedMegabytes,seconds:Math.round((request.durationMilliseconds??0)/1000),spare:Math.max(0,evaluation.headroomMegabytes)}));
      else if(mine.reason==="reduced")write(formatHostCapacityV1(language,options.upgrade!==undefined&&options.upgrade.perJobMegabytes>0?"reducedGrows":"reduced",{operation:request.operation,jobs:mine.jobs,preferred:request.preferredJobs}));
      else if(nested!==undefined)write(formatHostCapacityV1(language,"nestedLease",{operation:request.operation,holder:ledger.find(row=>row.id===nested!.ancestor)?.label??nested.ancestor,reserved:mine.reservedMegabytes,granted:nested.granted,jobs:mine.jobs}));
      else write(formatHostCapacityV1(language,"admitted",{operation:request.operation,jobs:mine.jobs,reserved:mine.reservedMegabytes,available:host.availableMegabytes,floor:evaluation.floorMegabytes}));
     }else if(at-lastProgress>=policy.wait.progressMilliseconds){
      lastProgress=at;
      const limit=hostWaitDeadlineMillisecondsV1(policy,request.priority);
      const blockers=hostBlockersV1(policy,ledger,waiters,evaluation,request.id,at),past=at-arrivedAtMs>=limit,seconds=Math.round((at-arrivedAtMs)/1000);
      const line=hostWaitingLineV1(language,request,host,evaluation,ledger.length,seconds,policy,ledger,waiters,at,options.onWait===undefined?undefined:facts=>{waitFacts=facts;},laneDeferred?"occupied":mine.reason as HostCapacityWaitV1["reason"])+(past?formatHostCapacityV1(language,"pastDeadline",{limit:Math.round(limit/1000),holders:describeHostBlockersV1(language,blockers)}):"");
      const state={reason:mine.reason,blockers:blockerKeyV1(blockers),pastDeadline:past},notice=hostWaitNoticeV1(noticed,{...state,nowMs:at});
      if(notice==="full"&&!laneDeferred)write(line);
      else if(notice==="again"&&!laneDeferred)write(formatHostCapacityV1(language,"waitingAgain",{seconds,operation:request.operation,reason:describeHostReasonV1(language,mine.reason as Exclude<HostDecisionV1["reason"],"fits"|"reduced"|"override"|"shrunk"|"lent"|"backfilled">)}));
      if(notice!=="none")noticed={...state,writtenAtMs:at};
      progressAt=at;
     }
    }catch(error){
     const edit=concurrentEditOfV1(error);
     if(edit?.reason!=="busy"||![join(directory,"grants"),join(directory,"queue")].includes(edit.path))throw error;
     checkResourceLeaseControl(options.control);
    }finally{fence.release();for(const row of strangers)write(foreignGrantLineV1(language,row));}
   }
   if(grant)break;
   if(port?.leave({plain,waitedMilliseconds:now()-queuedAtMs,operation:original.operation,persistent:policy.wait.persistentOperations})===true){
    const left=port.left({version:2,directory,request:original,arrivedAtMs,...wardenState===undefined?{}:{warden:true},...options.session===undefined?{}:{session:options.session}},language,Math.round((now()-arrivedAtMs)/1000));
    write(left.line);throw left.error;
   }
   if(progressAt!==undefined){
    if(waitFacts!==undefined&&!options.control.signal.aborted)try{options.onWait?.(waitFacts);}catch{}
    await options.control.publish({resource:protocol.resource,mode:"shared",elapsedMs:progressAt-arrivedAtMs});
    checkResourceLeaseControl(options.control);
    await options.control.yieldContinuation();
    if(alternate!==undefined&&progressAt-arrivedAtMs>=policy.wait.progressMilliseconds){
     checkResourceLeaseControl(options.control);
     continuation=await alternate(options.control.signal);
     checkResourceLeaseControl(options.control);
     if(continuation!==undefined){remove(waiterPath);break;}
    }
   }
   const budget=checkResourceLeaseControl(options.control);
   try{await ledgerSchedule.delay(Math.max(1,Math.min(policy.wait.pollMilliseconds*(0.75+Math.random()*0.5),budget??Infinity)),options.control.signal);}catch(error){throw options.control.signal.aborted?options.control.signal.reason:error;}
  }
 }catch(error){remove(waiterPath);throw error;}finally{endAdmissionWait();for(const id of pausedForMe)remove(hostPreemptPathV1(directory,id));}
 return continuation===undefined?holdHostGrantV1(options,grant!,admittedHost!,request,directory,pid,body):continuation();
}

/** 🚫️ The code of the refusal of a request that asked to be admitted at once and found no room. */
export const HOST_CAPACITY_NOT_ADMITTED_CODE_V1="not-admitted-at-once";

/** 🚫️ Whether a failure is the refusal of an `immediate` request that found no room. */
export const hostCapacityNotAdmittedV1=(error:unknown):boolean=>(error as {code?:unknown}|null)?.code===HOST_CAPACITY_NOT_ADMITTED_CODE_V1;

const notAdmittedAtOnceV1=(operation:string,reason:string,environment:Readonly<Record<string,string|undefined>>):Error=>Object.assign(hostCapacityErrorV1("notAdmittedAtOnce",{operation,reason},environment),{code:HOST_CAPACITY_NOT_ADMITTED_CODE_V1});

/** 🛑️ Whether a failure is a cancellation: the wait control was aborted, the error carries the cancelled code, or it is an abort. */
const cancelledV1=(error:unknown,control:ResourceLeaseControl):boolean=>control.signal.aborted||(error as {code?:unknown;name?:unknown}|null)?.code==="cancelled"||(error as {name?:unknown}|null)?.name==="AbortError";

const custody=(schedule:HostScheduleV1,publisher?:number):HostLedgerPrimitivesV1=>Object.freeze({
 protocol,grantPath,readJson,writeGrant:writeGrantV1,writeJson,remove,alive,bootAt:hostBootAtV1,modified,delay:schedule.delay,checkResourceLeaseControl,
 takeLock:(directory,now,policy,pid)=>takeLock(directory,now,policy,publisher??pid),
 releaseLock:(directory,pid)=>releaseLock(directory,publisher??pid),
 holdsLock:(directory,pid)=>holdsLock(directory,publisher??pid),
 fence:(directory,pid)=>captureHostGrantFenceV1(directory,publisher??pid),
});

/** 🪫 Attempts a full background reservation under the same lock as queued work, and holds it until its body settles. The plan it hands on names the whole reservation as the memory of its one job (`memoryMegabytes`), as the plan of an adopted grant does: a Cargo session inside a plan of no memory starts neither its compiler broker nor the unit cache. */
export async function tryHoldHostCapacityV1<T>(options:HostCapacityPortsV1&Pick<HostCapacityOptionsV1,"directory"|"policy"|"request"|"control"|"environment"|"learn">&Readonly<{
 review?:(host:HostSampleV1,grants:readonly HostGrantV1[],at:number)=>Readonly<{host:HostSampleV1;grants:readonly HostGrantV1[]}>|HostReasonV1;
 holder?:Readonly<{startMs:number;read:()=>ProcessStartReadV1}>;
}>,body:(handle:HostCapacityHandleV1)=>Promise<T>):Promise<Readonly<{admit:true;finished:Promise<T>}>|Readonly<{admit:false;reason:HostReasonV1}>>{
 const {policy,control,request,environment,holder}=options,now=options.now??realHostScheduleV1.now,pid=options.pid??process.pid,publisher=process.pid;
 requireHostCapacityV1<HostRequestV1>("Request",request);
 if(request.priority!=="lent"||request.minimumJobs!==1||request.preferredJobs!==1||request.fixedMegabytes<1||request.perJobMegabytes!==0||request.retainReservation!==true||request.quiet===true||request.elastic===true||request.essential===true||request.holder!==undefined||request.minimumMegabytes!==undefined)throw refuseProcessV1("invalid","build.a-full-retained-background-reservation-is-required");
 checkResourceLeaseControl(control);
 if(holder===undefined?pid!==publisher:!Number.isSafeInteger(holder.startMs)||holder.startMs<=0)return {admit:false,reason:"queue-order"};
 requireDirectoryCapacityWriterV1(options.directory);
 const directory=prepare(options.directory);
 requireDirectoryCapacityWriterV1(directory);
 const sample=await currentSample(directory,policy,control,options,environment),at=now();
 checkResourceLeaseControl(control);
 if(at<sample.atMs||at-sample.atMs>policy.wait.sampleMaximumAgeMilliseconds)return {admit:false,reason:"pressure-critical"};
 if(options.warden!==undefined&&heldByWardenV1(options.warden,request,at)!==null)return {admit:false,reason:"pressure-warn"};
 if(!takeLock(directory,at,policy,publisher))return {admit:false,reason:"queue-order"};
 const fence=captureHostGrantFenceV1(directory,publisher);
 let grant:HostGrantV1;
 try{
  const grants=withResidentGrantTreesV1(readGrants(directory,at,policy,undefined,control.signal)),waiters=readWaiters(directory,at,policy,control.signal),reviewed=options.review?.(sample,grants,at)??{host:sample,grants};
  if(typeof reviewed==="string")return {admit:false,reason:reviewed};
  if(grants.some(row=>row.id===request.id)||waiters.some(row=>row.request.id===request.id))return {admit:false,reason:"queue-order"};
  const evaluation=evaluateHostCapacityV1(policy,withUnmanagedHostV1(reviewed.host,reviewed.grants),reviewed.grants,[...waiters,{request,arrivedAtMs:at,pid,...holder===undefined?holderStartV1(pid):{startMs:holder.startMs}}],at);
  const decision=evaluation.decisions.find(row=>row.id===request.id);
  if(decision?.verdict!=="admit")return {admit:false,reason:decision?.reason??"memory"};
  if(decision.reservedMegabytes<request.fixedMegabytes)return {admit:false,reason:"never"};
  checkResourceLeaseControl(control);
  if((holder!==undefined&&holder.read()!==holder.startMs)||!fence.holds())return {admit:false,reason:"queue-order"};
  grant=requireHostGrantV1({id:request.id,operation:request.operation,...request.exclusiveKey===undefined?{}:{exclusiveKey:request.exclusiveKey},jobs:decision.jobs,cpu:decision.jobs*request.cpuPerJob,reservedMegabytes:decision.reservedMegabytes,admittedAtMs:at,observedMegabytes:null,pid,...holder===undefined?holderStartV1(pid):{startMs:holder.startMs},bootAtMs:hostGrantBootAtV1(directory,at),checkout:process.cwd(),...request.label===undefined?{}:{label:request.label},retainReservation:true,priority:request.priority,...decision.trace===undefined?{}:{admission:hostAdmissionOfV1(decision.reason,decision.trace,sample.availableMegabytes)}});
  await writeGrantV1(directory,grant,{signal:control.signal,check:()=>{
   checkResourceLeaseControl(control);
   if((holder!==undefined&&holder.read()!==holder.startMs)||!fence.holds())throw refuseProcessV1("failed","build.host-grant-writer-lost-ledger-custody");
  }});
 }finally{fence.release();}
 return {admit:true,finished:holdHostGrantV1(options,grant,sample,{...request,fixedMegabytes:0,perJobMegabytes:grant.reservedMegabytes},directory,pid,body,publisher)};
}

/** 🔐️ Holds one admitted grant while its body runs: heartbeats what the process tree holds, lends the reservation while the process only waits in a queue, gives the reservation back when the body ends (or keeps it parked when the body failed in a way a restart cures and the caller says so). An adopted grant carries the plan its owner admitted. A run that marks its phases (`markHostCapacityPhaseV1`) is cut into phase segments by the readings it was observed at, and its reservation follows the `resize` port at each boundary; a grant in its `rebuild` phase counts in full and lends the unused part of it to the workers that name it for as long as a grant may live (`wait.staleMilliseconds`, not only for the learned time to peak: a graph refresh of many waves runs for hours), so the farm workers of a build always fit inside its grant and a second rebuild of that size is not admitted beside it unless it fits physically; the segments go to `learn`. A quiet grant whose tree holds more than its quiet reservation grows as if an executor had asked: work runs that no executor announced (the executors, which wait for the growth, are the planner, a graph rebuild and the birth of every Bazel action that really runs); the run goes on meanwhile and is learned as executed. */
async function holdHostGrantV1<T>(options:HostCapacityOptionsV1,held:HostGrantV1,admittedHost:HostSampleV1|undefined,request:HostRequestV1,directory:string,pid:number,body:(handle:HostCapacityHandleV1)=>Promise<T>,publisher=pid):Promise<T>{
 const policy=options.policy,now=options.now??realHostScheduleV1.now,environment=options.environment??process.env,path=grantPath(directory,held.id),adopted=admittedHost===undefined,carried=adopted?readHostCapacityPlanV1(environment):undefined;
 if(!adopted&&policy.wait.strayGrantMilliseconds!==undefined)sweepStrayHostGrantFilesV1(directory,policy.wait.strayGrantMilliseconds,now());
 const plan=adopted?carried?.id===held.id?carried:requireHostCapacityV1<HostPlanV1>("Plan",{version:1,id:held.id,jobs:held.jobs,cpu:held.cpu,memoryMegabytes:held.reservedMegabytes,fixedMegabytes:0,floorMegabytes:0}):planHostCapacityV1(policy,admittedHost!,held.quiet===true&&options.upgrade!==undefined?options.upgrade:request.minimumMegabytes!==undefined&&held.reservedMegabytes<request.fixedMegabytes+held.jobs*request.perJobMegabytes?{...request,fixedMegabytes:Math.max(0,held.reservedMegabytes-held.jobs*request.perJobMegabytes)}:request,held.quiet===true&&options.upgrade!==undefined?options.upgrade.preferredJobs:held.jobs);
 const full=options.upgrade,quiet=held.quiet===true&&full!==undefined,growable=full!==undefined&&!adopted&&full.perJobMegabytes>0,upgradeFile=hostUpgradePathV1(directory,held.id);
 const rebuildScope=options.resize===undefined&&(!(held.retainReservation===true||held.operation==="graph-plan")||held.operation==="cargo-growth")?undefined:newHostCapacityIdV1(),rebuildFolder=rebuildScope===undefined?undefined:rebuildRequestsPath(directory,held.id,rebuildScope);
 let count=0,mean=0,squares=0,growing=false,outgrown=false,settled:HostGrowthSettleV1|undefined,upgrading=false,rebuilding=false,stopped=false,attempted=-Infinity,holding=true,state:HostGrantV1=held,childless=false,checkedChildren=-Infinity,lowSince:number|undefined,bareSince:number|undefined,cpuMark:Readonly<{at:number;used:number}>|undefined,parked=false,pressured=false,peak=0,rises:(readonly [number,number])[]=[],previousObserved:number|undefined,regrowing:{abort:AbortController;from:number}|undefined,lentTotal=0,failure:unknown,failed=false,marks:(readonly [number,number,HostPhaseV1|undefined])[]=[],phase:HostPhaseV1|undefined,deferredPhase:HostPhaseV1|undefined,transitions:HostPhaseTransitionV1[]=[],markLines=0,markBytes=0;
 const startedAt=now();
 const cleanup=()=>{holding=false;try{signalTree("SIGCONT",pausedPids);}catch{}try{unlinkSync(path);}catch{}try{unlinkSync(attachedPath(directory,held.id));}catch{}try{unlinkSync(phasesPath(directory,held.id));}catch{}try{unlinkSync(statsPath(directory,held.id));}catch{}try{unlinkSync(ladderPath(directory,held.id));}catch{}try{unlinkSync(hostGrantControlPathV1(directory,held.id,"serve"));}catch{}try{unlinkSync(hostGrantControlPathV1(directory,held.id,"rebuild"));}catch{}try{unlinkSync(formatPath(directory,held.id));}catch{}try{unlinkSync(upgradeFile);}catch{}try{unlinkSync(hostPreemptPathV1(directory,held.id));}catch{}try{unlinkSync(hostNeedPathV1(directory,held.id));}catch{}if(rebuildFolder!==undefined)try{rmSync(rebuildFolder,{recursive:true,force:true});}catch{}try{const prefix=`${held.id}${protocol.waitSuffix}`;for(const name of readdirSync(join(directory,"grants")))if(name.startsWith(prefix))unlinkSync(join(directory,"grants",name));}catch{}};
 process.once("exit",cleanup);
 const publish=(next:HostGrantV1):void=>{if(holding){const {row,ladder}=splitHostGrantLadderV1(next);if(ladder===undefined)try{unlinkSync(ladderPath(directory,held.id));}catch{}else writeJson(ladderPath(directory,held.id),ladder);writeJson(path,row);}state=next;};
 if(rebuildScope!==undefined||held.rebuildScope!==undefined){const{rebuildScope:_,rebuildBookedAtMs:__,...original}=held;publish({...original,...rebuildScope===undefined?{}:{rebuildScope}});}
 const rebuildRequests=():HostRebuildRequestV1[]=>{
  if(rebuildFolder===undefined)return[];
  let files:string[];try{files=readdirSync(rebuildFolder);}catch(error){if(absentV1(error))return[];throw error;}
  return files.filter(name=>/^[A-Za-z0-9_-]{8,32}$/u.test(name)).slice(0,protocol.maximumWaitMarkers).flatMap(name=>{
   const requestPath=join(rebuildFolder,name),request=readRebuildRequest(requestPath,state);return request?.id===name&&!isHostCapacityV1("RebuildRefusal",readJson(rebuildReceiptPath(requestPath)))?[request]:[];
  }).sort((left,right)=>left.askedAtMs-right.askedAtMs||left.id.localeCompare(right.id));
 };
 const observeAll=async():Promise<Readonly<{observed:number;observedTree?:ObservedTreeV1}>|null>=>{
  const attached=readAttached(attachedPath(directory,held.id)),observe=options.observe;
  if(observe===undefined){
   const graphPlans=readGrants(directory,now(),policy,undefined,options.control.signal,false)
    .filter(grant=>grant.id!==held.id&&grant.operation==="graph-plan"&&grant.observedMegabytes!==null);
   const excluded=new Set(graphPlans.flatMap(grant=>readAttached(attachedPath(directory,grant.id))));
    const observed=await observeTreeMegabytesV1(pid,undefined,undefined,undefined,undefined,undefined,undefined,{attached,excluded});
    if(observed===null)return null;
    const {pid:owner,startMs,bootAtMs}=state;
    if(attached.length!==0||owner!==pid||startMs===undefined||startMs<=0||bootAtMs<=0)return {observed};
    const scope=createHash("sha256").update(JSON.stringify([...excluded].sort((a,b)=>a-b))).digest("hex");
    return {observed,observedTree:{pid,startMs,bootAtMs,megabytes:observed,scope}};
  }
  const own=await observe(pid);if(own===null)return null;
  let total=own;for(const worker of attached)total+=await observe(worker).catch(()=>null)??0;return {observed:total};
 };
 const activeAt=(at:number):number=>Math.max(0,at-startedAt-lentTotal-(state.lentSinceMs===undefined?0:at-state.lentSinceMs));
 const idleClocks=(observed:number,at:number):Readonly<{lowSinceMs?:number;childlessSinceMs?:number}>=>{
  const rules=policy.memory.idle;
  if(rules===undefined||state.quiet===true||state.lentSinceMs!==undefined||!(observed*10000<state.reservedMegabytes*(lowSince===undefined?rules.observedBasisPoints:rules.releaseBasisPoints??rules.observedBasisPoints))){lowSince=undefined;bareSince=undefined;return{};}
  lowSince??=at;
  const kids=(options.children??liveChildPidsV1)(pid);
  bareSince=kids!==undefined&&kids.length===0&&readAttached(attachedPath(directory,held.id)).length===0?bareSince??at:undefined;
  return{lowSinceMs:lowSince,...bareSince===undefined?{}:{childlessSinceMs:bareSince}};
 };
 let observationSequence=0,publishedObservation=0;
 const heartbeat=(tag:HostPhaseV1|undefined=phase)=>{
  if(!holding)return;
  try{const time=new Date();utimesSync(path,time,time);}catch{}
  try{const cached=(readJson(join(directory,"sample.json")) as {host?:unknown}|undefined)?.host;if(isHostCapacityV1("Host",cached)&&now()-(cached as HostSampleV1).atMs<=2*policy.wait.heartbeatMilliseconds&&hostUnderPressureV1(policy,cached as HostSampleV1))pressured=true;}catch{}
  const sequence=++observationSequence;
  void observeAll().then(sample=>{if(holding&&sample!==null&&sequence>publishedObservation){const {observed,observedTree}=sample;publishedObservation=sequence;const at=now(),window=policy.memory.elastic?.riseWindowMilliseconds??0,steepest=():number=>rises.reduce((most,[,step])=>Math.max(most,step),0),ask=growable||adopted||upgrading||growing||rebuilding||state.rebuildBookedAtMs!==undefined||regrowing!==undefined?undefined:hostRegrowMegabytesV1(policy,{...state,peakMegabytes:peak,observations:count,riseMegabytes:steepest()},observed,at);if(previousObserved!==undefined&&observed>previousObserved)rises.push([at,observed-previousObserved]);previousObserved=observed;rises=rises.filter(([when])=>at-when<=window);if(regrowing!==undefined&&observed<regrowing.from)regrowing.abort.abort();peak=Math.max(peak,observed);count++;const step=observed-mean;mean+=step/count;squares+=step*(observed-mean);marks.push([activeAt(now()),observed,tag]);if(marks.length>protocol.maximumPeakMarks)marks=marks.filter((_,index)=>index%2===0||index===marks.length-1);publish({...state,observedMegabytes:observed,...options.level===undefined||rebuilding||growing||state.rebuildBookedAtMs!==undefined||state.lentSinceMs!==undefined||state.quiet===true?{}:{reservedMegabytes:levelledHostMegabytesV1(policy,options.level.marginMegabytes,{bookedMegabytes:held.reservedMegabytes,observedMegabytes:observed,observations:count,ageMilliseconds:at-state.admittedAtMs})}});const clocks=idleClocks(observed,at),used=(options.cpuMicroseconds??(()=>{const cpu=process.cpuUsage();return cpu.user+cpu.system;}))(),busy=cpuMark===undefined||(used-cpuMark.used)*10000>=(at-cpuMark.at)*1000*(policy.memory.idle?.ownBusyBasisPoints??1000);cpuMark={at,used};if(!busy&&state.quiet!==true&&reclaimHostGrantV1(policy,{...state,observedMegabytes:observed,...clocks} as HostGrantV1,at)==="idle"){try{(options.write??(line=>process.stderr.write(line+"\n")))(formatHostCapacityV1(resolveHostCapacityLanguageV1(environment),"grantReleased",{id:held.id,operation:state.operation,reserved:state.reservedMegabytes,observed,idle:Math.round((at-(clocks.lowSinceMs??at))/1000)}));}catch{}cleanup();return;}try{writeJson(statsPath(directory,held.id),{peakMegabytes:peak,observations:count,deviationMegabytes:count>1?Math.ceil(Math.sqrt(squares/(count-1))):0,riseMegabytes:steepest(),...clocks,...observedTree===undefined?{}:{observedTree}});}catch{}if(ask!==undefined)regrow(ask,observed);if(quiet&&options.quietUpgradeRequiresRequest!==true&&state.quiet===true&&observed>state.reservedMegabytes)outgrown=true;}}).catch(()=>undefined);
 };
 const enter=(next:HostPhaseV1):void=>{
  if(next!=="rebuild"&&state.rebuildBookedAtMs!==undefined&&rebuildRequests().length>0){deferredPhase=next;return;}
  deferredPhase=undefined;
  const at=now(),active=activeAt(at),left=phase;heartbeat(phase);transitions.push({phase:next,atMilliseconds:active});phase=next;
  if(next==="rebuild"){publish({...state,phase:next});return;}
  const {rebuildBookedAtMs,...base}=state;
  let resized:ReturnType<NonNullable<HostCapacityOptionsV1["resize"]>>;try{resized=state.quiet===true?undefined:options.resize?.(next,{jobs:state.jobs,reservedMegabytes:state.reservedMegabytes,activeMilliseconds:active});}catch{resized=undefined;}
  const leaving=state.quiet!==true&&(left==="rebuild"||rebuildBookedAtMs!==undefined)&&resized===undefined?{rampMilliseconds:policy.memory.rampMilliseconds,resumedAtMs:at}:{};
  publish({...base,phase:next,...resized===undefined?{}:{reservedMegabytes:resized.reservedMegabytes,rampMilliseconds:resized.rampMilliseconds,resumedAtMs:at},...leaving});
 };
 const readPhases=():void=>{
  const file=phasesPath(directory,held.id);let size=0;try{size=statSync(file).size;}catch{return;}
  if(size===markBytes||size>protocol.maximumPhaseMarkBytes)return;
  markBytes=size;
  const rows=readFileSync(file,"utf8").split("\n").filter(row=>row!=="");
  for(const row of rows.slice(markLines)){
   markLines++;const next=row.split(" ")[0] as HostPhaseV1;
   if((HOST_PHASES_V1 as readonly string[]).includes(next)&&(next!==phase||next!=="rebuild"&&state.rebuildBookedAtMs!==undefined)&&transitions.length<protocol.maximumPhaseTransitions)enter(next);
  }
 };
 const schedule=options.schedule??realHostScheduleV1;
 const first=schedule.after(()=>heartbeat(),Math.min(limits.heartbeatFirstMilliseconds,policy.wait.heartbeatMilliseconds)),timer=schedule.every(()=>heartbeat(),policy.wait.heartbeatMilliseconds);
 const watch=adopted?undefined:options.orphan??currentHostOrphanWatchV1(),orphaned=watch?schedule.every(()=>{if(holding&&!stopped&&watch.lost())watch.stop();},policy.wait.heartbeatMilliseconds):undefined;
 const preemption=new AbortController(),preemptFile=hostPreemptPathV1(directory,held.id);let preemptedAtMs:number|undefined,preemptStage=0,rebuildAsked=false,pausedAtMs:number|undefined,pausedPids:readonly number[]=[];
 const classLine=(name:"pausedClass"|"resumedClass"|"preemptedClass"|"preempted",values:Readonly<Record<string,string|number>>):void=>{try{(options.write??(line=>process.stderr.write(line+"\n")))(formatHostCapacityV1(resolveHostCapacityLanguageV1(environment),name,values));}catch{}};
 const signalTree=(signal:"SIGSTOP"|"SIGCONT",pids:readonly number[]):void=>{
  const send=options.guard?.send;
  for(const child of pids)try{sendRecordedSignalV1(child,signal,"Host capacity class preemption",undefined,send===undefined?undefined:pid=>send(pid,signal));}catch{}
 };
 const preemptWatcher=adopted?undefined:schedule.every(()=>{
  if(!holding||stopped)return;
  const at=now();
  if(existsSync(hostGrantControlPathV1(directory,held.id,"serve"))){try{unlinkSync(hostGrantControlPathV1(directory,held.id,"serve"));}catch{}void serveInPlace().catch(()=>false);}
  if(existsSync(hostGrantControlPathV1(directory,held.id,"rebuild"))&&!rebuildAsked){rebuildAsked=true;void rebuildInPlace(options.control.signal).catch(()=>false).finally(()=>{rebuildAsked=false;try{unlinkSync(hostGrantControlPathV1(directory,held.id,"rebuild"));}catch{}});}
  if(pausedAtMs!==undefined){
   const verdict=resumeHostClassPauseV1(policy.wait.classPreempt!,{pausedMilliseconds:at-pausedAtMs,served:readPreemptMarkV1(directory,held.id)?.action!=="pause"});
   if(!verdict.resume)return;
   signalTree("SIGCONT",pausedPids);try{unlinkSync(preemptFile);}catch{}
   classLine("resumedClass",{operation:held.label??held.operation,seconds:Math.round((at-pausedAtMs)/1000),reason:resolveHostCapacityLanguageV1(environment)==="de"?verdict.reason==="served"?"die wartende Anfrage lief":"die Pausengrenze ist erreicht":verdict.reason==="served"?"the waiting request ran":"the pause limit was reached"});
   pausedAtMs=undefined;pausedPids=[];return;
  }
  if(preemptedAtMs===undefined){
   if(!existsSync(preemptFile))return;
   const marked=readPreemptMarkV1(directory,held.id);
   if(marked?.action==="pause"&&state.pausable===true&&policy.wait.classPreempt!==undefined&&process.platform!=="win32"){
    const children=treeTable(at),found:number[]=[],queue=[pid];
    for(let next=queue.shift();next!==undefined;next=queue.shift())for(const child of children?.get(next)??[])if(!found.includes(child)){found.push(child);queue.push(child);}
    if(found.length>0){
     signalTree("SIGSTOP",found);pausedPids=found;pausedAtMs=at;
     classLine("pausedClass",{operation:held.label??held.operation,seconds:Math.round((at-held.admittedAtMs)/1000),class:marked.class??"interactive",by:marked.holders??held.label??held.operation,limit:Math.round(policy.wait.classPreempt.pauseMaximumMilliseconds/1000)});
     return;
    }
   }
   preemptedAtMs=at;
   if(marked?.class!==undefined)classLine("preemptedClass",{operation:held.label??held.operation,seconds:Math.round((at-held.admittedAtMs)/1000),class:marked.class,by:marked.holders??held.label??held.operation,grace:Math.round((protocol.preemptGraceMilliseconds as number)/1000)});
   else classLine("preempted",{operation:held.label??held.operation,seconds:Math.round((at-held.admittedAtMs)/1000),holders:typeof marked?.holders==="string"?marked.holders:held.label??held.operation});
   preemption.abort(hostCapacityErrorV1("capacityPreempted",{operation:held.label??held.operation},environment));return;
  }
  if(preemptStage===0&&at-preemptedAtMs>=protocol.preemptGraceMilliseconds){preemptStage=1;void import("../../../🪓️termination/🟦️.ts").then(module=>{for(const row of module.readProcessTableV1()??[])if(row.parent===pid)void module.terminateOwnedProcessTreeGracefullyV1(row.pid);}).catch(()=>undefined);}
  else if(preemptStage===1&&at-preemptedAtMs>=2*protocol.preemptGraceMilliseconds){preemptStage=2;(options.orphan??currentHostOrphanWatchV1()).stop();}
 },policy.wait.pollMilliseconds);
 let tableAt=-Infinity,tableRows:ReturnType<typeof processChildrenTableV1>;const treeTable=(at:number)=>{if(at-tableAt>=policy.wait.heartbeatMilliseconds||at<tableAt){tableAt=at;tableRows=(options.tree??processChildrenTableV1)(pid);}return tableRows;};
 const lender=schedule.every(()=>{
  try{
   readPhases();
   const at=now(),own=(options.waited??scriptProcessWaitEpisodeV1)(at),lent=state.lentSinceMs!==undefined,retained=retainsHostReservationV1(state);
   const marked=(options.markers??readHostCapacityWaitMarkersV1)(directory,held.id),treeSince=marked.size?hostTreeWaitsV1(treeTable(at),pid,marked):0;
   if(own===0&&treeSince===0)checkedChildren=-Infinity;
   const verdict=hostHolderLendActionV1({lent,retained,own,treeSince,at,sinceMs:at-(state.resumedAtMs??state.admittedAtMs),lendAfterMs:policy.wait.lendAfterMilliseconds,rebuildBooked:state.rebuildBookedAtMs!==undefined},()=>{
    if(at-checkedChildren>=policy.wait.heartbeatMilliseconds){checkedChildren=at;childless=((options.children??liveChildPidsV1)(pid)?.length??1)===0;}
    return childless;
   });
   if(verdict==="lend")publish({...state,lentSinceMs:at});
   else if(verdict==="resume"){const{lentSinceMs:since,...rest}=state;lentTotal+=at-since!;publish({...rest,resumedAtMs:at});}
  }catch{}
 },policy.wait.pollMilliseconds);
 const watcher=quiet?schedule.every(()=>{
  if(state.quiet!==true||upgrading||stopped||!outgrown&&!existsSync(upgradeFile)||now()-attempted<policy.wait.pollMilliseconds)return;
  attempted=now();upgrading=true;
  if(state.lentSinceMs!==undefined){const{lentSinceMs:since,...rest}=state;lentTotal+=attempted-since;publish({...rest,resumedAtMs:attempted});}
  void import("../🔼️upgrade/🟦️.ts").then(module=>module.upgradeHostGrantV1({ledger:Object.freeze({...custody(schedule),readGrants,readWaiters,queuePath,sample:()=>currentSample(directory,policy,options.control,options,environment)}),directory,policy,request:Object.freeze({...full!,minimumJobs:full!.preferredJobs}),control:options.control,state:()=>state,publish,requested:()=>outgrown||existsSync(upgradeFile),stopped:()=>stopped||!holding,now,pid,language:resolveHostCapacityLanguageV1(environment),write:options.write??(line=>process.stderr.write(line+"\n")),...options.onWait===undefined?{}:{onWait:options.onWait},...options.session===undefined?{}:{session:options.session}})).catch(()=>undefined).finally(()=>{upgrading=false;});
 },protocol.upgradePollMilliseconds):undefined;
 const grower=growable?schedule.every(()=>{
  if(growing||upgrading||rebuilding||stopped||!holding||state.quiet===true||state.lentSinceMs!==undefined||state.jobs>=full!.preferredJobs)return;
  growing=true;
  void import("../🔼️upgrade/🟦️.ts").then(module=>module.growHostGrantV1({ledger:Object.freeze({...custody(schedule),readGrants,readWaiters,queuePath,sample:()=>currentSample(directory,policy,options.control,options,environment)}),directory,policy,full:full!,state:()=>state,publish,now,pid,language:resolveHostCapacityLanguageV1(environment),write:options.write??(line=>process.stderr.write(line+"\n")),settled:()=>settled,settle:next=>{settled=next;}})).catch(()=>undefined).finally(()=>{growing=false;});
 },policy.wait.heartbeatMilliseconds):undefined;
 const rebuildWatcher=rebuildFolder===undefined?undefined:schedule.every(()=>{
  if(rebuilding||growing||upgrading||regrowing!==undefined||stopped||!holding||state.quiet===true)return;
  try{
   readPhases();const pending=rebuildRequests(),ask=pending[0];
   if(state.rebuildBookedAtMs!==undefined){
    if(ask===undefined){enter(deferredPhase??(phase==="execution"?phase:"plan"));return;}
    for(const request of pending){const receipt=rebuildReceiptPath(join(rebuildFolder,request.id));if(!existsSync(receipt))writeJson(receipt,request);}
    return;
   }
   if(ask===undefined)return;
   let resized:ReturnType<NonNullable<HostCapacityOptionsV1["resize"]>>;try{resized=options.resize?.("rebuild",{jobs:state.jobs,reservedMegabytes:state.reservedMegabytes,activeMilliseconds:activeAt(now())});}catch{resized=undefined;}
   const requested=():boolean=>readRebuildRequest(join(rebuildFolder,ask.id),state)?.id===ask.id;
   const quote=Object.freeze({...request,id:state.id,minimumJobs:state.jobs,preferredJobs:state.jobs,fixedMegabytes:Math.max(state.reservedMegabytes,options.level===undefined?0:held.reservedMegabytes,resized?.reservedMegabytes??0),perJobMegabytes:0,...resized?.minimumMegabytes===undefined?{}:{minimumMegabytes:resized.minimumMegabytes},cpuPerJob:Math.max(1,Math.ceil(state.cpu/state.jobs)),rampMilliseconds:Math.max(resized?.rampMilliseconds??state.rampMilliseconds??policy.memory.rampMilliseconds,policy.wait.staleMilliseconds),rampSlot:state.rampSlot??false});
   rebuilding=true;
   void import("../🔼️upgrade/🟦️.ts").then(module=>module.upgradeHostGrantV1({ledger:Object.freeze({...custody(schedule),readGrants,readWaiters,queuePath,sample:()=>currentSample(directory,policy,options.control,options,environment)}),directory,policy,request:quote,control:options.control,state:()=>state,publish:next=>{if(state.lentSinceMs!==undefined)lentTotal+=now()-state.lentSinceMs;publish(next);},requested,stopped:()=>stopped||!holding,now,pid,language:resolveHostCapacityLanguageV1(environment),write:options.write??(line=>process.stderr.write(line+"\n")),rebuildAskedAtMs:ask.askedAtMs,...options.session===undefined?{}:{session:options.session}})).then(result=>{
    if(typeof result!=="string"&&!stopped&&holding&&requested())writeJson(rebuildReceiptPath(join(rebuildFolder,ask.id)),requireHostCapacityV1<HostRebuildRefusalV1>("RebuildRefusal",{request:ask,...result}));
   }).catch(()=>undefined).finally(()=>{rebuilding=false;});
  }catch{}
 },protocol.upgradePollMilliseconds);
 
 let growsBefore:Promise<unknown>=Promise.resolve();
 const placeInPlace=async(total:number,least:number,signal:AbortSignal,queuedSinceMs?:number):Promise<void>=>{
  const control:ResourceLeaseControl=Object.freeze({...options.control,signal});
  const quote=Object.freeze({...request,id:state.id,minimumJobs:state.jobs,preferredJobs:state.jobs,fixedMegabytes:total,perJobMegabytes:0,minimumMegabytes:least,cpuPerJob:Math.max(1,Math.ceil(state.cpu/state.jobs)),rampMilliseconds:state.rampMilliseconds??policy.memory.rampMilliseconds,rampSlot:state.rampSlot??false,...queuedSinceMs===undefined?{}:{queuedSinceMs:Math.floor(queuedSinceMs)}});
  upgrading=true;
  try{
   await (await import("../🔼️upgrade/🟦️.ts")).upgradeHostGrantV1({ledger:Object.freeze({...custody(schedule,publisher),readGrants,readWaiters,queuePath,sample:()=>currentSample(directory,policy,control,options,environment)}),directory,policy,request:quote,control,state:()=>state,publish,requested:()=>!signal.aborted,stopped:()=>stopped||!holding,now,pid,language:resolveHostCapacityLanguageV1(environment),write:options.write??(line=>process.stderr.write(line+"\n")),...options.session===undefined?{}:{session:options.session}});
  }finally{upgrading=false;}
  signal.throwIfAborted();
 };
 const growInPlace:HostGrantGrowV1=ask=>{
  const run=async():Promise<number>=>{
   const extra=Math.max(0,Math.ceil(ask.megabytes));
   if(!holding||stopped||state.quiet===true||!(extra>0))return 0;
   const before=state.reservedMegabytes,least=Math.min(extra,Math.max(1,Math.ceil(ask.minimumMegabytes??extra)));
    const growing=new AbortController(),releases=[followAbort(growing,options.control.signal),followAbort(growing,ask.signal)];
    try{await placeInPlace(before+extra,before+least,growing.signal,ask.queuedSinceMs);}finally{for(const release of releases)release();}
   return Math.max(0,state.reservedMegabytes-before);
  };
  const next=growsBefore.then(run,run);growsBefore=next.catch(()=>undefined);return next;
 };
 const regrow=(total:number,from:number):void=>{
  const abort=new AbortController();regrowing={abort,from};
  const run=async():Promise<void>=>{if(!holding||stopped||state.quiet===true||state.lentSinceMs!==undefined)return;const release=followAbort(abort,options.control.signal);try{await placeInPlace(total,total,abort.signal);}finally{release();}};
  const next=growsBefore.then(run,run);growsBefore=next.catch(()=>undefined);void next.catch(()=>undefined).finally(()=>{regrowing=undefined;});
 };
 const shrinkInPlace:HostGrantShrinkV1=target=>{
  const run=async():Promise<number>=>{
   const kept=Math.max(1,Math.ceil(target));
   if(!holding||stopped||state.quiet===true||state.lentSinceMs!==undefined||!(kept<state.reservedMegabytes))return 0;
   const before=state.reservedMegabytes;
   publish({...state,reservedMegabytes:kept});
   return before-kept;
  };
  const next=growsBefore.then(run,run);growsBefore=next.catch(()=>undefined);return next;
 };
 const serveInPlace:HostGrantServeV1=()=>{
  const run=async():Promise<boolean>=>{
   if(!holding||stopped||!hostGrantMayServeV1(state))return false;
   publish({...state,servingSinceMs:now()});return true;
  };
  const next=growsBefore.then(run,run);growsBefore=next.catch(()=>undefined);return next;
 };
 const rebuildInPlace:HostGrantRebuildV1=signal=>{
  const run=async():Promise<boolean>=>{
   if(!holding||stopped||state.servingSinceMs===undefined)return false;
   const abort=new AbortController(),release=followAbort(abort,signal??options.control.signal);
   try{await placeInPlace(state.reservedMegabytes,state.reservedMegabytes,abort.signal);}finally{release();}
   if(!holding||stopped||state.servingSinceMs===undefined)return false;
   const {servingSinceMs:_,...rest}=state;publish(rest);return true;
  };
  const next=growsBefore.then(run,run);growsBefore=next.catch(()=>undefined);return next;
 };
 try{
  return await body(Object.freeze({grow:growInPlace,shrink:shrinkInPlace,serve:serveInPlace,rebuild:rebuildInPlace,id:held.id,jobs:quiet||growable?full!.preferredJobs:held.jobs,cpu:quiet||growable?full!.preferredJobs*full!.cpuPerJob:held.cpu,reservedMegabytes:held.reservedMegabytes,plan,inherited:false,adopted,bypassed:false,environment:Object.freeze({[protocol.grantEnvironment]:held.id,[protocol.planEnvironment]:JSON.stringify(plan),[protocol.marksEnvironment]:"on"}),preempted:preemption.signal}));
 }catch(error){
  failed=true;failure=error;
  try{parked=options.park!==undefined&&state.quiet!==true&&await options.park(error);}catch{parked=false;}
  throw error;
 }finally{
  stopped=true;first();timer();lender();watcher?.();grower?.();rebuildWatcher?.();orphaned?.();preemptWatcher?.();process.removeListener("exit",cleanup);
  if(options.learn&&!adopted&&!parked&&peak>0){const ended=now(),needed=readNeed(hostNeedPathV1(directory,held.id)),active=activeAt(ended),near=marks.find(([,megabytes])=>megabytes*10000>=peak*protocol.peakNearBasisPoints);readPhases();const phases=hostPhaseSegmentsV1(marks,transitions,active);try{await options.learn(Object.freeze({jobs:quiet&&state.quiet===true?full!.preferredJobs:state.jobs,peakMegabytes:peak,activeMilliseconds:active,peakAtMilliseconds:Math.min(near?.[0]??active,active),endedAtMs:ended,...phases.length===0?{}:{phases},...pressured?{pressured:true}:{},...needed===undefined?{}:{needMegabytes:needed},...full===undefined?{}:{executed:state.upgradedAtMs!==undefined||outgrown||existsSync(upgradeFile)},status:!failed?"ok" as const:cancelledV1(failure,options.control)?"cancelled" as const:"failed" as const}));}catch{}}
  if(parked)try{await(await import("./🤝️handover/🟦️.ts")).parkHostGrantV1(custody(schedule),{options,path,state,plan,pid,now,cleanup,language:resolveHostCapacityLanguageV1(environment)});holding=false;}catch{cleanup();}else cleanup();
 }
}

