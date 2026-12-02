import {lstatSync,readdirSync,rmdirSync} from "node:fs";
import {basename,dirname,join} from "node:path";
import {tryLockSessionV1,type IncrementalLockPortV1} from "../🌱️incremental/🟦️.ts";
import {allocatedCargoBytesV1,removeCargoGcTreeV1,type CargoGcControlV1} from "../📏️tree/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const,messages=schema.definitions.Messages.const;
/** 📐️ The authored policy of the stale target directory collector.
 * @see ./🧬️schema/🔣️.json */
export const TARGET_POLICY_V1=policy;
/** 🎯️ One Cargo target directory a ticket left in the image root (`.ticket-<id>/<name>`): allocated bytes, the last time anything a build writes changed in it, and whether a running compiler holds it. */
export type StaleTargetV1=Readonly<{path:string;bytes:number;lastUsedMs:number;held:boolean}>;
/** 🗑️ One planned removal. */
export type TargetRemovalV1=Readonly<{path:string;bytes:number}>;

const byAge=(left:StaleTargetV1,right:StaleTargetV1)=>left.lastUsedMs-right.lastUsedMs||(left.path<right.path?-1:left.path>right.path?1:0);

/** 🧮️ Plans which target directories go, least recently used first: only an unheld one unused for `idleMilliseconds`, and only while `needBytes` are not freed yet. Pure and language-agnostic: the Python oracle of the tests agrees.
 * @see ./🧬️schema/🔣️.json */
export function planStaleTargetsV1(input:Readonly<{needBytes:number;nowMs:number;targets:readonly StaleTargetV1[]}>,rules:Pick<typeof policy,"idleMilliseconds">=policy):TargetRemovalV1[]{
 const out:TargetRemovalV1[]=[];let freed=0;
 for(const target of [...input.targets].sort(byAge)){
  if(freed>=input.needBytes)break;
  if(target.held||input.nowMs-target.lastUsedMs<rules.idleMilliseconds)continue;
  out.push({path:target.path,bytes:target.bytes});freed+=target.bytes;
 }
 return out;
}

const directoriesOf=(path:string):string[]=>{try{return readdirSync(path,{withFileTypes:true}).filter(entry=>entry.isDirectory()&&!entry.isSymbolicLink()).map(entry=>join(path,entry.name));}catch{return [];}};
const modified=(path:string):number=>{try{return lstatSync(path).mtimeMs;}catch{return 0;}};
const exists=(path:string):boolean=>{try{lstatSync(path);return true;}catch{return false;}};

/** 🗺️ The Cargo target directories a ticket left below the store: every directory below a `.ticket-<id>` directory that carries a Cargo marker file. Bounded directory reads only. */
export function stalePrefixedTargetsV1(store:string):string[]{
 return directoriesOf(store).filter(path=>basename(path).startsWith(policy.prefix)).flatMap(ticket=>directoriesOf(ticket).filter(target=>policy.markers.some(marker=>exists(join(target,marker))))).sort();
}

/** 🕰️ The last time a build wrote into a target directory: the newest change of the directory, of its profile directories and of the fingerprint, dependency, build-script and incremental directories and compiler lock inside them, which every build touches, without walking the tree. */
export function targetUsedAtMsV1(target:string):number{
 let latest=Math.max(modified(target),...policy.markers.map(marker=>modified(join(target,marker))));
 for(const profile of directoriesOf(target)){
  latest=Math.max(latest,modified(profile),modified(join(profile,policy.lockNames[0]!)));
  for(const name of policy.recencyDirectories)latest=Math.max(latest,modified(join(profile,name)));
 }
 return Math.floor(latest);
}

/** 🔐️ Takes, without waiting, the compiler's own locks of every profile directory of a target (`policy.lockNames`: Cargo's `.cargo-lock` and its build-directory lock): `held` while a running compiler holds one, otherwise the locks this process holds until `release`, so a build that starts meanwhile waits and the check is the exclusion of the removal that follows. */
export function holdTargetV1(target:string,lock:IncrementalLockPortV1):"held"|Readonly<{release():void}>{
 const taken:Array<Readonly<{release():void}>>=[];
 for(const profile of [target,...directoriesOf(target)])for(const name of policy.lockNames){
  const probe=lock(join(profile,name));
  if(probe==="held"){for(const row of taken.reverse())row.release();return "held";}
  if(typeof probe==="object")taken.push(probe);
 }
 return {release:()=>{for(const row of [...taken].reverse())row.release();}};
}

