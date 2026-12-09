import {laneRestartHeldV1,laneUsedMsV1,listLanesV1,measureLaneBytesV1} from "../../🧵️lane/🟦️.ts";
import {orphanProbesV1,planOrphanLanesV1,reapOrphanLanesV1,removeIdleLaneV1} from "../../🧵️lane/🏊️pool/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";
import {laneImagePortsV1,retireIdleLaneImagesV1} from "../../🧵️lane/🏊️pool/🧩️image/🟦️.ts";
import {laneReliefOrderV1} from "../🟦️.ts";
import type {CargoGcControlV1} from "../📏️tree/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const messages=schema.definitions.Messages.const;
/** 🗑️ One planned or done removal. */
export type LaneRemovalV1=Readonly<{id:string;bytes:number}>;
/** 📊️ What a collection did or, in a dry run, would do. */
export type LaneResultV1=Readonly<{dryRun:boolean;total:number;removed:readonly LaneRemovalV1[];freedBytes:number;held:number;kept:number}>;
/** 💬️ One localized line with its placeholders filled. */
export function laneReliefTextV1(key:keyof typeof messages,language:"en"|"de",variables:Readonly<Record<string,string|number>>={}):string{
 return messages[key][language].replace(/\{(\w+)\}/gu,(_,name:string)=>String(variables[name]??""));
}
const size=(bytes:number)=>bytes>=1073741824?(bytes/1073741824).toFixed(1)+" GiB":(bytes/1048576).toFixed(0)+" MiB";

/** 🧵️ Removes the idle compiler lanes of a unit cache root oldest first (the not retained before the retained, see `laneReliefOrderV1`) until their bytes cover `needBytes`, and then retires the images of the lanes that are gone so their blocks return to the host at once. Neither a live lane, a lane held for a restart, a lane a running compiler uses (`compilerActive`) nor a lane whose custody evidence is unresolved is removed: each removal takes the lane's own claim and re-checks it (see `removeIdleLaneV1`). This is the stage of `repo cache gc` and of the automatic reclaim that reaches the lanes, which hold most of the bytes of a compiler image and which no unit, session or target collector sees. Never waits for a build.
 * @see ../🟦️.ts */
export async function collectIdleLanesV1(root:string,options:CargoGcControlV1&Readonly<{dryRun:boolean;needBytes:()=>number;nowMs?:number;compilerActive?:(lane:string)=>boolean;report?:Readonly<{language:"en"|"de";write:(line:string)=>void}>}>):Promise<LaneResultV1>{
 const nowMs=options.nowMs??Date.now(),report=options.report,say=(key:keyof typeof messages,variables:Readonly<Record<string,string|number>>={}):void=>{if(report)report.write(laneReliefTextV1(key,report.language,variables));};
 say("scan",{root});
 const hours=(lastUsedMs:number)=>Math.max(0,Math.floor((nowMs-lastUsedMs)/3600000)),removed:LaneRemovalV1[]=[],orphanIds=new Set<string>();let freed=0;
 if(options.dryRun)for(const id of planOrphanLanesV1(orphanProbesV1(root,nowMs),nowMs,UNIT_CACHE_POLICY_V1.pool.orphanGraceMilliseconds)){const bytes=measureLaneBytesV1(root,id);orphanIds.add(id);removed.push({id,bytes});freed+=bytes;say("would",{lane:id,bytes:size(bytes),hours:hours(laneUsedMsV1(root,id))});}
 else for(const row of reapOrphanLanesV1(root,nowMs).removed){orphanIds.add(row.id);removed.push(row);freed+=row.bytes;say("removed",{lane:row.id,bytes:size(row.bytes),hours:0});}
 const lanes=listLanesV1(root,nowMs).filter(lane=>!orphanIds.has(lane.id)),need=options.needBytes();let held=lanes.filter(lane=>lane.live||laneRestartHeldV1(root,lane.id,nowMs)).length;
 for(const lane of laneReliefOrderV1(lanes,true)){
  if(freed>=need)break;
  options.signal?.throwIfAborted();
  if(options.compilerActive?.(lane.id)===true){held++;say("held",{lane:lane.id});continue;}
  if(!options.dryRun&&!removeIdleLaneV1(root,lane.id,nowMs)){held++;say("held",{lane:lane.id});continue;}
  removed.push({id:lane.id,bytes:lane.bytes});freed+=lane.bytes;say(options.dryRun?"would":"removed",{lane:lane.id,bytes:size(lane.bytes),hours:hours(lane.lastUsedMs)});
 }
 if(!options.dryRun&&removed.length>0)try{await retireIdleLaneImagesV1(root,await laneImagePortsV1(root,options.signal),Date.now());}catch(error){options.signal?.throwIfAborted();}
 const kept=lanes.length-(removed.length-orphanIds.size)-held;say(options.dryRun?"summaryPlan":"summaryApply",{count:removed.length,total:lanes.length+orphanIds.size,bytes:size(freed),held,kept});
 return Object.freeze({dryRun:options.dryRun,total:lanes.length+orphanIds.size,removed:Object.freeze(removed),freedBytes:freed,held,kept});
}
