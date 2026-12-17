import {existsSync} from "node:fs";
import {totalmem} from "node:os";
import {join,resolve} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
import {crateKeyV1,laneAffinityV1,laneIdsV1,readLaneSizeV1,readLaneV1,workspaceKeyV1} from "../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import {laneIncrementalModeV1,type LanePurposeV1} from "../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🌱️incremental-mode/🟦️.ts";
import {measurePhysicalVolumeV1} from "../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🟦️.ts";
import {headroomFloorBytesV1,createHonestMeasureV1} from "../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🏦️headroom/🟦️.ts";
import {readForecastV1} from "../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/🟦️forecast.ts";
import {derivedImageRootV1,derivedReclaimPortV1} from "../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/♻️derived/🟦️.ts";
import {growthReservationDirectoryV1,readGrowthReservationsV1,reservedByPeersV1} from "../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/🟦️reservation.ts";
import {planPreflightClosureV1,type PreflightGraphV1} from "./🟦️closure.ts";
import {describePreflightV1,planPlanPreflightV1,PlanPreflightRefusedV1,type PreflightImageV1,type PreflightInputV1,type PreflightLaneV1,type PreflightReclaimPortV1,type PreflightTaskV1,type PreflightVerdictV1} from "./🟦️.ts";

type ResourcesV1=Readonly<{lanes?:readonly Readonly<{workspace?:string;crates:readonly string[];purpose?:LanePurposeV1}>[];requires?:readonly string[];produces?:readonly string[];hostMegabytes?:number}>;
type GraphV1=PreflightGraphV1&Readonly<{projects:Readonly<Record<string,Readonly<{targets:Readonly<Record<string,Readonly<{dependsOn?:readonly unknown[];resources?:unknown}>>>}>>>}>;
/** 🔌️ Everything the gathering reads from the machine, replaceable by tests. */
export type PreflightPortsV1=Readonly<{image?:(workspace:string)=>string|null;measure?:typeof measurePhysicalVolumeV1;budgetMegabytes?:()=>Promise<number|null>;exists?:(path:string)=>boolean;nowMs?:number;reserved?:(image:string)=>number;reclaim?:(cacheRoot:string,workspace:string)=>PreflightReclaimPortV1}>;

const declared=(graph:GraphV1,id:string):ResourcesV1=>{
 const [project="",target=""]=id.split(":"),value=graph.projects[project]?.targets[target]?.resources;
 if(value===undefined)return{};
 const problems=validateJsonSchemaSubset(schema.definitions.Resources,value,schema);
 if(problems.length)throw Error("[repo preflight] "+id+": invalid resources declaration / ungültige Ressourcendeklaration: "+problems.join("; "));
 return value as ResourcesV1;
};

/** 💻️ The memory this machine may hold for builds: the host capacity policy's holdable share of its total memory, or `null` when unknown. */
export async function preflightBudgetMegabytesV1():Promise<number|null>{
 try{
  const {growthHostV1,BUILD_HOST_CAPACITY_POLICY_V1}=await import("../🌡️host-capacity/🟦️.ts"),{hostHoldableMegabytesV1}=await import("../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts");
  return Math.floor(hostHoldableMegabytesV1(growthHostV1(BUILD_HOST_CAPACITY_POLICY_V1,{origin:"local",totalMegabytes:Math.floor(totalmem()/1048576)})));
 }catch{return null;}
}

