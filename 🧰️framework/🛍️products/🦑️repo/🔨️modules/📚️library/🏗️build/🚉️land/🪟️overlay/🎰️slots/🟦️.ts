import {randomBytes} from "node:crypto";
import {existsSync,mkdirSync,readdirSync,renameSync,rmSync,rmdirSync,statSync,writeFileSync} from "node:fs";
import {nativeStatfsSyncV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {totalmem} from "node:os";
import {join,resolve} from "node:path";
import policy from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import watermark from "../../../🌡️host-capacity/🧹️disk-watermark/🔣️.json" with {type:"json"};
import {landOverlayMarkerV1} from "../🟦️.ts";
import {refuseLandV1} from "../../📖️texts/🟦️.ts";
import {landLiveTextV1} from "../../📖️live-read/🟦️.ts";

/** 🎰️ The pool of warm overlays: at most `count` of them (the host lowers it, never below `minimum`), what one more costs the host, the share of memory landings may use, and the fair queue of runs that find every slot held. */
export type LandOverlaySlotPolicyV1=Readonly<{version:1;count:number;minimum:number;prefix:string;perSlot:Readonly<{memoryMegabytes:number;diskMegabytes:number}>;memoryShare:number;queue:Readonly<{directory:string;pollMilliseconds:number;reportMilliseconds:number}>}>;
/** 🎰️ What is known of one slot: its folder name, whether a live run holds it and whether it holds a finished clone (a marker) that only needs bringing up to date. */
export type LandOverlaySlotStateV1=Readonly<{name:string;busy:boolean;warm:boolean}>;
/** 🖥️ What the host offers the pool: its memory, the free disk below the pool and the disk reserve the host's own watermark policy keeps (megabytes). */
export type LandOverlayHostV1=Readonly<{totalMegabytes:number;freeDiskMegabytes:number;reserveDiskMegabytes:number}>;
/** 🔌️ The ports of taking a slot: whether a process is alive, the pid of this process and the host figures. */
export type LandOverlaySlotPortsV1=Readonly<{alive?:(pid:number)=>boolean;pid?:number;host?:LandOverlayHostV1}>;
/** 🔒️ A slot taken for one run: the overlay folder and the release of its lock. */
export type LandOverlaySlotTakenV1=Readonly<{overlay:string;release:()=>void}>;
/** 📣️ Where a waiting run stands: its place in the queue (1 is next), how many runs wait, how many slots the pool has now. */
export type LandOverlayQueueRowV1=Readonly<{place:number;waiting:number;size:number}>;

const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};
const megabyte=1048576;

/** 🛡️ Reads the slot policy under its closed schema.
 * @see ./🧬️schema/🔣️.json */
export function readLandOverlaySlotPolicyV1(value:unknown=policy,definitions:unknown=schema):LandOverlaySlotPolicyV1{
 const errors=validateJsonSchemaSubset({$ref:"#/definitions/Policy"},value,definitions as never);
 if(errors.length)throw Error("land-overlay-slots-invalid:"+JSON.stringify(errors[0]));
 const row=value as LandOverlaySlotPolicyV1;
 if(row.minimum>row.count)throw Error("land-overlay-slots-invalid:minimum>count");
 return row;
}

/** 🏷️ The folder names of the slots in order: `warm-0`, `warm-1`, ... (`count` of them unless a smaller `size` is asked). */
export const landOverlaySlotNamesV1=(limits:LandOverlaySlotPolicyV1=readLandOverlaySlotPolicyV1(),size:number=limits.count):readonly string[]=>Array.from({length:size},(_,index)=>`${limits.prefix}-${index}`);

/** 🖥️ The host figures of this machine below `base`: total memory, free disk (unbounded when it cannot be read) and the hard disk watermark of the platform as reserve. */
export function landOverlayHostV1(base:string):LandOverlayHostV1{
 const platforms=watermark.platforms as Record<string,{hard:{bytes:number}}>,reserve=(platforms[process.platform]??platforms.linux!).hard.bytes;
 let free=Number.POSITIVE_INFINITY;try{const row=nativeStatfsSyncV1(resolve(base));free=row.bavail*row.bsize/megabyte;}catch{}
 return {totalMegabytes:totalmem()/megabyte,freeDiskMegabytes:free,reserveDiskMegabytes:reserve/megabyte};
}

