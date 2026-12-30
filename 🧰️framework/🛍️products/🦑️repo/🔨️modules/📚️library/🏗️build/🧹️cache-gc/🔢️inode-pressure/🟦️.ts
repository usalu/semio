import {requireNoWorkV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🛟️work/🟦️.ts";
import {lstatSync,readFileSync,realpathSync,statSync} from "node:fs";
import {nativeStatfsSyncV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {isAbsolute,resolve,sep} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import type {CacheTargetPlanV1,CacheTargetV1} from "../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {withArtifactRelativeDirectoryV1,type ArtifactRelativeDirectoryV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 🔢️ The only cache owner and maximum number of units in one inode pass. */
export const INODE_PRESSURE_V1=Object.freeze({owner:schema.owner,maximumUnits:schema.maximumUnits,maximumDepth:schema.maximumDepth,environment:schema.environment,developmentEnvironment:schema.developmentEnvironment});
export type InodePressureV1=Readonly<{path:string;device:string;floor:number}>;
export type InodeBoundaryV1=(()=>void)&Readonly<{allowAbsent?():void}>;

/** 📐️ A known inode total bounds both the measurement and requested floor. */
export const inodeVolumeValidV1=(free:number,total:number|null,floor:number):boolean=>Number.isSafeInteger(free)&&free>=0&&Number.isSafeInteger(floor)&&floor>0&&(total===null||Number.isSafeInteger(total)&&total>0&&free<=total&&floor<=total);

/** 🧮️ Adds a bounded oldest-first inode-pressure selection without interpreting bytes as inodes. */
export function inodePressurePlansV1(targets:readonly CacheTargetV1[],plans:readonly CacheTargetPlanV1[],now:number):readonly CacheTargetPlanV1[]{
 return plans.map((plan,index)=>{const target=targets[index]!;if(target.id!==INODE_PRESSURE_V1.owner||target.heldBy!==undefined||target.pinned)return{...plan,removals:[]};
  const normal=plan.removals.slice(0,INODE_PRESSURE_V1.maximumUnits),seen=new Set(normal.map(row=>row.name)),extra=target.units.filter(unit=>!seen.has(unit.name)&&unit.held===undefined&&now-unit.recencyMs>=target.quietMs).sort((a,b)=>a.recencyMs-b.recencyMs||a.name.localeCompare(b.name)).slice(0,INODE_PRESSURE_V1.maximumUnits-normal.length).map(unit=>({target:target.id,name:unit.name,bytes:unit.bytes,reason:"pressure" as const}));
  const removed=[...normal,...extra],retained=target.units.reduce((sum,unit)=>sum+unit.bytes,0)-removed.reduce((sum,unit)=>sum+unit.bytes,0);
  return{...plan,removals:removed,retainedBytes:retained,overBudgetBytes:plan.budgetBytes===null?0:Math.max(0,retained-plan.budgetBytes)};
 });
}

/** ✅️ A unit may be considered only under measured inode pressure and the existing custody rules. */
export function inodePressureEligibleV1(row:Readonly<{sameDevice:boolean;free:number|null;floor:number;held:boolean;quiet:boolean;pinned:boolean;mounted:boolean}>):boolean{
 return row.sameDevice&&row.free!==null&&Number.isSafeInteger(row.free)&&row.free>=0&&Number.isSafeInteger(row.floor)&&row.floor>row.free&&!row.held&&row.quiet&&!row.pinned&&!row.mounted;
}

/** 🔒️ Accepts only a closed demand for one of the readiness probe's declared paths. */
export function parseInodePressureV1(text:string,allowed:readonly string[]):InodePressureV1{
 const row:unknown=JSON.parse(text);if(!row||typeof row!=="object"||Array.isArray(row))throw refuseBuildV1("invalid","cache-gc.invalid-inode-pressure-demand");
 const value=row as Record<string,unknown>,keys=Object.keys(value).sort();if(keys.join(",")!=="device,floor,path"||typeof value.path!=="string"||!isAbsolute(value.path)||resolve(value.path)!==value.path||!allowed.some(path=>resolve(path)===value.path)||typeof value.device!=="string"||!/^\d+$/u.test(value.device)||!Number.isSafeInteger(value.floor)||Number(value.floor)<=0)throw refuseBuildV1("invalid","cache-gc.invalid-inode-pressure-demand");
 return Object.freeze({path:value.path,device:value.device,floor:Number(value.floor)});
}

/** 💽️ Measures the exact Linux device and its free inodes; unsupported or stale targets are refused. */
export function inodePressureFactsV1(target:InodePressureV1):number|null{
 if(process.platform!=="linux")return null;try{const device=String(statSync(target.path,{bigint:true}).dev),facts=nativeStatfsSyncV1(target.path,{bigint:true});if(facts.files<=0n)return null;const free=Number(facts.ffree),total=Number(facts.files);return device===target.device&&inodeVolumeValidV1(free,total,target.floor)?free:null;}catch{return null;}
}

/** 🧱️ Holds the observed Linux mount table and refuses nested mounts, changed devices or remounts. */
export function inodePressureBoundaryV1(target:InodePressureV1,base:string,unit:string):InodeBoundaryV1{
 if(process.platform!=="linux"||inodePressureFactsV1(target)===null)throw refuseBuildV1("failed","cache-gc.inode-volume-unavailable");
 const root=realpathSync(base),real=realpathSync(unit),info=lstatSync(unit,{bigint:true});if(!real.startsWith(root+sep)||!info.isDirectory()||String(info.dev)!==target.device)throw refuseBuildV1("invalid","cache-gc.inode-unit-device-mismatch");
 const table=readFileSync("/proc/self/mountinfo","utf8");if(!table.trim())throw refuseBuildV1("failed","cache-gc.mount-table-unavailable");
 const mounts=table.trim().split("\n").map(line=>{const fields=line.split(" ");if(fields.length<10||!fields.includes("-"))throw refuseBuildV1("invalid","cache-gc.invalid-mount-table");return fields[4]!.replace(/\\([0-7]{3})/gu,(_,code:string)=>String.fromCharCode(parseInt(code,8)));});
 if(mounts.some(path=>path===real||path.startsWith(real+sep)))throw refuseBuildV1("failed","cache-gc.inode-unit-contains-a-mount");
 let absent=false;
 const check=()=>{if(inodePressureFactsV1(target)===null||realpathSync(base)!==root||readFileSync("/proc/self/mountinfo","utf8")!==table)throw refuseBuildV1("failed","cache-gc.inode-volume-changed-during-removal");let current;try{current=lstatSync(unit,{bigint:true});}catch(error){if(absent&&(error as NodeJS.ErrnoException).code==="ENOENT")return;throw error;}if(realpathSync(unit)!==real||current.dev!==info.dev||current.ino!==info.ino)throw refuseBuildV1("failed","cache-gc.inode-volume-changed-during-removal");};
 return Object.assign(check,{allowAbsent:()=>{absent=true;}});
}

/** 🧹️ Removes one bounded same-device unit through the original descriptor-owned parent and entries. */
export async function removeInodePressureUnitV1(input:Readonly<{unit:string;device:string;boundary:InodeBoundaryV1;signal:AbortSignal;maximumEntries:number;progress():Promise<void>}>):Promise<void>{
 requireNoWorkV1(input.unit);
 if(!Number.isSafeInteger(input.maximumEntries)||input.maximumEntries<1)throw refuseBuildV1("invalid","cache-gc.bounded-inode-entry-limit-required");
 const {dirname,basename}=await import("node:path"),parent=dirname(input.unit),name=basename(input.unit);let count=0;
 const check=()=>{input.signal.throwIfAborted();input.boundary();};
 const walk=async(directory:ArtifactRelativeDirectoryV1,depth:number):Promise<void>=>{
  if(depth>INODE_PRESSURE_V1.maximumDepth)throw refuseBuildV1("invalid","cache-gc.inode-unit-depth-exceeded");
  check();if(String(directory.stat().dev)!==input.device)throw refuseBuildV1("invalid","cache-gc.inode-entry-device-mismatch");
  for(const name of await directory.names()){
   check();if(++count>input.maximumEntries)throw refuseBuildV1("invalid","cache-gc.inode-unit-entry-limit-exceeded");await input.progress();check();
   const entry=await directory.entry(name);if(!entry||String(entry.dev)!==input.device)throw refuseBuildV1("failed","cache-gc.inode-entry-changed-or-crossed-device");
   if(entry.kind==="directory")await directory.withDirectory(name,child=>walk(child,depth+1));
   const current=await directory.entry(name);if(!current||current.dev!==entry.dev||current.ino!==entry.ino||current.kind!==entry.kind)throw refuseBuildV1("failed","cache-gc.inode-entry-changed-during-removal");
   check();await directory.remove(name,current);
  }
 };
 await withArtifactRelativeDirectoryV1(parent,check,async directory=>{
  const entry=await directory.entry(name);if(!entry||entry.kind!=="directory"||String(entry.dev)!==input.device)throw refuseBuildV1("failed","cache-gc.inode-unit-changed-before-removal");
  await directory.withDirectory(name,child=>walk(child,1));
  const current=await directory.entry(name);if(!current||current.kind!=="directory"||current.dev!==entry.dev||current.ino!==entry.ino)throw refuseBuildV1("failed","cache-gc.inode-unit-changed-during-removal");
  check();input.boundary.allowAbsent?.();await directory.remove(name,current);
 });
}
