import {existsSync,statSync,appendFileSync,rmSync,mkdirSync,readdirSync,writeFileSync} from "node:fs";
import {availableParallelism,loadavg} from "node:os";
import {randomBytes} from "node:crypto";
import {join} from "node:path";
import {readHostSampleV1,currentHostProbeV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import {fleetWorkersV1,readOffloadLinkerV1,readOffloadMemoV1,readOffloadOverheadV1,readUnitCostV1,writeOffloadMemoV1,type OffloadAdmissionPortsV1} from "../🚦️admission/🟦️.ts";
import {remoteExecutionPlatformMatchesV1} from "../../🟦️.ts";
import {OFFLOAD_POLICY_V1} from "../📐️policy/🟦️.ts";

const policy=OFFLOAD_POLICY_V1.fleetFirst;
/** 🥇️ One worker as the placement reads it: its free action slots and its slot count. */
export type FleetFirstWorkerV1=Readonly<{origin:string;idleSlots:number;concurrency:number}>;
/** 🥇️ What the placement of one unit reads: the local memory (`pressure`, `spareMegabytes`, `undefined` when unknown) and cores (`loadPerCore`), the unit (`peakMegabytes`, recorded `costMilliseconds`, `inputBytes` to ship, `received`: another machine sent it here), the build (`buildUnits` started so far, `inFlight` units this machine already has on the fleet), the round trip `overheadMilliseconds` and the eligible `workers`. */
export type FleetFirstInputV1=Readonly<{pressure?:"normal"|"warn"|"critical";spareMegabytes?:number;loadPerCore?:number;peakMegabytes:number;buildUnits?:number;inFlight?:number;received?:boolean;costMilliseconds?:number;inputBytes?:number;overheadMilliseconds:number;workers:readonly FleetFirstWorkerV1[]}>;
/** 🥇️ Why the unit goes or stays: `received` (another machine sent the unit here: it never leaves again), `no-headroom` (no worker advertises an idle slot beyond the units already in flight there), `calm` (this machine has room and the build is small), `cheap` (cheaper than a round trip plus shipping its inputs), `fleet-first` (goes to `worker`, triggered by `pressure`, `spare`, `load` or `large`). */
export type FleetFirstPlacementV1=Readonly<{place:"remote"|"local";reason:"received"|"no-headroom"|"calm"|"cheap"|"fleet-first";trigger?:"pressure"|"spare"|"load"|"large";worker?:string}>;

/** 🥇️ Places one unit fleet-first: never for a received unit; remote when workers have idle slots (minus the units in flight there, so the fan-out is capped by the free slots) and this machine is pressured, short of spare memory (below `spareMegabytes` or the unit's peak with its margin), loaded (`loadPerCore`) or the build is large, unless the unit is cheap (on a contended machine: below `contendedMinimumMilliseconds`, compiling it here would only wait for memory or cores; for a large build on a calm machine: below the round trip plus the time to ship its inputs); the worker is the one with the largest idle fraction (ties: more idle slots, then origin). Pure.
 * @see ../🧪️tests/🥇️fleet-first/🟦️.ts */
export function fleetFirstPlacementV1(input:FleetFirstInputV1):FleetFirstPlacementV1{
 if(input.received===true)return{place:"local",reason:"received"};
 const open=input.workers.filter(worker=>worker.idleSlots>=1&&worker.concurrency>=worker.idleSlots);
 if(open.reduce((sum,worker)=>sum+worker.idleSlots,0)-Math.max(0,input.inFlight??0)<policy.minimumIdleSlots)return{place:"local",reason:"no-headroom"};
 const trigger=input.pressure!==undefined&&(policy.pressureLevels as readonly string[]).includes(input.pressure)?"pressure" as const:input.spareMegabytes!==undefined&&input.spareMegabytes<Math.max(policy.spareMegabytes,Math.ceil(input.peakMegabytes*policy.peakMarginBasisPoints/10000))?"spare" as const:input.loadPerCore!==undefined&&input.loadPerCore>=policy.loadPerCore?"load" as const:input.buildUnits!==undefined&&input.buildUnits>=policy.largeBuildUnits?"large" as const:undefined;
 if(trigger===undefined)return{place:"local",reason:"calm"};
 const ship=input.inputBytes===undefined?0:Math.ceil(input.inputBytes*1000/policy.shipBytesPerSecond);
 if(input.costMilliseconds!==undefined&&input.costMilliseconds<(trigger==="large"?input.overheadMilliseconds+ship:policy.contendedMinimumMilliseconds))return{place:"local",reason:"cheap"};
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

/** 📥️ Whether this unit was sent here by another machine (the executor of an offloaded action sets `receivedEnvironment`): such a unit never leaves again, so a request cannot ping-pong between machines. */
export const fleetFirstReceivedV1=(environment:Readonly<Record<string,string|undefined>>):boolean=>environment[policy.receivedEnvironment]===policy.received;

const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};
/** 🧮️ How many units this machine has on the fleet right now: the live claim files of the unit cache root (`<pid>-<nonce>`, a dead process's claim is removed on the way). Never throws, `0` when unknown. */
export function fleetFirstInFlightV1(root:string):number{
 try{
  const directory=join(root,policy.inFlightDirectory);let live=0;
  for(const name of readdirSync(directory)){
   const pid=Number(name.split("-")[0]);
   if(Number.isInteger(pid)&&pid>0&&alive(pid))live++;else rmSync(join(directory,name),{force:true});
  }
  return live;
 }catch{return 0;}
}

/** 🎫️ Claims one unit on the fleet (a file named after this process) and returns the release; the claim keeps the fan-out of this machine at the free slots of the fleet while the scheduler's own count catches up. Never throws; the release of a failed claim does nothing. */
export function beginFleetFirstUnitV1(root:string):()=>void{
 try{
  const directory=join(root,policy.inFlightDirectory);mkdirSync(directory,{recursive:true});
  const path=join(directory,`${process.pid}-${randomBytes(6).toString("hex")}`);writeFileSync(path,"");
  return()=>{try{rmSync(path,{force:true});}catch{}};
 }catch{return()=>undefined;}
}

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

/** 🥇️ The fleet-first placement of one compile unit of this machine, on any machine (a worker that builds for another machine asks the same question): reads whether the unit was received, the build's unit count, this machine's memory and load per core, the units already in flight, the scheduler's workers (not this machine, not draining, with headroom, advertising the rustc offload format and the known linker) and the unit's recorded cost and peak, and asks `fleetFirstPlacementV1`; `undefined` when the rule is off or the fleet does not answer (the unit then follows the ordinary gate). Never throws. */
export async function fleetFirstUnitV1(input:Readonly<{environment:Readonly<Record<string,string|undefined>>;root:string;crate:string;peakMegabytes:number;loadPerCore?:number;ports?:OffloadAdmissionPortsV1}>):Promise<FleetFirstPlacementV1|undefined>{
 if(!fleetFirstEnabledV1(input.environment))return undefined;
 try{
  if(fleetFirstReceivedV1(input.environment))return fleetFirstPlacementV1({received:true,peakMegabytes:input.peakMegabytes,overheadMilliseconds:0,workers:[]});
  const buildUnits=noteBuildUnitV1(input.root,(input.ports?.now??Date.now)()),fleet=await fleetWorkersV1(input.environment,input.root,input.ports);
  if(fleet===undefined)return undefined;
  const memory=await localMemoryV1(input.root,input.ports),cost=readUnitCostV1(input.root,input.crate),linker=readOffloadLinkerV1(input.root),property=OFFLOAD_POLICY_V1.property;
  const required=[{name:property.format,value:property.formatValue},...linker===undefined?[]:[{name:property.linker,value:linker}]];
  const workers=fleet.workers.filter(worker=>worker.origin!==fleet.own&&!worker.draining&&worker.headroom!==false&&remoteExecutionPlatformMatchesV1(required,worker.properties)).map(worker=>({origin:worker.origin,idleSlots:Math.max(0,Math.min(worker.concurrency,worker.concurrency-worker.running)),concurrency:worker.concurrency}));
  return fleetFirstPlacementV1({...memory===undefined?{}:memory,loadPerCore:input.loadPerCore??loadavg()[0]!/Math.max(1,availableParallelism()),peakMegabytes:input.peakMegabytes,...buildUnits===undefined?{}:{buildUnits},inFlight:fleetFirstInFlightV1(input.root),...cost===undefined?{}:{costMilliseconds:cost},overheadMilliseconds:readOffloadOverheadV1(input.root),workers});
 }catch{return undefined;}
}
