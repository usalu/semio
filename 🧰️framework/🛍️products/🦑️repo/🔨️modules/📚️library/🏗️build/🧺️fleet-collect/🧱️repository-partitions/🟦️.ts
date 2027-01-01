import{existsSync}from"node:fs";
import{basename,join}from"node:path";
import{fleetCollectBothV1,type FleetCollectClassOutcomeV1,type FleetCollectItemV1,type FleetCollectKeptV1}from"../🟦️.ts";
import meshSchema from"../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json"with{type:"json"};
import{emergencyCollectV1,emergencyHoldersV1,emergencyPortsV1}from"../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.mjs";
import type{EmergencyPolicyV1,EmergencyPortsV1,EmergencyRowV1}from"../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.d.mts";

import{acquireResourceLease,resourceLeasePathV1,type ResourceLease}from"../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import{systemImageRunV1,type ImageDetachPortsV1}from"../../../../../../../🔨️modules/🏃️process/💿️image-detach/🟦️.ts";
import{detachOwnImagesV1,ownImageLineV1}from"./🧲️own-image/🟦️.ts";

const DISK=meshSchema.definitions.Policy.const.disk;

/** 🧱️ The declared rule of the repository-partitions class: the partitions and trees, the lease directory and the bounds, read from the mesh schema (`Policy.disk.emergency`) that the emergency tier of the fleet gate reads too, so one declaration drives both.
 * @see ../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json */
export const REPOSITORY_PARTITIONS_POLICY_V1:EmergencyPolicyV1=DISK.emergency;

/** 🧱️ The hard floor and the reclaim target of the gate (`disk.floorBytes`, the floor plus `reclaimTargetMarginBytes`): the class takes nothing while the free space is not below the floor. */
export const REPOSITORY_PARTITIONS_FLOOR_V1:Readonly<{floorBytes:number;targetBytes:number;prefix:string}>=Object.freeze({floorBytes:DISK.floorBytes,targetBytes:DISK.floorBytes+DISK.reclaimTargetMarginBytes,prefix:DISK.retainedBirthPrefix});

const reasonOf=(row:EmergencyRowV1):string=>row.state==="kept"?row.key.replace("mesh.emergency-","partition-"):row.state==="not-needed"?"partition-not-needed":row.state==="retained-mounted"?"partition-mounted":row.state==="failed"&&/^SEMIO_PARTITION_(?:OPENED|UNCLAIMED)$/u.test(row.params.error??"")?"partition-held":row.state==="timed-out"?"partition-timed-out":"partition-rebuildable";
const group=(rows:readonly FleetCollectItemV1[]):readonly FleetCollectKeptV1[]=>{
 const kept=new Map<string,{count:number;bytes:number}>();
 for(const row of rows){const old=kept.get(row.reason)??{count:0,bytes:0};kept.set(row.reason,{count:old.count+1,bytes:old.bytes+row.bytes});}
 return[...kept].map(([reason,row])=>({reason,...row})).sort((first,second)=>second.bytes-first.bytes||(first.reason<second.reason?-1:1));
};

/** 🔌️ The ports of the class: those of the emergency tier and, where a machine has them, its attached disk images. */
export type RepositoryPartitionsPortsV1=EmergencyPortsV1&Readonly<{images?:ImageDetachPortsV1}>;

/** 🧱️ The real ports of this machine for a worktree: the emergency ports with the free space of the volume of the worktree, and the attached disk images. */
export const realRepositoryPartitionsPortsV1=(free:()=>number|null,environment:NodeJS.ProcessEnv=process.env):RepositoryPartitionsPortsV1=>({...emergencyPortsV1(REPOSITORY_PARTITIONS_POLICY_V1,free,environment as Record<string,string|undefined>),...process.platform==="darwin"?{images:{run:systemImageRunV1}}:{}});

/** 🎫️ The own claims of one real run: `ports` stand in for the given ones, `busy` names the planned partitions another task has booked. */
type PartitionClaimsV1=Readonly<{ports:RepositoryPartitionsPortsV1;busy:ReadonlySet<string>;release():void}>;

