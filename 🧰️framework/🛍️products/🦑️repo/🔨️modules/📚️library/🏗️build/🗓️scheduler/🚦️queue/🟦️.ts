import {elapsedOutsideWardenPauseV1,type WardenPauseTimingV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⏸️pause/🟦️.ts";
import {readWindowsProcessCreationTicksNativeV1} from "../../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🪟️native/🟦️.ts";
import {spawnSync} from "node:child_process";
import {mkdirSync,readFileSync,readdirSync,renameSync,unlinkSync,writeFileSync} from "node:fs";
import {join,sep} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {schedulerTextV1} from "../🟦️.ts";

const protocol=schema.definitions.StoreProtocol.const;

/** 🪪️ The record the holder of the scheduler lock keeps in `holder.json`: process id, process start token (defeats pid reuse), what it does, since when, and its last sign of life (epoch milliseconds).
 * @see ../🧬️schema/🔣️.json StoreProtocol */
export type LockHolderV1=Readonly<{pid:number;token:string;operation:string;command:string;since:number;heartbeat:number}>;
export type LockEntryV1=Readonly<{name:string;alive:boolean}>;
export type LockQueuePlanV1=Readonly<{drop:readonly string[];position:number}>;
export type LockDecisionV1=Readonly<{action:"take"|"wait"|"silent";key:"lockWaiting"|"lockWaitingNoHolder"|"lockReclaimed"|"lockHolderSilent"|null;values:Readonly<Record<string,string|number>>}>;
export type LockDecisionInputV1=Readonly<{now:number;silenceMs:number;locked:boolean;position:number;holder:(LockHolderV1&{alive:boolean})|null;pause?:WardenPauseTimingV1}>;
export type SchedulerLockWaitV1=Readonly<{key:"lockWaiting"|"lockWaitingNoHolder"|"lockReclaimed";values:Readonly<Record<string,string|number>>;line:Readonly<{en:string;de:string}>}>;

/** 🚨️ A live holder that has shown no sign of life for longer than the silence bound; it is never stopped, the caller decides. */
export class SchedulerLockHolderSilentV1 extends Error{
 readonly pid:number;
 constructor(pid:number,message:string){super(message);this.name="SchedulerLockHolderSilentV1";this.pid=pid;}
}

/** 🧮️ The silence bound: a share of the heartbeat timeout, so a waiter errors before its own ticket would be declared lost. */
export const lockSilenceMsV1=(heartbeatTimeoutMs:number):number=>Math.floor(heartbeatTimeoutMs/protocol.holderSilenceDivisor);

/** 🧬️ Whether the process a record names is still the same process: no process is dead, a different start token is a reused pid. */
export function lockOwnerAliveV1(recordToken:string,probe:string|undefined):boolean{
 return probe!==undefined&&(probe===recordToken||probe==="unknown"||recordToken==="unknown");
}

/** 🚶️ First come, first served: the waiters in name order, the dead ones dropped, and the position of `self`. */
export function planLockQueueV1(entries:readonly LockEntryV1[],self:string):LockQueuePlanV1{
 const sorted=[...entries].sort((a,b)=>a.name<b.name?-1:a.name>b.name?1:0),live=sorted.filter(entry=>entry.alive||entry.name===self);
 return{drop:sorted.filter(entry=>!entry.alive&&entry.name!==self).map(entry=>entry.name),position:live.findIndex(entry=>entry.name===self)+1};
}

/** ⚖️ What a waiter does after it tried the lock (only the first in line tries): take it (reclaiming a record a dead holder left), wait with a progress line, or report a live holder that is silent. */
export function decideLockV1(input:LockDecisionInputV1):LockDecisionV1{
 const holder=input.holder,values={pid:holder?.pid??"?",operation:holder?.operation??"?",command:holder?.command??"?",seconds:holder===null?0:Math.floor(Math.max(0,input.now-holder.since)/1000),position:input.position};
 if(input.locked)return{action:"take",key:holder===null?null:"lockReclaimed",values};
 if(holder?.alive===true){
  const elapsed=elapsedOutsideWardenPauseV1(holder.heartbeat,input.now,input.silenceMs+1,input.pause);
  if(elapsed>input.silenceMs)return{action:"silent",key:"lockHolderSilent",values:{...values,seconds:Math.floor(elapsed/1000)}};
 }
 return{action:"wait",key:holder===null?"lockWaitingNoHolder":"lockWaiting",values};
}

/** 🗣️ The decision in both languages. */
export function lockLinesV1(key:string,values:Readonly<Record<string,string|number>>):Readonly<{en:string;de:string}>{
 return{en:schedulerTextV1("en",key,values),de:schedulerTextV1("de",key,values)};
}

function startTokenV1(pid:number):string|undefined{
 try{
  if(process.platform==="linux"){
   try{const stat=readFileSync(`/proc/${pid}/stat`,"utf8");return stat.slice(stat.lastIndexOf(")")+2).split(" ")[19];}
   catch(error){return(error as NodeJS.ErrnoException).code==="ENOENT"?undefined:"unknown";}
  }
  if(process.platform==="win32"){
   const creation=readWindowsProcessCreationTicksNativeV1(pid);
   if(creation!==undefined)return creation.toString();
  }
  const run=process.platform==="win32"?spawnSync("powershell",["-NoProfile","-Command",`(Get-Process -Id ${pid}).StartTime.ToFileTimeUtc()`],{encoding:"utf8"}):spawnSync("ps",["-o","lstart=","-p",String(pid)],{encoding:"utf8",env:{...process.env,LC_ALL:"C"}});
  if(run.error)return"unknown";
  return run.stdout.trim()||undefined;
 }catch{return"unknown";}
}
const probes=new Map<number,{at:number;token:string|undefined}>();
let own:string|undefined;

/** 🔎️ The start token of a process (`undefined`: no such process, `"unknown"`: the host could not tell), cached briefly. */
export function probeProcessV1(pid:number,at:number=Date.now()):string|undefined{
 try{process.kill(pid,0);}catch(error){if((error as NodeJS.ErrnoException).code==="ESRCH")return undefined;}
 const hit=probes.get(pid);if(hit&&at-hit.at<protocol.probeTtlMs)return hit.token;
 const token=startTokenV1(pid);probes.set(pid,{at,token});return token;
}
/** 🔏️ Rechecks the original writer token without the polling cache before admitting a pause. */
export function lockHolderProcessMatchesV1(holder:LockHolderV1):boolean{
 return holder.token!=="unknown"&&startTokenV1(holder.pid)===holder.token;
}
/** 🗣️ The command line of this process (its arguments after the script, bounded), so a waiter can name what it waits for. */
export const ownCommandV1=():string=>process.argv.slice(2,2+protocol.commandWords).join(" ").slice(0,protocol.commandLength);
/** 🪪️ The start token of this process. */
export const ownTokenV1=():string=>own??=startTokenV1(process.pid)??"unknown";

const holderFile=(directory:string):string=>join(directory,protocol.holder),queueDirectory=(directory:string):string=>join(directory,protocol.queue);
let counter=0;

/** 📖️ The holder record, with whether its owner is still the same live process; `null` without a readable record. */
export function readLockHolderV1(directory:string):(LockHolderV1&{alive:boolean})|null{
 try{
  const row=JSON.parse(readFileSync(holderFile(directory),"utf8")) as LockHolderV1;
  if(typeof row.pid!=="number"||typeof row.token!=="string"||typeof row.operation!=="string"||typeof row.command!=="string"||typeof row.since!=="number"||typeof row.heartbeat!=="number")return null;
  return{...row,alive:row.pid===process.pid&&row.token===ownTokenV1()||lockOwnerAliveV1(row.token,probeProcessV1(row.pid))};
 }catch{return null;}
}
const sharingWait=new Int32Array(new SharedArrayBuffer(4));
/** 🪟️ Retries briefly when a Windows reader temporarily denies file replacement or deletion. */
function withQueueFileSharingRetry<T>(action:()=>T):T{
 for(let attempt=1;;attempt++){
  try{return action();}catch(error){
   const code=(error as NodeJS.ErrnoException).code;
   if(process.platform!=="win32"||attempt===8||code!=="EPERM"&&code!=="EBUSY"&&code!=="EACCES")throw error;
   Atomics.wait(sharingWait,0,0,20*attempt);
  }
 }
}

/** 🧹️ Removes only the named record, treating an already-removed file as settled. */
function removeQueueRecord(path:string):void{
 try{withQueueFileSharingRetry(()=>unlinkSync(path));}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
}

/** 📤️ Publishes a complete queue record and preserves the existing record if publication fails. */
function publishQueueRecord(path:string,temporary:string,row:unknown):void{
 try{
  writeFileSync(temporary,JSON.stringify(row),{mode:0o600});
  withQueueFileSharingRetry(()=>renameSync(temporary,path));
 }catch(error){
  try{removeQueueRecord(temporary);}catch{}
  throw error;
 }
}

/** ✍️ Publishes the holder record atomically and without fsync: it is a hint for waiters, the kernel lock is the truth. */
export function writeLockHolderV1(directory:string,row:LockHolderV1):void{
 const path=holderFile(directory);publishQueueRecord(path,`${path}.${process.pid}.tmp`,row);
}
export const removeLockHolderV1=(directory:string):void=>removeQueueRecord(holderFile(directory));

/** 🚪️ Joins the queue as the next waiter and returns its entry name. */
export function joinLockQueueV1(directory:string,self:Readonly<{pid:number;token:string;operation:string;command:string}>):string{
 mkdirSync(queueDirectory(directory),{recursive:true});
 const name=`${String(Date.now()).padStart(13,"0")}-${String(self.pid).padStart(10,"0")}-${String(counter++).padStart(6,"0")}.json`,path=join(queueDirectory(directory),name),temporary=`${path}.tmp`;
 publishQueueRecord(path,temporary,self);return name;
}
export const leaveLockQueueV1=(directory:string,name:string):void=>removeQueueRecord(join(queueDirectory(directory),name));
const queueRows=new Map<string,{pid:number;token:string}>();
const pidExists=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return(error as NodeJS.ErrnoException).code!=="ESRCH";}};
/** 📋️ The waiters in the queue directory with whether each owner is alive. A record is written once and never changes, so it is read once per name; only the first `verified` living waiters (the ones that may take the lock) are checked against their process start, the others by an existence check, so a long line costs no process spawn. */
export function listLockQueueV1(directory:string,verified:number=1):LockEntryV1[]{
 const folder=queueDirectory(directory),names=readdirSync(folder).filter(file=>file.endsWith(".json")).sort(),entries:LockEntryV1[]=[],present=new Set<string>();
 let checked=0;
 for(const name of names){
  const key=join(folder,name);present.add(key);
  let row=queueRows.get(key);
  if(row===undefined)try{
   const parsed=JSON.parse(withQueueFileSharingRetry(()=>readFileSync(key,"utf8"))) as {pid?:number;token?:string}|null,pid=parsed?.pid,token=parsed?.token;
   if(typeof pid==="number"&&Number.isSafeInteger(pid)&&pid>0&&typeof token==="string")queueRows.set(key,row={pid,token});
   else{entries.push({name,alive:false});continue;}
  }catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")entries.push({name,alive:!(error instanceof SyntaxError)});continue;}
  if(row.pid===process.pid&&row.token===ownTokenV1()){entries.push({name,alive:true});continue;}
  if(!pidExists(row.pid)){entries.push({name,alive:false});continue;}
  entries.push({name,alive:checked++<verified?lockOwnerAliveV1(row.token,probeProcessV1(row.pid)):true});
 }
 const prefix=folder+sep;
 for(const key of queueRows.keys())if(key.startsWith(prefix)&&!present.has(key))queueRows.delete(key);
 return entries;
}

/** 🧭️ What the scheduler lock knows about a process: its pid waits in the lock queue with a live owner (`queued`: it cannot heartbeat while it waits, and the line has its own liveness), or it does not. */
export function lockQueuedPidsV1(directory:string):ReadonlySet<number>{
 const pids=new Set<number>();
 try{for(const entry of listLockQueueV1(directory,0)){if(!entry.alive)continue;const pid=Number(entry.name.split("-")[1]);if(Number.isSafeInteger(pid))pids.add(pid);}}catch{}
 return pids;
}
