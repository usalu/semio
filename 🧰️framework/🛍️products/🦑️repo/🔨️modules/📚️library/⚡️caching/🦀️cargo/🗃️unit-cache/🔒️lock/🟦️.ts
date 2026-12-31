import {spawnSync} from "node:child_process";
import {randomBytes} from "node:crypto";
import {closeSync,linkSync,watch,type FSWatcher,mkdirSync,openSync,readFileSync,readdirSync,renameSync,rmSync,statSync,utimesSync,writeSync} from "node:fs";
import {join} from "node:path";
import {filesystemBusyErrorV1,settleBusyFilesystemSyncV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../🔏️key/🟦️.ts";
import {enterScriptProcessWaitV1} from "../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import {parseProcessIdentityV1,ownProcessIdentityV1,processHolderAliveV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import { refuseCachingV1 } from "../../../📖️texts/🟦️.ts";

const policy=UNIT_CACHE_POLICY_V1;
/** ⏳️ Cancellable pause that counts as a declared wait for the process watchdog: a process that sleeps here for a lane, a claim or a slot is waiting, not stalled (bounded by the watchdog's wait ceiling). It sleeps with the shared {@link sleepUnlessAborted} (no abort listener survives a pause, so loops on one long-lived signal keep none per turn), which resolves on abort; this pause then rejects with the signal's reason, so a waiting loop unwinds.
 * @see ../../../../../../../../🔨️modules/⏳️async/🔔️event-wait/🟦️.ts */
export const sleepV1=async(milliseconds:number,signal?:AbortSignal):Promise<void>=>{const leave=enterScriptProcessWaitV1();try{await sleepUnlessAborted(milliseconds,signal);signal?.throwIfAborted();}finally{leave();}};

/** 👂️ A waiter that sleeps on directory events instead of a poll: `wait` returns at once when a file was created or removed in one of the directories since the last `wait` (heartbeat touches are `change` events and ignored), else after `milliseconds` (a jittered fallback that reaps dead holders), and blocks without CPU in between. A directory that cannot be watched is covered by the fallback alone. Create it BEFORE inspecting the state, so no event between inspection and sleep is lost. On macOS no directory is watched at all: a directory watch there is a FSEvents stream, `fseventsd` keeps about 12 KiB of every stream for good (a host that compiles thousands of units an hour grows it by gigabytes in days and starves the build host of memory), so the waiter sleeps at most `watchlessPollMilliseconds` and the caller inspects again.
 * @see https://developer.apple.com/documentation/coreservices/file_system_events */
export function watchChangesV1(directories:readonly string[],world:Readonly<{platform?:string;watch?:typeof watch}>={}):Readonly<{wait(milliseconds:number,signal?:AbortSignal):Promise<void>;close():void}>{
 const native=(world.platform??process.platform)!=="darwin",observe=world.watch??watch;
 let pending=false,wake:(()=>void)|undefined;const watchers:FSWatcher[]=[];
 if(native)for(const directory of directories)try{const watcher=observe(directory,type=>{if(type!=="rename")return;pending=true;wake?.();});watcher.on("error",()=>undefined);watchers.push(watcher);}catch{}
 return Object.freeze({
  async wait(milliseconds,signal){
   if(pending){pending=false;return;}
   const leave=enterScriptProcessWaitV1(),bound=native?milliseconds:Math.min(milliseconds,policy.lock.watchlessPollMilliseconds);
   try{await new Promise<void>((done,fail)=>{
    if(signal?.aborted){fail(signal.reason);return;}
    const finish=()=>{clearTimeout(timer);signal?.removeEventListener("abort",abort);wake=undefined;pending=false;};
    const abort=()=>{finish();fail(signal!.reason);};
    const timer=setTimeout(()=>{finish();done();},Math.ceil(bound*(0.8+Math.random()*0.4)));
    wake=()=>{finish();done();};signal?.addEventListener("abort",abort,{once:true});
   });}finally{leave();}
  },
  close(){for(const watcher of watchers)try{watcher.close();}catch{}},
 });
}

/** 🧟️ Whether a process has exited but its parent has not reaped it yet: its id still answers `kill(pid,0)` although it can never release anything again. Linux reads the state of `/proc/<pid>/stat`, other POSIX hosts ask `ps -o stat=` (Darwin marks an exiting body `?E`), Windows has no zombies. */
export function processZombieV1(pid:number,world:Readonly<{platform?:string;state?:(pid:number)=>string|undefined}>={}):boolean{
 const platform=world.platform??process.platform;if(platform==="win32")return false;
 const state=world.state??(target=>{
  if(platform==="linux"){try{const text=readFileSync("/proc/"+String(target)+"/stat","utf8");return text.slice(text.lastIndexOf(")")+2).trim().charAt(0);}catch{return undefined;}}
  try{const run=spawnSync("ps",["-o","stat=","-p",String(target)],{encoding:"utf8",timeout:2000,windowsHide:true});return run.status===0?run.stdout.trim():undefined;}catch{return undefined;}
 });
 const status=state(pid)??"";
 return status.startsWith("Z")||platform==="darwin"&&status.startsWith("?")&&status.includes("E");
}

/** 🫀️ Whether the holder named by pid and creation time can still act: that process exists (a reused pid is another process) and is not a zombie. */
export function processAliveV1(holder:Readonly<{pid:number;startMs:number}>,world:Readonly<{platform?:string;state?:(pid:number)=>string|undefined}>={}):boolean{return processHolderAliveV1(holder)&&!processZombieV1(holder.pid,world);}

/** 🧹️ Removes one claim file and never throws: a Windows sharing violation (`EPERM`, `EBUSY`, `EACCES` while a reader, scanner or indexer holds the file) is retried on the churn table's pauses, and a file that stays busy is announced in every language and left to age out as stale; `false` then. */
export function removeClaimFileV1(path:string,world:Readonly<{platform?:string;sleepSync?:(milliseconds:number)=>void;report?:(text:string)=>void}>={}):boolean{
 return settleBusyFilesystemSyncV1(path,()=>rmSync(path,{force:true}),{report:text=>{try{(world.report??(line=>process.stderr.write(line+"\n")))(text);}catch{}},...world.platform?{platform:world.platform}:{},...world.sleepSync?{sleepSync:world.sleepSync}:{}}).settled;
}

type Holder=Readonly<{pid:number;startMs:number;token:string;atMs:number}>;
function holderOf(path:string):Holder|undefined{try{const row=JSON.parse(readFileSync(path,"utf8"));return parseProcessIdentityV1(row)===undefined?undefined:row;}catch{return undefined;}}
function ageOf(path:string,now:number):number|undefined{try{return now-statSync(path).mtimeMs;}catch{return undefined;}}

/** 🪪️ One held claim: a file created exclusively and kept fresh by its holder, released by removal. */
export type ClaimV1=Readonly<{path:string;waitedMs:number;release():void}>;

/** ⌛️ A claim is stale when its holder is gone or a zombie (exited, never reaped by its parent, so its id still answers and it would hold the claim and block every ticket behind it forever); a holder that is alive keeps it however old the file is, because a stalled event loop stops the heartbeat while the holder still works. The zombie check asks the platform only once the heartbeat is overdue, so a healthy holder costs nothing. A file without a readable holder ages out. */
function stale(path:string,staleMs:number,now:number):boolean{
 const age=ageOf(path,now);if(age===undefined)return false;
 const holder=holderOf(path);
 if(holder===undefined)return age>staleMs;
 return age>1000&&(!processHolderAliveV1(holder)||age>2*policy.lock.heartbeatMilliseconds&&processZombieV1(holder.pid));
}

function removeStale(path:string,staleMs:number):void{
 const grave=path+".dead-"+randomBytes(4).toString("hex");
 try{renameSync(path,grave);}catch{return;}
 if(!stale(grave,staleMs,Date.now())){try{linkSync(grave,path);}catch{}}
 removeClaimFileV1(grave);
}

/** 🔓️ Creates one claim file exclusively and returns its descriptor, `undefined` when the claim exists or stays busy: a Windows file that another process is deleting or renaming refuses the open with `EPERM`, `EACCES` or `EBUSY` instead of `EEXIST`, which is retried on the churn table's pauses and then counts as held, so the caller waits instead of failing. See https://learn.microsoft.com/windows/win32/fileio/deleting-an-open-file */
export function openClaimFileV1(path:string,world:Readonly<{platform?:string;sleepSync?:(milliseconds:number)=>void;open?:(path:string)=>number}>={}):number|undefined{
 const open=world.open??(target=>openSync(target,"wx"));
 const outcome=settleBusyFilesystemSyncV1(path,()=>open(path),{report:()=>undefined,...world.platform?{platform:world.platform}:{},...world.sleepSync?{sleepSync:world.sleepSync}:{}});
 if(outcome.settled)return outcome.value;
 const error=outcome.error as NodeJS.ErrnoException;
 if(error.code==="EEXIST"||filesystemBusyErrorV1(error,world.platform))return undefined;
 throw error;
}

function tryCreate(path:string,heartbeatMs:number,note?:string):ClaimV1|undefined{
 const token=randomBytes(8).toString("hex");const fd=openClaimFileV1(path);if(fd===undefined)return undefined;
 try{writeSync(fd,JSON.stringify({...ownProcessIdentityV1(),token,atMs:Date.now(),command:process.argv.slice(1).join(" ").slice(0,240),...note===undefined?{}:{note:note.slice(0,120)}}));}finally{closeSync(fd);}
 const beat=setInterval(()=>{try{const now=new Date();utimesSync(path,now,now);}catch{}},heartbeatMs);beat.unref?.();
 let released=false;
 return Object.freeze({path,waitedMs:0,release(){if(released)return;released=true;clearInterval(beat);if(holderOf(path)?.token===token)removeClaimFileV1(path);}});
}

/** 🚪️ Takes the claim only if it is free right now, replacing a dead or silent holder; never waits. The optional `note` is written into the claim so a waiter can name its holder. */
export function tryClaimV1(directory:string,name:string,note?:string):ClaimV1|undefined{
 mkdirSync(directory,{recursive:true});
 const path=join(directory,name+".lock");
 for(let attempt=0;attempt<2;attempt++){
  const claim=tryCreate(path,policy.lock.heartbeatMilliseconds,note);if(claim)return claim;
  if(!stale(path,policy.lock.staleMilliseconds,Date.now()))return undefined;
  removeStale(path,policy.lock.staleMilliseconds);
 }
 return undefined;
}

/** 👁️ Whether the claim `name` is held right now by a live, recently beating holder; reads only, never replaces a dead holder and never takes the claim. */
export function claimHeldV1(directory:string,name:string):boolean{
 const path=join(directory,name+".lock");
 return ageOf(path,Date.now())!==undefined&&!stale(path,policy.lock.staleMilliseconds,Date.now());
}

/** 🪪️ Who holds a claim: the process (pid and creation time), when it took the claim, its command line and the note it left (a lane and a crate for a unit claim). */
export type ClaimHolderViewV1=Readonly<{pid:number;startMs:number;atMs:number;command?:string;note?:string}>;

/** 🪪️ Who holds the claim `name` right now (pid, creation time, claim time, command and note), `undefined` when it is free or its holder is unreadable; reads only. */
export function claimHolderV1(directory:string,name:string):ClaimHolderViewV1|undefined{
 const path=join(directory,name+".lock"),holder=holderOf(path) as (Holder&{command?:unknown;note?:unknown})|undefined;
 return holder===undefined||!claimHeldV1(directory,name)?undefined:Object.freeze({pid:holder.pid,startMs:holder.startMs,atMs:holder.atMs,...typeof holder.command==="string"&&holder.command?{command:holder.command}:{},...typeof holder.note==="string"&&holder.note?{note:holder.note}:{}});
}

/** 🔐️ Takes the per-unit claim named `name` inside `directory`. The wait is bounded and never a deadlock: `undefined` means "compile anyway", answered when `decide` (asked with the time waited and the named holder at every look, see `unitWaitDecisionV1`) says compile, else after `maximumWaitMs`. A holder that died or stopped beating is replaced atomically. `note` is written into the claim so a waiter can name its holder; `onWait` is told at the first wait and then every `progressMs` (once by default); `world` replaces the clock and the pause for tests. */
export async function acquireUnitClaimV1(directory:string,name:string,options:Readonly<{maximumWaitMs?:number;signal?:AbortSignal;onWait?:(waitedMs:number,holder?:ClaimHolderViewV1)=>void;note?:string;progressMs?:number;decide?:(waitedMs:number,holder:ClaimHolderViewV1|undefined)=>Readonly<{action:"wait"|"compile"}>;world?:Readonly<{now?:()=>number;wait?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>}>}>={}):Promise<ClaimV1|undefined>{
 mkdirSync(directory,{recursive:true});
 const path=join(directory,name+".lock"),now=options.world?.now??Date.now,started=now(),limit=options.maximumWaitMs??policy.lock.maximumWaitMilliseconds,listener=options.world?.wait===undefined?watchChangesV1([directory]):undefined,pause=options.world?.wait??((milliseconds:number,signal?:AbortSignal)=>listener!.wait(milliseconds,signal)),progress=options.progressMs??Infinity;
 let poll=policy.lock.pollMinimumMilliseconds,reportedAt:number|undefined;
 try{for(;;){
  const claim=tryCreate(path,policy.lock.heartbeatMilliseconds,options.note);
  if(claim)return Object.freeze({...claim,waitedMs:now()-started});
  if(stale(path,policy.lock.staleMilliseconds,now())){removeStale(path,policy.lock.staleMilliseconds);continue;}
  const waited=now()-started,due=reportedAt===undefined||waited-reportedAt>=progress,holder=options.decide!==undefined||due?claimHolderV1(directory,name):undefined;
  if(options.decide===undefined?waited>=limit:options.decide(waited,holder).action==="compile")return undefined;
  if(due){reportedAt=waited;options.onWait?.(waited,holder);}
  await pause(options.decide===undefined?Math.min(poll,Math.max(1,limit-waited)):poll,options.signal);
  poll=Math.min(policy.lock.pollMaximumMilliseconds,Math.ceil(poll*policy.lock.pollBackoffBasisPoints/10000));
 }}finally{listener?.close();}
}

/** 🪶️ A light slot of a unit that only ships its inputs to a worker and waits for the answer: it holds no compile slot, so it is not charged against the local CPU and memory grant, and is bounded by its own count (`count` files `light-<n>.lock` beside the compile slots, the first free one wins, no ticket queue because a light slot is rarely contended). Waits while all are taken, so a unit never fails for want of one. */
export async function acquireLightSlotV1(root:string,count:number,options:Readonly<{signal?:AbortSignal;onWait?:(waitedMs:number)=>void;maximumWaitMilliseconds?:number}>={}):Promise<ClaimV1>{
 if(!Number.isSafeInteger(count)||count<1)throw Error("Positive light slot count required");
 const slots=join(root,policy.layout.slots);mkdirSync(slots,{recursive:true});
 const started=Date.now(),listener=watchChangesV1([slots]);let reported=false;
 try{
  for(;;){
   const now=Date.now();
   for(let index=0;index<count;index++){
    const path=join(slots,"light-"+String(index)+".lock");
    if(stale(path,policy.slot.staleMilliseconds,now))removeStale(path,policy.slot.staleMilliseconds);
    const claim=tryCreate(path,policy.slot.heartbeatMilliseconds);
    if(claim)return Object.freeze({...claim,waitedMs:Date.now()-started});
   }
   if(!reported&&Date.now()-started>200){reported=true;options.onWait?.(Date.now()-started);}
   const left=options.maximumWaitMilliseconds===undefined?Infinity:options.maximumWaitMilliseconds-(Date.now()-started);
   if(left<=0)throw new SlotWaitTimeoutV1(Date.now()-started);
   await listener.wait(Math.max(1,Math.min(policy.slot.fallbackMilliseconds,left)),options.signal);
  }
 }finally{listener.close();}
}

/** 🪑️ Takes one of `count` places of units that wait for other machines to finish a unit (`await-<n>` claims beside the compile slots) and never waits: `undefined` when all are taken, so the caller compiles here instead of idling. A machine whose every job waits for a remote claim holder compiles nothing and never looks at its own free CPU. */
export function tryAcquireRemoteWaitV1(root:string,count:number):ClaimV1|undefined{
 if(!Number.isSafeInteger(count)||count<1)return undefined;
 const slots=join(root,policy.layout.slots);
 for(let index=0;index<count;index++){const claim=tryClaimV1(slots,"await-"+String(index));if(claim)return claim;}
 return undefined;
}

/** 🔢️ How many light slots (`acquireLightSlotV1`) live units hold right now: counted from the claim files, reads only; the number of units that are running on a worker for this machine. */
export function lightSlotsHeldV1(root:string,count:number):number{
 const slots=join(root,policy.layout.slots);let held=0;
 for(let index=0;index<count;index++)if(claimHeldV1(slots,"light-"+String(index)))held++;
 return held;
}

function blockedTicketPrefixV1(tickets:string,now:number,until?:string):number{
 let blocked=0,found=until===undefined;
 for(const entry of readdirSync(tickets).sort()){
  if(entry===until){found=true;break;}
  const path=join(tickets,entry);
  if(stale(path,policy.slot.staleMilliseconds,now)){removeStale(path,policy.slot.staleMilliseconds);if(ageOf(path,now)===undefined)continue;}
  try{const row=JSON.parse(readFileSync(path,"utf8"));if(parseProcessIdentityV1(row)===undefined||!Number.isSafeInteger(row.startMs)||Object.keys(row).length!==5||row.token!==entry||!Number.isSafeInteger(row.atMs)||row.atMs<0||!Number.isSafeInteger(row.count)||row.count<1)return Infinity;blocked=Math.max(blocked,row.count);}
   catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")continue;return Infinity;}
 }
 return found?blocked:Infinity;
}

/** 🥇️ Takes a compile slot at once when one is free and nobody waits for it, else answers `undefined` without joining the queue: the local-first placement of a unit (a unit that finds a free slot compiles here, only a unit that would wait may go to the fleet). Earlier live tickets keep their turns for slots in their eligible prefixes; the claim itself is atomic (`tryCreate`), so concurrent callers never share one slot. */
export function tryAcquireSlotV1(root:string,count:number):ClaimV1|undefined{
 if(!Number.isSafeInteger(count)||count<1)return undefined;
 const slots=join(root,policy.layout.slots),tickets=join(root,policy.layout.tickets),now=Date.now();
 try{
  mkdirSync(slots,{recursive:true});mkdirSync(tickets,{recursive:true});
 }catch{return undefined;}
 let blocked:number;try{blocked=blockedTicketPrefixV1(tickets,now);}catch{return undefined;}
 for(let index=blocked;index<count;index++){
  const path=join(slots,String(index)+".lock");
  if(stale(path,policy.slot.staleMilliseconds,now))removeStale(path,policy.slot.staleMilliseconds);
  const claim=tryCreate(path,policy.slot.heartbeatMilliseconds);
  if(claim){
   try{if(index>=blockedTicketPrefixV1(tickets,Date.now()))return Object.freeze({...claim,waitedMs:0});}catch{}
   claim.release();
  }
 }
 return undefined;
}

/** 🎰️ Host-wide compile slots. Waiters take a numbered ticket and each slot goes to its oldest eligible live waiter; tickets and slots of dead processes are reaped. */
/** ⌛️ The compile slot was not free within its deadline: a live holder whose compile makes no progress (its compiler waits for an admission verdict that never comes) must not stall every other unit of the host; the caller compiles without the slot and the memory broker still admits it. */
export class SlotWaitTimeoutV1 extends Error{
 readonly waitedMs:number;
 readonly eligibility?:Readonly<{requested:number;priorPrefix:number|null;unavailable:number}>;
 constructor(waitedMs:number,eligibility?:Readonly<{requested:number;priorPrefix:number|null;unavailable:number}>){
  super("compile slot not free after "+String(waitedMs)+" ms");
  this.waitedMs=waitedMs;this.eligibility=eligibility;
  this.name="SlotWaitTimeoutV1";
 }
}

export async function acquireSlotV1(root:string,count:number,options:Readonly<{signal?:AbortSignal;onWait?:(waitedMs:number)=>void;since?:number;maximumWaitMilliseconds?:number}>={}):Promise<ClaimV1>{
 if(!Number.isSafeInteger(count)||count<1)throw refuseCachingV1("invalid","cargo.positive-compile-slot-count-required");
 const slots=join(root,policy.layout.slots),tickets=join(root,policy.layout.tickets);mkdirSync(slots,{recursive:true});mkdirSync(tickets,{recursive:true});
 const started=Date.now(),name=String(Math.min(started,options.since??started)).padStart(15,"0")+"-"+randomBytes(4).toString("hex")+"-"+process.pid,ticket=join(tickets,name);
 const writeTicket=()=>{const fd=openSync(ticket,"w");try{writeSync(fd,JSON.stringify({...ownProcessIdentityV1(),token:name,atMs:started,count}));}finally{closeSync(fd);}};
 const listener=watchChangesV1([slots,tickets]);writeTicket();
 const beat=setInterval(()=>{try{const now=new Date();utimesSync(ticket,now,now);}catch{}},policy.slot.heartbeatMilliseconds);beat.unref?.();
 let reported=false;
 try{
  for(;;){
   const now=Date.now(),blocked=blockedTicketPrefixV1(tickets,now,name);
   let unavailable=0;
   for(let index=blocked;index<count;index++){
     const path=join(slots,String(index)+".lock");
     if(stale(path,policy.slot.staleMilliseconds,now))removeStale(path,policy.slot.staleMilliseconds);
     const claim=tryCreate(path,policy.slot.heartbeatMilliseconds);
     if(claim){
      let eligible=false;try{eligible=index>=blockedTicketPrefixV1(tickets,Date.now(),name);}catch{}
      if(eligible){clearInterval(beat);removeClaimFileV1(ticket);return Object.freeze({...claim,waitedMs:Date.now()-started});}
      claim.release();
     }
     unavailable++;
   }
   if(!reported&&Date.now()-started>200){reported=true;options.onWait?.(Date.now()-started);}
   const waitedMs=Date.now()-started;
   if(options.maximumWaitMilliseconds!==undefined&&waitedMs>=options.maximumWaitMilliseconds){
    throw new SlotWaitTimeoutV1(waitedMs,Object.freeze({requested:count,priorPrefix:Number.isFinite(blocked)?Math.min(blocked,count):null,unavailable}));
   }
   await listener.wait(options.maximumWaitMilliseconds===undefined?policy.slot.fallbackMilliseconds:Math.max(1,Math.min(policy.slot.fallbackMilliseconds,options.maximumWaitMilliseconds-(Date.now()-started))),options.signal);
  }
 }catch(error){clearInterval(beat);removeClaimFileV1(ticket);throw error;}finally{listener.close();}
}

/** 🧍️ Takes the whole host for one unit: every compile slot, serialised by one claim so two such units never wait for each other's slots, and released together. It waits for the running units to finish, reports the wait through `onWait`, and honours the abort signal at once, leaving no claim or ticket behind.
 * @see ../🧪️tests/🧍️alone/🟦️.ts */
export async function acquireAloneV1(root:string,count:number,options:Readonly<{signal?:AbortSignal;onWait?:(waitedMs:number)=>void;since?:number;maximumWaitMilliseconds?:number}>={}):Promise<ClaimV1>{
 if(!Number.isSafeInteger(count)||count<1)throw refuseCachingV1("invalid","cargo.positive-compile-slot-count-required");
 const started=Date.now(),limit=options.maximumWaitMilliseconds,guard=await acquireUnitClaimV1(join(root,policy.layout.locks),"alone",{maximumWaitMs:limit??Number.MAX_SAFE_INTEGER,...options.signal?{signal:options.signal}:{},...options.onWait?{onWait:options.onWait}:{}});
 if(guard===undefined)throw limit===undefined?refuseCachingV1("invalid","cargo.alone-claim-not-granted"):new SlotWaitTimeoutV1(Date.now()-started);
 const held:ClaimV1[]=[],release=():void=>{for(const claim of held.splice(0).reverse())claim.release();guard.release();};
 try{
  for(let index=0;index<count;index++){options.signal?.throwIfAborted();held.push(await acquireSlotV1(root,count,{...limit===undefined?{}:{maximumWaitMilliseconds:Math.max(1,limit-(Date.now()-started))},...options.signal?{signal:options.signal}:{},...options.onWait?{onWait:options.onWait}:{},...options.since===undefined?{}:{since:options.since}}));}
 }catch(error){release();throw error;}
 return Object.freeze({path:guard.path,waitedMs:Date.now()-started,release});
}
