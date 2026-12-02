import {execFile} from "node:child_process";
import {lstat,readlink,rm,stat} from "node:fs/promises";
import {join} from "node:path";

/** 🧾️ One running process: its id, its full command line and its working directory (`null` when the operating system does not tell it, as on Windows). */
export type ProcessEntryV1=Readonly<{pid:number;command:string;cwd:string|null}>;

/** 📋️ The process table: the git processes of the machine, or `null` when it cannot be read (then nothing is ever removed). */
export type ProcessTableV1=()=>Promise<readonly ProcessEntryV1[]|null>;

/** 🔎️ What was seen of a lock file: identity, size and modification time. */
export type LockSightV1=Readonly<{ino:number;size:number;mtimeMs:number}>;

/** ⚖️ The decision about a lock: removed or kept, and why (`young`, `growing` while it is written or not yet seen twice, `holder`, `table-unavailable`, `changed` between decision and removal). */
export type LockVerdictV1=Readonly<{remove:boolean;reason:"stale"|"young"|"growing"|"holder"|"table-unavailable"}>;

/** ⏱️ A lock younger than this is never touched: a signing commit or a refresh of a 300 000 file index may hold it that long. */
export const staleIndexLockMillisecondsV1=120_000;

const insensitive=(platform:NodeJS.Platform):boolean=>platform==="darwin"||platform==="win32";
const fold=(text:string,platform:NodeJS.Platform):string=>(insensitive(platform)?text.toLowerCase():text).replaceAll("\\","/").replace(/\/+$/u,"");

function executableOf(command:string):string{
 const found=/^\s*(?:"([^"]+)"|(\S+))/u.exec(command),first=found?.[1]??found?.[2]??"";
 return first.split(/[\\/]/u).at(-1)!.toLowerCase().replace(/\.exe$/u,"");
}

/** 🧪️ Whether a command line is a git process (`git`, `git-remote-https`, `git.exe`, also with an unquoted path that has spaces). */
export function isGitCommandV1(command:string):boolean{
 const name=executableOf(command);
 return name==="git"||name.startsWith("git-")||/[\\/]git(\.exe)?(\s|$)/iu.test(command.slice(0,400));
}

/** 🏠️ Whether a git process works on this repository: its working directory is inside it, its command line names it, or its working directory is unknown (the safe answer). */
export function worksOnV1(entry:ProcessEntryV1,root:string,platform:NodeJS.Platform):boolean{
 if(entry.cwd===null)return true;
 const base=fold(root,platform),cwd=fold(entry.cwd,platform);
 return cwd===base||cwd.startsWith(`${base}/`)||fold(entry.command,platform).includes(base);
}

/** ⚖️ The pure decision: a lock is reclaimed when it is older than `minAgeMs`, no git process of the table works on the repository, and it is empty or has not changed since the previous sight. Nothing is removed when the table is unavailable. */
export function judgeIndexLockV1(input:Readonly<{ageMs:number;sight:LockSightV1;previous:LockSightV1|undefined;table:readonly ProcessEntryV1[]|null;root:string;platform:NodeJS.Platform;minAgeMs?:number}>):LockVerdictV1{
 const {ageMs,sight,previous,table,root,platform}=input;
 if(ageMs<=(input.minAgeMs??staleIndexLockMillisecondsV1))return {remove:false,reason:"young"};
 const unchanged=previous!==undefined&&previous.ino===sight.ino&&previous.size===sight.size&&previous.mtimeMs===sight.mtimeMs;
 if(sight.size>0&&!unchanged)return {remove:false,reason:"growing"};
 if(table===null)return {remove:false,reason:"table-unavailable"};
 return table.some(entry=>isGitCommandV1(entry.command)&&worksOnV1(entry,root,platform))?{remove:false,reason:"holder"}:{remove:true,reason:"stale"};
}

function run(file:string,args:readonly string[]):Promise<string|null>{
 return new Promise(done=>{execFile(file,[...args],{encoding:"utf8",timeout:15_000,maxBuffer:64*1024*1024,windowsHide:true},(error,out)=>{done(error===null?out:null);});});
}

async function workingDirectories(pids:readonly number[],platform:NodeJS.Platform):Promise<Map<number,string>>{
 const found=new Map<number,string>();
 if(pids.length===0)return found;
 if(platform==="linux"){
  for(const pid of pids)await readlink(`/proc/${pid}/cwd`).then(path=>{found.set(pid,path);},()=>{});
  return found;
 }
 const out=await run("lsof",["-a","-d","cwd","-Fpn","-p",pids.join(",")]);
 let pid=0;
 for(const line of (out??"").split("\n")){
  if(line.startsWith("p"))pid=Number(line.slice(1));
  else if(line.startsWith("n")&&pid>0)found.set(pid,line.slice(1));
 }
 return found;
}

