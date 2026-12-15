import {readdirSync,statSync,rmdirSync} from "node:fs";
import {nativeStatfsSyncV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {basename,dirname,join,sep} from "node:path";
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";
import {laneLiveV1,laneRestartHeldV1,lanePathsV1,readLaneBuildsV1} from "../../🧵️lane/🟦️.ts";
import {tryLockSessionV1,type IncrementalLockPortV1} from "../🌱️incremental/🟦️.ts";
import {UNIT_POLICY_V1,holdProfileCompilersV1,unitKindV1,unitProfilesV1,unitUsedMsV1} from "../🧱️units/🟦️.ts";
import {allocatedCargoBytesV1,removeCargoGcTreeV1,type CargoGcControlV1} from "../📏️tree/🟦️.ts";

const policy=UNIT_CACHE_POLICY_V1.laneUnits,units=UNIT_POLICY_V1,order=(left:string,right:string)=>left<right?-1:left>right?1:0;
/** 📐️ The authored bound of the build units a lane keeps.
 * @see ../../🧬️schema/🔣️.json */
export const LANE_UNITS_POLICY_V1=policy;
/** 🪦️ One build unit directory of a lane: its crate, the kind of target it builds (`unitKindV1`) and when a build last used it. */
export type LaneUnitV1=Readonly<{path:string;crate:string;kind:string;lastUsedMs:number}>;
/** 🪦️ What the pure planner decides on: the fill of the lane's volume, when its last builds started (newest first) and its units. */
export type LaneUnitsStateV1=Readonly<{nowMs:number;capacityBytes:number;usedBytes:number;builds:readonly number[];units:readonly LaneUnitV1[]}>;
/** 🪦️ The planner's answer: why nothing is pruned, or the superseded unit paths, oldest first. */
export type LaneUnitsPlanV1=Readonly<{kind:"below"|"no-evidence"|"clean"|"plan";fillPercent:number;builds:number;superseded:readonly string[];pressure?:true}>;
/** 📉️ How full a volume is in whole percent, never above 100; a volume of unknown size counts as empty. Pure. */
export function laneFillPercentV1(usedBytes:number,capacityBytes:number):number{return capacityBytes>0?Math.min(100,Math.floor(usedBytes*100/capacityBytes)):0;}
/** 🧷️ Plans which units of a lane are superseded: below `fillPercent` or without `referenceBuilds` recorded builds nothing; otherwise a unit no build since the start of the `referenceBuilds`-th most recent build used (and nothing used within `graceMilliseconds`) for which a referenced unit of the same crate and kind exists. A unit nothing replaced is never planned. At `pressureFillPercent` the lane is near the capacity of its image: then one recorded build is evidence enough (the `min(referenceBuilds, recorded)`-th most recent counts) and every unreferenced unit is planned, replaced or not, oldest first, and the plan is marked `pressure`. Pure, deterministic and language-agnostic.
 * @see ./🧪️tests/🐍️.py */
export function planLaneUnitsV1(state:LaneUnitsStateV1,override:Partial<typeof policy>={}):LaneUnitsPlanV1{
 const rules={...policy,...override},fillPercent=laneFillPercentV1(state.usedBytes,state.capacityBytes),builds=[...state.builds].sort((left,right)=>right-left);
 if(fillPercent<rules.fillPercent)return Object.freeze({kind:"below",fillPercent,builds:builds.length,superseded:[]});
 const pressure=fillPercent>=rules.pressureFillPercent,reference=pressure?Math.min(rules.referenceBuilds,builds.length):rules.referenceBuilds;
 if(builds.length<Math.max(1,reference))return Object.freeze({kind:"no-evidence",fillPercent,builds:builds.length,superseded:[]});
 const since=builds[reference-1]!,referenced=(unit:LaneUnitV1)=>unit.lastUsedMs>=since||state.nowMs-unit.lastUsedMs<rules.graceMilliseconds,groups=new Map<string,boolean>();
 const key=(unit:LaneUnitV1)=>unit.crate+"\n"+unit.kind;
 for(const unit of state.units)if(referenced(unit))groups.set(key(unit),true);
 const superseded=state.units.filter(unit=>!referenced(unit)&&(pressure||groups.get(key(unit))===true)).sort((left,right)=>left.lastUsedMs-right.lastUsedMs||order(left.path,right.path)).map(unit=>unit.path);
 return Object.freeze({kind:superseded.length>0?"plan":"clean",fillPercent,builds:builds.length,superseded,...pressure?{pressure:true as const}:{}});
}
/** 📉️ What one pruning answered (schema `LaneUnitsPrune`). */
export type LaneUnitsPruneV1=Readonly<{kind:"below"|"no-evidence"|"held"|"clean"|"planned"|"pruned";fillPercent:number;builds?:number;units?:number;kept?:number;heldUnits?:number;freedBytes?:number}>;
const directories=(path:string):string[]=>{try{return readdirSync(path,{withFileTypes:true}).filter(entry=>entry.isDirectory()).map(entry=>join(path,entry.name));}catch{return[];}};
const isDirectory=(path:string):boolean=>{try{return statSync(path).isDirectory();}catch{return false;}};
/** 🔭️ Every build unit directory of a lane (`<profile>/build/<crate>/<hash>` with a fingerprint), read-only. */
export function measureLaneUnitsV1(store:string,base:string):LaneUnitV1[]{
 return unitProfilesV1(store).filter(profile=>profile.profileDirectory===base||profile.profileDirectory.startsWith(base+sep)).flatMap(profile=>directories(join(profile.profileDirectory,units.directory)).flatMap(crate=>directories(crate).filter(path=>isDirectory(join(path,units.marker))).map(path=>({path,crate:basename(crate),kind:unitKindV1(path),lastUsedMs:unitUsedMsV1(path)}))));
}
const volumeOf=(path:string)=>{const row=nativeStatfsSyncV1(path),size=Number(row.bsize);return {capacityBytes:Number(row.blocks)*size,usedBytes:(Number(row.blocks)-Number(row.bfree))*size};};
/** 🪓️ Removes the superseded build units of the lane `id` of the cache root `root` before a build enters it, when the volume holding the lane is at least `laneUnits.fillPercent` full (see {@link planLaneUnitsV1}). Answers typed and never throws for a lane it cannot read: a lane a build holds (its marker, or the restart hold of a pass the host killed, or a compiler holding the build-directory lock of one of its profiles, which a build that entered no lane holds as well) is `held` and untouched, and the profiles' locks stay taken while the units go, so a build that starts meanwhile waits; every unit is removed under its own compiler lock and stays when a build touched it since it was measured; `dryRun` only reports. Progress and cancellation are served between units.
 * @see ../../🧵️lane/🏊️pool/🟦️.ts */
export async function pruneLaneUnitsV1(root:string,id:string,options:CargoGcControlV1&Readonly<{dryRun?:boolean;nowMs?:number;volume?:(path:string)=>Readonly<{capacityBytes:number;usedBytes:number}>;lock?:IncrementalLockPortV1;report?:(kind:"laneUnitsPruned"|"laneUnitsReclaimed",parameters:Readonly<Record<string,string|number>>)=>void}>={}):Promise<LaneUnitsPruneV1>{
 const nowMs=options.nowMs??Date.now(),paths=lanePathsV1(root,id),lock=options.lock??tryLockSessionV1;
 let volume;try{volume=(options.volume??volumeOf)(paths.base);}catch{return Object.freeze({kind:"below",fillPercent:0});}
 const fillPercent=laneFillPercentV1(volume.usedBytes,volume.capacityBytes);
 if(laneLiveV1(paths,nowMs)||laneRestartHeldV1(root,id,nowMs))return Object.freeze({kind:"held",fillPercent});
 const holds:Array<Readonly<{release():void}>>=[],release=():void=>{for(const taken of holds.splice(0))taken.release();};
 for(const profile of unitProfilesV1(dirname(root)).filter(row=>row.profileDirectory===paths.base||row.profileDirectory.startsWith(paths.base+sep))){
  const taken=holdProfileCompilersV1(profile,lock);
  if(taken==="held"){release();return Object.freeze({kind:"held",fillPercent});}
  holds.push(taken);
 }
 try{
  const builds=readLaneBuildsV1(root,id);
  if(fillPercent<policy.fillPercent||builds.length<(fillPercent>=policy.pressureFillPercent?1:policy.referenceBuilds))return Object.freeze({kind:fillPercent<policy.fillPercent?"below":"no-evidence",fillPercent,builds:builds.length});
  const measured=measureLaneUnitsV1(dirname(root),paths.base),plan=planLaneUnitsV1({nowMs,...volume,builds,units:measured}),measure=options.volume??volumeOf,used=new Map(measured.map(unit=>[unit.path,unit.lastUsedMs]));
  if(plan.kind!=="plan")return Object.freeze({kind:"clean",fillPercent,builds:builds.length,units:0,kept:measured.length});
  let removed=0,held=0,freedBytes=0,done=0;const crates=new Set<string>();
  let reached=fillPercent;
  for(const path of plan.superseded){
   options.signal?.throwIfAborted();
   if(plan.pressure===true&&options.dryRun!==true&&reached<policy.pressureTargetPercent)break;
   const measuredBytes=await allocatedCargoBytesV1(path,units.maximumEntriesPerUnit,options),bytes=Number.isSafeInteger(measuredBytes)?measuredBytes:0;
   if(options.dryRun===true){removed++;freedBytes+=bytes;continue;}
   const taken=lock(join(path,units.lockName));
   if(taken==="held"||unitUsedMsV1(path)>(used.get(path)??0)){if(typeof taken==="object")taken.release();held++;continue;}
   try{await removeCargoGcTreeV1(path,options,root);removed++;freedBytes+=bytes;crates.add(dirname(path));}finally{if(typeof taken==="object")taken.release();}
   if(plan.pressure===true){try{const now=measure(paths.base);reached=laneFillPercentV1(now.usedBytes,now.capacityBytes);}catch{}}
   await options.progress?.(++done,plan.superseded.length,"remove",path);
  }
  for(const crate of crates)try{if(readdirSync(crate).length===0)rmdirSync(crate);}catch{}
  if(options.dryRun!==true&&removed>0)options.report?.(plan.pressure===true?"laneUnitsReclaimed":"laneUnitsPruned",{lane:id,fillPercent,units:removed,kept:measured.length-removed,builds:Math.min(policy.referenceBuilds,builds.length),freedGib:(freedBytes/1073741824).toFixed(1),...plan.pressure===true?{targetPercent:reached}:{}});
  return Object.freeze({kind:options.dryRun===true?"planned":"pruned",fillPercent,builds:builds.length,units:removed,kept:measured.length-removed,heldUnits:held,freedBytes});
 }finally{release();}
}