/** 🔐️ Whether a running compiler holds a target directory (see `holdTargetV1`). */
export function targetHeldV1(target:string,lock:IncrementalLockPortV1):boolean{
 const taken=holdTargetV1(target,lock);
 if(taken==="held")return true;
 taken.release();return false;
}

/** 📊️ What a collection did or, in a dry run, would do. */
export type TargetResultV1=Readonly<{dryRun:boolean;total:number;removed:readonly TargetRemovalV1[];freedBytes:number;held:number;kept:number}>;
/** 💬️ One localized line with its placeholders filled. */
export function targetTextV1(key:keyof typeof messages,language:"en"|"de",variables:Readonly<Record<string,string|number>>={}):string{
 return messages[key][language].replace(/\{(\w+)\}/gu,(_,name:string)=>String(variables[name]??""));
}
const size=(bytes:number)=>bytes>=1073741824?(bytes/1073741824).toFixed(1)+" GiB":(bytes/1048576).toFixed(0)+" MiB";

/** 🧹️ Removes the target directories tickets left in the image that no build has written to for a day and no running compiler holds, least recently used first, until `needBytes` are freed: they are rebuilt on the next use and no unit collector reaches them. A directory a build touches between measuring and removing stays. @see ../🧱️units/🟦️.ts */
export async function collectStaleTargetsV1(store:string,options:CargoGcControlV1&Readonly<{dryRun:boolean;needBytes:()=>number;satisfied?:()=>boolean;nowMs?:number;lock?:IncrementalLockPortV1;report?:Readonly<{language:"en"|"de";write:(line:string)=>void}>}>):Promise<TargetResultV1>{
 const nowMs=options.nowMs??Date.now(),lock=options.lock??tryLockSessionV1,report=options.report,say=(key:keyof typeof messages,variables:Readonly<Record<string,string|number>>={}):void=>{if(report)report.write(targetTextV1(key,report.language,variables));};
 say("scan",{root:store});
 const targets:StaleTargetV1[]=[];
 for(const path of stalePrefixedTargetsV1(store)){
  options.signal?.throwIfAborted();
  const lastUsedMs=targetUsedAtMsV1(path),held=targetHeldV1(path,lock);
  targets.push({path,bytes:held||nowMs-lastUsedMs<policy.idleMilliseconds?0:await allocatedCargoBytesV1(path,policy.maximumEntriesPerTarget,options),lastUsedMs,held});
 }
 const plan=planStaleTargetsV1({needBytes:options.needBytes(),nowMs,targets}),removed:TargetRemovalV1[]=[],used=new Map(targets.map(target=>[target.path,target.lastUsedMs]));let held=targets.filter(target=>target.held).length;
 const hours=(path:string)=>Math.floor((nowMs-used.get(path)!)/3600000);
 for(const row of plan){
  options.signal?.throwIfAborted();
  if(options.dryRun){removed.push(row);say("would",{path:row.path,bytes:size(row.bytes),hours:hours(row.path)});continue;}
  if(options.satisfied?.())break;
  const taken=holdTargetV1(row.path,lock);
  if(taken==="held"){held++;say("held",{path:row.path});continue;}
  try{
   if(targetUsedAtMsV1(row.path)>(used.get(row.path)??0)){say("changed",{path:row.path});continue;}
   await removeCargoGcTreeV1(row.path,options);removed.push(row);say("removed",{path:row.path,bytes:size(row.bytes),hours:hours(row.path)});
  }finally{taken.release();}
  try{rmdirSync(dirname(row.path));}catch{}
 }
 const freedBytes=removed.reduce((sum,row)=>sum+row.bytes,0);
 say(options.dryRun?"summaryPlan":"summaryApply",{count:removed.length,total:targets.length,bytes:size(freedBytes),held,kept:targets.length-removed.length-held});
 return Object.freeze({dryRun:options.dryRun,total:targets.length,removed:Object.freeze(removed),freedBytes,held,kept:targets.length-removed.length-held});
}
