import{BUILD_HOST_CAPACITY_POLICY_V1}from"../🌡️host-capacity/🎛️control/🟦️.ts";
import{readLiveHostCapacityReservationV1}from"../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {noticeLanguagesV1} from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import{totalmem}from"node:os";
import{spawnSync}from"node:child_process";
import{hostAvailableBytesV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import{hostProfileV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪞️profile/🟦️.ts";
import{HOST_ASK_POLICY_V1,createHostAskV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🙋️asks/🟦️.ts";
import{hostCapacityDirectoryV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import{mkdirSync,readFileSync,renameSync,writeFileSync}from"node:fs";
import{dirname}from"node:path";
import{cgroupMachineLimitBytesV1,cgroupMemoryHeadroomV1}from"../🧱️job-limits/🐧️cgroup/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {runtimeCollectGarbageV1} from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";
import {createOwnerScopeV1} from "./🎯️owner-scope/🟨️.mjs";
import {footprintGateV1,footprintPulseV1} from "./🦶️footprint/🟨️.mjs";
import { refuseBuildV1 } from "../📖️texts/🟦️.ts";

/** 🧊️ Freezes a declaration recursively. */
const freeze=value=>{if(value!==null&&typeof value==="object"){for(const child of Object.values(value))freeze(child);Object.freeze(value);}return value;};

/** 🧠️ The declared limits of the graph memory governor: the schema file is the single source. */
export const GRAPH_MEMORY_POLICY_V1=freeze(structuredClone(schema.definitions.Policy.const));
const P=GRAPH_MEMORY_POLICY_V1,MEGABYTE=1048576;

/** 🗣️ The bilingual texts of the governor, read from the schema file. */
export const GRAPH_MEMORY_MESSAGES_V1=freeze(structuredClone(schema.definitions.Messages.const));

/** 🌐️ The languages of the process: the one the language protocol chooses, else every supported language in declared order (English first, German second); there is no default language. */
export function selectGraphMemoryLanguagesV1(environment){
 return [...noticeLanguagesV1(P.languages,environment)];
}

/** 💬️ Renders one governor message as one line per language of the environment. */
export function renderGraphMemoryMessagesV1(key,fields,environment){
 return selectGraphMemoryLanguagesV1(environment).map(language=>{
  const template=GRAPH_MEMORY_MESSAGES_V1[language][key];
  if(template===undefined)throw Error("Closed graph memory message required: "+key);
  return template.replace(/\{([a-z]+)\}/gu,(_token,name)=>String(fields[name]));
 });
}

/** ⛔️ The typed refusal of a graph read that can neither wait for headroom nor run: the project at the head needs more than one project is granted here. It carries the exit code 75 (temporary failure: try again later or let the fleet infer it) and what it needs and is granted.
 * @see ./🧬️schema/🔣️.json */
export class GraphMemoryRefusedErrorV1 extends Error{
 constructor(detail){
  super(detail.message);
  this.name="GraphMemoryRefusedErrorV1";this.code="BUILD_GRAPH_MEMORY_REFUSED";this.exitCode=P.refusalExitCode;this.detail=Object.freeze({key:detail.key,needBytes:detail.needBytes,availableBytes:detail.availableBytes,freeBytes:detail.freeBytes,seconds:detail.seconds});
 }
}

/** 🛰️ A project the fleet took over while it waited for headroom: the caller reads its rows from the fleet instead of inferring it here. */
export class GraphOwnerFleetErrorV1 extends Error{
 constructor(key){super("Graph project taken over by the fleet: "+key);this.name="GraphOwnerFleetErrorV1";this.code="BUILD_GRAPH_OWNER_FLEET";this.detail=Object.freeze({key});}
}

/** 🔎️ The typed refusal in `error` or its causes (a failure tag wraps errors), else undefined: the command entry ends the command with its `exitCode` (75) and prints its message in both languages.
 * @see GraphMemoryRefusedErrorV1 */
export function graphMemoryRefusalOfV1(error,depth=6){
 if(typeof error!=="object"||error===null||depth<0)return undefined;
 if(error instanceof GraphMemoryRefusedErrorV1||error.code==="BUILD_GRAPH_MEMORY_REFUSED")return error;
 return graphMemoryRefusalOfV1(error.cause,depth-1);
}

/** 🖥️ The memory of the host in megabytes as this process may use it (the container limit when one applies, a smaller declared machine when `SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES` names one), 0 when unknown. */
export function hostMemoryMegabytesV1(){
 const total=totalmem(),limit=typeof process.constrainedMemory==="function"?process.constrainedMemory():0;
 const bytes=Number.isFinite(limit)&&limit>0&&limit<total?limit:total;
 return Number.isFinite(bytes)&&bytes>0?hostProfileV1(process.env,{totalMegabytes:Math.floor(bytes/MEGABYTE),cores:1,declared:false}).totalMegabytes:0;
}

/** 🧱️ The hard memory limit of the service's own cgroup, derived from the machine like the plan guard (`serviceHostShare` of the physical memory, never below `serviceMinimumMegabytes`), never a fixed number: a service of a 16 GB worker is limited to 9.5 GB, not to the 4 GB a constant gave. It is written at every start of the service (`prepareServiceGroupV1`), so a group that an older revision created with another limit is corrected by the next start without root.
 * @see ./🧬️schema/🔣️.json */
export function graphServiceLimitMegabytesV1(hostMegabytes,policy=P){
 const host=Number.isFinite(hostMegabytes)&&hostMegabytes>0?Math.floor(hostMegabytes):0;
 return Math.max(policy.serviceMinimumMegabytes,Math.floor(host*policy.serviceHostShare));
}

/** 🔭️ What a fleet read judges the machine by: its physical memory (a declared smaller machine counts as declared), bounded only by a cgroup limit ABOVE the groups this system creates for its own processes (`cgroupMachineLimitBytesV1`), never by `process.constrainedMemory()`, which inside the graph service is the service's own hard budget and made a 16 GB Linux worker a 4 GB machine (`it can give about 0 MB per project`). `availableMegabytes` is the kernel's available memory (Linux `MemAvailable`, macOS the `vm_stat` reading), bounded by the machine limit; it is printed with the plan, no decision depends on it. */
export function fleetHostReadingV1({ports,total=totalmem,environment=process.env,limit=cgroupMachineLimitBytesV1,available=hostAvailableBytesV1}={}){
 const physical=hostProfileV1(environment,{totalMegabytes:Math.floor(total()/MEGABYTE),cores:1,declared:false}).totalMegabytes,bound=limit(ports),limitMegabytes=Number.isFinite(bound)&&bound>0?Math.floor(bound/MEGABYTE):null,free=available();
 const hostMegabytes=limitMegabytes===null?physical:Math.min(physical,limitMegabytes);
 return Object.freeze({physicalMegabytes:physical,limitMegabytes,hostMegabytes,availableMegabytes:Number.isFinite(free)?Math.min(hostMegabytes,Math.floor(free/MEGABYTE)):null});
}

/** 🎫️ Partitions the qualified live reservation between the graph parent, fixed overhead and owned workers; an enlarged carried tool envelope cannot fund additional memory. An explicit parent budget leaves one minimum owned worker when the reservation can pay for that worker beside the parent, so a scaled-down grant still infers outside the parent. */
export function graphMemoryAllocationV1(environment,policy=P,hostMegabytes=hostMemoryMegabytesV1()){
 const reservation=readLiveHostCapacityReservationV1(environment,BUILD_HOST_CAPACITY_POLICY_V1);
 const carried=environment[policy.planEnvironment]!==undefined&&environment[policy.planEnvironment]!=="",part=value=>typeof value==="number"&&Number.isFinite(value)&&value>0?value:0;
 if(reservation!==undefined&&reservation.reservedMegabytes===0)throw Error("Active graph parent memory reservation required");
 const derived=reservation!==undefined?Math.floor(reservation.reservedMegabytes*policy.grantShare):carried?policy.minimumBudgetMegabytes:Math.floor(part(hostMegabytes)*policy.hostShare);
 let parent=Math.min(reservation?.reservedMegabytes??Infinity,Math.max(policy.minimumBudgetMegabytes,Math.min(policy.maximumBudgetMegabytes,derived))),text=environment[policy.budgetEnvironment];
 if(text!==undefined){const explicit=Number(text);if(!Number.isFinite(explicit)||explicit<policy.minimumBudgetMegabytes)throw Error("Graph memory budget of at least "+policy.minimumBudgetMegabytes+" MB required: "+policy.budgetEnvironment);parent=Math.min(Math.floor(explicit),parent);}
 const plan=JSON.parse(environment[policy.planEnvironment]||"null");
 const total=reservation?.reservedMegabytes??0,room=Math.max(0,total-parent),explicitParent=text!==undefined,parentFloor=256;
 let fixed=reservation===undefined?0:Math.min(Math.floor(part(plan?.fixedMegabytes)),room);
 if(explicitParent&&room>=policy.minimumBudgetMegabytes)fixed=Math.min(fixed,room-policy.minimumBudgetMegabytes);
 let worker=Math.max(0,room-fixed);
 if(explicitParent&&worker<policy.minimumBudgetMegabytes&&total-policy.minimumBudgetMegabytes>=parentFloor){parent=total-policy.minimumBudgetMegabytes;fixed=0;worker=policy.minimumBudgetMegabytes;}
 return Object.freeze({qualified:reservation!==undefined,reservedMegabytes:total,parentMegabytes:parent,fixedMegabytes:fixed,workerMegabytes:worker,jobs:reservation?.jobs??0});
}
/** 🧒️ The memory JavaScriptCore is told the graph child process may use (`BUN_JSC_forceRAMSize`), which sets how far its heap grows before it collects: the declared child size, never the capacity grant of the run, because the grant pays for every process of the run and a larger size only lets the child keep more garbage (36 refreshed projects in one process: 2 GiB peaks at 5.5 GB resident and 2.0 GB footprint, 8 GiB at 7.5 GB and 2.8 GB, with identical rows and wall time).
 * @see ./🧬️schema/🔣️.json */
export function graphChildHeapBytesV1(policy=P){return policy.childHeapMegabytes*MEGABYTE;}

/** 🛰️ The memory JavaScriptCore is told the host graph service may keep (`BUN_JSC_forceRAMSize`): the service holds the resident graph and plans in process, so its collector target is larger than a one-shot child's but still declared, never the host's RAM.
 * @see ./🧬️schema/🔣️.json */
export function graphServiceHeapBytesV1(policy=P){return policy.serviceHeapMegabytes*MEGABYTE;}

/** 🔌️ The charged resident bytes of the process and the collection that releases them; both are ports so every platform and every test supplies its own. The sample reads the runtime counters (constant time): a heap walk costs time proportional to the heap and ran every few milliseconds. */
/** 📏️ Charges the managed bytes, never the resident pages: with a small collector target the pages hold freed memory the allocator has not returned yet, which no admission can release; the host free-memory floor still guards the machine. The managed bytes are the runtime's own `heapSize` where its heap already contains its external memory (JavaScriptCore: `heapSize` includes `extraMemorySize`, so `heapUsed + external` counted native strings and buffers twice and `heapUsed` can lag a native allocation), else the heap in use plus the external buffers.
 * @see ./🧬️schema/🔣️.json */
export function graphMemoryPressureBytesV1(counters){
 if(![counters.rss,counters.heapUsed,counters.external].every(value=>Number.isSafeInteger(value)&&value>=0)||(counters.heapSize!==undefined&&!(Number.isSafeInteger(counters.heapSize)&&counters.heapSize>=0)))throw refuseBuildV1("invalid","memory.actual-graph-parent-memory-counters-required");
 return counters.heapSize??counters.heapUsed+counters.external;
}
/** 🧮️ The heap size of JavaScriptCore in constant time (`bun:jsc` `heapSize`, never `heapStats`, which walks the heap in about 150 ms); `undefined` on a runtime without it. */
const runtimeHeapSizeV1=(()=>{let read;try{read=process.getBuiltinModule?.("bun:jsc")?.heapSize;}catch{}return typeof read==="function"?()=>{try{const value=read();return Number.isSafeInteger(value)&&value>=0?value:undefined;}catch{return undefined;}}:()=>undefined;})();
/** 🔁️ Lets the event loop turn (`collectYieldMilliseconds`): a collection inside the call that released memory still sees that call's stack and keeps what it dropped, so a settling collects only after this turn. */
export const yieldGraphTurnV1=(policy=P)=>new Promise(resolve=>setTimeout(resolve,policy.collectYieldMilliseconds));
export function createMemoryPortsV1(){
 return Object.freeze({
  sample:()=>{const counters=process.memoryUsage(),heapSize=runtimeHeapSizeV1();return graphMemoryPressureBytesV1(heapSize===undefined?counters:{...counters,heapSize});},
  collect:()=>{runtimeCollectGarbageV1(true);},
 });
}

/** 📏️ The bytes the service process and its pool may still take: where the environment declares a memory limit (`SEMIO_GRAPH_MEMORY_LIMIT_MB`, a private harness or a platform without cgroups) that limit less the resident memory of this process, otherwise the headroom of the cgroup they share (`memory.max` of the smallest enclosing limit minus `memory.current`) less the safety margin, a declared share of the limit; where no cgroup is readable the host answers with its total and free memory under the same margin. */
export function serviceMemoryHeadroomBytesV1({ports,policy=P,cgroup=cgroupMemoryHeadroomV1,free=hostAvailableBytesV1,total=totalmem,environment=process.env,usage=()=>footprintGateV1()?.admissionBytes()??process.memoryUsage().rss}={}){
 const declared=Number(environment[policy.limitEnvironment]);
 if(Number.isFinite(declared)&&declared>0){const limit=declared*MEGABYTE;return Math.floor(limit-usage()-limit*policy.safetyMarginBasisPoints/10000);}
 const reading=cgroup(ports),limit=reading!==undefined&&Number.isFinite(reading.limitBytes)?reading.limitBytes:total(),current=reading!==undefined?reading.currentBytes:total()-(free()??total());
 return Math.floor(limit-current-limit*policy.safetyMarginBasisPoints/10000);
}

const defaultSleep=(milliseconds,signal)=>new Promise((resolve,reject)=>{
 if(signal?.aborted){reject(signal.reason);return;}
 const onAbort=()=>{clearTimeout(timer);reject(signal.reason);},timer=setTimeout(()=>{signal?.removeEventListener("abort",onAbort);resolve();},milliseconds);
 signal?.addEventListener("abort",onAbort,{once:true});
});

/** 💾️ The durable learned owner peaks (the last growth samples of every kind, in bytes, oldest first) in one JSON file (atomic replace, a missing or damaged file reads as nothing learned). */
export function createGraphOwnerPeaksFileV1(path){
 return Object.freeze({
  read:()=>{try{const value=JSON.parse(readFileSync(path,"utf8"));return value!==null&&typeof value==="object"&&!Array.isArray(value)?value:{};}catch{return{};}},
  write:peaks=>{try{mkdirSync(dirname(path),{recursive:true});const temporary=path+"."+process.pid+".tmp";writeFileSync(temporary,JSON.stringify(peaks));renameSync(temporary,path);}catch{}},
 });
}

/**
 * 🧮️ The admission law of one more owner: the first owner always runs, an owner of a kind without a learned peak runs alone, otherwise the measured headroom (usage and safety margin already taken off), less what every in-flight owner is still expected to take (its estimate, never below what it has taken so far, less what it has taken), must cover the estimate of the new owner.
 * An in-flight owner older than `observedRampMilliseconds` is charged what it measurably holds (taken, plus `observedSlackBasisPoints` and `observedMarginMegabytes`, never above its estimate), so summed estimates of owners that hold little never block an owner while the measured headroom fits; a kind without a learned peak runs beside owners that are all observed instead of alone.
 * @param {{headroom:number;running:number;inflight:readonly {estimate:number;taken:number;ageMilliseconds?:number}[];estimate:number;learned:boolean;policy?:typeof GRAPH_MEMORY_POLICY_V1}} state
 */
export function graphOwnerAdmissionV1({headroom,running,inflight,estimate,learned,policy=P}){
 if(running===0)return true;
 const observed=owner=>owner.ageMilliseconds!==undefined&&owner.ageMilliseconds>=policy.observedRampMilliseconds,expected=owner=>observed(owner)?Math.min(owner.estimate,Math.ceil(owner.taken*(10000+policy.observedSlackBasisPoints)/10000)+policy.observedMarginMegabytes*MEGABYTE):owner.estimate;
 if(!learned&&!inflight.every(observed))return false;
 const remaining=inflight.reduce((sum,owner)=>sum+Math.max(0,expected(owner)-owner.taken),0);
 return headroom-remaining>=estimate;
}

/**
 * 🚦️ Admits project inferences against the headroom the service has left, soundly before any cost is learned: the estimate of an in-flight owner is the larger of the learned peak of its kind (else the declared guess) and the growth observed since it started (the measured growth of the headroom split between the running owners in proportion to what each is still expected to take); one more owner starts only when the measured headroom less the remaining estimates covers its own estimate; an owner of a kind without a learned peak runs alone until one of that kind completes; the peak of a kind is the largest growth of its last `peakSamples` completed owners (ageing: an outlier leaves the window after that many completions) and persists as those samples through the `peaks` port; when `attributable` is given, that growth is the change of this process, never what other processes took from the headroom; one owner always runs, so nothing deadlocks.
 * Every task receives `{away,scope}` (`scope` is the owner's stop flag, see `createOwnerScopeV1`): `away(work)` gives the owner slot back to the queue while `work` waits for something that costs this process nothing (a worker process inferring the project), so the admission bounds what the process holds, not what the workers hold. The slot is taken again when the work ends, so a task never runs its own code outside a slot.
 * What an owner is expected to take is the larger of the learned peak of its kind and the cost recorded for its own key (`estimate`), so a kind learned from shares of concurrent owners never admits more owners than the recorded costs allow; a sample taken while owners ran together only raises the learned peak of its kind. An owner that comes back from `away` is admitted again by the same law (a free slot, the headroom less the remaining estimates covering its estimate, or nobody else running), so the owners that wait for workers never return into the process all at once.
 * The wait is bounded: when at most one owner runs and the head of the queue has waited `waitBoundMilliseconds`, the smallest pending owner is admitted if its estimate fits the grant of one owner (`ownerLimitBytes`, else `grantMegabytes`); an estimate above the grant that the measured headroom still holds keeps waiting for the running owner and then runs (a machine with memory to spare is never refused for a project it can hold); only an estimate above both the grant and the headroom makes every waiter fail with {@link GraphMemoryRefusedErrorV1} (exit code 75); with a `fleet` port, after `fleetFallbackMilliseconds` the fleet is asked for the pending keys and the owners it takes fail with {@link GraphOwnerFleetErrorV1}.
 * ONE project can be the problem: with `ownerLimitBytes` (or the `limitBytes` of one `run`, the grant of an owner that runs alone) the governor ENFORCES what it measures. An owner whose growth passes the limit (its own growth when it runs alone, else its attributed share) is first confirmed by a full collection (garbage is not growth; at most one per `stopCollectMinimumMilliseconds`), and when it still passes, its scope is marked exceeded, so its inference stops at the next yield point with `GraphOwnerTooHeavyErrorV1`, nothing it took is learned into its kind (one heavy owner must not make every owner of the kind heavy), and `costs.record` receives what it took, stopped or not, under its `key`.
 * @param {{workers:number;headroom:()=>number;attributable?:()=>number;measure?:()=>number;measured?:(key:string)=>number|undefined;collect?:()=>void;ownerLimitBytes?:number;onStop?:(stop:{key:string;kind:string;takenBytes:number;limitBytes:number;seconds:number})=>void;costs?:{record:(row:{key:string;kind:string;takenBytes:number;seconds:number;stopped:boolean})=>void};estimateBytes?:number;decide?:(decision:{key:string;used:number;budget:number;kind?:string})=>void;peaks?:{read:()=>Record<string,number[]>;write:(peaks:Record<string,number[]>)=>void};sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;now?:()=>number;signal?:AbortSignal;report?:(line:string)=>void;environment?:Record<string,string|undefined>;policy?:typeof GRAPH_MEMORY_POLICY_V1}} options
 */
export function createMemoryGovernorV1({workers,headroom,attributable,measure,collect,hold,ask,retire,ownerLimitBytes=Infinity,onStop,costs,fleet,estimate,measured,estimateBytes=P.initialOwnerMegabytes*MEGABYTE,peaks,sleep=defaultSleep,now=()=>performance.now(),signal,report,decide,environment={},policy=P}){
 if(!Number.isSafeInteger(workers)||workers<1||typeof headroom!=="function"||!(estimateBytes>0))throw refuseBuildV1("invalid","memory.positive-worker-count-headroom-reading-and-owner");
 const ceilingOf=kind=>(String(kind).startsWith("root:")?policy.peakCeilingMegabytes:policy.grantMegabytes)*MEGABYTE;
 const queue=[],owners=new Set(),stats={waits:0,waitedMilliseconds:0,peakOwners:0,stops:0},learned=new Map(Object.entries(peaks?.read()??{}).filter(([,samples])=>Array.isArray(samples)&&samples.length>0&&samples.every(bytes=>Number.isFinite(bytes)&&bytes>=0)).map(([kind,samples])=>[kind,samples.slice(-policy.peakSamples).map(bytes=>bytes>=ceilingOf(kind)?estimateBytes:bytes)])),soloPeaks=new Map(),lowShares=new Map();
 let last=headroom(),own=attributable?.(),timer,pumping=false,serialSaid=false,lastReport=-Infinity,lastAdmit=-Infinity,lastCollect=-Infinity,lastDone=-Infinity,fleetAsked=false,resuming=0;
 const grantBytes=ownerLimitBytes<Infinity?ownerLimitBytes:policy.grantMegabytes*MEGABYTE;
  const say=(key,fields)=>{decide?.({key,used:fields.used,budget:fields.budget,kind:fields.kind});for(const line of renderGraphMemoryMessagesV1(key,{running:owners.size,kind:"",...fields},environment))report?.(line);};
 const megabytes=bytes=>Math.round(bytes/MEGABYTE),peakOf=kind=>learned.has(kind)?Math.max(policy.floorOwnerMegabytes*MEGABYTE,...learned.get(kind)):estimateBytes,recordedOf=row=>{if(row.key===undefined||estimate===undefined)return undefined;try{const bytes=estimate(row.key,row.kind);return Number.isFinite(bytes)&&bytes>0?bytes:undefined;}catch{return undefined;}},costOf=row=>Math.max(peakOf(row.kind),recordedOf(row)??0),knownOf=row=>learned.has(row.kind)||recordedOf(row)!==undefined,largestLearned=()=>Math.max(0,...[...learned.values()].map(samples=>Math.max(...samples)));
 const describeOf=(row,since,used,budget)=>({key:row.key??row.kind,kind:row.kind,seconds:Math.round((now()-since)/1000),need:megabytes(costOf(row)),limit:Math.round(policy.waitBoundMilliseconds/1000),available:megabytes(grantBytes),count:queue.length,used:megabytes(used),budget:megabytes(budget)});
 const growthOf=owner=>Math.max(0,(owners.size===1&&measure!==undefined?Math.max(0,measure()-owner.startBytes):owner.net)-owner.scope.credited);
 const enforce=()=>{
  for(const owner of owners){
   const limitBytes=owner.limitBytes??ownerLimitBytes;
   if(!(limitBytes<Infinity)||owner.scope.exceeded!==undefined||growthOf(owner)<=limitBytes)continue;
   if(collect!==undefined){if(now()-lastCollect<policy.stopCollectMinimumMilliseconds)continue;lastCollect=now();collect();if(growthOf(owner)<=limitBytes)continue;}
   const takenBytes=Math.max(owner.taken,growthOf(owner)),seconds=(now()-owner.since)/1000;
   owner.scope.exceed({takenBytes,limitBytes});owner.stopped=true;stats.stops++;
   say("stopped",{key:owner.key,kind:owner.kind,used:megabytes(takenBytes),budget:megabytes(limitBytes)});
   onStop?.({key:owner.key,kind:owner.kind,takenBytes,limitBytes,seconds});
  }
 };
 const sample=()=>{
  const free=headroom();
  if(owners.size>1)for(const owner of owners)owner.shared=true;
  const grown=attributable===undefined?undefined:(()=>{const now=attributable(),change=now-own;own=now;return change;})();
  if(owners.size===0){last=free;return free;}
  let delta=last-free;last=free;
  if(grown!==undefined)delta=delta>0?Math.min(delta,Math.max(0,grown)):Math.max(delta,Math.min(0,grown));
  const room=[...owners].map(owner=>Math.max(0,costOf(owner)-owner.taken)),open=room.reduce((sum,value)=>sum+value,0);
  [...owners].forEach((owner,index)=>{owner.net=Math.max(0,owner.net+(delta>0&&open>0?delta*room[index]/open:delta/owners.size));owner.taken=Math.max(owner.taken,owner.net-owner.scope.credited);});
  enforce();
  return free;
 };
 const inflight=()=>[...owners].map(owner=>({estimate:costOf(owner),taken:owner.taken,ageMilliseconds:now()-owner.since}));
 const announce=waiting=>{if(ask===undefined)return;const running=[...owners].find(owner=>owner.limitBytes!==undefined);try{if(running!==undefined)ask.set({key:running.key??running.kind,needMegabytes:megabytes(costOf(running)),alone:true});else if(waiting!==undefined)ask.set({key:waiting.key??waiting.kind,needMegabytes:megabytes(costOf(waiting)),alone:waiting.limitBytes!==undefined});else ask.clear();}catch{}};
 const fail=error=>{for(const waiter of queue.splice(0))waiter.reject(error);announce(undefined);};
 const pump=async()=>{
  if(pumping)return;pumping=true;
  try{
   while(queue.length&&owners.size<workers&&resuming===0){
    signal?.throwIfAborted();
    const spacing=lastAdmit+policy.admitMinimumMilliseconds-now();
    if(owners.size>0&&spacing>0){await sleep(spacing,signal);continue;}
    if(owners.size>0&&hold?.()===true){await sleep(policy.admitMinimumMilliseconds,signal);continue;}
    const capped=row=>{const limit=policy.kindLimits?.[row.kind];return limit!==undefined&&[...owners].filter(owner=>owner.kind===row.kind).length>=limit;},open=queue.findIndex(row=>!capped(row));
    if(open<0){await sleep(policy.pollMilliseconds,signal);continue;}
    if(open>0)queue.unshift(...queue.splice(open,1));
    const free=sample(),head=queue[0],waitedMilliseconds=now()-Math.max(head.since,lastAdmit,lastDone),shown=Math.max(0,free);
    let next=head,known=knownOf(next),estimate=costOf(next),state={headroom:free,running:owners.size,inflight:inflight(),estimate,learned:known},forced=false;
    const describe=()=>({key:next.key??next.kind,kind:next.kind,seconds:Math.round((now()-Math.max(head.since,lastAdmit,lastDone))/1000),need:megabytes(estimate),limit:Math.round(policy.waitBoundMilliseconds/1000),available:megabytes(grantBytes),count:queue.length});
    if(!graphOwnerAdmissionV1(state)){
     if(fleet!==undefined&&!fleetAsked&&waitedMilliseconds>=policy.fleetFallbackMilliseconds){
      fleetAsked=true;const keys=queue.map(row=>row.key??row.kind);say("fleet",{...describe(),used:megabytes(estimate),budget:megabytes(shown)});
      let taken=[];try{taken=[...await Promise.race([Promise.resolve(fleet({keys,seconds:Math.round(waitedMilliseconds/1000)})),sleep(policy.fleetAskMilliseconds,signal).then(()=>[])])??[]];}catch(error){signal?.throwIfAborted();}
      for(const row of queue.splice(0)){if(taken.includes(row.key??row.kind))row.reject(new GraphOwnerFleetErrorV1(row.key??row.kind));else queue.push(row);}
      continue;
     }
     if(owners.size>1&&waitedMilliseconds>=policy.waitBoundMilliseconds){
      const smallest=queue.filter(row=>!capped(row)).reduce((best,row)=>costOf(row)<costOf(best)?row:best,head),need=costOf(smallest);
      if(need<=grantBytes&&need<=free){next=smallest;known=knownOf(next);estimate=need;state={...state,estimate,learned:known};forced=true;say("admittedAlone",{...describe(),key:next.key??next.kind,kind:next.kind,need:megabytes(need),used:megabytes(need),budget:megabytes(shown)});}
     }
     if(owners.size<=1&&waitedMilliseconds>=policy.waitBoundMilliseconds){
      next=queue.filter(row=>!capped(row)).reduce((best,row)=>costOf(row)<costOf(best)?row:best,head);known=knownOf(next);estimate=costOf(next);state={...state,estimate,learned:known};
      const fields={...describe(),used:megabytes(estimate),budget:megabytes(shown)};
      if(estimate>grantBytes&&estimate>free){say("refused",fields);throw new GraphMemoryRefusedErrorV1({key:fields.key,needBytes:estimate,availableBytes:grantBytes,freeBytes:shown,seconds:fields.seconds,message:renderGraphMemoryMessagesV1("refused",{running:owners.size,...fields},environment).join("\n")});}
      if(estimate<=grantBytes){forced=true;say("admittedAlone",fields);}
     }
    }
    if(forced||graphOwnerAdmissionV1(state)){
     if(owners.size===0&&free<estimate){if(!serialSaid){serialSaid=true;say("serial",{used:megabytes(estimate),budget:megabytes(free)});}}
     else if(serialSaid){serialSaid=false;say("resumed",{used:megabytes(estimate),budget:megabytes(free)});}
     queue.splice(queue.indexOf(next),1);const owner={kind:next.kind,key:next.key,limitBytes:next.limitBytes,taken:0,net:0,since:now(),startBytes:measure?.()??0,scope:createOwnerScopeV1(next.key??next.kind),stopped:false};owners.add(owner);next.owner=owner;stats.peakOwners=Math.max(stats.peakOwners,owners.size);lastAdmit=now();
     if(next.waited){stats.waits++;stats.waitedMilliseconds+=now()-next.since;}
     next.resolve(owner);announce(queue[0]);continue;
    }
    for(const waiter of queue)waiter.waited=true;
    if(now()-lastReport>=policy.progressMilliseconds){
     lastReport=now();
     if(!known)say("learning",{...describe(),used:megabytes(estimate),budget:megabytes(shown)});
     else say("waiting",{...describe(),used:megabytes(state.inflight.reduce((sum,row)=>sum+Math.max(row.estimate,row.taken),0)),budget:megabytes(Math.max(0,free+state.inflight.reduce((sum,row)=>sum+row.taken,0)))});
    }
    announce(head);
    await sleep(policy.pollMilliseconds,signal);
   }
  }catch(error){fail(error);}
  finally{pumping=false;}
 };
 const onAbort=()=>fail(signal.reason);
 signal?.addEventListener("abort",onAbort,{once:true});
 return Object.freeze({
  async run(task,{kind="owner",key,limitBytes}={}){
   signal?.throwIfAborted();
   const owner=await new Promise((resolve,reject)=>{queue.push({kind,key,limitBytes,resolve,reject,since:now(),waited:false});pump();});
   if(timer===undefined){timer=setInterval(()=>{sample();announce(queue[0]);},policy.pollMilliseconds);timer.unref?.();}
   const resume=async()=>{
    const since=now();resuming++;
    try{
     while(owners.size>0){
      const free=sample(),inflightNow=inflight();
      if(owners.size<workers&&graphOwnerAdmissionV1({headroom:free,running:owners.size,inflight:inflightNow,estimate:costOf(owner),learned:true}))return;
      if(now()-lastReport>=policy.progressMilliseconds){lastReport=now();say("waiting",describeOf(owner,since,inflightNow.reduce((sum,row)=>sum+Math.max(row.estimate,row.taken),0),Math.max(0,free+inflightNow.reduce((sum,row)=>sum+row.taken,0))));}
      await sleep(policy.pollMilliseconds,signal);
     }
    }finally{resuming--;}
   };
   const away=async work=>{owners.delete(owner);if(queue.length)pump();let value;try{value=await work();}catch(error){owners.add(owner);throw error;}try{await resume();}finally{owners.add(owner);if(queue.length)pump();}return value;};
   try{return await task({away,scope:owner.scope});}
   finally{
    sample();lastDone=now();
    try{retire?.(Math.max(0,owner.net-owner.scope.credited));}catch{}last=headroom();
    const own=(()=>{try{const bytes=key===undefined?undefined:measured?.(key);return Number.isFinite(bytes)&&bytes>=0?bytes:undefined;}catch{return undefined;}})();
    if(key!==undefined)try{costs?.record({key,kind:owner.kind,takenBytes:own!==undefined?own:Math.max(owner.taken,owner.stopped&&measure!==undefined?Math.max(0,measure()-owner.startBytes-owner.scope.credited):0),seconds:(now()-owner.since)/1000,stopped:owner.stopped});}catch{}
    if(!owner.stopped){
     const kind=owner.kind,samples=learned.get(kind)??[],taken=Math.min(own!==undefined?own:owner.taken,ceilingOf(kind)),window=policy.peakSamples,keep=list=>{learned.set(kind,list.slice(-window));peaks?.write(Object.fromEntries(learned));};
     if(!owner.shared||own!==undefined){soloPeaks.set(kind,Math.max(soloPeaks.get(kind)??0,taken));lowShares.delete(kind);keep([...samples,taken]);}
     else{
      const largest=samples.length===0?0:Math.max(...samples),bounded=Math.min(taken,Math.max(soloPeaks.get(kind)??0,estimateBytes));
      if(samples.length===0||bounded>largest){lowShares.delete(kind);keep([...samples,bounded]);}
      else if(taken<=largest/2){const count=(lowShares.get(kind)??0)+1;if(count>=4*window){lowShares.delete(kind);keep([taken]);}else lowShares.set(kind,count);}
      else lowShares.delete(kind);
     }
    }
    owners.delete(owner);announce(queue[0]);if(owners.size===0&&timer!==undefined){clearInterval(timer);timer=undefined;}if(queue.length)pump();
   }
  },
  pressure:()=>headroom()<policy.hostAvailableFloorMegabytes*MEGABYTE,
  stats:()=>({stops:stats.stops,waits:stats.waits,waitedMilliseconds:Math.round(stats.waitedMilliseconds),peakOwners:stats.peakOwners,ownerCostMegabytes:megabytes(Math.max(estimateBytes*(learned.size===0?1:0),largestLearned())),kinds:Object.fromEntries([...learned].map(([kind,samples])=>[kind,megabytes(Math.max(...samples))]))}),
  dispose:()=>{signal?.removeEventListener("abort",onAbort);clearInterval(timer);timer=undefined;try{ask?.clear();}catch{}},
 });
}

/** 🙋️ The port through which the governor of a read claims from the one budget of its machine (the directory of the host capacity gate, the heartbeat the asks declare): the pool of the machine reads these claims with the grants of the gate, so the read has the first claim and the pool gives memory back when its first waiting owner does not fit; `undefined` when the environment declares no gate directory that can be materialized.
 * @see ../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🙋️asks/🟦️.ts */
export function graphHostAskV1(environment=process.env){
 try{return createHostAskV1({directory:hostCapacityDirectoryV1(environment),policy:HOST_ASK_POLICY_V1});}catch{return undefined;}
}

/** 🛂️ The governor of the project inference of the service: the headroom is the cgroup headroom of the service (see {@link serviceMemoryHeadroomBytesV1}), shared by the process and its pool. */
export function createGraphParentMemoryGovernorV1(options){
 const ports=options.ports??createMemoryPortsV1(),host=options.headroom??(()=>serviceMemoryHeadroomBytesV1({policy:options.policy??P})),budget=options.budgetBytes;
 let base=options.baselineBytes??0;
 const grown=()=>{const bytes=ports.sample();base=Math.min(base,bytes);return bytes-base;};
 return createMemoryGovernorV1({...options,retire:bytes=>{base=Math.min(base+bytes,ports.sample());options.retire?.(bytes);},hold:options.hold??(()=>{const gate=footprintGateV1();return gate!==undefined&&gate.headroomBytes()<0;}),measure:options.measure??ports.sample,collect:options.collect??ports.collect,headroom:budget===undefined?host:()=>Math.min(host(),budget-grown()),attributable:options.attributable??(options.headroom===undefined&&cgroupMemoryHeadroomV1()===undefined?ports.sample:undefined)});
}

/** 📐️ (A machine of at least `serveHostMegabytes` serves the fleet's graph, so its parent may grow by `serveHostShare` of the memory: six to eight inferences at once inside its grant.) The managed bytes the parent of a graph read may add to what it already holds when a read starts (the growth the governor and the collector measure against the managed bytes at their creation, so a parent that keeps a large resident state is not held to one project at a time): the declared budget (`parentManagedMegabytes`, about half of the physical footprint the parent should keep under 4 GB), less when the capacity grant of the run leaves the parent a smaller share; never below the minimum budget of the governor. */
export function graphParentManagedBytesV1(environment=process.env,policy=P){
 let megabytes=policy.parentManagedMegabytes;
 const host=hostMemoryMegabytesV1();if(host>0)megabytes=host>=policy.serveHostMegabytes?Math.max(megabytes,Math.floor(host*policy.serveHostShare)):Math.min(megabytes,Math.floor(host*policy.parentHostShare));
 const text=environment[policy.budgetEnvironment],explicit=text===undefined||text===""?NaN:Number(text);
 if(Number.isFinite(explicit)&&explicit>=policy.minimumBudgetMegabytes)megabytes=Math.floor(explicit);
 try{const allocation=graphMemoryAllocationV1(environment,policy);if(allocation.qualified)megabytes=Math.min(megabytes,allocation.parentMegabytes);}catch{}
 return Math.max(policy.minimumBudgetMegabytes,megabytes)*MEGABYTE;
}

/** 🎫️ Refreshes the recycle threshold only from the same currently live funded reservation. */
export function graphCurrentRecycleBudgetV1(environment,initialBytes){
 try{const allocation=graphMemoryAllocationV1(environment);if(allocation.qualified&&allocation.reservedMegabytes>0)return Math.min(graphParentManagedBytesV1(environment),allocation.parentMegabytes*MEGABYTE);}catch{}
 return initialBytes;
}

/**
 * 🧹️ The collector of the graph parent: JavaScriptCore keeps what the parent allocated for many projects until a collection runs, and the physical footprint (macOS `phys_footprint`) holds all of it, so after every `collectEveryProjects` finished projects it reads the managed bytes (constant time) and runs one full collection when they passed the trigger (`collectAboveMegabytes`, then `collectGrowthMegabytes` above what survived the last collection, never twice within `collectMinimumIntervalMilliseconds`, and after a collection that took C milliseconds not before C * (100 - collectDutyPercent) / collectDutyPercent milliseconds have passed, so forced collections of a heap that takes seconds to walk never take more than `collectDutyPercent` of the wall time); the trigger never follows the resident set, which a collection does not lower. `finish` collects at the end of a wave and answers what the wave held (peak and surviving managed bytes, collections), `afterProjectSettled` and `settle` let the event loop turn first so the collection no longer sees the stack of the call that ended the wave, `headroomBytes` is what the budget leaves.
 * @param {{ports?:{sample:()=>number;collect:()=>void};policy?:typeof GRAPH_MEMORY_POLICY_V1;budgetBytes?:number;now?:()=>number}} [options]
 */
export function createParentCollectorV1({ports=createMemoryPortsV1(),policy=P,budgetBytes=policy.parentManagedMegabytes*MEGABYTE,baselineBytes=ports.sample(),now=()=>performance.now()}={}){
 const above=policy.collectAboveMegabytes*MEGABYTE,growth=policy.collectGrowthMegabytes*MEGABYTE;
 let since=0,next=above,lastAt=-Infinity,quietUntil=-Infinity,peak=0,live=0,collections=0,milliseconds=0;
 const note=bytes=>{if(bytes>peak)peak=bytes;return bytes;};
 const run=()=>{const started=now();ports.collect();lastAt=now();milliseconds+=lastAt-started;collections++;live=ports.sample();next=Math.max(above,live+growth);quietUntil=lastAt+Math.max(policy.collectMinimumIntervalMilliseconds,Math.max(0,lastAt-started)*(100-policy.collectDutyPercent)/policy.collectDutyPercent);return live;};
 const due=()=>{if(++since<policy.collectEveryProjects)return false;since=0;return!(note(ports.sample())<next||now()<quietUntil);};
 const finish=()=>{note(ports.sample());run();const row=Object.freeze({peakBytes:peak,liveBytes:live,collections,collectMilliseconds:Math.round(milliseconds)});peak=live;collections=0;milliseconds=0;return row;};
 return Object.freeze({
  afterProject(){return due()?(run(),true):false;},
  async afterProjectSettled(){if(!due())return false;await yieldGraphTurnV1(policy);run();return true;},
  finish,
  async settle(){await yieldGraphTurnV1(policy);return finish();},
  headroomBytes:()=>budgetBytes-(note(ports.sample())-baselineBytes),
 });
}

/**
 * 🧶️ Creates a bounded table that makes equal long strings one instance: equal paths, input lists and keys of thousands of projects cost memory once. A table over its character bound is cleared, never grown.
 * @param {{maximumCharacters?:number;minimumLength?:number}} [options]
 */
export function createStringInternerV1({maximumCharacters=P.maximumInternedCharacters,minimumLength=P.minimumInternedLength}={}){
 const table=new Map();let characters=0,hits=0,clears=0;
 return Object.freeze({
  share(text){
   if(text.length<minimumLength)return text;
   const known=table.get(text);if(known!==undefined){hits++;return known;}
   if(characters+text.length>maximumCharacters){table.clear();characters=0;clears++;}
   table.set(text,text);characters+=text.length;return text;
  },
  stats:()=>({entries:table.size,characters,hits,clears}),
  clear(){table.clear();characters=0;},
 });
}

/**
 * 🔤️ Replaces every long string value of a freshly parsed JSON value by the shared instance of `interner`, in place and without touching object keys, array lengths or any non-string value, so the value serializes to the identical bytes.
 * @template T
 * @param {T} value
 * @param {ReturnType<typeof createStringInternerV1>} interner
 * @returns {T}
 */
export function internJsonStringsV1(value,interner){
 footprintPulseV1();
 const pending=[value];
 while(pending.length){
  const item=pending.pop();
  if(Array.isArray(item)){
   for(let index=0;index<item.length;index++){const child=item[index];if(typeof child==="string")item[index]=interner.share(child);else if(child!==null&&typeof child==="object")pending.push(child);}
  }else if(item!==null&&typeof item==="object"){
   for(const key of Object.keys(item)){const child=item[key];if(typeof child==="string")item[key]=interner.share(child);else if(child!==null&&typeof child==="object")pending.push(child);}
  }
 }
 return value;
}

/** 🌍️ The process wide table that shares strings between inference results, stored fragments and expanded input lists. */
export const graphStringInternerV1=createStringInternerV1();

/** 🌲️ Parses `ps -A -o pid=,ppid=,rss=` (rss in KiB) into rows of bytes; any line that is not three integers is skipped. */
export function psProcessRowsV1(text){
  const rows=[];
  for(const line of String(text).split("\n")){
    const match=/^\s*(\d+)\s+(\d+)\s+(\d+)\s*$/u.exec(line);
    if(match)rows.push({pid:Number(match[1]),ppid:Number(match[2]),rssBytes:Number(match[3])*1024});
  }
  return rows;
}

/** 🌳️ Sums the resident bytes of one process and all its descendants; 0 when the process is not in the rows. */
export function processTreeBytesV1(rows,pid){
  if(!rows.some(row=>row.pid===pid))return 0;
  const children=new Map();
  for(const row of rows){const list=children.get(row.ppid);if(list)list.push(row);else children.set(row.ppid,[row]);}
  const byPid=new Map(rows.map(row=>[row.pid,row])),seen=new Set([pid]),pending=[pid];
  let total=0;
  while(pending.length){
    const current=pending.pop();total+=byPid.get(current).rssBytes;
    for(const child of children.get(current)??[])if(!seen.has(child.pid)){seen.add(child.pid);pending.push(child.pid);}
  }
  return total;
}

/** 📏️ Reads the resident bytes of this process tree, asking `ps` at most once per `maximumAgeMilliseconds`; a platform without `ps` or a failing `ps` answers the process's own resident bytes. */
export function createProcessTreeMemoryV1({pid=process.pid,platform=process.platform,run=()=>{const result=spawnSync("ps",["-A","-o","pid=,ppid=,rss="],{encoding:"utf8"});if(result.status!==0)throw Error("ps failed");return result.stdout;},own=()=>process.memoryUsage.rss(),now=Date.now,maximumAgeMilliseconds=1000}={}){
  let at=-Infinity,last=0;
  return()=>{
    if(platform==="win32")return own();
    const time=now();
    if(time-at<maximumAgeMilliseconds)return last;
    try{const bytes=processTreeBytesV1(psProcessRowsV1(run()),pid);last=bytes>0?bytes:own();}catch{last=own();}
    at=time;return last;
  };
}
