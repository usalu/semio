import {spawnSync} from "node:child_process";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📐️ The declared numbers of the liveness rules: footprint cache, shrink headroom and floor, orphan grace, grace of a dead owner.
 * @see ./🧬️schema/🔣️.json */
export const HOST_LIVENESS_POLICY_V1=schema.definitions.Policy.const;
const P=HOST_LIVENESS_POLICY_V1;

/** 🪪️ What one read of the process table says about the owner a record names. */
export type OwnerIdentityV1=(typeof schema.definitions.Identity.enum)[number];
/** 🚪️ Why a row stops counting. */
export type OwnerReleaseReasonV1=(typeof schema.definitions.Reason.enum)[number];
/** ⚓️ Why a row stands. */
export type OwnerBasisV1=(typeof schema.definitions.Basis.enum)[number];
/** 🧾️ The facts of one owner: its identity read, the age of its last sign of life, the silence bound, whether it waits in a queue with a liveness of its own, and whether its boot is this boot. */
export type OwnerFactsV1=Readonly<{identity:OwnerIdentityV1;heartbeatAgeMs:number;silenceMs:number;queued:boolean;sameBoot:boolean}>;
/** ⚖️ The verdict: the row stands with its basis, or it is released with its reason. */
export type OwnerVerdictV1=Readonly<{keep:true;basis:OwnerBasisV1}>|Readonly<{keep:false;reason:OwnerReleaseReasonV1}>;

/** ⚖️ Decides whether a reservation still has a liveness owner. Order: another boot releases; a gone owner and a reused pid release at once, whatever the heartbeat says; an owner that stayed silent past the bound releases unless it waits in a queue that has its own liveness; an unrecorded start time cannot prove the owner, so it stands only while the owner speaks. Pure; every language ports it as written.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function decideOwnerV1(facts:OwnerFactsV1):OwnerVerdictV1{
 if(!facts.sameBoot)return{keep:false,reason:"stale-boot"};
 if(facts.identity==="gone")return{keep:false,reason:"owner-gone"};
 if(facts.identity==="reused")return{keep:false,reason:"pid-reused"};
 const silent=facts.heartbeatAgeMs>facts.silenceMs;
 if(silent&&!facts.queued)return{keep:false,reason:"silent"};
 return{keep:true,basis:silent?"queued":facts.identity==="unknown"?"unreadable":"fresh"};
}

/** 🔎️ The identity of the owner a record names, from the one liveness probe of the machine (`alive` already treats a reused pid as dead): no live process is gone, a live process behind a record without a start time is unrecorded (it cannot be told from a successor), otherwise the same. */
export function ownerIdentityV1(record:Readonly<{pid:number;startMs?:number}>,alive:(pid:number,startMs?:number)=>boolean):OwnerIdentityV1{
 if(!alive(record.pid,record.startMs))return"gone";
 return Number.isSafeInteger(record.startMs)&&(record.startMs as number)>0?"same":"unrecorded";
}

/** 📉️ The megabytes a reservation counts once its owner is observed: never above the reservation, never below the floor, the observation plus its headroom in between; no observation leaves the reservation as it is. Integers only. Pure.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function shrinkToObservedV1(reservedMegabytes:number,observedMegabytes:number|null,policy:Readonly<{shrinkHeadroomBasisPoints:number;shrinkFloorMegabytes:number}>=P):number{
 if(observedMegabytes===null||!Number.isFinite(observedMegabytes))return reservedMegabytes;
 const wanted=Math.ceil(Math.max(0,observedMegabytes)*(10000+policy.shrinkHeadroomBasisPoints)/10000);
 return Math.min(reservedMegabytes,Math.max(policy.shrinkFloorMegabytes,wanted));
}

/** 🌳️ One row of the process table. */
export type ProcessRowV1=Readonly<{pid:number;ppid:number;rssKilobytes:number}>;

