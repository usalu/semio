import {randomBytes} from "node:crypto";
import {existsSync,mkdirSync,statSync} from "node:fs";
import {nativeStatfsSyncV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {dirname,join} from "node:path";
import {claimHeldV1,claimHolderV1,sleepV1,tryClaimV1} from "../../🔒️lock/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";
import {retainRemovedLaneV1} from "../📤️retention/🟦️.ts";
import {nativeImageShardCommittedBytesV1,nativeImageShardFoldV1,nativeImageShardHomeLayoutV1,nativeImageShardKeyV1,nativeImageShardLayoutV1,nativeImageShardWantBytesV1,readNativeImageShardLedgerV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import {nativeImageCommitmentRequestCostBytesV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🟦️.ts";
import {ensureLaneImageV1,laneImagePathV1,laneImagePortsV1,reclaimLeakedLaneImagesV1,relocateIdleHomeLanesInBackgroundV1,repairLaneImagesV1,retireClampedLaneImagesV1,retireIdleLaneImagesV1,type LaneImagePortsV1,type LaneImageWorldV1} from "./🧩️image/🟦️.ts";
import {NATIVE_IMAGE_RELIEF_V1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪫️relief/🟦️.ts";
import {pruneLaneUnitsV1} from "../../🧹️gc/🪦️lane-units/🟦️.ts";
import {crateKeyV1,enterLaneV1,laneRecoveryClaimNameV1,laneAffinityV1,laneIdsV1,laneLiveV1,lanePathsV1,laneRecentV1,laneRetainedV1,laneUsedMsV1,measureLaneBytesV1,readLaneSizeV1,readLaneV1,removeLaneV1,workspaceKeyV1,type LaneOwnerV1} from "../🟦️.ts";
import { refuseCachingV1, sayCachingV1 } from "../../../../📖️texts/🟦️.ts";
import {nativeImageDrainSpillsV1,readNativeImageDrainV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🚰️drain/🟦️.ts";
import {planHomeLanesV1} from "./🏠️home-lanes/🟦️.ts";
import {machineStateDirectoryV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {projectedDiskBytesV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💽️disk-reservations/🟦️.ts";
import {LANE_PLACEMENT_POLICY_V1,laneBirthVerdictV1,laneFitVerdictV1,lanePlacementTextV1} from "./📍️placement/🟦️.ts";
import {queuedWorkspaceKeysV1} from "../../🧹️gc/🧱️units/🟦️.ts";
import {laneMessageV1} from "../../🚪️launch/🟦️.ts";

const rules=UNIT_CACHE_POLICY_V1.pool,layout=UNIT_CACHE_POLICY_V1.layout;
/** 🏊️ One lane as the pool sees it: whether a live process holds it, when it was last used, the crate set it was last built for (`""` when unknown), who it belongs to (`owner`, session and agent, absent when unattributed) and its recorded size without its Cargo incremental sessions (`null` until the collector measured it): the sessions are bounded by the collector's own incremental share, so a lane that keeps a crate's incremental state warm is not evicted for holding it. */
export type PoolLaneV1=Readonly<{id:string;claimed:boolean;lastUsedMs:number;workspace?:string;crateKey:string;bytes:number|null;owner?:string;product?:boolean;retained?:boolean;held?:boolean;recent?:boolean;flavour?:string;origin?:string}>;
/** 📐️ The bounds of the pool: the idle lanes are trimmed to `maximumLanes` lanes and `quotaBytes` recorded bytes, live lanes may exceed them up to `maximumLiveLanes`. */
export type PoolBoundsV1=Readonly<{maximumLanes:number;maximumLiveLanes:number;quotaBytes:number}>;
/** 🎯️ What an acquisition does: take the newest free lane of the same crate set (`warm`), take the newest free lane of the same workspace and flavour whatever it was built for (`kin`), start a lane (`new`), take the least recently used free lane (`lru`) or wait (`busy`). */
export type PoolChoiceV1=Readonly<{kind:"warm"|"kin"|"lru"|"new"|"busy";id?:string}>;
/** 🪪️ The owner key of a lane: its session and agent, so two lanes of the same owner can be told apart from lanes of other sessions. */
export const poolOwnerKeyV1=(owner:LaneOwnerV1):string=>owner.session+"|"+owner.agent;

const sameOrigin=(lane:Readonly<{origin?:string}>,other:Readonly<{origin?:string}>):boolean=>(lane.origin??"")===(other.origin??"");
const sameFocus=(lane:Readonly<{workspace?:string;crateKey:string;origin?:string}>,other:Readonly<{workspace?:string;crateKey:string;origin?:string}>):boolean=>(lane.workspace??"")===(other.workspace??"")&&lane.crateKey===other.crateKey&&sameOrigin(lane,other);
const newest=(left:PoolLaneV1,right:PoolLaneV1):number=>right.lastUsedMs-left.lastUsedMs||(left.id<right.id?-1:left.id>right.id?1:0);
const oldest=(left:PoolLaneV1,right:PoolLaneV1):number=>left.lastUsedMs-right.lastUsedMs||(left.id<right.id?-1:left.id>right.id?1:0);
const recorded=(lanes:readonly PoolLaneV1[]):number=>lanes.reduce((sum,lane)=>sum+(lane.bytes??0),0);

/** 💰️ The recorded bytes the idle lanes of the pool may hold: the lane share of the smaller of the image capacity and the machine budget's quota of the compiler store (`null` when no budget is known). */
export function poolQuotaBytesV1(capacityBytes:number,machineStoreQuotaBytes:number|null):number{return Math.floor(Math.min(capacityBytes,machineStoreQuotaBytes??capacityBytes)*UNIT_CACHE_POLICY_V1.gc.laneShare);}

/** 🌡️ What a trim knows about the build that is starting: the lanes it requests (never victims) and the image it runs on (`volume`, whose free space decides whether recent lanes may be shed). */
export type PoolTrimContextV1=Readonly<{requested?:readonly string[];flavour?:string;workspaceCap?:number;volume?:()=>Readonly<{volumeBytes:number;freeBytes:number}>}>;

/** 📦️ The bytes the lanes of the largest declared build flavour need: the recorded bytes of the lanes of each flavour summed, the greatest sum. The pool's byte bound is never below it. Pure. */
export function poolNeedBytesV1(lanes:readonly PoolLaneV1[]):number{
 const sums=new Map<string,number>();for(const lane of lanes)if(lane.flavour!==undefined)sums.set(lane.flavour,(sums.get(lane.flavour)??0)+(lane.bytes??0));
 return Math.max(0,...sums.values());
}

/** 🪣️ The bounds of the pool for a byte quota. */
export function poolBoundsV1(quotaBytes:number):PoolBoundsV1{return Object.freeze({maximumLanes:rules.maximumLanes,maximumLiveLanes:rules.maximumLiveLanes,quotaBytes});}

/** 🛡️ The lanes the pool bounds apply to: a retained product lane (see `laneRetainedV1`) is neither counted against the lane and byte bounds nor ever a victim of a trim. Pure. */
export function boundedPoolV1(lanes:readonly PoolLaneV1[]):PoolLaneV1[]{return lanes.filter(lane=>!lane.retained);}

/** 🧭️ Chooses the lane of one acquisition. Pure and deterministic. The newest free lane built for the same workspace and crate set keeps its incremental state warm, a lane held for a restart (see `holdLaneV1`) included; a held lane is otherwise neither counted against the bounds nor taken as the least recently used lane; otherwise a lane of the same owner, workspace, crate set and build flavour that is held by a live process is never copied (a second lane would rebuild the same dependency outputs on the same disk): the acquisition waits for it (`busy` naming that lane); otherwise, when the request keeps no incremental session (`share`: a check, test or one-off build), the newest free lane of the same workspace and build flavour is taken whatever crate set it was built for (`kin`): Cargo's own fingerprints keep every dependency unit of that lane fresh for any workspace of the same checkout, so a lane per crate set only recompiled the shared dependency closure; otherwise the pool grows while it is inside its bounds, else the least recently used free lane is reused, else (every lane live) the pool grows beyond its bounds up to the live maximum and only then waits. The wait for a twin lasts as long as the holder lives (its pid and start time are checked) and the caller does not cancel: a second lane would only rebuild the same outputs and write the same bytes again, and the caller continues from the outputs of the twin once its lane is free. Waiting holds no lane, so no wait chain exists. */
export function planPoolAcquireV1(lanes:readonly PoolLaneV1[],request:Readonly<{workspace?:string;crateKey:string;owner?:string;flavour?:string;origin?:string;share?:boolean}>,bounds:PoolBoundsV1,unavailable?:ReadonlySet<string>):PoolChoiceV1{
 const free=lanes.filter(lane=>!lane.claimed&&!lane.product&&!unavailable?.has(lane.id)&&sameOrigin(lane,request)),warm=free.filter(lane=>sameFocus(lane,request)).sort(newest)[0];
 if(warm)return{kind:"warm",id:warm.id};
 const twin=request.owner===undefined||request.crateKey===""?undefined:lanes.find(lane=>lane.claimed&&!lane.product&&lane.owner===request.owner&&sameFocus(lane,request)&&lane.flavour===request.flavour);
 if(twin)return{kind:"busy",id:twin.id};
 if(request.share===true){const kin=free.filter(lane=>lane.held!==true&&lane.crateKey!==""&&(lane.workspace??"")===(request.workspace??"")&&lane.flavour===request.flavour).sort(newest)[0];if(kin)return{kind:"kin",id:kin.id};}
 const counted=lanes.filter(lane=>lane.held!==true);
 if(counted.length<bounds.maximumLanes&&recorded(counted)<=bounds.quotaBytes)return{kind:"new"};
 const cold=free.filter(lane=>lane.held!==true).sort(oldest)[0];
 if(cold)return{kind:"lru",id:cold.id};
 return counted.length<bounds.maximumLiveLanes?{kind:"new"}:{kind:"busy"};
}

/** 👯️ Chooses the idle lanes that copy another lane: of all lanes of one owner, workspace, crate set and build flavour only one is kept, the one a live process holds, else a requested one, else the most recently used; the others are idle copies of the same dependency outputs and go whatever the bounds say, never a claimed or requested lane, a held restart lane or a product lane. Lanes without an owner or without a crate set are never copies. Pure; applying the result and planning again removes nothing. */
export function planPoolDuplicatesV1(lanes:readonly PoolLaneV1[],requested:readonly string[]=[]):string[]{
 const groups=new Map<string,PoolLaneV1[]>(),asked=new Set(requested),victims:PoolLaneV1[]=[];
 for(const lane of lanes)if(lane.owner!==undefined&&lane.crateKey!==""&&lane.product!==true&&lane.held!==true){const key=[lane.owner,lane.workspace??"",lane.crateKey,lane.flavour??"",lane.origin??""].join("\n");groups.set(key,[...groups.get(key)??[],lane]);}
 for(const group of groups.values()){
  if(group.length<2)continue;
  const kept=group.filter(lane=>lane.claimed).sort(newest)[0]??group.filter(lane=>asked.has(lane.id)).sort(newest)[0]??[...group].sort(newest)[0]!;
  victims.push(...group.filter(lane=>lane!==kept&&!lane.claimed&&!asked.has(lane.id)));
 }
 return victims.sort(oldest).map(lane=>lane.id);
}

/** ✂️ Chooses the idle lanes to remove so the pool is back inside its bounds: the idle copies of another lane first (`planPoolDuplicatesV1`), then least recently used first, never a claimed lane, never a requested lane, and a recent lane of a declared flavour only under free-space `pressure`. Pure; applying the result and planning again removes nothing. */
export function planPoolTrimV1(lanes:readonly PoolLaneV1[],bounds:PoolBoundsV1,context:Readonly<{requested?:readonly string[];pressure?:boolean}>={}):string[]{
 const requested=new Set(context.requested??[]),copies=planPoolDuplicatesV1(lanes,context.requested),victims:string[]=[...copies],gone=new Set(copies);let count=lanes.length-copies.length,bytes=recorded(lanes.filter(lane=>!gone.has(lane.id)));
 for(const lane of lanes.filter(row=>!gone.has(row.id)&&!row.claimed&&!requested.has(row.id)&&(context.pressure===true||row.recent!==true)).sort(oldest)){
  if(count<=bounds.maximumLanes&&bytes<=bounds.quotaBytes)break;
  victims.push(lane.id);count--;bytes-=lane.bytes??0;
 }
 return victims;
}

/** 🔭️ Reads the pool of a cache root (the reserved lanes, the static default lane of `.cargo/config.toml` that unattributed commands use, are not part of it): claim and live markers say whether a lane is held, the metadata says what it was last built for, the size file what the collector measured. */
export function readPoolV1(root:string,nowMs:number):PoolLaneV1[]{
 const locks=join(root,layout.locks);
 return laneIdsV1(root).filter(id=>!rules.reserved.includes(id)).map(id=>{
  const paths=lanePathsV1(root,id),lastUsedMs=laneUsedMsV1(root,id),flavour=readLaneV1(root,id)?.flavour,origin=readLaneV1(root,id)?.origin;
  const record=readLaneV1(root,id),owner=record?.session===undefined||record.agent===undefined?undefined:poolOwnerKeyV1({session:record.session,agent:record.agent});
  const holdUntilMs=readLaneV1(root,id)?.holdUntilMs,held=holdUntilMs!==undefined&&nowMs<holdUntilMs&&!id.startsWith(rules.product.prefix);
  return Object.freeze({id,product:id.startsWith(rules.product.prefix),...owner===undefined?{}:{owner},retained:laneRetainedV1(id,lastUsedMs,nowMs,holdUntilMs),held,recent:laneRecentV1(flavour,lastUsedMs,nowMs),...flavour===undefined?{}:{flavour},...origin===undefined?{}:{origin},claimed:claimHeldV1(locks,"lane-"+id)||laneLiveV1(paths,nowMs),lastUsedMs,...record?.workspace===undefined?{}:{workspace:record.workspace},crateKey:record?.crateKey??"",bytes:(size=>size?size.bytes-size.incrementalBytes:null)(readLaneSizeV1(root,id))});
 });
}

/** 🪪️ Names who holds the given lanes for a wait message: process id, agent and session of each claimed lane (at most `listedHolders`, the rest counted), `nobody readable` when no claim names a holder. */
export function laneHoldersV1(root:string,ids:readonly string[],nowMs:number):string{
 const locks=join(root,layout.locks),named=ids.flatMap(id=>{const holder=claimHolderV1(locks,"lane-"+id);if(!holder)return[];const lane=readLaneV1(root,id);return[`${id}: pid ${holder.pid}${lane?.agent?`, agent ${lane.agent}`:""}${lane?.session?`, session ${lane.session}`:""}${holder.command?`, command ${holder.command.slice(0,120)}`:""}, ${Math.max(0,Math.round((nowMs-holder.atMs)/60000))} min`];});
 return named.length===0?"nobody readable":named.slice(0,rules.listedHolders).join("; ")+(named.length>rules.listedHolders?`; and ${named.length-rules.listedHolders} more`:"");
}

/** 🧹️ Removes the idle lanes the pool must shed, a lane the starting build requests never among them. The byte bound is raised to what the largest declared build flavour needs; when the image cannot hold that need below its high-water mark the pool says so and removes nothing; recent lanes of a declared flavour go only while the image is under free-space pressure. Every removal takes the lane's own claim first, so a lane that was taken since the plan survives, and publishes authenticated binding evidence and every owned receipt before the lane goes; unresolved custody keeps it; returns what was removed. */
export function trimPoolV1(root:string,bounds:PoolBoundsV1,nowMs:number,report?:PoolReportV1,context:PoolTrimContextV1={}):Readonly<{removed:number;freedBytes:number}>{
 const lanes=boundedPoolV1(readPoolV1(root,nowMs)),size=new Map(lanes.map(lane=>[lane.id,lane.bytes??0])),need=poolNeedBytesV1(lanes),volume=context.volume?.(),high=volume===undefined?Infinity:Math.floor(volume.volumeBytes*UNIT_CACHE_POLICY_V1.gc.highWaterShare);let removed=0,freedBytes=0;
 if(need>high){report?.("poolCannotHold",{flavour:context.flavour??"",needMib:Math.round(need/1048576),imageMib:Math.round(high/1048576)});return Object.freeze({removed,freedBytes});}
 const pressure=volume!==undefined&&volume.volumeBytes-volume.freeBytes>high,requested=[...context.requested??[],...lanes.filter(lane=>context.flavour!==undefined&&lane.flavour===context.flavour&&lane.recent===true).map(lane=>lane.id)];
 const gone=new Set<string>();
 for(const id of planPoolTrimV1(lanes,{...bounds,quotaBytes:Math.max(bounds.quotaBytes,need)},{requested,pressure}))if(removeIdleLaneV1(root,id,nowMs,report)){removed++;freedBytes+=size.get(id)!;gone.add(id);}
 const maximum=context.workspaceCap??rules.maximumLanesPerWorkspace,capped=planWorkspaceCapV1(lanes.filter(lane=>!gone.has(lane.id)),maximum,requested),byWorkspace=new Map<string,{ids:string[];bytes:number}>();
 for(const id of capped)if(removeIdleLaneV1(root,id,nowMs,report)){const lane=lanes.find(row=>row.id===id)!,row=byWorkspace.get(lane.workspace!)??{ids:[],bytes:0};row.ids.push(id);row.bytes+=size.get(id)!;byWorkspace.set(lane.workspace!,row);removed++;freedBytes+=size.get(id)!;}
 for(const[workspace,row]of byWorkspace)report?.("laneWorkspaceCapped",{workspace,maximum,count:row.ids.length,lanes:row.ids.join(", "),freedMib:Math.round(row.bytes/1048576)});
 return Object.freeze({removed,freedBytes});
}

/** 🧟️ One lane as the reaper of orphans sees it: whether its `lane.json` exists and parses (`recorded`), whether a claim or a live process holds it (`claimed`) and when it was last used (its metadata stamp, else the modification time of its directory). */
export type OrphanProbeV1=Readonly<{id:string;recorded:boolean;claimed:boolean;lastUsedMs:number}>;

/** 🧟️ Chooses the orphaned lanes to reap: no `lane.json` (a build that was killed before it recorded the lane, or a restore that lost it), no claim and no live holder, and unused for at least `graceMilliseconds` so a lane that is just being born is never taken. Oldest first. Pure and language-agnostic; applying the result and planning again removes nothing.
 * @see ./🧪️tests/🧟️lane-reaping/🐍️.py */
export function planOrphanLanesV1(lanes:readonly OrphanProbeV1[],nowMs:number,graceMilliseconds:number):string[]{
 return lanes.filter(lane=>!lane.recorded&&!lane.claimed&&nowMs-lane.lastUsedMs>=graceMilliseconds).sort((left,right)=>left.lastUsedMs-right.lastUsedMs||(left.id<right.id?-1:left.id>right.id?1:0)).map(lane=>lane.id);
}

/** 🧮️ Chooses the idle lanes that exceed the lane cap of their workspace (`maximum`, policy `pool.maximumLanesPerWorkspace`): the lanes of one workspace beyond `maximum` go, least recently used first, never a claimed, held, retained, product, recent-flavour or requested lane, so a workspace can stay above its cap while its lanes are busy. Lanes without a workspace are not capped. Pure and language-agnostic; applying the result and planning again removes nothing.
 * @see ./🧪️tests/🧟️lane-reaping/🐍️.py */
export function planWorkspaceCapV1(lanes:readonly PoolLaneV1[],maximum:number,requested:readonly string[]=[]):string[]{
 const asked=new Set(requested),groups=new Map<string,PoolLaneV1[]>(),victims:PoolLaneV1[]=[];
 for(const lane of lanes)if(lane.workspace!==undefined&&lane.workspace!==""&&lane.product!==true)groups.set(lane.workspace,[...groups.get(lane.workspace)??[],lane]);
 for(const group of groups.values()){
  let excess=group.length-maximum;
  for(const lane of[...group].sort(oldest)){
   if(excess<=0)break;
   if(lane.claimed||lane.held===true||lane.retained===true||lane.recent===true||asked.has(lane.id))continue;
   victims.push(lane);excess--;
  }
 }
 return victims.sort(oldest).map(lane=>lane.id);
}

/** 🆘️ The order in which idle lanes go when the host volume is short of free space: never a claimed, held or requested lane; the lanes that are not retained first, then the retained ones (only free-space pressure may take those), each group least recently used first. Pure and language-agnostic.
 * @see ./🧪️tests/🧟️lane-reaping/🐍️.py */
export function planSpaceEvictionV1(lanes:readonly PoolLaneV1[],requested:readonly string[]=[]):string[]{
 const asked=new Set(requested),idle=lanes.filter(lane=>!lane.claimed&&lane.held!==true&&!asked.has(lane.id));
 return[...idle.filter(lane=>lane.retained!==true).sort(oldest),...idle.filter(lane=>lane.retained===true).sort(oldest)].map(lane=>lane.id);
}

/** 🔭️ Reads every lane of a cache root as the reaper of orphans sees it (see `OrphanProbeV1`); the reserved default lane is not part of it. */
export function orphanProbesV1(root:string,nowMs:number):OrphanProbeV1[]{
 const locks=join(root,layout.locks);
 return laneIdsV1(root).filter(id=>!rules.reserved.includes(id)).map(id=>({id,recorded:readLaneV1(root,id)!==undefined,claimed:claimHeldV1(locks,"lane-"+id)||laneLiveV1(lanePathsV1(root,id),nowMs),lastUsedMs:laneUsedMsV1(root,id)}));
}

/** 🧟️ Reaps the orphaned lanes of a cache root (see `planOrphanLanesV1`): each removal takes the lane's own claim and re-checks it, so a lane that was taken since the plan survives. Run by the collector and before a lane is chosen. Answers the lanes removed with the logical bytes each held.
 * @see ../../🧹️gc/🧵️lanes/🟦️.ts */
export function reapOrphanLanesV1(root:string,nowMs:number,report?:PoolReportV1,graceMilliseconds:number=rules.orphanGraceMilliseconds):Readonly<{removed:readonly Readonly<{id:string;bytes:number}>[];freedBytes:number}>{
 const removed:{id:string;bytes:number}[]=[];let freedBytes=0;
 for(const id of planOrphanLanesV1(orphanProbesV1(root,nowMs),nowMs,graceMilliseconds)){const bytes=measureLaneBytesV1(root,id);if(removeIdleLaneV1(root,id,nowMs,report)){removed.push({id,bytes});freedBytes+=bytes;}}
 if(removed.length>0)report?.("orphanLanesReaped",{count:removed.length,lanes:removed.map(row=>row.id).join(", "),minutes:Math.round(graceMilliseconds/60000),freedMib:Math.round(freedBytes/1048576)});
 return Object.freeze({removed:Object.freeze(removed),freedBytes});
}

/** 🆘️ Evicts idle lanes before the host volume is refused for lack of free space: least recently used first (see `planSpaceEvictionV1`), one lane at a time under its own claim, measuring the free bytes of the host after each (`retire` returns the blocks of the lane's image to the host first) and stopping as soon as `gateBytes` are free. A lane a live process holds is never removed. Answers the lanes removed; the caller refuses only when the gate is still not met.
 * @see ../../🧹️gc/🧵️lanes/🟦️.ts */
export async function evictIdleLanesForSpaceV1(root:string,gate:Readonly<{gateBytes:number;hostFreeBytes():number;requested?:readonly string[];retire?():Promise<unknown>;signal?:AbortSignal}>,nowMs:number,report?:PoolReportV1):Promise<readonly string[]>{
 const removed:string[]=[];
 if(gate.hostFreeBytes()>=gate.gateBytes)return Object.freeze(removed);
 for(const id of planSpaceEvictionV1(readPoolV1(root,nowMs),gate.requested)){
  gate.signal?.throwIfAborted();
  if(!removeIdleLaneV1(root,id,nowMs,report))continue;
  removed.push(id);
  try{await gate.retire?.();}catch{}
  if(gate.hostFreeBytes()>=gate.gateBytes)break;
 }
 if(removed.length>0)report?.("lanesEvictedForSpace",{freeGib:(gate.hostFreeBytes()/1073741824).toFixed(1),gateGib:(gate.gateBytes/1073741824).toFixed(1),count:removed.length,lanes:removed.join(", ")});
 return Object.freeze(removed);
}

/** 🗑️ Removes one idle lane the way every shedding does: under its own claim, never while a live marker exists, after its binding evidence and owned receipts are published (`retainRemovedLaneV1`); `false` when the lane is held, live or its custody is unresolved. */
export function removeIdleLaneV1(root:string,id:string,nowMs:number,report?:PoolReportV1,onRetentionError?:(error:unknown)=>void):boolean{
 const retain=(paths:ReturnType<typeof lanePathsV1>):boolean=>{const conflicts=retainRemovedLaneV1(paths,onRetentionError);if(conflicts.length)report?.("retentionConflict",{lane:paths.id,count:conflicts.length,names:conflicts.slice(0,4).join(", ")});return conflicts.length===0;};
 return removeLaneV1(root,id,"lane",nowMs,retain);
}

/** 🚦️ One idle lane as the admission of a new lane sees it: when it was last used, the bytes of its files on the host (`null` until the collector measured them) and the capacity its image declares (`0` for a lane that lives in the home image). */
export type PoolAdmissionLaneV1=Readonly<{id:string;lastUsedMs:number;bytes:number|null;capacityBytes:number}>;
/** 🚦️ What a new lane is short of: free host bytes below the floor plus the lane's working set, and room in the commitment budget of the lane images below the capacity its image is born with. */
export type PoolShortageV1=Readonly<{hostBytes:number;commitmentBytes:number}>;
/** 🚦️ Chooses the idle lanes to retire before a new lane is born, least recently used first, until their measured bytes cover the host shortage and their image capacities cover the commitment shortage. A shortage that all candidates together cannot cover is not worked on: retiring everything would destroy warm state without admitting the lane (the birth is then refused and the lane stays in the home image). Pure; the result is a prefix of the least-recently-used order. */
export function planLaneAdmissionV1(candidates:readonly PoolAdmissionLaneV1[],shortage:PoolShortageV1):string[]{
 const order=[...candidates].sort((left,right)=>left.lastUsedMs-right.lastUsedMs||(left.id<right.id?-1:left.id>right.id?1:0));
 let host=shortage.hostBytes>order.reduce((sum,lane)=>sum+(lane.bytes??0),0)?0:shortage.hostBytes,commitment=shortage.commitmentBytes>order.reduce((sum,lane)=>sum+lane.capacityBytes,0)?0:shortage.commitmentBytes;
 const victims:string[]=[];
 for(const lane of order){if(host<=0&&commitment<=0)break;victims.push(lane.id);host-=lane.bytes??0;commitment-=lane.capacityBytes;}
 return victims;
}

/** 🚪️ Admits a new lane before its image is born: while the host has less free space than its floor plus the working set of one lane, or the declared capacities of the lane images (or what all images of the host promise, the host-wide commitment ceiling, counting a new image by its growth reserve like every standing one) leave less commitment budget than a new image needs, the least recently used idle lane (never a claimed, live, held or product lane, never the new one) is removed and its image retired whole, so its blocks and its declared capacity return at once; every step measures again. Never the lane of the requester (`requester`: the same owner and crate set), the lane its own next build reuses; returns the lanes it retired; a lane that cannot be admitted stays admitted to the home image by the birth's own refusal. */
export async function admitNewLaneV1(root:string,id:string,ports:LaneImagePortsV1|undefined,nowMs:()=>number,options:Readonly<{report?:PoolReportV1;world?:LaneImageWorldV1;requester?:Readonly<{owner:string;workspace?:string;crateKey:string;origin?:string}>}>={}):Promise<readonly string[]>{
 if(ports===undefined||!ports.rule.enabled)return[];
 const found=nativeImageShardKeyV1(ports.rule,laneImagePathV1(id));if(found===null)return[];
 const need=ports.rule.roots[found.root]!.needBytes,want=nativeImageShardWantBytesV1(ports.rule,need),retired:string[]=[],tried=new Set<string>([id]);
 for(;;){
  const live=nativeImageShardFoldV1(readNativeImageShardLedgerV1(ports.directory));if(live.has(id))return Object.freeze(retired);
  const budget=ports.budgetBytes?.(),host=ports.hostCommitment?.(),hostFree=ports.hostFreeBytes(),shortage:PoolShortageV1={hostBytes:Math.max(0,(ports.hostFreeFloorBytes?.()??0)+need-hostFree),commitmentBytes:Math.max(budget===undefined?0:Math.max(0,nativeImageShardCommittedBytesV1(live,found.root)+want-budget),host===undefined?0:Math.max(0,host.committedBytes+nativeImageCommitmentRequestCostBytesV1(want)-host.ceilingBytes))};
  if(shortage.hostBytes<=0&&shortage.commitmentBytes<=0)break;
  const candidates=boundedPoolV1(readPoolV1(root,nowMs())).filter(lane=>!lane.claimed&&lane.product!==true&&lane.held!==true&&!tried.has(lane.id)&&!(options.requester!==undefined&&lane.owner===options.requester.owner&&sameFocus(lane,options.requester))).map(lane=>({id:lane.id,lastUsedMs:lane.lastUsedMs,bytes:readLaneSizeV1(root,lane.id)?.bytes??null,capacityBytes:live.get(lane.id)?.capacityBytes??0}));
  const victim=planLaneAdmissionV1(candidates,shortage)[0];if(victim===undefined)break;
  tried.add(victim);
  if(!removeIdleLaneV1(root,victim,nowMs(),options.report))continue;
  retired.push(victim);
  try{await retireIdleLaneImagesV1(root,ports,nowMs(),options.world);}catch{}
 }
 if(retired.length>0)options.report?.("poolAdmitted",{count:retired.length,lanes:retired.join(", "),freeGib:Math.round(ports.hostFreeBytes()/1073741824)});
 return Object.freeze(retired);
}

/** 📣️ What the pool tells its caller, to be rendered in the caller's language. */
export type PoolReportV1=(kind:"laneUnitsPruned"|"laneUnitsReclaimed"|"overflow"|"trimmed"|"poolBusy"|"poolSameCrates"|"poolSameCratesWaiting"|"poolAdmitted"|"poolCannotHold"|"orphanLanesReaped"|"laneWorkspaceCapped"|"lanesEvictedForSpace"|"productLaneHeld"|"productLaneQueued"|"productLaneWaiting"|"retentionConflict"|"poolBirthWaiting",parameters:Readonly<Record<string,string|number>>)=>void;
/** 🪓️ Prunes the superseded build units of a lane that is about to be entered (see `pruneLaneUnitsV1`); a failure of the pruning never fails the acquisition, a cancellation does.
 * @see ../../🧹️gc/🪦️lane-units/🟦️.ts */
export async function pruneLaneUnitsBeforeBuildV1(root:string,id:string,signal?:AbortSignal,report?:PoolReportV1):Promise<void>{
 try{await pruneLaneUnitsV1(root,id,{...signal===undefined?{}:{signal},...report===undefined?{}:{report}});}catch(error){signal?.throwIfAborted();}
}

/** 🎒️ A lane taken from the pool: its directories, how it was chosen and the release that frees it. */
type RecoveryObservationV1=Readonly<{identity:string;capacity:number;free:number}>;
type RecoveryPortV1=Readonly<{observe():RecoveryObservationV1|undefined;grow(minimumFreeBytes:number):Promise<boolean>}>;
/** 📈️ Accepts only a measured larger copy of the exact same lane image with the requested free space. */
export function laneRecoveryGrowthV1(before:RecoveryObservationV1,after:RecoveryObservationV1|undefined,minimumFreeBytes:number,grown:boolean):boolean{
 return grown&&after!==undefined&&after.identity===before.identity&&after.capacity>before.capacity&&after.free>=minimumFreeBytes;
}
/** 🔄️ Runs one quiescent transition while its caller retains the original lane and external recovery claims. */
export async function runLaneRecoveryTransitionV1(ports:Readonly<{before:RecoveryObservationV1;minimumFreeBytes:number;leave():void;grow():Promise<boolean>;observe():RecoveryObservationV1|undefined;restore():void;close():void;check():void;releaseRequested():boolean}>):Promise<boolean>{
 let left=false;
 try{
  left=true;ports.leave();
  const grown=await ports.grow();
  ports.check();
  return laneRecoveryGrowthV1(ports.before,ports.observe(),ports.minimumFreeBytes,grown)&&!ports.releaseRequested();
 }finally{
  if(left){
   try{
    const mounted=ports.observe();
    if(mounted===undefined||mounted.identity!==ports.before.identity)throw refuseCachingV1("invalid","cargo.the-original-compiler-lane-was-not-remounted");
    ports.restore();
   }catch(error){ports.close();throw error;}
  }
 }
}
/** 🛠️ Recovers only after the caller has settled every child and writer of this acquired lane. */
export type PooledLaneV1=Readonly<{paths:ReturnType<typeof lanePathsV1>;choice:"warm"|"kin"|"lru"|"new";recoverStorage(minimumFreeBytes:number):Promise<boolean>;release():void}>;

/** 🔐️ Takes a lane for one Cargo process: exactly one process holds a lane (its claim, a file created exclusively), so no two Cargo processes ever share a build directory and Cargo's own unit locks can never form a cycle between processes. The lane of the same crate set is preferred, so its incremental state stays warm; afterwards the idle lanes are trimmed to the pool bounds. Without a free lane and below the live maximum the pool grows, at the live maximum it waits by polling, holding nothing.
 * A reused lane with insufficient writable space is excluded for this acquisition. Its image still counts against the pool bounds.
 * @see ../../🧹️gc/🟦️.ts */
export async function acquirePooledLaneV1(root:string,request:Readonly<{workspace?:string;crates:readonly string[];quotaBytes:number;commitmentBytes?:number;minimumFreeBytes?:number;owner?:LaneOwnerV1;flavour?:string;origin?:string;fresh?:boolean;share?:boolean}>,options:Readonly<{signal?:AbortSignal;now?:()=>number;report?:PoolReportV1;volume?:PoolTrimContextV1["volume"];enter?:typeof enterLaneV1;ports?:LaneImagePortsV1;world?:LaneImageWorldV1;relocationReport?:(line:string)=>void;availableBytes?:(id:string)=>number}>={}):Promise<PooledLaneV1>{
 const locks=join(root,layout.locks),bounds=poolBoundsV1(request.quotaBytes),key=crateKeyV1(request.crates),place=request.workspace===undefined?undefined:workspaceKeyV1(request.workspace),now=options.now??Date.now;
 const unavailable=new Set<string>(),enter=options.enter??enterLaneV1;
 const availableBytes=options.availableBytes??((id:string)=>{
  const base=lanePathsV1(root,id).base,mount=nativeStatfsSyncV1(existsSync(base)?base:root);
  return Number(mount.bavail)*mount.bsize;
 });
 let firstFull:Error|undefined;
 mkdirSync(join(root,layout.lanes),{recursive:true});
 const lanePorts=options.ports??await laneImagePortsV1(root,options.signal,request.commitmentBytes,laneAffinityV1(place,key));
 if(lanePorts!==undefined)try{await repairLaneImagesV1(lanePorts);}catch{}
 if(lanePorts!==undefined)try{await reclaimLeakedLaneImagesV1(root,lanePorts,now());}catch{}
 if(lanePorts!==undefined)try{await retireIdleLaneImagesV1(root,lanePorts,now());await retireClampedLaneImagesV1(root,lanePorts,now());}catch{}
 let poll=rules.pollMilliseconds,reported=false,twinSince:number|undefined,noticed=0,birthSince:number|undefined,birthNoticed:number|undefined;
 for(;;){
  options.signal?.throwIfAborted();
  const catalog=tryClaimV1(locks,rules.catalogClaim);
  if(!catalog){await sleepV1(poll,options.signal);continue;}
  let acquired:PooledLaneV1|undefined;
  try{acquired=await(async()=>{
  try{if(reapOrphanLanesV1(root,now(),options.report).removed.length>0&&lanePorts!==undefined)await retireIdleLaneImagesV1(root,lanePorts,now());}catch{}
  if(lanePorts!==undefined)try{await evictIdleLanesForSpaceV1(root,{gateBytes:NATIVE_IMAGE_RELIEF_V1.criticalHostFreeBytes,hostFreeBytes:lanePorts.hostFreeBytes,retire:()=>retireIdleLaneImagesV1(root,lanePorts,now()),...options.signal===undefined?{}:{signal:options.signal}},now(),options.report);}catch(error){options.signal?.throwIfAborted();}
  const pool=readPoolV1(root,now());
  if(lanePorts!==undefined)try{
   const shards=new Set([...nativeImageShardFoldV1(readNativeImageShardLedgerV1(lanePorts.directory)).values()].map(record=>record.path)),homeRows=pool.filter(lane=>!shards.has(laneImagePathV1(lane.id))).map(lane=>({id:lane.id,bytes:lane.bytes??0,peakBytes:Math.max(lane.bytes??0,lanePorts.rule.roots[0]?.needBytes??0),idle:!lane.claimed&&lane.held!==true&&lane.product!==true,lastUsedMs:lane.lastUsedMs})),home=nativeStatfsSyncV1(nativeImageShardHomeLayoutV1(lanePorts.directory).mountPoint),plan=planHomeLanesV1({homeFreeBytes:Number(home.bavail)*home.bsize,needBytes:lanePorts.rule.roots[0]?.needBytes??1,lanes:homeRows});
   for(const victim of plan.evict)removeIdleLaneV1(root,victim,now(),options.report);
   if(plan.kind==="shard"||nativeImageDrainSpillsV1(readNativeImageDrainV1(lanePorts.directory)))for(const lane of homeRows)if(lane.idle&&!plan.evict.includes(lane.id))unavailable.add(lane.id);
  }catch{}
  const lanes=[...boundedPoolV1(readPoolV1(root,now())),...pool.filter(lane=>lane.held===true)],choice:PoolChoiceV1=request.fresh===true?{kind:"new"}:planPoolAcquireV1(lanes,{...place===undefined?{}:{workspace:place},crateKey:key,...request.owner===undefined?{}:{owner:poolOwnerKeyV1(request.owner)},...request.flavour===undefined?{}:{flavour:request.flavour},...request.origin===undefined?{}:{origin:request.origin},...request.share===true?{share:true}:{}},bounds,unavailable);
  if(choice.kind==="busy"){
   if(firstFull!==undefined&&!lanes.some(lane=>lane.claimed&&!lane.product&&!unavailable.has(lane.id)))throw firstFull;
   if(choice.id!==undefined){
    twinSince??=now();
    if(!reported){reported=true;noticed=now();options.report?.("poolSameCrates",{lane:choice.id,holders:laneHoldersV1(root,[choice.id],now())});}
    else if(now()-noticed>=rules.twinNoticeMilliseconds){noticed=now();options.report?.("poolSameCratesWaiting",{lane:choice.id,holders:laneHoldersV1(root,[choice.id],now()),seconds:Math.round((now()-twinSince)/1000)});}
   }else if(!reported){reported=true;options.report?.("poolBusy",{live:lanes.length,maximum:bounds.maximumLiveLanes,holders:laneHoldersV1(root,lanes.map(lane=>lane.id),now())});}
   return undefined;
  }
  const id=choice.id??"p"+randomBytes(3).toString("hex"),claim=tryClaimV1(locks,"lane-"+id);
  if(!claim)return undefined;
  let entered:ReturnType<typeof enterLaneV1>;
  try{
   if(choice.kind==="new")await admitNewLaneV1(root,id,lanePorts,now,{...options.report===undefined?{}:{report:options.report},...request.owner===undefined?{}:{requester:{owner:poolOwnerKeyV1(request.owner),...place===undefined?{}:{workspace:place},crateKey:key,...request.origin===undefined?{}:{origin:request.origin}}}});
   const image=await ensureLaneImageV1(root,id,lanePorts,options.world,request.minimumFreeBytes);
   if(choice.kind==="new"&&(image.kind==="refused"||image.kind==="failed")){
    birthSince??=now();
    const waited=now()-birthSince,parameters={lane:id,reason:image.detail??image.kind,seconds:Math.round(waited/1000)};
    if(laneBirthVerdictV1({outcome:image.kind,fresh:true,waitedMilliseconds:waited})==="fail")throw Object.assign(Error((["en","de"] as const).map(language=>laneMessageV1("poolBirthFailed",parameters,language)).join(" / ")),{code:"ENOSPC"});
    if(birthNoticed===undefined||now()-birthNoticed>=rules.twinNoticeMilliseconds){birthNoticed=now();options.report?.("poolBirthWaiting",parameters);}
    claim.release();
    return undefined;
   }
   if(image.kind==="home"&&lanePorts!==undefined&&nativeImageDrainSpillsV1(readNativeImageDrainV1(lanePorts.directory))){claim.release();unavailable.add(id);return undefined;}
   if(image.kind==="birth"||image.kind==="grown"||image.kind==="failed"||image.kind==="refused"||image.kind==="existing"&&image.detail!==undefined)sayCachingV1("cargo.lane-image-of-lane",{id:String(id),kind:String(image.kind),value:String(image.detail===undefined?"":" ("+image.detail+")")});
   await pruneLaneUnitsBeforeBuildV1(root,id,options.signal,options.report);
   if(request.minimumFreeBytes!==undefined){
    const freeBytes=availableBytes(id);
    if(freeBytes<request.minimumFreeBytes)throw Object.assign(refuseCachingV1("failed","cargo.compiler-lane-has-mib-free-and-requires",{id:String(id),floor:String(Math.floor(freeBytes/1048576)),ceil:String(Math.ceil(request.minimumFreeBytes/1048576))}),{code:"ENOSPC"});
   }
   const imageRecord=lanePorts===undefined||request.workspace===undefined?undefined:[...nativeImageShardFoldV1(readNativeImageShardLedgerV1(lanePorts.directory)).values()].find(row=>row.key===id&&row.path===laneImagePathV1(id)),learned=imageRecord===undefined?0:laneLearnedBytesV1(request.workspace!,key);
   if(imageRecord!==undefined&&learned>0)requireLaneFitV1({id,crates:request.crates,capacityBytes:imageRecord.capacityBytes,learnedBytes:learned,freeBytes:availableBytes(id),fresh:choice.kind==="new"});
   entered=enter(root,id,request.owner,request.crates,request.flavour,request.workspace,request.origin);
  }catch(error){
   claim.release();
   if(choice.kind==="new"||!(error instanceof Error)||!("code" in error)||error.code!=="ENOSPC")throw error;
   unavailable.add(id);
   firstFull??=error;
   return undefined;
  }
  if(choice.kind==="new"&&lanes.filter(lane=>lane.held!==true).length>=bounds.maximumLanes)options.report?.("overflow",{busy:lanes.filter(lane=>lane.claimed).length,total:lanes.filter(lane=>lane.held!==true).length,lane:id});
  try{const trimmed=trimPoolV1(root,bounds,now(),options.report,{requested:[id],...request.flavour===undefined?{}:{flavour:request.flavour},...options.volume===undefined?{}:{volume:options.volume}});if(trimmed.removed>0)options.report?.("trimmed",{count:readPoolV1(root,now()).length,quotaMib:Math.round(bounds.quotaBytes/1048576),removed:trimmed.removed});}catch{}
  let closed=false,recovering=false,releaseRequested=false;
  const close=()=>{if(closed)return;closed=true;try{entered.release();}finally{claim.release();}};
  const recovery:RecoveryPortV1={
   observe(){
    if(lanePorts===undefined)return undefined;
    const record=[...nativeImageShardFoldV1(readNativeImageShardLedgerV1(lanePorts.directory)).values()].find(row=>row.key===id&&row.path===laneImagePathV1(id));
    if(record===undefined)return undefined;
    try{
     const image=nativeImageShardLayoutV1(lanePorts.directory,record),backing=statSync(image.image),mount=nativeStatfsSyncV1(entered.paths.base);
     if(image.mountPoint!==entered.paths.base||statSync(image.mountPoint).dev===statSync(join(image.mountPoint,"..")).dev)return undefined;
     return {identity:JSON.stringify([record.id,record.key,record.root,record.path,backing.dev,backing.ino]),capacity:Number(mount.blocks)*mount.bsize,free:Number(mount.bavail)*mount.bsize};
    }catch{return undefined;}
   },
   async grow(minimumFreeBytes){const image=await ensureLaneImageV1(root,id,lanePorts,undefined,minimumFreeBytes);return image.kind==="grown"&&image.id===id;},
  };
  if(lanePorts!==undefined)void relocateIdleHomeLanesInBackgroundV1(root,lanePorts,{...options.world===undefined?{}:{world:options.world},check:()=>options.signal?.throwIfAborted(),report:options.relocationReport??(line=>{process.stderr.write(line+"\n");}),language:"both",queuedWorkspaces:()=>queuedWorkspaceKeysV1(Date.now(),join(dirname(lanePorts.directory),"c"))});
  return Object.freeze({paths:entered.paths,choice:choice.kind,
   async recoverStorage(minimumFreeBytes:number):Promise<boolean>{
    if(closed||recovering)throw refuseCachingV1("invalid","cargo.an-open-idle-lane-is-required-for");
    if(!Number.isSafeInteger(minimumFreeBytes)||minimumFreeBytes<=0)throw refuseCachingV1("invalid","cargo.positive-bounded-recovery-headroom-required");
    options.signal?.throwIfAborted();
    const before=recovery.observe();if(before===undefined)return false;
    const hold=tryClaimV1(locks,laneRecoveryClaimNameV1(id));if(!hold)return false;
    recovering=true;
    try{
     return await runLaneRecoveryTransitionV1({before,minimumFreeBytes,leave:()=>entered.release(),grow:()=>recovery.grow(minimumFreeBytes),observe:()=>recovery.observe(),restore:()=>{entered=enter(root,id,request.owner,request.crates,request.flavour,request.workspace,request.origin);},close,check:()=>options.signal?.throwIfAborted(),releaseRequested:()=>releaseRequested});
    }finally{hold.release();recovering=false;if(releaseRequested)close();}
   },
   release(){if(recovering){releaseRequested=true;return;}close();}
  });
  })();}finally{catalog.release();}
  if(acquired)return acquired;
  await sleepV1(poll,options.signal);poll=Math.min(rules.pollMaximumMilliseconds,Math.ceil(poll*rules.pollBackoffBasisPoints/10000));
 }
}

/** 🎓️ The bytes the builds of a crate set in a workspace grew a lane by, learned from the disk ledger of the machine (`<state>/b/c`, the declared machine state or the checkout's `.cache`): the projection of the ledger key `lane|<workspace>|<crateKey>`, 0 without history. Never raises.
 * @see ../📍️placement/🔣️.json */
export function laneLearnedBytesV1(workspace:string,crateKey:string,environment:Readonly<Record<string,string|undefined>>=process.env):number{
 try{
  const state=machineStateDirectoryV1(environment),directory=state===undefined?join(workspace,".cache","b","c"):join(state,"b","c");
  return projectedDiskBytesV1(directory,{key:["lane",workspace,crateKey].join("|"),expectedBytes:0});
 }catch{return 0;}
}

/** 🧮️ Refuses a build before it starts when its learned need cannot be held by any lane image (`EFBIG`, told in both languages with the way out) and, unless the lane is fresh and cannot be exchanged, when the lane lacks the room but another lane may hold it (`ENOSPC`, the pool then takes an emptier lane). No history never refuses.
 * @see ../📍️placement/🧪️tests/🐍️oracle/🐍️.py */
export function requireLaneFitV1(input:Readonly<{id:string;crates:readonly string[];capacityBytes:number;learnedBytes:number;freeBytes:number;fresh:boolean}>):void{
 const verdict=laneFitVerdictV1({needBytes:input.learnedBytes,freeBytes:input.freeBytes,maximumBytes:input.capacityBytes}),gib=(bytes:number)=>(bytes/1073741824).toFixed(1);
 if(verdict==="oversize")throw Object.assign(Error(lanePlacementTextV1("oversize","both",{need:gib(input.learnedBytes),crates:input.crates.join(", "),usable:gib(Math.max(0,input.capacityBytes-LANE_PLACEMENT_POLICY_V1.fit.containerOverheadBytes)),cap:gib(input.capacityBytes)})),{code:"EFBIG"});
 if(verdict==="move"&&!input.fresh)throw Object.assign(refuseCachingV1("failed","cargo.compiler-lane-has-mib-free-and-requires",{id:input.id,floor:String(Math.floor(input.freeBytes/1048576)),ceil:String(Math.ceil(input.learnedBytes/1048576))}),{code:"ENOSPC"});
}
