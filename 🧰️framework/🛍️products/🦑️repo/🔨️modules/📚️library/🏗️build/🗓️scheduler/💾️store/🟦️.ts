import {closeSync,existsSync,fsyncSync,openSync,readFileSync,renameSync,truncateSync,writeFileSync} from "node:fs";
import {inspectWardenPauseV1,readWardenPauseV1,type WardenPauseInspectionV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⏸️pause/🟦️.ts";
import {hostWardenDirectoryV1,wardenProcessStartV1,wardenProcessStoppedV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {availableParallelism,homedir,loadavg,totalmem} from "node:os";
import {hostAvailableBytesV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import {isAbsolute,join,resolve} from "node:path";
import {hostFloorMegabytesV1,readHostCapacityPolicyV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import buildPolicy from "../../🔣️policy.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {SchedulerLockHolderSilentV1,decideLockV1,joinLockQueueV1,leaveLockQueueV1,listLockQueueV1,lockLinesV1,lockQueuedPidsV1,lockSilenceMsV1,lockHolderProcessMatchesV1,ownCommandV1,ownTokenV1,planLockQueueV1,readLockHolderV1,removeLockHolderV1,writeLockHolderV1,type SchedulerLockWaitV1} from "../🚦️queue/🟦️.ts";
import {applySchedulerEventV1,decideTickV1,emptySchedulerStateV1,schedulerSnapshotV1,type SchedulerEventV1,type SchedulerHostV1,type SchedulerPauseEvidenceV1,type SchedulerPolicyV1,type SchedulerSnapshotV1,type SchedulerStateV1,type SchedulerOwnerStateV1} from "../🟦️.ts";

const protocol=schema.definitions.StoreProtocol.const;

/** 💾 Single-writer event store of the scheduler on the local disk: a physical file lock, a snapshot plus an append-only NDJSON log with sequence numbers (a crash between snapshot and log truncation replays nothing twice), and lock-free reads.
 * @see ../🧬️schema/🔣️.json the closed event schema */
export type SchedulerTransactionV1<T>=Readonly<{events:readonly SchedulerEventV1[];result:T}>;
export type SchedulerStoreV1=Readonly<{
 policy:SchedulerPolicyV1;
 transact<T>(body:(state:SchedulerStateV1,at:number)=>SchedulerTransactionV1<T>,afterCommit?:(result:T)=>Promise<void>,operation?:string):Promise<T>;
 snapshot():Promise<SchedulerSnapshotV1>;
 now():number;
}>;
export type SchedulerStorePortsV1=Readonly<{now?:()=>number;host?:()=>SchedulerHostV1|Promise<SchedulerHostV1>;onEvents?:(events:readonly SchedulerEventV1[],state:SchedulerStateV1)=>void;sleep?:(milliseconds:number)=>Promise<void>;signal?:AbortSignal;onWait?:(wait:SchedulerLockWaitV1)=>void;inspectPause?:(subject:Readonly<{pid:number;start?:string}>,at:number)=>WardenPauseInspectionV1;onPauseInspection?:(row:Readonly<{ticket:string;pid:number;evidence:SchedulerPauseEvidenceV1}>)=>void}>;

/** 📍 Host-wide scheduler directory: the platform cache folder shared by every workspace and agent of the user. */
export function schedulerDirectoryV1(environment:Readonly<Record<string,string|undefined>>=process.env,platform:NodeJS.Platform=process.platform,home:string=homedir()):string{
 const override=environment[protocol.directoryEnvironment];if(override)return override;
 const base=platform==="darwin"?join(home,"Library","Caches"):platform==="win32"?environment.LOCALAPPDATA??join(home,"AppData","Local"):isAbsolute(environment.XDG_CACHE_HOME??"")?environment.XDG_CACHE_HOME!:join(home,".cache");
 return join(base,...protocol.directory);
}

/** 🌡️ Job budget of the host: the memory the host-capacity gate may give out at all (the memory above its free-memory floor, one rule for both gates), and the memory that is really available now.
 * @see ../../🌡️host-capacity/🟦️.ts */
export function defaultSchedulerHostV1():SchedulerHostV1{
 const totalMegabytes=Math.floor(totalmem()/2**20),available=hostAvailableBytesV1(),availableMegabytes=available===undefined?totalMegabytes:Math.floor(available/2**20);
 return{budgetMegabytes:Math.max(1,totalMegabytes-hostFloorMegabytesV1(readHostCapacityPolicyV1(buildPolicy.hostCapacity),{totalMegabytes})),availableMegabytes,loadPerCore:hostLoadPerCoreV1,pauseFor:wardenPauseFor};
}

/** 📈️ The one-minute load of the host per core (the runnable jobs every core has to share), unknown where the system keeps no load average. */
const hostLoadPerCoreV1=():number|undefined=>process.platform==="win32"?undefined:loadavg()[0]!/Math.max(1,availableParallelism());

const wardenPauseFor=(process:Readonly<{pid:number;start?:string}>,at:number)=>{
 try{return readWardenPauseV1(hostWardenDirectoryV1(),process,Math.max(at,Date.now()),wardenProcessStartV1,wardenProcessStoppedV1,Date.now);}catch{return undefined;}
};

type Persisted={n:number;state:SchedulerStateV1};
const pause=(milliseconds:number):Promise<void>=>new Promise(resolve=>setTimeout(resolve,milliseconds));

/** 🫀️ The state of the owner of a scheduler ticket for the tick of the store in `directory`: gone when its pid has no process or the process at the pid has another start than the ticket recorded (a reused pid), queued while it waits in the lock line (it cannot heartbeat then), alive otherwise. The start is read at most once per process and probe interval. */
export function schedulerOwnerStateV1(directory:string,start:(pid:number)=>string=wardenProcessStartV1,at:()=>number=Date.now):(process:Readonly<{pid:number;start?:string}>)=>SchedulerOwnerStateV1{
 const ownerStarts=new Map<number,{at:number;start:string}>();
 let queued:ReadonlySet<number>|undefined,queuedAt=-Infinity;
 return owner=>{
  if(owner.pid!==process.pid){try{process.kill(owner.pid,0);}catch(error){if((error as NodeJS.ErrnoException).code==="ESRCH")return"gone";}}
  if(owner.start!==undefined&&owner.start!==""&&owner.pid!==process.pid){
   const now=at(),hit=ownerStarts.get(owner.pid),seen=hit!==undefined&&now-hit.at<protocol.probeTtlMs?hit.start:start(owner.pid);
   if(hit===undefined||seen!==hit.start||now-hit.at>=protocol.probeTtlMs)ownerStarts.set(owner.pid,{at:now,start:seen});
   if(seen===""?false:seen!==owner.start)return"gone";
  }
  const now=at();if(queued===undefined||now-queuedAt>=protocol.lockPollMaxMs||now<queuedAt){queued=lockQueuedPidsV1(directory);queuedAt=now;}
  return queued.has(owner.pid)?"queued":"alive";
 };
}

/** 🏗️ Opens (creating when needed) the store in `directory`; `transact` samples the host, waits first come first served for the lock (cancellable, never by a fixed timeout), runs due expiries, the body, then admission, and appends the events of all three under the lock, which it releases before `afterCommit` runs.
 * @see ../🚦️queue/🟦️.ts the holder record and the wait queue */
export function createFileSchedulerStoreV1(directory:string,policy:SchedulerPolicyV1,ports:SchedulerStorePortsV1={}):SchedulerStoreV1{
 const now=ports.now??Date.now,sleep=ports.sleep??pause,baseHost=ports.host??defaultSchedulerHostV1,host=async():Promise<SchedulerHostV1>=>{const base=await baseHost();return base.ownerOf===undefined?{...base,ownerOf:schedulerOwnerStateV1(directory)}:base;},lock=resolve(directory,protocol.lock),snapshotFile=join(directory,protocol.checkpoint),logFile=join(directory,protocol.journal);
 const readSnapshot=():Persisted=>existsSync(snapshotFile)?JSON.parse(readFileSync(snapshotFile,"utf8")) as Persisted:{n:0,state:emptySchedulerStateV1()};
 const readLog=()=>{
  const rows:{n:number;event:SchedulerEventV1}[]=[];
  const bytes=existsSync(logFile)?readFileSync(logFile):Buffer.alloc(0);
  let valid=0;
  while(valid<bytes.length){
   const end=bytes.indexOf(10,valid),next=end<0?bytes.length:end+1;
   const line=bytes.toString("utf8",valid,end<0?bytes.length:end);
   if(line)try{const row=JSON.parse(line) as {n:number;e:SchedulerEventV1};rows.push({n:row.n,event:row.e});}catch{break;}
   valid=next;
  }
  return{rows,valid,torn:valid<bytes.length,separator:valid>0&&bytes[valid-1]!==10?"\n":""};
 };
 const load=(custody:"writer"|"reader")=>{
  for(;;){
   const first=readSnapshot(),journal=readLog(),rows=journal.rows.filter(row=>row.n>first.n);
   if(custody==="reader"&&readSnapshot().n!==first.n)continue;
   const state=first.state;let n=first.n;for(const row of rows){applySchedulerEventV1(policy,state,row.event);n=row.n;}
   return{persisted:{n,state},rows:rows.length,journal};
  }
 };
 const acquire=async(operation:string)=>{
  const {preparePersistentPhysicalLockV1}=await import("../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts");
  const signal=ports.signal,silenceMs=lockSilenceMsV1(policy.heartbeatTimeoutMs),self={pid:process.pid,token:ownTokenV1(),operation,command:ownCommandV1()};
  signal?.throwIfAborted();
  const backend=preparePersistentPhysicalLockV1(lock),name=joinLockQueueV1(directory,self);
  let budget:SchedulerHostV1|undefined,sampled=0,reported=0,lastPosition=0;const joined=Date.now();
  try{
   for(;;){
    signal?.throwIfAborted();
    const plan=planLockQueueV1(listLockQueueV1(directory),name);
    for(const dropped of plan.drop)leaveLockQueueV1(directory,dropped);
    let locked=false;
    if(plan.position===1){
     if(budget===undefined||Date.now()-sampled>=policy.pollMs){budget=await host();sampled=Date.now();signal?.throwIfAborted();}
     locked=backend.tryLock();
    }
    const at=Date.now(),holder=readLockHolderV1(directory);
    const pause=process.platform!=="win32"&&!locked&&holder?.alive===true&&at-holder.heartbeat>silenceMs&&lockHolderProcessMatchesV1(holder)
     ?wardenPauseFor({pid:holder.pid},at):undefined;
    const decision=decideLockV1({now:at,silenceMs,locked,position:plan.position,holder,pause});
    if(decision.action==="silent")throw new SchedulerLockHolderSilentV1(Number(decision.values.pid),Object.values(lockLinesV1("lockHolderSilent",decision.values)).join("\n"));
    if(decision.action==="take"){
     signal?.throwIfAborted();backend.verify();
     if(decision.key!==null)ports.onWait?.({key:"lockReclaimed",values:decision.values,line:lockLinesV1(decision.key,decision.values)});
     const row={...self,since:at,heartbeat:at};writeLockHolderV1(directory,row);leaveLockQueueV1(directory,name);
     return{budget:budget!,verify:()=>backend.verify(),beat:()=>writeLockHolderV1(directory,{...row,heartbeat:Date.now()}),release:()=>{try{removeLockHolderV1(directory);}finally{backend.close();}}};
    }
    if(at-joined>=protocol.lockProgressMs&&(plan.position!==lastPosition||at-reported>=protocol.lockProgressMs)){lastPosition=plan.position;reported=at;const key=holder===null?"lockWaitingNoHolder":"lockWaiting";ports.onWait?.({key,values:decision.values,line:lockLinesV1(key,decision.values)});}
    await sleep(Math.min(protocol.lockPollMaxMs,protocol.lockPollMs*Math.max(1,plan.position)));
   }
  }catch(error){try{leaveLockQueueV1(directory,name);}finally{backend.close();}throw error;}
 };
 const durableWrite=(path:string,data:string,flags:string):void=>{
  const file=openSync(path,flags,0o600);
  try{writeFileSync(file,data);fsyncSync(file);}finally{closeSync(file);}
 };
 const compact=(persisted:Persisted):void=>{const temporary=`${snapshotFile}.${process.pid}.tmp`;durableWrite(temporary,JSON.stringify(persisted),"w");renameSync(temporary,snapshotFile);durableWrite(logFile,"","w");};
 return{
  policy,now,
  async transact<T>(body:(state:SchedulerStateV1,at:number)=>SchedulerTransactionV1<T>,afterCommit?:(result:T)=>Promise<void>,operation:string="transact"):Promise<T>{
   const writer=await acquire(operation);
   let outcome:SchedulerTransactionV1<T>;
   try{
    const{persisted,rows,journal}=load("writer"),state=persisted.state,at=now(),budget=writer.budget,written:SchedulerEventV1[]=[],evidence=new Map<number,SchedulerPauseEvidenceV1>(),lost:Array<{ticket:string;pid:number;evidence:SchedulerPauseEvidenceV1}>=[];
    const inspect=ports.inspectPause??(ports.host===undefined?((subject:Readonly<{pid:number;start?:string}>,when:number)=>inspectWardenPauseV1(hostWardenDirectoryV1(),subject,Math.max(when,Date.now()),wardenProcessStartV1,wardenProcessStoppedV1,Date.now)):undefined);
    const tickHost=inspect===undefined?budget:{...budget,pauseFor:(subject:Readonly<{pid:number;start?:string}>,when:number)=>{try{const result=inspect(subject,when);evidence.set(subject.pid,result.kind==="accepted"?"accepted":result.reason);return result.kind==="accepted"?result.pause:undefined;}catch{evidence.set(subject.pid,"unreadable");return undefined;}}};
    writer.beat();
    let n=persisted.n;
    const record=(events:readonly SchedulerEventV1[]):void=>{for(const event of events){applySchedulerEventV1(policy,state,event);written.push(event);}};
    const tick=()=>{const events=decideTickV1(policy,state,at,tickHost).map(event=>{if(event.type!=="lost")return event;const job=state.jobs[state.ticketJob[event.ticket]!],subject=job?.tickets[event.ticket]?.process,proof=subject?evidence.get(subject.pid)??"unavailable":"unavailable";if(subject)lost.push({ticket:event.ticket,pid:subject.pid,evidence:proof});return {...event,pauseEvidence:proof};});record(events);};
    tick();
    outcome=body(state,at);record(outcome.events);tick();
    ports.signal?.throwIfAborted();writer.verify();
    if(written.length>0){
     if(journal.torn)truncateSync(logFile,journal.valid);
     durableWrite(logFile,journal.separator+written.map(event=>JSON.stringify({n:++n,e:event})).join("\n")+"\n","a");
     ports.onEvents?.(written,state);
     for(const row of lost)try{if(ports.onPauseInspection)ports.onPauseInspection(row);else process.stderr.write("[scheduler] lost pause evidence "+JSON.stringify(row)+"\n");}catch{}
    }
    if(rows+written.length>=policy.compactEveryEvents)compact({n,state});
   }finally{writer.release();}
   await afterCommit?.(outcome.result);
   return outcome.result;
  },
  async snapshot():Promise<SchedulerSnapshotV1>{const at=now();return schedulerSnapshotV1(policy,load("reader").persisted.state,at,await host());},
 };
}
