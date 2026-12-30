import{machinePathV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {existsSync,readFileSync,readdirSync,statSync} from "node:fs";
import {open,readdir} from "node:fs/promises";
import {readBoundedRecordV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import {CURRENT_PHYSICAL_CONCURRENCY_V1,mapBoundedV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts";
import {execFile} from "node:child_process";
import {homedir,hostname} from "node:os";
import {join,resolve} from "node:path";
import type {FleetCacheFaultV1} from "../../🌐️remote-execution/🚢️status/🟦️.ts";
import type {GapWindowV1,ReplicaGapReaderV1,ReplicaHeadReaderV1} from "../../../../🤝️shared-worktree/🩺️attest/🟦️.ts";
import type {ReplicaViewDifferenceV1,ReplicaViewReaderV1} from "../../../../🤝️shared-worktree/🩺️attest/🌳️views/🟦️.ts";
import type {LeaseHolderV1} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/📋️status/🟦️.ts";
import sessionSchema from "../../🔧️tools/🏗️bazel/🧵️sessions/🧬️schema/🔣️.json" with {type:"json"};
import unitCacheSchema from "../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json" with {type:"json"};
import generationSchema from "../../🕸️graph/🕰️generations/🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {fleetTextV1} from "../🟦️.ts";
import {profilePhaseV1,repoProfileV1} from "../../⏱️profile/🟨️.mjs";
import {readNativeFleetV1,type FleetHeadReadingV1} from "./🦀️native/🟦️.ts";
import {compileJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {shareFleetAttestationsV1,type FleetAttestationFrameV1} from "./🩺️attestations/🟦️.ts";
import type {BacklogReadV1,TicketActivityObservationV1} from "../../../../🤝️shared-worktree/🔁️replica/🌊️backlog/🟦️.ts";
import {storeGateV1} from "../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {fleetWorkerDiskV1,type FleetWorkerDiskV1} from "../💽️worker-disk/🟦️.ts";
import {FLEET_COLLECT_POLICY_V1,fleetCollectLastV1,type FleetCollectLastV1} from "../../🧺️fleet-collect/🟦️.ts";
import type {HostWardenMirrorV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import type {FleetBazelSlotFactV1,FleetCapacityWaiterFactV1,FleetCasFactV1,FleetOffloadFactV1,FleetFactsV1,FleetGrantFactV1,FleetHolderFactV1,FleetLanguageV1,FleetSealedEntryFactV1,FleetWorkerCrashLoopV1,FleetWorkerHealV1,FleetWorkerHostNameV1,FleetWorkerMappingV1,FleetWorkerMemoryV1,FleetWorkerTreeV1,FleetSourceV1,FleetStandingFactV1,FleetWaiterFactV1} from "../🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 📥️ The readers of the fleet status: each one asks an existing status reader of the build (leases, capacity, Bazel slots, cache ledger, sealed store, graph generation pointer) and turns the answer into the facts the aggregation reads. A reader never takes a lease, never loads the graph and never writes; a reader that fails is reported in `sources` and leaves its section out.
 * @see ../🟦️.ts the aggregation, ../🧬️schema/🔣️.json the facts */
const policy=schema.definitions.Policy.const;
export const REPOSITORY_LEASE_DIRECTORY_FLEET_V1=".cache/b/l/m/data";
/** 🔌️ What a reader may use from its surroundings; tests replace it. */
export type FleetReaderContextV1=Readonly<{root:string;environment:NodeJS.ProcessEnv;language:FleetLanguageV1;now:()=>number;origin?:string;workerOrigin?:string;signal?:AbortSignal;storeObservation?:()=>Promise<string|undefined>;sharedAttestations?:ReturnType<typeof shareFleetAttestationsV1>;publish?:(facts:Partial<FleetFactsV1>)=>void}>;
export type FleetReaderV1=(context:FleetReaderContextV1)=>Promise<Partial<FleetFactsV1>>;
export type FleetReadersV1=Readonly<Partial<Record<FleetSourceV1["id"],FleetReaderV1>>>;

/** 🚪️ The fleet store of a reader, asked at the gate first: `undefined` without a store, the root while it answers, and a refusal that names why in the chosen language (the source then shows as failed with that reason) when it holds its opens, does not answer or is gone, so no reader blocks on it.
 * @see ../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts */
export async function fleetStoreOfReaderV1(context:FleetReaderContextV1):Promise<string|undefined>{
 if(context.storeObservation!==undefined)return context.storeObservation();
 const {fleetStoreRootV1}=await import("../../🌐️remote-cache/🛰️fleet/🟦️.ts"),store=context.environment.SEMIO_FLEET_STORE_ROOT??fleetStoreRootV1(context.root);
 if(store===undefined||store==="")return undefined;
 await storeGateV1.settle(store);
 const skipped=storeGateV1.skip(store);
 if(skipped!==undefined)throw Error(skipped[context.language]);
 return store;
}

const standingOf=(row:NonNullable<LeaseHolderV1["standing"]>):FleetStandingFactV1=>({state:row.state,...row.priority===undefined?{}:{priority:row.priority},...row.phase===undefined?{}:{phase:row.phase},...row.done===undefined?{}:{done:row.done},...row.total===undefined?{}:{total:row.total},...row.etaMinutes===undefined?{}:{etaMinutes:row.etaMinutes},...row.etaOverdue?{etaOverdue:true}:{},...row.implementationDigest===undefined?{}:{implementationDigest:row.implementationDigest},...row.implementationAgeSeconds===undefined?{}:{implementationAgeSeconds:row.implementationAgeSeconds},...row.parentPid===undefined?{}:{parentPid:row.parentPid},...row.chain===undefined?{}:{chain:[...row.chain]},...row.silentSeconds===undefined?{}:{silentSeconds:row.silentSeconds},...row.staleIds===undefined?{}:{staleIds:[...row.staleIds]}});

/** 🔒️ Leases: holders, waiters and cycles of the checkout's lease directory, with the history of the kinds of hold the waiters queue behind. */
export const readFleetLeasesV1:FleetReaderV1=async context=>{
 const {readLeaseReportV1}=await import("../../../../../../../🔨️modules/🏃️process/🔒️leases/📋️status/🟦️.ts");
 const {leaseRegistryRootV1,readLeaseHistoryV1}=await import("../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🗂️registry/🟦️.ts");
 const {leaseHistoryKeyV1}=await import("../../../../../../../🔨️modules/🏃️process/🔒️leases/📈️standing/🟦️.ts");
 const directory=resolve(machinePathV1(context.root,REPOSITORY_LEASE_DIRECTORY_FLEET_V1)),report=readLeaseReportV1(directory,context.environment,context.now(),0),registry=leaseRegistryRootV1(context.environment);
 const holders:FleetHolderFactV1[]=report.holders.map(row=>({pid:row.pid,resource:row.resource,mode:row.mode,class:row.class,heldSeconds:row.heldSeconds,...row.command===undefined?{}:{command:row.command},...row.session===undefined?{}:{session:row.session},...row.agent===undefined?{}:{agent:row.agent},...row.standing===undefined?{}:{standing:standingOf(row.standing)}}));
 const waiters:FleetWaiterFactV1[]=report.waiters.map(row=>({pid:row.pid,resource:row.resource,mode:row.mode,class:row.class,waitedSeconds:row.waitedSeconds,blockers:[...row.blockers],...row.position===undefined?{}:{position:row.position},...row.command===undefined?{}:{command:row.command},...row.session===undefined?{}:{session:row.session},...row.agent===undefined?{}:{agent:row.agent},...row.priority===undefined?{}:{priority:row.priority},historyKey:leaseHistoryKeyV1(row.resource,row.command??"")}));
 const history:Record<string,readonly number[]>={};
 for(const row of waiters){const key=row.historyKey!;if(!(key in history))history[key]=readLeaseHistoryV1(registry,directory,key);}
 return {leases:{holders,waiters,cycles:report.cycles.map(cycle=>cycle.members.join(" → "))},history};
};

type AgentSessionsV1=typeof import("../../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🗄️store/🟦️.ts");
const agentOf=(sessions:AgentSessionsV1,environment:NodeJS.ProcessEnv,address:string|undefined,cache:Map<string,string|undefined>):string|undefined=>{
 if(address===undefined)return undefined;
 if(cache.has(address))return cache.get(address);
 const parsed=sessions.parseAgentSessionAddressV1(address),found=parsed===undefined?undefined:sessions.readAgentSessionV1(sessions.agentSessionStoreV1(sessions.agentSessionRegistryRootV1(environment),parsed.worktree),parsed.id)?.agent.id;
 cache.set(address,found);return found;
};

const agentField=(sessions:AgentSessionsV1,environment:NodeJS.ProcessEnv,address:string|undefined,cache:Map<string,string|undefined>):{agent?:string}=>{const agent=agentOf(sessions,environment,address,cache);return agent===undefined?{}:{agent};};

/** 🌡️ Capacity: the host sample, the live grants (reserved against really used), the queue in decision order and what earlier runs of each operation took. */
export const readFleetCapacityV1:FleetReaderV1=async context=>{
 const {describeHostReasonV1,hostCapacityDirectoryV1,readHostCapacityStatusV1,readHostEstimateStoreV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts");
 const {BUILD_HOST_CAPACITY_POLICY_V1,createCapacityControlV1}=await import("../../🌡️host-capacity/🎛️control/🟦️.ts");
 const sessions=await import("../../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🗄️store/🟦️.ts");
 const control=createCapacityControlV1();
 try{
  const directory=hostCapacityDirectoryV1(context.environment),policy=BUILD_HOST_CAPACITY_POLICY_V1,snapshot=await readHostCapacityStatusV1({directory,policy,control:control.control,now:context.now}),now=context.now(),agents=new Map<string,string|undefined>();
  const grants:FleetGrantFactV1[]=snapshot.grants.map(row=>({id:row.id,operation:row.operation,pid:row.pid,jobs:row.jobs,reservedMegabytes:row.reservedMegabytes,observedMegabytes:row.observedMegabytes,heldSeconds:Math.max(0,Math.floor((now-row.admittedAtMs)/1000)),...row.phase===undefined?{}:{phase:row.phase},...row.lentSinceMs===undefined?{}:{lent:true},...row.session===undefined?{}:{session:row.session},...agentField(sessions,context.environment,row.session,agents)}));
  const order=new Map(snapshot.evaluation.decisions.map((row,index)=>[row.id,index] as const)),reasons=new Map(snapshot.evaluation.decisions.map(row=>[row.id,row.reason] as const));
  const waiters:FleetCapacityWaiterFactV1[]=[...snapshot.waiters].sort((left,right)=>(order.get(left.request.id)??Infinity)-(order.get(right.request.id)??Infinity)||left.arrivedAtMs-right.arrivedAtMs).map((row,index)=>{
   const reason=reasons.get(row.request.id)??"queue-order",text=reason==="fits"||reason==="reduced"||reason==="override"||reason==="shrunk"||reason==="lent"||reason==="backfilled"?reason:describeHostReasonV1(context.language,reason);
   return {id:row.request.id,operation:row.request.operation,pid:row.pid,needMegabytes:row.request.fixedMegabytes+row.request.minimumJobs*row.request.perJobMegabytes,waitedSeconds:Math.max(0,Math.floor((now-row.arrivedAtMs)/1000)),reason,reasonText:text,position:index+1,...row.session===undefined?{}:{session:row.session},...agentField(sessions,context.environment,row.session,agents)};
  });
  const store=readHostEstimateStoreV1(directory),wanted=new Set([...grants.map(row=>row.operation),...waiters.map(row=>row.operation)]),active:Record<string,readonly number[]>={};
  for(const operation of wanted){const samples=store.classes[operation]?.samples;if(samples)active[operation]=samples.map(row=>row.activeMilliseconds).reverse();}
  const host=snapshot.host;
  return {host:{ageSeconds:Math.max(0,Math.floor((now-host.atMs)/1000)),platform:host.platform,cores:host.cores,totalMegabytes:host.totalMegabytes,availableMegabytes:host.availableMegabytes,pressure:host.pressure,swapUsedMegabytes:host.swapUsedMegabytes,load:host.load},capacity:{floorMegabytes:snapshot.evaluation.floorMegabytes,headroomMegabytes:snapshot.evaluation.headroomMegabytes,capacityMegabytes:Math.max(0,host.totalMegabytes-snapshot.evaluation.floorMegabytes),grants,waiters},activeMilliseconds:active};
 }finally{control.dispose();}
};

/** 🏗️ Bazel: every slot with an output base, the server process living in it and its memory, and what the slot remembers. */
export const readFleetBazelV1:FleetReaderV1=async context=>{
 const {observeTreeMegabytesV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts");
 const {repositoryCachePartitionRootDataV1}=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts");
 const {bazelServerDirectoryV1,listBazelSlotsV1,readBazelServerPidSyncV1,readBazelSlotStateSyncV1}=await import("../../🔧️tools/🏗️bazel/🧵️sessions/📖️status/🟦️.ts");
 const server=bazelServerDirectoryV1(repositoryCachePartitionRootDataV1(context.root,"products")),slots:(Omit<FleetBazelSlotFactV1,"treeMegabytes">&{treeMegabytes:Promise<number|null>|null})[]=[];
 for(const slot of listBazelSlotsV1(server)){
  const pid=readBazelServerPidSyncV1(join(server,slot)),state=readBazelSlotStateSyncV1(server,slot);
  slots.push({slot,pid:pid??null,treeMegabytes:pid===undefined?null:observeTreeMegabytesV1(pid).catch(()=>null),...state===undefined?{}:{key:state.key,usedAt:state.usedAt,...state.session===undefined?{}:{session:state.session},...state.agent===undefined?{}:{agent:state.agent}}});
 }
 const trees=await Promise.all(slots.map(row=>row.treeMegabytes));
 return {bazel:{slotPrefix:sessionSchema.definitions.Policy.const.leases.slotPrefix,slots:slots.map((row,index)=>({...row,treeMegabytes:trees[index]!}))}};
};

/** 💾️ Storage: the images and areas of the cache ledger from statfs and the size ledger (no tree is walked) and the machine budget plan. */
export const readFleetStorageV1:FleetReaderV1=async context=>{
 const {cacheLedgerV1}=await import("../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts");
 const {machineHostFloorV1,machinePolicyV1,planMachineBudgetV1,resolveMachineTotalV1}=await import("../../../⚡️caching/💾️storage/🧾️ledger/🎚️machine/🟦️.ts");
 const {cacheRunnerPortsV1,machineHostFreeBytesV1,machineHostTotalBytesV1,machineUsesV1,reportCacheLedgerV1}=await import("../../🧹️cache-gc/🏃️runner/🟦️.ts");
 const ledger=cacheLedgerV1(),ports=cacheRunnerPortsV1({signal:context.signal??new AbortController().signal,progress:async()=>{},exclusive:async()=>undefined}),report=await reportCacheLedgerV1(context.root,ledger,ports),declared=machinePolicyV1();
 const fileText=(()=>{try{return readFileSync(join(context.root,...ledger.roots.repository.directory.split("/"),declared.file),"utf8");}catch{return undefined;}})(),total=resolveMachineTotalV1({environment:context.environment,...fileText===undefined?{}:{fileText}},declared);
 const plan=planMachineBudgetV1({totalBytes:total.bytes,hostFreeBytes:machineHostFreeBytesV1(context.root),hostTotalBytes:machineHostTotalBytesV1(context.root),uses:machineUsesV1(report)},declared);
 return {storage:{hostFreeBytes:machineHostFreeBytesV1(context.root),hostFreeFloorBytes:machineHostFloorV1(declared,machineHostTotalBytesV1(context.root)),images:report.partitions.map(row=>({id:row.id,kind:row.kind,state:row.state,usedBytes:row.usedBytes,capacityBytes:row.capacityBytes,budgetBytes:row.budgetBytes,source:row.source})),overAreas:report.areas.filter(row=>row.over).map(row=>row.id),machine:{totalBytes:plan.totalBytes,effectiveTotalBytes:plan.effectiveTotalBytes,usedBytes:plan.usedBytes,footprintBytes:plan.footprintBytes,overBytes:plan.overBytes,evictBytes:plan.evictBytes,blockedBytes:plan.blockedBytes,source:total.source}}};
};

const promotionOf=(path:string):FleetSealedEntryFactV1["last"]=>{
 try{const lines=readFileSync(path,"utf8").split("\n").filter(Boolean),row=JSON.parse(lines[lines.length-1]!) as {atMs?:unknown;added?:unknown;removed?:unknown;changed?:unknown};return Number.isSafeInteger(row.atMs)&&Number.isSafeInteger(row.added)&&Number.isSafeInteger(row.removed)&&Number.isSafeInteger(row.changed)?{atMs:row.atMs as number,added:row.added as number,removed:row.removed as number,changed:row.changed as number}:undefined;}catch{return undefined;}
};
/** 🏛️ Sealed implementation: the mode, and for every entry of the store its pointer, whether the live tree still equals the tree it was captured from (stat only, nothing is hashed unless a stamp moved), a blocked promotion and the last promotion. */
export const readFleetSealedV1:FleetReaderV1=async context=>{
 const {implementationModeV1,readSealedBlockedV1,readSealedPointerV1,readSealedReceiptV1,sealedEntryOfV1,sealedManagerStampedFilesV1,sealedPointerOfV1,sealedStoreDirectoryV1,sealedTreeDriftV1}=await import("../../🏛️sealed/🟦️.ts");
 const store=sealedStoreDirectoryV1(context.root),mode=implementationModeV1(context.environment),entries:FleetSealedEntryFactV1[]=[],trees:{entry:number;tree:NonNullable<NonNullable<ReturnType<typeof readSealedReceiptV1>>["tree"]>}[]=[];
 let names:string[]=[];try{names=readdirSync(store,{withFileTypes:true}).filter(row=>row.isDirectory()).map(row=>row.name).sort();}catch{}
 for(const name of names){
  if(context.signal?.aborted)break;
  let pointer;try{pointer=sealedPointerOfV1(JSON.parse(readFileSync(join(store,name,"current.json"),"utf8")));}catch{pointer=undefined;}
  if(!pointer)continue;
  const entry=sealedEntryOfV1(context.root,pointer.entry),current=readSealedPointerV1(entry);if(!current)continue;
  const receipt=readSealedReceiptV1(entry,current.digest),blocked=readSealedBlockedV1(entry),last=promotionOf(join(entry.directory,"promotions.jsonl")),parts=current.entry.split("/");
  if(receipt?.tree)trees.push({entry:entries.length,tree:receipt.tree});
  entries.push({entry:parts.slice(-3,-1).join("/")||current.entry,digest:current.digest,files:current.files,bytes:current.bytes,promotedAtMs:current.promotedAtMs,fresh:null,changed:0,...blocked===undefined?{}:{blocked:{atMs:blocked.atMs,rows:blocked.rows.length,...blocked.rows[0]===undefined?{}:{first:`${blocked.rows[0].path.split("/").slice(-2).join("/")}:${blocked.rows[0].line}:${blocked.rows[0].column} ${blocked.rows[0].message}`.slice(0,160)}}},...last===undefined?{}:{last}});
 }
 const snapshot=()=>({sealed:{mode,entries:[...entries]}});
 if(trees.length===0||context.signal?.aborted)return snapshot();
 const update=(index:number,changed:number)=>{
  const at=trees[index]?.entry;
  if(at===undefined)return;
  entries[at]={...entries[at]!,fresh:changed===0,changed};
 };
 const executable=context.environment.SEMIO_FLEET_NATIVE_READER;
 if(executable===undefined){
  for(const [index,row] of trees.entries())update(index,sealedTreeDriftV1(context.root,row.tree,undefined,context.environment).changed.length);
  return snapshot();
 }
 context.publish?.(snapshot());
 type Reading=Readonly<{type:"drift";index:number;changed:readonly string[]}>;
 const input=JSON.stringify({trees:trees.map(row=>row.tree),stampedFiles:sealedManagerStampedFilesV1(undefined,context.environment)});
 const completed=new Set<number>();
 const done=await readNativeFleetV1<Reading>({executable,section:"sealed",store:context.root,nowMs:context.now(),signal:context.signal,input},row=>{
  if(row.type!=="drift"||!Number.isSafeInteger(row.index)||trees[row.index]===undefined||!Array.isArray(row.changed))return;
  completed.add(row.index);
  update(row.index,row.changed.length);
  context.publish?.(snapshot());
 });
 if(!done||completed.size!==trees.length)throw Error(fleetTextV1(context.language,"error.timeout",{seconds:policy.readers.timeoutMilliseconds/1000}));
 return snapshot();
};

const popcount=(base64:string):number=>{let count=0;for(const byte of Buffer.from(base64,"base64")){let value=byte;while(value){count+=value&1;value>>=1;}}return count;};
/** 🕰️ Generation: the published pointer and manifest of the graph store, read as plain files under their schema (the owner table of the manifest is counted, not walked), with how many owners the last verification covered. The graph itself is never loaded. */
export const readFleetGenerationV1:FleetReaderV1=async context=>{
 const {repositoryCachePartitionRootDataV1}=await import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts");
 const defs=generationSchema.definitions,policy=defs.Policy.const as {pointer:string;manifests:string},directory=join(repositoryCachePartitionRootDataV1(context.root,"graph"),"generations");
 if(!existsSync(join(directory,policy.pointer)))return {};
 const pointer=JSON.parse(readFileSync(join(directory,policy.pointer),"utf8")) as {generation:number;manifest:string|null;verified?:{atMs:number;count:number;owners:string}};
 const bad=validateJsonSchemaSubset(defs.Pointer as never,pointer,generationSchema as never);if(bad.length)throw (await import("../../📖️texts/🟦️.ts")).refuseBuildV1("invalid","fleet.generation-pointer-invalid",{detail:JSON.stringify(bad[0])});
 if(pointer.manifest===null)return {};
 const path=join(directory,policy.manifests,pointer.manifest+".json"),manifest=JSON.parse(readFileSync(path,"utf8")) as {owners:Record<string,unknown>;implementation:string;built:{kind:"cold"|"delta"|"refresh";dirty:readonly string[]}};
 const shape=validateJsonSchemaSubset(defs.Manifest as never,{...manifest,owners:{}},generationSchema as never);if(shape.length)throw (await import("../../📖️texts/🟦️.ts")).refuseBuildV1("invalid","fleet.generation-manifest-invalid",{path,detail:JSON.stringify(shape[0])});
 return {generation:{number:pointer.generation,built:{kind:manifest.built.kind,dirty:manifest.built.dirty.length},owners:Object.keys(manifest.owners).length,implementation:manifest.implementation,publishedAtMs:Math.floor(statSync(path).mtimeMs),verified:pointer.verified===undefined?null:{atMs:pointer.verified.atMs,covered:popcount(pointer.verified.owners),count:pointer.verified.count}}};
};

/** 🗓️ Scheduler: the host-wide queue, read without taking its lock. */
export async function readFleetSchedulerV1(context:FleetReaderContextV1):Promise<Partial<FleetFactsV1>>{
 const [{fleetFactOfSnapshotV1,SCHEDULER_POLICY_V1},{createFileSchedulerStoreV1,schedulerDirectoryV1}]=await Promise.all([import("../../🗓️scheduler/🟦️.ts"),import("../../🗓️scheduler/💾️store/🟦️.ts")]);
 const store=createFileSchedulerStoreV1(schedulerDirectoryV1(context.environment),SCHEDULER_POLICY_V1);
 return{scheduler:fleetFactOfSnapshotV1(await store.snapshot())};
}

/** 🌍️ Fleet: the machines of the fleet with their load, pressure, queue, worker and offload counters from the scheduler of remote execution, and the counters and claims of the cache server; nothing while no scheduler is published. */
export async function readFleetLoadV1(context:FleetReaderContextV1):Promise<Partial<FleetFactsV1>>{
 const {readRemoteExecutionFleetFactsV1}=await import("../../🌐️remote-execution/🚢️status/🟦️.ts");
 const observed:{fault?:FleetCacheFaultV1}={};
 const fleet=await readRemoteExecutionFleetFactsV1({root:context.root,environment:context.environment,signal:context.signal,cacheFault:fault=>{observed.fault=fault;}});
 if(fleet===undefined)return {};
 if(observed.fault!==undefined){
  context.publish?.({fleet});
  const fault=observed.fault;
  throw Error(fleetTextV1(context.language,`error.cache-${fault.kind}`,fault.kind==="http"?{status:fault.status}:{}));
 }
 return {fleet};
}

/** 🏷️ The host name state of every given origin from the address sets the machines published in the fleet store: `duplicate` when another origin published the same label (or the label with macOS's conflict suffix), `named-as` when the label is the semantic name of another origin, `unknown` without a set or a usable label. Read-only; only the `hostLabel` of each published set is read, so a set from an agent that is not updated yet still counts; the same gate the agents run before they advertise.
 * @see ../../../../🤝️shared-worktree/🗺️topology/🧭️addresses/🟦️.ts */
export async function readFleetHostNamesV1(store:string,origins:readonly string[],signal?:AbortSignal):Promise<ReadonlyMap<string,FleetWorkerHostNameV1>>{
 const {fleetAdvertiseGateV1}=await import("../../../../🤝️shared-worktree/🗺️topology/🧭️addresses/🟦️.ts"),base=join(store,"v1","origins");
 const names=(await readdir(base).catch(()=>[] as string[])).filter(name=>/^[a-z][a-z0-9-]{0,63}$/u.test(name)).slice(0,512);
 const labels=await mapBoundedV1(names,CURRENT_PHYSICAL_CONCURRENCY_V1,async origin=>{
  const label=(await readRecordJsonV1(join(base,origin,"addresses.json"),policy.readers.maximumMemoryRecordBytes,signal) as {hostLabel?:unknown}|undefined)?.hostLabel;
  return {origin,hostLabel:typeof label==="string"&&/^[a-z0-9][a-z0-9-]{0,62}$/u.test(label)?label:null};
 });
 const byOrigin=new Map(labels.map(row=>[row.origin,row.hostLabel]));
 return new Map(origins.map(origin=>{
  const label=byOrigin.get(origin)??null;
  if(label===null)return [origin,{state:"unknown",label:null,others:[]}];
  const gate=fleetAdvertiseGateV1({origin,hostLabel:label,others:labels});
  return [origin,gate.namedAs!==null?{state:"named-as",label,others:[gate.namedAs]}:gate.duplicates.length>0?{state:"duplicate",label,others:gate.duplicates}:{state:"ok",label,others:[]}];
 }) as [string,FleetWorkerHostNameV1][]);
}

/** 💥️ The sidecar roles of every given origin that crash again and again, from the `sidecar-crashes.json` its launcher publishes in the fleet store (`publishSidecarCrashesV1`): only a fresh publication counts (older than `readers.crashLoopFreshSeconds` means the launcher is gone, which the worker findings say otherwise), only well formed rows, at most 16 per origin. */
export async function readFleetSidecarCrashesV1(store:string,origins:readonly string[],nowMs:number,signal?:AbortSignal):Promise<ReadonlyMap<string,readonly FleetWorkerCrashLoopV1[]>>{
 const rows=await mapBoundedV1(origins,CURRENT_PHYSICAL_CONCURRENCY_V1,async origin=>{
  const record=await readRecordJsonV1(join(store,"v1","origins",origin,"sidecar-crashes.json"),policy.readers.maximumMemoryRecordBytes,signal) as {atMs?:unknown;loops?:unknown}|undefined;
  const fresh=typeof record?.atMs==="number"&&nowMs-record.atMs<=policy.readers.crashLoopFreshSeconds*1000&&Array.isArray(record.loops);
  const loops=fresh?(record!.loops as readonly Partial<FleetWorkerCrashLoopV1>[]).filter(row=>typeof row?.role==="string"&&/^[a-z][a-z0-9-]{0,31}$/u.test(row.role)&&[row.crashes,row.code,row.seconds].every(value=>Number.isSafeInteger(value))&&typeof row.refusal==="string").slice(0,16).map(row=>({role:row.role!,crashes:row.crashes!,code:row.code!,seconds:row.seconds!,refusal:row.refusal!.slice(0,200)})):[];
  return [origin,loops] as const;
 });
 return new Map(rows.filter(([,loops])=>loops.length>0));
}

/** 🩹️ What the fleet healers did to every given origin inside `readers.healWindowSeconds`, from the audit files `<store>/v1/fleet/heal/audit/*.jsonl` (one per healer): only the last `readers.healAuditTailBytes` of at most `readers.maximumHealAuditFiles` files are read, only well formed `done` and `failed` rows of the given origins inside the window count, grouped per origin, action and outcome with the count, the time of the last row and the reason of the last failure (`notice.params.error`, at most 200 characters), at most 16 groups per origin. */
export async function readFleetHealsV1(store:string,origins:readonly string[],nowMs:number,signal?:AbortSignal):Promise<ReadonlyMap<string,readonly FleetWorkerHealV1[]>>{
 const directory=join(store,"v1","fleet","heal","audit"),wanted=new Set(origins),groups=new Map<string,Map<string,{action:string;outcome:"done"|"failed";count:number;atMs:number;reason:string}>>();
 const files=(await readdir(directory).catch(()=>[] as string[])).filter(name=>name.endsWith(".jsonl")).sort().slice(0,policy.readers.maximumHealAuditFiles),since=nowMs-policy.readers.healWindowSeconds*1000;
 await mapBoundedV1(files,CURRENT_PHYSICAL_CONCURRENCY_V1,async name=>{
  if(signal?.aborted)return;
  const handle=await open(join(directory,name),"r").catch(()=>undefined);
  if(handle===undefined)return;
  try{
   const size=(await handle.stat()).size,start=Math.max(0,size-policy.readers.healAuditTailBytes),buffer=Buffer.alloc(size-start),{bytesRead}=await handle.read(buffer,0,buffer.length,start);
   const lines=buffer.subarray(0,bytesRead).toString("utf8").split("\n").slice(start>0?1:0);
   for(const line of lines){
    let row:any;try{row=JSON.parse(line);}catch{continue;}
    if(row?.version!==1||!wanted.has(row.peer)||!/^[a-z][a-z-]{0,31}$/u.test(String(row.action))||(row.outcome!=="done"&&row.outcome!=="failed")||!Number.isSafeInteger(row.atMs)||row.atMs<since||row.atMs>nowMs+60000)continue;
    const byKey=groups.get(row.peer)??new Map(),key=`${row.action}\0${row.outcome}`,found=byKey.get(key),reason=row.outcome==="failed"?String(row.notice?.params?.error??row.notice?.en??"").slice(0,200):"";
    byKey.set(key,{action:row.action,outcome:row.outcome,count:(found?.count??0)+1,atMs:Math.max(found?.atMs??0,row.atMs),reason:found!==undefined&&found.atMs>row.atMs?found.reason:reason});
    groups.set(row.peer,byKey);
   }
  }catch{}finally{await handle.close().catch(()=>{});}
 });
 return new Map([...groups].map(([origin,byKey])=>[origin,[...byKey.values()].sort((left,right)=>left.action<right.action?-1:left.action>right.action?1:left.outcome<right.outcome?-1:1).slice(0,16)] as const));
}

async function readRecordJsonV1(file:string,maximum:number,signal?:AbortSignal):Promise<unknown>{
 const record=await readBoundedRecordV1(file,maximum,{signal});
 try{return record===undefined?undefined:JSON.parse(record.text);}catch{return undefined;}
}

/** 🧺️ The last collection of every given origin as its `collect-last.json` in the fleet store states it. */
export async function readFleetWorkerCollectsV1(store:string,origins:readonly string[],nowMs:number,signal?:AbortSignal):Promise<ReadonlyMap<string,FleetCollectLastV1>>{
 if(!storeGateV1.open(store))return new Map();
 const rows=await mapBoundedV1(origins,CURRENT_PHYSICAL_CONCURRENCY_V1,async origin=>{
  const record=await readBoundedRecordV1(join(store,"v1","origins",origin,FLEET_COLLECT_POLICY_V1.lastName),FLEET_COLLECT_POLICY_V1.maximumRecordBytes,{signal});
  return [origin,fleetCollectLastV1(record?.text,nowMs)] as const;
 });
 return new Map(rows.filter((row):row is readonly [string,FleetCollectLastV1]=>row[1]!==null));
}

/** 💽️ The disk of every given origin as its `partitions.json` in the fleet store states it. */
export async function readFleetWorkerDisksV1(store:string,origins:readonly string[],nowMs:number,signal?:AbortSignal):Promise<ReadonlyMap<string,FleetWorkerDiskV1>>{
 const rows=await mapBoundedV1(origins,CURRENT_PHYSICAL_CONCURRENCY_V1,async origin=>{
  const value=await readRecordJsonV1(join(store,"v1","origins",origin,"partitions.json"),policy.readers.maximumMemoryRecordBytes,signal);
  return [origin,fleetWorkerDiskV1(value,nowMs)] as const;
 });
 return new Map(rows.filter((row):row is readonly [string,FleetWorkerDiskV1]=>row[1]!==null));
}

/** 🪬️ The workers whose replica cannot read its worktree, by origin, from the `access.json` records of the fleet store: `waiting-for-consent` (the operating system consent prompt has no answer) or `denied`; empty without records.
 * @see ../../../../🤝️shared-worktree/🔐️access/🟦️.ts */
export async function readWorkerAccessV1(store:string,origins:readonly string[],signal?:AbortSignal):Promise<ReadonlyMap<string,"waiting-for-consent"|"denied">>{
 const {readAccessV1}=await import("../../../../🤝️shared-worktree/🔐️access/🟦️.ts");
 const records=await mapBoundedV1(origins,CURRENT_PHYSICAL_CONCURRENCY_V1,origin=>readAccessV1(store,origin,{maximumBytes:policy.readers.maximumMemoryRecordBytes,signal}));
 return new Map(records.flatMap(row=>row===undefined?[]:[[row.originId,row.state] as const]));
}

/** 🩺️ Workers: every origin of the fleet store judged by the age of its readiness record and of the heartbeats of its machine, so a receipt that claims `running` with no live writer shows as offline; nothing without a fleet store. */
export async function readFleetWorkersV1(context:FleetReaderContextV1):Promise<Partial<FleetFactsV1>>{
 const {collectReadyWorkersV1,READY_OFFLINE_SECONDS_V1}=await import("../../🌐️remote-execution/🛰️sidecar/🚦️ready/🩺️workers/🟦️.ts"),store=await fleetStoreOfReaderV1(context);
 const {signal,workerOrigin:origin}=context;
 if(store===undefined||signal?.aborted)return {};
 const native=context.environment.SEMIO_FLEET_NATIVE_READER,nativeEnrichment=native!==undefined&&context.environment.SEMIO_FLEET_NATIVE_ENRICHMENT==="2";
 type Worker=NonNullable<FleetFactsV1["workers"]>["rows"][number];
 let latest:readonly Worker[]=[];
 const details=new Map<string,Partial<Worker>>();
 const snapshot=()=>latest.length===0?{}:{workers:{offlineSeconds:READY_OFFLINE_SECONDS_V1,rows:latest.map(row=>({...row,...details.get(row.origin)}))}};
 const publish=()=>{if(!signal?.aborted&&latest.length>0)context.publish?.(snapshot());};
 const merge=<Key extends keyof Worker>(key:Key,list:Iterable<readonly [string,Worker[Key]]>)=>{
  if(signal?.aborted)return;
  for(const [id,value] of list)details.set(id,{...details.get(id),[key]:value});
  publish();
 };
 const request=Promise.withResolvers<readonly string[]>(),reply=Promise.withResolvers<FleetHeadReadingV1|undefined>();
 const heads=native!==undefined&&context.environment.SEMIO_FLEET_NATIVE_REPLICA_HEADS==="1";
 let received=false;
 const readHeads:ReplicaHeadReaderV1|undefined=heads?async origins=>{
  if(origins.length===0||origins.length>schema.definitions.NativeReplicaHeadRequest.maxItems){request.resolve([]);return undefined;}
  request.resolve(origins);
  const observed=await reply.promise;
  signal?.throwIfAborted();
  if(observed===undefined)throw Error(fleetTextV1(context.language,"error.timeout",{seconds:policy.readers.timeoutMilliseconds/1000}));
  if(observed.type==="declined")return undefined;
  const requested=new Set(origins);
  if(Object.keys(observed.heads).some(origin=>!requested.has(origin)))throw refuseBuildV1("invalid","fleet-status.unexpected-native-published-head-origin");
  repoProfileV1().mark("tool.fleet.workers.trees.heads.native");
  const published=observed.heads;
  return Object.fromEntries(origins.filter(origin=>Object.hasOwn(published,origin)).map(origin=>[origin,published[origin]!]));
 }:undefined;
 const trees=Promise.allSettled([profilePhaseV1("tool.fleet.workers.trees",()=>readWorkerTreesV1(store,context,readHeads))
  .then(rows=>{if(rows!==undefined)merge("tree",rows);}).finally(()=>request.resolve([]))]);
 let observations:Promise<readonly PromiseSettledResult<void>[]>|undefined;
 const rows=await profilePhaseV1(nativeEnrichment?"tool.fleet.workers.native-enrichment":"tool.fleet.workers.readiness",()=>collectReadyWorkersV1({store,origin,nowMs:context.now(),executable:native,signal,
  publishedHeads:heads?{
   request:(async function*(){yield new TextEncoder().encode(JSON.stringify(await request.promise));})(),
   receive:frame=>{if(received)throw refuseBuildV1("failed","fleet-status.repeated-native-published-head-observation");received=true;reply.resolve(frame);},
  }:undefined,
  enrich:nativeEnrichment?(id,value)=>{if(!signal?.aborted){details.set(id,{...details.get(id),...value});publish();}}:undefined,
  publish:rows=>{latest=rows;publish();},
  ready:ready=>{
   if(signal?.aborted||nativeEnrichment)return;
   const at=context.now(),origins=ready.map(row=>row.origin).filter(id=>origin===undefined||id===origin);
   if(origins.length===0)return;
   observations=Promise.allSettled([
    readFleetWorkerCollectsV1(store,origins,at,signal).then(rows=>merge("collect",rows)),
     readFleetHostNamesV1(store,origins,signal).then(rows=>merge("hostName",rows)),
     readFleetSidecarCrashesV1(store,origins,at,signal).then(rows=>merge("crashLoops",rows)),
     readFleetHealsV1(store,origins,at,signal).then(rows=>merge("heals",rows)),
     readFleetWorkerDisksV1(store,origins,at,signal).then(rows=>merge("disk",rows)),
     readWorkerAccessV1(store,origins,signal).then(rows=>merge("access",rows)),
     mapBoundedV1(origins,CURRENT_PHYSICAL_CONCURRENCY_V1,async id=>[id,await readWorkerMappingV1(join(store,"v1","origins",id,"slice-memory.json"),at,policy.readers.maximumMemoryRecordBytes,policy.readers.mappingFreshSeconds,signal)] as const).then(rows=>merge("mapping",rows.filter(([,value])=>value!==undefined))),
   ]);
  },
 })).finally(()=>reply.resolve(undefined));
 if(rows===undefined)throw Error(fleetTextV1(context.language,"error.timeout",{seconds:policy.readers.timeoutMilliseconds/1000}));
 latest=rows;
 publish();
 const [readings,[tree]]=await Promise.all([observations,trees]);
 if(tree?.status==="rejected")throw tree.reason;
 for(const reading of readings??[])if(reading.status==="rejected")throw reading.reason;
 return snapshot();
}

/** 🔒️ The mapping grant queue a worker's graph read published in its `slice-memory.json` (`sources.owners.presence.mappingQueue`, the owners taken beside it): undefined for a missing, oversized, torn, stale or unrelated file, never throws. @see ../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔒️mapping/🟦️.ts */
export async function readWorkerMappingV1(file:string,nowMs:number,limit:number,freshSeconds:number,signal?:AbortSignal):Promise<FleetWorkerMappingV1|undefined>{
 try{
  const record=await readBoundedRecordV1(file,limit,{signal,freshAfter:nowMs-(freshSeconds+1)*1000});
  if(record===undefined)return undefined;
  const age=Math.max(0,Math.floor((nowMs-record.modifiedMs)/1000));
  if(age>freshSeconds)return undefined;
  const owners=(JSON.parse(record.text) as {sources?:{owners?:{taken?:unknown;presence?:{mappingQueue?:Record<string,any>}}}}).sources?.owners,queue=owners?.presence?.mappingQueue;
  if(queue===undefined||queue===null||typeof queue!=="object")return undefined;
  const waits=Array.isArray(queue.waiting)?queue.waiting as {step:"slot"|"grant";waitedMilliseconds:number}[]:[],longest=waits.reduce((best,row)=>row.waitedMilliseconds>best.waitedMilliseconds?row:best,{step:"grant" as const,waitedMilliseconds:0}),head=queue.head,shared=queue.granted?.shared??{},num=(value:unknown):number=>typeof value==="number"&&Number.isFinite(value)&&value>=0?value:0;
  return Object.freeze({taken:typeof owners?.taken==="number"?owners.taken:null,waiting:waits.length,step:waits.length===0?null:longest.step,longestWaitedSeconds:Math.floor(num(longest.waitedMilliseconds)/1000),holderKind:head?.holderKind==="shared"||head?.holderKind==="exclusive"?head.holderKind:null,holderPid:typeof head?.holderPid==="number"?head.holderPid:null,holderCommand:typeof head?.holderCommand==="string"?head.holderCommand.slice(0,120):null,holderSeconds:typeof head?.holderSeconds==="number"?head.holderSeconds:null,queued:typeof head?.queued==="number"?head.queued:null,sharedGrants:num(shared.count),sharedWaitedSeconds:Math.floor(num(shared.waitedMilliseconds)/1000),sharedLongestSeconds:Math.floor(num(shared.maximumMilliseconds)/1000),exclusiveHeldSeconds:Math.floor(num(queue.exclusiveHeld?.waitedMilliseconds)/1000),ageSeconds:age});
 }catch{return undefined;}
}

export {treeDifferenceV1} from "../../../../🤝️shared-worktree/🩺️attest/🌳️views/🟦️.ts";

/** 🌳️ How the tree of every worker differs from the tree of this machine, by the replica's own view comparison (`viewDiffV1`: the multiset difference of the sorted view lines each origin publishes with its digest) and not by a walk over the checkout: `null` for an origin whose view is missing or torn, no entry for an origin whose view equals the reference, `files` 0 for it as well; `undefined` when this machine is not an origin of the store or attests no view. */
export async function readWorkerTreesV1(store:string,context:FleetReaderContextV1,heads?:ReplicaHeadReaderV1):Promise<ReadonlyMap<string,FleetWorkerTreeV1|null>|undefined>{
 try{
  const [{fleetViewStatusV1},{remoteExecutionOriginV1}]=await Promise.all([import("../../../../🤝️shared-worktree/🩺️attest/🟦️.ts"),import("../../🌐️remote-execution/🌡️load/🟦️.ts")]);
  const reference=remoteExecutionOriginV1(context.root,context.environment),executable=context.environment.SEMIO_FLEET_NATIVE_READER;
  const observe:ReplicaViewReaderV1|undefined=executable===undefined?undefined:async(reference,targets)=>{
   const rows=new Map<string,ReplicaViewDifferenceV1|null>(),input=JSON.stringify({workspace:context.root,reference,targets});
   let found=false;
   const complete=await readNativeFleetV1<{type:"reference";found:boolean}|{type:"view";origin:string;difference:ReplicaViewDifferenceV1|null}>(
    {executable,section:"replica-views",store,nowMs:context.now(),signal:context.signal,input},row=>{
     if(row.type==="reference")found=row.found;
     if(row.type==="view")rows.set(row.origin,row.difference);
    });
   if(!complete)throw Error(fleetTextV1(context.language,"error.timeout",{seconds:policy.readers.timeoutMilliseconds/1000}));
   return found?rows:undefined;
  };
  const gaps:ReplicaGapReaderV1|undefined=executable===undefined||context.environment.SEMIO_FLEET_NATIVE_GAPS!=="1"?undefined:async ranges=>{
   if(ranges.length===0)return {};
   const pending=new Map<string,GapWindowV1["events"][number][]>(),confirmed=new Set<string>(),input=JSON.stringify({ranges,...context.environment.SEMIO_FLEET_JOURNAL_WITNESSES==="1"?{workspace:context.root}:{}});
   const complete=await readNativeFleetV1<{type:"events";origin:string;events:GapWindowV1["events"]}|{type:"window";origin:string;available:boolean}>(
    {executable,section:"replica-gaps",store,nowMs:context.now(),signal:context.signal,input},row=>{
     if(row.type==="events"){
      const events=pending.get(row.origin)??[];
      events.push(...row.events);pending.set(row.origin,events);
     }else if(row.available)confirmed.add(row.origin);
    });
   if(!complete)throw Error(fleetTextV1(context.language,"error.timeout",{seconds:policy.readers.timeoutMilliseconds/1000}));
   return Object.fromEntries(ranges.filter(row=>confirmed.has(row.origin)).map(({origin,start,to})=>[origin,{from:start,to,events:pending.get(origin)??[]}]));
  };
  const observed=await fleetViewStatusV1(store,reference,context.now(),context.origin,context.signal,observe,(phase,read)=>profilePhaseV1(`tool.fleet.workers.trees.${phase}`,read),gaps,context.sharedAttestations?.read(store,context.signal),heads);
  if(observed===undefined)return undefined;
  const {diff,stale,verdicts,withView}=observed,found=new Map<string,FleetWorkerTreeV1|null>();
  for(const origin of withView){
   const difference=diff.get(origin);
   found.set(origin,difference===null?null:Object.freeze({reference,...(difference??{files:0,onlyThere:0,onlyHere:0}),stale,verdict:verdicts.get(origin)??"missing"}));
  }
  return found;
 }catch(error){if(context.environment.SEMIO_FLEET_NATIVE_READER!==undefined)throw error;return undefined;}
}

/** 🛡️ Turns a validated `memory.json` record (a warden state or the absent record) into the memory fact of one origin; null for no record. The last alarm is the newest of the state. */
export function workerMemoryOfV1(origin:string,mirror:HostWardenMirrorV1|null,nowMs:number):FleetWorkerMemoryV1|null{
 if(mirror===null)return null;
 const ageSeconds=Math.max(0,Math.floor((nowMs-mirror.atMs)/1000));
 if("absent" in mirror)return Object.freeze({origin,ageSeconds,absent:true,mode:null,level:null,hold:null,guardMegabytes:null,dangerMegabytes:null,availableMegabytes:null,totalMegabytes:null,swapUsedMegabytes:null,swapOutMegabytesPerSecond:null,compressedMegabytes:null,pressure:null,subjects:null,subjectMegabytes:null,suspended:null,counters:null,lastAlarm:null,overhead:null});
 const alarm=mirror.lastAlarms.reduce<(typeof mirror.lastAlarms)[number]|undefined>((newest,row)=>newest===undefined||row.atMs>=newest.atMs?row:newest,undefined);
 return Object.freeze({origin,ageSeconds,absent:false,mode:mirror.mode,level:mirror.level,hold:mirror.hold,guardMegabytes:mirror.guardMegabytes,dangerMegabytes:mirror.dangerMegabytes,availableMegabytes:mirror.host.availableMegabytes,totalMegabytes:mirror.host.totalMegabytes,swapUsedMegabytes:mirror.host.swapUsedMegabytes,swapOutMegabytesPerSecond:mirror.host.swapOutMegabytesPerSecond,compressedMegabytes:mirror.host.compressedMegabytes,pressure:mirror.host.pressure,subjects:mirror.subjects.count,subjectMegabytes:mirror.subjects.megabytes,suspended:mirror.suspended.length,counters:Object.freeze({suspended:mirror.counters.suspended,resumed:mirror.counters.resumed,cancelled:mirror.counters.cancelled}),lastAlarm:alarm===undefined?null:Object.freeze({atMs:alarm.atMs,action:alarm.action,kind:alarm.kind,pid:alarm.pid,owner:alarm.owner,megabytes:alarm.megabytes,text:Object.freeze({en:alarm.text.en,de:alarm.text.de})}),overhead:Object.freeze({tickMillisecondsP95:mirror.overhead.tickMillisecondsP95,cpuBasisPoints:mirror.overhead.cpuBasisPoints,residentMegabytes:mirror.overhead.residentMegabytes})});
}

/** 🛡️ Memory: the `memory.json` every worker mirrors to the group store (`<store>/v1/origins/<origin>/memory.json`) next to its readiness record, plus the state of the warden of this machine; no scheduler is asked. A missing, oversized, half-written or invalid file is null for that origin and never throws. */
export const readFleetMemoryV1:FleetReaderV1=async context=>{
 const [{hostCapacityDirectoryV1},{readHostWardenStateV1}]=await Promise.all([import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts"),import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts")]);
 const store=await fleetStoreOfReaderV1(context),base=store===undefined?undefined:join(store,"v1","origins"),origins:Record<string,FleetWorkerMemoryV1|null>={},limit=policy.readers.maximumMemoryRecordBytes,at=context.now();
 let state=null;
 try{state=readHostWardenStateV1(hostCapacityDirectoryV1(context.environment),at);}catch{}
 const name=context.environment.SEMIO_FLEET_ORIGIN||hostname(),local=state===null?null:workerMemoryOfV1(name,state,at),signal=context.signal;
 const snapshot=()=>({memory:{local,origins:{...origins}}});
 if(store===undefined||base===undefined||signal?.aborted)return snapshot();
 const executable=context.environment.SEMIO_FLEET_NATIVE_READER;
 if(executable!==undefined&&context.environment.SEMIO_FLEET_NATIVE_MEMORY==="1"){
  await profilePhaseV1("tool.fleet.workers.native-memory",()=>readWorkerMemoryNativeV1(context,store,executable,at,name,local,origins,()=>context.publish?.(snapshot())));
  return snapshot();
 }
 const {isHostWardenV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts");
 const entries=await readdir(base,{withFileTypes:true}).catch(()=>[]),names=entries.filter(row=>row.isDirectory()&&/^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/u.test(row.name)&&(context.workerOrigin===undefined||row.name===context.workerOrigin)).map(row=>row.name).sort();
 for(const origin of names)origins[origin]=origin===name?local:null;
 context.publish?.(snapshot());
 await mapBoundedV1(names,CURRENT_PHYSICAL_CONCURRENCY_V1,async origin=>{
  if(origin===name&&local!==null)return;
  const value=await readRecordJsonV1(join(base,origin,"memory.json"),limit,signal);
  if(signal?.aborted||!isHostWardenV1("Mirror",value))return;
  origins[origin]=workerMemoryOfV1(origin,value as HostWardenMirrorV1,at);
  if(context.publish!==undefined)context.publish(snapshot());
 });
 return snapshot();
};

type WorkerMemoryReading=Readonly<{type:"origins";origins:readonly string[]}|{type:"memory";origin:string;memory:FleetWorkerMemoryV1}>;

async function readWorkerMemoryNativeV1(context:FleetReaderContextV1,store:string,executable:string,nowMs:number,name:string,local:FleetWorkerMemoryV1|null,origins:Record<string,FleetWorkerMemoryV1|null>,publish:()=>void):Promise<void>{
 const validate=compileJsonSchemaSubset(schema.definitions.WorkerMemoryReadMessage,schema);
 const invalid=()=>Error(fleetTextV1(context.language,"error.timeout",{seconds:policy.readers.timeoutMilliseconds/1000}));
 let inventory=false;
 publish();
 const complete=await readNativeFleetV1<WorkerMemoryReading>({section:"memory",executable,store,nowMs,origin:context.workerOrigin,local:local===null?undefined:name,signal:context.signal,validate:message=>validate.validate(message).length===0},message=>{
  if(message.type==="origins"){
   if(inventory||message.origins.some(id=>context.workerOrigin!==undefined&&context.workerOrigin!==id))throw invalid();
   inventory=true;
   for(const id of message.origins)origins[id]=id===name?local:null;
  }else{
   const {origin,memory}=message;
   if(!inventory||!Object.hasOwn(origins,origin)||origins[origin]!==null||memory.origin!==origin)throw invalid();
   origins[origin]=memory;
  }
  publish();
 });
 if(!complete||!inventory)throw invalid();
}

/** 🗄️ Host store: the cap in force with its watermarks and the last finished collection from the usage hint the collector leaves, and the leased and expired transient inputs (objects and bytes) from the census the last complete scan left. It reads no object tree and no lease ledger: only the hint and the census (bytes are null while no census exists). */
export const readFleetCasV1:FleetReaderV1=async context=>{
 const [{CAS_POLICY_V1},{casRootV1},{casEffectiveCapBytesV1,casKeepFreeBytesV1,casReserveBytesV1,measureCasPartitionV1},{readCasUsageHintV1,readCasCensusV1}]=await Promise.all([import("../../🗄️cas/🧬️schema/🟦️.ts"),import("../../🗄️cas/🗃️store/🟦️.ts"),import("../../🗄️cas/🌡️partition/🟦️.ts"),import("../../🗄️cas/🧹️collector/🟦️.ts")]);
 const root=casRootV1(context.environment,process.platform,context.environment.HOME||context.environment.USERPROFILE||homedir()),hint=await readCasUsageHintV1(root),partition=measureCasPartitionV1(root),effective=partition===undefined?CAS_POLICY_V1.capBytes:casEffectiveCapBytesV1(CAS_POLICY_V1,partition,hint?.bytes);
 const census=await readCasCensusV1(root),largest=census===undefined?undefined:[...census.holders.map(row=>({kind:row.kind as string,label:row.label,bytes:row.bytes})),{kind:"unreferenced",label:"nobody",bytes:census.classes.unreferenced.bytes}].sort((left,right)=>right.bytes-left.bytes)[0];
 const cas:FleetCasFactV1={root,...partition===undefined?{}:{reserve:{reserveBytes:casReserveBytesV1(CAS_POLICY_V1,partition),freeBytes:partition.freeBytes,...casKeepFreeBytesV1(CAS_POLICY_V1,partition)?{keepFreeBytes:casKeepFreeBytesV1(CAS_POLICY_V1,partition)}:{}}},capBytes:CAS_POLICY_V1.capBytes,effectiveCapBytes:effective,highWatermarkBytes:Math.floor(effective*CAS_POLICY_V1.highWatermark),lowWatermarkBytes:Math.floor(effective*CAS_POLICY_V1.lowWatermark),incrementBytes:CAS_POLICY_V1.incrementBytes,leases:{leased:census?.classes.leased.objects??0,expired:census?.classes.expired.objects??0,leasedBytes:census?.classes.leased.bytes??null,expiredBytes:census?.classes.expired.bytes??null},lastCollection:hint===undefined?null:{atMs:hint.atMs,bytes:hint.bytes},...largest===undefined?{}:{holder:largest}};
 return {cas};
};

/** 🚀️ Offload: the compile slots and light slots the builds hold right now (a light slot is a unit running on the fleet), grouped by the parent process of each holder (the build), and the offload counters of this machine with the count of every decline or fall-back reason. */
export const readFleetOffloadV1:FleetReaderV1=async context=>{
 const [{readOffloadCountersV1,readOffloadReasonCountersV1,readOffloadUnmappedPrefixesV1},{repositoryCachePartitionRootDataV1},{claimHeldV1,claimHolderV1}]=await Promise.all([import("../../🌐️remote-execution/🚀️offload/📊️counters/🟦️.ts"),import("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts"),import("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock/🟦️.ts")]);
 const slots=join(context.environment.SEMIO_UNIT_CACHE_ROOT||join(repositoryCachePartitionRootDataV1(context.root,"rust"),"u"),unitCacheSchema.definitions.Policy.const.layout.slots),held:{pid:number;fleet:boolean}[]=[];
 let names:string[]=[];try{names=readdirSync(slots);}catch{}
 for(const name of names){const match=/^(light-)?\d+\.lock$/u.exec(name);if(match===null)continue;const claim=name.slice(0,-5),holder=claimHeldV1(slots,claim)?claimHolderV1(slots,claim):undefined;if(holder!==undefined)held.push({pid:holder.pid,fleet:match[1]!==undefined});}
 const parents=new Map<number,number>(),pids=[...new Set(held.map(row=>row.pid))].slice(0,policy.readers.maximumBuildOwners);
 if(pids.length>0&&process.platform!=="win32"){const listed=await new Promise<string>(done=>{try{execFile("ps",["-o","pid=,ppid=","-p",pids.join(",")],{encoding:"utf8",timeout:2000},(_failure,stdout)=>done(String(stdout??"")));}catch{done("");}});for(const line of listed.split("\n")){const [pid,parent]=line.trim().split(/\s+/u).map(Number);if(Number.isSafeInteger(pid)&&Number.isSafeInteger(parent)&&parent>0)parents.set(pid!,parent!);}}
 const builds=new Map<number,{pid:number;local:number;fleet:number}>();
 for(const row of held){const pid=parents.get(row.pid)??row.pid,build=builds.get(pid)??{pid,local:0,fleet:0};builds.set(pid,{...build,[row.fleet?"fleet":"local"]:build[row.fleet?"fleet":"local"]+1});}
 const cacheRoot=context.environment.SEMIO_UNIT_CACHE_ROOT||join(repositoryCachePartitionRootDataV1(context.root,"rust"),"u"),spool=await(async()=>{try{const {spoolBoundV1,spoolLengthV1}=await import("../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📏️spool-size/🟦️.ts");return{depth:spoolLengthV1(cacheRoot),bound:spoolBoundV1(cacheRoot)};}catch{return undefined;}})();
 const counters=readOffloadCountersV1(context.root),offload:FleetOffloadFactV1={local:held.filter(row=>!row.fleet).length,fleet:held.filter(row=>row.fleet).length,builds:[...builds.values()],out:counters.out,refused:counters.refused,fellBack:counters.fellBack,reasons:{...readOffloadReasonCountersV1(context.root),...Object.fromEntries(readOffloadUnmappedPrefixesV1(context.root,5).map(row=>["unmapped-path:"+row.prefix,row.count]))},...spool===undefined?{}:{spool}};
 return {offload};
};

/** 🏭️ The readers of the real workspace. */
/** 🪟️ Rates: what the counters of every machine (the metrics of `policy.rates`) added up to in the trailing windows, from the metric rings each machine published to `<store>/v1/origins/<origin>/metrics/`; one machine at a time with a look at the loop in between, the machines read so far are kept when the deadline comes, a machine without rings has no entry. @see ../../../../../../../🔨️modules/🏃️process/🏗️build/📈️metrics/🪟️windows/🟦️.ts */
export const readFleetRatesV1:FleetReaderV1=async context=>{
 const store=await fleetStoreOfReaderV1(context);
 if(store===undefined)return {};
 const executable=context.environment.SEMIO_FLEET_NATIVE_READER;
 if(executable!==undefined){
  type Counters=Record<string,readonly number[]>;
  type Reading=Readonly<{type:"origin";origin:string;totals:Counters|null}>;
  const origins:Record<string,Counters>=Object.create(null);
  const windowsSeconds=policy.rates.windowsSeconds;
  const complete=await readNativeFleetV1<Reading>({executable,section:"rates",store,nowMs:context.now(),workspace:context.root,signal:context.signal},message=>{
   if(message.type!=="origin"||message.totals===null)return;
   origins[message.origin]=message.totals;
   context.publish?.({rates:{windowsSeconds,origins:{...origins}}});
  });
  if(!complete)throw Error(fleetTextV1(context.language,"error.timeout",{seconds:policy.readers.timeoutMilliseconds/1000}));
  const ordered=Object.fromEntries(Object.keys(origins).sort().map(origin=>[origin,origins[origin]!]));
  return Object.keys(ordered).length===0?{}:{rates:{windowsSeconds,origins:ordered}};
 }
 const {metricWindowTotalsV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/📈️metrics/🪟️windows/🟦️.ts");
 const base=join(store,"v1","origins"),names=(()=>{try{return readdirSync(base).filter(name=>/^[a-z][a-z0-9-]{0,63}$/u.test(name)).sort().slice(0,schema.definitions.NativeRatesReadPolicy.const.maximumOrigins);}catch{return [] as string[];}})(),origins:Record<string,Record<string,readonly number[]>>={},at=context.now();
 for(const origin of names){
  if(context.signal?.aborted)break;
  const found=metricWindowTotalsV1({directory:join(base,origin,"metrics"),ids:policy.rates.metrics,nowMs:at,windowsSeconds:policy.rates.windowsSeconds});
  if(found!==null)origins[origin]={...found.totals};
  context.publish?.({rates:{windowsSeconds:policy.rates.windowsSeconds,origins:{...origins}}});
  await new Promise<void>(resolve=>setImmediate(resolve));
 }
 return Object.keys(origins).length===0?{}:{rates:{windowsSeconds:policy.rates.windowsSeconds,origins}};
};

/** 💥️ The broken crates of the fleet: the boards every sweeping machine publishes in the fleet store, merged to the freshest check per crate; nothing when no machine publishes one. @see ../../💥️broken/🟦️.ts */
export const readFleetBrokenV1:FleetReaderV1=async context=>{
 const {brokenReadBoardsV1,brokenSectionV1}=await import("../../💥️broken/🟦️.ts"),store=await fleetStoreOfReaderV1(context);
 if(store===undefined)return {};
 const facts=(boards:Awaited<ReturnType<typeof brokenReadBoardsV1>>)=>boards.length===0?{}:{broken:brokenSectionV1(boards,context.now())};
 return facts(await brokenReadBoardsV1(store,undefined,context.signal,context.publish===undefined?undefined:boards=>context.publish?.(facts(boards))));
};

/** 🏥️ The compile health of the fleet: the records every scheduled machine publishes in the fleet store, merged to the newest revision any machine checked; nothing when no machine publishes one. Beside it the newest report of targets the tree is missing. @see ../../🏥️compile-health/🟦️.ts @see ../../🚧️limits/🕳️missing-targets/🟦️.ts */
export const readFleetHealthV1:FleetReaderV1=async context=>{
 const {healthReadRecordsV1,healthSectionV1}=await import("../../🏥️compile-health/🟦️.ts"),{readMissingTargetsFactV1}=await import("../../🚧️limits/🕳️missing-targets/🟦️.ts"),store=await fleetStoreOfReaderV1(context);
 if(store===undefined)return {};
 const missing=readMissingTargetsFactV1(store,context.now()),targets=missing===undefined?{}:{missingTargets:missing};
 if(missing!==undefined)context.publish?.(targets);
 const facts=(records:Awaited<ReturnType<typeof healthReadRecordsV1>>)=>{
  const section=healthSectionV1(records,context.now());
  return section===undefined?targets:{...targets,health:section};
 };
 return facts(await healthReadRecordsV1(store,undefined,context.signal,context.publish===undefined?undefined:records=>context.publish?.(facts(records))));
};

/** 🌊️ The replication backlog of the fleet: the replicas whose events behind exceed the declared bound with the busiest source of the events they still have to read, and the ticket files that look like tool output (large or rewritten often), both from the group store and its journal; nothing when the store is unreachable. Progress and cancellation follow the journal read. @see ../../../../../../🔨️modules/📁️filesystem/👁️watch-policy/🟦️.ts */
export const readFleetBacklogV1:FleetReaderV1=async context=>{
 const {readBacklogFactsV1,backlogFactsOfV1,ticketActivityOfV1}=await import("../../../../🤝️shared-worktree/🔁️replica/🌊️backlog/🟦️.ts"),store=await fleetStoreOfReaderV1(context);
 if(store===undefined)return {};
 const now=context.now(),executable=context.environment.SEMIO_FLEET_NATIVE_READER;
 const facts=(backlog:NonNullable<FleetFactsV1["backlog"]>):Partial<FleetFactsV1>=>backlog.over.length===0&&backlog.toolOutput.length===0?{}:{backlog};
 if(executable===undefined)return facts(await readBacklogFactsV1(store,now,context.signal));
 type Reading=Readonly<{type:"origin";origin:string;events:readonly TicketActivityObservationV1[]}>;
 const seen=new Map<string,readonly TicketActivityObservationV1[]>();
 let lag:BacklogReadV1|undefined;
 const snapshot=()=>facts(backlogFactsOfV1(lag,ticketActivityOfV1([...seen.keys()].sort().flatMap(origin=>seen.get(origin)!))));
 const publish=()=>{if(context.publish!==undefined&&!context.signal?.aborted)context.publish(snapshot());};
 const [read,activity]=await Promise.allSettled([
  profilePhaseV1("tool.fleet.backlog.lag",async()=>{
   const tail:string[]=[],state:{error?:string;behind?:BacklogReadV1["behind"]}={};
   const profile=repoProfileV1(),started=profile.enabled?performance.now():undefined;
   let checkpoint=started,planned:number|undefined;
   const completedPhase=(phase:string,from:number|undefined)=>{
    const at=from===undefined?undefined:performance.now();
    if(at!==undefined&&from!==undefined)profile.event(`tool.fleet.backlog.lag.${phase}`,at-from);
    return at;
   };
   const complete=await readNativeFleetV1<{type:"behind";rows:BacklogReadV1["behind"]}|{type:"paths";paths:readonly string[]}|{type:"error";message:string}|FleetAttestationFrameV1>(
    {executable,section:"replica-lag",store,nowMs:now,signal:context.signal,...context.environment.SEMIO_FLEET_JOURNAL_WITNESSES==="1"?{workspace:context.root}:{},attestations:context.sharedAttestations!==undefined},message=>{
     if(message.type==="attestation-origins"||message.type==="attestation"||message.type==="attestations-complete")context.sharedAttestations?.publish(store,message);
     if(message.type==="attestation-origins")checkpoint=completedPhase("roster",checkpoint);
     if(message.type==="attestations-complete")checkpoint=completedPhase("attestations",checkpoint);
     if(message.type==="behind"){planned=completedPhase("plan",checkpoint);state.behind=message.rows;lag={behind:message.rows,tail:[]};publish();}
     if(message.type==="paths")tail.push(...message.paths);
     if(message.type==="error")state.error=message.message;
    });
   completedPhase(complete?"journal":"pending",planned??checkpoint);
   if(!complete||state.behind===undefined)throw Error(state.error??fleetTextV1(context.language,"error.timeout",{seconds:policy.readers.timeoutMilliseconds/1000}));
   lag={behind:state.behind,tail};
   publish();
  }).finally(()=>context.sharedAttestations?.close()),
  profilePhaseV1("tool.fleet.backlog.activity",()=>readNativeFleetV1<Reading>({executable,section:"backlog",store,nowMs:now,workspace:context.root,signal:context.signal},message=>{
   if(message.type==="origin"&&message.events.length>0){seen.set(message.origin,message.events);publish();}
  })),
 ]);
 if(read.status==="rejected")throw read.reason;
 if(activity.status==="rejected")throw activity.reason;
 if(!activity.value)throw Error(fleetTextV1(context.language,"error.timeout",{seconds:policy.readers.timeoutMilliseconds/1000}));
 return snapshot();
};

export const FLEET_READERS_V1:Required<FleetReadersV1>=Object.freeze({backlog:readFleetBacklogV1,broken:readFleetBrokenV1,health:readFleetHealthV1,leases:readFleetLeasesV1,capacity:readFleetCapacityV1,bazel:readFleetBazelV1,storage:readFleetStorageV1,sealed:readFleetSealedV1,generation:readFleetGenerationV1,scheduler:readFleetSchedulerV1,fleet:readFleetLoadV1,workers:readFleetWorkersV1,memory:readFleetMemoryV1,cas:readFleetCasV1,offload:readFleetOffloadV1,rates:readFleetRatesV1});

/** 🧺️ Runs every reader at once (an `interactive` summary gives the slow readers named in `readers.interactiveReaders` (the shared store, the sealed drift, the generation owners) only `readers.interactiveMilliseconds` and reports the ones that miss it as skipped, so a slow store never sets the pace of the command; only the ones in `only` when a caller asks for a single section: the others would only compete for the event loop of a loaded machine), times it and merges what it returned; a reader that throws is a failed source, never a failed command. */
export async function collectFleetFactsV1(context:Omit<FleetReaderContextV1,"signal"|"publish"|"storeObservation"|"sharedAttestations">,readers:FleetReadersV1=FLEET_READERS_V1,timeoutMilliseconds:number=policy.readers.timeoutMilliseconds,only?:readonly FleetSourceV1["id"][],interactive:boolean=false):Promise<FleetFactsV1>{
 const ids=(Object.keys(readers) as FleetSourceV1["id"][]).filter(id=>only===undefined||only.includes(id)),sources:FleetSourceV1[]=[],parts:Partial<FleetFactsV1>[]=[];
 const sharedAttestations=readers.backlog===readFleetBacklogV1&&readers.workers===readFleetWorkersV1&&ids.includes("backlog")&&ids.includes("workers")&&context.environment.SEMIO_FLEET_SHARE_ATTESTATIONS==="1"&&context.environment.SEMIO_FLEET_NATIVE_READER!==undefined?shareFleetAttestationsV1():undefined;
 let store:Promise<string|undefined>|undefined;
 const storeObservation=()=>store??=fleetStoreOfReaderV1(context);
 await Promise.all(ids.map(async id=>{
  const started=performance.now(),controller=new AbortController(),budgeted=interactive&&policy.readers.interactiveReaders.includes(id)&&policy.readers.interactiveMilliseconds<timeoutMilliseconds,limit=budgeted?policy.readers.interactiveMilliseconds:timeoutMilliseconds;
  let partial:Partial<FleetFactsV1>|undefined;
  let timer:ReturnType<typeof setTimeout>|undefined;
  const deadline=new Promise<never>((_resolve,reject)=>{
   timer=setTimeout(()=>{
    const error=Error(fleetTextV1(context.language,budgeted?"error.budget":"error.timeout",{seconds:limit/1000}));
    reject(error);
    controller.abort(error);
   },limit);
  });
  try{
   parts.push(await profilePhaseV1("tool.fleet."+id,()=>Promise.race([readers[id]!({...context,storeObservation,sharedAttestations,signal:controller.signal,publish:facts=>{partial=facts;}}),deadline])));
   sources.push({id,ok:true,milliseconds:Math.round(performance.now()-started)});
  }catch(error){
   controller.abort(error);
   if(partial!==undefined)parts.push(partial);
   sources.push({id,ok:false,milliseconds:Math.round(performance.now()-started),error:String((error as Error).message??error).slice(0,200)});
  }finally{if(timer!==undefined)clearTimeout(timer);if(id==="backlog")sharedAttestations?.close();}
 }));
 const merged:Record<string,unknown>={};
 for(const part of parts)Object.assign(merged,part);
 return Object.freeze({...merged,version:1,atMs:context.now(),workspace:context.root,sources:ids.map(id=>sources.find(row=>row.id===id)!)}) as FleetFactsV1;
}
