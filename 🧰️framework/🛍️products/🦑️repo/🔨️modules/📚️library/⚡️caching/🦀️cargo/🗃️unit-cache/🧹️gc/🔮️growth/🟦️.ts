import {laneGrowthRefusalKeyV1} from "./📐️physical-headroom.ts";
import {rmSync} from "node:fs";
import {resolve} from "node:path";
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";
import {incrementalDirectoriesV1,laneAffinityV1,lanePathsV1,measureLaneSizeV1,readLaneV1,recordLaneSizeV1} from "../../🧵️lane/🟦️.ts";
import type {LaneIncrementalModeV1} from "../../🧵️lane/🌱️incremental-mode/🟦️.ts";
import {laneMessageV1} from "../../🚪️launch/🟦️.ts";
import {measureVolumeV1} from "../🟦️.ts";
import {collectGarbageNativeV1} from "../🚰️single-flight/🟦️.ts";
import {headroomFloorBytesV1} from "../🏦️headroom/🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import {measureForecastV1,readForecastV1,recordForecastV1} from "./🟦️forecast.ts";
import {claimGrowthLedgerV1,growthReservationDirectoryV1,readGrowthReservationsV1,releaseGrowthReservationV1,reservedByPeersV1,writeGrowthReservationV1} from "./🟦️reservation.ts";

const rules=UNIT_CACHE_POLICY_V1.growth,GIB=1024**3,gib=(bytes:number):string=>(bytes/GIB).toFixed(1);
/** 📐️ The authored policy of the growth admission. */
export const LANE_GROWTH_POLICY_V1=rules;
/** 📋️ What the growth rule decides on: the image (`volumeBytes`, `freeBytes`, the `floorBytes` that is never promised away, the `reservedBytes` the reservations of running peers still hold), the lane (`laneBytes`, the part `laneIncrementalBytes` its incremental sessions hold, the `incremental` mode of its purpose) and what earlier runs of its crate set grew to (`settledBytes` without incremental sessions, `peakBytes` with them; `null` without evidence). */
export type LaneGrowthInputV1=Readonly<{volumeBytes:number;freeBytes:number;floorBytes:number;reservedBytes:number;laneBytes:number;laneIncrementalBytes:number;incremental:LaneIncrementalModeV1;settledBytes:number|null;peakBytes:number|null}>;
/** ⚖️ `admit` when the projected growth fits the image above its floor, else `short` by `shortfallBytes`; `dropBytes` is the incremental state of the lane that its mode does not keep. */
export type LaneGrowthPlanV1=Readonly<{verdict:"admit"|"short";growthBytes:number;dropBytes:number;shortfallBytes:number}>;

/** 🔮️ Projects the bytes the compile is about to add to its lane from the sizes earlier runs of the same crate set reached (the settled size when incremental compilation is off, the peak when it is on, plus the policy's margin on the growth still to come, the same margin for every lane whatever it holds already) and compares them with the free bytes of the image above its floor and above what the reservations of running peers still hold, counting what the dropped incremental state of the lane gives back. A crate set without evidence is admitted: nothing predicts its growth. Pure and deterministic; the Python and SQLite oracles of the tests agree with it. */
export function planLaneGrowthV1(input:LaneGrowthInputV1,margin:number=rules.marginBasisPoints):LaneGrowthPlanV1{
 const dropBytes=input.incremental==="off"?input.laneIncrementalBytes:0,held=input.laneBytes-dropBytes,expected=input.incremental==="on"?input.peakBytes:input.settledBytes;
 if(expected===null)return Object.freeze({verdict:"admit",growthBytes:0,dropBytes,shortfallBytes:0});
 const growthBytes=Math.ceil(Math.max(0,expected-held)*(10000+margin)/10000);
 if(growthBytes===0)return Object.freeze({verdict:"admit",growthBytes,dropBytes,shortfallBytes:0});
 const shortfallBytes=Math.max(0,growthBytes+input.floorBytes+input.reservedBytes-(input.freeBytes+dropBytes));
 return Object.freeze({verdict:shortfallBytes===0?"admit":"short",growthBytes,dropBytes,shortfallBytes});
}