/** 📋️ Reads the git processes of this machine with `ps` (macOS, Linux; the working directory from `/proc` or `lsof`) or PowerShell (Windows, no working directory); `null` when the listing fails. */
export async function readProcessTableV1(platform:NodeJS.Platform=process.platform):Promise<readonly ProcessEntryV1[]|null>{
 if(platform==="win32"){
  const out=await run("powershell.exe",["-NoProfile","-NonInteractive","-Command","Get-CimInstance Win32_Process | Where-Object { $_.Name -like 'git*' } | ForEach-Object { \"$($_.ProcessId)`t$($_.CommandLine)\" }"]);
  if(out===null)return null;
  return out.split(/\r?\n/u).flatMap(line=>{const cut=line.indexOf("\t"),pid=Number(line.slice(0,cut));return cut>0&&pid>0?[{pid,command:line.slice(cut+1),cwd:null}]:[];});
 }
 const out=await run("ps",["-axww","-o","pid=,command="]);
 if(out===null)return null;
 const listed=out.split("\n").flatMap(line=>{const found=/^\s*(\d+)\s+(.*)$/u.exec(line);return found!==null&&isGitCommandV1(found[2]!)?[{pid:Number(found[1]),command:found[2]!}]:[];});
 const cwds=await workingDirectories(listed.map(entry=>entry.pid),platform);
 return listed.map(entry=>({...entry,cwd:cwds.get(entry.pid)??null}));
}

/** 🧹️ The outcome of one sweep. */
export type LockSweepV1=Readonly<{action:"none"|"kept"|"removed";reason?:LockVerdictV1["reason"]|"changed";ageSeconds?:number;bytes?:number}>;

/** 🔓️ Creates the reclaimer of a stale `.git/index.lock` of one repository: each `sweep` looks at the lock, decides with `judgeIndexLockV1`, looks again immediately before the removal and writes one bilingual line to `notice` when it removes the file. A lock with a live git process of this repository is never touched.
 * @see https://git-scm.com/docs/git-status#_background_refresh */
export function createIndexLockReclaimerV1(options:Readonly<{root:string;notice:(line:string)=>void;table?:ProcessTableV1;platform?:NodeJS.Platform;now?:()=>number;minAgeMs?:number}>):Readonly<{sweep:()=>Promise<LockSweepV1>}>{
 const {root,notice}=options,platform=options.platform??process.platform,now=options.now??Date.now,table=options.table??(()=>readProcessTableV1(platform)),lock=join(root,".git","index.lock");
 let previous:LockSightV1|undefined,announced=false;
 const sightOf=async():Promise<LockSightV1|undefined>=>{const info=await stat(lock).catch(()=>undefined);return info===undefined||!info.isFile()?undefined:{ino:info.ino,size:info.size,mtimeMs:info.mtimeMs};};
 return {async sweep(){
  if(!await lstat(join(root,".git")).then(info=>info.isDirectory(),()=>false))return {action:"none"};
  const sight=await sightOf();
  if(sight===undefined){previous=undefined;announced=false;return {action:"none"};}
  const ageMs=Math.max(0,now()-sight.mtimeMs),verdict=judgeIndexLockV1({ageMs,sight,previous,table:ageMs>(options.minAgeMs??staleIndexLockMillisecondsV1)?await table():[],root,platform,...options.minAgeMs===undefined?{}:{minAgeMs:options.minAgeMs}});
  previous=sight;
  const ageSeconds=Math.floor(ageMs/1000);
  if(!verdict.remove){
   if(verdict.reason==="holder"&&!announced){announced=true;notice(`The .git/index.lock (${ageSeconds} s old) is held by a running git process of this repository and stays / Das .git/index.lock (${ageSeconds} s alt) wird von einem laufenden git-Prozess dieses Repositorys gehalten und bleibt`);}
   return {action:"kept",reason:verdict.reason,ageSeconds,bytes:sight.size};
  }
  const again=await sightOf();
  if(again===undefined||again.ino!==sight.ino||again.size!==sight.size||again.mtimeMs!==sight.mtimeMs)return {action:"kept",reason:"changed",ageSeconds,bytes:sight.size};
  await rm(lock,{force:true}).catch(()=>{});
  previous=undefined;announced=false;
  notice(`Removed the stale .git/index.lock (${ageSeconds} s old, ${sight.size} bytes, no git process works on this repository) / Das verwaiste .git/index.lock wurde entfernt (${ageSeconds} s alt, ${sight.size} Bytes, kein git-Prozess arbeitet an diesem Repository)`);
  return {action:"removed",reason:"stale",ageSeconds,bytes:sight.size};
 }};
}

/** ⏲️ Runs the reclaimer every `intervalMs` (30 s) until `signal` aborts; the timer never keeps the process alive and a failing sweep is ignored. */
export function startIndexLockReclaimerV1(options:Parameters<typeof createIndexLockReclaimerV1>[0],signal:AbortSignal,intervalMs=30_000):void{
 const reclaimer=createIndexLockReclaimerV1(options);
 let busy=false;
 const timer=setInterval(()=>{if(busy||signal.aborted)return;busy=true;void reclaimer.sweep().catch(()=>undefined).finally(()=>{busy=false;});},intervalMs);
 timer.unref();
 signal.addEventListener("abort",()=>{clearInterval(timer);},{once:true});
}
