import {spawn} from "node:child_process";
import {UNIT_CACHE_POLICY_V1} from "../🔏️key/🟦️.ts";

const policy=UNIT_CACHE_POLICY_V1.stall;
/** 🧯️ One process of the table: its parent, its state (the `stat` of `ps`; `T` is stopped by the host warden; `-` where the platform tells none) and the CPU seconds it has used so far. */
export type ProcessRowV1=Readonly<{pid:number;ppid:number;state:string;cpuSeconds:number}>;
/** 🧯️ The window and cadence of one watch, in milliseconds. */
export type StallLimitsV1=Readonly<{idleMilliseconds:number;pollMilliseconds:number;progressMilliseconds:number}>;
/** 🧯️ What a sample says about the tree: it progressed, it waits, or it is stalled. */
export type StallVerdictV1="progress"|"idle"|"stalled";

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

/** 👪️ The ancestors of a process, nearest first. */
export function processAncestorsV1(rows:readonly ProcessRowV1[],pid:number):readonly ProcessRowV1[]{
 const byPid=new Map(rows.map(row=>[row.pid,row] as const)),chain:ProcessRowV1[]=[];
 for(let row=byPid.get(byPid.get(pid)?.ppid??-1);row!==undefined&&!chain.includes(row);row=byPid.get(row.ppid))chain.push(row);
 return chain;
}

/** 🏷️ `pid:state` of every row, for the stall message. */
export const processStatesV1=(rows:readonly ProcessRowV1[]):string=>rows.map(row=>`${row.pid}:${row.state}`).join(",")||"-";

/** 👁️ The state of one watch: the tree counts as progressing when its processes changed, one is stopped by the host warden, or its summed CPU time grew by `progressMilliseconds` since the last progress; it is stalled once it did not progress for `idleMilliseconds`. */
export class StallWatchV1{
 private signature="";private cpu=0;private since:number;
 constructor(private readonly limits:StallLimitsV1,began:number){this.since=began;}
 observe(tree:readonly ProcessRowV1[],now:number):StallVerdictV1{
  const signature=tree.map(row=>row.pid).sort((a,b)=>a-b).join(","),cpu=tree.reduce((sum,row)=>sum+row.cpuSeconds,0);
  if(signature!==this.signature||tree.some(row=>row.state.startsWith("T"))||(cpu-this.cpu)*1000>=this.limits.progressMilliseconds){this.signature=signature;this.cpu=cpu;this.since=now;return"progress";}
  return now-this.since>=this.limits.idleMilliseconds?"stalled":"idle";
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

/** 🔪️ Kills the tree, descendants first, so no orphan keeps the build directory locked; the Windows tree goes through `taskkill`. */
export function killProcessTreeV1(tree:readonly ProcessRowV1[],platform:NodeJS.Platform=process.platform):void{
 if(platform==="win32"&&tree[0]!==undefined){try{spawn("taskkill",["/PID",String(tree[0].pid),"/T","/F"],{stdio:"ignore",windowsHide:true});}catch{}return;}
 for(const row of[...tree].reverse())try{process.kill(row.pid,"SIGKILL");}catch{}
}

/** ⏱️ The limits in force: the policy window, or the operator's `SEMIO_UNIT_CACHE_STALL_MILLISECONDS` (`0` turns the watchdog off, answered as `undefined`); the cadence is never above a fifth of the window. */
export function stallLimitsV1(environment:Readonly<Record<string,string|undefined>>):StallLimitsV1|undefined{
 const given=Number(environment.SEMIO_UNIT_CACHE_STALL_MILLISECONDS),idle=environment.SEMIO_UNIT_CACHE_STALL_MILLISECONDS!==undefined&&Number.isFinite(given)&&given>=0?given:policy.idleMilliseconds;
 return idle===0?undefined:Object.freeze({idleMilliseconds:idle,pollMilliseconds:Math.max(10,Math.min(policy.pollMilliseconds,Math.floor(idle/5))),progressMilliseconds:policy.progressMilliseconds});
}

/** 🛡️ Watches the process tree of `pid` until `stop` is called or it stalls: then the tree is killed, `onStall` gets the tree and the ancestors as they were sampled, and the watch ends. */
export function superviseStallV1(pid:number,limits:StallLimitsV1,onStall:(tree:readonly ProcessRowV1[],ancestors:readonly ProcessRowV1[])=>void,ports:Readonly<{table?:()=>Promise<readonly ProcessRowV1[]>;kill?:(tree:readonly ProcessRowV1[])=>void;now?:()=>number}>={}):()=>void{
 const table=ports.table??readProcessTableV1,kill=ports.kill??killProcessTreeV1,now=ports.now??Date.now,watch=new StallWatchV1(limits,now());
 let live=true,timer:ReturnType<typeof setTimeout>|undefined;
 const tick=async():Promise<void>=>{
  const rows=await table(),tree=processTreeV1(rows,pid);
  if(!live)return;
  if(tree.length>0&&watch.observe(tree,now())==="stalled"){live=false;kill(tree);onStall(tree,processAncestorsV1(rows,pid));return;}
  timer=setTimeout(()=>{void tick();},limits.pollMilliseconds);
 };
 timer=setTimeout(()=>{void tick();},limits.pollMilliseconds);
 return()=>{live=false;if(timer!==undefined)clearTimeout(timer);};
}
