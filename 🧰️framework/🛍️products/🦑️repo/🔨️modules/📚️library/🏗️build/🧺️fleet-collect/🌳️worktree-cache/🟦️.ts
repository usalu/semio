import{formatDiskBytesV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import{fleetCollectBothV1,type FleetCollectClassOutcomeV1,type FleetCollectItemV1,type FleetCollectKeptV1}from"../🟦️.ts";
import{emergencyPortsV1}from"../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.mjs";
import type{EmergencyPortsV1}from"../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.d.mts";
import{meshCollectLedgerV1,meshCollectUndeclaredV1,meshDirectoryV1,meshPolicyV1,meshReclaimV1}from"../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs";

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
const reasonOf=(row:Readonly<{name:string;state:string;code?:string}>):string=>row.state==="kept"?`cache-${row.code??"idle"}`:row.state.includes("truncat")?"cache-runaway-file":row.name==="undeclared-cache"?"cache-undeclared":"cache-aged";

/** 🔌️ What the class asks of the machine: the free bytes of the volume of the checkout (`null` = unreadable) and the emergency ports (open files, mounts, process table); tests replace both. */
export type WorktreeCachePortsV1=Readonly<{free():number|null;emergency?:Partial<EmergencyPortsV1>}>;

/** 🔌️ The real ports of this machine for a checkout: the free bytes of its volume and the emergency ports of the mesh. */
export const realWorktreeCachePortsV1=(free:()=>number|null,environment:NodeJS.ProcessEnv=process.env):WorktreeCachePortsV1=>({free,emergency:emergencyPortsV1(DISK.emergency,free,environment as Record<string,string|undefined>) as EmergencyPortsV1});

/** 🌳️ The `worktree-cache` class: below the reclaim trigger of the disk policy it reclaims the cache root of the checkout without `repo cache gc` (which is the very command that fails where the disk is full): a runaway file of a declared ledger area (a file journal that a recorder keeps appending to) is emptied by its apparent size, the declared trees go once unused and quiet, and every folder of the root that no ledger area declares (old target sessions, retired tool stores) goes once it is idle, held by no live process and no mount point, the biggest first below the hard floor and the oldest first above it, until the free space is back at the target. Above the trigger it keeps everything (`host-free-enough`). A dry run lists what would go and changes nothing; every entry advances the progress and the signal ends the class between entries. What stays is reported with its bytes and its reason (`cache-idle`, `cache-held`, `cache-mount`, ...).
 * @see ../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs meshCollectUndeclaredV1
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
 const target=reclaim.target,gained=()=>items.reduce((sum,row)=>sum+row.bytes,0);
 if(ledger.note===undefined)meshCollectUndeclaredV1(directory,root,nowMs,deadline,meshPorts as never,cancelled,emergency,()=>options.dryRun?free+gained()>=target:(ports.free()??0)>=target,environment,policy,options.dryRun,say as never);
 options.signal.throwIfAborted();
 return{bytes:gained(),kept:group(keptItems),keptItems:biggest(keptItems),items:biggest(items)};
}
