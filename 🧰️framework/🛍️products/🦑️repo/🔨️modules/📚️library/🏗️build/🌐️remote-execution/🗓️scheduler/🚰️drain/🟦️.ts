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

/** 🏷️ The class a held-back mark judges an action by: the one it declares (`declared`), else the one of its fleet operation; `undefined` for an action no class covers. */
export const schedulerClassOfActionV1=(platform:readonly Readonly<{name:string;value:string}>[],declared:string|undefined):string|undefined=>{const policy=SCHEDULER_DRAIN_POLICY_V1,kind=declared===undefined?platform.find(row=>row.name===policy.operationProperty)?.value:undefined,classes=policy.operations as Readonly<Record<string,string>>;return declared??(kind!==undefined&&Object.hasOwn(classes,kind)?classes[kind]:undefined);};

/** 🔢️ The kind of the fleet operation an action comes from and the class it would have but is only counted for; `undefined` for an action no fleet run sent. */
export const schedulerFleetRunOfActionV1=(platform:readonly Readonly<{name:string;value:string}>[]):Readonly<{kind:string;counted?:string}>|undefined=>{const policy=SCHEDULER_DRAIN_POLICY_V1,kind=platform.find(row=>row.name===policy.operationProperty)?.value,counted=policy.counted as Readonly<Record<string,string>>;return kind===undefined?undefined:{kind,...Object.hasOwn(counted,kind)?{counted:counted[kind]!}:{}};};

/** 🏷️ The class a mark holds back, `undefined` for the mark of a machine. */
export const schedulerClassOfMarkV1=(origin:string):string|undefined=>SCHEDULER_DRAIN_POLICY_V1.classes.find(klass=>SCHEDULER_DRAIN_POLICY_V1.classPrefix+klass===origin);

/** 🚪️ The name of a row that opens a held class on one machine (`open.typecheck.g1-m16`); it opens nothing by itself, and a scheduler that does not know it keeps the class shut everywhere. `undefined` for a class no mark can name. */
export const schedulerOpenedClassV1=(klass:string|undefined,origin:string):string|undefined=>klass!==undefined&&(SCHEDULER_DRAIN_POLICY_V1.classes as readonly string[]).includes(klass)?`${SCHEDULER_DRAIN_POLICY_V1.openPrefix}${klass}.${origin}`:undefined;

/** 🚪️ The class and the machine a row opens, `undefined` for every other row. */
export const schedulerOpeningOfMarkV1=(mark:string):Readonly<{klass:string;origin:string}>|undefined=>{for(const klass of SCHEDULER_DRAIN_POLICY_V1.classes){const start=`${SCHEDULER_DRAIN_POLICY_V1.openPrefix}${klass}.`;if(mark.startsWith(start)&&mark.length>start.length)return {klass,origin:mark.slice(start.length)};}return undefined;};

/** 🤲️ How a mark is lent open for a short time (`Lend` of the schema). */
export const SCHEDULER_DRAIN_LEND_V1=schema.definitions.Lend.const;

/** 🤲️ The name of the row that lends the mark of a machine open (`lend.g1-m17`). */
export const schedulerLendMarkV1=(origin:string):string=>SCHEDULER_DRAIN_LEND_V1.prefix+origin;

/** 🤲️ The machine whose mark a row lends open, `undefined` for every other row. */
export const schedulerLendOfMarkV1=(mark:string):string|undefined=>mark.startsWith(SCHEDULER_DRAIN_LEND_V1.prefix)&&mark.length>SCHEDULER_DRAIN_LEND_V1.prefix.length?mark.slice(SCHEDULER_DRAIN_LEND_V1.prefix.length):undefined;

/** 🤲️ Until when the mark of `origin` is lent open (`openUntilMs`), `undefined` when it holds: without a mark, without a row, with a row older than the mark or longer than a lend may be. */
export const schedulerLentUntilV1=(marks:ReadonlyMap<string,SchedulerDrainV1>,origin:string):number|undefined=>{const mark=marks.get(origin),lend=marks.get(schedulerLendMarkV1(origin));return mark===undefined||lend===undefined||lend.setAtMs<mark.setAtMs||lend.untilMs-lend.setAtMs>SCHEDULER_DRAIN_LEND_V1.maximumSeconds*1000?undefined:Math.min(lend.untilMs,mark.untilMs);};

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
