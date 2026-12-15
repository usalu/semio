import {lstat,readdir,rm} from "node:fs/promises";
import {join} from "node:path";
import {readFreeSpaceV1,type FreeSpaceFactsV1} from "../../../../../../../🔨️modules/🏃️process/🆓️free-space/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 💽️ The authored disk rule of tool provisioning: the declared peak of every tool, the reserve that stays free and the rule of an abandoned download area. @see ./🧬️schema/🔣️.json */
export const TOOL_DISK_POLICY_V1=schema.definitions.Policy.const;
const texts=schema.definitions.Texts.const;
const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));
const megabytes=(bytes:number):number=>Math.floor(bytes/1048576);

/** 🧮️ What a tool needs free on its volume before it is downloaded, in megabytes: its declared peak, the reserve and their sum. A pure function. */
export function toolDiskNeedV1(tool:string):Readonly<{peak:number;reserve:number;needed:number}>{
 const peak=(TOOL_DISK_POLICY_V1.peakMegabytes as Readonly<Record<string,number>>)[tool]??TOOL_DISK_POLICY_V1.defaultPeakMegabytes,reserve=TOOL_DISK_POLICY_V1.reserveMegabytes;
 return Object.freeze({peak,reserve,needed:peak+reserve});
}

/** 🚫️ The typed refusal of a volume too short for a tool: names the tool and the megabytes needed and free, in English and German, rendered by the CLI boundary as itself (class `tool-disk-short`). */
export class ToolDiskShortV1 extends Error{
 readonly texts:Readonly<{en:string;de:string}>;
 readonly tool: string;
 readonly neededMegabytes: number;
 readonly availableMegabytes: number;
 readonly path: string;
 constructor(tool:string,neededMegabytes:number,availableMegabytes:number,path:string){
  const need=toolDiskNeedV1(tool),build=(language:"en"|"de"):string=>fill(texts.short[language],{tool,needed:neededMegabytes,peak:need.peak,reserve:need.reserve,available:availableMegabytes,path});
  super(build("en")); this.tool=tool;this.neededMegabytes=neededMegabytes;this.availableMegabytes=availableMegabytes;this.path=path;this.name="ToolDiskShort";
  this.texts=Object.freeze({en:build("en"),de:build("de")});
 }
}

/** 🔎️ Refuses the setup of a tool before anything is downloaded when the volume below `path` holds fewer megabytes than the tool needs; a volume that cannot be read is told in both languages and not refused. */
export function checkToolDiskV1(tool:string,path:string,say:(line:string)=>void,read:(path:string)=>FreeSpaceFactsV1=target=>readFreeSpaceV1(target,{nearest:true})):void{
 const facts=read(path),need=toolDiskNeedV1(tool);
 if(!facts.known){for(const language of ["en","de"] as const)say(fill(texts.unreadable[language],{tool,path,reason:facts.reason}));return;}
 const available=megabytes(facts.availableBytes);
 if(available<need.needed)throw new ToolDiskShortV1(tool,need.needed,available,path);
}

/** 🔌️ What a directory walk needs: the entries of a directory with the size and the modification time of each (never following a link), and the removal of a tree. */
export type ToolTemporaryEntryV1=Readonly<{name:string;kind:"directory"|"file"|"other";bytes:number;modifiedMs:number}>;
export type ToolTemporaryPortsV1=Readonly<{list(path:string):Promise<readonly ToolTemporaryEntryV1[]>;remove(path:string):Promise<void>;now():number}>;
/** 📦️ One abandoned or running download area: where it is, how many bytes it holds and when its newest entry changed. */
export type ToolTemporaryAreaV1=Readonly<{path:string;bytes:number;newestMs:number}>;