/** 🧺️ Collects what the plan declares and the ledgers already know, with no tree walk: the dependency closure of the plan, `resources` of every task, the learned lane sizes (forecast ledger), the recorded sizes of the lanes, the free bytes of the rust image (`statfs`), the reservations of running peers and the presence of required artifacts. An image that cannot be measured is left out, so it is never refused. */
export async function gatherPreflightInputV1(options:Readonly<{root:string;graph:GraphV1;tasks:readonly string[];ports?:PreflightPortsV1}>):Promise<PreflightInputV1>{
 const ports=options.ports??{},closure=planPreflightClosureV1(options.graph,options.tasks),ids=[...closure.keys()].sort((left,right)=>(closure.get(left)!.after?.length??Infinity)-(closure.get(right)!.after?.length??Infinity)||(left<right?-1:left>right?1:0));
 const image=(ports.image??derivedImageRootV1)(options.root),cacheRoot=image===null?null:join(image,"u"),measure=ports.measure??createHonestMeasureV1(measurePhysicalVolumeV1),exists=ports.exists??existsSync,now=ports.nowMs??Date.now();
 const affinities=new Set<string>(),tasks:PreflightTaskV1[]=ids.map(id=>{
  const resources=declared(options.graph,id),lanes:PreflightLaneV1[]=[];
  for(const row of resources.lanes??[]){
   if(cacheRoot===null)break;
   const affinity=laneAffinityV1(workspaceKeyV1(resolve(options.root,row.workspace??".")),crateKeyV1(row.crates))!,forecast=readForecastV1(cacheRoot,affinity),held=heldBy(cacheRoot,affinity);
   affinities.add(affinity);
   lanes.push({lane:affinity,image:cacheRoot,incremental:laneIncrementalModeV1(row.purpose),laneBytes:held.bytes,laneIncrementalBytes:held.incrementalBytes,settledBytes:forecast?.settled??null,peakBytes:forecast?.peak??null});
  }
  return {id,after:closure.get(id)!.after,hostMegabytes:resources.hostMegabytes??0,lanes,requires:(resources.requires??[]).map(path=>({path,present:exists(join(options.root,path))})),produces:resources.produces??[]};
 });
 const images:Record<string,PreflightImageV1>={};
 if(cacheRoot!==null&&tasks.some(task=>task.lanes.length>0)){
  const volume=measure(cacheRoot,0);
  if(!volume.unmeasured){
   const idleBytes=laneIdsV1(cacheRoot).reduce((sum,id)=>{const record=readLaneV1(cacheRoot,id),affinity=laneAffinityV1(record?.workspace,record?.crateKey);return affinities.has(affinity??"")?sum:sum+(readLaneSizeV1(cacheRoot,id)?.bytes??0);},0);
   images[cacheRoot]={volumeBytes:volume.volumeBytes,freeBytes:volume.freeBytes,floorBytes:headroomFloorBytesV1(volume.volumeBytes),reservedBytes:(ports.reserved??(name=>reservedByPeersV1({rows:readGrowthReservationsV1(growthReservationDirectoryV1(),now),image:name,lane:"",hostBound:false,nowMs:now}).reservedBytes))(cacheRoot),idleBytes,derivedBytes:null};
  }
 }
 return {marginBasisPoints:UNIT_CACHE_POLICY_V1.growth.marginBasisPoints,budgetMegabytes:tasks.some(task=>task.hostMegabytes>0)?await(ports.budgetMegabytes??preflightBudgetMegabytesV1)():null,images,tasks};
}

const heldBy=(cacheRoot:string,affinity:string):Readonly<{bytes:number;incrementalBytes:number}>=>{
 let best={bytes:0,incrementalBytes:0};
 for(const id of laneIdsV1(cacheRoot)){const record=readLaneV1(cacheRoot,id);if(laneAffinityV1(record?.workspace,record?.crateKey)!==affinity)continue;const size=readLaneSizeV1(cacheRoot,id);if(size!==undefined&&size.bytes>best.bytes)best={bytes:size.bytes,incrementalBytes:size.incrementalBytes};}
 return best;
};

/** 🛫️ Runs the preflight of a plan right after its tasks are known and before the first starts: gathers, decides, prints one summary line when the plan can be met (silent for a plan that declares nothing) or throws {@link PlanPreflightRefusedV1} with a bilingual refusal for every unmet need; the reclaim of derived areas is only dry-run when a lane is short. Cancellable through `signal`.
 * @see ./🧬️schema/🔣️.json */
export async function runPlanPreflightV1(options:Readonly<{root:string;graph:GraphV1;tasks:readonly string[];language:"en"|"de";write:(line:string)=>void;signal?:AbortSignal;ports?:PreflightPortsV1}>):Promise<PreflightVerdictV1>{
 options.signal?.throwIfAborted();
 const input=await gatherPreflightInputV1(options);
 options.signal?.throwIfAborted();
 const reclaimOf=options.ports?.reclaim??((cacheRoot:string,workspace:string):PreflightReclaimPortV1=>async(_image,demandBytes,signal)=>(await derivedReclaimPortV1(cacheRoot,{workspace,dryRun:true})({demandBytes,...signal===undefined?{}:{signal}})).freedBytes);
 const verdict=await planPlanPreflightV1(input,{reclaim:(name,demand,signal)=>reclaimOf(name,options.root)(name,demand,signal),...options.signal===undefined?{}:{signal:options.signal}});
 const lines=describePreflightV1(verdict,options.language);
 if(!verdict.ok)throw new PlanPreflightRefusedV1(lines.join("\n"),verdict);
 if(verdict.lanes+verdict.artifacts>0)options.write(lines[0]!);
 return verdict;
}
