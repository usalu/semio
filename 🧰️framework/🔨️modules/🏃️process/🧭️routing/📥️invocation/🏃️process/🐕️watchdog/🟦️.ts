import {processPidExistsV1} from "../../../../🔖️identity/🟦️.ts"
import{linuxProcessDescendantsV1,linuxProcessCpuMillisecondsV1}from"./🐧️linux/🟦️.ts";
import{spawnSync}from"node:child_process";
import{setTimeout as pause}from"node:timers/promises";
import schema from"./🧬️schema/🔣️.json" with{type:"json"};
import budgetSchema from"../../../../⏱️budget/🧬️schema/🔣️.json" with{type:"json"};
import { validateJsonSchemaSubset } from "../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import childOutputSchema from"./🧬️schema/child-output.json" with{type:"json"};
import progressSchema from"../🧬️schema/📈️progress.json" with{type:"json"};
const policy=Object.freeze({...schema.definitions.Policy.const}),notices=schema.definitions.Notice.const;
/** 🐕️ What the stall rule depends on. */
export type ScriptProcessStallStateV1=Readonly<{idleMilliseconds:number;liveChildren:number;treeIdleMilliseconds:number;waiting:number;defunct?:number}>;
/** 📜️ The single pure rule: stalled once nothing progressed for the stall period and no child process is alive; tree-stalled once, with children alive, the whole descendant tree additionally used no CPU time for the idle-tree period (a build tool parked on a lock it will never get). @see ./🧬️schema/🔣️.json */
export function scriptProcessStallDecisionV1(state:ScriptProcessStallStateV1,stallMilliseconds:number=policy.stallMilliseconds,idleTreeMilliseconds:number=policy.idleTreeMilliseconds,defunctIdleMilliseconds:number=policy.defunctIdleMilliseconds):(typeof schema.definitions.Decision.enum)[number]{
 if(state.idleMilliseconds<stallMilliseconds||state.waiting>0)return"healthy";
 if(state.liveChildren===0)return"stalled";
 return state.treeIdleMilliseconds>=((state.defunct??0)>0?Math.min(defunctIdleMilliseconds,idleTreeMilliseconds):idleTreeMilliseconds)?"tree-stalled":"healthy";
}
/** ⏱️ The clock and the timers every rule of this module runs on: real time in a process, virtual time in a test, so that the stall, idle, wait and notice limits are checked without waiting for them. */
export type ScriptProcessClockV1=Readonly<{now:()=>number;monotonic:()=>number;every:(run:()=>void,milliseconds:number)=>Readonly<{clear:()=>void}>;after:(run:()=>void,milliseconds:number)=>Readonly<{clear:()=>void}>;sleep:(milliseconds:number,options?:Readonly<{signal?:AbortSignal;ref?:boolean}>)=>Promise<void>}>;
/** 🕰️ The real clock: unreferenced timers, so a watchdog never keeps a process alive. */
export const realScriptProcessClockV1:ScriptProcessClockV1=Object.freeze({now:()=>Date.now(),monotonic:()=>performance.now(),every:(run,milliseconds)=>{const timer=setInterval(run,milliseconds);timer.unref();return{clear:()=>clearInterval(timer)};},after:(run,milliseconds)=>{const timer=setTimeout(run,milliseconds);timer.unref();return{clear:()=>clearTimeout(timer)};},sleep:(milliseconds,options)=>pause(milliseconds,undefined,options as never)});
let port:ScriptProcessClockV1=realScriptProcessClockV1;
let serving=0,lastProgress=port.now(),lastActivity=lastProgress,activityDemanded=false,outputObserved=false,ticket=0,episodeStart=0,lastWaitEnd=0;const waits=new Map<number,number>();
/** 🔁️ Runs this module on another clock (a test's virtual one) and forgets the progress, waits and episodes of the previous clock; the returned function restores the previous clock the same way. */
export function useScriptProcessClockV1(next:ScriptProcessClockV1):()=>void{
 const before=port,swap=(clock:ScriptProcessClockV1):void=>{port=clock;serving=0;lastProgress=clock.now();lastActivity=lastProgress;activityDemanded=false;ticket=0;episodeStart=0;lastWaitEnd=0;waits.clear();};
 swap(next);return()=>swap(before);
}
const naturalV1=(name:string):number|undefined=>{const value=Number(process.env[name]);return Number.isSafeInteger(value)&&value>=1000?value:undefined;};
/** ⏸️ Waits that are younger than the wait ceiling: a queue wait counts as waiting for that long, a wait that outlives the ceiling (a queue nobody serves any more) is stalled like anything else. */
export function activeScriptProcessWaitsV1(now:number=port.now(),ceilingMilliseconds:number=naturalV1(policy.waitCeilingEnvironment)??policy.waitCeilingMilliseconds):number{let count=0;for(const since of waits.values())if(now-since<ceilingMilliseconds)count++;return count;}
/** 📝️ Records that this process made progress (output, published progress, settled accepted work). */
export function noteScriptProcessProgressV1():void{lastProgress=port.now();}
const waitEdges:((waiting:boolean,since:number)=>void)[]=[];
/** 📡️ Tells a listener when this process starts waiting (its first declared wait) and when it stops (its last): the capacity gate publishes the edges to the grant the process runs under, so the holder of that grant sees that its whole tree only waits and can lend the reservation instead of idling on memory other runs need. */
export function onScriptProcessWaitEdgeV1(listener:(waiting:boolean,since:number)=>void):()=>void{waitEdges.push(listener);return()=>{const at=waitEdges.indexOf(listener);if(at>=0)waitEdges.splice(at,1);};}
const announceWaitEdge=(waiting:boolean,since:number):void=>{for(const listener of [...waitEdges])try{listener(waiting,since);}catch{}};
/** ⌛️ Declares that this process waits in a lease, claim or capacity queue (or any other bounded external wait) until the returned function is called: a waiting process is never stalled. */
export function enterScriptProcessWaitV1():()=>void{const id=++ticket,now=port.now();if(waits.size===0&&now-lastWaitEnd>policy.waitEpisodeGapMilliseconds)episodeStart=now;const first=waits.size===0;waits.set(id,now);lastProgress=now;lastActivity=now;if(first)announceWaitEdge(true,episodeStart);return()=>{if(waits.delete(id)){lastProgress=port.now();lastActivity=lastProgress;lastWaitEnd=lastProgress;if(waits.size===0)announceWaitEdge(false,lastProgress);}};}
/** ⚙️ How long this process has been in one continuous wait episode, i.e. inside declared waits that follow each other with gaps shorter than `waitEpisodeGapMilliseconds` (the polls of one queue); 0 when it is not waiting. A process that only waits can lend its capacity grant back. */
export function scriptProcessWaitEpisodeV1(now:number=port.now()):number{return waits.size===0&&now-lastWaitEnd>policy.waitEpisodeGapMilliseconds?0:Math.max(1,now-episodeStart);}
/** 🛎️ Declares that this process is a service host that answers requests for as long as the returned function is not called: a serving process is never stalled, because an idle service is its normal state and its own lifecycle (retirement, cancellation) ends it, not the no-progress rule of a one-shot script. */
export function enterScriptProcessServiceV1():()=>void{let left=false;serving++;lastProgress=port.now();return()=>{if(left)return;left=true;serving--;lastProgress=port.now();};}
/** 🔢️ How many service declarations of this process are open. */
export function scriptProcessServiceCountV1():number{return serving;}
/** 🌡️ Records that real work happened: child CPU time, child output, a finished observation step. Unlike progress this is never a heartbeat the process writes about itself, so an idle window it renews cannot be kept alive by a hung action. */
export function noteScriptProcessActivityV1(at:number=port.now()):void{if(at>lastActivity)lastActivity=at;}
/** 💤️ The milliseconds since this process last did observable work; 0 while it sits in a declared wait. */
export function scriptProcessActivityIdleMillisecondsV1(now:number=port.now()):number{return activeScriptProcessWaitsV1(now)>0?0:Math.max(0,now-lastActivity);}
/** 📣️ Declares that a deadline renewed by activity exists, so the sampler starts reading child CPU time. */
export function demandScriptProcessActivityV1():void{activityDemanded=true;}
/** 🧫️ One CPU sample of the live descendants: any change of their summed CPU time is work; a table or time that cannot be read counts as work (an unobservable child is never judged idle). Returns whether work was seen. */
export function createScriptProcessActivitySamplerV1(options:Readonly<{children?:()=>readonly number[]|undefined;cpu?:(pids:readonly number[])=>number|undefined;note?:()=>void;trace?:(children:number|undefined,cpuMilliseconds:number|undefined)=>void}>={}):()=>boolean{
 const children=options.children??liveChildPidsV1,cpu=options.cpu??treeCpuMillisecondsV1,note=options.note??noteScriptProcessActivityV1;let previous:number|undefined;
 return()=>{const pids=children();if(pids!==undefined&&pids.length===0){previous=undefined;return false;}const used=pids===undefined?undefined:cpu(pids);if(used===undefined||previous===undefined||used!==previous){previous=used;note();try{options.trace?.(pids?.length,used);}catch{}return true;}return false;};
}
/** 🔰️ Samples child CPU time at the declared cadence while a renewable deadline exists. */
export function startScriptProcessActivitySamplerV1(options:Readonly<{sample?:()=>boolean;sampleMilliseconds?:number;demanded?:()=>boolean}>={}):()=>void{
 const sample=options.sample??createScriptProcessActivitySamplerV1(),demanded=options.demanded??(()=>activityDemanded),timer=port.every(()=>{if(demanded())sample();},options.sampleMilliseconds??budgetSchema.$defs.ProgressDeadlinePolicy.const.sampleMilliseconds);
 return()=>timer.clear();
}
/** ⏰️ A timer wait that counts as waiting for the whole stall rule; the drop-in for `timers/promises` `setTimeout` in every queue and capacity poll. */
export async function waitingDelayV1<T>(milliseconds:number,value?:T,options?:Readonly<{signal?:AbortSignal;ref?:boolean}>):Promise<T|undefined>{const leave=enterScriptProcessWaitV1();try{await port.sleep(milliseconds,options);return value;}finally{leave();}}
/** 📋️ Lists live descendants from bounded kernel metadata on Linux and a system process snapshot on macOS/Windows; an unreadable table answers `undefined` (callers then assume children are alive). */
export function liveChildPidsV1(pid:number=process.pid):readonly number[]|undefined{
 if(process.platform==="linux")return linuxProcessDescendantsV1(pid);
 try{
  const windows=process.platform==="win32",snapshot=windows?spawnSync("powershell.exe",["-NoLogo","-NoProfile","-NonInteractive","-Command","Get-CimInstance Win32_Process | ForEach-Object { \"$($_.ProcessId) $($_.ParentProcessId)\" }"],{encoding:"utf8",windowsHide:true,timeout:10000}):spawnSync("ps",["-axo","pid=,ppid="],{encoding:"utf8",windowsHide:true,timeout:10000});
  if(snapshot.status!==0||typeof snapshot.stdout!=="string")return undefined;
  const parents=new Map<number,number>();for(const line of snapshot.stdout.split("\n")){const fields=line.trim().split(/\s+/u).map(Number);if(fields.length===2&&fields.every(Number.isSafeInteger))parents.set(fields[0]!,fields[1]!);}
  const found:number[]=[];for(const[child]of parents){if(child===process.pid||child===snapshot.pid)continue;for(let at=child,steps=0;steps<64;steps++){const parent=parents.get(at);if(parent===undefined)break;if(parent===pid){found.push(child);break;}at=parent;}}
  return found;
 }catch{return undefined;}
}
/** 🧟️ Counts the exited but unreaped (state Z) processes among the descendants of `pid`; `0` where the table cannot be read (Windows has no zombies). */
export function defunctChildCountV1(pid:number=process.pid):number{
 if(process.platform==="win32")return 0;
 try{
  const snapshot=spawnSync("ps",["-axo","pid=,ppid=,stat="],{encoding:"utf8",windowsHide:true,timeout:10000});
  if(snapshot.status!==0||typeof snapshot.stdout!=="string")return 0;
  const rows=new Map<number,{parent:number;zombie:boolean}>();for(const line of snapshot.stdout.split("\n")){const fields=line.trim().split(/\s+/u),id=Number(fields[0]),parent=Number(fields[1]);if(Number.isSafeInteger(id)&&Number.isSafeInteger(parent))rows.set(id,{parent,zombie:(fields[2]??"").startsWith("Z")});}
  let count=0;for(const[child,row]of rows){if(!row.zombie)continue;for(let at=row.parent,steps=0;steps<64&&at>1;steps++){if(at===pid){count++;break;}at=rows.get(at)?.parent??0;}}
  return count;
 }catch{return 0;}
}
/** 🔢️ Counts live descendants; an unreadable table counts as one live child (fail safe). */
export function liveChildCountV1(pid:number=process.pid):number{return liveChildPidsV1(pid)?.length??1;}
/** 🌳️ Sums the CPU time (milliseconds) the given processes have used so far; `undefined` when it cannot be read (Windows, vanished pids). */
export function treeCpuMillisecondsV1(pids:readonly number[]):number|undefined{
 if(process.platform==="linux")return linuxProcessCpuMillisecondsV1(pids);
 if(process.platform==="win32"||!pids.length)return undefined;
 try{const snapshot=spawnSync("ps",["-o","cputime=","-p",pids.join(",")],{encoding:"utf8",timeout:10000});if(typeof snapshot.stdout!=="string")return undefined;let total=0;for(const line of snapshot.stdout.split("\n")){const text=line.trim();if(!text)continue;const match=/^(?:(\d+)-)?(?:(\d+):)?(\d+):(\d+(?:\.\d+)?)$/u.exec(text);if(!match)return undefined;total+=((Number(match[1]??0)*24+Number(match[2]??0))*60+Number(match[3]))*60000+Number(match[4])*1000;}return Math.round(total);}catch{return undefined;}
}
/** 🕰️ The milliseconds since this process last made progress. */
export function scriptProcessProgressAgeMillisecondsV1(now:number=port.now()):number{return Math.max(0,now-lastProgress);}
const heartbeatPatterns=policy.heartbeatPatterns.map(pattern=>new RegExp(pattern,"u"));
/** 💓️ Tells whether one written chunk is only a line this process wrote about its own liveness (the door's `still working` and the owned execution's `still running` heartbeats): such a line is never progress, or the heartbeat of a parent that waits for a wedged child would renew the very stall rule that ends it. */
export function isScriptProcessHeartbeatTextV1(chunk:unknown):boolean{
 const text=typeof chunk==="string"?chunk:chunk instanceof Uint8Array?new TextDecoder().decode(chunk):undefined;
 if(text===undefined)return false;const lines=text.split("\n").filter(line=>line.length>0);
 return lines.length>0&&lines.every(line=>heartbeatPatterns.some(pattern=>pattern.test(line.replace(/\r$/u,""))));
}
/** 🧶️ Counts the real lines a child writes across arbitrary chunk boundaries: a line is progress of this process unless it is only a liveness heartbeat, so a heartbeat split over two chunks never keeps a wedged child alive. `onLine` runs once per real line; an unterminated line longer than the pending limit counts as one real line. @see ./🧬️schema/child-output.json */
export function createChildOutputProgressV1(onLine?:()=>void):Readonly<{push:(chunk:string|Uint8Array)=>void;end:()=>void}>{
 const decoder=new TextDecoder();let pending="";
 const line=(text:string):void=>{const row=text.replace(/\r$/u,"");if(row.length===0||isScriptProcessHeartbeatTextV1(row))return;lastProgress=port.now();onLine?.();};
 return Object.freeze({
  push:(chunk:string|Uint8Array)=>{
   pending+=typeof chunk==="string"?chunk:decoder.decode(chunk,{stream:true});
   const rows=pending.split("\n");pending=rows.pop()??"";
   for(const row of rows)line(row);
   if(pending.length>childOutputSchema.const.maximumPendingCharacters){line(pending);pending="";}
  },
  end:()=>{const rest=pending+decoder.decode();pending="";line(rest);},
 });
}
/** 🖨️ Treats every byte written to stdout or stderr as progress, once per process; Bun's `console` writes to the file descriptors without passing `process.stdout.write`, so its methods are observed as well. */
export function observeScriptProcessOutputV1():void{
 if(outputObserved)return;outputObserved=true;
 for(const name of["log","info","warn","error","debug","trace"] as const){const write=console[name].bind(console) as(...args:unknown[])=>void;console[name]=(...args:unknown[])=>{if(!isScriptProcessHeartbeatTextV1(args.length===1?args[0]:undefined))lastProgress=port.now();write(...args);};}
 for(const stream of[process.stdout,process.stderr]){const write=stream.write.bind(stream) as(...args:unknown[])=>boolean;(stream as unknown as{write:(...args:unknown[])=>boolean}).write=(...args:unknown[])=>{if(!isScriptProcessHeartbeatTextV1(args[0]))lastProgress=port.now();return write(...args);};}
}
/** 🏭️ Renders one notice in every selected language. */
export function scriptProcessWatchdogNoticeV1(kind:keyof typeof notices,values:Readonly<Record<string,string|number>>,languages:readonly("en"|"de")[]):string{
 return languages.map(language=>Object.entries(values).reduce((text,[key,value])=>text.replaceAll("{"+key+"}",String(value)),notices[kind][language])).join("\n")+"\n";
}
/** 🤫️ The notice of a process that sees no output while its children run: what it waits for, how long, and when it will stop them. */
export function scriptProcessQuietNoticeV1(owner:string,idleMilliseconds:number,children:readonly number[],languages:readonly("en"|"de")[]):string{
 const stall=naturalV1(policy.stallEnvironment)??policy.stallMilliseconds,idleTree=naturalV1(policy.idleTreeEnvironment)??policy.idleTreeMilliseconds;
 return scriptProcessWatchdogNoticeV1("quiet",{owner,minutes:Math.max(1,Math.round(idleMilliseconds/60000)),children:children.length,pids:children.slice(0,8).join(", ")+(children.length>8?", …":""),stallMinutes:Math.round(stall/60000),treeMinutes:Math.round(idleTree/60000)},languages);
}
/** 🧵️ What a stall does: a stalled main thread ends the process; a stalled worker thread of a long-lived service only aborts its own work, so one silent plan never takes the whole service down. */
export function scriptProcessStallActionV1(mainThread:boolean):"exit"|"abort"{return mainThread?"exit":"abort";}
/** ▶️ Starts the stall watchdog; a gap between two checks far longer than the check period means this whole process tree was frozen (the host memory warden suspends trees with SIGSTOP, a laptop sleeps, a debugger halts it), so the frozen time counts as neither idle nor stalled and a resumed tree gets its full stall period again; a descendant tree counts as working only once its summed CPU time grew by `treeWorkMinimumMilliseconds` since the last change that counted, so the idle sentinel children every process owns (a termination reaper, a runtime parked on a pipe) that tick a few milliseconds per hour never keep a wedged process alive; `onStall` runs once with the idle time, the decision and the live child pids. */
export function startScriptProcessWatchdogV1(options:Readonly<{onStall:(idleMilliseconds:number,decision:"stalled"|"tree-stalled",children:readonly number[],treeIdleMilliseconds:number)=>void;now?:()=>number;children?:()=>readonly number[]|undefined;cpu?:(pids:readonly number[])=>number|undefined;stallMilliseconds?:number;idleTreeMilliseconds?:number;treeWorkMinimumMilliseconds?:number;checkMilliseconds?:number;defunct?:()=>number;quietMilliseconds?:number;onQuiet?:(idleMilliseconds:number,children:readonly number[])=>void}>):()=>void{
 const now=options.now??(()=>port.now()),children=options.children??liveChildPidsV1,cpu=options.cpu??treeCpuMillisecondsV1,natural=naturalV1,stall=options.stallMilliseconds??natural(policy.stallEnvironment)??policy.stallMilliseconds,idleTree=options.idleTreeMilliseconds??natural(policy.idleTreeEnvironment)??policy.idleTreeMilliseconds;const treeWork=options.treeWorkMinimumMilliseconds??policy.treeWorkMinimumMilliseconds,defunctIdle=natural(policy.defunctIdleEnvironment)??policy.defunctIdleMilliseconds,defunctOf=options.defunct??defunctChildCountV1;let observed=now(),treeCpu:number|undefined,treeSince=observed,hadChildren=false,quietSaid=false;const quiet=options.quietMilliseconds??policy.quietMilliseconds;lastProgress=observed;
 const interval=options.checkMilliseconds??policy.checkMilliseconds;let tick=port.now();
 const timer=port.every(()=>{
  const clock=now(),ticked=port.now(),gap=ticked-tick-interval;tick=ticked;
  if(gap>interval){lastProgress=clock;observed=clock;treeSince=clock;creditFrozenMillisecondsV1(gap);}
  const idle=clock-Math.max(lastProgress,observed);
  if(serving>0){observed=clock;return;}
  const waiting=activeScriptProcessWaitsV1(clock);if(waiting>0){observed=clock;return;}
  if(idle<quiet)quietSaid=false;else if(!quietSaid&&options.onQuiet!==undefined){quietSaid=true;try{options.onQuiet(idle,children()??[]);}catch{}}
  if(idle<stall)return;
  const pids=children();
  if(pids!==undefined&&pids.length===0){
   if(hadChildren){hadChildren=false;treeCpu=undefined;treeSince=observed=clock;return;}
   timer.clear();options.onStall(idle,"stalled",pids,0);return;
  }
  if(pids!==undefined)hadChildren=true;
  const used=pids===undefined?undefined:cpu(pids);
  if(used===undefined||treeCpu===undefined||used<treeCpu||used-treeCpu>=treeWork){treeCpu=used;treeSince=clock;return;}
  const treeIdle=clock-treeSince;
  if(scriptProcessStallDecisionV1({idleMilliseconds:Math.round(idle),liveChildren:pids?.length??1,treeIdleMilliseconds:Math.round(treeIdle),waiting,defunct:defunctOf()},stall,idleTree,defunctIdle)==="tree-stalled"){timer.clear();options.onStall(idle,"tree-stalled",pids??[],treeIdle);}
 },options.checkMilliseconds??policy.checkMilliseconds);
 return()=>timer.clear();
}
const reprieveKey=Symbol.for("semio.script-process.termination-reprieves");
const reprieves=((globalThis as Record<symbol,Set<()=>void>|undefined>)[reprieveKey]??=new Set<()=>void>());
/** 🆕️ Guarantees that a termination signal ends the process: the second signal, or the grace after the first, exits at once after a notice, unless the process is reprieved (see {@link reprieveScriptProcessTerminationsV1}). */
export function createScriptTerminationGuardV1(options:Readonly<{exit:(code:number)=>void;notice:(text:string)=>void;languages:()=>readonly("en"|"de")[];graceMilliseconds?:number}>):(signal:string,code:number)=>void{
 const grace=options.graceMilliseconds??policy.terminationGraceMilliseconds;let armed=false,release:(()=>void)|undefined;
 return(signal,code)=>{
  const end=():void=>{release?.();try{options.notice(scriptProcessWatchdogNoticeV1("terminating",{signal,seconds:Math.round(grace/1000)},options.languages()));}catch{}options.exit(code);};
  if(armed){end();return;}
  armed=true;try{options.notice(scriptProcessWatchdogNoticeV1("interrupted",{signal,seconds:Math.round(grace/1000)},options.languages()));}catch{}
  const timer=port.after(end,grace);release=()=>{timer.clear();armed=false;reprieves.delete(release!);release=undefined;};reprieves.add(release);
 };
}
/** 🪪️ The sentence that names who sent a termination signal to this process, English then German: the sender of the kill record that targets this pid or its group when one exists (`journal`, see `killSenderV1`), otherwise the statement that no repo tool sent it, with the pid, the parent pid and the parent's command, so a cancelled install never ends without naming its sender or the fact that it came from outside. Pure. @see ./🧬️schema/🔣️.json `Notice.sentBy` */
export function scriptProcessSignalSenderNoticeV1(facts:Readonly<{signal:string;pid:number;ppid:number;parent?:string;journal?:string}>,languages:readonly("en"|"de")[]):string{
 return facts.journal!==undefined?scriptProcessWatchdogNoticeV1("sentBy",{signal:facts.signal,pid:facts.pid,sender:facts.journal},languages):scriptProcessWatchdogNoticeV1("sentOutside",{signal:facts.signal,pid:facts.pid,ppid:facts.ppid,parent:facts.parent??"?"},languages);
}
/** 🕊️ Cancels every pending grace exit of this process, one registry per process however many copies of this module are loaded: a signal that the capacity gate sent to preempt the run is answered by running the same invocation again in this very process, and the exit armed by that signal must not end the run that replaced it (a later signal arms a new grace). Returns how many pending exits were cancelled. */
export function reprieveScriptProcessTerminationsV1():number{const pending=[...reprieves];for(const release of pending)release();return pending.length;}