async function areaV1(path:string,ports:ToolTemporaryPortsV1,budget:{left:number},signal:AbortSignal):Promise<Readonly<{bytes:number;newestMs:number}>>{
 let bytes=0,newestMs=0;const pending=[path];
 for(let directory=pending.pop();directory!==undefined;directory=pending.pop()){
  signal.throwIfAborted();
  for(const entry of await ports.list(directory).catch(()=>[])){
   if(budget.left--<=0)return{bytes,newestMs};
   newestMs=Math.max(newestMs,entry.modifiedMs);
   if(entry.kind==="directory")pending.push(join(directory,entry.name));else bytes+=entry.bytes;
  }
 }
 return{bytes,newestMs};
}

/** 🗂️ Finds the download areas below a tools partition: every directory whose name starts with the declared prefix, looked for breadth first down to the declared depth and entry budget, never descending into an area. */
export async function toolTemporaryAreasV1(root:string,ports:ToolTemporaryPortsV1,signal:AbortSignal):Promise<readonly ToolTemporaryAreaV1[]>{
 const rule=TOOL_DISK_POLICY_V1.temporary,budget={left:rule.maximumEntries},found:ToolTemporaryAreaV1[]=[];
 let level=[root];
 for(let depth=0;depth<rule.maximumDepth&&level.length>0;depth++){
  const next:string[]=[];
  for(const directory of level){
   signal.throwIfAborted();
   for(const entry of await ports.list(directory).catch(()=>[])){
    if(budget.left--<=0)return Object.freeze(found);
    if(entry.kind!=="directory")continue;
    const path=join(directory,entry.name);
    if(entry.name.startsWith(rule.prefix))found.push({path,...await areaV1(path,ports,budget,signal)});else next.push(path);
   }
  }
  level=next;
 }
 return Object.freeze(found);
}

/** 📏️ The bytes the download areas below a tools partition hold now: what a running provisioning has written so far, the progress of a step that prints nothing. */
export async function measureToolTemporaryV1(root:string,ports:ToolTemporaryPortsV1,signal:AbortSignal):Promise<number>{
 return(await toolTemporaryAreasV1(root,ports,signal)).reduce((sum,area)=>sum+area.bytes,0);
}

/** 🧹️ Removes the download areas whose newest entry is older than `staleSeconds`: the leftovers of a run that was killed, which a running provisioning never leaves (its own area is removed in a `finally`). Returns how many areas and megabytes were removed; a removal that fails is skipped and found again by the next sweep. */
export async function sweepToolTemporaryV1(root:string,ports:ToolTemporaryPortsV1,signal:AbortSignal,say:(line:string)=>void=()=>undefined):Promise<Readonly<{count:number;bytes:number}>>{
 const limit=ports.now()-TOOL_DISK_POLICY_V1.temporary.staleSeconds*1000;let count=0,bytes=0;
 for(const area of await toolTemporaryAreasV1(root,ports,signal)){
  signal.throwIfAborted();
  if(area.newestMs>limit)continue;
  try{await ports.remove(area.path);count++;bytes+=area.bytes;}catch{}
 }
 if(count>0)for(const language of ["en","de"] as const)say(fill(texts.swept[language],{count,megabytes:megabytes(bytes),path:root}));
 return Object.freeze({count,bytes});
}

/** 🖥️ The ports of the running machine: real directories, links never followed, trees removed with the platform's retrying remover. */
export function systemToolTemporaryPortsV1():ToolTemporaryPortsV1{
 return Object.freeze({
  list:async(path:string)=>{
   const rows:ToolTemporaryEntryV1[]=[];
   for(const entry of await readdir(path,{withFileTypes:true})){
    const stat=await lstat(join(path,entry.name)).catch(()=>undefined);
    if(stat===undefined)continue;
    rows.push({name:entry.name,kind:entry.isSymbolicLink()?"other":entry.isDirectory()?"directory":entry.isFile()?"file":"other",bytes:stat.size,modifiedMs:stat.mtimeMs});
   }
   return rows;
  },
  remove:(path:string)=>rm(path,{recursive:true,force:true,maxRetries:3,retryDelay:200}),
  now:Date.now
 });
}
