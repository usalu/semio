import{fleetCollectBothV1,FLEET_COLLECT_POLICY_V1,type FleetCollectClassOutcomeV1,type FleetCollectItemV1,type FleetCollectKeptV1}from"../🟦️.ts";
import{formatDiskBytesV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/💽️disk/🟦️.ts";
import{HOST_WARDEN_TABLES_V1,classifyWardenSubjectsV1,discoverWardenWorkspacesV1,planWardenSignalsV1,type HostWardenRowV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";

const L=FLEET_COLLECT_POLICY_V1.leakedProcesses,reapers=new RegExp(L.reapers,"u"),servers=new RegExp(L.servers,"u"),launchers=new RegExp(L.launchers,"u");

/** 🧟️ The declared rule of the leaked-process class: the kinds of repository work it may end, what counts as a reaper, the age and size limits and the grace of a termination. */
export const LEAKED_PROCESS_POLICY_V1=L;
/** 🧟️ Why a process tree stays or goes; the only `remove` reason is `owner-gone`, `terminate-failed` marks a tree that survived its termination, `limit` a tree left for the next request after `maximumTerminated` ended. */
export type LeakedProcessReasonV1="self"|"kind-kept"|"owner-alive"|"grants-unknown"|"granted"|"identity-unknown"|"young"|"small"|"limit"|"owner-gone"|"capacity-stranded"|"terminate-failed";
/** 🧟️ What is known about the top process of one tree of repository work: it is this collection or an ancestor of it, its kind is a collectable one, no living process waits for it (its parent is a reaper, init or gone), a live capacity grant covers a process of the tree (`null` = the grants cannot be read), its creation time is readable, its age and its resident memory. */
export type LeakedProcessFactsV1=Readonly<{self:boolean;listed:boolean;orphaned:boolean;granted:boolean|null;identified:boolean;ageMs:number;kilobytes:number;stranded?:boolean}>;
export type LeakedProcessVerdictV1=Readonly<{action:"remove"|"keep";reason:LeakedProcessReasonV1}>;

/** 🧟️ The decision table, first matching row wins: this collection and its ancestors are never ended, a kind outside the declared list stays, a process some living process still waits for stays (only a process that was reparented to init or a reaper has lost its owner), unreadable grants keep it, a live grant covers it, an unreadable creation time keeps it (a reused pid must never be signalled), younger than the age limit stays, smaller than the size limit stays, then it is removable as `owner-gone`. Pure.
 * @see ./🧪️tests/🟦️.ts */
export function decideLeakedProcessV1(facts:LeakedProcessFactsV1,policy:typeof L=L):LeakedProcessVerdictV1{
 const keep=(reason:LeakedProcessReasonV1):LeakedProcessVerdictV1=>({action:"keep",reason});
 if(facts.self)return keep("self");
 if(!facts.listed)return keep("kind-kept");
 if(!facts.orphaned&&facts.stranded!==true)return keep("owner-alive");
 if(facts.granted===null)return keep("grants-unknown");
 if(facts.granted)return keep("granted");
 if(!facts.identified)return keep("identity-unknown");
 if(facts.ageMs<policy.minimumAgeMilliseconds)return keep("young");
 if(facts.kilobytes<policy.minimumKilobytes)return keep("small");
 return{action:"remove",reason:facts.orphaned?"owner-gone":"capacity-stranded"};
}

/** 🧟️ Whether the parent of a process is no living owner: it is init, it is gone from the table, or it is a reaper (`systemd --user`, `launchd`, `init`, ...), which adopts every process whose real parent ended. Pure. */
export function leakedProcessOrphanedV1(parent:number,parentCommand:string|undefined):boolean{
 return parent<=1||parentCommand===undefined||reapers.test(parentCommand);
}

/** 🧟️ The parent that decides whether a stdio server has lost its client: the first ancestor that is no `repo` launcher, since a launcher left behind only forwards the pipes of the session that started it. Pure. */
export function leakedServerOwnerV1(parent:number,rows:ReadonlyMap<number,HostWardenRowV1>):number{
 const seen=new Set<number>();
 let at=parent;
 for(let row=rows.get(at);at>1&&row!==undefined&&launchers.test(row.command)&&!seen.has(at);row=rows.get(at)){seen.add(at);at=row.parent;}
 return at;
}

/** 🧟️ What the scan asks of the machine; tests replace each. `table` answers the process table (`null` when it cannot be read), `grants` the pids that hold a live capacity grant (`null` when unknown), `protect` the command fragments the operator protects, `startOf` the creation time of a process in ms (`undefined` when unreadable), `self` the pid of this collection and its ancestors and `terminate` ends one tree whose root is pinned by pid and creation time (`true` when the root is gone afterwards). */
export type LeakedProcessPortsV1=Readonly<{now():number;table():readonly HostWardenRowV1[]|null;grants():readonly number[]|null;queue?():ReadonlyMap<number,number>|null;protect():readonly string[];startOf(pid:number):number|undefined;self():ReadonlySet<number>;terminate(target:Readonly<{pid:number;startMs:number;kind:string}>,signal?:AbortSignal):Promise<boolean>}>;
export type LeakedProcessRowV1=Readonly<{path:string;pid:number;kind:string;bytes:number;processes:number;ageMs:number;startMs:number|undefined}&LeakedProcessVerdictV1>;

/** 🧟️ Finds the trees of repository work in the process table (the subjects of the host warden, so exactly what the memory warden manages: processes the repo started, never a foreign process) whose top process is of a collectable kind, and judges each with the decision table. Only the top of a tree is judged: what runs below it dies with it and its memory is counted with it. A read only; nothing is signalled here. `known` is false when the table cannot be read.
 * @see ./🧪️tests/🟦️.ts */
export function scanLeakedProcessesV1(root:string,ports:LeakedProcessPortsV1):Readonly<{rows:readonly LeakedProcessRowV1[];known:boolean;trees:number}>{
 const table=ports.table();
 if(table===null)return Object.freeze({rows:Object.freeze([]),known:false,trees:0});
 const byPid=new Map(table.map(row=>[row.pid,row] as const)),subjects=classifyWardenSubjectsV1(table,HOST_WARDEN_TABLES_V1,{protect:ports.protect(),workspaces:discoverWardenWorkspacesV1(table,[root]),nowMs:ports.now()}),subjectPids=new Set(subjects.map(subject=>subject.pid));
 const below=(pid:number):boolean=>{const seen=new Set<number>();for(let at=byPid.get(pid)?.parent;at!==undefined&&at>1&&!seen.has(at);at=byPid.get(at)?.parent){if(subjectPids.has(at))return true;seen.add(at);}return false;};
 const self=ports.self(),grants=ports.grants(),queue=ports.queue?.()??null,rows:LeakedProcessRowV1[]=[];
 let trees=0;
 for(const subject of subjects){
  if(below(subject.pid))continue;
  trees++;
  const row=byPid.get(subject.pid)!,plan=planWardenSignalsV1(table,{pid:subject.pid,scope:"tree"},HOST_WARDEN_TABLES_V1,self),members=new Set(plan),kilobytes=plan.reduce((sum,pid)=>sum+(byPid.get(pid)?.memoryKilobytes??0),0),startMs=ports.startOf(subject.pid);
  const server=servers.test(row.command),owner=server?leakedServerOwnerV1(row.parent,byPid):row.parent;
  const verdict=decideLeakedProcessV1({self:self.has(subject.pid),listed:server||(L.kinds as readonly string[]).includes(subject.kind),orphaned:leakedProcessOrphanedV1(owner,byPid.get(owner)?.command),granted:grants===null?null:grants.some(pid=>members.has(pid)),identified:startMs!==undefined,ageMs:subject.elapsedSeconds*1000,kilobytes,stranded:queue!==null&&[...members].some(pid=>{const arrived=queue.get(pid);return arrived!==undefined&&ports.now()-arrived>=L.strandedWaitMilliseconds;})});
  rows.push(Object.freeze({path:`${subject.kind} ${subject.pid}: ${row.command.replace(/\s+/gu," ").slice(0,120)}`,pid:subject.pid,kind:subject.kind,bytes:kilobytes*1024,processes:plan.length,ageMs:subject.elapsedSeconds*1000,startMs,...verdict}));
 }
 return Object.freeze({rows:Object.freeze(rows.sort((first,second)=>first.pid-second.pid)),known:true,trees});
}

/** 🧟️ The collector of the class `leaked-processes`: scans, then ends every tree the table releases (or, in a dry run, only counts it) with the grace the policy declares, at most `maximumTerminated` per request, each tree pinned by pid and creation time so a reused pid is never signalled. Answers the resident bytes of the trees that ended (a dry run: that would end), what was kept grouped by reason and one by one (largest first) and the ended trees (largest first). Never a process the repository did not start, never one whose owner lives, never one a live capacity grant covers.
 * @see ./🧪️tests/🟦️.ts */
export async function collectLeakedProcessesV1(root:string,ports:LeakedProcessPortsV1,options:Readonly<{dryRun:boolean;signal?:AbortSignal;report?(line:string):void}>):Promise<FleetCollectClassOutcomeV1>{
 const scan=scanLeakedProcessesV1(root,ports);
 if(!scan.known)throw Error(fleetCollectBothV1("refusal.failed",{class:"leaked-processes",message:"process table / Prozesstabelle"}));
 const kept=new Map<string,{count:number;bytes:number}>(),items:FleetCollectItemV1[]=[],keptItems:FleetCollectItemV1[]=[];
 let bytes=0,ended=0;
 const keep=(reason:string,row:Readonly<{path:string;bytes:number}>):void=>{const group=kept.get(reason)??{count:0,bytes:0};kept.set(reason,{count:group.count+1,bytes:group.bytes+row.bytes});keptItems.push({path:row.path,bytes:row.bytes,reason});};
 options.report?.(fleetCollectBothV1("item.scan-processes",{count:scan.trees,orphans:scan.rows.filter(row=>!(["self","kind-kept","owner-alive"] as readonly string[]).includes(row.reason)).length}));
 for(const row of scan.rows){
  options.signal?.throwIfAborted();
  if(row.action==="keep"){keep(row.reason,row);continue;}
  const values={path:row.path,bytes:formatDiskBytesV1(row.bytes),reason:fleetCollectBothV1(`reason.${row.reason}`)};
  if(ended>=L.maximumTerminated){keep("limit",row);continue;}
  if(options.dryRun){ended++;bytes+=row.bytes;items.push({path:row.path,bytes:row.bytes,reason:row.reason});options.report?.(fleetCollectBothV1("item.would-remove",values));continue;}
  try{
   if(!await ports.terminate({pid:row.pid,startMs:row.startMs!,kind:row.kind},options.signal)){keep("terminate-failed",row);options.report?.(fleetCollectBothV1("item.failed",{path:row.path,message:fleetCollectBothV1("reason.terminate-failed")}));continue;}
   ended++;bytes+=row.bytes;items.push({path:row.path,bytes:row.bytes,reason:row.reason});options.report?.(fleetCollectBothV1("item.remove",values));
  }catch(error){if(options.signal?.aborted===true)throw error;keep("terminate-failed",row);options.report?.(fleetCollectBothV1("item.failed",{path:row.path,message:String((error as Error)?.message??error).slice(0,200)}));}
 }
 const grouped:FleetCollectKeptV1[]=[...kept].map(([reason,row])=>({reason,...row})).sort((first,second)=>second.bytes-first.bytes||(first.reason<second.reason?-1:1));
 return{bytes,kept:grouped,keptItems:keptItems.sort((first,second)=>second.bytes-first.bytes||(first.path<second.path?-1:1)),items:items.sort((first,second)=>second.bytes-first.bytes||(first.path<second.path?-1:1))};
}