/** 📏️ How many slots the pool has on this host: the declared `count`, lowered to what the memory share affords at `perSlot.memoryMegabytes` and to the warm slots that exist plus the cold ones the free disk above the reserve affords at `perSlot.diskMegabytes`, never below `minimum`. */
export function landOverlaySlotSizeV1(host:LandOverlayHostV1,warm:number,limits:LandOverlaySlotPolicyV1=readLandOverlaySlotPolicyV1()):number{
 const memory=Math.floor(host.totalMegabytes*limits.memoryShare/limits.perSlot.memoryMegabytes),cold=Math.max(0,Math.floor((host.freeDiskMegabytes-host.reserveDiskMegabytes)/limits.perSlot.diskMegabytes));
 return Math.max(limits.minimum,Math.min(limits.count,memory,warm+cold));
}

/** 🎯️ The slot a run takes: the first free slot that is warm (its clone only needs the difference to the live tree), else the first free one (cloned whole, once); nothing when every slot is held. */
export function landPickOverlaySlotV1(states:readonly LandOverlaySlotStateV1[]):string|undefined{
 const free=states.filter(state=>!state.busy);
 return (free.find(state=>state.warm)??free[0])?.name;
}

/** 🔍️ Whether the lock folder of a slot is held: its pid names a holder, or it is so young that the pid is not written yet; a lock nobody holds is removed. */
function landSlotHeldV1(lock:string,holds:(pid:number)=>boolean):boolean{
 if(!existsSync(lock))return false;
 let pid=0;try{pid=Number(landLiveTextV1(join(lock,"pid")));}catch{}
 if(pid===0&&Date.now()-statSync(lock).mtimeMs<10000||pid>0&&holds(pid))return true;
 rmSync(lock,{recursive:true,force:true});
 return false;
}

/** 🔒️ Tries to take one slot of the pool below `base` for this process: a slot whose lock names a live process of another run is busy, one left by a dead process is taken over. Every run of every lane shares the same warm overlays, so a landing never pays for a clone of the whole tree after the first one of its slot; nothing when the whole pool is held.
 * @see ../🧭️flow/🟦️.ts the landing that takes it */
export function landTryOverlaySlotV1(base:string,ports:LandOverlaySlotPortsV1={},limits:LandOverlaySlotPolicyV1=readLandOverlaySlotPolicyV1()):LandOverlaySlotTakenV1|undefined{
 const isAlive=ports.alive??alive,self=ports.pid??process.pid;
 mkdirSync(resolve(base),{recursive:true});
 const warm=landOverlaySlotNamesV1(limits).filter(name=>existsSync(join(base,name,landOverlayMarkerV1))).length,size=landOverlaySlotSizeV1(ports.host??landOverlayHostV1(base),warm,limits),held=new Set<string>();
 for(let attempt=0;attempt<size*2+2;attempt++){
  const states=landOverlaySlotNamesV1(limits,size).map(name=>{
   const lock=join(base,name+".lock"),busy=held.has(name)||landSlotHeldV1(lock,pid=>pid!==self&&isAlive(pid));
   return {name,busy,warm:existsSync(join(base,name,landOverlayMarkerV1))};
  }),name=landPickOverlaySlotV1(states);
  if(name===undefined)return undefined;
  const lock=join(base,name+".lock");
  try{mkdirSync(lock);writeFileSync(join(lock,"pid"),String(self));return {overlay:join(base,name),release:()=>rmSync(lock,{recursive:true,force:true})};}
  catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;held.add(name);}
 }
 return undefined;
}

/** 🔒️ Takes one slot or refuses at once with the busy text when the pool is held (the immediate form of {@link landAwaitOverlaySlotV1}). */
export function landTakeOverlaySlotV1(base:string,ports:LandOverlaySlotPortsV1={},limits:LandOverlaySlotPolicyV1=readLandOverlaySlotPolicyV1()):LandOverlaySlotTakenV1{
 const taken=landTryOverlaySlotV1(base,ports,limits);
 if(taken===undefined)throw refuseLandV1("refused","overlay.busy",{lane:limits.prefix});
 return taken;
}

