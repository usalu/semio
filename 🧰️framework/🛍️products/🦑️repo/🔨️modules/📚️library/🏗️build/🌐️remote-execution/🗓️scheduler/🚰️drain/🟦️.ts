/** 🚰️ Drain marks: an operator's word on the hub that a worker gets nothing new until a stated time. The scheduler reads the file, the drain command (`./⌨️command`) is its one writer.
 * @see ./🧬️schema/🔣️.json, ./🧪️tests/🟦️.ts */
import {readFileSync,statSync} from "node:fs";
import {join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {machinePathV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import type {RemoteCacheLanguageV1} from "../../../🌐️remote-cache/⌨️command/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const SCHEDULER_DRAIN_POLICY_V1=schema.definitions.Policy.const;

/** 🚰️ One mark (`Row` of the schema). */
export type SchedulerDrainV1=Readonly<{origin:string;reason:string;setBy:string;setAtMs:number;untilMs:number}>;

/** 🗺️ The marks that hold at `nowMs`, by the worker's origin. */
export type SchedulerDrainsV1=(nowMs:number)=>ReadonlyMap<string,SchedulerDrainV1>;

/** 🧷️ The name under which a mark holds back a class of actions from every worker (`class.test-file`); `undefined` for a class no mark can name. */
export const schedulerHeldClassV1=(klass:string|undefined):string|undefined=>klass!==undefined&&(SCHEDULER_DRAIN_POLICY_V1.classes as readonly string[]).includes(klass)?SCHEDULER_DRAIN_POLICY_V1.classPrefix+klass:undefined;

/** 🏷️ The class a mark holds back, `undefined` for the mark of a machine. */
export const schedulerClassOfMarkV1=(origin:string):string|undefined=>SCHEDULER_DRAIN_POLICY_V1.classes.find(klass=>SCHEDULER_DRAIN_POLICY_V1.classPrefix+klass===origin);

/** 📁️ Where the marks of a checkout lie: beside the state of its scheduler sidecar. */
export const schedulerDrainPathV1=(root:string):string=>join(machinePathV1(root,".cache","f","sidecars"),SCHEDULER_DRAIN_POLICY_V1.file);

/** 💬️ One sentence of the drain texts. */
export function schedulerDrainTextV1(language:RemoteCacheLanguageV1,key:keyof typeof schema.texts,variables:Readonly<Record<string,string|number>>={}):string{
 return schema.texts[key][language].replace(/\{([a-z]+)\}/gu,(_,name:string)=>String(variables[name]??"?"));
}

/** 🕰️ A time as the sentences show it (UTC, to the minute). */
export const schedulerDrainTimeV1=(ms:number):string=>`${new Date(ms).toISOString().slice(0,16)}Z`;

/** 🗣️ A sentence about marks in both languages. */
export const schedulerDrainBothV1=(key:keyof typeof schema.texts,variables:Readonly<Record<string,string|number>>={}):string=>`${schedulerDrainTextV1("en",key,variables)} / ${schedulerDrainTextV1("de",key,variables)}`;

/** ⚖️ Why a document is no mark file, `undefined` when it is one: the schema and the longest time a mark may hold. */
export const schedulerDrainProblemV1=(file:unknown):string|undefined=>{
 const errors=validateJsonSchemaSubset({$ref:"#/definitions/File"},file,schema);
 if(errors.length>0)return String(errors[0]);
 const long=(file as {rows:readonly SchedulerDrainV1[]}).rows.find(row=>row.untilMs-row.setAtMs>SCHEDULER_DRAIN_POLICY_V1.maximumSeconds*1000);
 return long===undefined?undefined:`${long.origin}: longer than ${SCHEDULER_DRAIN_POLICY_V1.maximumSeconds} s`;
};

/** 📖️ The rows of the file: none when it is missing, a problem when it cannot be trusted. */
export function readSchedulerDrainsV1(path:string):Readonly<{rows:readonly SchedulerDrainV1[];problem?:string}>{
 try{
  if(statSync(path).size>SCHEDULER_DRAIN_POLICY_V1.maximumBytes)return {rows:[],problem:"too large"};
  const file=JSON.parse(readFileSync(path,"utf8")) as {rows:readonly SchedulerDrainV1[]},problem=schedulerDrainProblemV1(file);
  return problem===undefined?{rows:file.rows}:{rows:[],problem};
 }catch(error){return (error as NodeJS.ErrnoException).code==="ENOENT"?{rows:[]}:{rows:[],problem:(error as Error).message.slice(0,200)};}
}

/** 👀️ The marks as the scheduler follows them: the file is looked at again after `everyMs` and parsed only when its stamp changed; a damaged file is said once until it is good or gone again. */
export function schedulerDrainReaderV1(options:Readonly<{path:string;say:(line:string)=>void;everyMs?:number}>):SchedulerDrainsV1{
 let lookedAt=-Infinity,stamp="",rows:readonly SchedulerDrainV1[]=[],told=false;
 const every=options.everyMs??SCHEDULER_DRAIN_POLICY_V1.readEveryMilliseconds;
 return nowMs=>{
  if(nowMs-lookedAt>=every||nowMs<lookedAt){
   lookedAt=nowMs;
   let next="";try{const info=statSync(options.path);next=`${info.mtimeMs}:${info.size}:${info.ino}`;}catch{}
   if(next!==stamp){
    stamp=next;
    const read=readSchedulerDrainsV1(options.path);rows=read.rows;
    if(read.problem===undefined)told=false;
    else if(!told){told=true;options.say(schedulerDrainBothV1("damaged",{path:options.path,problem:read.problem}));}
   }
  }
  return new Map(rows.filter(row=>row.untilMs>nowMs).map(row=>[row.origin,row]));
 };
}
