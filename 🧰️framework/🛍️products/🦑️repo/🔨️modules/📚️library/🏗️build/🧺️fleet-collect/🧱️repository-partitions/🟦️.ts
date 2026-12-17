import{fleetCollectBothV1,type FleetCollectClassOutcomeV1,type FleetCollectItemV1,type FleetCollectKeptV1}from"../🟦️.ts";
import meshSchema from"../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json"with{type:"json"};
import{emergencyCollectV1,emergencyPortsV1}from"../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.mjs";
import type{EmergencyPolicyV1,EmergencyPortsV1,EmergencyRowV1}from"../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.d.mts";

const DISK=meshSchema.definitions.Policy.const.disk;

/** 🧱️ The declared rule of the repository-partitions class: the partitions and trees, the lease directory and the bounds, read from the mesh schema (`Policy.disk.emergency`) that the emergency tier of the fleet gate reads too, so one declaration drives both.
 * @see ../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json */
export const REPOSITORY_PARTITIONS_POLICY_V1:EmergencyPolicyV1=DISK.emergency;

/** 🧱️ The hard floor and the reclaim target of the gate (`disk.floorBytes`, the floor plus `reclaimTargetMarginBytes`): the class takes nothing while the free space is not below the floor. */
export const REPOSITORY_PARTITIONS_FLOOR_V1:Readonly<{floorBytes:number;targetBytes:number;prefix:string}>=Object.freeze({floorBytes:DISK.floorBytes,targetBytes:DISK.floorBytes+DISK.reclaimTargetMarginBytes,prefix:DISK.retainedBirthPrefix});

const reasonOf=(row:EmergencyRowV1):string=>row.state==="kept"?row.key.replace("mesh.emergency-","partition-"):row.state==="not-needed"?"partition-not-needed":row.state==="retained-mounted"?"partition-mounted":row.state==="timed-out"?"partition-timed-out":"partition-rebuildable";
const group=(rows:readonly FleetCollectItemV1[]):readonly FleetCollectKeptV1[]=>{
 const kept=new Map<string,{count:number;bytes:number}>();
 for(const row of rows){const old=kept.get(row.reason)??{count:0,bytes:0};kept.set(row.reason,{count:old.count+1,bytes:old.bytes+row.bytes});}
 return[...kept].map(([reason,row])=>({reason,...row})).sort((first,second)=>second.bytes-first.bytes||(first.reason<second.reason?-1:1));
};

/** 🧱️ The real ports of this machine for a worktree: the emergency ports with the free space of the volume of the worktree. */
export const realRepositoryPartitionsPortsV1=(free:()=>number|null,environment:NodeJS.ProcessEnv=process.env):EmergencyPortsV1=>emergencyPortsV1(REPOSITORY_PARTITIONS_POLICY_V1,free,environment as Record<string,string|undefined>) as EmergencyPortsV1;

/** 🧱️ The `repository-partitions` class, explicit like `implementation`: below the hard floor it sets aside and removes the rebuildable partitions the repository cache owner manages (products, nx, diagnostics) and the unit cache, but only what no live process holds and no live lease covers; a partition whose volume is still mounted is set aside until the next restart and frees nothing yet. A dry run lists what would go and changes nothing; every item advances the progress and the signal ends the class between items. Everything that stays is reported with its bytes and its reason (`partition-held`, `partition-leased`, ...). The same file of the fleet gate (`emergencyCollectV1`) does the work, so the gate and the class cannot disagree.
 * @see ../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.mjs
 * @see ./🧪️tests/🟦️.ts */
export async function collectRepositoryPartitionsV1(root:string,ports:EmergencyPortsV1,options:Readonly<{dryRun:boolean;signal:AbortSignal;report?(line:string):void;advance?():void;nowMs?:number;deadlineMs?:number;policy?:EmergencyPolicyV1;floorBytes?:number;targetBytes?:number}>):Promise<FleetCollectClassOutcomeV1>{
 options.signal.throwIfAborted();
 const {floorBytes=REPOSITORY_PARTITIONS_FLOOR_V1.floorBytes,targetBytes=REPOSITORY_PARTITIONS_FLOOR_V1.targetBytes}=options,nowMs=options.nowMs??Date.now(),items:FleetCollectItemV1[]=[],keptItems:FleetCollectItemV1[]=[];
 const size=(bytes:number)=>`${Math.round(bytes/2**20)} MiB`;
 const done=emergencyCollectV1({worktree:root,policy:options.policy??REPOSITORY_PARTITIONS_POLICY_V1,prefix:REPOSITORY_PARTITIONS_FLOOR_V1.prefix,floorBytes,targetBytes,nowMs,deadline:options.deadlineMs??nowMs+DISK.collectMilliseconds,dryRun:options.dryRun,cancelled:()=>options.signal.aborted},ports,row=>{
  const reason=reasonOf(row),values={path:row.id,bytes:size(row.bytes),reason:fleetCollectBothV1(`reason.${reason}`)};
  if(row.state==="removed"||row.state==="would-remove"||row.state==="retained-mounted"){items.push({path:row.id,bytes:row.state==="retained-mounted"?0:row.state==="would-remove"?row.bytes:row.freedBytes,reason});options.report?.(fleetCollectBothV1(row.state==="would-remove"?"item.would-remove":"item.remove",values));}
  else{keptItems.push({path:row.id,bytes:row.bytes,reason});options.report?.(fleetCollectBothV1("item.kept",values));}
  options.advance?.();
 });
 options.signal.throwIfAborted();
 if(!done.active){
  const free=ports.free(),row={path:"repository-partitions",bytes:0,reason:"partition-above-floor"};
  if(free!==null)options.report?.(fleetCollectBothV1("item.kept",{path:row.path,bytes:"0 MiB",reason:fleetCollectBothV1("reason.partition-above-floor")}));
  return{bytes:0,kept:group([row]),keptItems:[row],items:[]};
 }
 const bytes=items.reduce((sum,row)=>sum+row.bytes,0);
 return{bytes,kept:group(keptItems),keptItems:[...keptItems].sort((first,second)=>second.bytes-first.bytes||(first.path<second.path?-1:1)),items:[...items].sort((first,second)=>second.bytes-first.bytes||(first.path<second.path?-1:1))};
}