/** 🎫️ Takes, without waiting, the exclusive lease of every planned partition: the one each build takes before it uses the store (`native-fixed-image:<store>`). So a build that is granted in the middle waits or finds the store gone, and never works in one that is being removed.
 * The own lease database is never read while it is held, because closing any descriptor of a file drops every POSIX lock the process has on it; when somebody else has it open too, the leases count as unknown and the partition stays.
 * A move looks again under the new name: when a program opened the store between the last look and the move, the store goes back to its name, or stays aside when that name is taken. Only after that second look the lease is released, so nobody waits for the removal itself.
 * Without a lease directory no build can hold a lease; the second look still applies.
 * @see https://www.sqlite.org/howtocorrupt.html#_posix_advisory_locks_canceled_by_a_separate_thread_doing_close_ */
async function claimPartitionsV1(root:string,ports:RepositoryPartitionsPortsV1,policy:EmergencyPolicyV1,planned:readonly string[],signal:AbortSignal):Promise<PartitionClaimsV1>{
 const base=join(root,policy.nativeRoot),directory=join(base,...policy.leasePartitionDirectory,...policy.leaseMountedDirectory),leasable=existsSync(directory),claims=new Map<string,ResourceLease>(),own=new Set<string>(),busy=new Set<string>();
 const release=():void=>{for(const lease of [...claims.values()].reverse())lease.release();claims.clear();};
 if(leasable)try{
  for(const{id,path}of policy.partitions.filter(row=>planned.includes(row.id)).map(row=>({id:row.id,path:join(base,...row.directory)})).sort((first,second)=>first.path<second.path?-1:1)){
   const resource=policy.leaseResourcePrefix+path;
   try{claims.set(path,await acquireResourceLease({directory,resource,mode:"exclusive",signal,timeoutMs:0}));own.add(basename(resourceLeasePathV1(directory,resource)));}
   catch{signal.throwIfAborted();busy.add(id);}
  }
 }catch(error){release();throw error;}
 const database=(path:string):string=>basename(path).replace(/-(?:journal|wal|shm)$/u,"");
 return{busy,release,ports:{...ports,
  open:()=>ports.open()?.filter(row=>!(ports.self.includes(row.pid)&&own.has(database(row.path))))??null,
  readKnown:path=>own.has(database(path))?null:ports.readKnown(path),
  rename:(from,to)=>{
   if(leasable&&!claims.has(from))throw Object.assign(new Error("partition not claimed"),{code:"SEMIO_PARTITION_UNCLAIMED"});
   const real=ports.realpath(from);
   ports.rename(from,to);
   ports.fresh();
   const open=ports.open();
   if(open===null||emergencyHoldersV1(open.filter(row=>row.fd==="cwd"||!policy.releaseCommands.includes(row.command)),[...new Set([from,real,to,ports.realpath(to)])],ports.self,true).length>0){
    if(!ports.exists(from))ports.rename(to,from);
    throw Object.assign(new Error("partition opened meanwhile"),{code:"SEMIO_PARTITION_OPENED"});
   }
   claims.get(from)?.release();claims.delete(from);
  }}};
}

/** 🧱️ The `repository-partitions` class, explicit like `implementation`: below the hard floor it sets aside and removes the rebuildable partitions the repository cache owner manages (products, nx, diagnostics) and the unit cache, but only what no live process holds and no live lease covers; a real run first detaches the own idle disk image of every partition it is about to take (`🧲️own-image`), which would otherwise read like somebody's use, and reports each one; no process is ever ended for space, also below the critical floor: the class hands the tier no process table, without which it ends nobody, and what somebody holds stays; a partition whose volume is still mounted after that is set aside until the next restart and frees nothing yet. A dry run lists what would go and changes nothing; every item advances the progress and the signal ends the class between items. Everything that stays is reported with its bytes and its reason (`partition-held`, `partition-leased`, ...). The same file of the fleet gate (`emergencyCollectV1`) does the work, so the gate and the class cannot disagree.
 * @see ../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.mjs
 * @see ./🧪️tests/🟦️.ts */