/** 🚫️ A compile that would predictably run out of space was not started: the lane, the image and what was missing are named. */
export class LaneGrowthRefusedV1 extends Error{
 readonly code="ELANEGROWTH";
 readonly lane:string;readonly image:string;readonly shortfallBytes:number;
 constructor(message:string,lane:string,image:string,shortfallBytes:number){super(message);this.lane=lane;this.image=image;this.shortfallBytes=shortfallBytes;this.name="LaneGrowthRefusedV1";}
}

/** 🏦️ Admits the compile of a lane the caller holds: drops the incremental state its mode does not keep, projects the growth from completed cold physical-inode forecasts, and while the image cannot take it asks the single-flight collector for the shortfall (incremental sets first, then the least recently used idle lanes); a collector another process already runs is waited for (at most `reclaimWaitMilliseconds` a round) and asked again, never mistaken for a collection that found nothing; a compile that still would not fit is refused with {@link LaneGrowthRefusedV1} before it writes a byte. The admitted growth is reserved in the host-wide ledger under the ledger claim (read, decision and write are one step), so a lane that was granted cannot be starved by peers admitted after it; the reservation ends with {@link recordLaneGrowthV1}. Evidence of the lane's own size is recorded when the compile ends, see {@link recordLaneGrowthV1}. */
export async function admitLaneGrowthV1(options:Readonly<{root:string;lane:string;capacityBytes:number;ledger?:string;raw?:typeof measureVolumeV1;incremental:LaneIncrementalModeV1;language:"en"|"de";report:(line:string)=>void;measure?:typeof measureVolumeV1;collect?:typeof collectGarbageNativeV1;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;nowMs?:number;signal?:AbortSignal}>):Promise<Readonly<{growthBytes:number;dropBytes:number;reclaimedBytes:number}>>{
 const sleep=options.sleep??((milliseconds:number,signal?:AbortSignal)=>sleepUnlessAborted(milliseconds,signal).then(()=>signal?.throwIfAborted())),measure=options.measure??measureVolumeV1,collect=options.collect??collectGarbageNativeV1,paths=lanePathsV1(options.root,options.lane),record=readLaneV1(options.root,options.lane),affinity=laneAffinityV1(record?.workspace,record?.crateKey);
 let size=measureForecastV1(paths.base,options.signal);
 const forecast=affinity===undefined?undefined:readForecastV1(options.root,affinity),settled=forecast?.settled,peak=forecast?.peak;
 const ledger=options.ledger??growthReservationDirectoryV1();
 const peers=(volume:ReturnType<typeof measureVolumeV1>)=>{const base=options.raw?.(options.root,options.capacityBytes),hostBound=base!==undefined&&!volume.unmeasured&&!base.unmeasured&&volume.freeBytes<base.freeBytes,at=options.nowMs??Date.now();return{hostBound,...reservedByPeersV1({rows:readGrowthReservationsV1(ledger,at),image:resolve(options.root),lane:options.lane,hostBound,nowMs:at})};};
 const state=()=>{const volume=measure(options.root,options.capacityBytes);return{volume,floorBytes:headroomFloorBytesV1(volume.volumeBytes),reserved:peers(volume)};};
 const decide=(now:ReturnType<typeof state>)=>planLaneGrowthV1({volumeBytes:now.volume.volumeBytes,freeBytes:now.volume.freeBytes,floorBytes:now.floorBytes,reservedBytes:now.reserved.reservedBytes,laneBytes:size.bytes,laneIncrementalBytes:size.incrementalBytes,incremental:options.incremental,settledBytes:settled??null,peakBytes:peak??null});
 const commit=async():Promise<boolean>=>{
  const claim=await claimGrowthLedgerV1(ledger,milliseconds=>sleep(milliseconds,options.signal));
  if(claim===undefined)throw Error("Lane growth reservation ledger is busy / Ledger für Lane-Wachstum ist belegt");
  try{
   const now=state(),verdict=decide(now);
   if(verdict.verdict==="short"){plan=verdict;return false;}
   if(verdict.growthBytes>0)writeGrowthReservationV1(ledger,{image:options.root,lane:options.lane,bytes:verdict.growthBytes,hostBound:now.reserved.hostBound,atMs:options.nowMs??Date.now()});
   else releaseGrowthReservationV1(ledger,options.root,options.lane);
   plan=verdict;heldNow=now;return true;
  }finally{claim.release();}
 };
 let now=state(),plan=decide(now),heldNow=now;const first=plan,startFree=now.volume.freeBytes;
 if(plan.dropBytes>0){
  for(const directory of incrementalDirectoriesV1(paths.build))rmSync(directory,{recursive:true,force:true});
  size=measureForecastV1(paths.base,options.signal);now=state();plan=decide(now);
 }
 for(let round=0;;round++){
  options.signal?.throwIfAborted();
  if(plan.verdict==="admit"){if(await commit()){now=heldNow;break;}now=state();plan=decide(now);}
  if(plan.verdict!=="short"||round>=rules.reclaimRounds)break;
  for(let waited=0;;){
   let running=false;
   try{running=(await collect(options.root,options.capacityBytes,{demandBytes:plan.shortfallBytes,...options.signal===undefined?{}:{signal:options.signal}})).running;}catch(error){options.signal?.throwIfAborted();}
   if(!running||waited>=rules.reclaimWaitMilliseconds)break;
   await sleep(rules.reclaimPollMilliseconds,options.signal);waited+=rules.reclaimPollMilliseconds;
  }
  now=state();plan=decide(now);
 }
 const parameters={lane:options.lane,image:options.root,incremental:options.incremental,projectedGib:gib((options.incremental==="on"?peak:settled)??0),laneGib:gib(size.bytes),growthGib:gib(plan.growthBytes),freeGib:gib(now.volume.freeBytes),volumeGib:gib(now.volume.volumeBytes),floorGib:gib(now.floorBytes),shortfallGib:gib(plan.shortfallBytes),reservedGib:gib(now.reserved.reservedBytes),peers:now.reserved.peers,marginPercent:(rules.marginBasisPoints/100).toString()};
 if(plan.verdict==="short")throw new LaneGrowthRefusedV1(laneMessageV1(laneGrowthRefusalKeyV1(now.reserved.hostBound),parameters,options.language),options.lane,options.root,plan.shortfallBytes);
 const reclaimedBytes=Math.max(0,now.volume.freeBytes-startFree-first.dropBytes);
 if(plan.growthBytes>0)options.report(laneMessageV1("laneGrowthReserved",{...parameters,growthGib:gib(plan.growthBytes)},options.language));
 if(first.dropBytes>0||reclaimedBytes>0)options.report(laneMessageV1("laneGrowthReclaimed",{...parameters,growthGib:gib(first.growthBytes),freeGib:gib(startFree),droppedGib:gib(first.dropBytes),reclaimedGib:gib(reclaimedBytes)},options.language));
 return Object.freeze({growthBytes:plan.growthBytes,dropBytes:first.dropBytes,reclaimedBytes});
}

/** 🧾️ Records ordinary lane occupancy; only a proved completed cold build records physical-inode forecast evidence. */
export function recordLaneGrowthV1(root:string,lane:string,nowMs:number=Date.now(),completeCold=false,ledger?:string):void{releaseGrowthReservationV1(ledger??growthReservationDirectoryV1(),root,lane);const size=measureLaneSizeV1(root,lane);recordLaneSizeV1(root,lane,size.bytes,size.incrementalBytes,nowMs,size.temporariesBytes);if(completeCold){try{const record=readLaneV1(root,lane),key=laneAffinityV1(record?.workspace,record?.crateKey);if(key!==undefined)recordForecastV1(root,key,measureForecastV1(lanePathsV1(root,lane).base),true);}catch{}}}
