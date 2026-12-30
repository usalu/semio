import { refuseBuildV1 } from "../📖️texts/🟦️.ts";
import{appendFileSync,linkSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync,statSync,writeFileSync}from"node:fs";
import{mkdir as mkdirAsync,rename as renameAsync,rm as rmAsync,writeFile as writeFileAsync}from"node:fs/promises";
import{basename,dirname,join}from"node:path";
import{processPidExistsV1}from"../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 📐️ The authored numbers of the counter ledger: the flush interval, the age beyond which a temporary file is retired and the names of the files.
 * @see ./🧬️schema/🔣️.json */
export const COUNTER_LEDGER_POLICY_V1=schema.definitions.Policy.const;
const P=COUNTER_LEDGER_POLICY_V1,NAME=new RegExp(schema.definitions.Name.pattern,"u"),TEMPORARY=new RegExp(P.temporaryPattern,"u");

/** 🧮️ Named counts in named groups, for example `{ac:{hits:3},cas:{hits:1}}`. */
export type CounterGroupsV1=Readonly<Record<string,Readonly<Record<string,number>>>>;
/** 📒️ The ledger file (schema definition `Ledger`): the counts of every run up to the last flush. */
export type CounterLedgerDocumentV1=Readonly<{version:1;name:string;sinceMs:number;updatedMs:number;restarts:number;groups:CounterGroupsV1}>;

const whole=(value:unknown):number=>typeof value==="number"&&Number.isFinite(value)&&value>0?Math.floor(value):0;
const isCount=(value:unknown):value is number=>typeof value==="number"&&Number.isSafeInteger(value)&&value>=0;
const isRecord=(value:unknown):value is Record<string,unknown>=>typeof value==="object"&&value!==null&&!Array.isArray(value);

/** 📖️ Reads a ledger file's text into its document; `undefined` for anything that is not of the closed shape of the schema (a restarting process then counts from zero instead of failing). */
export function parseCounterLedgerV1(text:string):CounterLedgerDocumentV1|undefined{
 try{
  const value=JSON.parse(text) as unknown;
  if(!isRecord(value)||Object.keys(value).some(key=>!["version","name","sinceMs","updatedMs","restarts","groups"].includes(key)))return undefined;
  if(value.version!==1||typeof value.name!=="string"||!NAME.test(value.name)||!isCount(value.sinceMs)||!isCount(value.updatedMs)||!isCount(value.restarts)||value.restarts<1||!isRecord(value.groups))return undefined;
  const groups:Record<string,Record<string,number>>={};
  for(const [group,counts] of Object.entries(value.groups)){
   if(!NAME.test(group)||!isRecord(counts))return undefined;
   const row:Record<string,number>={};
   for(const [name,count] of Object.entries(counts)){if(!NAME.test(name)||!isCount(count))return undefined;row[name]=count;}
   groups[group]=row;
  }
  return Object.freeze({version:1,name:value.name,sinceMs:value.sinceMs,updatedMs:value.updatedMs,restarts:value.restarts,groups});
 }catch{return undefined;}
}

/** ➕️ The sum of the counts of two group sets (names of either side kept except those the schema does not allow, which would make the whole file unreadable, a count below zero or not a number counts as zero, fractions are dropped), with the names in order so equal counts give equal text. */
export function addCounterGroupsV1(base:CounterGroupsV1,run:CounterGroupsV1):CounterGroupsV1{
 const sum:Record<string,Record<string,number>>={};
 for(const group of [...new Set([...Object.keys(base),...Object.keys(run)])].filter(name=>NAME.test(name)).sort()){
  const row:Record<string,number>={};
  for(const name of [...new Set([...Object.keys(base[group]??{}),...Object.keys(run[group]??{})])].filter(name=>NAME.test(name)).sort())row[name]=whole(base[group]?.[name])+whole(run[group]?.[name]);
  sum[group]=row;
 }
 return sum;
}