/** 🪢️ The environment variable through which a spawner hands its own pid to the Script process it starts: the owner whose death ends that process. */
export const SCRIPT_PROCESS_OWNER_ENV_V1:string=policy.ownerEnvironment;
/** 🔭️ What the owner rule depends on: the owner pid handed over (`null` when none), whether it lives, and the parent pid at birth and now. */
export type ScriptProcessOwnerFactsV1=Readonly<{owner:number|null;ownerAlive:boolean;initialParent:number;currentParent:number}>;
/** 📜️ The single pure rule: an owned process is orphaned once its owner is gone, or once it was the direct child of its owner and has been reparented (a reused pid cannot pose as the owner then); a process nobody handed an owner to (`nohup`, a daemon) is never orphaned. @see ./🧬️schema/🔣️.json */
export function scriptProcessOwnerLostV1(facts:ScriptProcessOwnerFactsV1):boolean{
 return facts.owner!==null&&(!facts.ownerAlive||facts.initialParent===facts.owner&&facts.currentParent!==facts.owner);
}
/** 📥️ The owner pid a spawner handed over, `null` when it handed none or the value is no pid. */
export function readScriptProcessOwnerV1(environment:Readonly<Record<string,string|undefined>>):number|null{const value=Number(environment[SCRIPT_PROCESS_OWNER_ENV_V1]);return Number.isSafeInteger(value)&&value>1&&value!==process.pid?value:null;}
const processExists=(pid:number):boolean=>processPidExistsV1(pid);
/** 👻️ Watches the owner of this process (POSIX and Windows alike: a pid probe and the parent pid, no signal): `onLost` runs once with the owner pid when the owner is gone, so work and leases end with their owner instead of outliving it as an orphan. */
export function startScriptProcessOwnerWatchV1(options:Readonly<{onLost:(owner:number)=>void;environment?:Readonly<Record<string,string|undefined>>;alive?:(pid:number)=>boolean;parent?:()=>number;checkMilliseconds?:number}>):()=>void{
 const owner=readScriptProcessOwnerV1(options.environment??process.env);if(owner===null)return()=>{};
 const alive=options.alive??processExists,parent=options.parent??(()=>process.ppid),initialParent=parent(),timer=port.every(()=>{
  if(!scriptProcessOwnerLostV1({owner,ownerAlive:alive(owner),initialParent,currentParent:parent()}))return;
  timer.clear();options.onLost(owner);
 },options.checkMilliseconds??policy.ownerCheckMilliseconds);
 return()=>timer.clear();
}

