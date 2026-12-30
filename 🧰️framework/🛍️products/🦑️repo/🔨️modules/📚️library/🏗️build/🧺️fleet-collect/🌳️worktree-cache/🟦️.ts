import{readFileSync}from"node:fs";
import{join}from"node:path";
import{cacheRootDirectoryV1,type CacheLedgerV1}from"../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import{cacheRunnerPortsV1,measureCacheTreeV1,undeclaredEntriesV1}from"../../🧹️cache-gc/🏃️runner/🟦️.ts";
import{formatDiskBytesV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import{fleetCollectBothV1,type FleetCollectClassOutcomeV1,type FleetCollectItemV1,type FleetCollectKeptV1}from"../🟦️.ts";
import{emergencyPortsV1}from"../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.mjs";
import type{EmergencyPortsV1}from"../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.d.mts";
import{meshCollectLedgerV1,meshDirectoryV1,meshPolicyV1,meshReclaimV1}from"../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs";

const DISK=meshPolicyV1.disk;

/** 🌳️ The declared rule of the worktree-cache class: the hard floor, the reclaim trigger and target, the ages and the ledger, read from the mesh schema (`Policy.disk`) that the disk collector of the fleet gate and the recovery of the readiness loop read too, so one declaration drives all three.
 * @see ../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json */
export const WORKTREE_CACHE_POLICY_V1=Object.freeze({...meshReclaimV1(DISK.floorBytes,DISK),floorBytes:DISK.floorBytes});

const group=(rows:readonly FleetCollectItemV1[]):readonly FleetCollectKeptV1[]=>{
 const kept=new Map<string,{count:number;bytes:number}>();
 for(const row of rows){const old=kept.get(row.reason)??{count:0,bytes:0};kept.set(row.reason,{count:old.count+1,bytes:old.bytes+row.bytes});}
 return[...kept].map(([reason,row])=>({reason,...row})).sort((first,second)=>second.bytes-first.bytes||(first.reason<second.reason?-1:1));
};
const biggest=(rows:readonly FleetCollectItemV1[]):readonly FleetCollectItemV1[]=>[...rows].sort((first,second)=>second.bytes-first.bytes||(first.path<second.path?-1:1));
const taken=(state:string)=>state==="removed"||state==="ledger-removed"||state==="ledger-truncated"||state==="would-remove"||state==="would-truncate";
const reasonOf=(row:Readonly<{name:string;state:string;code?:string}>):string=>row.state==="kept"?`cache-${row.code??"idle"}`:row.state.includes("truncat")?"cache-runaway-file":"cache-aged";

/** 🪨️ One entry below the cache root that the ledger of the checkout does not name; without `bytes` nothing of it was measured, `complete: false` marks a walk that ended early. */
export type UnknownCacheEntryV1=Readonly<{name:string;bytes?:number;idleDays?:number;complete:boolean}>;

/** 📏️ How many files and folders of one unnamed entry are walked to size it: enough to tell its weight, never a long walk on a full disk. */
export const UNKNOWN_CACHE_WALK_ENTRIES_V1=2000;

/** 🪨️ The entries below the cache root that the ledger of the checkout does not name, with their size and idle days: named for a person and removed by no program. The walk of an entry ends after `UNKNOWN_CACHE_WALK_ENTRIES_V1` files and folders or at the deadline, after which nothing more is measured. A checkout without a readable ledger names none.
 * @see ../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json */
export async function unknownCacheEntriesV1(root:string,ledgerPath:readonly string[],signal:AbortSignal,nowMs:number,deadlineMs:number=Infinity):Promise<readonly UnknownCacheEntryV1[]>{
 let ledger:CacheLedgerV1;
 try{const document=JSON.parse(readFileSync(join(root,...ledgerPath),"utf8")) as CacheLedgerV1;if(typeof document.roots?.native?.directory!=="string"||!Array.isArray(document.areas))return[];ledger={...document,retirements:document.retirements??[],roots:{...document.roots,native:{...document.roots.native,ignored:document.roots.native.ignored??[]}}};}catch{return[];}
 const found:UnknownCacheEntryV1[]=[];
 for(const name of await undeclaredEntriesV1(root,ledger,"native")){
  signal.throwIfAborted();
  if(Date.now()>=deadlineMs){found.push({name,complete:false});continue;}
  const ended=AbortSignal.any([signal,AbortSignal.timeout(Math.min(2_147_483_647,deadlineMs-Date.now()))]);
  try{
   const measure=await measureCacheTreeV1(join(cacheRootDirectoryV1(root,ledger,"native"),...name.split("/")),cacheRunnerPortsV1({signal:ended,now:()=>nowMs,progress:async()=>{ended.throwIfAborted();},exclusive:async()=>undefined}),UNKNOWN_CACHE_WALK_ENTRIES_V1);
   if(measure.present)found.push({name,bytes:measure.bytes,complete:!measure.partial,...measure.partial?{}:{idleDays:Math.max(0,Math.floor((nowMs-measure.recencyMs)/86400000))}});
  }catch{signal.throwIfAborted();found.push({name,complete:false});}
 }
 return found;
}

/** 🗣️ The line that names one unnamed entry: its size (`at least` after an early end), its idle days, or that neither was measured. */
export function unknownCacheLineV1(entry:UnknownCacheEntryV1):string{
 const path=`unknown-folder/${entry.name}`;
 if(entry.bytes===undefined)return fleetCollectBothV1("item.unknown-unmeasured",{path});
 return entry.complete?fleetCollectBothV1("item.unknown",{path,bytes:formatDiskBytesV1(entry.bytes),days:entry.idleDays!}):fleetCollectBothV1("item.unknown-least",{path,bytes:formatDiskBytesV1(entry.bytes)});
}

/** 🛟️ Names the unnamed entries after the relief is done: every failure but the caller's cancellation becomes one line, so naming never costs what was freed.
 * @see ./🧪️tests/🟦️.ts */
export async function nameUnknownCacheEntriesV1(root:string,ledgerPath:readonly string[],signal:AbortSignal,nowMs:number,deadlineMs:number,say:(line:string,entry?:UnknownCacheEntryV1)=>void,list:typeof unknownCacheEntriesV1=unknownCacheEntriesV1):Promise<void>{
 try{for(const entry of await list(root,ledgerPath,signal,nowMs,deadlineMs))say(unknownCacheLineV1(entry),entry);}
 catch(error){signal.throwIfAborted();say(fleetCollectBothV1("item.unknown-failed",{message:String((error as Error)?.message??error).slice(0,200)}));}
}

/** 🔌️ What the class asks of the machine: the free bytes of the volume of the checkout (`null` = unreadable) and the emergency ports (open files, mounts, process table); tests replace both. */
export type WorktreeCachePortsV1=Readonly<{free():number|null;emergency?:Partial<EmergencyPortsV1>;unknown?:typeof unknownCacheEntriesV1}>;

/** 🔌️ The real ports of this machine for a checkout: the free bytes of its volume and the emergency ports of the mesh. */
export const realWorktreeCachePortsV1=(free:()=>number|null,environment:NodeJS.ProcessEnv=process.env):WorktreeCachePortsV1=>({free,emergency:emergencyPortsV1(DISK.emergency,free,environment as Record<string,string|undefined>) as EmergencyPortsV1});

/** 🌳️ The `worktree-cache` class: below the reclaim trigger of the disk policy it reclaims the cache root of the checkout without `repo cache gc` (which is the very command that fails where the disk is full): a runaway file of a declared ledger area (a file journal that a recorder keeps appending to) is emptied by its apparent size and the declared trees go once unused and quiet. An entry that the ledger does not name is never removed: it is kept and named with its size and age (`cache-unknown`).
 * @see ../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs meshCollectLedgerV1
 * @see ./🧪️tests/🟦️.ts */
export async function collectWorktreeCacheV1(root:string,ports:WorktreeCachePortsV1,options:Readonly<{dryRun:boolean;signal:AbortSignal;report?(line:string):void;advance?():void;nowMs?:number;deadlineMs?:number;directory?:string;environment?:NodeJS.ProcessEnv;policy?:typeof DISK}>):Promise<FleetCollectClassOutcomeV1>{
 options.signal.throwIfAborted();
 const policy=options.policy??DISK,reclaim=meshReclaimV1(policy.floorBytes,policy),free=ports.free(),environment=(options.environment??process.env) as Record<string,string|undefined>;
 if(free===null)throw Error("the host volume cannot be read / das Hostvolume ist nicht lesbar");
 if(free>=reclaim.trigger){const row={path:"worktree-cache",bytes:0,reason:"cache-above-trigger"};options.report?.(fleetCollectBothV1("item.kept",{path:row.path,bytes:"0 MiB",reason:fleetCollectBothV1("reason.cache-above-trigger")}));return{bytes:0,kept:group([row]),keptItems:[row],items:[]};}
 const nowMs=options.nowMs??Date.now(),deadline=options.deadlineMs??nowMs+policy.collectMilliseconds,emergency=free<policy.floorBytes,items:FleetCollectItemV1[]=[],keptItems:FleetCollectItemV1[]=[];
 const directory=options.directory??meshDirectoryV1(environment),cancelled=()=>options.signal.aborted;
 const reach=ports.emergency===undefined?emergencyPortsV1(policy.emergency,ports.free,environment):ports.emergency,mounts=()=>(reach.mounts?.()??[]) as readonly{path:string}[];
 const meshPorts={free:ports.free,mounted:(path:string)=>mounts().some(mount=>mount.path===path),nested:(path:string)=>mounts().map(mount=>mount.path).filter(mount=>mount.startsWith(path+"/")),emergency:reach};
 const say=(row:{name:string;state:string;path:string;bytes:number;code?:string}):void=>{
  const reason=reasonOf(row),entry={path:`${row.name}/${row.path}`,bytes:row.bytes,reason},values={path:entry.path,bytes:formatDiskBytesV1(entry.bytes),reason:fleetCollectBothV1(`reason.${reason}`)};
  if(taken(row.state)){items.push(entry);options.report?.(fleetCollectBothV1(options.dryRun?"item.would-remove":"item.remove",values));}
  else{keptItems.push(entry);options.report?.(fleetCollectBothV1("item.kept",values));}
  options.advance?.();
 };
 const ledger=meshCollectLedgerV1(directory,root,nowMs,deadline,meshPorts as never,cancelled,emergency,options.dryRun,say as never);
 options.signal.throwIfAborted();
 const gained=()=>items.reduce((sum,row)=>sum+row.bytes,0);
 await nameUnknownCacheEntriesV1(root,policy.cacheLedger,options.signal,nowMs,deadline,(line,unknown)=>{
  if(unknown!==undefined)keptItems.push({path:`unknown-folder/${unknown.name}`,bytes:unknown.bytes??0,reason:"cache-unknown"});
  options.report?.(line);options.advance?.();
 },ports.unknown);
 options.signal.throwIfAborted();
 return{bytes:gained(),kept:group(keptItems),keptItems:biggest(keptItems),items:biggest(items)};
}
