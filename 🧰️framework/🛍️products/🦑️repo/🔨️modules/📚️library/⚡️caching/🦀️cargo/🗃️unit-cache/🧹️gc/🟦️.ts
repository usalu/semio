import {closeSync,openSync,readSync,readdirSync,rmSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {UNIT_CACHE_POLICY_V1} from "../🔏️key/🟦️.ts";
import {repositoryHostFloorBytesV1} from "../../../💾️storage/🔒️enforcement/📦️budget/🛡️floor/🟦️.ts";
import {pruneEntriesV1,recordEvictionV1} from "../💾️store/🟦️.ts";
import {listLanesV1,removeLaneV1} from "../🧵️lane/🟦️.ts";
import {collectIncrementalV1} from "./🌱️incremental/🟦️.ts";
import {collectNativeCargoOrZeroV1,collectNativeCargoV1,type NativeCargoRunV1} from "./🦀️native/🟦️.ts";
import {collectRelayoutLeftoversV1} from "./🧹️relayout-leftovers/🟦️.ts";
import {freeSpaceSyncV1,type FreeSpaceV1} from "../../../../../../../../🔨️modules/🏃️process/🆓️free-space/🟦️.ts";

const policy=UNIT_CACHE_POLICY_V1.gc,layout=UNIT_CACHE_POLICY_V1.layout;
/** 🧮️ One measured lane. */
export type GcLaneV1=Readonly<{id:string;bytes:number;incrementalBytes:number;temporariesBytes?:number;lastUsedMs:number;live:boolean;retained?:boolean;held?:boolean;own?:boolean}>;
/** 📥️ The measured state of one cache root: `capacityBytes` is the share basis of its parts, `volumeBytes` and `freeBytes` are the volume the root lives in, `demandBytes` is what waiting compiles still need freed whatever the water marks say (the headroom they were refused for), `hostNeedBytes` what the host volume that backs the volumes lacks to its relief mark (see `hostReliefNeedBytesV1`). */
export type GcInputV1=Readonly<{capacityBytes:number;volumeBytes:number;freeBytes:number;nowMs:number;lanes:readonly GcLaneV1[];demandBytes?:number;hostNeedBytes?:number}>;
/** 🚦️ What a command that just looked at the volume's free space does about the unit cache. */
export type GcPressureV1="enough"|"maintain"|"watch"|"launch"|"throttled"|"collect-now";
/** 📋️ What to remove, nothing else. */
export type GcPlanV1=Readonly<{removeLanes:string[];removeIncremental:string[]}>;

const newestFirst=<T extends {lastUsedMs:number}>(key:(row:T)=>string)=>(left:T,right:T)=>right.lastUsedMs-left.lastUsedMs||(key(left)<key(right)?-1:key(left)>key(right)?1:0);
const oldestFirst=<T extends {lastUsedMs:number}>(key:(row:T)=>string)=>(left:T,right:T)=>left.lastUsedMs-right.lastUsedMs||(key(left)<key(right)?-1:key(left)>key(right)?1:0);

/** 🚧️ The free bytes below which a volume of this size is collected: the share of its high-water mark, raised toward `collectAboveFreeBytes` while keeping the schema's `watchMinimumGapBytes` between the collection floor and the low-water target, so the collection starts above the gate that would refuse a command and no agent ever has to run `repo cache gc` by hand. Pure; the Python oracle of the tests agrees. */
export function gcCollectBelowFreeBytesV1(volumeBytes:number,rules:Pick<typeof policy,"highWaterShare"|"lowWaterShare"|"collectAboveFreeBytes"|"watchMinimumGapBytes">=policy):number{
 const share=volumeBytes-Math.floor(volumeBytes*rules.highWaterShare),room=volumeBytes-Math.floor(volumeBytes*rules.lowWaterShare);
 return Math.max(share,Math.min(rules.collectAboveFreeBytes,room-rules.watchMinimumGapBytes));
}

/** 🌊️ The bytes a collection must free: nothing while the volume has at least `gcCollectBelowFreeBytesV1` free, everything above the low-water mark once it is crossed. */
export function gcNeedBytesV1(volumeBytes:number,freeBytes:number,rules:Pick<typeof policy,"highWaterShare"|"lowWaterShare"|"collectAboveFreeBytes"|"watchMinimumGapBytes">=policy):number{
 const used=Math.max(0,volumeBytes-freeBytes);
 return freeBytes<gcCollectBelowFreeBytesV1(volumeBytes,rules)?Math.max(0,used-Math.floor(volumeBytes*rules.lowWaterShare)):0;
}

/** ⚖️ Pure rule: free space at or above the target (the low-water mark) needs only the periodic maintenance (at most once per maintenance interval); between the target and the floor (the high-water mark) the watching background collector is launched at most once per collector interval, so it is already alive when a running compile crosses the floor; below the floor the same collector is launched, and below what one compile must find free the command collects itself before it starts. */
export function gcPressureV1(input:Readonly<{volumeBytes:number;freeBytes:number;emergencyBytes:number;nowMs:number;lastLaunchMs:number|null}>,rules:Pick<typeof policy,"highWaterShare"|"lowWaterShare"|"collectAboveFreeBytes"|"watchMinimumGapBytes"|"collectorIntervalMilliseconds"|"maintenanceIntervalMilliseconds"|"laneMinimumFreeBytes"|"boundHeadroomBytes"|"boundTargetFreeBytes"|"boundMinimumVolumeBytes"|"boundMaximumShare">=policy):GcPressureV1{
 const age=input.lastLaunchMs===null?Infinity:input.nowMs-input.lastLaunchMs;
 const used=input.volumeBytes-input.freeBytes;
 const bound=gcBoundV1(input.volumeBytes,rules);
 if(bound!==undefined&&input.freeBytes<bound.startBytes&&input.freeBytes>=input.emergencyBytes)return age<rules.collectorIntervalMilliseconds?"throttled":"launch";
 if(used<=Math.floor(input.volumeBytes*rules.lowWaterShare))return age>=rules.maintenanceIntervalMilliseconds?"maintain":"enough";
 if(input.freeBytes>=gcCollectBelowFreeBytesV1(input.volumeBytes,rules))return age<rules.collectorIntervalMilliseconds?"throttled":"watch";
 if(input.freeBytes<input.emergencyBytes)return "collect-now";
 return age<rules.collectorIntervalMilliseconds?"throttled":"launch";
}

/** 📏️ The unit cache bound of a volume: collection starts below `startBytes` free (the lane minimum a `repo cargo` lane needs plus the headroom) and frees up to `targetBytes` free (the high watermark), both cut to `boundMaximumShare` of the volume; `undefined` for a volume below `boundMinimumVolumeBytes`, which cannot host a lane at all. Pure; the Python oracle of the tests agrees.
 * @see ./📏️bound/🧪️tests/🐍️.py */
export function gcBoundV1(volumeBytes:number,rules:Pick<typeof policy,"laneMinimumFreeBytes"|"boundHeadroomBytes"|"boundTargetFreeBytes"|"boundMinimumVolumeBytes"|"boundMaximumShare">=policy):Readonly<{startBytes:number;targetBytes:number}>|undefined{
 if(volumeBytes<rules.boundMinimumVolumeBytes)return undefined;
 const cap=Math.floor(volumeBytes*rules.boundMaximumShare),start=Math.min(rules.laneMinimumFreeBytes+rules.boundHeadroomBytes,cap);
 return Object.freeze({startBytes:start,targetBytes:Math.max(start,Math.min(rules.boundTargetFreeBytes,cap))});
}

/** 🌊️ The bytes the bound frees: nothing at or above `startBytes` free, else what lifts the volume to `targetBytes` free, so the free space never rests between the lane minimum and the point where the watching collector starts. */
export function gcBoundNeedBytesV1(volumeBytes:number,freeBytes:number,rules:Parameters<typeof gcBoundV1>[1]=policy):number{
 const bound=gcBoundV1(volumeBytes,rules);
 return bound===undefined||freeBytes>=bound.startBytes?0:bound.targetBytes-freeBytes;
}

/** 🌍️ The bytes a collection must free because the host volume under the cache is below its free-space floor (`repositoryHostFloorBytesV1`): what lifts it back to the floor, nothing at or above it. Pure; `Infinity` free bytes (unmeasured) need nothing. */
export function hostReliefNeedBytesV1(hostFreeBytes:number,hostTotalBytes:number):number{
 return Number.isFinite(hostFreeBytes)?Math.max(0,repositoryHostFloorBytesV1(hostTotalBytes)-hostFreeBytes):0;
}

/** 🧵️ The lanes a pressure may remove, in removal order: idle lanes (neither live nor held for a restart) oldest first, those not retained before the retained ones. A retained lane that lives in a volume of its own (`own`) is a victim only with `allowOwn`: pressure inside its volume frees nothing the next build does not need again at once, but a host volume under its relief mark gets the blocks of the whole volume back when the lane goes (`allowOwn` is then true). Pure; the Python oracle of the tests agrees. */
export function laneReliefOrderV1(lanes:readonly GcLaneV1[],allowOwn:boolean):GcLaneV1[]{
 const idle=[...lanes].sort(oldestFirst(row=>row.id)).filter(row=>!row.live&&!row.held);
 return[...idle.filter(row=>!row.retained),...idle.filter(row=>row.retained&&(allowOwn||row.own!==true))];
}

/** 🛑️ Whether compiler output says the volume ran out of space: the operating system's own error number, never a translated sentence alone. */
export function gcOutOfSpaceV1(text:string,patterns:readonly string[]=policy.outOfSpacePatterns):boolean{return patterns.some(pattern=>new RegExp(pattern,"u").test(text));}

/** 🧹️ Plans the bounded cleanup of one cache root. Pure and deterministic.
 * A retained lane (a product lane of an open release generation, see `laneRetainedV1`) is exempt from the idle age and the lane share and is removed only by free-space pressure, after every other idle lane. A retained lane that lives in a volume of its own (`own`) is never removed by pressure at all: its own bytes are what filled that volume, deleting them frees nothing the next build of the same lane does not need again at once (it would restart empty and fill the volume the same way), so the pressure is answered by the temporaries, incremental sets and units collected before (and by the growth of the volume when the lane is next taken).
 * Order: idle lanes; free-space pressure above the high-water mark down to the low-water mark of the volume, or the demand of waiting compiles or the need of the host volume (`hostNeedBytes`, which also makes a retained lane of its own volume a victim) when that is more (incremental directories, then lanes, then objects, oldest first); the lane, incremental and object shares of the capacity. Restart-held lanes are excluded until their hold expires. Live lanes are never touched and count against their share first. */
export function planGcV1(input:GcInputV1,override:Partial<typeof policy>={}):GcPlanV1{
 const rules={...policy,...override},cap=(share:number)=>Math.floor(input.capacityBytes*share);
 const removeLanes=new Set<string>(),removeIncremental=new Set<string>();
 const lanes=[...input.lanes].sort(oldestFirst(row=>row.id)),idle=lanes.filter(row=>!row.live&&!row.held),pressure=laneReliefOrderV1(lanes,true),whole=laneReliefOrderV1(lanes,(input.hostNeedBytes??0)>0);
 for(const lane of idle)if(!lane.retained&&input.nowMs-lane.lastUsedMs>rules.laneIdleMilliseconds)removeLanes.add(lane.id);
 const laneBytes=(lane:GcLaneV1)=>removeLanes.has(lane.id)?0:lane.bytes-(removeIncremental.has(lane.id)?lane.incrementalBytes:0);
 let need=Math.max(gcNeedBytesV1(input.volumeBytes,input.freeBytes,rules),gcBoundNeedBytesV1(input.volumeBytes,input.freeBytes,rules),input.demandBytes??0);const hostNeed=input.hostNeedBytes??0;
 const freed=()=>input.lanes.reduce((sum,lane)=>sum+lane.bytes-laneBytes(lane),0);
 if(need>0){
  for(const lane of pressure){if(freed()>=need)break;if(!removeLanes.has(lane.id)&&!removeIncremental.has(lane.id)&&lane.incrementalBytes>0)removeIncremental.add(lane.id);}
  for(const lane of whole){if(freed()>=need)break;removeLanes.add(lane.id);}
 }
 if(hostNeed>0)for(const lane of whole){if(freed()>=hostNeed)break;removeLanes.add(lane.id);}
 const keepPrefix=<T extends {lastUsedMs:number}>(rows:readonly T[],bytes:(row:T)=>number,budget:number,key:(row:T)=>string):T[]=>{
  const removed:T[]=[];let sum=0,overflow=false;
  for(const row of [...rows].sort(newestFirst(key))){sum+=bytes(row);if(overflow||sum>budget){overflow=true;removed.push(row);}}
  return removed;
 };
 const liveBytes=input.lanes.filter(row=>row.live).reduce((sum,row)=>sum+row.bytes,0);
 for(const lane of keepPrefix(idle.filter(row=>!removeLanes.has(row.id)&&!row.retained),laneBytes,Math.max(0,cap(rules.laneShare)-liveBytes),row=>row.id))removeLanes.add(lane.id);
 const liveIncremental=input.lanes.filter(row=>row.live).reduce((sum,row)=>sum+row.incrementalBytes,0);
 const candidates=idle.filter(row=>!removeLanes.has(row.id)&&!row.retained);
 for(const lane of keepPrefix(candidates,row=>removeIncremental.has(row.id)?0:row.incrementalBytes,Math.max(0,cap(rules.incrementalShare)-liveIncremental),row=>row.id))if(lane.incrementalBytes>0)removeIncremental.add(lane.id);
 return Object.freeze({removeLanes:[...removeLanes].sort(),removeIncremental:[...removeIncremental].filter(id=>!removeLanes.has(id)).sort()});
}

/** 🔬️ The size and free bytes of the volume a cache root lives in. */
export type VolumeFactsV1=Readonly<{volumeBytes:number;freeBytes:number;unmeasured?:true}>;
/** 💽️ The free bytes and capacity of the physical volume holding a path. */
export function measurePhysicalVolumeV1(path:string,capacityBytes:number,read:(path:string)=>FreeSpaceV1|undefined=freeSpaceSyncV1):VolumeFactsV1{
 const space=read(path);
 if(space?.totalBytes===undefined||!Number.isSafeInteger(space.totalBytes)||space.totalBytes<1||!Number.isSafeInteger(space.availableBytes)||space.availableBytes<0)return{volumeBytes:capacityBytes,freeBytes:capacityBytes,unmeasured:true};
 return{volumeBytes:Math.max(1,space.totalBytes),freeBytes:Math.min(space.totalBytes,space.availableBytes)};
}
/** 🔭️ The storage available to collection: the host volume that holds the cache root. */
export function measureVolumeV1(root:string,capacityBytes:number):VolumeFactsV1{return measurePhysicalVolumeV1(root,capacityBytes);}

/** 📏️ Measures a cache root on disk. `capacityBytes` is the share basis of its parts (the volume minus one compile workspace), the pressure comes from the volume itself. */
export function measureGcV1(root:string,capacityBytes:number,nowMs:number,measure:(root:string,capacityBytes:number)=>VolumeFactsV1=measureVolumeV1):GcInputV1{
 return{capacityBytes,...measure(root,capacityBytes),nowMs,lanes:listLanesV1(root,nowMs)};
}

/** 🗓️ Applies a plan. Live lanes and restart holds are rechecked at removal time. Returns what was removed. */
export function applyGcV1(root:string,plan:GcPlanV1,nowMs:number):{lanes:number;incremental:number}{
 let lanes=0,incremental=0;
 for(const id of plan.removeLanes)if(removeLaneV1(root,id,"lane",nowMs))lanes++;
 for(const id of plan.removeIncremental)if(removeLaneV1(root,id,"incremental",nowMs))incremental++;
 pruneEntriesV1(root,nowMs);pruneEvents(root);recordEvictionV1(root,{lanes,incremental});
 return{lanes,incremental};
}

/** 🔁️ Applies a plan item by item and lets the event loop run between items, so the collector's claim keeps beating and a cancellation or progress report is served during a long collection. */
export async function applyGcYieldingV1(root:string,plan:GcPlanV1,nowMs:number,options:Readonly<{signal?:AbortSignal;progress?:(done:number,total:number)=>void}>={}):Promise<{lanes:number;incremental:number}>{
 const turn=()=>new Promise<void>(done=>setImmediate(done)),total=plan.removeLanes.length+plan.removeIncremental.length;let lanes=0,incremental=0,done=0;
 const guard=():void=>options.signal?.throwIfAborted(),step=async()=>{options.progress?.(++done,total);await turn();};
 for(const id of plan.removeLanes){guard();if(removeLaneV1(root,id,"lane",nowMs))lanes++;await step();}
 for(const id of plan.removeIncremental){guard();if(removeLaneV1(root,id,"incremental",nowMs))incremental++;await step();}
 pruneEntriesV1(root,nowMs);pruneEvents(root);recordEvictionV1(root,{lanes,incremental});
 return{lanes,incremental};
}

/** 🌱️ What a collection removed: lanes, lane incremental sets, the incremental sessions of the build and target directories, the bytes the native Cargo collection freed (compiler temporaries, stale unit hashes, budget units) and the cache entries that are stale against the synchronized tree. */
export type GcAppliedV1={lanes:number;incremental:number;sessions:number;nativeBytes:number;retired?:number};

/** 🔮️ What `reclaimUnitStorageNativeV1` would free for `needBytes`, without removing, claiming or pruning anything: the same stages in the same order (the native Cargo collection, incremental sessions), each as a dry run asked for what the stages before it left over, the bytes they would free added up. An estimate, not a promise: a unit that becomes held or a session that goes live meanwhile stays.
 * @see ./🦀️native/🟦️.ts */
export async function estimateUnitStorageV1(store:string,needBytes:number,options:Readonly<{signal?:AbortSignal;workspace?:string;native?:NativeCargoRunV1}>={}):Promise<number>{
 const native=await collectNativeCargoV1(store,{dryRun:true,needBytes,signal:options.signal,run:options.native,...options.workspace===undefined?{}:{workspace:options.workspace}});
 return collectUnitStagesV1(store,needBytes,native,true,options.signal);
}

/** 🪜️ The stages of the unit storage this side owns, after `taken` bytes of the native collection: the stale aside directories of an interrupted re-layout, then the idle incremental sessions, each asked only for what is still missing of `needBytes`. Answers `taken` plus what they freed (in a dry run, would free). */
export async function collectUnitStagesV1(store:string,needBytes:number,taken:number,dryRun:boolean,signal?:AbortSignal):Promise<number>{
 const before=measureVolumeV1(store,1);
 let total=taken;const left=()=>Math.max(0,needBytes-total);
 if(left()>0)total+=(await collectRelayoutLeftoversV1(join(store,"u"),{dryRun,satisfied:()=>left()===0,signal})).freedBytes;
 if(left()>0)total+=(await collectIncrementalV1(store,{dryRun,volumeBytes:before.volumeBytes,needBytes:left,satisfied:()=>left()===0,signal})).freedBytes;
 return total;
}

/** 🧹️ Frees `needBytes` of the unit storage of `store`: the native Cargo collection (it never stops the stages behind it), the stale aside directories of an interrupted re-layout, then the idle incremental sessions, each asked only for what the stages before it left over; every stage is lock-aware and never takes what a live process or a lease holds. Answers the bytes freed.
 * @see {@link estimateUnitStorageV1} the same stages as a dry run */
export async function reclaimUnitStorageV1(store:string,needBytes:number,options:Readonly<{signal?:AbortSignal;workspace?:string;native?:NativeCargoRunV1;write?:(line:string)=>void}>={}):Promise<number>{
 const write=options.write===undefined?{}:{write:options.write};
 const native=await collectNativeCargoOrZeroV1(store,{dryRun:false,needBytes,signal:options.signal,run:options.native,...options.workspace===undefined?{}:{workspace:options.workspace},...write});
 return collectUnitStagesV1(store,needBytes,native,false,options.signal);
}

function pruneEvents(root:string):void{
 const directory=join(root,UNIT_CACHE_POLICY_V1.layout.events);let names:string[];try{names=readdirSync(directory);}catch{return;}
 for(const name of names){try{const path=join(directory,name);{const size=statSync(path).size;if(size>policy.eventLogMaximumBytes){const keep=Math.floor(policy.eventLogMaximumBytes/2),fd=openSync(path,"r"),tail=Buffer.alloc(keep);try{readSync(fd,tail,0,keep,size-keep);}finally{closeSync(fd);}const text=tail.toString("utf8"),cut=text.indexOf("\n");writeFileSync(path,cut<0?"":text.slice(cut+1));}}}catch{}}
}

/** 🪜️ Measures, plans and applies in one step. */
export function collectGarbageV1(root:string,capacityBytes:number,nowMs=Date.now()):{plan:GcPlanV1;applied:{lanes:number;incremental:number}}{
 const plan=planGcV1(measureGcV1(root,capacityBytes,nowMs));
 return{plan,applied:applyGcV1(root,plan,nowMs)};
}

/** 🗑️ Removes the whole cache root. */
export function removeCacheRootV1(root:string):void{rmSync(root,{recursive:true,force:true});}