/** 🎫️ The live tickets of the queue in the order they were drawn (names sort by draw time, then process, then count); a ticket whose process is dead is dropped, so a crashed run never blocks the line. */
export function landQueueLiveV1(tickets:readonly Readonly<{name:string;pid:number}>[],isAlive:(pid:number)=>boolean):readonly string[]{
 return tickets.filter(ticket=>isAlive(ticket.pid)).map(ticket=>ticket.name).sort();
}

let drawn=0;

/** ⏳️ Takes a slot, waiting in the fair queue when the pool is held: a run draws a ticket (`queue.directory` beside the pool as `<pool>.<directory>`, named by time, pid and count) and only the live ticket at the head takes a free slot, so runs get slots in the order they came; it reports its place at once and then every `queue.reportMilliseconds`, polls every `queue.pollMilliseconds`, and ends cancelled (ticket given back) when `signal` aborts. The ticket is given back when the slot is taken; the queue folder is created on demand and drawn again if another run's cleanup removed it.
 * @see ./🧬️schema/🔣️.json */
export async function landAwaitOverlaySlotV1(base:string,ports:LandOverlaySlotPortsV1&Readonly<{signal?:AbortSignal;report?:(row:LandOverlayQueueRowV1)=>void;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;now?:()=>number}>={},limits:LandOverlaySlotPolicyV1=readLandOverlaySlotPolicyV1()):Promise<LandOverlaySlotTakenV1>{
 const isAlive=ports.alive??alive,self=ports.pid??process.pid,now=ports.now??Date.now,sleep=ports.sleep??((milliseconds,signal)=>new Promise<void>(done=>{const timer=setTimeout(done,milliseconds);signal?.addEventListener("abort",()=>{clearTimeout(timer);done();},{once:true});}));
 const directory=resolve(base)+"."+limits.queue.directory,name=`${String(now()).padStart(15,"0")}-${self}-${String(++drawn).padStart(6,"0")}`;
 const draw=():void=>{for(let attempt=0;;attempt++){try{mkdirSync(directory,{recursive:true});writeFileSync(join(directory,name),String(self));return;}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT"||attempt>=3)throw error;}}};
 draw();
 const read=():readonly string[]=>{
  const rows:{name:string;pid:number}[]=[];
  let files:string[];
  try{files=readdirSync(directory);}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;draw();files=readdirSync(directory);}
  for(const file of files){let pid=0;try{pid=Number(landLiveTextV1(join(directory,file)));}catch{}rows.push({name:file,pid});}
  const live=landQueueLiveV1(rows,pid=>pid>0&&(pid===self||isAlive(pid)));
  for(const row of rows)if(!live.includes(row.name))rmSync(join(directory,row.name),{force:true});
  return live;
 };
 let reported:number|undefined;
 try{
  for(;;){
   if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");
   const line=read(),place=line.indexOf(name)+1;
   if(place===1){const taken=landTryOverlaySlotV1(base,ports,limits);if(taken!==undefined)return taken;}
   if(reported===undefined||now()-reported>=limits.queue.reportMilliseconds){reported=now();ports.report?.({place:Math.max(1,place),waiting:line.length,size:landOverlaySlotSizeV1(ports.host??landOverlayHostV1(base),landOverlaySlotNamesV1(limits).filter(slot=>existsSync(join(base,slot,landOverlayMarkerV1))).length,limits)});}
   await sleep(limits.queue.pollMilliseconds,ports.signal);
  }
 }finally{rmSync(join(directory,name),{force:true});try{rmdirSync(directory);}catch{}}
}

/** 🚫️ Why a warm slot is not retired: it does not exist, a run holds it, a run waits for a slot, it is the only finished one, it was used most recently, or the caller said no. */
export type LandOverlayRetireRefusalV1="missing"|"in-use"|"queued"|"last-finished"|"last-used"|"declined";
/** 🗄️ What retiring a slot answers: the path it was renamed to, or why nothing changed. */
export type LandOverlayRetiredV1=Readonly<{retired:true;path:string}|{retired:false;reason:LandOverlayRetireRefusalV1}>;
/** 🔌️ The seams of a retirement; `looked` runs between the look at the slot and its lock. */
export type LandOverlayRetirePortsV1=Readonly<{alive?:(pid:number)=>boolean;pid?:number;rename?:(from:string,to:string)=>void;looked?:()=>Promise<void>}>;
/** 🔎️ The facts a retirement is decided from, read while the lock is held. */
export type LandOverlayRetireFactsV1=Readonly<{exists:boolean;busy:boolean;queued:boolean;finished:boolean;otherFinished:boolean;lastUsed:boolean}>;

/** ⚖️ The first reason that refuses a retirement, nothing when none does.
 * @see ./🧪️tests/🐍️slot-retire.py the Python oracle */
export function landRetireDecisionV1(facts:LandOverlayRetireFactsV1):LandOverlayRetireRefusalV1|undefined{
 if(!facts.exists)return "missing";
 if(facts.busy)return "in-use";
 if(facts.queued)return "queued";
 if(facts.finished&&!facts.otherFinished)return "last-finished";
 return facts.lastUsed?"last-used":undefined;
}

const usedAtV1=(overlay:string):number=>(statSync(overlay+".sync.json",{throwIfNoEntry:false})??statSync(overlay,{throwIfNoEntry:false}))?.mtimeMs??0;

/** 🗄️ Retires exactly the warm slot `name` below `base`: takes its lock, refuses with a reason (`landRetireDecisionV1`, then `confirm`, asked while the lock is held), else renames the overlay and what lies beside it (`.real`, `.sync.json`, `.packages.json`) to `trash-<name>-<6 hex>` and frees the lock. All or nothing: a failed rename undoes the earlier ones and throws. Nothing is ever deleted. A slot was used most recently when no other slot's sync record (else folder) is newer. */
export async function landRetireOverlaySlotV1(base:string,name:string,confirm:(overlay:string)=>boolean|Promise<boolean>,ports:LandOverlayRetirePortsV1={},limits:LandOverlaySlotPolicyV1=readLandOverlaySlotPolicyV1()):Promise<LandOverlayRetiredV1>{
 const isAlive=ports.alive??alive,self=ports.pid??process.pid,rename=ports.rename??renameSync,names=landOverlaySlotNamesV1(limits),overlay=join(base,name),lock=overlay+".lock";
 const refused=(reason:LandOverlayRetireRefusalV1):LandOverlayRetiredV1=>Object.freeze({retired:false,reason});
 if(!names.includes(name)||!existsSync(overlay))return refused("missing");
 await ports.looked?.();
 if(landSlotHeldV1(lock,isAlive))return refused("in-use");
 try{mkdirSync(lock);}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;return refused("in-use");}
 try{
  writeFileSync(join(lock,"pid"),String(self));
  const others=names.filter(other=>other!==name&&existsSync(join(base,other))),queue=resolve(base)+"."+limits.queue.directory;
  const queued=existsSync(queue)&&readdirSync(queue).some(ticket=>{let pid=0;try{pid=Number(landLiveTextV1(join(queue,ticket)));}catch{}return pid>0&&isAlive(pid);});
  const reason=landRetireDecisionV1({exists:existsSync(overlay),busy:false,queued,finished:existsSync(join(overlay,landOverlayMarkerV1)),otherFinished:others.some(other=>existsSync(join(base,other,landOverlayMarkerV1))),lastUsed:others.every(other=>usedAtV1(join(base,other))<=usedAtV1(overlay))});
  if(reason!==undefined)return refused(reason);
  if(!await confirm(overlay))return refused("declined");
  const path=join(base,"trash-"+name+"-"+randomBytes(3).toString("hex")),moved:string[]=[];
  try{
   for(const suffix of ["",".real",".sync.json",".sync.json.why",".packages.json"])if(existsSync(overlay+suffix)){rename(overlay+suffix,path+suffix);moved.push(suffix);}
  }catch(error){
   for(const suffix of moved.reverse())renameSync(path+suffix,overlay+suffix);
   throw error;
  }
  return Object.freeze({retired:true,path});
 }finally{rmSync(lock,{recursive:true,force:true});}
}