export async function collectRepositoryPartitionsV1(root:string,ports:RepositoryPartitionsPortsV1,options:Readonly<{dryRun:boolean;signal:AbortSignal;report?(line:string):void;advance?():void;nowMs?:number;deadlineMs?:number;policy?:EmergencyPolicyV1;floorBytes?:number;targetBytes?:number}>):Promise<FleetCollectClassOutcomeV1>{
 options.signal.throwIfAborted();
 const {floorBytes=REPOSITORY_PARTITIONS_FLOOR_V1.floorBytes,targetBytes=REPOSITORY_PARTITIONS_FLOOR_V1.targetBytes}=options,nowMs=options.nowMs??Date.now(),items:FleetCollectItemV1[]=[],keptItems:FleetCollectItemV1[]=[];
 const size=(bytes:number)=>`${Math.round(bytes/2**20)} MiB`;
 const policy=options.policy??REPOSITORY_PARTITIONS_POLICY_V1,deadline=options.deadlineMs??nowMs+DISK.collectMilliseconds,free=ports.free(),quiet=(used:EmergencyPortsV1):EmergencyPortsV1=>({...used,table:()=>null}),request={worktree:root,policy,prefix:REPOSITORY_PARTITIONS_FLOOR_V1.prefix,floorBytes,targetBytes,nowMs,deadline,cancelled:()=>options.signal.aborted};
 const keep=(id:string,bytes:number,reason:string)=>{keptItems.push({path:id,bytes,reason});options.report?.(fleetCollectBothV1("item.kept",{path:id,bytes:size(bytes),reason:fleetCollectBothV1(`reason.${reason}`)}));};
 const planned=options.dryRun||free===null||free>=floorBytes?[]:emergencyCollectV1({...request,dryRun:true},quiet(ports)).rows.filter(row=>row.state==="would-remove");
 const claims=await claimPartitionsV1(root,ports,policy,planned.map(row=>row.id),options.signal);
 let done:ReturnType<typeof emergencyCollectV1>;
 try{
  for(const row of planned)if(claims.busy.has(row.id))keep(row.id,row.bytes,"partition-leased");
  const claimed={...policy,partitions:policy.partitions.filter(row=>!claims.busy.has(row.id))},taken=planned.filter(row=>!claims.busy.has(row.id));
  if(taken.length>0&&ports.images!==undefined&&free!==null)for(const row of detachOwnImagesV1({root,policy:claimed,ports:claims.ports,images:ports.images,planned:taken,freeBytes:free,targetBytes,nowMs,deadlineMs:deadline,signal:options.signal}))options.report?.(ownImageLineV1(row));
  options.signal.throwIfAborted();
  done=emergencyCollectV1({...request,policy:claimed,dryRun:options.dryRun},quiet(claims.ports),row=>{
   const reason=reasonOf(row);
   if(row.state==="removed"||row.state==="would-remove"||row.state==="retained-mounted"){items.push({path:row.id,bytes:row.state==="retained-mounted"?0:row.state==="would-remove"?row.bytes:row.freedBytes,reason});options.report?.(fleetCollectBothV1(row.state==="would-remove"?"item.would-remove":"item.remove",{path:row.id,bytes:size(row.bytes),reason:fleetCollectBothV1(`reason.${reason}`)}));}
   else keep(row.id,row.bytes,reason);
   options.advance?.();
  });
 }finally{claims.release();}
 options.signal.throwIfAborted();
 if(!done.active){
  const free=ports.free(),row={path:"repository-partitions",bytes:0,reason:"partition-above-floor"};
  if(free!==null)options.report?.(fleetCollectBothV1("item.kept",{path:row.path,bytes:"0 MiB",reason:fleetCollectBothV1("reason.partition-above-floor")}));
  return{bytes:0,kept:group([row]),keptItems:[row],items:[]};
 }
 const bytes=items.reduce((sum,row)=>sum+row.bytes,0);
 return{bytes,kept:group(keptItems),keptItems:[...keptItems].sort((first,second)=>second.bytes-first.bytes||(first.path<second.path?-1:1)),items:[...items].sort((first,second)=>second.bytes-first.bytes||(first.path<second.path?-1:1))};
}
