import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {planLaneGrowthV1} from "../../⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/🟦️.ts";

const TEXTS=schema.definitions.Texts.const,GIB=1024**3,gib=(bytes:number):string=>(bytes/GIB).toFixed(1);
/** 🛫️ One cargo lane a task will open, with what earlier runs of its crate set grew to. */
export type PreflightLaneV1=Readonly<{lane:string;image:string;incremental:"on"|"off";laneBytes:number;laneIncrementalBytes:number;settledBytes:number|null;peakBytes:number|null}>;
/** 🛫️ What one task declares and the plan knows about it: its dependency closure (`after`, `null` when unresolved), the lanes it opens, the artifacts it reads (`present` now) and the artifacts it writes. */
export type PreflightTaskV1=Readonly<{id:string;after:readonly string[]|null;hostMegabytes:number;lanes:readonly PreflightLaneV1[];requires:readonly Readonly<{path:string;present:boolean}>[];produces:readonly string[]}>;
/** 💽️ The facts of one image; `derivedBytes` is `null` until the reclaim dry-run was asked. */
export type PreflightImageV1=Readonly<{volumeBytes:number;freeBytes:number;floorBytes:number;reservedBytes:number;idleBytes:number;derivedBytes:number|null}>;
export type PreflightInputV1=Readonly<{marginBasisPoints:number;budgetMegabytes:number|null;images:Readonly<Record<string,PreflightImageV1>>;tasks:readonly PreflightTaskV1[]}>;
export type PreflightRefusalV1=Readonly<{kind:"lane"|"artifact"|"host";task:string;lane?:string;image?:string;projectedBytes?:number;needBytes?:number;availableBytes?:number;shortfallBytes?:number;derivedBytes?:number;idleBytes?:number;path?:string;needMegabytes?:number;budgetMegabytes?:number}>;
export type PreflightVerdictV1=Readonly<{ok:boolean;tasks:number;lanes:number;artifacts:number;reclaiming:number;refusals:readonly PreflightRefusalV1[]}>;
/** 🔌️ The dry-run of the derived-area reclaim of an image: the bytes it would free for `demandBytes`; asked only when a lane is short. */
export type PreflightReclaimPortV1=(image:string,demandBytes:number,signal?:AbortSignal)=>Promise<number>;

/** 🛫️ Decides before any task starts whether the resources a plan declares can ever be met: a lane whose learned size does not fit its image even after the derived areas and every other lane are reclaimed, a produced artifact that is missing and that no earlier task of the plan produces, a task that needs more memory than the machine may hold. Only structural impossibility refuses; pure apart from the reclaim port, which is asked once per image and only when a lane is short. Cancellable through `signal`. An independent Python implementation agrees with it.
 * @see ./🧬️schema/🔣️.json */
