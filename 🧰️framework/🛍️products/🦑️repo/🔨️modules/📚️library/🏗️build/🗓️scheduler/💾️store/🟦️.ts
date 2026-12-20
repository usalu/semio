import {closeSync,existsSync,fsyncSync,openSync,readFileSync,readlinkSync,renameSync,truncateSync,writeFileSync} from "node:fs";
import {inspectWardenPauseV1,readWardenPauseV1,type WardenPauseInspectionV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⏸️pause/🟦️.ts";
import {hostWardenDirectoryV1,readHostWardenStateV1,wardenProcessStartV1,wardenProcessStoppedV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {HOST_WARDEN_POLICY_V1,hostWardenSheddingV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import {availableParallelism,homedir,loadavg,totalmem,uptime} from "node:os";
import {hostAvailableBytesV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import {isAbsolute,join,resolve} from "node:path";
import {hostFloorMegabytesV1,readHostCapacityPolicyV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {beginAdmissionWaitV1} from "../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import buildPolicy from "../../🔣️policy.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {SchedulerLockHolderSilentV1,decideLockV1,joinLockQueueV1,leaveLockQueueV1,listLockQueueV1,lockLinesV1,lockQueuedPidsV1,lockSilenceMsV1,lockHolderProcessMatchesV1,ownCommandV1,ownTokenV1,planLockQueueV1,readLockHolderV1,removeLockHolderV1,writeLockHolderV1,type SchedulerLockWaitV1} from "../🚦️queue/🟦️.ts";
import {applySchedulerEventV1,decideTickV1,emptySchedulerStateV1,schedulerLiveViewV1,schedulerSnapshotV1,type SchedulerEventV1,type SchedulerHostV1,type SchedulerPauseEvidenceV1,type SchedulerPolicyV1,type SchedulerSnapshotV1,type SchedulerStateV1,type SchedulerOwnerStateV1,type SchedulerProcessV1} from "../🟦️.ts";
import { refuseBuildV1, sayBuildV1 } from "../../📖️texts/🟦️.ts";

const protocol=schema.definitions.StoreProtocol.const;

/** 💾 Single-writer event store of the scheduler on the local disk: a physical file lock, a snapshot plus an append-only NDJSON log with sequence numbers (a crash between snapshot and log truncation replays nothing twice), and lock-free reads.
 * @see ../🧬️schema/🔣️.json the closed event schema */
export type SchedulerTransactionV1<T>=Readonly<{events:readonly SchedulerEventV1[];result:T}>;
export type SchedulerStoreV1=Readonly<{
 policy:SchedulerPolicyV1;
 transact<T>(body:(state:SchedulerStateV1,at:number)=>SchedulerTransactionV1<T>,afterCommit?:(result:T)=>Promise<void>|void,operation?:string,options?:SchedulerTransactOptionsV1):Promise<T>;
 snapshot():Promise<SchedulerSnapshotV1>;
 now():number;
}>;
/** 🔭️ `optimistic`: the body is a pure function of the state; when nothing is due and the body records no event, the answer comes from a consistent lock-free read and the writer lock is never taken. */
export type SchedulerTransactOptionsV1=Readonly<{optimistic?:boolean}>;
export type SchedulerMeasureV1=Readonly<{operation:string;path:"lock-free"|"locked";waitedMs:number;heldMs:number}>;
/** 🕰️ `clock`: the wall clock of the lock wait (progress reports, silence bound, holder record), injectable so a test advances it from `sleep` instead of waiting. */
export type SchedulerStorePortsV1=Readonly<{clock?:()=>number;onMeasure?:(row:SchedulerMeasureV1)=>void;now?:()=>number;host?:()=>SchedulerHostV1|Promise<SchedulerHostV1>;onEvents?:(events:readonly SchedulerEventV1[],state:SchedulerStateV1)=>void;sleep?:(milliseconds:number)=>Promise<void>;signal?:AbortSignal;onWait?:(wait:SchedulerLockWaitV1)=>void;inspectPause?:(subject:Readonly<{pid:number;start?:string}>,at:number)=>WardenPauseInspectionV1;onPauseInspection?:(row:Readonly<{ticket:string;pid:number;evidence:SchedulerPauseEvidenceV1}>)=>void}>;

/** 📍 Host-wide scheduler directory: the platform cache folder shared by every workspace and agent of the user. */
export function schedulerDirectoryV1(environment:Readonly<Record<string,string|undefined>>=process.env,platform:NodeJS.Platform=process.platform,home:string=homedir()):string{
 const override=environment[protocol.directoryEnvironment];if(override)return override;
 const base=platform==="darwin"?join(home,"Library","Caches"):platform==="win32"?environment.LOCALAPPDATA??join(home,"AppData","Local"):isAbsolute(environment.XDG_CACHE_HOME??"")?environment.XDG_CACHE_HOME!:join(home,".cache");
 return join(base,...protocol.directory);
}

/** 🌡️ Job budget of the host: the memory the host-capacity gate may give out at all (the memory above its free-memory floor, one rule for both gates), and the memory that is really available now.
 * @see ../../🌡️host-capacity/🟦️.ts */
export function defaultSchedulerHostV1(sampleAvailableBytes:()=>number|undefined=hostAvailableBytesV1):SchedulerHostV1{
 const totalMegabytes=Math.floor(totalmem()/2**20),available=sampleAvailableBytes(),availableMegabytes=available===undefined?null:Math.floor(available/2**20);
 return{budgetMegabytes:Math.max(1,totalMegabytes-hostFloorMegabytesV1(readHostCapacityPolicyV1(buildPolicy.hostCapacity),{totalMegabytes})),availableMegabytes,loadPerCore:hostLoadPerCoreV1,pauseFor:(subject,at)=>localSchedulerPidV1(subject)?wardenPauseFor(subject,at):undefined,shedding:wardenShedding()};
}

/** 📈️ The one-minute load of the host per core (the runnable jobs every core has to share), unknown where the system keeps no load average. */
const hostLoadPerCoreV1=():number|undefined=>process.platform==="win32"?undefined:loadavg()[0]!/Math.max(1,availableParallelism());

const wardenShedding=():boolean=>{
 try{return hostWardenSheddingV1(HOST_WARDEN_POLICY_V1,readHostWardenStateV1(),Date.now());}catch{return false;}
};

const wardenPauseFor=(process:Readonly<{pid:number;start?:string}>,at:number)=>{
 try{return readWardenPauseV1(hostWardenDirectoryV1(),process,Math.max(at,Date.now()),wardenProcessStartV1,wardenProcessStoppedV1,Date.now);}catch{return undefined;}
};

/** 💤️ The wall-clock instant the host last woke from sleep, `undefined` when it never slept while this store lived. A sleep is a wall clock that jumped over a clock that stood still asleep: the monotonic clock of the process stands still on macOS and Linux, the uptime counter stands still on Windows (`GetTickCount64`), and a platform that counts one of them through the sleep still stands still on the other, so the drift against the slowest source (`sleepDriftMs`, far above the one second resolution of the uptime) is the sleep. A wake is shared through `file` (atomic, the latest wins), so a process that started after it learns it too; reads of the file are cached for one probe interval. A host whose every clock counts through sleep shows no wake; its runners then heartbeat after it anyway.
 * @see ../🧬️schema/🔣️.json sleepDriftMs
 * @see ../🧪️tests/💤️sleep/🔣️.json */
export function hostAwakeSinceV1(file:string,wall:()=>number,sources:()=>readonly number[]=()=>[performance.now(),uptime()*1000]):()=>number|undefined{
 let last={wall:wall(),sources:sources()},woke:number|undefined,readAt=-Infinity;
 return()=>{
  const now=wall(),seen=sources(),drift=now-last.wall-Math.min(...seen.map((value,index)=>value-(last.sources[index]??value)));last={wall:now,sources:seen};
  if(drift>=protocol.sleepDriftMs){woke=now;try{const temporary=`${file}.${process.pid}.tmp`;writeFileSync(temporary,JSON.stringify({atMs:now}));renameSync(temporary,file);}catch{}readAt=now;return woke;}
  if(now-readAt>=protocol.probeTtlMs||now<readAt){readAt=now;try{const shared=(JSON.parse(readFileSync(file,"utf8")) as {atMs?:unknown}).atMs;if(typeof shared==="number"&&Number.isFinite(shared)&&shared<=now&&(woke===undefined||shared>woke))woke=shared;}catch{}}
  return woke;
 };
}

/** 🧭️ Reads the Linux PID namespace that gives a scheduler ticket's PID its meaning. */
export function schedulerPidNamespaceV1():string|undefined{
 if(process.platform!=="linux")return undefined;
 try{return /^pid:\[([1-9][0-9]{0,19})\]$/u.exec(readlinkSync("/proc/self/ns/pid"))?.[1];}
 catch{return undefined;}
}

function localSchedulerPidV1(owner:SchedulerProcessV1,namespace=schedulerPidNamespaceV1()):boolean{
 return process.platform!=="linux"||namespace!==undefined&&owner.pidNamespace===namespace;
}

type Persisted={n:number;state:SchedulerStateV1};
const pause=(milliseconds:number):Promise<void>=>new Promise(resolve=>setTimeout(resolve,milliseconds));

/** 🫀️ The state of the owner of a scheduler ticket for the tick of the store in `directory`: gone when its pid has no process or the process at the pid has another start than the ticket recorded (a reused pid), unknown when Linux PID namespace custody cannot be verified, queued while it waits in the lock line (it cannot heartbeat then), alive otherwise. The start of a pid is read at most once per `probeTtlMs` (a gone process is found by the cheap existence check on every call), and the resolver of a store lives as long as the store, so a heartbeat poll never spawns a process per ticket. */
export function schedulerOwnerStateV1(directory:string,start:(pid:number)=>string=wardenProcessStartV1,at:()=>number=Date.now,probeTtlMs:number=protocol.probeTtlMs,stopped:(pid:number)=>boolean=wardenProcessStoppedV1):(process:SchedulerProcessV1)=>SchedulerOwnerStateV1|undefined{
 const ownerStarts=new Map<number,{at:number;start:string}>(),ownerStops=new Map<number,{at:number;stopped:boolean}>();
 const namespace=schedulerPidNamespaceV1();
 let queued:ReadonlySet<number>|undefined,queuedAt=-Infinity;
 return owner=>{
  if(!localSchedulerPidV1(owner,namespace))return undefined;
  if(owner.pid!==process.pid){try{process.kill(owner.pid,0);}catch(error){if((error as NodeJS.ErrnoException).code==="ESRCH")return"gone";}}
  if(owner.start!==undefined&&owner.start!==""&&owner.pid!==process.pid){
   const now=at(),hit=ownerStarts.get(owner.pid),seen=hit!==undefined&&now-hit.at<probeTtlMs?hit.start:start(owner.pid);
   if(hit===undefined||seen!==hit.start||now-hit.at>=probeTtlMs)ownerStarts.set(owner.pid,{at:now,start:seen});
   if(seen===""?false:seen!==owner.start)return"gone";
  }
  const now=at();if(queued===undefined||now-queuedAt>=protocol.lockPollMaxMs||now<queuedAt){queued=lockQueuedPidsV1(directory);queuedAt=now;}
  if(queued.has(owner.pid))return"queued";
  if(owner.pid!==process.pid){
   const hit=ownerStops.get(owner.pid),fresh=hit!==undefined&&now-hit.at<probeTtlMs&&now>=hit.at,seen=fresh?hit.stopped:(()=>{try{return stopped(owner.pid);}catch{return false;}})();
   if(!fresh)ownerStops.set(owner.pid,{at:now,stopped:seen});
   if(seen)return"stopped";
  }
  return"alive";
 };
}

/** 🏗️ Opens (creating when needed) the store in `directory`; `transact` samples the host, waits first come first served for the lock (cancellable, never by a fixed timeout), runs due expiries, the body, then admission, and appends the events of all three under the lock, which it releases before `afterCommit` runs.
 * @see ../🚦️queue/🟦️.ts the holder record and the wait queue */
export function createFileSchedulerStoreV1(directory:string,policy:SchedulerPolicyV1,ports:SchedulerStorePortsV1={}):SchedulerStoreV1{
 const now=ports.now??Date.now,clock=ports.clock??Date.now,sleep=ports.sleep??pause,baseHost=ports.host??defaultSchedulerHostV1,ownerOf=schedulerOwnerStateV1(directory,wardenProcessStartV1,Date.now,Math.floor(policy.heartbeatTimeoutMs/protocol.heartbeatJournalDivisor)),host=async():Promise<SchedulerHostV1>=>{const base=await baseHost(),awake=awakeSince(),withAwake=awake===undefined||base.awakeSinceMs!==undefined?base:{...base,awakeSinceMs:awake};return withAwake.ownerOf===undefined?{...withAwake,ownerOf}:withAwake;},lock=resolve(directory,protocol.lock),snapshotFile=join(directory,protocol.checkpoint),logFile=join(directory,protocol.journal);
 const awakeSince=hostAwakeSinceV1(join(directory,protocol.awake),()=>Date.now());
 const readSnapshot=():Persisted=>existsSync(snapshotFile)?JSON.parse(readFileSync(snapshotFile,"utf8")) as Persisted:{n:0,state:emptySchedulerStateV1()};
 const readLog=()=>{
  const rows:{n:number;event:SchedulerEventV1}[]=[];
  const bytes=existsSync(logFile)?readFileSync(logFile):Buffer.alloc(0);
  let valid=0;
  while(valid<bytes.length){
   const end=bytes.indexOf(10,valid),next=end<0?bytes.length:end+1;
   const line=bytes.toString("utf8",valid,end<0?bytes.length:end);
   if(line){
    let row:{n:number;e:SchedulerEventV1};
    try{row=JSON.parse(line);}catch(error){if(end<0)break;throw error;}
    const previous=rows.at(-1);
    if(!Number.isSafeInteger(row.n)||row.n<1||previous&&row.n!==previous.n+1)throw refuseBuildV1("invalid","scheduler.invalid-scheduler-journal-sequence");
    rows.push({n:row.n,event:row.e});
   }
   valid=next;
  }
  return{rows,valid,torn:valid<bytes.length,separator:valid>0&&bytes[valid-1]!==10?"\n":""};
 };
 const load=(custody:"writer"|"reader")=>{
  for(;;){
   const first=readSnapshot(),journal=readLog(),rows=journal.rows.filter(row=>row.n>first.n);
   if(custody==="reader"&&readSnapshot().n!==first.n)continue;
   const state=first.state;let n=first.n;for(const row of rows){if(row.n!==n+1)throw refuseBuildV1("failed","scheduler.missing-scheduler-journal-record");applySchedulerEventV1(policy,state,row.event);n=row.n;}
   return{persisted:{n,state},rows:rows.length,journal};
  }
 };
 const warm=(budget:SchedulerHostV1):void=>{
  if(budget.ownerOf===undefined)return;
  try{for(const job of Object.values(load("reader").persisted.state.jobs))for(const row of Object.values(job.tickets))if(row.state==="live"&&row.process!==undefined)budget.ownerOf(row.process);}catch{}
 };
 const acquire=async(operation:string)=>{
  const {preparePersistentPhysicalLockV1}=await import("../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts");
  const signal=ports.signal,silenceMs=lockSilenceMsV1(policy.heartbeatTimeoutMs),self={pid:process.pid,token:ownTokenV1(),operation,command:ownCommandV1()};
  signal?.throwIfAborted();
  const backend=preparePersistentPhysicalLockV1(lock),name=joinLockQueueV1(directory,self);
  let budget:SchedulerHostV1|undefined,sampled=0,reported=0,lastPosition=0;const joined=clock(),endAdmissionWait=beginAdmissionWaitV1();
  try{
   for(;;){
    signal?.throwIfAborted();
    const plan=planLockQueueV1(listLockQueueV1(directory),name);
    for(const dropped of plan.drop)leaveLockQueueV1(directory,dropped);
    let locked=false;
    if(plan.position<=2&&(budget===undefined||clock()-sampled>=policy.pollMs)){budget=await host();sampled=clock();warm(budget);signal?.throwIfAborted();}
    if(plan.position===1)locked=backend.tryLock("exclusive");
    const at=clock(),holder=readLockHolderV1(directory);
    const pause=process.platform!=="win32"&&!locked&&holder?.alive===true&&at-holder.heartbeat>silenceMs&&lockHolderProcessMatchesV1(holder)
     ?wardenPauseFor({pid:holder.pid},at):undefined;
    const decision=decideLockV1({now:at,silenceMs,locked,position:plan.position,holder,pause});
    if(decision.action==="silent")throw new SchedulerLockHolderSilentV1(Number(decision.values.pid),Object.values(lockLinesV1("lockHolderSilent",decision.values)).join("\n"));
    if(decision.action==="take"){
     signal?.throwIfAborted();backend.verify();
     if(decision.key!==null)ports.onWait?.({key:"lockReclaimed",values:decision.values,line:lockLinesV1(decision.key,decision.values)});
     const row={...self,since:at,heartbeat:at};writeLockHolderV1(directory,row);leaveLockQueueV1(directory,name);
     return{budget:budget!,verify:()=>backend.verify(),beat:()=>writeLockHolderV1(directory,{...row,heartbeat:clock()}),release:()=>{try{removeLockHolderV1(directory);}finally{backend.close();}}};
    }
    if(at-joined>=protocol.lockProgressMs&&(plan.position!==lastPosition||at-reported>=protocol.lockProgressMs)){lastPosition=plan.position;reported=at;const key=holder===null?"lockWaitingNoHolder":"lockWaiting";ports.onWait?.({key,values:decision.values,line:lockLinesV1(key,decision.values)});}
    await sleep(Math.min(protocol.lockPollMaxMs,protocol.lockPollMs*Math.max(1,plan.position)));
   }
  }catch(error){try{leaveLockQueueV1(directory,name);}finally{backend.close();}throw error;}finally{endAdmissionWait();}
 };
 const durableWrite=(path:string,data:string,flags:string):void=>{
  const file=openSync(path,flags,0o600);
  try{writeFileSync(file,data);fsyncSync(file);}finally{closeSync(file);}
 };
 const compact=(persisted:Persisted):void=>{const temporary=`${snapshotFile}.${process.pid}.tmp`;durableWrite(temporary,JSON.stringify(persisted),"w");renameSync(temporary,snapshotFile);durableWrite(logFile,"","w");};
 type Body<T>=(state:SchedulerStateV1,at:number)=>SchedulerTransactionV1<T>;
 const evaluate=<T>(state:SchedulerStateV1,at:number,budget:SchedulerHostV1,body:Body<T>)=>{
  const written:SchedulerEventV1[]=[],evidence=new Map<string,SchedulerPauseEvidenceV1>(),lost:Array<{ticket:string;pid:number;evidence:SchedulerPauseEvidenceV1}>=[];
    const inspect=ports.inspectPause??(ports.host===undefined?((subject:SchedulerProcessV1,when:number)=>localSchedulerPidV1(subject)?inspectWardenPauseV1(hostWardenDirectoryV1(),subject,Math.max(when,Date.now()),wardenProcessStartV1,wardenProcessStoppedV1,Date.now):undefined):undefined);
    const evidenceKey=(subject:SchedulerProcessV1):string=>JSON.stringify([subject.pidNamespace,subject.pid,subject.start]);
    const tickHost=inspect===undefined?budget:{...budget,pauseFor:(subject:SchedulerProcessV1,when:number)=>{const key=evidenceKey(subject);try{const result=inspect(subject,when);if(result===undefined)return undefined;evidence.set(key,result.kind==="accepted"?"accepted":result.reason);return result.kind==="accepted"?result.pause:undefined;}catch{evidence.set(key,"unreadable");return undefined;}}};
    const record=(events:readonly SchedulerEventV1[]):void=>{for(const event of events){applySchedulerEventV1(policy,state,event);written.push(event);}};
    const tick=()=>{const events=decideTickV1(policy,state,at,tickHost).map(event=>{if(event.type!=="lost")return event;const job=state.jobs[state.ticketJob[event.ticket]!],subject=job?.tickets[event.ticket]?.process,proof=subject?evidence.get(evidenceKey(subject))??"unavailable":"unavailable";if(subject)lost.push({ticket:event.ticket,pid:subject.pid,evidence:proof});return {...event,pauseEvidence:proof};});record(events);};
    tick();
    const outcome=body(state,at);record(outcome.events);tick();
    return{outcome,written,lost};
 };
 return{
  policy,now,
  async transact<T>(body:Body<T>,afterCommit?:(result:T)=>Promise<void>|void,operation:string="transact",options:SchedulerTransactOptionsV1={}):Promise<T>{
   if(options.optimistic===true){
    const began=performance.now(),budget=await host();
    const{persisted}=load("reader"),{outcome,written}=evaluate(persisted.state,now(),budget,body);
    if(written.length===0){ports.onMeasure?.({operation,path:"lock-free",waitedMs:0,heldMs:performance.now()-began});await afterCommit?.(outcome.result);return outcome.result;}
   }
   const began=performance.now(),writer=await acquire(operation),acquired=performance.now();
   let outcome:SchedulerTransactionV1<T>;
   try{
    const{persisted,rows,journal}=load("writer"),state=persisted.state;
    writer.beat();
    const evaluated=evaluate(state,now(),writer.budget,body),{written,lost}=evaluated;outcome=evaluated.outcome;
    let n=persisted.n;
    ports.signal?.throwIfAborted();writer.verify();
    if(written.length>0){
     if(journal.torn)truncateSync(logFile,journal.valid);
     durableWrite(logFile,journal.separator+written.map(event=>JSON.stringify({n:++n,e:event})).join("\n")+"\n","a");
     ports.onEvents?.(written,state);
     for(const row of lost)try{if(ports.onPauseInspection)ports.onPauseInspection(row);else sayBuildV1("scheduler.scheduler-lost-pause-evidence",{detail:JSON.stringify(row)});}catch{}
    }
    if(rows+written.length>=policy.compactEveryEvents)compact({n,state});
   }finally{writer.release();ports.onMeasure?.({operation,path:"locked",waitedMs:acquired-began,heldMs:performance.now()-acquired});}
   await afterCommit?.(outcome.result);
   return outcome.result;
  },
  async snapshot():Promise<SchedulerSnapshotV1>{const at=now(),current=await host();return schedulerSnapshotV1(policy,schedulerLiveViewV1(policy,load("reader").persisted.state,at,current),at,current);},
 };
}
