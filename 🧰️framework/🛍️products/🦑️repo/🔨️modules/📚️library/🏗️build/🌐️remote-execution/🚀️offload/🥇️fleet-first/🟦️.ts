import {existsSync,statSync,appendFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {readHostSampleV1,currentHostProbeV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import {fleetWorkersV1,readOffloadMemoV1,readOffloadOverheadV1,readUnitCostV1,writeOffloadMemoV1,type OffloadAdmissionPortsV1} from "../🚦️admission/🟦️.ts";
import {OFFLOAD_POLICY_V1} from "../📐️policy/🟦️.ts";

const policy=OFFLOAD_POLICY_V1.fleetFirst;
/** 🥇️ One worker as the placement reads it: its free action slots and its slot count. */
export type FleetFirstWorkerV1=Readonly<{origin:string;idleSlots:number;concurrency:number}>;
/** 🥇️ What the placement of one unit reads: the local memory (`pressure`, `spareMegabytes`, `undefined` when unknown), the unit (`peakMegabytes`, recorded `costMilliseconds`, `inputBytes` to ship), the build (`buildUnits` started so far), the round trip `overheadMilliseconds` and the eligible `workers`. */
export type FleetFirstInputV1=Readonly<{pressure?:"normal"|"warn"|"critical";spareMegabytes?:number;peakMegabytes:number;buildUnits?:number;costMilliseconds?:number;inputBytes?:number;overheadMilliseconds:number;workers:readonly FleetFirstWorkerV1[]}>;
/** 🥇️ Why the unit goes or stays: `no-headroom` (no worker advertises an idle slot), `calm` (this machine has room and the build is small), `cheap` (cheaper than a round trip plus shipping its inputs), `fleet-first` (goes to `worker`, triggered by `pressure`, `spare` or `large`). */
export type FleetFirstPlacementV1=Readonly<{place:"remote"|"local";reason:"no-headroom"|"calm"|"cheap"|"fleet-first";trigger?:"pressure"|"spare"|"large";worker?:string}>;

/** 🥇️ Places one unit fleet-first: remote when workers have idle slots and this machine is pressured, short of spare memory (below `spareMegabytes` or the unit's peak with its margin) or the build is large, unless the unit is cheap against the round trip plus the time to ship its inputs; the worker is the one with the largest idle fraction (ties: more idle slots, then origin). Pure.
 * @see ../🧪️tests/🥇️fleet-first/🟦️.ts */
export function fleetFirstPlacementV1(input:FleetFirstInputV1):FleetFirstPlacementV1{
 const open=input.workers.filter(worker=>worker.idleSlots>=1&&worker.concurrency>=worker.idleSlots);
 if(open.reduce((sum,worker)=>sum+worker.idleSlots,0)<policy.minimumIdleSlots)return{place:"local",reason:"no-headroom"};
 const trigger=input.pressure!==undefined&&(policy.pressureLevels as readonly string[]).includes(input.pressure)?"pressure" as const:input.spareMegabytes!==undefined&&input.spareMegabytes<Math.max(policy.spareMegabytes,Math.ceil(input.peakMegabytes*policy.peakMarginBasisPoints/10000))?"spare" as const:input.buildUnits!==undefined&&input.buildUnits>=policy.largeBuildUnits?"large" as const:undefined;
 if(trigger===undefined)return{place:"local",reason:"calm"};
 const ship=input.inputBytes===undefined?0:Math.ceil(input.inputBytes*1000/policy.shipBytesPerSecond);
 if(input.costMilliseconds!==undefined&&input.costMilliseconds<input.overheadMilliseconds+ship)return{place:"local",reason:"cheap"};
 const best=[...open].sort((left,right)=>right.idleSlots*left.concurrency-left.idleSlots*right.concurrency||right.idleSlots-left.idleSlots||(left.origin<right.origin?-1:left.origin>right.origin?1:0))[0]!;
 return{place:"remote",reason:"fleet-first",trigger,worker:best.origin};
}

const countPath=(root:string)=>join(root,"offload-build-units.count");
/** 🔢️ Counts one more unit of the running build (one byte appended to a file of the unit cache root, safe across concurrent compiler calls) and returns how many this build started; a file untouched for `buildIdleMilliseconds` belongs to an earlier build and starts again. Never throws. */
export function noteBuildUnitV1(root:string,now:number=Date.now()):number|undefined{
 try{
  const path=countPath(root);
  if(existsSync(path)&&now-statSync(path).mtimeMs>policy.buildIdleMilliseconds)rmSync(path,{force:true});
  appendFileSync(path,"x");
  return statSync(path).size;
 }catch{return undefined;}
}

/** 🥇️ Whether the rule is on: every offload mode but `never` and unless the environment says `off`. */
export const fleetFirstEnabledV1=(environment:Readonly<Record<string,string|undefined>>):boolean=>environment[policy.environment]!==policy.off;

type MemoryV1=Readonly<{atMs:number;pressure:"normal"|"warn"|"critical";spareMegabytes:number}>;
/** 🌡️ This machine's memory pressure and spare megabytes, shared by every compiler call for the admission memo window; `undefined` when the host cannot be sampled. Never throws. */
export async function localMemoryV1(root:string,ports:OffloadAdmissionPortsV1={}):Promise<Pick<MemoryV1,"pressure"|"spareMegabytes">|undefined>{
 const now=(ports.now??Date.now)(),memo=readOffloadMemoV1<MemoryV1>(root,"memory",now,OFFLOAD_POLICY_V1.limits.admissionMemoMilliseconds);
 if(memo!==undefined)return{pressure:memo.pressure,spareMegabytes:memo.spareMegabytes};
 try{
  const policy=ports.policy??(await import("../../../🌡️host-capacity/🎛️control/🟦️.ts")).BUILD_HOST_CAPACITY_POLICY_V1,host=(await readHostSampleV1(policy,ports.probe??currentHostProbeV1(ports.signal),undefined,()=>now)).host;
  writeOffloadMemoV1(root,"memory",{atMs:now,pressure:host.pressure,spareMegabytes:host.availableMegabytes});
  return{pressure:host.pressure,spareMegabytes:host.availableMegabytes};
 }catch{return undefined;}
}

/** 🥇️ The fleet-first placement of one compile unit of this machine: reads the build's unit count, this machine's memory, the scheduler's workers (not this machine, not draining) and the unit's recorded cost and peak, and asks `fleetFirstPlacementV1`; `undefined` when the rule is off or the fleet does not answer (the unit then follows the ordinary gate). Never throws. */
export async function fleetFirstUnitV1(input:Readonly<{environment:Readonly<Record<string,string|undefined>>;root:string;crate:string;peakMegabytes:number;ports?:OffloadAdmissionPortsV1}>):Promise<FleetFirstPlacementV1|undefined>{
 if(!fleetFirstEnabledV1(input.environment))return undefined;
 try{
  const buildUnits=noteBuildUnitV1(input.root,(input.ports?.now??Date.now)()),fleet=await fleetWorkersV1(input.environment,input.root,input.ports);
  if(fleet===undefined)return undefined;
  const memory=await localMemoryV1(input.root,input.ports),cost=readUnitCostV1(input.root,input.crate);
  const workers=fleet.workers.filter(worker=>worker.origin!==fleet.own&&!worker.draining).map(worker=>({origin:worker.origin,idleSlots:Math.max(0,Math.min(worker.concurrency,worker.concurrency-worker.running)),concurrency:worker.concurrency}));
  return fleetFirstPlacementV1({...memory===undefined?{}:memory,peakMegabytes:input.peakMegabytes,...buildUnits===undefined?{}:{buildUnits},...cost===undefined?{}:{costMilliseconds:cost},overheadMilliseconds:readOffloadOverheadV1(input.root),workers});
 }catch{return undefined;}
}
