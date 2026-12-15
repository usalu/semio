import {lstatSync,readdirSync,readFileSync,rmdirSync} from "node:fs";
import {dirname,join} from "node:path";
import {setImmediate as yieldTurn} from "node:timers/promises";
import {parseProcessIdentityV1} from "../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {CACHE_RUNTIME_V1} from "../../../../💾️storage/🧾️ledger/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";
import {processAliveV1} from "../../🔒️lock/🟦️.ts";
import {lanePathsV1} from "../../🧵️lane/🟦️.ts";
import {compilerActiveInLaneV1} from "../🛡️compilers/🟦️.ts";
import {removeCargoGcTreeV1,type CargoGcControlV1} from "../📏️tree/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const,messages=schema.definitions.Messages.const,laneName=/^[a-z0-9]{1,12}$/u,byText=(left:string,right:string)=>left<right?-1:left>right?1:0;
/** 📐️ The authored policy of the compiler temporaries: the age after which a file goes without pressure, the age below which a file is never touched and the bound of the entries read per lane.
 * @see ./🧬️schema/🔣️.json */
export const TEMPORARIES_POLICY_V1=policy;
/** 🗑️ One scratch file below the temporaries directory of a lane. */
export type TemporaryFileV1=Readonly<{path:string;lane:string;bytes:number;lastUsedMs:number}>;
/** 🔌️ Whether a process that recorded itself as a holder is still running. */
export type TemporariesAliveV1=(holder:Readonly<{pid:number;startMs:number}>)=>boolean;
/** 🫀️ A marker of a process that entered a lane, with whether it names a running process (`undefined` when it cannot be read: such a marker holds). */
export type TemporariesHolderV1=Readonly<{name:string;pid?:number}>;
/** 🌐️ The language of a collection report; there is no default language. */
export type TemporariesLanguageV1="en"|"de";
/** 🔤️ A report message of the collector, in one language, from the schema. */
export function temporariesTextV1(key:keyof typeof messages,language:TemporariesLanguageV1,parameters:Readonly<Record<string,string|number>>={}):string{
 return messages[key][language].replace(/\{(\w+)\}/gu,(whole,name:string)=>name in parameters?String(parameters[name]):whole);
}
/** 🧮️ Plans which temporary files go, oldest first: without pressure the ones untouched for `staleMilliseconds`, under pressure every one; never one changed within `minimumAgeMilliseconds`. Pure and deterministic.
 * @see ./🧪️tests/🐍️.py */
export function planTemporariesV1(input:Readonly<{pressure:boolean;nowMs:number;files:readonly TemporaryFileV1[]}>):TemporaryFileV1[]{
 const stale=input.pressure?0:policy.staleMilliseconds;
 return input.files.filter(file=>input.nowMs-file.lastUsedMs>=policy.minimumAgeMilliseconds&&input.nowMs-file.lastUsedMs>=stale).sort((left,right)=>left.lastUsedMs-right.lastUsedMs||byText(left.path,right.path));
}
/** 🫀️ The holders recorded in a lane's live directory `directory`: a marker naming a running process (see `alive`, the process table by default) or one that cannot be read. Read-only; a missing directory has none. */
export function temporariesHoldersV1(directory:string,alive:TemporariesAliveV1=processAliveV1):TemporariesHolderV1[]{
 let names:string[];try{names=readdirSync(directory);}catch{return[];}
 const holders:TemporariesHolderV1[]=[];
 for(const name of names.sort(byText)){
  try{const holder=parseProcessIdentityV1(JSON.parse(readFileSync(join(directory,name),"utf8")));if(holder===undefined)holders.push({name});else if(alive(holder))holders.push({name,pid:holder.pid});}catch{holders.push({name});}
 }
 return holders;
}
/** 📊️ What a collection did or, in a dry run, would do. */
export type TemporariesResultV1=Readonly<{dryRun:boolean;lanes:number;files:number;removedFiles:number;freedBytes:number;held:number}>;
/** 📣️ Where the human report of a collection goes. */
export type TemporariesReportV1=Readonly<{language:TemporariesLanguageV1;write:(line:string)=>void}>;
const bytesText=(bytes:number):string=>bytes<1048576?(bytes/1024).toFixed(1)+" KiB":bytes<1073741824?(bytes/1048576).toFixed(1)+" MiB":(bytes/1073741824).toFixed(1)+" GiB";
async function scanLane(root:string,lane:string,control:CargoGcControlV1):Promise<TemporaryFileV1[]>{
 const files:TemporaryFileV1[]=[],stack=[lanePathsV1(root,lane).temporaries];let entries=0;
 while(stack.length){
  const directory=stack.pop()!;let children;
  try{children=readdirSync(directory,{withFileTypes:true});}catch{continue;}
  for(const child of children){
   if(entries>=policy.maximumEntriesPerLane)return files;
   const path=join(directory,child.name);let info;try{info=lstatSync(path);}catch{continue;}
   if(info.isDirectory())stack.push(path);
   else files.push({path,lane,bytes:Math.round((info.blocks??Math.ceil(info.size/512))*512/Math.max(1,info.nlink)),lastUsedMs:Math.floor(info.mtimeMs)});
   if(++entries%CACHE_RUNTIME_V1.checkEvery===0){await control.progress?.(entries,0,"scan",directory);await yieldTurn();control.signal?.throwIfAborted();}
  }
 }
 return files;
}
function pruneEmptyDirectories(base:string,file:string):void{
 for(let directory=dirname(file);directory.length>base.length&&directory.startsWith(base);directory=dirname(directory))try{rmdirSync(directory);}catch{return;}
}
/** 🗑️ Removes the stale compiler temporaries below the lanes of the cache root `root` (the scratch files `rustc` and the linker leave in `<lane>/<temporaries>`, which no build reads): oldest first, never a file changed within the minimum age, never in a lane a compiler is active in (`compilerActive`, the lane marker and the compiler locks by default), and stopping as soon as `satisfied()` says the need is met. Liveness and the file's time are read again right before each removal; `dryRun` only reports. Progress and cancellation are served between files.
 * @see ./🧬️schema/🔣️.json */