let admissionWaitDepth=0,admissionWaitStarted=0,admissionWaitCompleted=0;
/** 📡️ The typed `admission-wait` record of the `[script] {json}` progress protocol: the environment flag a parent sets on a child it relays admission waits of, and the record the child writes (edge `open` or `close`). @see ../🧬️schema/📈️progress.json */
const admissionWaitPolicy=progressSchema.const.admissionWait;
export const ADMISSION_WAIT_RELAY_ENVIRONMENT_V1=admissionWaitPolicy.environment;
const admissionWaitRowV1=(edge:"open"|"close"):string=>"[script] "+JSON.stringify({owner:admissionWaitPolicy.owner,command:admissionWaitPolicy.command,stage:admissionWaitPolicy.stage,[admissionWaitPolicy.field]:edge})+"\n";
/** 🔎️ Reads one line as an `admission-wait` record: its edge, or undefined for any other line. */
export function admissionWaitEdgeOfLineV1(text:string):"open"|"close"|undefined{
 if(!text.startsWith("[script] {"))return undefined;let value:unknown;try{value=JSON.parse(text.slice(9));}catch{return undefined;}
 if(validateJsonSchemaSubset({...progressSchema.definitions.AdmissionWaitRecord,definitions:progressSchema.definitions},value).length)return undefined;
 return(value as Record<string,"open"|"close">)[admissionWaitPolicy.field];
}
/** ✂️ Removes the `admission-wait` records from a text, line by line: they are bookkeeping between a process and its parent, not output. */
export function stripAdmissionWaitRecordsV1(text:string):string{return text.includes(admissionWaitPolicy.command)?text.split("\n").filter(row=>admissionWaitEdgeOfLineV1(row.replace(/\r$/u,""))===undefined).join("\n"):text;}
/** 🚰️ A line-buffered text filter that drops the `admission-wait` records and passes every other byte on, for a stream a person reads. */
export function createAdmissionWaitFilterV1():Readonly<{push:(text:string)=>string;flush:()=>string}>{
 let partial="";
 return Object.freeze({push:(text:string)=>{partial+=text;const at=partial.lastIndexOf("\n");if(at<0)return"";const done=partial.slice(0,at+1);partial=partial.slice(at+1);return done.split("\n").map((row,index,rows)=>index===rows.length-1?row:admissionWaitEdgeOfLineV1(row.replace(/\r$/u,""))===undefined?row+"\n":"").join("");},flush:()=>{const rest=partial;partial="";return admissionWaitEdgeOfLineV1(rest)===undefined?rest:"";}});
}
const announceAdmissionWaitEdge=(open:boolean):void=>{if(process.env[ADMISSION_WAIT_RELAY_ENVIRONMENT_V1]!=="1")return;try{process.stderr.write(admissionWaitRowV1(open?"open":"close"));}catch{}};
/** ⏳️ Opens one wait for machine admission and returns the call that closes it: overlapping waits count once. The time spent here is not part of any deadline, because a deadline starts when the work is admitted. A process whose parent relays its waits reports the first open and the last close on its standard error, so every budget along the parent chain sees the wait. */
export function beginAdmissionWaitV1():()=>void{
 if(admissionWaitDepth++===0){admissionWaitStarted=port.monotonic();announceAdmissionWaitEdge(true);}
 let ended=false;
 return()=>{if(ended)return;ended=true;if(--admissionWaitDepth===0){admissionWaitCompleted+=port.monotonic()-admissionWaitStarted;announceAdmissionWaitEdge(false);}};
}
/** 🧬️ The environment of a child whose admission waits the parent relays. */
export function admissionWaitRelayEnvironmentV1<T extends Readonly<Record<string,string|undefined>>>(environment:T):T&Readonly<Record<string,string|undefined>>{return{...environment,[ADMISSION_WAIT_RELAY_ENVIRONMENT_V1]:"1"};}
/** 🔁️ Reads the standard error of one child: the child's open edge opens one wait in this process's own ledger, its close edge or its end closes it, so the credit is released when the child dies mid-wait. This ledger announces its own edges in turn, which composes from a grandchild up to the file budget. @see ./🧪️tests/🔁️relay/🟦️.ts */
export function createAdmissionWaitRelayV1():Readonly<{feed:(bytes:string|Uint8Array)=>void;end:()=>void}>{
 let partial="",leave:(()=>void)|undefined;const decoder=new TextDecoder();
 const line=(text:string)=>{const edge=admissionWaitEdgeOfLineV1(text);if(edge==="open"){leave??=beginAdmissionWaitV1();}else if(edge==="close"){leave?.();leave=undefined;}};
 return Object.freeze({feed:(bytes:string|Uint8Array)=>{partial+=typeof bytes==="string"?bytes:decoder.decode(bytes,{stream:true});const rows=partial.split("\n");partial=(rows.pop()??"").slice(-512);for(const row of rows)line(row.replace(/\r$/u,""));},end:()=>{leave?.();leave=undefined;}});
}
/** 🧊️ Credits time this whole process was frozen (warden SIGSTOP, sleep) to the admission ledger, so every deadline that credits admission waits (`creditedDeadlineRemainingV1`) does not run while nothing could run. */
export function creditFrozenMillisecondsV1(milliseconds:number):void{if(Number.isFinite(milliseconds)&&milliseconds>0)admissionWaitCompleted+=milliseconds;}
/** 🔏️ How many milliseconds this process has spent waiting for machine admission so far, an open wait included. */
export function admissionWaitedMillisecondsV1():number{return admissionWaitCompleted+(admissionWaitDepth>0?port.monotonic()-admissionWaitStarted:0);}
/** 🧮️ The milliseconds left of a deadline whose clock stopped while the process waited for admission: `remaining` is what the wall clock says, `waitedSinceStart` what the ledger gained since the deadline began. */
export function creditedDeadlineRemainingV1(remainingMilliseconds:number,waitedSinceStartMilliseconds:number):number{return remainingMilliseconds+Math.max(0,waitedSinceStartMilliseconds);}

