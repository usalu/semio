import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {brokenFormatV1,type BrokenSectionV1} from "../💥️broken/🟦️.ts";
import {healthFormatV1,type HealthSectionV1} from "../🏥️compile-health/🟦️.ts";
import missingTargets from "../🚧️limits/🕳️missing-targets/🔣️.json" with {type:"json"};
import type {MissingTargetsFactV1} from "../🚧️limits/🕳️missing-targets/🟦️.ts";
import {METRICS_CATALOGUE_V1} from "../../../../../../🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts";
import {leaseMedianV1} from "../../../../../../🔨️modules/🏃️process/🔒️leases/📈️standing/⏱️eta/🟦️.ts";
import {formatDiskBytesV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import {fleetWorkerDiskLevelV1,type FleetWorkerDiskV1} from "./💽️worker-disk/🟦️.ts";
import {CAS_ADMISSION_V1,casStoreMarginV1} from "../🗄️cas/⚖️budget/🟦️.ts";
import type {FleetCollectLastV1} from "../🧺️fleet-collect/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

/** 🚢️ Fleet status: one read-only picture of a workspace that many agents share. This file is the pure aggregation (facts in, report out) and the two renderers; the readers that fill the facts live in `📥️readers`, the command in `⌨️command`. No lease, no graph, no file is touched here.
 * @see ./🧬️schema/🔣️.json the closed schema of facts, report, policy and the EN+DE texts, ./🧪️tests/🐍️.py the independent oracle */
export type FleetLanguageV1="en"|"de";
export type FleetModeV1="shared"|"exclusive";
export type FleetPriorityV1="interactive"|"agent"|"background";
export type FleetHolderStateV1="unknown"|"progressing"|"silent"|"stuck"|"stale";
export type FleetStandingFactV1=Readonly<{state:FleetHolderStateV1;priority?:FleetPriorityV1;phase?:string;done?:number;total?:number;etaMinutes?:number;etaOverdue?:boolean;implementationDigest?:string;implementationAgeSeconds?:number;parentPid?:number;chain?:readonly number[];silentSeconds?:number;staleIds?:readonly string[]}>;
export type FleetHolderFactV1=Readonly<{pid:number;resource:string;mode:FleetModeV1;class:string;heldSeconds:number;command?:string;session?:string;agent?:string;standing?:FleetStandingFactV1}>;
export type FleetWaiterFactV1=Readonly<{pid:number;resource:string;mode:FleetModeV1;class:string;waitedSeconds:number;blockers:readonly string[];position?:number;command?:string;session?:string;agent?:string;priority?:FleetPriorityV1;historyKey?:string}>;
export type FleetGrantFactV1=Readonly<{id:string;operation:string;pid:number;jobs:number;reservedMegabytes:number;observedMegabytes:number|null;heldSeconds:number;phase?:string;lent?:boolean;session?:string;agent?:string}>;
export type FleetCapacityWaiterFactV1=Readonly<{id:string;operation:string;pid:number;needMegabytes:number;waitedSeconds:number;reason:string;reasonText:string;position:number;session?:string;agent?:string}>;
export type FleetSourceV1=Readonly<{id:"leases"|"capacity"|"bazel"|"storage"|"sealed"|"generation"|"scheduler"|"fleet"|"workers"|"memory"|"cas"|"offload"|"rates"|"broken"|"health"|"backlog";ok:boolean;milliseconds:number;error?:string}>;
export type FleetImageFactV1=Readonly<{id:string;kind:"partition"|"control";state:"mounted"|"detached"|"directory"|"absent";usedBytes:number|null;capacityBytes:number|null;budgetBytes:number|null;source:"statfs"|"recorded"|"walked"|"unknown"}>;
export type FleetMachineV1=Readonly<{totalBytes:number;effectiveTotalBytes:number;usedBytes:number;footprintBytes:number;overBytes:number;evictBytes:number;blockedBytes:number;source:"argument"|"environment"|"file"|"default"}>;
export type FleetSealedEntryFactV1=Readonly<{entry:string;digest:string;files:number;bytes:number;promotedAtMs:number;fresh:boolean|null;changed:number;blocked?:Readonly<{atMs:number;rows:number;first?:string}>;last?:Readonly<{atMs:number;added:number;removed:number;changed:number}>}>;
export type FleetBazelSlotFactV1=Readonly<{slot:string;pid:number|null;key?:string;usedAt?:number;session?:string;agent?:string;treeMegabytes:number|null}>;
/** 🧺️ Everything the aggregation may look at; a section a reader could not fill is absent and reported through `sources`. */
export type FleetFactsV1=Readonly<{
 version:1;atMs:number;workspace:string;
 host?:Readonly<{ageSeconds:number;platform:string;cores:number|null;totalMegabytes:number;availableMegabytes:number;pressure:"normal"|"warn"|"critical";swapUsedMegabytes:number|null;load:number|null}>;
 leases?:Readonly<{holders:readonly FleetHolderFactV1[];waiters:readonly FleetWaiterFactV1[];cycles:readonly string[]}>;
 capacity?:Readonly<{floorMegabytes:number;headroomMegabytes:number;capacityMegabytes:number;grants:readonly FleetGrantFactV1[];waiters:readonly FleetCapacityWaiterFactV1[]}>;
 activeMilliseconds?:Readonly<Record<string,readonly number[]>>;
 history?:Readonly<Record<string,readonly number[]>>;
 bazel?:Readonly<{slotPrefix:string;slots:readonly FleetBazelSlotFactV1[]}>;
 storage?:Readonly<{hostFreeBytes:number|null;hostFreeFloorBytes:number;images:readonly FleetImageFactV1[];overAreas:readonly string[];machine:FleetMachineV1}>;
 sealed?:Readonly<{mode:"sealed"|"live"|"promote";entries:readonly FleetSealedEntryFactV1[]}>;
 generation?:Readonly<{number:number;built:Readonly<{kind:"cold"|"delta"|"refresh";dirty:number}>;owners:number;implementation:string;publishedAtMs:number|null;verified:Readonly<{atMs:number;covered:number;count:number}>|null}>;
 scheduler?:FleetSchedulerFactV1;
 fleet?:FleetLoadFactV1;
 workers?:FleetWorkersFactV1;
 memory?:FleetMemoryFactV1;
 cas?:FleetCasFactV1;
 broken?:BrokenSectionV1;
 health?:HealthSectionV1;
 missingTargets?:MissingTargetsFactV1;
 offload?:FleetOffloadFactV1;
 rates?:FleetRatesFactV1;
 backlog?:FleetBacklogFactV1;
 sources:readonly FleetSourceV1[];
}>;
export type FleetSchedulerJobFactV1=Readonly<{key:string;class:string;priority:string;depth:number;agents:readonly string[];tickets:number;reserveMegabytes:number;waitedSeconds:number;position?:number;runSeconds?:number;progress?:Readonly<{phase:string;done:number;total:number}>;stopping?:boolean}>;
export type FleetSchedulerFactV1=Readonly<{budgetMegabytes:number;reservedMegabytes:number;running:readonly FleetSchedulerJobFactV1[];queued:readonly FleetSchedulerJobFactV1[];agents:readonly Readonly<{agent:string;running:number;queued:number;served:number;percent:number}>[]}>;
/** 🌍️ The machines of the fleet as the scheduler of remote execution sees them (load, pressure, queue, worker, offload and unit cache counters) and what the cache server counts. */
export type FleetLoadFactV1=Readonly<{scheduler:string;expireSeconds:number;treeCode?:string;machines:readonly Readonly<{origin:string;platform:string;pressure:"normal"|"warn"|"critical";load:number|null;cores:number;running:number;queued:number;headroom:boolean;ageSeconds:number;code?:string;worker:"absent"|"idle"|"busy"|"refusing";why?:Readonly<{code:string;en:string;de:string}>;offloadedIn:number;offloadedOut:number;refused:number;cacheHit:number;cacheMiss:number;cacheSkipped?:number;cacheSkipReasons?:Readonly<Record<string,number>>;width?:Readonly<{count:number;limit:"memory"|"cpu"|"slots";perFileMegabytes:number;memory:number;cpu:number;slots:number}>;}>[];queued:number;executing:number;offloadRejected:number;refused:number;retried:number;refusals?:readonly Readonly<{cause:string;count:number}>[];cache?:Readonly<{hits:number;misses:number;puts:number}>;claims?:Readonly<{active:number;waiting:number;oldestSeconds:number}>;keys?:Readonly<{origins:number;units:number;diffs:readonly Readonly<{crate:string;slot:string;origins:readonly string[];differs:readonly string[];sameSource:boolean;values?:Readonly<Record<string,Readonly<Record<string,string>>>>}>[];byComponent:Readonly<Record<string,number>>}>;retention?:FleetRetentionFactV1}>;
/** 🗄️ The host content store as its collector records it: the cap in force and its watermarks, the leases of transient offload inputs (bytes are null above the stat bound) and the last finished collection; nothing is walked. */
export type FleetCasFactV1=Readonly<{root:string;reserve?:Readonly<{reserveBytes:number;freeBytes:number;keepFreeBytes?:number}>;capBytes:number;effectiveCapBytes:number;highWatermarkBytes:number;lowWatermarkBytes:number;incrementBytes:number;leases:Readonly<{leased:number;expired:number;leasedBytes:number|null;expiredBytes:number|null}>;lastCollection:Readonly<{atMs:number;bytes:number}>|null;holder?:Readonly<{kind:string;label:string;bytes:number}>}>;
/** 🍂️ What the last staleness sweep of the fleet cache found, as the status endpoint of the cache server reports it. */
export type FleetRetentionFactV1=Readonly<{version:1;mode:"off"|"dry-run"|"enforce";sweptAt:number;entries:number;declared:number;live:number;grace:number;stale:Readonly<Record<string,number>>;unreached:number;retired:number;refused:Readonly<Record<string,number>>;examples:readonly string[]}>;
/** 🪟️ What the cumulative counters of every machine added up to inside each trailing window (`windowsSeconds`, one value per window in that order), by origin and metric id, from the metric rings the machines publish. */
/** 🌊️ Replicas behind the declared bound with the busiest source of the events they still have to read, and ticket files that look like tool output (named with size and rewrite count), as the replication journal says; `hours` is the look-back of the rewrite count. @see ../../../../../../🔨️modules/📁️filesystem/👁️watch-policy/🟦️.ts */
export type FleetBacklogFactV1=Readonly<{over:readonly Readonly<{origin:string;events:number;bound:number;source:string;share:number}>[];toolOutput:readonly Readonly<{path:string;bytes:number;rewrites:number;hours:number}>[]}>;
export type FleetRatesFactV1=Readonly<{windowsSeconds:readonly number[];origins:Readonly<Record<string,Readonly<Record<string,readonly number[]>>>>}>;
/** 🚀️ Units of the builds of this machine in compile slots (local) and light slots (on the fleet), and the offload counters with every decline or fall-back reason. */
export type FleetOffloadFactV1=Readonly<{local:number;fleet:number;builds:readonly Readonly<{pid:number;local:number;fleet:number}>[];out:number;refused:number;fellBack:number;reasons:Readonly<Record<string,number>>;spool?:Readonly<{depth:number;bound:number}>}>;
/** 🩺️ One worker of the fleet: what its readiness record claims (`recorded`) next to what is really known (`liveness`, from the age of the record and of the heartbeats of its machine). */
/** 🏷️ The state of the operating system host name of one machine as its published address set says (see `readFleetHostNamesV1`): never an identity, the way out of `duplicate` and `named-as` is `repo fleet hostname apply` on that machine. */
export type FleetWorkerHostNameV1=Readonly<{state:"ok"|"duplicate"|"named-as"|"unknown";label:string|null;others:readonly string[]}>;
/** 💥️ One sidecar role of a machine that crashed again and again: how many times in a row, its last status, the wait it is on (seconds) and its last refusal (see `readFleetSidecarCrashesV1`). */
export type FleetWorkerCrashLoopV1=Readonly<{role:string;crashes:number;code:number;seconds:number;refusal:string}>;
/** 🩹️ What the fleet healers did to one machine inside the heal window: per action and outcome (`done` or `failed`) how many audit rows, the time of the last and, for a failure, its reason (see `readFleetHealsV1`). */
export type FleetWorkerHealV1=Readonly<{action:string;outcome:"done"|"failed";count:number;atMs:number;reason:string}>;
/** 🏷️ The text key of a worker's state: a ready worker whose tree verdict is `retired` keeps its checkout out of the fleet but still runs offloaded jobs, so the board says so (`readyRetired`) instead of a plain ready.
 * @see ../../../../../🤝️shared-worktree/🗺️topology/🔣️.json build-agent `onRetired` */
export const workerStateKeyV1=(row:Readonly<Record<string,unknown>>):string=>row.liveness==="ready"&&(row.tree as {verdict?:string}|null|undefined)?.verdict==="retired"?"readyRetired":row.liveness==="ready"&&row.degraded!=null?"readyDegraded":String(row.liveness);

/** 🩹️ The capabilities a degraded worker withholds, as one list for the state text (empty for a worker that is not degraded). */
export const workerWithheldTextV1=(row:Readonly<Record<string,unknown>>):string=>((row.degraded as {capabilitiesWithheld?:readonly string[]}|null|undefined)?.capabilitiesWithheld??[]).join(", ");

export type FleetWorkerFactV1=Readonly<{origin:string;platform:string|null;liveness:"absent"|"offline"|"silent"|"working"|"ready"|"idle";recorded:string|null;stage:string|null;stageIndex:number;stageCount:number;attempts:number;recordAgeSeconds:number|null;heartbeatAgeSeconds:number|null;refusal:Readonly<{code:string;en:string;de:string}>|null;fault:string|null;tree?:FleetWorkerTreeV1|null;recent?:FleetWorkerRecentV1|null;mapping?:FleetWorkerMappingV1|null;hostName?:FleetWorkerHostNameV1|null;crashLoops?:readonly FleetWorkerCrashLoopV1[]|null;heals?:readonly FleetWorkerHealV1[]|null;disk?:FleetWorkerDiskV1|null;collect?:FleetCollectLastV1|null;access?:"waiting-for-consent"|"denied"|null}>;
/** 📜️ How the runs of the stage of one worker ended in the last `hours` hours (see `readyRecentRunsV1`). */
export type FleetWorkerRecentV1=Readonly<{hours:number;ok:number;failed:number;stalled:number;timedOut:number;seconds:number}>;
/** 🌳️ How the files of one worker differ from the reference machine (the coordinator), read from the views the replicas publish: `files` counts the paths whose state differs, `onlyThere` those only the worker shows, `onlyHere` those only the reference shows, `stale` that the reference view is still being refreshed, `verdict` what the replica itself judges of the worker (`ok`, `lagging` while edits are in flight, `diverged`, `stale`, `missing`, `off`). */
export type FleetWorkerTreeV1=Readonly<{reference:string;files:number;onlyThere:number;onlyHere:number;stale:boolean;verdict:string}>;
/** 🔒️ The mapping grant queue of the graph read of one worker, from the `mappingQueue` its slice report publishes: waiters of the grant (kind, step, longest wait), the head of the lease queue, the tallies of finished waits and the owners taken. @see ../../🧠️memory/📋️slice-report/🟨️.mjs */
export type FleetWorkerMappingV1=Readonly<{taken:number|null;waiting:number;step:"slot"|"grant"|null;longestWaitedSeconds:number;holderKind:"shared"|"exclusive"|null;holderPid:number|null;holderCommand:string|null;holderSeconds:number|null;queued:number|null;sharedGrants:number;sharedWaitedSeconds:number;sharedLongestSeconds:number;exclusiveHeldSeconds:number;ageSeconds:number}>;
export type FleetWorkersFactV1=Readonly<{offlineSeconds:number;rows:readonly FleetWorkerFactV1[]}>;
/** 🛡️ What one host warden published as `memory.json` (read from the group store, never from the scheduler): host numbers, level and mode, interventions so far and the last alarm with its own EN and DE text; an absent record has every number null. */
export type FleetWorkerMemoryV1=Readonly<{origin:string;ageSeconds:number;absent:boolean;mode:"observe"|"enforce"|null;level:"calm"|"guard"|"danger"|null;hold:boolean|null;guardMegabytes:number|null;dangerMegabytes:number|null;availableMegabytes:number|null;totalMegabytes:number|null;swapUsedMegabytes:number|null;swapOutMegabytesPerSecond:number|null;compressedMegabytes:number|null;pressure:"normal"|"warn"|"critical"|null;subjects:number|null;subjectMegabytes:number|null;suspended:number|null;counters:Readonly<{suspended:number;resumed:number;cancelled:number}>|null;lastAlarm:Readonly<{atMs:number;action:"suspend"|"resume"|"cancel"|"report";kind:string;pid:number;owner:string;megabytes:number;text:Readonly<{en:string;de:string}>}>|null;overhead:Readonly<{tickMillisecondsP95:number;cpuBasisPoints:number;residentMegabytes:number}>|null}>;
/** 🗂️ The memory records by worker origin (null: nothing readable) and the record of the warden of this machine. */
export type FleetMemoryFactV1=Readonly<{local:FleetWorkerMemoryV1|null;origins:Readonly<Record<string,FleetWorkerMemoryV1|null>>}>;
export type FleetFindingV1=Readonly<{id:string;severity:"alert"|"warn"|"info";subject:string;values:Readonly<Record<string,string|number>>;text:string}>;
export type FleetReportV1=Readonly<{version:1;atMs:number;workspace:string;summary:Row;memory:Row;runs:readonly Row[];queues:Row;bazel:Row;storage:Row;sealed:Row;generation:Row|null;scheduler?:Row;fleet?:Row;workers?:Row;cas?:Row;broken?:Row;health?:Row;retention?:Row|null;offload?:Row;rates?:Row;findings:readonly FleetFindingV1[];sources:readonly FleetSourceV1[]}>;
type Row=Record<string,any>;
const metricLabelV1=(id:string,language:FleetLanguageV1):string=>(METRICS_CATALOGUE_V1.find(row=>row.id===id)?.label?.[language])??id;

const policy=schema.definitions.Policy.const,messages=schema.definitions.Messages.const as Readonly<Record<string,Readonly<Record<FleetLanguageV1,string>>>>,fill=(template:string,values:Readonly<Record<string,string|number>>):string=>template.replace(/\{([A-Za-z]+)\}/gu,(match,key:string)=>key in values?String(values[key]):match);
/** 🗣️ One text of the schema in the chosen language. */
export function fleetTextV1(language:FleetLanguageV1,key:string,values:Readonly<Record<string,string|number>>={}):string{const row=messages[key];if(!row)throw Error(`fleet-text-unknown:${key}`);return fill(row[language],values);}
/** ⏱️ A duration in the units of the schema: seconds below two minutes, minutes below two hours, hours with one decimal. */
export function fleetDurationV1(language:FleetLanguageV1,seconds:number):string{
 if(seconds<120)return fleetTextV1(language,"unit.s",{n:seconds});
 if(seconds<7200)return fleetTextV1(language,"unit.min",{n:Math.floor(seconds/60+0.5)});
 const tenths=Math.floor(seconds/360+0.5);return fleetTextV1(language,"unit.h",{n:`${Math.floor(tenths/10)}.${tenths%10}`});
}
const GIB=2**30,gib=(bytes:number):string=>{const tenths=Math.floor((bytes*10+GIB/2)/GIB);return `${Math.floor(tenths/10)}.${tenths%10}`;};
const shortResource=(resource:string):string=>{const limit=policy.runs.resourceCharacters;return resource.length>limit?"…"+resource.slice(-(limit-1)):resource;};
/** 🔤️ Orders strings by code point (the order every other language sorts by), not by UTF-16 unit, so an emoji path sorts the same everywhere. */
const compare=(left:string,right:string):number=>{if(left===right)return 0;const a=Array.from(left),b=Array.from(right);for(let index=0;index<Math.min(a.length,b.length);index++){const difference=a[index]!.codePointAt(0)!-b[index]!.codePointAt(0)!;if(difference!==0)return difference<0?-1:1;}return a.length<b.length?-1:a.length>b.length?1:0;};
const SEVERITY:Readonly<Record<string,number>>={alert:0,warn:1,info:2};
const startsWithAny=(text:string,prefixes:readonly string[]):boolean=>prefixes.some(prefix=>text.startsWith(prefix));
const medianSeconds=(durations:readonly number[]|undefined):number|undefined=>{const median=leaseMedianV1(durations??[]);return median===undefined?undefined:Math.round(median/1000);};

/** ⏳️ Waiting time of every lease waiter: what the holders still need (their own time left, unknown when they report none) plus the typical hold of every waiter ahead; a waiter nobody blocks waits no time. */
function leaseEstimates(facts:FleetFactsV1):Map<string,number|null>{
 const found=new Map<string,number|null>(),leases=facts.leases;if(!leases)return found;
 const byResource=new Map<string,FleetWaiterFactV1[]>();
 for(const waiter of leases.waiters)byResource.set(waiter.resource,[...byResource.get(waiter.resource)??[],waiter]);
 for(const [resource,waiters] of byResource){
  const holders=leases.holders.filter(row=>row.resource===resource),times=holders.map(row=>row.standing?.etaMinutes===undefined?null:row.standing.etaMinutes*60),remaining=times.length===0?0:times.some(time=>time===null)?null:Math.max(...times as number[]);
  const ordered=[...waiters].sort((left,right)=>(left.position??Infinity)-(right.position??Infinity)||right.waitedSeconds-left.waitedSeconds||left.pid-right.pid);
  let ahead:number|null=0;
  for(const waiter of ordered){
   found.set(`${waiter.pid}\0${resource}`,waiter.blockers.length===0?0:remaining===null||ahead===null?null:remaining+ahead);
   const service=waiter.historyKey===undefined?undefined:medianSeconds(facts.history?.[waiter.historyKey]);
   ahead=ahead===null||service===undefined?null:ahead+service;
  }
 }
 return found;
}

/** 🧠️ Time until each memory waiter is admitted, in queue order: the grants give their memory back after the typical duration of their operation less the time they ran (a grant of an operation without history never does), a waiter is admitted once the freed memory covers its need and every waiter ahead is admitted, and its own memory comes back after its operation's typical duration. */
function capacityEstimates(facts:FleetFactsV1):Map<string,number|null>{
 const found=new Map<string,number|null>(),capacity=facts.capacity;if(!capacity)return found;
 const pending:{time:number;megabytes:number}[]=[];
 const insert=(time:number,megabytes:number):void=>{let at=pending.length;while(at>0&&(pending[at-1]!.time>time||pending[at-1]!.time===time&&pending[at-1]!.megabytes>megabytes))at--;pending.splice(at,0,{time,megabytes});};
 for(const grant of capacity.grants){const typical=medianSeconds(facts.activeMilliseconds?.[grant.operation]);if(typical!==undefined)insert(Math.max(0,typical-grant.heldSeconds),grant.reservedMegabytes);}
 let free=capacity.headroomMegabytes,now=0,unknown=false;
 for(const waiter of [...capacity.waiters].sort((left,right)=>left.position-right.position||compare(left.id,right.id))){
  if(unknown){found.set(waiter.id,null);continue;}
  const need=capacity.capacityMegabytes>0?Math.min(waiter.needMegabytes,capacity.capacityMegabytes):waiter.needMegabytes;
  while(pending.length>0&&pending[0]!.time<=now)free+=pending.shift()!.megabytes;
  while(free<need&&pending.length>0){const next=pending.shift()!;now=Math.max(now,next.time);free+=next.megabytes;while(pending.length>0&&pending[0]!.time<=now)free+=pending.shift()!.megabytes;}
  if(free<need){unknown=true;found.set(waiter.id,null);continue;}
  found.set(waiter.id,now);free-=need;
  const typical=medianSeconds(facts.activeMilliseconds?.[waiter.operation]);if(typical!==undefined)insert(now+typical,need);
 }
 return found;
}

/** 🏃️ Joins every process the ledgers know into runs: an invocation belongs to the run of its outermost known ancestor (the parent it reports, else the last of its chain), so the build that holds the memory grant and the children that hold its leases are one run. */
function buildRuns(facts:FleetFactsV1,leaseWait:Map<string,number|null>,capacityWait:Map<string,number|null>,language:FleetLanguageV1):Row[]{
 const holders=facts.leases?.holders??[],waiters=facts.leases?.waiters??[],grants=facts.capacity?.grants??[],memoryWaiters=facts.capacity?.waiters??[];
 const known=new Set<number>([...holders,...waiters,...grants,...memoryWaiters].map(row=>row.pid)),parent=new Map<number,number>();
 for(const row of holders){const standing=row.standing;if(!standing||parent.has(row.pid))continue;const up=standing.parentPid??standing.chain?.[standing.chain.length-1];if(up!==undefined)parent.set(row.pid,up);}
 const rootOf=(pid:number):number=>{let at=pid;for(let step=0;step<policy.runs.parentWalk;step++){const up=parent.get(at);if(up===undefined||up===at||!known.has(up))break;at=up;}return at;};
 const groups=new Map<number,{pids:Set<number>;holders:FleetHolderFactV1[];waiters:FleetWaiterFactV1[];grants:FleetGrantFactV1[];memoryWaiters:FleetCapacityWaiterFactV1[]}>();
 const group=(pid:number)=>{const root=rootOf(pid);let row=groups.get(root);if(!row){row={pids:new Set(),holders:[],waiters:[],grants:[],memoryWaiters:[]};groups.set(root,row);}row.pids.add(pid);return row;};
 for(const row of holders)group(row.pid).holders.push(row);
 for(const row of waiters)group(row.pid).waiters.push(row);
 for(const row of grants)group(row.pid).grants.push(row);
 for(const row of memoryWaiters)group(row.pid).memoryWaiters.push(row);
 const standings=holders.filter(row=>row.standing?.implementationDigest!==undefined&&row.standing.implementationAgeSeconds!==undefined).map(row=>row.standing!).sort((left,right)=>left.implementationAgeSeconds!-right.implementationAgeSeconds!||compare(left.implementationDigest!,right.implementationDigest!)),newest=standings[0]?.implementationDigest;
 const runs:Row[]=[];
 for(const [root,found] of groups){
  const pids=[...found.pids].sort((left,right)=>left-right),own=(rows:readonly {pid:number}[])=>[...rows].sort((left,right)=>Number(right.pid===root)-Number(left.pid===root)||left.pid-right.pid);
  const withSession=[...own(found.holders),...own(found.waiters),...own(found.grants),...own(found.memoryWaiters)] as {command?:string;session?:string;agent?:string}[];
  const command=withSession.find(row=>row.command)?.command,session=withSession.find(row=>row.session)?.session,agent=withSession.find(row=>row.agent)?.agent;
  const grant=[...found.grants].sort((left,right)=>right.heldSeconds-left.heldSeconds||left.pid-right.pid)[0];
  const standing=[...found.holders].filter(row=>row.standing!==undefined).sort((left,right)=>Number(right.mode==="exclusive")-Number(left.mode==="exclusive")||right.heldSeconds-left.heldSeconds||left.pid-right.pid)[0],detail=[...found.holders].filter(row=>row.standing?.phase!==undefined).sort((left,right)=>Number(right.mode==="exclusive")-Number(left.mode==="exclusive")||right.heldSeconds-left.heldSeconds||left.pid-right.pid)[0]?.standing;
  const waits=[...found.waiters.map(row=>({kind:"lease" as const,pid:row.pid,waited:row.waitedSeconds,subject:shortResource(row.resource),estimate:leaseWait.get(`${row.pid}\0${row.resource}`)??null,priority:row.priority})),...found.memoryWaiters.map(row=>({kind:"capacity" as const,pid:row.pid,waited:row.waitedSeconds,subject:row.operation,estimate:capacityWait.get(row.id)??null,priority:undefined}))].sort((left,right)=>right.waited-left.waited||left.pid-right.pid||compare(left.kind,right.kind));
  const ages=[...found.holders.map(row=>row.heldSeconds),...found.waiters.map(row=>row.waitedSeconds),...found.grants.map(row=>row.heldSeconds),...found.memoryWaiters.map(row=>row.waitedSeconds)];
  const observedRows=found.grants.filter(row=>row.observedMegabytes!==null),admitted=found.grants.length===0?null:found.grants.reduce((sum,row)=>sum+row.reservedMegabytes,0),observed=observedRows.length===0?null:observedRows.reduce((sum,row)=>sum+row.observedMegabytes!,0);
  const run:Row={pid:root,pids,state:waits.length===0?"running":found.holders.length+found.grants.length===0?"waiting":"blocked",ageSeconds:ages.length===0?0:Math.max(...ages)};
  if(agent!==undefined)run.agent=agent;if(session!==undefined)run.session=session;
  if(command!==undefined)run.command=command.slice(0,policy.runs.commandCharacters);
  if(grant)run.operation=grant.operation;
  const phase=detail?.phase??grant?.phase;if(phase!==undefined)run.phase=phase;
  if(detail?.done!==undefined)run.done=detail.done;if(detail?.total!==undefined)run.total=detail.total;
  const chosen=standing?.standing??detail;
  if(chosen?.etaMinutes!==undefined)run.etaSeconds=chosen.etaMinutes*60;if(chosen?.etaOverdue)run.etaOverdue=true;
  const priority=chosen?.priority??waits.find(row=>row.priority!==undefined)?.priority;if(priority!==undefined)run.priority=priority;
  if(standing?.standing){const digest=standing.standing.implementationDigest;run.implementation={state:standing.standing.state,...digest===undefined?{}:{digest:digest.slice(0,policy.digestCharacters)},...standing.standing.implementationAgeSeconds===undefined?{}:{ageSeconds:standing.standing.implementationAgeSeconds},freshness:digest===undefined?"unknown":digest===newest?"current":"older"};}
  run.memory={admittedMegabytes:admitted,observedMegabytes:observed,deltaMegabytes:admitted===null||observed===null?null:observed-admitted,jobs:found.grants.reduce((sum,row)=>sum+row.jobs,0)};
  if(waits[0])run.waitingFor={kind:waits[0].kind,subject:waits[0].subject,waitedSeconds:waits[0].waited,estimatedWaitSeconds:waits[0].estimate};
  const exclusive=[...new Map([...found.holders].filter(row=>row.mode==="exclusive").sort((left,right)=>right.heldSeconds-left.heldSeconds||compare(left.resource,right.resource)).map(row=>[row.resource,shortResource(row.resource)] as const)).values()].slice(0,policy.runs.exclusiveShown);
  run.exclusive=exclusive;
  if(found.grants.some(row=>row.lent===true))run.lent=true;
  runs.push(run);
 }
 void language;
 const order:Readonly<Record<string,number>>={running:0,blocked:1,waiting:2};
 return runs.sort((left,right)=>order[left.state]!-order[right.state]!||right.ageSeconds-left.ageSeconds||left.pid-right.pid);
}

/** 🕸️ The graph custody as the leases show it: the exclusive builder, the computers that hold claims, the slots in use and everyone waiting on one of them. */
function buildGraph(facts:FleetFactsV1,leaseWait:Map<string,number|null>):Row{
 const holders=facts.leases?.holders??[],waiters=facts.leases?.waiters??[],graph=policy.graph;
 const builder=holders.filter(row=>row.mode==="exclusive"&&startsWithAny(row.resource,graph.builderResources)).sort((left,right)=>right.heldSeconds-left.heldSeconds||left.pid-right.pid)[0];
 const waiting=waiters.filter(row=>startsWithAny(row.resource,[...graph.builderResources,...graph.claimResources,...graph.slotResources])).sort((left,right)=>right.waitedSeconds-left.waitedSeconds||left.pid-right.pid);
 const head=waiting[0];
 return {
  builder:builder===undefined?null:{pid:builder.pid,...builder.standing?.phase===undefined?{}:{phase:builder.standing.phase},...builder.standing?.done===undefined?{}:{done:builder.standing.done},...builder.standing?.total===undefined?{}:{total:builder.standing.total},heldSeconds:builder.heldSeconds,state:builder.standing?.state??"unknown",etaSeconds:builder.standing?.etaMinutes===undefined?null:builder.standing.etaMinutes*60},
  computers:new Set(holders.filter(row=>startsWithAny(row.resource,graph.claimResources)).map(row=>row.pid)).size,
  slots:new Set(holders.filter(row=>startsWithAny(row.resource,graph.slotResources)).map(row=>`${row.pid}\0${row.resource}`)).size,
  waiting:new Set(waiting.map(row=>row.pid)).size,
  longestWaitSeconds:head?.waitedSeconds??0,
  estimatedWaitSeconds:head===undefined?null:leaseWait.get(`${head.pid}\0${head.resource}`)??null,
 };
}

const fleetSection=(fact:FleetLoadFactV1):Row=>({scheduler:fact.scheduler,...fact.treeCode===undefined?{}:{treeCode:fact.treeCode},machines:[...fact.machines].sort((left,right)=>compare(left.origin,right.origin)),queued:fact.queued,executing:fact.executing,offloadedIn:fact.machines.reduce((sum,row)=>sum+row.offloadedIn,0),offloadedOut:fact.machines.reduce((sum,row)=>sum+row.offloadedOut,0),refused:fact.refused,declined:fact.offloadRejected,retried:fact.retried,cacheHit:fact.machines.reduce((sum,row)=>sum+row.cacheHit,0),cacheMiss:fact.machines.reduce((sum,row)=>sum+row.cacheMiss,0),...fact.cache===undefined?{}:{cache:fact.cache},...fact.claims===undefined?{}:{claims:fact.claims},...fact.refusals===undefined?{}:{refusals:fact.refusals},...fact.keys===undefined?{}:{keys:fact.keys}});

const casSection=(fact:FleetCasFactV1,atMs:number):Row=>{const used=fact.lastCollection?.bytes??null;return{root:fact.root,...fact.reserve===undefined?{}:{reserve:{reserveBytes:fact.reserve.reserveBytes,freeBytes:fact.reserve.freeBytes,distanceBytes:fact.reserve.freeBytes-fact.reserve.reserveBytes,...fact.reserve.keepFreeBytes===undefined?{}:{keepFreeBytes:fact.reserve.keepFreeBytes}}},usedBytes:used,usedBasisPoints:used===null||fact.effectiveCapBytes===0?null:Math.floor(used*10000/fact.effectiveCapBytes),capBytes:fact.capBytes,effectiveCapBytes:fact.effectiveCapBytes,highWatermarkBytes:fact.highWatermarkBytes,lowWatermarkBytes:fact.lowWatermarkBytes,incrementBytes:fact.incrementBytes,leases:fact.leases,lastCollection:fact.lastCollection===null?null:{atMs:fact.lastCollection.atMs,ageSeconds:Math.max(0,Math.floor((atMs-fact.lastCollection.atMs)/1000)),bytes:fact.lastCollection.bytes},...fact.holder===undefined?{}:{holder:fact.holder}};};
const retentionSection=(fact:FleetRetentionFactV1,atMs:number):Row=>({mode:fact.mode,sweptAt:fact.sweptAt,ageSeconds:fact.sweptAt===0?null:Math.max(0,Math.floor((atMs-fact.sweptAt)/1000)),entries:fact.entries,judged:fact.declared,live:fact.live,grace:fact.grace,stale:Object.values(fact.stale).reduce((sum,count)=>sum+count,0),staleByReason:fact.stale,unreached:fact.unreached,undeclared:Math.max(0,fact.entries-fact.declared),retired:fact.retired,refused:fact.refused});
const offloadSection=(fact:FleetOffloadFactV1):Row=>({local:fact.local,fleet:fact.fleet,builds:[...fact.builds].sort((left,right)=>left.pid-right.pid),out:fact.out,refused:fact.refused,fellBack:fact.fellBack,...fact.spool===undefined?{}:{spool:fact.spool},deadline:fact.reasons.deadline??0,lost:fact.reasons["operation-lost"]??0,silent:fact.reasons.silent??0,reasons:fact.reasons});
const ratesSection=(fact:FleetRatesFactV1):Row=>{
 const origins:Record<string,Record<string,readonly number[]>>={},fleet:Record<string,number[]>={};
 for(const origin of Object.keys(fact.origins).sort(compare)){origins[origin]=fact.origins[origin]!;for(const [id,values] of Object.entries(fact.origins[origin]!))fleet[id]=values.map((value,at)=>(fleet[id]?.[at]??0)+value);}
 return{windowsSeconds:[...fact.windowsSeconds],origins,fleet};
};
/** 🔕️ Why a worker went quiet, from what it published last: `consent` (its replica waits for the operating system consent to read the worktree or was denied it, or its consent door published the fault `consent-blocked`), `memory` (its warden last reported level danger or a hold) or `down` (nothing it published explains it: the machine is off, asleep, logged out or restarted). */
export const fleetOfflineCauseV1=(worker:FleetWorkerFactV1,memory:FleetWorkerMemoryV1|null|undefined):"consent"|"memory"|"down"=>worker.access!==undefined&&worker.access!==null||worker.refusal?.code==="consent-blocked"?"consent":memory!==undefined&&memory!==null&&!memory.absent&&(memory.level==="danger"||memory.hold===true)?"memory":"down";

const workersSection=(fact:FleetWorkersFactV1,memory:FleetMemoryFactV1|undefined):Row=>{const rows=[...fact.rows].sort((left,right)=>compare(left.origin,right.origin)).map(row=>({...row,memory:memory?.origins[row.origin]??null})),count=(state:string)=>rows.filter(row=>row.liveness===state).length;return{offlineSeconds:fact.offlineSeconds,counts:{ready:count("ready"),working:count("working"),idle:count("idle"),silent:count("silent"),offline:count("offline"),absent:count("absent")},rows};};

const natural=(left:string,right:string):number=>{const a=/^([a-z]*)(\d+)$/u.exec(left),b=/^([a-z]*)(\d+)$/u.exec(right);return a&&b?compare(a[1]!,b[1]!)||Number(a[2])-Number(b[2]):compare(left,right);};

const schedulerSection=(fact:FleetSchedulerFactV1):Row=>({budgetMegabytes:fact.budgetMegabytes,reservedMegabytes:fact.reservedMegabytes,running:fact.running.length,queued:fact.queued.length,waiting:fact.queued.length,longestWaitSeconds:Math.max(0,...fact.queued.map(row=>row.waitedSeconds)),sharedTickets:[...fact.running,...fact.queued].reduce((sum,row)=>sum+row.tickets-1,0),jobs:[...fact.running,...fact.queued].slice(0,policy.runs.maximumRows),agents:[...fact.agents]});

/** 🧮️ Aggregates the facts into the report: runs joined across the ledgers, the queues with their waiting-time estimates, memory admitted against really used, the Bazel servers, storage against its budgets, the sealed implementation, the last graph generation and the findings worth an agent's attention. A pure function of its arguments. */
export function summarizeFleetV1(facts:FleetFactsV1,language:FleetLanguageV1):FleetReportV1{
 const leaseWait=leaseEstimates(facts),capacityWait=capacityEstimates(facts),runs=buildRuns(facts,leaseWait,capacityWait,language),leases=facts.leases,capacity=facts.capacity,atMs=facts.atMs;
 const grants=capacity?.grants??[],observedGrants=grants.filter(row=>row.observedMegabytes!==null);
 const memory:Row={totalMegabytes:facts.host?.totalMegabytes??0,availableMegabytes:facts.host?.availableMegabytes??0,floorMegabytes:capacity?.floorMegabytes??0,spareMegabytes:capacity?.headroomMegabytes??0,pressure:facts.host?.pressure??"normal",swapUsedMegabytes:facts.host?.swapUsedMegabytes??null,load:facts.host?.load??null,sampleAgeSeconds:facts.host?.ageSeconds??null,cores:facts.host?.cores??null,admittedMegabytes:grants.reduce((sum,row)=>sum+row.reservedMegabytes,0),observedMegabytes:observedGrants.reduce((sum,row)=>sum+row.observedMegabytes!,0),unobservedGrants:grants.length-observedGrants.length,overReservedMegabytes:observedGrants.reduce((sum,row)=>sum+Math.max(0,row.reservedMegabytes-row.observedMegabytes!),0),underReservedMegabytes:observedGrants.reduce((sum,row)=>sum+Math.max(0,row.observedMegabytes!-row.reservedMegabytes),0),grants:grants.length,waiters:capacity?.waiters.length??0,...facts.memory===undefined?{}:{warden:facts.memory.local}};
 const byResource=new Map<string,{waiters:FleetWaiterFactV1[]}>();
 for(const waiter of leases?.waiters??[]){const row=byResource.get(waiter.resource)??{waiters:[]};row.waiters.push(waiter);byResource.set(waiter.resource,row);}
 const queues=[...byResource].map(([resource,row])=>({resource,longest:Math.max(...row.waiters.map(waiter=>waiter.waitedSeconds)),waiters:[...row.waiters].sort((left,right)=>(left.position??Infinity)-(right.position??Infinity)||right.waitedSeconds-left.waitedSeconds||left.pid-right.pid)})).sort((left,right)=>right.longest-left.longest||compare(left.resource,right.resource));
 const leaseQueues=queues.slice(0,policy.queues.maximumLeaseQueues).map(queue=>({resource:shortResource(queue.resource),class:queue.waiters[0]!.class,holders:(leases?.holders??[]).filter(row=>row.resource===queue.resource).sort((left,right)=>right.heldSeconds-left.heldSeconds||left.pid-right.pid).map(row=>({pid:row.pid,mode:row.mode,heldSeconds:row.heldSeconds,etaSeconds:row.standing?.etaMinutes===undefined?null:row.standing.etaMinutes*60,...row.standing===undefined?{}:{state:row.standing.state}})),waiters:queue.waiters.map(row=>({pid:row.pid,mode:row.mode,position:row.position??null,waitedSeconds:row.waitedSeconds,...row.priority===undefined?{}:{priority:row.priority},estimatedWaitSeconds:leaseWait.get(`${row.pid}\0${row.resource}`)??null}))}));
 const bazelSlots=facts.bazel?.slots??[],prefix=facts.bazel?.slotPrefix??"",slotHolders=new Map<string,number>();
 for(const row of leases?.holders??[])if(prefix!==""&&row.resource.startsWith(prefix)&&row.mode==="exclusive")slotHolders.set(row.resource.slice(prefix.length),row.pid);
 const servers=[...bazelSlots].sort((left,right)=>natural(left.slot,right.slot)).map(row=>({slot:row.slot,live:row.pid!==null,held:slotHolders.has(row.slot),pid:row.pid,holderPid:slotHolders.get(row.slot)??null,treeMegabytes:row.treeMegabytes,...row.key===undefined?{}:{key:row.key},...row.usedAt===undefined?{}:{usedAt:row.usedAt},...row.agent===undefined?{}:{agent:row.agent}}));
 const storage=facts.storage;
 const images=[...storage?.images??[]].sort((left,right)=>compare(left.id,right.id)).map(row=>({...row,usedBasisPoints:row.usedBytes===null||row.capacityBytes===null||row.capacityBytes===0?null:Math.floor(row.usedBytes*10000/row.capacityBytes)}));
 const sealedEntries=(facts.sealed?.entries??[]).map(row=>({entry:row.entry,digest:row.digest.slice(0,policy.digestCharacters),files:row.files,bytes:row.bytes,promotedAtMs:row.promotedAtMs,ageSeconds:Math.max(0,Math.floor((atMs-row.promotedAtMs)/1000)),fresh:row.fresh,changed:row.changed,...row.blocked===undefined?{}:{blocked:row.blocked},...row.last===undefined?{}:{last:row.last}})).sort((left,right)=>compare(left.entry,right.entry));
 const generation=facts.generation===undefined?null:{number:facts.generation.number,built:facts.generation.built,owners:facts.generation.owners,implementation:facts.generation.implementation.slice(0,policy.digestCharacters),publishedAtMs:facts.generation.publishedAtMs,ageSeconds:facts.generation.publishedAtMs===null?null:Math.max(0,Math.floor((atMs-facts.generation.publishedAtMs)/1000)),verified:facts.generation.verified===null?null:{atMs:facts.generation.verified.atMs,ageSeconds:Math.max(0,Math.floor((atMs-facts.generation.verified.atMs)/1000)),covered:facts.generation.verified.covered,count:facts.generation.verified.count,basisPoints:facts.generation.verified.count===0?0:Math.floor(facts.generation.verified.covered*10000/facts.generation.verified.count)}};
 const findings:FleetFindingV1[]=[],say=(id:string,severity:"alert"|"warn"|"info",subject:string,values:Record<string,string|number>)=>{findings.push({id,severity,subject,values,text:fleetTextV1(language,`finding.${id}`,values)});};
 for(const cycle of leases?.cycles??[])say("cycle","alert",cycle,{subject:cycle});
 const seen=new Set<string>();
 for(const row of [...leases?.holders??[]].sort((left,right)=>left.pid-right.pid||compare(left.resource,right.resource))){
  const state=row.standing?.state,key=`${row.pid}\0${state}`;
  if((state==="stuck"||state==="stale")&&!seen.has(key)){seen.add(key);
   if(state==="stuck")say("holder-stuck","alert",`pid ${row.pid}`,{pid:row.pid,resource:shortResource(row.resource),minutes:Math.floor(((row.standing?.silentSeconds??0)+30)/60)});
   else say("holder-stale","warn",`pid ${row.pid}`,{pid:row.pid,resource:shortResource(row.resource),ids:(row.standing?.staleIds??[]).join(", ")});}
 }
 if(facts.host?.pressure!==undefined&&facts.host.pressure!=="normal")say("memory-pressure",facts.host.pressure==="critical"?"alert":"warn","host",{pressure:facts.host.pressure});
 if(facts.host!==undefined&&facts.host.ageSeconds>policy.findings.sampleStaleSeconds)say("sample-stale","warn","host",{age:fleetDurationV1(language,facts.host.ageSeconds)});
 for(const row of [...grants].sort((left,right)=>left.pid-right.pid||compare(left.id,right.id)))if(row.observedMegabytes!==null&&row.reservedMegabytes>0&&row.observedMegabytes*10000>row.reservedMegabytes*policy.findings.underReservedBasisPoints)say("under-reserved","warn",`pid ${row.pid}`,{pid:row.pid,observed:row.observedMegabytes,reserved:row.reservedMegabytes});
 for(const row of [...capacity?.waiters??[]].sort((left,right)=>left.position-right.position))if(row.waitedSeconds>=policy.findings.capacityWaitSeconds)say("capacity-wait","warn",`pid ${row.pid}`,{pid:row.pid,waited:fleetDurationV1(language,row.waitedSeconds),operation:row.operation,need:row.needMegabytes});
 const waited=new Map<string,FleetWaiterFactV1>();
 for(const row of leases?.waiters??[]){const key=`${row.pid}\0${row.resource}`;if(row.waitedSeconds>=policy.findings.leaseWaitSeconds&&(waited.get(key)?.waitedSeconds??-1)<row.waitedSeconds)waited.set(key,row);}
 for(const row of [...waited.values()].sort((left,right)=>right.waitedSeconds-left.waitedSeconds||left.pid-right.pid))say("lease-wait","warn",`pid ${row.pid}`,{pid:row.pid,waited:fleetDurationV1(language,row.waitedSeconds),resource:shortResource(row.resource)});
 if(storage){
  if(storage.hostFreeBytes!==null&&storage.hostFreeBytes<storage.hostFreeFloorBytes)say("disk-low","alert","host",{free:gib(storage.hostFreeBytes),floor:gib(storage.hostFreeFloorBytes)});
  if(storage.machine.overBytes>0)say("disk-over-budget","warn","machine",{over:gib(storage.machine.overBytes)});
  for(const row of images)if(row.usedBasisPoints!==null&&row.usedBasisPoints>=policy.findings.imageFullBasisPoints)say("image-full","warn",row.id,{id:row.id,percent:Math.floor(row.usedBasisPoints/100)});
 }
 if(facts.cas?.reserve!==undefined&&facts.cas.lastCollection!==null){
  const cas=facts.cas,margin=casStoreMarginV1({usedBytes:cas.lastCollection!.bytes,capBytes:cas.effectiveCapBytes,freeBytes:cas.reserve!.freeBytes,reserveBytes:cas.reserve!.reserveBytes},CAS_ADMISSION_V1);
  if(margin!=="ok")say(margin==="over"?"cas-over-cap":"cas-near-cap",margin==="over"?"alert":"warn","host-store",{used:gib(cas.lastCollection!.bytes),cap:gib(cas.effectiveCapBytes),free:gib(cas.reserve!.freeBytes),reserve:gib(cas.reserve!.reserveBytes),holder:cas.holder===undefined?"?":`${cas.holder.kind} ${cas.holder.label}`,holderSize:cas.holder===undefined?"?":gib(cas.holder.bytes)});
 }
 for(const row of sealedEntries){
  if(row.blocked)say("sealed-blocked","alert",row.entry,{entry:row.entry,first:row.blocked.first??`${row.blocked.rows}`});
  else if(row.fresh===false)say("sealed-drifted","info",row.entry,{entry:row.entry,changed:row.changed});
 }
 for(const machine of facts.fleet?.machines??[]){
  const recent=(id:string):number=>facts.rates?.origins[machine.origin]?.[id]?.[0]??0,window=fleetDurationV1(language,facts.rates?.windowsSeconds[0]??0),denied=recent("cache.skip.upload-expired-denied"),readOnly=recent("cache.skip.read-only");
  if(denied>0)say("unit-cache-denied","alert",machine.origin,{origin:machine.origin,count:denied,window});
  if(readOnly>0)say("unit-cache-read-only","warn",machine.origin,{origin:machine.origin,count:readOnly,window});
 }
 for(const diff of facts.fleet?.keys?.diffs??[])if(diff.sameSource)say("unit-key-machine-dependent","warn",diff.crate,{crate:diff.crate,origins:diff.origins.join(","),components:diff.differs.join(",")});
 const crashGroups=new Map<string,{role:string;refusal:string;origins:string[]}>(),healGroups=new Map<string,{count:number;repeated:boolean;origins:string[]}>(),healWindow=fleetDurationV1(language,policy.readers.healWindowSeconds),healFailures:{origin:string;action:string;attempts:number;reason:string}[]=[];
 for(const worker of facts.workers?.rows??[]){
  const seen=Math.min(worker.recordAgeSeconds??Infinity,worker.heartbeatAgeSeconds??Infinity),values={origin:worker.origin,age:fleetDurationV1(language,Number.isFinite(seen)?seen:0),recorded:worker.recorded??"-",stage:worker.stage??"-"};
  if(worker.liveness==="offline")say(`worker-offline-${fleetOfflineCauseV1(worker,facts.memory?.origins[worker.origin])}`,seen>=policy.findings.workerOfflineAlertSeconds?"alert":"warn",worker.origin,values);
  else if(worker.liveness==="silent"&&(worker.crashLoops??[]).length===0)say("worker-silent","warn",worker.origin,{...values,age:fleetDurationV1(language,worker.recordAgeSeconds??0)});
  else if(worker.liveness==="absent"&&(worker.heartbeatAgeSeconds===null||worker.heartbeatAgeSeconds>=facts.workers!.offlineSeconds))say("worker-absent","info",worker.origin,{origin:worker.origin});
  const diskLevel=fleetWorkerDiskLevelV1(worker.disk);
  if(diskLevel==="low"||diskLevel==="critical"){const disk=worker.disk!;say("worker-disk-low",diskLevel==="critical"?"alert":"warn",worker.origin,{origin:worker.origin,free:formatDiskBytesV1(disk.freeBytes),total:formatDiskBytesV1(disk.totalBytes),threshold:formatDiskBytesV1(diskLevel==="critical"?policy.findings.workerDiskCriticalBytes:policy.findings.workerDiskLowBytes),images:formatDiskBytesV1(disk.imagesBytes),tickets:formatDiskBytesV1(disk.ticketOutputBytes),largest:disk.largest===null?"-":`${disk.largest.name} ${formatDiskBytesV1(disk.largest.bytes)}`});}
  const refused=(["cache.refused.unauthorized","cache.refused.forbidden"] as const).reduce((sum,id)=>sum+(facts.rates?.origins[worker.origin]?.[id]?.[0]??0),0);
  if(refused>=policy.findings.workerCacheRefusedMinimum)say(worker.tree?.verdict==="retired"?"worker-cache-refused-retired":"worker-cache-refused","warn",worker.origin,{origin:worker.origin,refused,window:fleetDurationV1(language,facts.rates!.windowsSeconds[0]!)});
  for(const loop of worker.crashLoops??[]){const key=`${loop.role}\0${loop.refusal}`;crashGroups.set(key,{role:loop.role,refusal:loop.refusal,origins:[...crashGroups.get(key)?.origins??[],worker.origin]});}
  let heldCount=0,reassertCount=0;
  for(const heal of worker.heals??[]){
   const later=(worker.heals??[]).some(other=>other.action===heal.action&&other.outcome==="done"&&other.atMs>heal.atMs);
   if(policy.findings.heldActions.includes(heal.action)||policy.findings.reassertActions.includes(heal.action)){if(heal.outcome==="done"){if(policy.findings.heldActions.includes(heal.action))heldCount+=heal.count;else reassertCount+=heal.count;}else if(!later)healFailures.push({origin:worker.origin,action:heal.action,attempts:heal.count,reason:heal.reason===""?"-":heal.reason});}
   else if(heal.outcome==="done"){const group=healGroups.get(heal.action)??{count:0,repeated:false,origins:[]};healGroups.set(heal.action,{count:group.count+heal.count,repeated:group.repeated||heal.count>=policy.findings.healRepeatedMinimum,origins:[...group.origins,heal.count>1?`${worker.origin} x${heal.count}`:worker.origin]});}
   else if(!later)healFailures.push({origin:worker.origin,action:heal.action,attempts:heal.count,reason:heal.reason===""?"-":heal.reason});
  }
  if(heldCount>0)say("worker-publish-held","warn",worker.origin,{origin:worker.origin,count:heldCount,window:healWindow});
  const rebaselines=(worker.heals??[]).filter(heal=>heal.action==="rebaseline"&&heal.outcome==="done").reduce((sum,heal)=>sum+heal.count,0);
  if(reassertCount>0)say(rebaselines>0?"worker-stale-reassert-rebaselined":"worker-stale-reassert","warn",worker.origin,{origin:worker.origin,count:reassertCount,window:healWindow,...rebaselines>0?{rebaselines}:{}});
  const wedgedHeals=(worker.heals??[]).filter(heal=>policy.findings.wedgedActions.includes(heal.action));
  if(wedgedHeals.length>0){const actions=[...new Set(wedgedHeals.map(heal=>heal.action))].sort(compare);say("worker-replica-wedged",actions.length>1?"alert":"warn",worker.origin,{origin:worker.origin,actions:actions.join(", "),attempts:wedgedHeals.reduce((sum,heal)=>sum+heal.count,0),window:healWindow});}
  const host=worker.hostName;
  if(host!==undefined&&host!==null&&(host.state==="duplicate"||host.state==="named-as"))say(`worker-host-name-${host.state}`,"warn",worker.origin,{origin:worker.origin,label:host.label??"-",others:host.others.join(", ")});
 }
 for(const group of [...crashGroups.values()].sort((left,right)=>compare(left.role,right.role)||compare(left.refusal,right.refusal))){const origins=[...group.origins].sort(compare),refusal=group.refusal===""?"-":group.refusal;say("worker-sidecar-crashloop","alert",`${group.role}: ${refusal}`,{role:group.role,refusal,count:origins.length,origins:origins.join(", "),fix:fleetTextV1(language,/policy/iu.test(group.refusal)?"workers.crashloop.fix.policy":"workers.crashloop.fix.other")});}
 for(const [action,group] of [...healGroups].sort((left,right)=>compare(left[0],right[0])))say("worker-auto-healed",group.repeated?"warn":"info",action,{action,count:group.count,origins:group.origins.sort(compare).join(", "),window:healWindow});
 for(const row of healFailures.sort((left,right)=>compare(left.origin,right.origin)||compare(left.action,right.action)))say("worker-heal-failed","alert",`${row.origin}: ${row.action}`,{origin:row.origin,action:row.action,attempts:row.attempts,reason:row.reason,window:healWindow});
 const gone=(facts.workers?.rows??[]).filter(worker=>worker.liveness==="offline"||worker.liveness==="silent"),here=(facts.workers?.rows??[]).filter(worker=>worker.liveness==="ready"||worker.liveness==="working"||worker.liveness==="idle").length;
 if(gone.length>0)say("workers-missing",gone.some(worker=>worker.liveness==="offline"&&Math.min(worker.recordAgeSeconds??Infinity,worker.heartbeatAgeSeconds??Infinity)>=policy.findings.workerOfflineAlertSeconds)?"alert":"warn","fleet",{expected:gone.length+here,present:here,missing:gone.map(worker=>worker.origin).sort(compare).join(", ")});
 const wardens=new Map<string,FleetWorkerMemoryV1>(),staleSeconds=policy.findings.workerMemoryStaleSeconds,local=facts.memory?.local??null;
 for(const [origin,row] of Object.entries(facts.memory?.origins??{}))if(row!==null)wardens.set(origin,row);
 if(local!==null&&!wardens.has(local.origin))wardens.set(local.origin,local);
 for(const [origin,row] of [...wardens].sort((left,right)=>compare(left[0],right[0]))){
  if(row.absent||row.ageSeconds>staleSeconds)continue;
  const level=fleetTextV1(language,`workers.level.${row.level}`);
  if(row.level==="guard"||row.level==="danger")say("worker-memory-tight",row.level==="danger"?"alert":"warn",origin,{origin,level,available:row.availableMegabytes!,guard:row.guardMegabytes!,danger:row.dangerMegabytes!,swap:row.swapUsedMegabytes??"?",pressure:row.pressure!});
  const counters=row.counters!;
  const recent=facts.rates?.origins[origin]?.["warden.cancelled"]?.[0]??0;
  if(recent>0)say("worker-warden-intervened","alert",origin,{origin,recent,window:fleetDurationV1(language,facts.rates!.windowsSeconds[0]!),suspended:counters.suspended,resumed:counters.resumed,cancelled:counters.cancelled,alarm:row.lastAlarm===null?"-":row.lastAlarm.text[language]});
  if(row.mode==="observe")say("worker-warden-observing","info",origin,{origin,level});
  if(row.swapUsedMegabytes!==null&&row.totalMegabytes!==null&&row.swapUsedMegabytes*10000>row.totalMegabytes*policy.findings.workerSwapWarnBasisPoints)say("worker-swap-high","warn",origin,{origin,swap:row.swapUsedMegabytes,percent:Math.floor(row.swapUsedMegabytes*100/row.totalMegabytes),total:row.totalMegabytes});
  if(row.overhead!==null&&row.overhead.cpuBasisPoints>policy.findings.wardenOverheadBasisPoints)say("worker-warden-overhead","warn",origin,{origin,percent:Math.floor(row.overhead.cpuBasisPoints/100),tick:Math.floor(row.overhead.tickMillisecondsP95+0.5),resident:Math.floor(row.overhead.residentMegabytes+0.5)});
 }
 const memoryIncomplete=facts.sources.some(source=>source.id==="memory"&&!source.ok);
 if(facts.memory!==undefined)for(const worker of facts.workers?.rows??[]){
  if(worker.liveness!=="working"&&worker.liveness!=="ready"&&worker.liveness!=="idle")continue;
  const row=wardens.get(worker.origin);
  if(row===undefined&&memoryIncomplete)continue;
  const reason=row===undefined?fleetTextV1(language,"workers.warden.missing"):row.absent?fleetTextV1(language,"workers.warden.absent"):row.ageSeconds>staleSeconds?fleetTextV1(language,"workers.warden.stale",{age:fleetDurationV1(language,row.ageSeconds)}):null;
  if(reason!==null)say("worker-warden-absent","warn",worker.origin,{origin:worker.origin,reason});
 }
 for(const row of facts.backlog?.over??[])say("replica-backlog","warn",row.origin,{origin:row.origin,events:row.events,bound:row.bound,source:row.source,share:row.share});
 for(const row of facts.backlog?.toolOutput??[])say("ticket-tool-output","info",row.path,{path:row.path,megabytes:(row.bytes/1048576).toFixed(1),rewrites:row.rewrites,hours:row.hours,folder:"🗑️generated"});
 const missing=facts.missingTargets;
 for(const row of missing?.rows??[])say(row.operation===undefined?"missing-target":row.operation==="put"?"missing-target-sent":"missing-target-deleted","warn",row.target.split("/").slice(-3).join("/"),{importer:row.importer,target:row.target,others:row.others,origin:missing!.origin,holder:row.holder??"",age:fleetDurationV1(language,missing!.ageSeconds)});
 if(missing!==undefined&&missing.total>missing.rows.length)say("missing-targets-more","info",missing.origin,{origin:missing.origin,total:missing.total,shown:missing.rows.length});
 if(missing!==undefined&&missing.ageSeconds>missingTargets.limits.staleHours*3600)say("missing-targets-stale","warn",missing.origin,{origin:missing.origin,age:fleetDurationV1(language,missing.ageSeconds)});
 for(const source of facts.sources)if(!source.ok)say("source-failed","warn",source.id,{section:source.id,reason:source.error??"?"});
 findings.sort((left,right)=>SEVERITY[left.severity]!-SEVERITY[right.severity]!||compare(left.id,right.id)||compare(left.subject,right.subject));
 const kept=findings.slice(0,policy.findings.maximum);
 const count=(state:string)=>runs.filter(row=>row.state===state).length;
 return Object.freeze({
  version:1,atMs,workspace:facts.workspace,
  summary:{running:count("running"),blocked:count("blocked"),waiting:count("waiting"),alerts:findings.filter(row=>row.severity==="alert").length,warnings:findings.filter(row=>row.severity==="warn").length},
  memory,runs:runs.slice(0,policy.runs.maximumRows),
  queues:{graph:buildGraph(facts,leaseWait),capacity:{floorMegabytes:capacity?.floorMegabytes??0,spareMegabytes:capacity?.headroomMegabytes??0,grants:grants.length,waiters:[...capacity?.waiters??[]].sort((left,right)=>left.position-right.position).map(row=>({id:row.id,pid:row.pid,operation:row.operation,needMegabytes:row.needMegabytes,waitedSeconds:row.waitedSeconds,reason:row.reason,reasonText:row.reasonText,position:row.position,estimatedWaitSeconds:capacityWait.get(row.id)??null}))},leases:leaseQueues,leasesOmitted:Math.max(0,queues.length-leaseQueues.length)},
  bazel:{slots:servers.length,live:servers.filter(row=>row.live).length,held:servers.filter(row=>row.held).length,rssMegabytes:servers.reduce((sum,row)=>sum+(row.treeMegabytes??0),0),servers},
  storage:{hostFreeBytes:storage?.hostFreeBytes??null,hostFreeFloorBytes:storage?.hostFreeFloorBytes??0,machine:storage?.machine??{totalBytes:0,effectiveTotalBytes:0,usedBytes:0,footprintBytes:0,overBytes:0,evictBytes:0,blockedBytes:0,source:"default"},overAreas:[...storage?.overAreas??[]].sort(compare),images},
  sealed:{mode:facts.sealed?.mode??"live",drifted:sealedEntries.filter(row=>row.fresh===false).length,blocked:sealedEntries.filter(row=>row.blocked!==undefined).length,entries:sealedEntries},
  generation,...facts.scheduler===undefined?{}:{scheduler:schedulerSection(facts.scheduler)},...facts.fleet===undefined?{}:{fleet:fleetSection(facts.fleet)},...facts.workers===undefined?{}:{workers:workersSection(facts.workers,facts.memory)},...facts.cas===undefined?{}:{cas:casSection(facts.cas,atMs)},...facts.broken===undefined?{}:{broken:facts.broken as unknown as Row},...facts.health===undefined?{}:{health:facts.health as unknown as Row},...facts.fleet===undefined?{}:{retention:facts.fleet.retention===undefined?null:retentionSection(facts.fleet.retention,atMs)},...facts.offload===undefined?{}:{offload:offloadSection(facts.offload)},...facts.rates===undefined?{}:{rates:ratesSection(facts.rates)},findings:kept,sources:facts.sources,
 }) as FleetReportV1;
}

/** ✅️ Checks a report against its own closed schema; the empty list means valid. */
export function validateFleetReportV1(report:unknown):readonly string[]{
 return validateJsonSchemaSubset(schema.definitions.Report as never,report,schema as never).map(error=>String(typeof error==="string"?error:(error as {message?:string}).message??JSON.stringify(error)));
}
/** 🔍️ Checks facts against their closed schema; the empty list means valid. */
export function validateFleetFactsV1(facts:unknown):readonly string[]{
 return validateJsonSchemaSubset(schema.definitions.Facts as never,facts,schema as never).map(error=>String(typeof error==="string"?error:(error as {message?:string}).message??JSON.stringify(error)));
}

const clock=(atMs:number):string=>{const date=new Date(atMs),pad=(value:number)=>String(value).padStart(2,"0");return `${pad(date.getHours())}:${pad(date.getMinutes())}:${pad(date.getSeconds())}`;};
/** 🏷️ The name a command is known by: the first word without its directory, nothing for a hash. */
const commandName=(command:string|undefined):string=>{const word=command?.split(/\s+/u)[0]?.split("/").pop()??"";return /^[0-9a-f]{16,}$/u.test(word)||word===""?"-":word.slice(0,policy.runs.whatCharacters);};
const counter=(row:Row):string=>row.done===undefined?"":row.total===undefined?` ${row.done}`:` ${row.done}/${row.total}`;

/** 📇️ The default view of `repo fleet status`: the detail report folded to what an agent acts on, derived from it alone (nothing is read again), so the summary is always derivable from the detail. Totals per window, per-origin counters only where anomalous, findings grouped by id with counts and subjects, workers that need a look as rows and the healthy ones as one list. The closed schema `Summary` is validated before it is printed.
 * @see ./🧬️schema/🔣️.json `Summary`, `Selection` and the `summary` policy */
export type FleetSummaryV1=Readonly<{version:1;view:"summary";atMs:number;workspace:string}&Record<string,any>>;
const SUMMARY=policy.summary,scalar=(value:unknown):boolean=>value===null||typeof value!=="object",positive=(values:readonly number[]):boolean=>values.some(value=>value>0);
const rateRank=(left:readonly [string,readonly number[]],right:readonly [string,readonly number[]]):number=>right[1][0]!-left[1][0]!||right[1][right[1].length-1]!-left[1][left[1].length-1]!||compare(left[0],right[0]);
const cut=(text:string,limit:number):string=>Array.from(text).length>limit?Array.from(text).slice(0,limit-1).join("")+"…":text;
const runWho=(run:Row):string=>(run.agent??run.session?.slice(run.session.indexOf(".")+1)??"-").slice(0,policy.runs.whoCharacters);
const runWhat=(run:Row):string=>run.operation??(commandName(run.command)!=="-"?commandName(run.command):run.exclusive?.[0]?.split(":")[0]?.slice(0,policy.runs.whatCharacters)??"-");

/** 🧮️ Folds a detail report to the summary; `limit` bounds the run rows. */
export function summarizeFleetReportV1(report:FleetReportV1,limit:number=20):FleetSummaryV1{
 const memory={...report.memory} as Row;delete memory.warden;
 const runs={count:report.runs.length,rows:(report.runs as Row[]).slice(0,limit).map(run=>({pid:run.pid,state:run.state,who:runWho(run),what:runWhat(run),...run.phase===undefined?{}:{phase:cut(run.phase,SUMMARY.phaseCharacters)},...run.done===undefined?{}:{done:run.done},...run.total===undefined?{}:{total:run.total},...run.etaSeconds===undefined?{}:{etaSeconds:run.etaSeconds},ageSeconds:run.ageSeconds,...run.priority===undefined?{}:{priority:run.priority},...run.waitingFor===undefined?{}:{waiting:{kind:run.waitingFor.kind,waitedSeconds:run.waitingFor.waitedSeconds}}}))};
 const graph=report.queues.graph,queues={graph:{builder:graph.builder,computers:graph.computers,slots:graph.slots,waiting:graph.waiting,longestWaitSeconds:graph.longestWaitSeconds},capacity:{grants:report.queues.capacity.grants,waiters:report.queues.capacity.waiters.length,floorMegabytes:report.queues.capacity.floorMegabytes,spareMegabytes:report.queues.capacity.spareMegabytes},leases:(report.queues.leases as Row[]).map(queue=>({resource:queue.resource,class:queue.class,holders:queue.holders.length,waiters:queue.waiters.length,longestWaitSeconds:Math.max(0,...queue.waiters.map((waiter:Row)=>waiter.waitedSeconds))})),leasesOmitted:report.queues.leasesOmitted};
 const bazel={slots:report.bazel.slots,live:report.bazel.live,held:report.bazel.held,rssMegabytes:report.bazel.rssMegabytes};
 const storage={hostFreeBytes:report.storage.hostFreeBytes,hostFreeFloorBytes:report.storage.hostFreeFloorBytes,overBytes:report.storage.machine.overBytes,fullImages:(report.storage.images as Row[]).filter(image=>image.usedBasisPoints!==null&&image.usedBasisPoints>=policy.findings.imageShownBasisPoints).map(image=>({id:image.id,usedBasisPoints:image.usedBasisPoints}))};
 const sealed={mode:report.sealed.mode,entries:report.sealed.entries.length,drifted:report.sealed.drifted,blocked:report.sealed.blocked};
 const generation=report.generation===null?null:{number:report.generation.number,ageSeconds:report.generation.ageSeconds,owners:report.generation.owners,dirty:report.generation.built.dirty,verifiedBasisPoints:report.generation.verified?.basisPoints??null};
 const groups=new Map<string,{id:string;severity:string;subjects:string[];count:number;text:string}>();
 for(const finding of report.findings){const key=`${finding.severity}\0${finding.id}`,group=groups.get(key)??{id:finding.id,severity:finding.severity,subjects:[],count:0,text:finding.text};group.count++;if(!group.subjects.includes(finding.subject))group.subjects.push(finding.subject);groups.set(key,group);}
 const findings=[...groups.values()].map(group=>({id:group.id,severity:group.severity,count:group.count,subjects:group.subjects.slice(0,SUMMARY.maximumSubjects),more:Math.max(0,group.subjects.length-SUMMARY.maximumSubjects),text:cut(group.text,SUMMARY.textCharacters)}));
 const failed=report.sources.filter(row=>!row.ok).map(row=>({id:row.id,...row.error===undefined?{}:{error:cut(row.error,SUMMARY.textCharacters)}})),sources={count:report.sources.length,milliseconds:report.sources.reduce((sum,row)=>sum+row.milliseconds,0),failed};
 const result:Record<string,any>={version:1,view:"summary",atMs:report.atMs,workspace:report.workspace,summary:report.summary,memory,runs,queues,bazel,storage,sealed,generation};
 if(report.scheduler!==undefined){const scheduler=report.scheduler as Row;result.scheduler={running:scheduler.running,queued:scheduler.queued,reservedMegabytes:scheduler.reservedMegabytes,budgetMegabytes:scheduler.budgetMegabytes,sharedTickets:scheduler.sharedTickets,longestWaitSeconds:scheduler.longestWaitSeconds};}
 if(report.fleet!==undefined){
  const fleet=report.fleet as Row,machines=fleet.machines as Row[],attention=machines.filter(machine=>machine.pressure!=="normal"||machine.worker==="refusing"||!machine.headroom||machine.why!==undefined||fleet.treeCode!==undefined&&machine.code!==undefined&&machine.code!==fleet.treeCode).map(machine=>({origin:machine.origin,worker:machine.worker,pressure:machine.pressure,headroom:machine.headroom,...machine.why===undefined?{}:{why:machine.why.code},...fleet.treeCode===undefined||machine.code===undefined||machine.code===fleet.treeCode?{}:{code:machine.code}}));
  result.fleet={machines:machines.length,queued:fleet.queued,executing:fleet.executing,offloadedIn:fleet.offloadedIn,offloadedOut:fleet.offloadedOut,refused:fleet.refused,declined:fleet.declined,retried:fleet.retried,cacheHit:fleet.cacheHit,cacheMiss:fleet.cacheMiss,...fleet.treeCode===undefined?{}:{treeCode:fleet.treeCode},...fleet.cache===undefined?{}:{cache:fleet.cache},...fleet.claims===undefined?{}:{claims:fleet.claims},...fleet.keys===undefined?{}:{keys:{origins:fleet.keys.origins,units:fleet.keys.units,differing:fleet.keys.diffs.length,dependent:fleet.keys.diffs.filter((row:Row)=>row.sameSource).length}},attention};
 }
 if(report.workers!==undefined){
  const rows=report.workers.rows as Row[],needs=(row:Row):boolean=>row.liveness!=="ready"||row.refusal!==null||row.fault!==null||row.tree!==undefined&&row.tree!==null&&row.tree.verdict!=="ok"||row.memory!==null&&!row.memory.absent&&row.memory.level!=="calm"||["low","critical"].includes(fleetWorkerDiskLevelV1(row.disk));
  result.workers={counts:report.workers.counts,rows:rows.filter(needs).map(row=>({origin:row.origin,liveness:row.liveness,stage:row.stage,stageIndex:row.stageIndex,stageCount:row.stageCount,attempts:row.attempts,recordAgeSeconds:row.recordAgeSeconds,refusal:row.refusal===null?null:row.refusal.code,fault:row.fault,tree:row.tree===undefined||row.tree===null?null:row.tree.verdict,level:row.memory===null||row.memory.absent?null:row.memory.level,availableMegabytes:row.memory===null||row.memory.absent?null:row.memory.availableMegabytes,totalMegabytes:row.memory===null||row.memory.absent?null:row.memory.totalMegabytes,swapUsedMegabytes:row.memory===null||row.memory.absent?null:row.memory.swapUsedMegabytes,failed:row.recent===undefined||row.recent===null?null:row.recent.failed,...row.disk===undefined||row.disk===null?{}:{diskFreeBytes:row.disk.freeBytes},...row.collect===undefined||row.collect===null?{}:{collectAgeSeconds:row.collect.ageSeconds,collectFreedBytes:row.collect.bytes}})),healthy:rows.filter(row=>!needs(row)).map(row=>row.origin)};
 }
 if(report.cas!==undefined)result.cas=report.cas;
 if(report.broken!==undefined){const broken=report.broken as Row;result.broken={...broken,rows:(broken.rows as Row[]).filter(row=>row.status==="broken").slice(0,10)};}
 if(report.health!==undefined){const health=report.health as Row;result.health={...health,rows:(health.rows as Row[]).filter(row=>row.status==="broken").slice(0,10)};}
 if(report.retention!==undefined)result.retention=report.retention;
 if(report.offload!==undefined){const offload=report.offload as Row;result.offload={local:offload.local,fleet:offload.fleet,out:offload.out,refused:offload.refused,fellBack:offload.fellBack,deadline:offload.deadline,lost:offload.lost,silent:offload.silent,reasons:Object.fromEntries(Object.entries(offload.reasons as Record<string,number>).filter(([,count])=>count>0).sort((left,right)=>right[1]-left[1]||compare(left[0],right[0]))),...offload.spool===undefined?{}:{spool:offload.spool}};}
 if(report.rates!==undefined){
  const rates=report.rates as Row,anomalous=new Set<string>(SUMMARY.anomalousMetrics),totals=Object.entries(rates.fleet as Record<string,number[]>).filter(([,values])=>positive(values)).sort(rateRank),origins:Record<string,Record<string,number[]>>={};
  let omitted=totals.length-Math.min(totals.length,SUMMARY.maximumFleetMetrics);
  for(const [origin,metrics] of Object.entries(rates.origins as Record<string,Record<string,number[]>>)){
   const rows=Object.entries(metrics).filter(([id,values])=>anomalous.has(id)&&(values[0]??0)>0).sort(rateRank);
   if(rows.length===0)continue;
   origins[origin]=Object.fromEntries(rows.slice(0,SUMMARY.maximumOriginMetrics));omitted+=Math.max(0,rows.length-SUMMARY.maximumOriginMetrics);
  }
  result.rates={windowsSeconds:rates.windowsSeconds,fleet:Object.fromEntries(totals.slice(0,SUMMARY.maximumFleetMetrics)),origins,omitted};
 }
 result.findings=findings;result.sources=sources;
 return Object.freeze(result) as FleetSummaryV1;
}

/** ✅️ Checks a summary against its own closed schema; the empty list means valid. */
export function validateFleetSummaryV1(summary:unknown):readonly string[]{
 return validateJsonSchemaSubset(schema.definitions.Summary as never,summary,schema as never).map(error=>String(typeof error==="string"?error:(error as {message?:string}).message??JSON.stringify(error)));
}

/** ✅️ Checks a selection of detail sections against its own closed schema; the empty list means valid. */
export function validateFleetSelectionV1(selection:unknown):readonly string[]{
 return validateJsonSchemaSubset(schema.definitions.Selection as never,selection,schema as never).map(error=>String(typeof error==="string"?error:(error as {message?:string}).message??JSON.stringify(error)));
}

/** 🎯️ The origins a detail report knows (workers, machines, counters), sorted. */
export function fleetOriginsV1(report:FleetReportV1):readonly string[]{
 return [...new Set([...(report.workers?.rows as Row[]|undefined??[]).map(row=>row.origin as string),...(report.fleet?.machines as Row[]|undefined??[]).map(row=>row.origin as string),...Object.keys(report.rates?.origins??{})])].sort(natural);
}

/** 🎯️ Keeps of a detail report only what concerns one origin (its worker, machine, counters and findings; the host and fleet-wide parts stay). An unknown origin is refused with the known ones in both languages. */
export function filterFleetReportV1(report:FleetReportV1,origin:string):FleetReportV1{
 const known=fleetOriginsV1(report);
 if(!known.includes(origin)){
  const failed=report.sources.filter(row=>!row.ok&&SUMMARY.originReaders.includes(row.id)).map(row=>row.id);
  const key=failed.length===0?"error.origin":"error.originIncomplete",values={origin,list:(failed.length===0?known:failed).join(", ")};
  throw Error(fleetTextV1("en",key,values)+"\n"+fleetTextV1("de",key,values));
 }
 const rates=report.rates===undefined?undefined:{...report.rates,origins:Object.fromEntries(Object.entries(report.rates.origins as Row).filter(([name])=>name===origin))};
 return Object.freeze({...report,...report.workers===undefined?{}:{workers:{...report.workers,rows:(report.workers.rows as Row[]).filter(row=>row.origin===origin)}},...report.fleet===undefined?{}:{fleet:{...report.fleet,machines:(report.fleet.machines as Row[]).filter(row=>row.origin===origin)}},...rates===undefined?{}:{rates},findings:report.findings.filter(finding=>finding.subject===origin||finding.values.origin===origin)}) as FleetReportV1;
}

/** 🗂️ The named top level sections of a detail report as one document, with the origin when one was asked for. */
export function selectFleetSectionsV1(report:FleetReportV1,sections:readonly string[],origin?:string):Row{
 const picked:Record<string,unknown>={};
 for(const name of sections){const value=(report as Row)[name];if(value!==undefined)picked[name]=value;}
 return {version:1,view:"detail",atMs:report.atMs,workspace:report.workspace,...origin===undefined?{}:{origin},sections:picked};
}

/** 🖨️ Renders JSON for reading: objects expand down to `depth` levels, an object or array of plain values stays on one line when it is short. */
export function renderFleetJsonV1(value:unknown,depth:number=3,width:number=200):string{
 const flat=(item:unknown):boolean=>scalar(item)||(Array.isArray(item)?item:Object.values(item as object)).every(entry=>scalar(entry)||Array.isArray(entry)&&entry.every(scalar));
 const walk=(item:unknown,level:number,pad:string):string=>{
  const one=JSON.stringify(item);
  if(scalar(item)||level>=depth||flat(item)&&one.length<=width)return one;
  const inner=pad+" ",rows=Array.isArray(item)?item.map(entry=>inner+walk(entry,level+1,inner)):Object.entries(item as object).map(([key,entry])=>inner+JSON.stringify(key)+": "+walk(entry,level+1,inner));
  return (Array.isArray(item)?"[":"{")+"\n"+rows.join(",\n")+"\n"+pad+(Array.isArray(item)?"]":"}");
 };
 return walk(value,0,"");
}

/** 🖨️ Renders the summary as compact text lines in the chosen language; no section is longer than a handful of lines. */
export function formatFleetSummaryV1(language:FleetLanguageV1,summary:FleetSummaryV1):readonly string[]{
 const say=(key:string,values:Readonly<Record<string,string|number>>={})=>fleetTextV1(language,key,values),duration=(seconds:number)=>fleetDurationV1(language,seconds),lines:string[]=[],memory=summary.memory as Row,counts=summary.summary as Row;
 lines.push(say("header",{time:clock(summary.atMs),running:counts.running,blocked:counts.blocked,waiting:counts.waiting,alerts:counts.alerts,warnings:counts.warnings}));
 lines.push(memory.sampleAgeSeconds===null?say("memoryNone",{admitted:memory.admittedMegabytes,observed:memory.observedMegabytes,grants:memory.grants}):say("memory",{age:duration(memory.sampleAgeSeconds),admitted:memory.admittedMegabytes,observed:memory.observedMegabytes,grants:memory.grants,available:memory.availableMegabytes,total:memory.totalMegabytes,spare:memory.spareMegabytes,floor:memory.floorMegabytes,pressure:memory.pressure,swap:memory.swapUsedMegabytes??"n/a",load:memory.load??"n/a"}));
 const runs=summary.runs as Row;
 if(runs.count===0)lines.push(say("runsNone"));
 else{lines.push(say("runsHeader",{count:runs.count,shown:runs.rows.length}));for(const run of runs.rows as Row[])lines.push(say("summary.run",{pid:run.pid,state:say(`state.${run.state}`),who:run.who,what:run.what,progress:run.phase===undefined?"":say("progress",{phase:run.phase,counter:counter(run)}),age:duration(run.ageSeconds),waiting:run.waiting===undefined?"":say("summary.run.waiting",{kind:run.waiting.kind,waited:duration(run.waiting.waitedSeconds)})}));}
 const queues=summary.queues as Row;
 lines.push(say("summary.queues",{graph:queues.graph.waiting,longest:duration(queues.graph.longestWaitSeconds),builder:queues.graph.builder===null?"-":`pid ${queues.graph.builder.pid}${queues.graph.builder.phase===undefined?"":" "+queues.graph.builder.phase+counter(queues.graph.builder)}`,capacity:queues.capacity.waiters,spare:queues.capacity.spareMegabytes,leases:queues.leases.length+queues.leasesOmitted}));
 for(const queue of queues.leases as Row[])lines.push(say("summary.lease",{resource:queue.resource,holders:queue.holders,waiters:queue.waiters,longest:duration(queue.longestWaitSeconds)}));
 const scheduler=summary.scheduler as Row|undefined;
 if(scheduler!==undefined)lines.push(say("scheduler",{running:scheduler.running,queued:scheduler.queued,reserved:scheduler.reservedMegabytes,budget:scheduler.budgetMegabytes,shared:scheduler.sharedTickets,longest:scheduler.longestWaitSeconds>0?say("scheduler.longest",{waited:duration(scheduler.longestWaitSeconds)}):""}));
 const fleet=summary.fleet as Row|undefined;
 if(fleet!==undefined){
  lines.push(say("fleet",fleet as never));
  if(fleet.cache!==undefined)lines.push(say("fleet.cache",fleet.cache));
  if(fleet.claims!==undefined)lines.push(say("fleet.claims",{active:fleet.claims.active,waiting:fleet.claims.waiting,oldest:duration(fleet.claims.oldestSeconds)}));
  if(fleet.keys!==undefined&&fleet.keys.differing>0)lines.push(say("summary.keys",fleet.keys));
  for(const machine of fleet.attention as Row[])lines.push(say("summary.machine",{origin:machine.origin,worker:machine.worker,pressure:machine.pressure,headroom:machine.headroom?"":say("fleet.noheadroom"),why:machine.why===undefined||machine.why==="no-headroom"?"":" ("+machine.why+")",code:machine.code===undefined?"":" code "+machine.code}));
 }
 const workers=summary.workers as Row|undefined;
 if(workers!==undefined){
  lines.push(say("workers",workers.counts));
  for(const row of workers.rows as Row[])lines.push(say("summary.worker",{origin:row.origin,state:say(`workers.state.${workerStateKeyV1(row)}`,{withheld:workerWithheldTextV1(row)}),stage:row.stage??"-",index:row.stageIndex,count:row.stageCount,attempts:row.attempts,record:row.recordAgeSeconds===null?"-":duration(row.recordAgeSeconds),detail:((parts:string[])=>parts.length===0?"":"; "+parts.join("; "))([row.refusal,row.fault===null?"":say("summary.fault",{fault:row.fault}),row.tree===null?"":say("summary.tree",{verdict:say(`workers.tree.verdict.${row.tree}`)}),row.level===null?"":say("summary.level",{level:say(`workers.level.${row.level}`),available:row.availableMegabytes,swap:row.swapUsedMegabytes??"?"}),row.failed?say("summary.failed",{count:row.failed}):"",row.diskFreeBytes===undefined?"":say("summary.disk",{free:formatDiskBytesV1(row.diskFreeBytes)}),row.collectAgeSeconds===undefined?"":say("summary.collect",{age:duration(row.collectAgeSeconds),freed:formatDiskBytesV1(row.collectFreedBytes as number)})].filter((part):part is string=>part!==null&&part!==""))}));
  if(workers.healthy.length>0)lines.push(say("summary.healthy",{list:workers.healthy.join(" ")}));
 }
 const cas=summary.cas as Row|undefined;
 if(cas!==undefined)lines.push(say("cas",{used:cas.usedBytes===null?"n/a":gib(cas.usedBytes),effective:gib(cas.effectiveCapBytes),percent:cas.usedBasisPoints===null?"?":Math.floor(cas.usedBasisPoints/100),cap:gib(cas.capBytes),high:gib(cas.highWatermarkBytes),low:gib(cas.lowWatermarkBytes)}));
 const offload=summary.offload as Row|undefined;
 if(offload!==undefined){
  lines.push(say("offload",offload as never));
  const reasons=Object.entries(offload.reasons as Record<string,number>).slice(0,SUMMARY.maximumReasonsShown).map(([name,count])=>`${name} ${count}`).join(", ");
  if(reasons!=="")lines.push(say("summary.reasons",{list:reasons}));
 }
 const rates=summary.rates as Row|undefined;
 if(rates!==undefined&&(Object.keys(rates.fleet).length>0||Object.keys(rates.origins).length>0)){
  lines.push(say("rates",{windows:(rates.windowsSeconds as number[]).map(duration).join(" / ")}));
  for(const [id,values] of Object.entries(rates.fleet as Record<string,number[]>))lines.push(say("summary.rate",{label:metricLabelV1(id,language),values:values.join(" / ")}));
  for(const [origin,metrics] of Object.entries(rates.origins as Record<string,Record<string,number[]>>))lines.push(say("summary.rate.origin",{origin,list:Object.entries(metrics).map(([id,values])=>`${id} ${values.join("/")}`).join(", ")}));
  if(rates.omitted>0)lines.push(say("summary.rate.omitted",{count:rates.omitted}));
 }
 const bazel=summary.bazel as Row,storage=summary.storage as Row,sealed=summary.sealed as Row,generation=summary.generation as Row|null;
 lines.push(say("bazel",{live:bazel.live,rss:bazel.rssMegabytes,held:bazel.held,slots:bazel.slots}));
 lines.push(say("summary.storage",{free:storage.hostFreeBytes===null?"n/a":gib(storage.hostFreeBytes),floor:gib(storage.hostFreeFloorBytes),over:gib(storage.overBytes),images:(storage.fullImages as Row[]).length===0?"":"; "+(storage.fullImages as Row[]).map(image=>`${image.id} ${Math.floor(image.usedBasisPoints/100)} %`).join(", ")}));
 lines.push(say("sealed",{mode:sealed.mode,count:sealed.entries,drifted:sealed.drifted,blocked:sealed.blocked}));
 lines.push(generation===null?say("generationNone"):say("summary.generation",{number:generation.number,age:generation.ageSeconds===null?"?":duration(generation.ageSeconds),owners:generation.owners,dirty:generation.dirty,percent:generation.verifiedBasisPoints===null?"?":Math.floor(generation.verifiedBasisPoints/100)}));
 if(summary.findings.length>0){
  lines.push(say("findingsHeader"));
  for(const finding of summary.findings as Row[])lines.push(finding.count===1?say("finding",{severity:say(`severity.${finding.severity}`),text:finding.text}):say("summary.finding",{severity:say(`severity.${finding.severity}`),count:finding.count,text:finding.text,subjects:finding.subjects.join(", ")+(finding.more>0?` +${finding.more}`:"")}));
 }
 const sources=summary.sources as Row;
 lines.push(sources.failed.length===0?say("sources",{count:sources.count,milliseconds:sources.milliseconds}):say("sourcesFailed",{failed:sources.failed.length,count:sources.count,list:sources.failed.map((row:Row)=>row.id).join(", ")}));
 lines.push(say("summary.hint"));
 return lines;
}

/** 🖨️ Renders the report as compact text lines in the chosen language; `limit` bounds the run rows shown, `sections` (names of the detail report) restricts the output to those sections. */
export function formatFleetReportV1(language:FleetLanguageV1,report:FleetReportV1,limit:number=20,sections?:ReadonlySet<string>):readonly string[]{
 const want=(name:string):boolean=>sections===undefined||sections.has(name),say=(key:string,values:Readonly<Record<string,string|number>>={})=>fleetTextV1(language,key,values),duration=(seconds:number)=>fleetDurationV1(language,seconds),lines:string[]=[],memory=report.memory,summary=report.summary;
 const estimate=(seconds:number|null|undefined):string=>seconds===null||seconds===undefined?"":say("estimate",{estimate:duration(seconds)});
 if(want("summary"))lines.push(say("header",{time:clock(report.atMs),running:summary.running,blocked:summary.blocked,waiting:summary.waiting,alerts:summary.alerts,warnings:summary.warnings}));
 if(want("memory"))lines.push(memory.sampleAgeSeconds===null?say("memoryNone",{admitted:memory.admittedMegabytes,observed:memory.observedMegabytes,grants:memory.grants}):say("memory",{age:duration(memory.sampleAgeSeconds),admitted:memory.admittedMegabytes,observed:memory.observedMegabytes,grants:memory.grants,available:memory.availableMegabytes,total:memory.totalMegabytes,spare:memory.spareMegabytes,floor:memory.floorMegabytes,pressure:memory.pressure,swap:memory.swapUsedMegabytes??"n/a",load:memory.load??"n/a"}));
 const warden=memory.warden as FleetWorkerMemoryV1|null|undefined;
 if(want("memory")&&warden!==undefined&&warden!==null&&!warden.absent)lines.push(say("memory.warden",{origin:warden.origin,level:say(`workers.level.${warden.level}`),mode:say(`workers.mode.${warden.mode}`),available:warden.availableMegabytes!,swap:warden.swapUsedMegabytes??"?",swapOut:warden.swapOutMegabytesPerSecond??"?",compressed:warden.compressedMegabytes??"?",pressure:warden.pressure!,suspended:warden.counters!.suspended,resumed:warden.counters!.resumed,cancelled:warden.counters!.cancelled}));
 if(!want("runs")){}
 else if(report.runs.length===0)lines.push(say("runsNone"));
 else{
  lines.push(say("runsHeader",{count:report.runs.length,shown:Math.min(limit,report.runs.length)}));
  for(const row of report.runs.slice(0,limit)){
   const run=row as Row,waitingFor=run.waitingFor,eta=run.etaSeconds!==undefined?say("eta",{eta:duration(run.etaSeconds)}):run.etaOverdue?say("etaOverdue"):"";
   lines.push(say("run",{pid:run.pid,state:say(`state.${run.state}`),who:(run.agent??run.session?.slice(run.session.indexOf(".")+1)??"-").slice(0,policy.runs.whoCharacters),what:run.operation??(commandName(run.command)!=="-"?commandName(run.command):run.exclusive?.[0]?.split(":")[0]?.slice(0,policy.runs.whatCharacters)??"-"),progress:run.phase===undefined?"":say("progress",{phase:run.phase,counter:counter(run)}),eta,age:duration(run.ageSeconds),priority:say(`priority.${run.priority??"unknown"}`),code:say(`code.${run.implementation?.freshness??"unknown"}`),memory:run.memory.admittedMegabytes===null?say("memoryPairNone"):say("memoryPair",{admitted:run.memory.admittedMegabytes,observed:run.memory.observedMegabytes??"?"}),waiting:waitingFor===undefined?"":say(`waiting.${waitingFor.kind}`,{waited:duration(waitingFor.waitedSeconds),subject:waitingFor.subject,estimate:estimate(waitingFor.estimatedWaitSeconds)})}));
  }
 }
 if(want("queues")){
 lines.push(say("queuesHeader"));
 const graph=report.queues.graph,capacity=report.queues.capacity,longest=graph.longestWaitSeconds>0?say("queue.longest",{waited:duration(graph.longestWaitSeconds)}):"";
 if(graph.builder)lines.push(say("queue.graph",{pid:graph.builder.pid,phase:graph.builder.phase??"-",counter:counter(graph.builder),held:duration(graph.builder.heldSeconds),eta:graph.builder.etaSeconds===null?"":say("eta",{eta:duration(graph.builder.etaSeconds)}),computers:graph.computers,slots:graph.slots,waiting:graph.waiting,longest,estimate:estimate(graph.estimatedWaitSeconds)}));
 else lines.push(say("queue.graphIdle",{computers:graph.computers,waiting:graph.waiting,longest}));
 lines.push(say("queue.capacity",{grants:capacity.grants,waiters:capacity.waiters.length,spare:capacity.spareMegabytes,floor:capacity.floorMegabytes}));
 for(const row of capacity.waiters.slice(0,policy.queues.maximumWaitersShown))lines.push(say("queue.capacityWaiter",{position:row.position,pid:row.pid,operation:row.operation,need:row.needMegabytes,waited:duration(row.waitedSeconds),reason:row.reasonText,estimate:estimate(row.estimatedWaitSeconds)}));
 for(const queue of report.queues.leases){
  lines.push(say("queue.lease",{resource:queue.resource,class:queue.class,holders:queue.holders.length===0?say("queue.leaseNoHolder"):queue.holders.map((holder:Row)=>say("queue.leaseHolder",{pid:holder.pid,mode:holder.mode,held:duration(holder.heldSeconds),eta:holder.etaSeconds===null?"":say("eta",{eta:duration(holder.etaSeconds)})})).join("; ")}));
  for(const waiter of queue.waiters.slice(0,policy.queues.maximumWaitersShown))lines.push(say("queue.leaseWaiter",{position:waiter.position??"?",pid:waiter.pid,mode:waiter.mode,waited:duration(waiter.waitedSeconds),estimate:estimate(waiter.estimatedWaitSeconds)}));
 }
 if(report.queues.leasesOmitted>0)lines.push(say("queue.leasesOmitted",{count:report.queues.leasesOmitted}));
 }
 const scheduler=report.scheduler;
 if(want("scheduler")&&scheduler!==undefined){
  lines.push(say("scheduler",{running:scheduler.running,queued:scheduler.queued,reserved:scheduler.reservedMegabytes,budget:scheduler.budgetMegabytes,shared:scheduler.sharedTickets,longest:scheduler.longestWaitSeconds>0?say("scheduler.longest",{waited:duration(scheduler.longestWaitSeconds)}):""}));
  const shown=policy.queues.maximumWaitersShown;
  for(const job of(scheduler.jobs as Row[]).filter(row=>row.position===undefined).slice(0,shown))lines.push(say("scheduler.run",{key:job.key,agents:job.agents.join(","),reserve:job.reserveMegabytes,run:duration(job.runSeconds??0),progress:job.progress?say("scheduler.progress",job.progress):"",stopping:job.stopping?say("scheduler.stopping"):""}));
  for(const job of(scheduler.jobs as Row[]).filter(row=>row.position!==undefined).slice(0,shown))lines.push(say("scheduler.queued",{position:job.position,key:job.key,agents:job.agents.join(","),reserve:job.reserveMegabytes,priority:job.priority,depth:job.depth,waited:duration(job.waitedSeconds)}));
  for(const agent of(scheduler.agents as Row[]).slice(0,shown))lines.push(say("scheduler.agent",agent));
 }
 const fleet=report.fleet;
 if(want("fleet")&&fleet!==undefined){
  lines.push(say("fleet",{machines:fleet.machines.length,queued:fleet.queued,executing:fleet.executing,offloadedIn:fleet.offloadedIn,offloadedOut:fleet.offloadedOut,refused:fleet.refused,declined:fleet.declined,retried:fleet.retried}));
  for(const machine of fleet.machines as Row[])lines.push(say("fleet.machine",{origin:machine.origin,platform:machine.platform,pressure:machine.pressure,load:machine.load===null?"?":machine.load,cores:machine.cores,running:machine.running,queued:machine.queued,worker:machine.worker,headroom:(machine.headroom?"":say("fleet.noheadroom"))+(machine.code===undefined?say("fleet.code.unknown"):fleet.treeCode===undefined?say("fleet.code.runs",{code:machine.code}):machine.code===fleet.treeCode?say("fleet.code.same",{code:machine.code}):say("fleet.code.differs",{code:machine.code,tree:fleet.treeCode})),offloadedIn:machine.offloadedIn,offloadedOut:machine.offloadedOut,refused:machine.refused,cacheHit:machine.cacheHit,cacheMiss:machine.cacheMiss,cacheSkipped:machine.cacheSkipped??0,age:duration(machine.ageSeconds)}));
  if(fleet.keys!==undefined){
   const diffs=fleet.keys.diffs as Row[],dependent=diffs.filter(row=>row.sameSource);
   lines.push(say("fleet.keys",{origins:fleet.keys.origins,units:fleet.keys.units,differing:diffs.length,dependent:dependent.length,components:Object.entries(fleet.keys.byComponent as Record<string,number>).sort((left,right)=>right[1]-left[1]||compare(left[0],right[0])).map(([name,count])=>`${name} ${count}`).join(", ")}));
   for(const row of diffs.slice(0,policy.findings.maximumKeyDiffsShown))lines.push(say("fleet.keydiff",{crate:row.crate,origins:row.origins.join(","),components:row.differs.join(","),source:row.sameSource?say("fleet.keysame"):say("fleet.keyedit")}));
   for(const row of diffs.slice(0,policy.findings.maximumKeyDiffsShown))for(const [component,texts] of Object.entries((row.values??{}) as Record<string,Record<string,string>>))lines.push(say("fleet.keyvalue",{component,texts:Object.entries(texts).map(([origin,text])=>`${origin} = ${text}`).join(" | ")}));
  }
  for(const machine of fleet.machines as Row[])if(machine.why!==undefined)lines.push(say("fleet.why",{origin:machine.origin,worker:machine.worker,reason:machine.why[language]}));
  for(const machine of fleet.machines as Row[]){const width=machine.width as {count:number;limit:string;perFileMegabytes:number;memory:number;cpu:number;slots:number}|undefined;if(width!==undefined)lines.push(say("fleet.width",{origin:machine.origin,count:width.count,limit:width.limit,perFile:width.perFileMegabytes,memory:width.memory,cpu:width.cpu,slots:width.slots}));}
  if(fleet.refusals!==undefined)lines.push(say("fleet.refusals",{causes:(fleet.refusals as readonly {cause:string;count:number}[]).map(row=>`${row.cause} ${row.count}`).join(", ")}));
  if(fleet.machines.length>1)for(const machine of fleet.machines as Row[]){
   if(/-none$/u.test(machine.platform))lines.push(say("fleet.norustc",{origin:machine.origin,platform:machine.platform}));
   else if(!(fleet.machines as Row[]).some(other=>other.origin!==machine.origin&&other.platform===machine.platform))lines.push(say("fleet.apart",{origin:machine.origin,others:[...new Set((fleet.machines as Row[]).filter(other=>other.origin!==machine.origin).map(other=>other.platform))].sort().join(", ")}));
  }
  if(fleet.cache!==undefined)lines.push(say("fleet.cache",fleet.cache));
  if(fleet.claims!==undefined)lines.push(say("fleet.claims",{active:fleet.claims.active,waiting:fleet.claims.waiting,oldest:duration(fleet.claims.oldestSeconds)}));
 }
 const workers=report.workers;
 if(want("workers")&&workers!==undefined){
  const counts=workers.counts as Record<string,number>;
  lines.push(say("workers",counts));
  const wardenText=(row:Row):string=>{const warden=row.memory as FleetWorkerMemoryV1|null;return warden===null?say("workers.memory.none"):warden.absent?say("workers.memory.nowarden"):warden.ageSeconds>policy.findings.workerMemoryStaleSeconds?say("workers.warden.stale",{age:duration(warden.ageSeconds)}):say("workers.memory",{available:warden.availableMegabytes!,swap:warden.swapUsedMegabytes??"?",compressed:warden.compressedMegabytes??"?",level:say(`workers.level.${warden.level}`),mode:say(`workers.mode.${warden.mode}`),suspended:warden.counters!.suspended,resumed:warden.counters!.resumed,cancelled:warden.counters!.cancelled});};
  const recentText=(row:Row):string=>{const recent=row.recent as FleetWorkerRecentV1|null|undefined;if(recent===undefined||recent===null)return "";const parts=(["ok","failed","stalled","timedOut"] as const).filter(key=>recent[key]>0).map(key=>say(`workers.recent.${key}`,{count:recent[key]}));return say("workers.recent",{hours:recent.hours,parts:parts.join(", "),duration:duration(recent.seconds)});};
  const mappingText=(row:Row):string=>{const mapping=row.mapping as FleetWorkerMappingV1|null|undefined;if(mapping===undefined||mapping===null)return "";const held=mapping.holderKind===null?"":say("workers.mapping.holder",{kind:say(`workers.mapping.kind.${mapping.holderKind}`),pid:mapping.holderPid??0,command:mapping.holderCommand===null?"":" ("+mapping.holderCommand+")",held:duration(mapping.holderSeconds??0),queued:mapping.queued??0});return mapping.waiting>0?say("workers.mapping.waiting",{waiting:mapping.waiting,step:say(`workers.mapping.step.${mapping.step??"grant"}`),longest:duration(mapping.longestWaitedSeconds),holder:held,granted:mapping.sharedGrants,waited:duration(mapping.sharedWaitedSeconds),exclusive:duration(mapping.exclusiveHeldSeconds),age:duration(mapping.ageSeconds)}):say("workers.mapping.calm",{granted:mapping.sharedGrants,waited:duration(mapping.sharedWaitedSeconds),longest:duration(mapping.sharedLongestSeconds),exclusive:duration(mapping.exclusiveHeldSeconds),age:duration(mapping.ageSeconds)});};
  const hostText=(row:Row):string=>{const host=row.hostName as FleetWorkerHostNameV1|null|undefined;return host===undefined||host===null?"":say(`workers.host.${host.state}`,{label:host.label??"-",others:host.others.join(", ")});};
  const collectText=(row:Row):string=>{const last=row.collect as FleetCollectLastV1|null|undefined;return last===undefined||last===null?"":say(`workers.collect.${last.state}`,{age:duration(last.ageSeconds),freed:formatDiskBytesV1(last.bytes),dry:last.dryRun?say("workers.collect.dry"):""});};
  const diskText=(row:Row):string=>{const disk=row.disk as FleetWorkerDiskV1|null|undefined,level=fleetWorkerDiskLevelV1(disk);return level==="unknown"?"":level==="stale"?say("workers.disk.stale",{age:duration(disk!.ageSeconds)}):say("workers.disk",{free:formatDiskBytesV1(disk!.freeBytes),total:formatDiskBytesV1(disk!.totalBytes),images:formatDiskBytesV1(disk!.imagesBytes),tickets:formatDiskBytesV1(disk!.ticketOutputBytes)});};
  const treeText=(row:Row):string=>{const tree=row.tree as FleetWorkerTreeV1|null|undefined;return tree===undefined?"":tree===null?say("workers.tree.unknown"):tree.verdict==="stale"?say("workers.tree.old",{files:tree.files}):tree.files===0?say("workers.tree.same",{reference:tree.reference}):say("workers.tree.differs",{reference:tree.reference,files:tree.files,there:tree.onlyThere,here:tree.onlyHere,verdict:say(`workers.tree.verdict.${tree.verdict}`),stale:tree.stale?say("workers.tree.stale"):""});};
  for(const row of workers.rows as Row[])lines.push(say("workers.row",{memory:wardenText(row),origin:row.origin,platform:row.platform??"-",state:say(`workers.state.${workerStateKeyV1(row)}`,{withheld:workerWithheldTextV1(row)}),stage:row.stage??"-",index:row.stageIndex,count:row.stageCount,attempts:row.attempts,record:row.recordAgeSeconds===null?"-":duration(row.recordAgeSeconds),machine:row.heartbeatAgeSeconds===null?"-":duration(row.heartbeatAgeSeconds),tree:treeText(row),mapping:mappingText(row),recent:recentText(row),host:hostText(row),disk:diskText(row),collect:collectText(row),refusal:row.refusal===null?"":say("workers.refusal",{reason:row.refusal[language]}),fault:row.fault===null?"":say("workers.fault",{fault:row.fault})}));
 }
 const cas=report.cas;
 if(want("cas")&&cas!==undefined){
  lines.push(say("cas",{used:cas.usedBytes===null?"n/a":gib(cas.usedBytes),effective:gib(cas.effectiveCapBytes),percent:cas.usedBasisPoints===null?"?":Math.floor(cas.usedBasisPoints/100),cap:gib(cas.capBytes),high:gib(cas.highWatermarkBytes),low:gib(cas.lowWatermarkBytes)}));
  if(cas.reserve!==undefined)lines.push(say(cas.reserve.distanceBytes<0?"cas.reserveBreached":"cas.reserve",{reserve:gib(cas.reserve.reserveBytes),free:gib(cas.reserve.freeBytes),distance:gib(Math.abs(cas.reserve.distanceBytes))}));
  if(cas.reserve?.keepFreeBytes!==undefined)lines.push(say("cas.keepFree",{keep:gib(cas.reserve.keepFreeBytes)}));
  lines.push(say("cas.leases",{leased:cas.leases.leased,leasedGib:cas.leases.leasedBytes===null?"?":gib(cas.leases.leasedBytes),expired:cas.leases.expired,expiredGib:cas.leases.expiredBytes===null?"?":gib(cas.leases.expiredBytes),collection:cas.lastCollection===null?say("cas.neverCollected"):say("cas.collected",{age:duration(cas.lastCollection.ageSeconds),gib:gib(cas.lastCollection.bytes)})}));
 }
 if(want("broken")&&report.broken!==undefined)for(const row of brokenFormatV1(report.broken as never,language,limit))lines.push(row);
 if(want("health")&&report.health!==undefined)for(const row of healthFormatV1(report.health as never,language,limit))lines.push(row);
 const retention=report.retention;
 if(!want("retention")){}
 else if(retention===null)lines.push(say("retention.none"));
 else if(retention!==undefined){
  lines.push(say("retention",{mode:retention.mode,swept:retention.ageSeconds===null?say("retention.neverSwept"):say("retention.swept",{age:duration(retention.ageSeconds)}),entries:retention.entries,judged:retention.judged,stale:retention.stale,unreached:retention.unreached,undeclared:retention.undeclared,retired:retention.retired}));
  const reasons=(counts:Record<string,number>)=>Object.entries(counts).sort((left,right)=>right[1]-left[1]||compare(left[0],right[0])).map(([name,count])=>`${name} ${count}`).join(", ");
  if(retention.stale>0)lines.push(say("retention.stale",{reasons:reasons(retention.staleByReason)}));
  if(Object.keys(retention.refused).length>0)lines.push(say("retention.refused",{reasons:reasons(retention.refused)}));
 }
 const offload=report.offload;
 if(want("offload")&&offload!==undefined){
  lines.push(say("offload",{local:offload.local,fleet:offload.fleet,out:offload.out,refused:offload.refused,fellBack:offload.fellBack,deadline:offload.deadline,lost:offload.lost,silent:offload.silent}));
  const reasons=Object.entries(offload.reasons as Record<string,number>).filter(row=>row[1]>0).sort((left,right)=>right[1]-left[1]||left[0].localeCompare(right[0])).map(([name,count])=>`${name} ${count}`).join(", ");
  if(reasons!=="")lines.push(say("summary.reasons",{list:reasons}));
  if(offload.spool!==undefined)lines.push(say("offload.spool",{depth:(offload.spool as Row).depth,bound:(offload.spool as Row).bound}));
  for(const build of(offload.builds as Row[]).slice(0,policy.queues.maximumWaitersShown))lines.push(say("offload.build",build));
 }
 const rates=report.rates;
 if(want("rates")&&rates!==undefined&&Object.keys(rates.fleet).length>0){
  lines.push(say("rates",{windows:(rates.windowsSeconds as number[]).map(duration).join(" / ")}));
  for(const id of policy.rates.metrics)if(rates.fleet[id]!==undefined&&(rates.fleet[id] as number[]).some(value=>value>0))lines.push(say("rates.row",{label:metricLabelV1(id,language),values:(rates.fleet[id] as number[]).join(" / "),origins:Object.values(rates.origins as Row).filter((row:Row)=>row[id]!==undefined).length}));
 }
 const bazel=report.bazel;
 if(want("bazel"))lines.push(say("bazel",{live:bazel.live,rss:bazel.rssMegabytes,held:bazel.held,slots:bazel.slots}));
 if(want("bazel"))for(const server of bazel.servers.filter((row:Row)=>row.live))lines.push(say("bazelServer",{slot:server.slot,pid:server.pid,rss:server.treeMegabytes??"?",state:server.held?say("bazel.held",{holder:server.holderPid}):say("bazel.idle")}));
 const storage=report.storage;
 if(want("storage"))lines.push(say("storage",{free:storage.hostFreeBytes===null?"n/a":gib(storage.hostFreeBytes),floor:gib(storage.hostFreeFloorBytes),used:gib(storage.machine.usedBytes),effective:gib(storage.machine.effectiveTotalBytes),over:gib(storage.machine.overBytes),evict:gib(storage.machine.evictBytes),source:storage.machine.source}));
 if(want("storage"))for(const image of storage.images.filter((row:Row)=>row.usedBasisPoints!==null&&row.usedBasisPoints>=policy.findings.imageShownBasisPoints))lines.push(say("storageImage",{id:image.id,used:gib(image.usedBytes),capacity:gib(image.capacityBytes),percent:Math.floor(image.usedBasisPoints/100)}));
 const sealed=report.sealed;
 if(want("sealed"))lines.push(say("sealed",{mode:sealed.mode,count:sealed.entries.length,drifted:sealed.drifted,blocked:sealed.blocked}));
 if(want("sealed"))for(const entry of sealed.entries)lines.push(say("sealedEntry",{entry:entry.entry,digest:entry.digest,age:duration(entry.ageSeconds),files:entry.files,freshness:say(`fresh.${entry.fresh}`,{changed:entry.changed})}));
 const generation=report.generation;
 if(!want("generation")){}
 else if(generation===null)lines.push(say("generationNone"));
 else lines.push(say("generation",{number:generation.number,kind:generation.built.kind,age:generation.ageSeconds===null?"?":duration(generation.ageSeconds),dirty:generation.built.dirty,covered:generation.verified?.covered??0,count:generation.verified?.count??generation.owners,percent:Math.floor((generation.verified?.basisPoints??0)/100),verified:generation.verified===null?"?":duration(generation.verified.ageSeconds)}));
 if(want("findings")&&report.findings.length>0){lines.push(say("findingsHeader"));for(const finding of report.findings)lines.push(say("finding",{severity:say(`severity.${finding.severity}`),text:finding.text}));}
 const failed=report.sources.filter(row=>!row.ok);
 if(want("sources"))lines.push(failed.length===0?say("sources",{count:report.sources.length,milliseconds:report.sources.reduce((sum,row)=>sum+row.milliseconds,0)}):say("sourcesFailed",{failed:failed.length,count:report.sources.length,list:failed.map(row=>row.id).join(", ")}));
 return lines;
}