/** 🧹️ Removes the temporary files `<file name>.<pid>.tmp` beside `path` that a writer that died (or whose rename failed) left behind: those of a process that is gone and those older than the age the schema bounds, never the caller's own. Returns the names removed; never throws. */
export function retireCounterTemporariesV1(path:string,now:number=Date.now(),alive:(pid:number)=>boolean=processPidExistsV1):readonly string[]{
 const removed:string[]=[],stem=basename(path),directory=dirname(path);
 try{
  for(const name of readdirSync(directory)){
   const found=TEMPORARY.exec(name);if(found===null||found[1]!==stem)continue;
   const pid=Number(found[2]);if(pid===process.pid)continue;
   try{
    const file=join(directory,name);
    if(!alive(pid)||now-statSync(file).mtimeMs>P.temporaryMaximumAgeMilliseconds){rmSync(file,{force:true});removed.push(name);}
   }catch{}
  }
 }catch{}
 return removed;
}

/** 📒️ A ledger bound to its file: `total()` is the cumulative count, `flush()` writes it. */
export interface CounterLedgerV1{
 readonly path:string;
 readonly sinceMs:number;
 readonly restarts:number;
 bind(read:()=>CounterGroupsV1):void;
 total():CounterGroupsV1;
 flush(force?:boolean):void;
 close():void;
}

/** 📒️ Opens the ledger at `path` (a missing or broken file is an empty ledger), counts the open as a restart and writes the file at once, then again at most every `flushMilliseconds` while a count changed (the timer writes with the asynchronous file calls, so a contended volume never holds the event loop of a serving process; `flush` and `close` write at once and synchronously); `bind` names where the counts of this run are read from. The cumulative count never falls below the ledger, whatever the run reports. Never throws: a file that cannot be written costs the persistence and nothing else.
 * @see ./🧪️tests/🟦️.ts */
export function openCounterLedgerV1(input:Readonly<{path:string;name:string;now?:()=>number;flushMilliseconds?:number}>):CounterLedgerV1{
 if(!NAME.test(input.name))throw refuseBuildV1("invalid","counter-ledger.counter-ledger-name-required");
 const now=input.now??Date.now;
 let previous:CounterLedgerDocumentV1|undefined;
 try{previous=parseCounterLedgerV1(readFileSync(input.path,"utf8"));}catch{}
 retireCounterTemporariesV1(input.path,now());
 const baseline:CounterGroupsV1=previous?.groups??{},sinceMs=previous?.sinceMs??now(),restarts=(previous?.restarts??0)+1;
 let read:()=>CounterGroupsV1=()=>({}),written="";
 const total=():CounterGroupsV1=>{let run:CounterGroupsV1={};try{run=read();}catch{}return addCounterGroupsV1(baseline,run);};
 const flush=(force=false):void=>{
  const groups=total(),text=JSON.stringify(groups);
  if(!force&&text===written)return;
  const temporary=input.path+"."+process.pid+".tmp",document:CounterLedgerDocumentV1={version:1,name:input.name,sinceMs,updatedMs:now(),restarts,groups};
  try{mkdirSync(dirname(input.path),{recursive:true});writeFileSync(temporary,JSON.stringify(document)+"\n");renameSync(temporary,input.path);written=text;}
  catch{try{rmSync(temporary,{force:true});}catch{}}
 };
  let writing=false;
 const flushLater=():void=>{
  if(writing)return;
  const groups=total(),text=JSON.stringify(groups);
  if(text===written)return;
  const temporary=input.path+"."+process.pid+".tmp",document:CounterLedgerDocumentV1={version:1,name:input.name,sinceMs,updatedMs:now(),restarts,groups};
  writing=true;
  void(async()=>{try{await mkdirAsync(dirname(input.path),{recursive:true});await writeFileAsync(temporary,JSON.stringify(document)+"\n");await renameAsync(temporary,input.path);written=text;}catch{try{await rmAsync(temporary,{force:true});}catch{}}finally{writing=false;}})();
 };
 const timer=setInterval(flushLater,input.flushMilliseconds??P.flushMilliseconds);timer.unref?.();
 flush(true);
 return Object.freeze({path:input.path,sinceMs,restarts,bind(source:()=>CounterGroupsV1){read=source;},total,flush,close(){clearInterval(timer);flush(true);}});
}

