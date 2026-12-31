import {rmSync,existsSync,mkdirSync,readdirSync,readFileSync,renameSync,statSync,writeFileSync} from "node:fs";
import {dirname,isAbsolute,join} from "node:path";
import {randomBytes} from "node:crypto";
import {availableParallelism,loadavg} from "node:os";
import {evaluateHostCapacityV1,type HostCapacityPolicyV1,type HostReasonV1,type HostRequestV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {currentHostProbeV1,readHostSampleV1,type HostProbeV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
import {claimHeldV1,processAliveV1} from "../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock/🟦️.ts";
import {readRemoteExecutionPolicyV1,remoteExecutionPlatformMatchesV1,type RemoteExecutionLinkedFinalV1} from "../../🟦️.ts";
import {unitPeakKeyV1} from "../🪪️profile/🟦️.ts";
import {OFFLOAD_POLICY_V1,offloadExpenseV1,offloadFamilyCrateV1,offloadFamilyMillisecondsV1,offloadFamilyPeakMegabytesV1,offloadLearnPeakMegabytesV1,offloadCostRecordV1,offloadStatusMillisecondsV1,type OffloadRunMeasureV1,offloadModeV1,offloadPeakMegabytesV1,offloadUnitPeakMegabytesV1,type OffloadExpenseV1} from "../📐️policy/🟦️.ts";
import {parseProcessIdentityV1,processIdentityForPidV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {followAbort,sleepUnlessAborted,withDeadline} from "../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

const limits=OFFLOAD_POLICY_V1.limits;
/** 🚦️ The machine's own answer to "may one more compiler unit start here now": the host capacity decision, and `warden` while the host warden stands at `guard` or `danger` (the compiler broker holds every unit it did not grant at those levels, so a unit started here would only queue). */
export type OffloadAdmissionV1=Readonly<{verdict:"admit"|"wait";reason:HostReasonV1|"warden";atMs:number}>;
/** 🔌️ The seam of the host-capacity decision: tests hand in a probe that reports a pressured machine or a policy, production uses the machine and the authored policy. */
export type OffloadAdmissionPortsV1=Readonly<{probe?:HostProbeV1;policy?:HostCapacityPolicyV1;now?:()=>number;signal?:AbortSignal;doorRefused?:boolean;peakMegabytes?:number;fleet?:Readonly<{fetch?:typeof fetch;timeoutMilliseconds?:number;observeOnly?:boolean}>;warden?:()=>"calm"|"guard"|"danger"|undefined}>;

/** 🚦️ Asks the single admission decision of the host (`evaluateHostCapacityV1`) about one more unit: a sample of the machine, an empty ledger (what is committed by other builds already shows in the sample's free memory, swap, pressure and load) and one waiting request for one job of the unit's size. `wait` means the unit would queue here. */
export async function localUnitAdmissionV1(ports:OffloadAdmissionPortsV1={}):Promise<OffloadAdmissionV1>{
 const now=(ports.now??Date.now)(),policy=ports.policy??(await import("../../../🌡️host-capacity/🎛️control/🟦️.ts")).BUILD_HOST_CAPACITY_POLICY_V1;
 const signal=ports.signal,probe=ports.probe??currentHostProbeV1(signal);
 signal?.throwIfAborted();
 const sampling=new AbortController(),releases=signal===undefined||probe.signal===signal||probe.signal===undefined?[]:[followAbort(sampling,probe.signal),followAbort(sampling,signal)];
  let record:Awaited<ReturnType<typeof readHostSampleV1>>;
  try{record=await readHostSampleV1(policy,signal===undefined||probe.signal===signal?probe:{...probe,signal:probe.signal===undefined?signal:sampling.signal},undefined,()=>now);}finally{for(const release of releases)release();}
  const host:HostSampleV1=record.host;
 signal?.throwIfAborted();
 const request:HostRequestV1={id:"offload-"+process.pid,operation:"rustc",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:0,perJobMegabytes:limits.unitMegabytes,cpuPerJob:1};
 const level=ports.warden!==undefined?ports.warden():(await import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts")).readHostWardenStateV1(undefined,now)?.level;
 if(level==="guard"||level==="danger")return Object.freeze({verdict:"wait" as const,reason:"warden" as const,atMs:now});
 const decision=evaluateHostCapacityV1(policy,host,[],[{request,arrivedAtMs:now,pid:process.pid,startMs:processIdentityForPidV1(process.pid).startMs}],now).decisions[0]!;
 return Object.freeze({verdict:decision.verdict,reason:decision.reason,atMs:now});
}

const memoPath=(root:string,name:string)=>join(root,"offload-"+name+".json");
/** 📝️ Reads a short-lived verdict shared by every compiler call of the machine, so a build of hundreds of units samples the host and asks the fleet about once per memo window. */
export function readOffloadMemoV1<T extends {atMs:number}>(root:string,name:string,now:number,windowMilliseconds:number):T|undefined{
 try{const value=JSON.parse(readFileSync(memoPath(root,name),"utf8")) as T;return now-value.atMs<windowMilliseconds&&now>=value.atMs?value:undefined;}catch{return undefined;}
}
/** 🧷️ Why a directory cannot hold offload memos: `relative` (it would resolve against whatever the working directory is) or `checkout` (it is a source checkout, marked by `.git` or `.cargo/config.toml`, where a memo rewritten every few minutes counts as a source change). `undefined` for a cache directory.
 * @see ../🧪️tests/🧷️memo-root/🔣️.json */
export function offloadMemoRootRefusalV1(root:string):"relative"|"checkout"|undefined{
 if(!isAbsolute(root))return "relative";
 return existsSync(join(root,".git"))||existsSync(join(root,".cargo","config.toml"))?"checkout":undefined;
}
/** 🖊️ Writes the shared verdict atomically; a failure only costs the next caller one more question. A root that is no cache directory is a programming error and throws, so a caller never litters the source tree. */
export function writeOffloadMemoV1<T extends {atMs:number}>(root:string,name:string,value:T):void{
 const refusal=offloadMemoRootRefusalV1(root);if(refusal!==undefined)throw refuseBuildV1("failed","remote-execution.offload-memo-root-is-no-cache-directory",{detail:JSON.stringify(root),refusal:String(refusal)});
 try{mkdirSync(root,{recursive:true});const path=memoPath(root,name),temporary=path+"."+randomBytes(3).toString("hex");writeFileSync(temporary,JSON.stringify(value));renameSync(temporary,path);}catch{}
}
/** 🚦️ The host's verdict, shared within the memo window. */
export async function sharedUnitAdmissionV1(root:string,ports:OffloadAdmissionPortsV1={}):Promise<OffloadAdmissionV1>{
 const now=(ports.now??Date.now)(),memo=readOffloadMemoV1<OffloadAdmissionV1>(root,"admission",now,limits.admissionMemoMilliseconds);
 if(memo)return memo;
 const fresh=await localUnitAdmissionV1(ports);writeOffloadMemoV1(root,"admission",fresh);return fresh;
}

/** ⏳️ How long a unit would queue for a compile slot of this machine, from the slot files of the unit cache without joining the queue: `0` while a slot is free, else the age of the oldest live waiter (at least 1). A unit with no slot limit never queues. */
export function slotQueueMillisecondsV1(root:string,slots:number,now:number=Date.now()):number{
 if(slots<1)return 0;
 const layout=UNIT_CACHE_POLICY_V1.layout;let free=false;
 for(let index=0;index<slots;index++)if(!claimHeldV1(join(root,layout.slots),String(index))){free=true;break;}
 if(free)return 0;
 let oldest=0;
 try{
  for(const name of readdirSync(join(root,layout.tickets)).sort()){
   const match=/^(\d{15})-[0-9a-f]+-(\d+)$/u.exec(name),holder=match?parseProcessIdentityV1((()=>{try{return JSON.parse(readFileSync(join(root,layout.tickets,name),"utf8"));}catch{return undefined;}})()):undefined;
   if(match&&holder!==undefined&&processAliveV1(holder)){oldest=Math.max(0,now-Number(match[1]));break;}
  }
 }catch{}
 return Math.max(1,oldest);
}

/** 🌡️ How many other machines could take a unit of this machine right now, asked of the scheduler itself (`/v1/fleet/idle?origin=`: signed like every fleet call, one request with a time limit): the answer is the counting the scheduler runs when a unit is submitted (platform key with toolchain and target, action format, headroom, slots, refusal cool-down, never the requester) over its live table at that moment, so the door and the submission cannot disagree about a table; only time can move between the two. `0` when no scheduler is published, it does not answer in time or nobody qualifies; never throws. */
export async function fleetHeadroomV1(environment:Readonly<Record<string,string|undefined>>,ports:OffloadAdmissionPortsV1={}):Promise<number>{
 const answer=await fleetIdleAnswerV1(environment,ports);
 return Number.isInteger(answer?.candidates)&&answer!.candidates!>0?answer!.candidates!:0;
}

/** 🛰️ How many action slots other machines of the same platform and toolchain have free right now, the width a build sizes its jobs to (`planFleetJobsV1`): the `slots` of the scheduler's idle answer (counted at `peakMegabytes` when the caller sizes the unit it asks for: a wasm final), else its candidate count for a scheduler that does not count slots yet; `null` when offloading is off, no scheduler is published or it does not answer in time, so the build stays at its local grant. Never throws. */
export async function fleetIdleSlotsV1(environment:Readonly<Record<string,string|undefined>>,ports:OffloadAdmissionPortsV1={}):Promise<number|null>{
 if(offloadModeV1(environment)==="never")return null;
 const answer=await fleetIdleAnswerV1(environment,ports);
 if(answer===undefined)return null;
 const value=Number.isInteger(answer.slots)?answer.slots:answer.candidates;
 return Number.isInteger(value)&&value!>=0?value!:null;
}

/** 🌡️ The idle slot count of the fleet (`ask`, e.g. `fleetIdleSlotsV1`) shared by every compiler call of the machine for `fleetIdleMemoMilliseconds`, so naming the fleet state of every local-slot refusal costs the scheduler about one question per window; an unknown answer (`null`) is never remembered, but the last answered count stands in for it for `fleetIdleStaleMilliseconds` (a scheduler that answers late under the load of a build must not make an idle fleet look busy to every unit). */
export async function fleetIdleMemoV1(root:string,now:number,ask:()=>Promise<number|null>):Promise<number|null>{
 const memo=readOffloadMemoV1<{atMs:number;slots:number}>(root,"fleet-idle",now,limits.fleetIdleMemoMilliseconds);
 if(memo!==undefined)return memo.slots;
 const slots=await ask();
 if(slots!==null){writeOffloadMemoV1(root,"fleet-idle",{atMs:now,slots});return slots;}
 return readOffloadMemoV1<{atMs:number;slots:number}>(root,"fleet-idle",now,limits.fleetIdleStaleMilliseconds)?.slots??null;
}

/** 📡️ One signed GET of the scheduler this machine's fleet names (`/v1/fleet/idle`, `/status`), with the idle question's time limit; the decoded body, `undefined` when no scheduler is published, it does not answer in time or refuses. Never throws. */
async function fleetSchedulerGetV1<T>(environment:Readonly<Record<string,string|undefined>>,ports:OffloadAdmissionPortsV1,route:(origin:string)=>string,decode:(response:Response)=>Promise<T>=response=>response.json() as Promise<T>):Promise<T|undefined>{
 try{
  const fleet=await import("../../../🌐️remote-cache/🛰️fleet/🟦️.ts"),{resolveRemoteExecutionEndpointV1,resolveRemoteExecutionSchedulerV1}=await import("../../🧭️endpoint/🟦️.ts"),{remoteExecutionOriginV1}=await import("../../🌡️load/🟦️.ts");
  const root=environment.SEMIO_WORKSPACE_ROOT??(environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT||undefined)??fleet.fleetCacheRootV1(environment)??workspaceRootFromV1(process.cwd());
  const published=resolveRemoteExecutionEndpointV1({environment,...root===undefined?{}:{root}})?.endpoint;
  if(!published)return undefined;
  const scheduler=await resolveRemoteExecutionSchedulerV1({environment,...root===undefined?{}:{root}},published);
  if(scheduler===undefined)return undefined;
  if(ports.fleet?.observeOnly&&root===undefined&&ports.fleet.fetch===undefined)return undefined;
  const call=ports.fleet?.fetch??(root===undefined?fetch:fleet.remoteCacheFetchV1({...environment,SEMIO_WORKSPACE_ROOT:root},{root,audience:"execution",roleOf:()=>"submit",shortLived:true,...ports.fleet?.observeOnly?{observeOnly:true}:{}})),own=root===undefined?"":remoteExecutionOriginV1(root,environment);
  return await withDeadline(ports.fleet?.timeoutMilliseconds??offloadStatusMillisecondsV1(loadavg()[0]!/Math.max(1,availableParallelism())),ports.signal,async bounded=>{const response=await call(scheduler.url.replace(/\/+$/u,"")+route(own),{signal:bounded});
  if(!response.ok){await response.body?.cancel();return undefined;}
  return await decode(response);});
 }catch{return undefined;}
}

/** 📡️ The scheduler's own idle counting for this machine (`/v1/fleet/idle?origin=`, signed, one request with a time limit); `undefined` when none is published, it does not answer in time or refuses. Never throws. */
async function fleetIdleAnswerV1(environment:Readonly<Record<string,string|undefined>>,ports:OffloadAdmissionPortsV1,link?:RemoteExecutionLinkedFinalV1):Promise<{candidates?:number;slots?:number;compatible?:number;link?:RemoteExecutionLinkedFinalV1}|undefined>{
 return fleetSchedulerGetV1(environment,ports,own=>{
  const query=new URLSearchParams({origin:own});
  if(ports.peakMegabytes!==undefined&&ports.peakMegabytes>0)query.set("peak",String(Math.ceil(ports.peakMegabytes)));
  if(link){query.set("target",link.target);query.set("linker",link.linker);}
  return "/v1/fleet/idle?"+query;
 });
}

/** 📊️ How the scheduler's queue stands (`/status`, signed): the actions waiting, the origins that run actions now (never this machine) and the median of the last queue waits in seconds; `undefined` when no scheduler answers. Never throws. */
export async function fleetQueueV1(environment:Readonly<Record<string,string|undefined>>,ports:OffloadAdmissionPortsV1={}):Promise<Readonly<{queued?:number;holders:readonly string[];typicalSeconds?:number}>|undefined>{
 let own="";
 const body=await fleetSchedulerGetV1<{queued?:number;workers?:readonly Record<string,unknown>[];counters?:Record<string,number>}>(environment,ports,origin=>{own=origin;return"/status";});
 if(body===undefined)return undefined;
 const holders=(body.workers??[]).flatMap(row=>typeof row.origin==="string"&&row.origin!==own&&Number(row.running)>0?[row.origin]:[]).slice(0,4),median=body.counters?.queueWaitP50Milliseconds;
 return Object.freeze({holders,...Number.isFinite(body.queued)?{queued:Number(body.queued)}:{},...typeof median==="number"&&Number.isFinite(median)?{typicalSeconds:Math.round(median/1000)}:{}});
}

/** ⏳️ The scheduler's measured queue wait: the 90th percentile in milliseconds over `samples` recent waits. */
export type FleetQueueWaitV1=Readonly<{p90Milliseconds:number;samples:number}>;

/** 👷️ A registered worker as a requester needs it to judge capability: who it is, what it advertises, whether it is draining, whether it refuses new actions for lack of memory (`headroom` false; absent when it has room or does not say) and how many action slots it has and uses. */
export type FleetWorkerV1=Readonly<{origin:string;properties:readonly Readonly<{name:string;value:string}>[];concurrency:number;running:number;draining:boolean;headroom?:boolean}>;

/** 📋️ The live scheduler reply before the named admission filters its registrations. */
export async function fleetSchedulerRosterV1(environment:Readonly<Record<string,string|undefined>>,ports:OffloadAdmissionPortsV1={},origin?:(origin:string)=>void):Promise<Readonly<{state:"observed";body:unknown}|{state:"invalid"|"unavailable"}>>{
 const {collectBoundedCacheBodyV1,SealedErrorV1}=await import("../../../🌐️remote-cache/🔐️sealed/🟦️.ts");
 const answer=await fleetSchedulerGetV1(environment,ports,own=>{origin?.(own);return"/status";},async response=>{
  try{
   const bytes=await collectBoundedCacheBodyV1(response,16*1024*1024);
   try{return {state:"observed",body:JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes))} as const;}
   catch{return {state:"invalid"} as const;}
  }catch(error){
   return {state:error instanceof SealedErrorV1&&error.code==="large"?"invalid":"unavailable"} as const;
  }
 });
 return answer??{state:"unavailable"};
}

/** 👷️ The workers the scheduler lists (`/status`, signed) as a requester judges them, shared by every compiler call of the machine for `workersMemoMilliseconds` so a build asks about once per window; the workers and the machine's own origin; `undefined` when no scheduler answers (callers then stay as they were: capability is only ever used to decline, never to offload). Never throws. */
export async function fleetWorkersV1(environment:Readonly<Record<string,string|undefined>>,root:string,ports:OffloadAdmissionPortsV1={}):Promise<Readonly<{own:string;workers:readonly FleetWorkerV1[];queueWait?:FleetQueueWaitV1}>|undefined>{
 const now=(ports.now??Date.now)(),memo=readOffloadMemoV1<{atMs:number;own:string;workers:readonly FleetWorkerV1[];queueWait?:FleetQueueWaitV1}>(root,"workers",now,limits.workersMemoMilliseconds);
 if(memo!==undefined)return{own:memo.own,workers:memo.workers,...memo.queueWait===undefined?{}:{queueWait:memo.queueWait}};
 let own="";
 const observed=await fleetSchedulerRosterV1(environment,ports,origin=>{own=origin;});
 if(observed.state!=="observed"||typeof observed.body!=="object"||observed.body===null)return undefined;
 const body=observed.body as {workers?:readonly Record<string,unknown>[];counters?:Record<string,number>};
 if(!Array.isArray(body.workers))return undefined;
 const p90=body.counters?.queueWaitP90Milliseconds,samples=body.counters?.queueWaitSamples,queueWait:FleetQueueWaitV1|undefined=typeof p90==="number"&&Number.isFinite(p90)&&typeof samples==="number"&&Number.isFinite(samples)?{p90Milliseconds:p90,samples}:undefined;
 const workers=body.workers.flatMap((row):FleetWorkerV1[]=>{
  if(row===null||typeof row!=="object")return [];
  const properties=Array.isArray(row.properties)?(row.properties as readonly Record<string,unknown>[]).flatMap(item=>item!==null&&typeof item.name==="string"&&typeof item.value==="string"?[{name:item.name,value:item.value}]:[]):[];
  return typeof row.origin==="string"&&Number.isFinite(row.concurrency)&&Number.isFinite(row.running)?[{origin:row.origin,properties,concurrency:Number(row.concurrency),running:Number(row.running),draining:row.draining===true,...row.headroom===false?{headroom:false}:{}}]:[];
 });
 writeOffloadMemoV1(root,"workers",{atMs:now,own,workers,...queueWait===undefined?{}:{queueWait}});
 return{own,workers,...queueWait===undefined?{}:{queueWait}};
}

/** 🤝️ The workers that could ever take an action requiring `required`: not this machine, not draining, and advertising every required property (the scheduler's own rule, `remoteExecutionPlatformMatchesV1`, so the requester and the scheduler cannot disagree about capability); `slots` is their free action slots and `unmet` the required `name=value` rows that no other worker advertises at all. Capability, not headroom: a busy worker still counts. Pure.
 * @see ../🧪️tests/🤝️eligible/🟦️.ts */
export function eligibleFleetWorkersV1(fleet:Readonly<{own:string;workers:readonly FleetWorkerV1[]}>,required:readonly Readonly<{name:string;value:string}>[]):Readonly<{eligible:number;slots:number;total:number;unmet:readonly string[]}>{
 const others=fleet.workers.filter(worker=>worker.origin!==fleet.own),fit=others.filter(worker=>!worker.draining&&remoteExecutionPlatformMatchesV1(required,worker.properties));
 const unmet=required.filter(row=>!others.some(worker=>worker.properties.some(offered=>offered.name===row.name&&offered.value===row.value))).map(row=>row.name+"="+row.value);
 return Object.freeze({eligible:fit.length,slots:fit.reduce((sum,worker)=>sum+Math.max(0,worker.concurrency-worker.running),0),total:others.length,unmet:Object.freeze(unmet)});
}

/** 🔗️ The linker identity this machine's compiler asks workers for (`offload-linker.json` of the unit cache, written when the first linked unit asked); `undefined` when none was asked yet. */
export function readOffloadLinkerV1(root:string):string|undefined{
 try{const identity=(JSON.parse(readFileSync(join(root,"offload-linker.json"),"utf8")) as {identity?:unknown}).identity;return typeof identity==="string"&&/^[0-9a-f]{16}$/u.test(identity)?identity:undefined;}catch{return undefined;}
}

/** 🛰️ An explicit final uses the scheduler's joint target, linker and memory count. Zero means compatible workers are busy, while null means capability or eligibility is unknown. Without an explicit final this bounds the scheduler's count by the known linker's slots. */
export async function fleetLinkedSlotsV1(environment:Readonly<Record<string,string|undefined>>,ports:OffloadAdmissionPortsV1={},link?:RemoteExecutionLinkedFinalV1):Promise<number|null>{
 if(link!==undefined){
  if(offloadModeV1(environment)==="never"||!Number.isFinite(ports.peakMegabytes)||(ports.peakMegabytes??0)<=0)return null;
  const answer=await fleetIdleAnswerV1(environment,ports,link);
  return answer?.link?.target===link.target&&answer.link.linker===link.linker&&Number.isInteger(answer.compatible)&&answer.compatible!>0&&Number.isInteger(answer.slots)&&answer.slots!>=0?answer.slots!:null;
 }
 const idle=await fleetIdleSlotsV1(environment,ports),root=environment.SEMIO_UNIT_CACHE_ROOT;
 if(idle===null||idle===0||!root)return idle;
 const linker=readOffloadLinkerV1(root),fleet=linker===undefined?undefined:await fleetWorkersV1(environment,root,ports);
 if(fleet===undefined)return idle;
 return Math.min(idle,eligibleFleetWorkersV1(fleet,[{name:OFFLOAD_POLICY_V1.property.linker,value:linker!}]).slots);
}

/** 🌊️ Returns the fleet fanout ceiling when offloading can relieve this machine: a scheduler is published, at least one other machine has headroom (`fleetHeadroomV1`), and either the fleet-first rule is on (the default: units go to idle slots on every machine, the ceiling is capped by those free slots, never for a machine that only received its work) or the door refused the whole build (`doorRefused`, the one verdict the build then hands to every compiler call through `SEMIO_OFFLOAD_PRESSURE`) or a local unit would queue. `undefined` keeps the caller waiting as before: no scheduler, nobody with headroom, or (with the rule off) a calm machine. Under `pin` every unit goes to the named machine, so the ceiling is granted without pressure. */
export async function offloadFanOutJobsV1(environment:Readonly<Record<string,string|undefined>>,ports:OffloadAdmissionPortsV1={}):Promise<number|undefined>{
 if(["never","finals"].includes(offloadModeV1(environment)))return undefined;
 const fleet=await import("../../../🌐️remote-cache/🛰️fleet/🟦️.ts"),{resolveRemoteExecutionEndpointV1}=await import("../../🧭️endpoint/🟦️.ts"),root=environment.SEMIO_WORKSPACE_ROOT??fleet.fleetCacheRootV1(environment)??workspaceRootFromV1(process.cwd());
 const published=resolveRemoteExecutionEndpointV1({environment,...root===undefined?{}:{root}})?.endpoint;
 if(!published)return undefined;
 if(offloadModeV1(environment)==="pin")return Math.min(limits.fanOutJobs,availableParallelism());
 const first=OFFLOAD_POLICY_V1.fleetFirst,spread=environment[first.environment]!==first.off&&environment[first.receivedEnvironment]!==first.received;
 if(!spread&&ports.doorRefused!==true&&(await localUnitAdmissionV1(ports)).verdict!=="wait")return undefined;
 if(spread){const slots=await fleetIdleSlotsV1(environment,ports);return slots!==null&&slots>=first.minimumIdleSlots?Math.min(limits.fanOutJobs,availableParallelism(),slots):undefined;}
 return await fleetHeadroomV1(environment,ports)>0?Math.min(limits.fanOutJobs,availableParallelism()):undefined;
}

/** 🧭️ The checkout that holds `cwd`: the nearest directory with the replica's `.cache/f/machine.json` (the build gate runs before the launcher states `SEMIO_WORKSPACE_ROOT`). */
export function workspaceRootFromV1(cwd:string):string|undefined{
 for(let at=cwd;;at=dirname(at)){if(existsSync(join(at,".cache","f","machine.json")))return at;if(dirname(at)===at)return undefined;}
}

const costPath=(root:string,crate:string)=>join(root,"c",crate.replace(/[^A-Za-z0-9_-]/gu,"_").slice(0,120));
/** 🧮️ What compiling a unit of this crate took here the last time (an average of the recorded local compiles), in milliseconds; `undefined` when none was recorded. Cheap: one small file per crate beside the unit cache. */
export function readUnitCostV1(root:string,crate:string):number|undefined{
 try{const value=Number(readFileSync(costPath(root,crate),"utf8"));return Number.isFinite(value)&&value>=0?value:undefined;}catch{return undefined;}
}
/** 🖊️ Records a local compile of a unit by `offloadCostRecordV1`: the cost moves toward the run after memory admission, a starved run never raises it. `ranMilliseconds` is the whole compiler call, `measure` what the broker measured of the admitted run. */
export function writeUnitCostV1(root:string,crate:string,ranMilliseconds:number,measure?:OffloadRunMeasureV1):void{
 try{const next=offloadCostRecordV1(readUnitCostV1(root,crate),ranMilliseconds,measure);if(next===undefined)return;const path=costPath(root,crate),temporary=path+"."+randomBytes(3).toString("hex");mkdirSync(join(root,"c"),{recursive:true});writeFileSync(temporary,String(next));renameSync(temporary,path);}catch{}
}
/** 🧵️ The thread count a unit's peak is declared at: a linked unit (a component final) runs with the fair share of codegen threads a worker grants it when its memory allows (`worker.codegen.fairShareThreads`), every other unit with one. */
export const offloadDeclaredThreadsV1=(linked:boolean):number=>linked?readRemoteExecutionPolicyV1().worker.codegen.fairShareThreads:1;

/** 🧮️ The peak of a crate at `threads` codegen threads from its measured peaks per thread count (`samples`, thread count to megabytes): the measurement at that count; else the nearest measurement below it plus `extraPerThread` for every further thread (the worker's own price of a codegen thread), never above the nearest measurement above it (more threads never need less); else the nearest measurement above it; `undefined` without any. Pure.
 * @see ../../🧪️tests/🏋️unit-admission/🐍️.py */
export function offloadPeakAtThreadsMegabytesV1(samples:Readonly<Record<string,number>>,threads:number,extraPerThread:number):number|undefined{
 const rows=Object.entries(samples).map(([count,megabytes])=>[Number(count),megabytes] as const).filter(([count,megabytes])=>Number.isSafeInteger(count)&&count>0&&Number.isFinite(megabytes)&&megabytes>0);
 const exact=rows.find(([count])=>count===threads);
 if(exact!==undefined)return exact[1];
 const below=rows.filter(([count])=>count<threads).sort((left,right)=>right[0]-left[0])[0],above=rows.filter(([count])=>count>threads).sort((left,right)=>left[0]-right[0])[0];
 const grown=below===undefined?undefined:below[1]+(threads-below[0])*extraPerThread;
 return grown===undefined?above?.[1]:above===undefined?grown:Math.min(grown,above[1]);
}

/** 🏠️ The local forecast of a unit's peak: a linked final runs a serial back end when managed, so only its one-thread evidence describes that execution mode, else its fair share of codegen threads; any other unit runs at the one declared thread on this machine, so its peak is the evidence at one thread and never the thread-extrapolated fleet price of a final. */
export function localUnitPeakMegabytesV1(samples:Readonly<Record<string,number>>,mode:Readonly<{linked:boolean;serial:boolean}>):number|undefined{
 const extra=readRemoteExecutionPolicyV1().worker.codegen.extraMegabytesPerThread;
 if(!mode.linked)return offloadPeakAtThreadsMegabytesV1(samples,offloadDeclaredThreadsV1(false),extra);
 if(!mode.serial)return offloadPeakAtThreadsMegabytesV1(samples,offloadDeclaredThreadsV1(true),extra);
 const measured=samples["1"];
 return measured!==undefined&&Number.isFinite(measured)&&measured>0?measured:undefined;
}

/** 📒️ The measured peaks of a crate here (`crate` is the evidence key: the unit cache passes `unitPeakKeyV1`, so a unit compiled with another profile has its own evidence, see ../🪪️profile/🟦️.ts) per codegen thread count (a file `<crate>.peak` beside the cost record: a JSON object from thread count to megabytes); empty when none was measured or the file is not of that shape. */
export function readUnitPeaksV1(root:string,crate:string):Readonly<Record<string,number>>{
 try{const value=JSON.parse(readFileSync(costPath(root,crate)+".peak","utf8")) as unknown;return value!==null&&typeof value==="object"&&!Array.isArray(value)?Object.fromEntries(Object.entries(value as Record<string,unknown>).filter((row):row is [string,number]=>typeof row[1]==="number")):{};}catch{return {};}
}

/** 🏋️ The peak memory a compile of this crate needs here at `threads` codegen threads, in megabytes, from its measurements per thread count ({@link offloadPeakAtThreadsMegabytesV1} with the worker's price of a thread); `undefined` when none was measured. */
export function readUnitPeakV1(root:string,crate:string,threads:number):number|undefined{
 return offloadPeakAtThreadsMegabytesV1(readUnitPeaksV1(root,crate),threads,readRemoteExecutionPolicyV1().worker.codegen.extraMegabytesPerThread);
}
/** 👪️ The peak that a crate of the family is expected to need when none was measured for it: the quantile of the recorded peaks of every family crate in the cost folder of this root (a crate's own file `<crate>.peak`, one sample each, kills included), `undefined` while too few crates were measured. Reads only the names of the folder that end in the family suffix. */
export function readFamilyPeakV1(root:string,profile?:string):number|undefined{
 try{
  const suffix=OFFLOAD_POLICY_V1.peak.family.crateSuffix+".peak",prefix=profile===undefined?"":profile+"_",samples:number[]=[];
  for(const name of readdirSync(join(root,"c")))if(name.endsWith(suffix)&&name.startsWith(prefix)&&offloadFamilyCrateV1(name.slice(0,-5))){const value=readUnitPeakV1(root,name.slice(0,-5),offloadDeclaredThreadsV1(true));if(value!==undefined)samples.push(value);}
  return offloadFamilyPeakMegabytesV1(samples);
 }catch{return undefined;}
}
/** 🕰️ The compile time that a crate of the family is expected to need when none was recorded for it: the quantile of the recorded local compile times of every family crate in the cost folder of this root (`offloadFamilyMillisecondsV1`), `undefined` while too few crates were measured. */
export function readFamilyCostV1(root:string):number|undefined{
 try{
  const samples:number[]=[];
  for(const name of readdirSync(join(root,"c")))if(offloadFamilyCrateV1(name)){const value=readUnitCostV1(root,name);if(value!==undefined)samples.push(value);}
  return offloadFamilyMillisecondsV1(samples);
 }catch{return undefined;}
}
/** 💎️ What placement and the expensive-unit rule know about a unit of this crate before it compiles: the megabytes it is placed with (`peak`: the learned peak, else for a linked wasm unit the family estimate, else the unknown default) and whether it is expensive (`expense`, see `offloadExpenseV1`). The one reading of the cost folder that the placement of the unit and the gate share. With a `profile` key (`unitProfileKeyV1`) the peak evidence is the one of that compile profile only, never that of a crate compiled with other flags. */
export function readUnitExpenseV1(root:string,crate:string,types:readonly string[],target:string|undefined,profile?:string):Readonly<{peak:number;expense:OffloadExpenseV1}>{
 const linked=offloadPeakMegabytesV1(types,target)>0,learned=readUnitPeakV1(root,profile===undefined?crate:unitPeakKeyV1(crate,profile),offloadDeclaredThreadsV1(linked)),recorded=readUnitCostV1(root,crate),family=recorded===undefined&&linked?readFamilyCostV1(root):undefined;
 const peak=offloadUnitPeakMegabytesV1(learned,types,target,learned===undefined&&linked?readFamilyPeakV1(root,profile):undefined);
 return Object.freeze({peak,expense:offloadExpenseV1({...recorded===undefined?{}:{recordedMilliseconds:recorded},...family===undefined?{}:{familyMilliseconds:family},...learned===undefined?{}:{learnedMegabytes:learned},placedMegabytes:peak,linked})});
}
/** 🖊️ Records a measured peak of a compile at `threads` codegen threads (a local compile runs at a one-job grant: one; a worker says how many it granted) by the rule of `offloadLearnPeakMegabytesV1` against the measurement at that thread count, or a peak a worker's kill taught (`force`), which replaces it; the measurements at other thread counts stay. */
export function writeUnitPeakV1(root:string,crate:string,megabytes:number,threads:number,force:boolean=false,tree:boolean=false):void{
 try{
  if(!Number.isFinite(megabytes)||megabytes<=0||!Number.isSafeInteger(threads)||threads<1)return;
  const bound=costPath(root,crate)+".atleast",summed=costPath(root,crate)+".tree",replaces=force||existsSync(bound);
  if(!tree&&!replaces&&existsSync(summed)&&megabytes<(readUnitPeaksV1(root,crate)[String(threads)]??0))return;
  const samples=readUnitPeaksV1(root,crate),next=replaces?Math.ceil(megabytes):offloadLearnPeakMegabytesV1(samples[String(threads)],megabytes),path=costPath(root,crate)+".peak",temporary=path+"."+randomBytes(3).toString("hex");
  mkdirSync(join(root,"c"),{recursive:true});writeFileSync(temporary,JSON.stringify({...replaces&&!force?{}:samples,[String(threads)]:next}));renameSync(temporary,path);rmSync(bound,{force:true});if(tree)writeFileSync(summed,"");else rmSync(summed,{force:true});
 }catch{}
}
/** ⛔️ Records what a killed compile had at least reached: the peak of the unit becomes `megabytes` and stays marked as a lower bound until a complete measurement replaces it. */
export function writeUnitPeakAtLeastV1(root:string,crate:string,megabytes:number,threads:number):void{
 writeUnitPeakV1(root,crate,megabytes,threads,true,true);
 try{writeFileSync(costPath(root,crate)+".atleast","");}catch{}
}
/** 🌳️ Whether the kept peak of a unit was measured over a whole process tree (compiler and linker at one time), as a worker measures it; a local run sees only the larger of the two. */
export const unitPeakIsSummedV1=(root:string,crate:string):boolean=>existsSync(costPath(root,crate)+".tree");
/** ⛔️ Whether the kept peak of a unit is only what a killed compile had at least reached. */
export const unitPeakIsAtLeastV1=(root:string,crate:string):boolean=>existsSync(costPath(root,crate)+".atleast");
/** 🎯️ What a round trip costs a unit beyond its own compile, in milliseconds: the average of the measured overheads of the units that ran on a worker (the whole round trip minus the compile time the worker reports, so queue, input fetch, output upload, download and token waits are in it), else the authored floor `roundTripMilliseconds`. A measurement that no offload refreshed decays toward the floor with the half-life `overheadHalfLifeMilliseconds` (by the age of its file): the estimate is only learned from offloaded units, so an estimate above the cost of every unit would otherwise stop all offloading and never be corrected.
 * @see ../🧪️tests/🚪️gate/🟦️.ts */
export function readOffloadOverheadV1(root:string,nowMs:number=Date.now()):number{
 try{
  const path=join(root,"offload-overhead"),value=Number(readFileSync(path,"utf8"));
  if(Number.isFinite(value)&&value>=0){
   const floor=limits.roundTripMilliseconds,age=Math.max(0,nowMs-statSync(path).mtimeMs);
   return value<=floor?value:floor+(value-floor)*Math.pow(0.5,age/limits.overheadHalfLifeMilliseconds);
  }
 }catch{}
 return limits.roundTripMilliseconds;
}
/** 🖊️ Records the overhead of one offloaded unit: the estimate (as it reads now, decayed) moves halfway to the new measurement, so a fleet that gets slower or faster is followed within a few units. */
export function writeOffloadOverheadV1(root:string,milliseconds:number,nowMs:number=Date.now()):void{
 try{
  if(!Number.isFinite(milliseconds)||milliseconds<0)return;
  let before:number|undefined;try{statSync(join(root,"offload-overhead"));before=readOffloadOverheadV1(root,nowMs);}catch{}
  const next=before===undefined?Math.round(milliseconds):Math.round((before+milliseconds)/2),path=join(root,"offload-overhead"),temporary=path+"."+randomBytes(3).toString("hex");
  mkdirSync(root,{recursive:true});writeFileSync(temporary,String(next));renameSync(temporary,path);
 }catch{}
}
/** 🎯️ The answer of the round trip test. */
export type OffloadWorthV1="worth"|"cheap"|"unmeasured";
/** 🎯️ Whether a unit is worth a round trip: `worth` when its recorded local compile time (`readUnitCostV1`, the run of the compiler without any wait for a slot, times the load per core of this host when that is above one: a saturated host compiles slower than recorded) is not below the expected overhead of a round trip (`readOffloadOverheadV1`), `cheap` when it is, `unmeasured` when none was recorded (the unit compiles here first, which teaches the cost). */
export function worthARoundTripV1(root:string,crate:string,loadPerCore:number=0,nowMs:number=Date.now(),overheadPercent:number=100):OffloadWorthV1{
 const cost=readUnitCostV1(root,crate);return cost===undefined?"unmeasured":cost*Math.max(1,loadPerCore)*100>=readOffloadOverheadV1(root,nowMs)*overheadPercent?"worth":"cheap";
}
/** 🧮️ The overhead one offloaded unit paid beyond its own compile: the whole round trip minus the worker's compile time minus the time it queued at the fleet (waiting for a worker is the fleet's load, not the price of a round trip, and counting it made the threshold grow with every busy hour until nothing was worth a trip). */
export const offloadOverheadSampleV1=(row:Readonly<{totalMilliseconds:number;executeMilliseconds:number;queuedMilliseconds:number}>):number=>Math.max(0,row.totalMilliseconds-row.executeMilliseconds-row.queuedMilliseconds);

/** 🏁️ Whether a worker has room for an expensive unit placed with `peakMegabytes`, waiting for one for up to `waitMilliseconds` (asked every `pollMilliseconds`, the scheduler's own idle counting at that peak: `fleetIdleSlotsV1`, so the answer already counts the units that run on workers now). `false` at once when offloading is off or no scheduler answers; never throws.
 * @see ../🧪️tests/🏁️finals/🟦️.ts */
export async function awaitFleetFitV1(environment:Readonly<Record<string,string|undefined>>,ports:OffloadAdmissionPortsV1&Readonly<{waitMilliseconds:number;pollMilliseconds:number;onUnavailable?:()=>void;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>}>):Promise<boolean>{
 const now=ports.now??Date.now,sleep=ports.sleep??sleepUnlessAborted,until=now()+ports.waitMilliseconds;
 for(;;){
  const slots=await fleetLinkedSlotsV1(environment,ports);
  if(slots===null){try{ports.onUnavailable?.();}catch{}return false;}
  if(slots>0)return true;
  if(ports.signal?.aborted===true||now()+ports.pollMilliseconds>until)return false;
  await sleep(ports.pollMilliseconds,ports.signal);
 }
}

/** 🧭️ The signals one unit's offload decision reads, each asked only when the cheaper ones before it did not decide: an expensive unit (`expensive`, see `offloadExpenseV1`) asks only for a worker with room (`workerFits`, which waits at most the given milliseconds), a free compile slot of this machine taken at once (`localSlot(0)`, the caller keeps it and compiles in it, unless the host or the build's own admission broker would make the unit wait: a memory-pressured or overloaded machine offers a unit worth a round trip although a slot is free), the round trip test (`worth`: a unit cheaper than the overhead of a round trip stays unless the host warden holds every start here (`held`); a unit without a recorded cost waits up to `unmeasuredWaitMilliseconds` for a slot here, so it is measured, and goes away only when none became free), the door's verdict on the whole build (`SEMIO_OFFLOAD_PRESSURE=door`), the unit-cache slot queue, the host-capacity verdict (`held`: the host warden holds every unit this machine would start, which even a unit cheaper than a round trip cannot wait out) and the build's own admission broker (`wait` when the unit would queue behind the memory budget or a frozen broker, `unknown` when no broker answers). */
/** 📏️ Bounds an explicit native final reservation without recording it as a measurement. */
export function finalPreviewMegabytesV1(finals:boolean,eligible:boolean,wait:boolean,bytes:number|undefined):number|undefined {
 if(!finals||!eligible||!wait||bytes===undefined||!Number.isSafeInteger(bytes)||bytes<=0)return undefined;
 const megabytes=Math.ceil(bytes/1048576);return megabytes<=OFFLOAD_POLICY_V1.peak.maximumMegabytes?megabytes:undefined;
}

export type OffloadGateInputV1=Readonly<{mode:"distribute"|"pin"|"never";door:boolean;fleetRequired?:boolean;priorityFinal?:()=>Promise<boolean>;expensive:()=>boolean;small?:()=>boolean;workerFits:(waitMilliseconds:number)=>Promise<boolean>;fleetFirst?:()=>Promise<Readonly<{place:"remote"|"local"}>|undefined>;fleetIdle?:()=>Promise<boolean>;localSlot:(waitMilliseconds:number)=>Promise<boolean>;worth:()=>OffloadWorthV1;worthWhenIdle?:()=>OffloadWorthV1;saturated?:()=>boolean;beyondHost?:()=>boolean;slotQueueMilliseconds:()=>number;host:()=>Promise<"admit"|"wait"|"held">;broker:()=>Promise<"admit"|"wait"|"unknown">}>;
/** 🧭️ Why a unit is offered to the fleet or stays: the first signal that decides (`final`: an expensive unit and a worker has room for it, whatever this machine's slots are; `final-wait`: an expensive unit but no worker had room in time, it compiles here; `final-beyond-host`: an expensive unit that no worker had room for in time and that is known to need more than this machine can carry (`beyondHost`), it queues on the fleet for a bigger machine instead of compiling here; `fleet-first`: the fleet has idle slots beyond the units already in flight there and this machine is contended (memory, load per core) or the build is large, see `fleetFirstPlacementV1`, offered without queueing, decided before any local slot is looked at, on every machine; `fleet-idle`: this machine is saturated (load per core or slot queue) and an idle machine of the fleet takes the unit, offered without queueing; `local-slot`: a compile slot here was free, local first; `unmeasured`: its cost is unknown and a slot came free soon; `headroom`: every slot here is busy, the unit goes where another machine has room). */
export type OffloadGateReasonV1="never"|"pin"|"fleet-required"|"final"|"final-wait"|"final-beyond-host"|"local-slot"|"fleet-first"|"fleet-idle"|"saturated"|"cheap"|"unmeasured"|"door"|"slot-queue"|"host-wait"|"broker-wait"|"headroom";
/** 🚪️ Whether a unit is offered to the fleet, and whether it queues there. A unit that is too small to send stays here before the fleet is looked at, unless the host holds every start. Local first, except for expensive units: an expensive unit (a linked component final: 10 to 60 minutes, up to 6.5 GB) goes to a worker that has the room for it even while a slot here is free (it frees this machine for the next unit and runs with the worker's own cores), queued there for a short while if another unit took the room first, and compiles here when no worker has room within `finals.waitMilliseconds`; a cheaper unit that is worth a round trip (its recorded cost, scaled by the load per core, reaches the measured overhead; `worthWhenIdle` lowers that bar to `limits.fleetIdleOverheadPercent` of it, so cheap units that need a round trip no longer keep an idle fleet waiting) goes to an idle worker of the fleet even while a compile slot here is free (`fleet-idle`: local slots never starve an idle fleet), an unmeasured unit goes to an idle worker as well (its cost is learned from the worker's run, so a cold build needs no local compile to teach it), a cheap unit finds a free compile slot here and compiles at once, but never waits for one while a worker of the fleet is idle (`fleet-idle`: no free slot and an idle worker take it to the fleet); a unit that is cheap or unmeasured and finds a free compile slot while no worker is idle compiles here at once; `saturated`: this machine's load per core reached `limits.saturationLoadPerCore` and an idle machine of the fleet takes the unit whatever its cost (unmeasured and cheap units too: compiling here would only wait for the CPU); every `local-slot` answer names the state of the fleet it did not use (`fleet`: `idle` or `busy`) so the refusals can be counted by it. `pin` offers every unit and queues it on the named machine. `distribute` offers a unit that would wait here and is worth a round trip: where this machine is saturated (the door refused the build, a slot queue, the host or the build's memory budget would make the unit wait) the unit queues on the fleet because waiting here would be no better; where the wait is short, the fleet takes it only if another machine has headroom now, else it compiles here. Unknown signals count as calm. */
export async function offloadGateV1(input:OffloadGateInputV1):Promise<Readonly<{offload:boolean;queue:boolean;reason:OffloadGateReasonV1;fleet?:"idle"|"busy"}>>{
 if(input.mode==="never")return{offload:false,queue:false,reason:"never"};
 if(input.mode==="pin")return{offload:true,queue:true,reason:"pin"};
 if(input.fleetRequired)return{offload:true,queue:true,reason:"fleet-required"};
 const final=async():Promise<Readonly<{offload:boolean;queue:boolean;reason:OffloadGateReasonV1}>>=>{
  const fits=await input.workerFits(OFFLOAD_POLICY_V1.finals.waitMilliseconds),beyond=input.beyondHost?.()===true;
  if(fits)return{offload:true,queue:true,reason:beyond&&await input.broker()==="wait"?"final-beyond-host":"final"};
  return beyond?{offload:true,queue:true,reason:"final-beyond-host"}:{offload:false,queue:false,reason:"final-wait"};
 };
 if(await input.priorityFinal?.())return final();
 if(input.expensive())return final();
 if(input.small?.()===true&&await input.host()!=="held")return{offload:false,queue:false,reason:await input.localSlot(0)?"local-slot":"cheap"};
if((await input.fleetFirst?.())?.place==="remote")return{offload:true,queue:false,reason:"fleet-first"};
 let idle:boolean|undefined;
 const fleet=async():Promise<{fleet:"idle"|"busy"}|Record<string,never>>=>{if(input.fleetIdle===undefined)return{};idle??=await input.fleetIdle();return{fleet:idle?"idle":"busy"};};
 if(input.fleetIdle!==undefined){
  const cost=input.worth(),rated=cost==="worth"||cost==="unmeasured"||input.worthWhenIdle?.()==="worth";
  if((rated||input.saturated?.()===true)&&(idle??=await input.fleetIdle()))return{offload:true,queue:false,reason:rated?"fleet-idle":"saturated"};
 }
 let hostVerdict:"admit"|"wait"|"held"|undefined,brokerVerdict:"admit"|"wait"|"unknown"|undefined;
 const slotted=await input.localSlot(0);
 if(slotted){hostVerdict=await input.host();if(hostVerdict==="admit"&&(brokerVerdict=await input.broker())!=="wait")return{offload:false,queue:false,reason:"local-slot",...await fleet()};}
 else if(input.fleetIdle!==undefined&&(idle??=await input.fleetIdle()))return{offload:true,queue:false,reason:"fleet-idle"};
 const worth=input.worth();
 if(worth==="cheap"&&(hostVerdict??=await input.host())!=="held")return{offload:false,queue:false,reason:"cheap"};
 if(hostVerdict===undefined&&worth==="unmeasured"&&await input.localSlot(limits.unmeasuredWaitMilliseconds))return{offload:false,queue:false,reason:"unmeasured"};
 if(input.door)return{offload:true,queue:true,reason:"door"};
 if(input.slotQueueMilliseconds()>=limits.queueThresholdMilliseconds)return{offload:true,queue:true,reason:"slot-queue"};
 if((hostVerdict??=await input.host())!=="admit")return{offload:true,queue:true,reason:"host-wait"};
 if((brokerVerdict??=await input.broker())==="wait")return{offload:true,queue:true,reason:"broker-wait"};
 return{offload:true,queue:false,reason:"headroom"};
}