export async function collectTemporariesV1(root:string,options:CargoGcControlV1&Readonly<{dryRun:boolean;pressure:boolean;nowMs?:number;satisfied?:()=>boolean;compilerActive?:(lane:string)=>boolean;alive?:TemporariesAliveV1;report?:TemporariesReportV1}>):Promise<TemporariesResultV1>{
 const{report}=options,say=(key:keyof typeof messages,parameters:Readonly<Record<string,string|number>>)=>report?.write(temporariesTextV1(key,report.language,parameters));
 const active=options.compilerActive??((lane:string)=>compilerActiveInLaneV1(dirname(root),lane)||temporariesHoldersV1(lanePathsV1(root,lane).live,options.alive).length>0);
 const base=join(root,UNIT_CACHE_POLICY_V1.layout.lanes);let names:string[];try{names=readdirSync(base);}catch{names=[];}
 const lanes=names.filter(name=>laneName.test(name)).sort(byText),nowMs=options.nowMs??Date.now(),eligible:TemporaryFileV1[]=[],heldLanes=new Set<string>();
 say("scan",{root});options.signal?.throwIfAborted();
 let total=0;
 for(const lane of lanes){
  options.signal?.throwIfAborted();
  const files=await scanLane(root,lane,options);total+=files.length;
  if(files.length===0)continue;
  if(active(lane)){heldLanes.add(lane);say("held",{lane});continue;}
  eligible.push(...files);
 }
 const planned=planTemporariesV1({pressure:options.pressure,nowMs,files:eligible}),perLane=new Map<string,{count:number;bytes:number}>();
 let removedFiles=0,freedBytes=0,done=0;
 for(const file of planned){
  options.signal?.throwIfAborted();
  if(options.dryRun!==true&&options.satisfied?.()===true)break;
  if(options.dryRun!==true){
   if(active(file.lane)){heldLanes.add(file.lane);continue;}
   let info;try{info=lstatSync(file.path);}catch{continue;}
   if(Math.floor(info.mtimeMs)!==file.lastUsedMs||nowMs-Math.floor(info.mtimeMs)<policy.minimumAgeMilliseconds)continue;
   await removeCargoGcTreeV1(file.path,options,root);
   pruneEmptyDirectories(lanePathsV1(root,file.lane).temporaries,file.path);
  }
  removedFiles++;freedBytes+=file.bytes;
  const row=perLane.get(file.lane)??{count:0,bytes:0};perLane.set(file.lane,{count:row.count+1,bytes:row.bytes+file.bytes});
  await options.progress?.(++done,planned.length,"remove",file.path);
 }
 for(const[lane,row]of[...perLane].sort((left,right)=>byText(left[0],right[0])))say(options.dryRun?"would":"removed",{lane,count:row.count,bytes:bytesText(row.bytes)});
 say(options.dryRun?"summaryPlan":"summaryApply",{count:removedFiles,total,bytes:bytesText(freedBytes),held:heldLanes.size});
 return Object.freeze({dryRun:options.dryRun,lanes:lanes.length,files:total,removedFiles,freedBytes,held:heldLanes.size});
}