/** 🔢️ Counts one event of `directory`: a single byte appended to the file of the event, which POSIX makes atomic across any number of processes, so the hot path takes no lock and loses nothing; the first count also writes the `since` time. Never throws; a name that is no event name is ignored. */
export function countEventV1(directory:string|undefined,event:string,now:()=>number=Date.now):void{
 if(!directory||!NAME.test(event))return;
 try{
  try{appendFileSync(join(directory,event),"1");}catch{mkdirSync(directory,{recursive:true});appendFileSync(join(directory,event),"1");}
  try{statSync(join(directory,P.sinceFile));}catch{writeFileSync(join(directory,P.sinceFile),String(now()),{flag:"wx"});}
 }catch{}
}

const batched=new Map<string,{directory:string;event:string;count:number;now:()=>number}>();
let batchTimer:ReturnType<typeof setTimeout>|undefined;

/** 🧺️ Writes the counts that `countEventBatchedV1` still holds, one append per event and directory: what a reader sees when it looks, at the latest, `flushMilliseconds` after the events (a process that ends flushes in its exit hook). */
export function flushEventCountsV1():void{
 if(batchTimer!==undefined){clearTimeout(batchTimer);batchTimer=undefined;}
 const rows=[...batched.values()];batched.clear();
 for(const row of rows)try{
  const path=join(row.directory,row.event),text="1".repeat(row.count);
  try{appendFileSync(path,text);}catch{mkdirSync(row.directory,{recursive:true});appendFileSync(path,text);}
  try{statSync(join(row.directory,P.sinceFile));}catch{writeFileSync(join(row.directory,P.sinceFile),String(row.now()),{flag:"wx"});}
 }catch{}
}
process.once("exit",flushEventCountsV1);

/** 🔢️ Counts one event like `countEventV1` but holds the count in memory and appends it with the others of the same event after at most `flushMilliseconds`: a hot path (one count per cache hit) then costs a map update and the process one synchronous append per event and tenth of a second, not one per hit, so the event loop is not held by its own bookkeeping. Never throws; a name that is no event name is ignored. */
export function countEventBatchedV1(directory:string|undefined,event:string,now:()=>number=Date.now,flushMilliseconds:number=100):void{
 if(!directory||!NAME.test(event))return;
 const key=join(directory,event),row=batched.get(key);
 if(row!==undefined)row.count++;else batched.set(key,{directory,event,count:1,now});
 if(batchTimer===undefined){batchTimer=setTimeout(flushEventCountsV1,flushMilliseconds);batchTimer.unref?.();}
}

type FoldV1=Readonly<{names:readonly string[];generation:number;count:number;merged:Readonly<Record<string,number>>;parts:readonly string[]}>;
const sizeOf=(path:string):number|undefined=>{try{return statSync(path).size;}catch{return undefined;}};
const foldNames=(folder:string):readonly string[]=>{try{return readdirSync(folder).filter(name=>/^(?:base-\d+\.json|part-\d+-\d+)$/u.test(name)).sort();}catch{return[];}};
const readFold=(folder:string,names:readonly string[]=foldNames(folder)):FoldV1|undefined=>{
 const generation=Math.max(0,...names.filter(name=>name.startsWith("base-")).map(name=>Number(name.slice(5,-5)))),parts=names.filter(name=>name.startsWith("part-"));
 if(generation===0)return{names,generation,count:0,merged:{},parts};
 try{const base=JSON.parse(readFileSync(join(folder,`base-${generation}.json`),"utf8")) as unknown;return isRecord(base)&&base.version===1&&isCount(base.count)&&isRecord(base.merged)?{names,generation,count:base.count,merged:base.merged as Record<string,number>,parts}:undefined;}catch{return undefined;}
};

