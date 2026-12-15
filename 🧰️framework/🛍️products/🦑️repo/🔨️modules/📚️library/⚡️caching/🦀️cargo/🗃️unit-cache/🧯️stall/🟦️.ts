import {spawn,spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {cpus,loadavg} from "node:os";
import {UNIT_CACHE_POLICY_V1} from "../🔏️key/🟦️.ts";

const policy=UNIT_CACHE_POLICY_V1.stall;
/** 🧯️ One process of the table: its parent, its state (the `stat` of `ps`; `T` is stopped by the host warden; `-` where the platform tells none) and the CPU seconds it has used so far. */
export type ProcessRowV1=Readonly<{pid:number;ppid:number;state:string;cpuSeconds:number}>;
/** 🪟️ The window, cadence, progress threshold and starvation factor of one watch, in milliseconds (the factor is a multiplier). */
export type StallLimitsV1=Readonly<{idleMilliseconds:number;pollMilliseconds:number;progressMilliseconds:number;starvedFactor:number}>;
/** 🚦️ What one sample says about the tree: it progressed, it is stopped by the host warden (`suspended`), it waits for admission by the broker (`queued`), it is silent inside the window (`idle`), it is silent on an overloaded host inside the extended window (`starved`) or it is silent beyond every window (`hung`, the only state that is killed). */
export type StallStateV1="progress"|"suspended"|"queued"|"idle"|"starved"|"hung";
/** 🩺️ Why a tree was killed: `hung` on a calm host, `starved` on an overloaded one. */
export type StallCauseV1="hung"|"starved";
/** 📏️ The facts the decision reads: the tree progressed, a process of it is stopped, the broker queues it, the host is overloaded and the time since the last progress. */
export type StallFactsV1=Readonly<{progressed:boolean;suspended:boolean;queued:boolean;overloaded:boolean;idleMilliseconds:number}>;
/** 🌡️ What the host says: the warden level (`undefined` where no warden state is live), its swap-out rate and the one-minute load per core in basis points. */
export type HostSampleV1=Readonly<{level:string|undefined;swapOutMegabytesPerSecond:number;loadPerCoreBasisPoints:number}>;

/** 🕰️ `[[dd-]hh:]mm:ss[.cc]` (the `time` column of `ps`) or plain seconds as seconds, `undefined` when unreadable. */
export function cpuSecondsOfV1(text:string):number|undefined{
 const match=/^(?:(\d+)-)?(?:(\d+):)?(\d+):(\d+(?:\.\d+)?)$/u.exec(text.trim());
 if(match===null){const plain=Number(text);return text.trim()!==""&&Number.isFinite(plain)?plain:undefined;}
 return Number(match[1]??0)*86400+Number(match[2]??0)*3600+Number(match[3])*60+Number(match[4]);
}

/** 📋️ Parses the process table text: POSIX `ps -A -o pid=,ppid=,stat=,time=` (a state starting with `T` is stopped), or the Windows `pid ppid cpuSeconds` lines of {@link PROCESS_TABLE_COMMAND_V1}; unreadable lines are dropped. */
export function parseProcessTableV1(text:string,platform:NodeJS.Platform=process.platform):readonly ProcessRowV1[]{
 const rows:ProcessRowV1[]=[];
 for(const line of text.split(/\r?\n/u)){
  const part=line.trim().split(/\s+/u),windows=platform==="win32";
  if(part.length<(windows?3:4))continue;
  const cpu=cpuSecondsOfV1(part[windows?2:3]!),pid=Number(part[0]),ppid=Number(part[1]);
  if(cpu!==undefined&&Number.isInteger(pid)&&Number.isInteger(ppid))rows.push({pid,ppid,state:windows?"-":part[2]!,cpuSeconds:cpu});
 }
 return rows;
}

/** 🌳️ The process and all its descendants of a table, the root first. */
export function processTreeV1(rows:readonly ProcessRowV1[],root:number):readonly ProcessRowV1[]{
 const tree=rows.filter(row=>row.pid===root),seen=new Set(tree.map(row=>row.pid));
 for(let index=0;index<tree.length;index++)for(const row of rows)if(row.ppid===tree[index]!.pid&&!seen.has(row.pid)){seen.add(row.pid);tree.push(row);}
 return tree;
}

/** 🏃️ How many descendants of the process still run (every one of the tree but the root and the zombies that only wait to be reaped); a holder with none has no cargo or rustc child at work. */
export function activeDescendantsV1(rows:readonly ProcessRowV1[],root:number):number{return processTreeV1(rows,root).filter(row=>row.pid!==root&&!row.state.startsWith("Z")).length;}

/** 👪️ The ancestors of a process, nearest first. */
export function processAncestorsV1(rows:readonly ProcessRowV1[],pid:number):readonly ProcessRowV1[]{
 const byPid=new Map(rows.map(row=>[row.pid,row] as const)),chain:ProcessRowV1[]=[];
 for(let row=byPid.get(byPid.get(pid)?.ppid??-1);row!==undefined&&!chain.includes(row);row=byPid.get(row.ppid))chain.push(row);
 return chain;
}

/** 🏷️ `pid:state` of every row, for the stall message. */
export const processStatesV1=(rows:readonly ProcessRowV1[]):string=>rows.map(row=>`${row.pid}:${row.state}`).join(",")||"-";

/** ⚖️ The one decision of the watchdog, pure: progress first, then a stopped tree and a queued tree (their clock restarts), then the window; a tree silent for the window is `starved` while the host is overloaded and the extended window (`starvedFactor` times) has not passed, else `hung`.
 * @see ../🧪️tests/🧯️stall/🐍️.py (independent oracle) */
export function decideStallV1(facts:StallFactsV1,limits:Pick<StallLimitsV1,"idleMilliseconds"|"starvedFactor">):StallStateV1{
 if(facts.progressed)return"progress";
 if(facts.suspended)return"suspended";
 if(facts.queued)return"queued";
 if(facts.idleMilliseconds<limits.idleMilliseconds)return"idle";
 return facts.overloaded&&facts.idleMilliseconds<limits.idleMilliseconds*limits.starvedFactor?"starved":"hung";
}

/** 🔥️ Whether the host is overloaded: the warden is above calm, the host swaps out at the policy rate or the load per core reaches the policy line. */
export const hostOverloadedV1=(host:HostSampleV1,overload:Readonly<{loadPerCoreBasisPoints:number;swapOutMegabytesPerSecond:number}>=policy.overload):boolean=>(host.level!==undefined&&host.level!=="calm")||host.swapOutMegabytesPerSecond>=overload.swapOutMegabytesPerSecond||host.loadPerCoreBasisPoints>=overload.loadPerCoreBasisPoints;

/** 🔖️ The typed cause of a kill. */
export const stallCauseV1=(overloaded:boolean):StallCauseV1=>overloaded?"starved":"hung";

/** 👁️ The clock of one watch: the tree progresses when its processes changed or its summed CPU time grew by `progressMilliseconds` since the last progress; a stopped or queued tree restarts the clock too. The host (broker queue, load) is asked only for a tree that did not progress and is not stopped. */
export class StallWatchV1{
 private signature="";private cpu=0;private since:number;
 private readonly limits: StallLimitsV1;
 constructor(limits:StallLimitsV1,began:number){ this.limits=limits;this.since=began;}
 async observe(tree:readonly ProcessRowV1[],now:number,world:Readonly<{suspended:boolean;probe:()=>Promise<Readonly<{queued:boolean;overloaded:boolean}>>}>):Promise<StallStateV1>{
  const signature=tree.map(row=>row.pid).sort((a,b)=>a-b).join(","),cpu=tree.reduce((sum,row)=>sum+row.cpuSeconds,0),progressed=signature!==this.signature||(cpu-this.cpu)*1000>=this.limits.progressMilliseconds;
  const asked=progressed||world.suspended?{queued:false,overloaded:false}:await world.probe();
  const state=decideStallV1({progressed,suspended:world.suspended,...asked,idleMilliseconds:now-this.since},this.limits);
  if(state==="progress"||state==="suspended"||state==="queued"){this.signature=signature;this.cpu=cpu;this.since=now;}
  return state;
 }
}

/** 🔭️ The platform command that prints the process table in the format {@link parseProcessTableV1} reads. */
export const PROCESS_TABLE_COMMAND_V1:(platform:NodeJS.Platform)=>readonly string[]=platform=>platform==="win32"?["powershell","-NoProfile","-NonInteractive","-Command","Get-CimInstance Win32_Process | ForEach-Object { \"$($_.ProcessId) $($_.ParentProcessId) $(($_.UserModeTime + $_.KernelModeTime) / 1e7)\" }"]:["ps","-A","-o","pid=,ppid=,stat=,time="];

/** 📸️ Reads the live process table; an unreadable table is an empty one (the watch then never judges a stall). */
export function readProcessTableV1(platform:NodeJS.Platform=process.platform):Promise<readonly ProcessRowV1[]>{
 return new Promise(done=>{
  const[command,...args]=PROCESS_TABLE_COMMAND_V1(platform) as string[];let text="";
  try{const child=spawn(command!,args,{stdio:["ignore","pipe","ignore"],windowsHide:true});child.stdout.on("data",chunk=>{text+=String(chunk);});child.once("error",()=>done([]));child.once("close",()=>done(parseProcessTableV1(text,platform)));}catch{done([]);}
 });
}

/** 📸️ Reads the live process table at once (the lane lease needs it inside synchronous collector decisions); an unreadable table is an empty one. */
export function readProcessTableSyncV1(platform:NodeJS.Platform=process.platform):readonly ProcessRowV1[]{
 const[command,...args]=PROCESS_TABLE_COMMAND_V1(platform) as string[];
 try{const run=spawnSync(command!,args,{encoding:"utf8",windowsHide:true,stdio:["ignore","pipe","ignore"],maxBuffer:64*1048576});return run.status===0?parseProcessTableV1(run.stdout,platform):[];}catch{return[];}
}

/** 🔪️ Kills the tree, descendants first, so no orphan keeps the build directory locked; the Windows tree goes through `taskkill`. */
export function killProcessTreeV1(tree:readonly ProcessRowV1[],platform:NodeJS.Platform=process.platform):void{
 if(platform==="win32"&&tree[0]!==undefined){try{spawn("taskkill",["/PID",String(tree[0].pid),"/T","/F"],{stdio:"ignore",windowsHide:true});}catch{}return;}
 for(const row of[...tree].reverse())try{process.kill(row.pid,"SIGKILL");}catch{}
}

/** ⏱️ The limits in force: the policy window, or the operator's `SEMIO_UNIT_CACHE_STALL_MILLISECONDS` (`0` turns the watchdog off, answered as `undefined`); the cadence is never above a fifth of the window. */
export function stallLimitsV1(environment:Readonly<Record<string,string|undefined>>):StallLimitsV1|undefined{
 const given=Number(environment.SEMIO_UNIT_CACHE_STALL_MILLISECONDS),idle=environment.SEMIO_UNIT_CACHE_STALL_MILLISECONDS!==undefined&&Number.isFinite(given)&&given>=0?given:policy.idleMilliseconds;
 return idle===0?undefined:Object.freeze({idleMilliseconds:idle,pollMilliseconds:Math.max(10,Math.min(policy.pollMilliseconds,Math.floor(idle/5))),progressMilliseconds:policy.progressMilliseconds,starvedFactor:policy.starvedFactor});
}

/** 🧠️ The warden level the operating system itself reports when no warden state is live: macOS `kern.memorystatus_vm_pressure_level` (`1` normal, `2` warn, `4` critical) and Linux `/proc/pressure/memory` (`some avg10` from 10 % is `guard`, from 40 % `danger`); `undefined` where the platform tells nothing. A compiler paged out under memory pressure uses no CPU for minutes and must not be taken for a hung one. */
export function osMemoryLevelV1(platform:NodeJS.Platform=process.platform,read:(platform:NodeJS.Platform)=>string|undefined=readOsMemoryPressureV1):"calm"|"guard"|"danger"|undefined{
 const text=read(platform)?.trim();
 if(text===undefined||text==="")return undefined;
 if(platform==="darwin"){const level=Number(text);return!Number.isFinite(level)?undefined:level>=4?"danger":level>=2?"guard":"calm";}
 const avg=/some avg10=(\d+(?:\.\d+)?)/u.exec(text);
 return avg===null?undefined:Number(avg[1])>=40?"danger":Number(avg[1])>=10?"guard":"calm";
}

const readOsMemoryPressureV1=(platform:NodeJS.Platform):string|undefined=>{
 try{return platform==="darwin"?spawnSync("sysctl",["-n","kern.memorystatus_vm_pressure_level"],{encoding:"utf8"}).stdout:platform==="linux"?readFileSync("/proc/pressure/memory","utf8"):undefined;}catch{return undefined;}
};

/** 📈️ Reads the host: the live warden state (level, swap-out rate), else the level the operating system reports, and the load per core; `undefined` when nothing can be read (the host is then taken as not overloaded). */
export async function readHostSampleV1():Promise<HostSampleV1|undefined>{
 try{
  const state=(await import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts")).readHostWardenStateV1();
  return{level:state?.level??osMemoryLevelV1(),swapOutMegabytesPerSecond:state?.host.swapOutMegabytesPerSecond??0,loadPerCoreBasisPoints:Math.round(loadavg()[0]!/Math.max(1,cpus().length)*10000)};
 }catch{return undefined;}
}

/** 🛡️ Watches the process tree of `pid` until `stop` is called or it is `hung` (see `decideStallV1`): then the tree is killed and `onStall` gets the tree, the ancestors as they were sampled and the cause, and the watch ends. A stopped tree, a tree the broker holds in its admission queue and a tree on an overloaded host inside the extended window are never killed.
 * @see ../📜️script.ts */
export function superviseStallV1(pid:number,limits:StallLimitsV1,onStall:(tree:readonly ProcessRowV1[],ancestors:readonly ProcessRowV1[],cause:StallCauseV1)=>void,ports:Readonly<{table?:()=>Promise<readonly ProcessRowV1[]>;kill?:(tree:readonly ProcessRowV1[])=>void;now?:()=>number;queued?:(tree:readonly ProcessRowV1[])=>Promise<boolean|undefined>;host?:()=>Promise<HostSampleV1|undefined>}>={}):()=>void{
 const table=ports.table??readProcessTableV1,kill=ports.kill??killProcessTreeV1,now=ports.now??Date.now,watch=new StallWatchV1(limits,now());
 let live=true,timer:ReturnType<typeof setTimeout>|undefined;
 const tick=async():Promise<void>=>{
  const rows=await table(),tree=processTreeV1(rows,pid);
  if(!live)return;
  if(tree.length>0){
   let overloaded=false;
   const state=await watch.observe(tree,now(),{suspended:tree.some(row=>row.state.startsWith("T")),probe:async()=>{
    const queued=ports.queued===undefined?false:await ports.queued(tree).catch(()=>undefined)===true,host=await(ports.host??readHostSampleV1)().catch(()=>undefined);
    overloaded=host!==undefined&&hostOverloadedV1(host);
    return{queued,overloaded};
   }});
   if(!live)return;
   if(state==="hung"){live=false;kill(tree);onStall(tree,processAncestorsV1(rows,pid),stallCauseV1(overloaded));return;}
  }
  timer=setTimeout(()=>{void tick();},limits.pollMilliseconds);
 };
 timer=setTimeout(()=>{void tick();},limits.pollMilliseconds);
 return()=>{live=false;if(timer!==undefined)clearTimeout(timer);};
}