export async function planPlanPreflightV1(input:PreflightInputV1,options:Readonly<{reclaim?:PreflightReclaimPortV1;signal?:AbortSignal}>={}):Promise<PreflightVerdictV1>{
 const producers=new Map<string,string[]>(),seen=new Set<string>(),checked:{task:string;lane:PreflightLaneV1;plan:ReturnType<typeof planLaneGrowthV1>}[]=[],derived=new Map<string,number>();
 for(const task of input.tasks)for(const path of task.produces)producers.set(path,[...producers.get(path)??[],task.id]);
 for(const task of input.tasks)for(const lane of task.lanes){
  const key=lane.image+"\0"+lane.lane,image=input.images[lane.image];
  if(seen.has(key)||image===undefined)continue;
  seen.add(key);options.signal?.throwIfAborted();
  checked.push({task:task.id,lane,plan:planLaneGrowthV1({volumeBytes:image.volumeBytes,freeBytes:image.freeBytes,floorBytes:image.floorBytes,reservedBytes:image.reservedBytes,laneBytes:lane.laneBytes,laneIncrementalBytes:lane.laneIncrementalBytes,incremental:lane.incremental,settledBytes:lane.settledBytes,peakBytes:lane.peakBytes},input.marginBasisPoints)});
 }
 for(const [name,image] of Object.entries(input.images)){
  const demand=Math.max(0,...checked.filter(row=>row.lane.image===name&&row.plan.verdict==="short").map(row=>row.plan.shortfallBytes));
  if(demand===0)continue;
  options.signal?.throwIfAborted();
  derived.set(name,image.derivedBytes??(options.reclaim===undefined?0:await options.reclaim(name,demand,options.signal)));
  options.signal?.throwIfAborted();
 }
 const refusals:PreflightRefusalV1[]=[];let artifacts=0,reclaiming=0;
 for(const task of input.tasks){
  if(input.budgetMegabytes!==null&&task.hostMegabytes>input.budgetMegabytes)refusals.push({kind:"host",task:task.id,needMegabytes:task.hostMegabytes,budgetMegabytes:input.budgetMegabytes});
  for(const need of task.requires){
   artifacts++;
   if(need.present)continue;
   const earlier=(producers.get(need.path)??[]).some(id=>id!==task.id&&(task.after===null||task.after.includes(id)));
   if(!earlier)refusals.push({kind:"artifact",task:task.id,path:need.path});
  }
  for(const row of checked.filter(candidate=>candidate.task===task.id&&candidate.plan.verdict==="short")){
   const image=input.images[row.lane.image]!,freed=derived.get(row.lane.image)??0,reclaimable=freed+image.idleBytes;
   if(row.plan.shortfallBytes<=reclaimable){reclaiming++;continue;}
   refusals.push({kind:"lane",task:task.id,lane:row.lane.lane,image:row.lane.image,projectedBytes:(row.lane.incremental==="on"?row.lane.peakBytes:row.lane.settledBytes)??0,needBytes:row.plan.growthBytes,availableBytes:Math.max(0,image.freeBytes+row.plan.dropBytes-image.floorBytes-image.reservedBytes),shortfallBytes:row.plan.shortfallBytes-reclaimable,derivedBytes:freed,idleBytes:image.idleBytes});
  }
 }
 return Object.freeze({ok:refusals.length===0,tasks:input.tasks.length,lanes:checked.length,artifacts,reclaiming,refusals:Object.freeze(refusals)});
}

const fill=(template:string,parameters:Readonly<Record<string,string|number>>):string=>template.replace(/\{(\w+)\}/gu,(_,name:string)=>String(parameters[name]??""));
/** 💬️ The operator text of a verdict in `language`: one concise summary line when it is fine, else the refusal lines, each naming the task, the resource, the need, what is available and the remedy. */
export function describePreflightV1(verdict:PreflightVerdictV1,language:"en"|"de"):readonly string[]{
 if(verdict.ok)return Object.freeze([fill(TEXTS.summary[language],{tasks:verdict.tasks,lanes:verdict.lanes,reclaiming:verdict.reclaiming,artifacts:verdict.artifacts})]);
 const lines=verdict.refusals.map(row=>row.kind==="lane"?fill(TEXTS.lane[language],{task:row.task,lane:row.lane??"",image:row.image??"",projectedGib:gib(row.projectedBytes??0),needGib:gib(row.needBytes??0),availableGib:gib(row.availableBytes??0),shortfallGib:gib(row.shortfallBytes??0),derivedGib:gib(row.derivedBytes??0),idleGib:gib(row.idleBytes??0)}):row.kind==="artifact"?fill(TEXTS.artifact[language],{task:row.task,path:row.path??""}):fill(TEXTS.host[language],{task:row.task,needMegabytes:row.needMegabytes??0,budgetMegabytes:row.budgetMegabytes??0}));
 return Object.freeze([fill(TEXTS.refused[language],{count:verdict.refusals.length}),...lines]);
}

/** 🚫️ A plan that cannot be met was refused before any task started; `verdict` names every unmet need. */
export class PlanPreflightRefusedV1 extends Error{
 readonly code="EPREFLIGHT";
 constructor(message:string,readonly verdict:PreflightVerdictV1){super(message);this.name="PlanPreflightRefusedV1";}
}