/** 🧮️ The count of one event: its file, the highest base and what every part holds beyond its merged size, read again while a fold changes the names in between. */
const eventCount=(directory:string,event:string):number=>{
 const folder=join(directory,P.foldDirectory,event);let total=0;
 for(let attempt=0;attempt<8;attempt++){
  const fold=readFold(folder);if(fold===undefined)continue;
  total=fold.count+(sizeOf(join(directory,event))??0)+fold.parts.reduce((sum,name)=>{const size=sizeOf(join(folder,name));return sum+(size===undefined?0:size-(fold.merged[name]??0));},0);
  if(foldNames(folder).join()===fold.names.join())return total;
 }
 return total;
};

/** 🗜️ Folds the files of `events` that have grown to `foldMinimumBytes` into a number, one step per call: rename the file to a part, merge the parts that have rested `foldSettledMilliseconds` into the next base (created exclusively, so of two folding processes one wins), remove a part that a base has counted in full. No event is lost while other processes append: an append that still reaches a part is what the part holds beyond its merged size. Never throws.
 * @see ./🧬️schema/🔣️.json */
export function foldEventCountsV1(directory:string,events:readonly string[],now:()=>number=Date.now,policy:Readonly<{foldMinimumBytes:number;foldSettledMilliseconds:number}>=P):void{
 for(const event of events)try{
  const live=join(directory,event),folder=join(directory,P.foldDirectory,event),fold=readFold(folder);if(fold===undefined||!NAME.test(event))continue;
  if(fold.parts.length===0&&(sizeOf(live)??0)>=policy.foldMinimumBytes){mkdirSync(folder,{recursive:true});renameSync(live,join(folder,`part-${now()}-${process.pid}`));continue;}
  const rested=fold.parts.filter(name=>fold.merged[name]!==undefined||now()-Number(name.split("-")[1])>=policy.foldSettledMilliseconds).map(name=>({name,size:sizeOf(join(folder,name))??0,merged:fold.merged[name]??0}));
  if(rested.some(part=>part.size>part.merged)){
   const base=join(folder,`base-${fold.generation+1}.json`),temporary=`${base}.${process.pid}.tmp`,sizes=Object.fromEntries(rested.map(part=>[part.name,Math.max(part.size,part.merged)]));
   try{writeFileSync(temporary,JSON.stringify({version:1,count:fold.count+rested.reduce((sum,part)=>sum+Math.max(0,part.size-part.merged),0),merged:sizes}));linkSync(temporary,base);}finally{rmSync(temporary,{force:true});}
   continue;
  }
  for(const part of rested)rmSync(join(folder,part.name),{force:true});
  for(const name of fold.names)if(name.startsWith("base-")&&name!==`base-${fold.generation}.json`)rmSync(join(folder,name),{force:true});
 }catch{}
}

const foldedAt=new Map<string,number>();

/** ⏲️ Folds like `foldEventCountsV1`, at most every `foldIntervalMilliseconds` per directory: whoever reads the counts of a directory again and again calls it before it reads, so one byte per event never fills the disk. */
export function foldEventCountsWhenDueV1(directory:string,events:readonly string[],now:()=>number=Date.now):void{
 if(now()-(foldedAt.get(directory)??-Infinity)<P.foldIntervalMilliseconds)return;
 foldedAt.set(directory,now());foldEventCountsV1(directory,events,now);
}

/** 📖️ The counts of the `events` of `directory` (the size of each file and what was folded of it; 0 when there is none) and the time of the first count in milliseconds, `undefined` before it. */
export function readEventCountsV1(directory:string,events:readonly string[]):Readonly<{counts:Readonly<Record<string,number>>;sinceMs?:number}>{
 const counts:Record<string,number>={};
 for(const event of events)counts[event]=eventCount(directory,event);
 let sinceMs:number|undefined;try{const value=Number(readFileSync(join(directory,P.sinceFile),"utf8"));if(isCount(value))sinceMs=value;}catch{}
 return Object.freeze({counts,...sinceMs===undefined?{}:{sinceMs}});
}