/** 🧮️ The resident megabytes of a process and all its descendants (rounded up), `null` when the root is not in the table. Pure.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function treeFootprintMegabytesV1(rows:readonly ProcessRowV1[],root:number):number|null{
 const children=new Map<number,ProcessRowV1[]>(),byPid=new Map<number,ProcessRowV1>();
 for(const row of rows){byPid.set(row.pid,row);children.set(row.ppid,[...children.get(row.ppid)??[],row]);}
 if(!byPid.has(root))return null;
 const seen=new Set<number>();let kilobytes=0;const stack=[root];
 while(stack.length>0){const pid=stack.pop()!;if(seen.has(pid))continue;seen.add(pid);kilobytes+=byPid.get(pid)?.rssKilobytes??0;for(const child of children.get(pid)??[])stack.push(child.pid);}
 return Math.ceil(kilobytes/1024);
}

/** 📖️ Parses the output of the process table command into rows; a line that is not three integers is skipped. */
export function parseProcessTableV1(text:string):readonly ProcessRowV1[]{
 const rows:ProcessRowV1[]=[];
 for(const line of text.split("\n")){const found=/^\s*(\d+)\s+(\d+)\s+(\d+)\s*$/u.exec(line);if(found!==null)rows.push({pid:Number(found[1]),ppid:Number(found[2]),rssKilobytes:Number(found[3])});}
 return rows;
}

/** 🧰️ The ports of the footprint reader: the clock and the table text (`undefined` when it cannot be read). */
export type FootprintPortsV1=Readonly<{now?:()=>number;table?:()=>string|undefined;platform?:NodeJS.Platform}>;
let cached:{atMs:number;rows:readonly ProcessRowV1[]}|undefined;

function defaultTable():string|undefined{
 const [command,...args]=P.tableCommand,done=spawnSync(command!,args,{encoding:"utf8",timeout:P.commandMilliseconds,maxBuffer:1<<26,env:{...process.env,LC_ALL:"C"}});
 return done.status===0?done.stdout:undefined;
}

/** 📏️ The footprint of the process tree of `pid` in megabytes from one process table shared by every call within `footprintTtlMilliseconds`; `null` when the platform has no table, the table cannot be read or the process is gone.
 * @see ./🧪️tests/🟦️.ts */
export function readTreeFootprintMegabytesV1(pid:number,ports:FootprintPortsV1={}):number|null{
 if((ports.platform??process.platform)==="win32")return null;
 const now=(ports.now??Date.now)();
 if(cached===undefined||now<cached.atMs||now-cached.atMs>=P.footprintTtlMilliseconds){
  const text=(ports.table??defaultTable)();
  if(text===undefined)return null;
  cached={atMs:now,rows:parseProcessTableV1(text)};
 }
 return treeFootprintMegabytesV1(cached.rows,pid);
}

/** 🧽️ Forgets the shared process table (laws). */
export const forgetFootprintTableV1=():void=>{cached=undefined;};

/** 🗂️ One file or directory beside the rows of a grant store: its name and its age. */
export type SidecarEntryV1=Readonly<{name:string;ageMs:number}>;

const idOf=(name:string):string=>name.slice(0,name.indexOf(".")<0?name.length:name.indexOf("."));

/** 🧹️ The names that belong to no live row: an entry `<id>` or `<id>.<anything>` (the caller leaves the rows `<id>.json` out) whose id is not a live row id and that is older than the grace (a young sidecar may belong to a row being written). Sorted. Pure.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function orphanSidecarsV1(entries:readonly SidecarEntryV1[],liveIds:ReadonlySet<string>,graceMs:number=P.sidecarGraceMilliseconds):readonly string[]{
 return entries.filter(entry=>!liveIds.has(idOf(entry.name))&&entry.ageMs>graceMs).map(entry=>entry.name).sort();
}

/** 🗣️ The words of a release or a shrink in `language`. */
export function describeOwnerReleaseV1(language:"en"|"de",what:string,id:string,pid:number,reason:OwnerReleaseReasonV1,seconds:number=0):string{
 const messages=schema.definitions.Messages.const[language],fill=(text:string,values:Record<string,string|number>):string=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>String(values[key]??""));
 return fill(messages.released,{what,id,pid,reason:fill((messages.reasons as Readonly<Record<string,string>>)[reason]!,{seconds})});
}

/** 🗣️ The words of a shrink in `language`. */
export function describeShrinkV1(language:"en"|"de",what:string,id:string,observed:number,reserved:number):string{
 return schema.definitions.Messages.const[language].shrunk.replace(/\{(\w+)\}/gu,(_,key:string)=>String({what,id,observed,reserved}[key as "what"]??""));
}
