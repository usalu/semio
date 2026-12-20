/** 🧯️ Helper daemons of the repos on this machine: every `git fsmonitor--daemon run` is attributed to the repo it serves by evidence of the daemon itself (on macOS and Linux the socket it listens on, on Windows the named pipe it serves, never its working directory alone), its memory is listed under that repo in the capacity status, and an idle daemon above the declared bound is retired through git's own stop after a verified idle check, with a record of why. A daemon with a client is never stopped. The three platforms share one typed model: a daemon, a sample of its clients and activity, and the verdict over two samples.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
import {existsSync,realpathSync} from "node:fs";
import {mkdir,readFile,rename,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {observeTreeMegabytesV1,runHostCommandV1,type HostCommandRunnerV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import {fsmonitorPidsV1,fsmonitorRunsV1,fsmonitorWorktreeFromDirsV1,fsmonitorWorktreeV1,stopFsmonitorV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📐️ The declared bounds of the helper daemons: the memory bound, the check interval, the idle window and the size of the record. */
export const HELPER_DAEMON_BOUNDS_V1=schema.definitions.Bounds.const;

/** 🏷️ Why an over-bound daemon was kept. */
export type HelperKeepV1=(typeof schema.definitions.Keeps.enum)[number];
/** 🧾️ One retirement of a helper daemon (`Retirement` of the schema): when, which daemon of which repo, its bytes and the bound, the idle window it was verified over and the reason. */
export type HelperRetirementV1=Readonly<{atMs:number;kind:"git-fsmonitor";repo:string;pid:number;bytes:number;boundBytes:number;idleMs:number;reason:(typeof schema.definitions.Reasons.enum)[number]}>;
/** 🧯️ One helper daemon of the machine: its kind, process id, the repo it serves (`undefined` when its socket tells none) and the bytes it holds (`null` when unmeasurable). */
export type HelperDaemonV1=Readonly<{kind:"git-fsmonitor";pid:number;repo:string|undefined;bytes:number|null}>;
/** 😴️ What one reading of a daemon process says: whether it sleeps and the processor time it has used in total. */
export type HelperActivityV1=Readonly<{sleeping:boolean;cpuMilliseconds:number}>;
/** 🔬️ One verified idle check: the readings at both ends of the window, `undefined` where a part could not be read. */
export type HelperSampleV1=Readonly<{clients:number|undefined;activity:HelperActivityV1|undefined}>;
/** 🔌️ What the daemons need of the machine: the daemons with their repo and bytes, one sample (clients and activity) of a daemon that has a repo, whether git says a daemon runs for a repo, git's stop, the clock and an abortable sleep. */
export type HelperPortsV1=Readonly<{daemons:()=>Promise<readonly HelperDaemonV1[]>;sample:(daemon:Readonly<{pid:number;repo:string}>)=>Promise<HelperSampleV1>;runs:(repo:string)=>Promise<boolean>;stop:(repo:string)=>Promise<boolean>;now:()=>number;sleep:(milliseconds:number,signal?:AbortSignal)=>Promise<void>}>;
/** 📋️ What one retirement pass found: the retirements it made and the over-bound daemons it kept, each with the reason. */
export type HelperPassV1=Readonly<{retired:readonly HelperRetirementV1[];kept:readonly Readonly<{pid:number;repo:string|undefined;keep:HelperKeepV1}>[]}>;

const SUFFIX="/.git/fsmonitor--daemon.ipc";

/** 👥️ The clients that hold a connection to the socket of a daemon, from `lsof -a -p <pid> -U -Fn`: the daemon holds one descriptor with the socket path for its listener and one more for every accepted client; `undefined` when the listener is not listed (nothing can be said).
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function helperClientsV1(lsof:string):number|undefined{
 let paths=0;
 for(const line of lsof.split("\n"))if(line.startsWith("n/")&&line.endsWith(SUFFIX))paths++;
 return paths===0?undefined:paths-1;
}

const SECONDS=[1,60,3600,86400];
/** 😴️ The state and total processor time of a process, from `ps -o stat=,time= -p <pid>` (`[[days-]hours:]minutes:seconds[.fraction]`); `undefined` when the text is no reading. */
export function helperActivityV1(ps:string):HelperActivityV1|undefined{
 const match=/^\s*(\S+)\s+(?:(\d+)-)?(?:(\d+):)?(\d+):(\d+(?:\.\d+)?)\s*$/u.exec(ps.trim());
 if(match===null)return undefined;
 const [,state,days,hours,minutes,seconds]=match;
 return Object.freeze({sleeping:/^[SI]/u.test(state!),cpuMilliseconds:Math.round(1000*(Number(seconds)+60*Number(minutes)+3600*Number(hours??0)+SECONDS[3]!*Number(days??0)))});
}

/** 🔎️ The verdict of one idle check over its two readings: `client` when any reading shows a client, `unverified` when a part could not be read, `busy` when the daemon did not sleep or used processor time between the readings, else `idle`. A pure function.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function helperIdleVerdictV1(before:HelperSampleV1,after:HelperSampleV1):"idle"|"client"|"busy"|"unverified"{
 const samples=[before,after];
 if(samples.some(sample=>(sample.clients??0)>0))return "client";
 if(samples.some(sample=>sample.clients===undefined||sample.activity===undefined))return "unverified";
 const first=before.activity!,second=after.activity!;
 return first.sleeping&&second.sleeping&&second.cpuMilliseconds===first.cpuMilliseconds?"idle":"busy";
}

const UNREAD:HelperSampleV1=Object.freeze({clients:undefined,activity:undefined});
const sampleOf=(ports:HelperPortsV1,daemon:Readonly<{pid:number;repo:string}>):Promise<HelperSampleV1>=>ports.sample(daemon).catch(()=>UNREAD);

/** 🔬️ One sample from the texts of `lsof -a -p <pid> -U -Fn` and `ps -o stat=,time=` (`null` when a command could not be read). */
export function helperSampleFromTextsV1(sockets:string|null,activity:string|null):HelperSampleV1{
 return Object.freeze({clients:sockets===null?undefined:helperClientsV1(sockets),activity:activity===null?undefined:helperActivityV1(activity)});
}

/** 🧯️ Lists the helper daemons of the machine with the repo each serves and the bytes it holds, the largest first; never throws. */
export async function censusHelperDaemonsV1(ports:Pick<HelperPortsV1,"daemons">):Promise<readonly HelperDaemonV1[]>{
 try{return Object.freeze([...await ports.daemons()].sort((left,right)=>(right.bytes??-1)-(left.bytes??-1)||left.pid-right.pid));}
 catch{return Object.freeze([]);}
}

/** ✋️ Retires the idle helper daemons above `maximumBytes` through `git fsmonitor--daemon stop` (the next git query of a human tool starts a fresh one): a daemon is stopped only when git reports it running, no client holds its socket, it sleeps and used no processor time over `windowMilliseconds`, and no client holds its socket right before the stop. A daemon with a client, an unattributed one and one whose clients or activity cannot be read is kept. Every stop is recorded through `record` with its reason. Never kills a process, never throws, ends without a stop when `signal` aborts.
 * @see ./🧬️schema/🔣️.json */
export async function retireIdleHelperDaemonsV1(options:Readonly<{maximumBytes:number;windowMilliseconds:number;ports:HelperPortsV1;record:(row:HelperRetirementV1)=>Promise<void>;signal?:AbortSignal}>):Promise<HelperPassV1>{
 const {ports,maximumBytes,windowMilliseconds,signal}=options,retired:HelperRetirementV1[]=[],kept:{pid:number;repo:string|undefined;keep:HelperKeepV1}[]=[];
 try{
  const over=(await censusHelperDaemonsV1(ports)).filter(daemon=>daemon.bytes!==null&&daemon.bytes>maximumBytes);
  await Promise.all(over.map(async daemon=>{
   const keep=(reason:HelperKeepV1)=>{kept.push({pid:daemon.pid,repo:daemon.repo,keep:reason});};
   try{
    const repo=daemon.repo;
    if(repo===undefined)return keep("unattributed");
    if(!await ports.runs(repo))return keep("not-running");
    const before=await sampleOf(ports,{pid:daemon.pid,repo});
    if((before.clients??0)>0)return keep("client");
    await ports.sleep(windowMilliseconds,signal);
    if(signal?.aborted===true)return;
    const verdict=helperIdleVerdictV1(before,await sampleOf(ports,{pid:daemon.pid,repo}));
    if(verdict!=="idle")return keep(verdict);
    const last=await sampleOf(ports,{pid:daemon.pid,repo});
    if(last.clients!==0)return keep(last.clients===undefined?"unverified":"client");
    const stopped=await ports.stop(repo).catch(()=>false),row:HelperRetirementV1=Object.freeze({atMs:ports.now(),kind:"git-fsmonitor",repo,pid:daemon.pid,bytes:daemon.bytes!,boundBytes:maximumBytes,idleMs:windowMilliseconds,reason:stopped?"idle-above-bound":"stop-refused"});
    await options.record(row).catch(()=>undefined);
    if(stopped)retired.push(row);else keep("not-running");
   }catch{keep("unverified");}
  }));
 }catch{}
 return Object.freeze({retired:Object.freeze(retired.sort((left,right)=>left.pid-right.pid)),kept:Object.freeze(kept.sort((left,right)=>left.pid-right.pid))});
}

const windowsNormal=(path:string):string=>{const slashed=path.replaceAll("/","\\");return /^[A-Za-z]:\\?$/u.test(slashed)||slashed==="\\"?slashed:slashed.replace(/\\+$/u,"");};
const windowsKey=(path:string):string=>windowsNormal(path).toLowerCase();
const windowsInside=(path:string,repo:string):boolean=>{const inner=windowsKey(path),outer=windowsKey(repo);return inner===outer||inner.startsWith(outer.endsWith("\\")?outer:`${outer}\\`);};
const windowsNames=(command:string,repo:string):boolean=>{
 const text=command.replaceAll("/","\\").toLowerCase(),outer=windowsKey(repo);
 for(let at=text.indexOf(outer);at>=0;at=text.indexOf(outer,at+1)){const next=text[at+outer.length];if(next===undefined||!/[a-z0-9_.-]/u.test(next))return true;}
 return false;
};
type WindowsRowV1=Readonly<{pid:number;command:string;cwd:string|null;owner:number|null;cpuMilliseconds:number|null;privateBytes:number|null;workingSetBytes:number|null;sleeping:boolean|null}>;
const count=(value:unknown):number|null=>typeof value==="number"&&Number.isFinite(value)&&value>=0?value:null;

/** 🪟️ The typed table of one run of the Windows collector (`Windows.collector` of the schema): the daemons with the repo each serves and its bytes, and the sample of each daemon that has a repo. A daemon is attributed to the repo at its working directory only when the pipe of that repo is served by the daemon itself; every other `git.exe` inside the repo or naming it is a client, and one with an unreadable working directory makes the count unknown. Damaged rows are dropped, a text that is no JSON gives an empty table. A pure function.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function windowsHelperTableV1(text:string):Readonly<{daemons:readonly HelperDaemonV1[];samples:ReadonlyMap<number,HelperSampleV1>}>{
 let parsed:unknown;try{parsed=JSON.parse(text);}catch{return Object.freeze({daemons:Object.freeze([]),samples:new Map()});}
 const list=(parsed as {git?:unknown}|null)?.git,source=Array.isArray(list)?list:list===undefined||list===null?[]:[list],rows:WindowsRowV1[]=[];
 for(const item of source as Record<string,unknown>[]){
  if(item===null||typeof item!=="object"||!Number.isSafeInteger(item.pid)||(item.pid as number)<2||typeof item.command!=="string")continue;
  rows.push(Object.freeze({pid:item.pid as number,command:item.command,cwd:typeof item.cwd==="string"&&item.cwd!==""?item.cwd:null,owner:Number.isSafeInteger(item.owner)?item.owner as number:null,cpuMilliseconds:count(item.cpuMilliseconds),privateBytes:count(item.privateBytes),workingSetBytes:count(item.workingSetBytes),sleeping:typeof item.sleeping==="boolean"?item.sleeping:null}));
 }
 const daemonPids=new Set(fsmonitorPidsV1(rows.map(row=>`${row.pid} ${row.command}`).join("\n"))),daemons:HelperDaemonV1[]=[],samples=new Map<number,HelperSampleV1>(),others=rows.filter(row=>!daemonPids.has(row.pid));
 for(const row of rows){
  if(!daemonPids.has(row.pid))continue;
  const repo=row.cwd!==null&&row.owner===row.pid?windowsNormal(row.cwd):undefined,bytes=row.privateBytes??row.workingSetBytes;
  daemons.push(Object.freeze({kind:"git-fsmonitor",pid:row.pid,repo,bytes}));
  if(repo===undefined)continue;
  const known=others.filter(other=>other.cwd!==null&&windowsInside(other.cwd,repo)||windowsNames(other.command,repo)).length,unknown=others.some(other=>other.cwd===null&&!windowsNames(other.command,repo));
  samples.set(row.pid,Object.freeze({clients:known>0?known:unknown?undefined:0,activity:row.sleeping===null||row.cpuMilliseconds===null?undefined:Object.freeze({sleeping:row.sleeping,cpuMilliseconds:row.cpuMilliseconds})}));
 }
 return Object.freeze({daemons:Object.freeze(daemons),samples});
}

/** 🖥️ The ports of the helper daemons on this machine, one typed model for every platform: on macOS and Linux the `git fsmonitor--daemon run` processes of `ps`, each attributed by the IPC socket `lsof` lists, with `ps` for its state and processor time and the footprint of `observeTreeMegabytesV1` for its bytes; on Windows one run of the collector of the schema (`windowsHelperTableV1`). Stop is git's own (`stopFsmonitorV1`); `machine` replaces the command runner, the measurement, git's status and stop, the clock and the sleep, as the tests do.
 * @see ../🟦️.ts
 * @see ./🧬️schema/🔣️.json */
export function systemHelperPortsV1(platform:NodeJS.Platform=process.platform,machine:Partial<Readonly<{run:HostCommandRunnerV1;measure:(pid:number)=>Promise<number|null>;runs:(repo:string)=>Promise<boolean>;stop:(repo:string)=>Promise<boolean>;now:()=>number;sleep:HelperPortsV1["sleep"]}>>={}):HelperPortsV1{
 const run=machine.run??runHostCommandV1,measure=machine.measure??(pid=>observeTreeMegabytesV1(pid));
 const quiet=(command:string,args:readonly string[]):Promise<string>=>run(command,args).catch(()=>"");
 const read=(command:string,args:readonly string[]):Promise<string|null>=>run(command,args).then(text=>text,()=>null);
 const common={runs:machine.runs??((repo:string)=>fsmonitorRunsV1(repo)),stop:machine.stop??((repo:string)=>stopFsmonitorV1(repo)),now:machine.now??Date.now,sleep:machine.sleep??((milliseconds:number,signal?:AbortSignal)=>sleepUnlessAborted(milliseconds,signal))};
 if(platform==="win32"){
  const table=async()=>windowsHelperTableV1(await run("powershell.exe",["-NoProfile","-NonInteractive","-Command",schema.definitions.Windows.const.collector.join("\n")]));
  return Object.freeze({...common,daemons:async()=>(await table()).daemons,sample:async daemon=>(await table()).samples.get(daemon.pid)??UNREAD});
 }
 const real=(path:string):string=>{try{return realpathSync(path);}catch{return path;}};
 const repoOf=async(pid:number):Promise<string|undefined>=>{
  const socket=fsmonitorWorktreeV1(await quiet("lsof",["-a","-p",String(pid),"-U","-Fn"]));
  if(socket!==undefined)return real(socket);
  const directory=fsmonitorWorktreeFromDirsV1(await quiet("lsof",["-a","-p",String(pid),"-Fftn"]));
  return directory!==undefined&&existsSync(join(directory,".git"))?real(directory):undefined;
 };
 const bytes=async(pid:number):Promise<number|null>=>{const megabytes=await measure(pid).catch(()=>null);return megabytes===null?null:megabytes*1_048_576;};
 return Object.freeze({
  ...common,
  daemons:async()=>Promise.all(fsmonitorPidsV1(await quiet("ps",["-axo","pid=,command="])).map(async pid=>Object.freeze({kind:"git-fsmonitor" as const,pid,repo:await repoOf(pid),bytes:await bytes(pid)}))),
  sample:async daemon=>helperSampleFromTextsV1(...await Promise.all([read("lsof",["-a","-p",String(daemon.pid),"-U","-Fn"]),read("ps",["-o","stat=,time=","-p",String(daemon.pid)])]) as [string|null,string|null])
 });
}

const recordPath=(directory:string):string=>join(directory,"helpers",schema.definitions.Bounds.const.recordFile);

/** 🧾️ Appends one retirement to the record under `directory` (the host capacity directory), keeping the last `recordLimit` rows; the file is replaced atomically. */
export async function recordHelperRetirementV1(directory:string,row:HelperRetirementV1):Promise<void>{
 const path=recordPath(directory),rows=[...await readHelperRetirementsV1(directory),row].slice(-HELPER_DAEMON_BOUNDS_V1.recordLimit),temporary=`${path}.${process.pid}.tmp`;
 await mkdir(join(directory,"helpers"),{recursive:true});
 await writeFile(temporary,rows.map(item=>JSON.stringify(item)).join("\n")+"\n");
 await rename(temporary,path);
}

const integer=(value:unknown,minimum:number):value is number=>typeof value==="number"&&Number.isSafeInteger(value)&&value>=minimum;

/** 🧾️ The retirement a record row states, projected to the declared fields (`Retirement` of the schema); `undefined` when a field is missing or has the wrong type. A pure function.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function helperRetirementOfV1(value:unknown):HelperRetirementV1|undefined{
 const row=value as Record<string,unknown>|null;
 if(row===null||typeof row!=="object"||row.kind!=="git-fsmonitor"||!integer(row.atMs,0)||typeof row.repo!=="string"||row.repo===""||!integer(row.pid,2)||!integer(row.bytes,0)||!integer(row.boundBytes,0)||!integer(row.idleMs,0)||!(schema.definitions.Reasons.enum as readonly unknown[]).includes(row.reason))return undefined;
 return Object.freeze({atMs:row.atMs,kind:"git-fsmonitor",repo:row.repo,pid:row.pid,bytes:row.bytes,boundBytes:row.boundBytes,idleMs:row.idleMs,reason:row.reason as HelperRetirementV1["reason"]});
}

/** 📖️ Reads the record of retirements under `directory`, oldest first; a missing or damaged row is skipped. */
export async function readHelperRetirementsV1(directory:string):Promise<readonly HelperRetirementV1[]>{
 const text=await readFile(recordPath(directory),"utf8").catch(()=>""),rows:HelperRetirementV1[]=[];
 for(const line of text.split("\n")){
  if(line==="")continue;
  try{const row=helperRetirementOfV1(JSON.parse(line));if(row!==undefined)rows.push(row);}catch{continue;}
 }
 return Object.freeze(rows);
}

/** 📏️ Says a byte count as the capacity status does: tenths of gigabytes from one gigabyte up, else whole megabytes, both rounded half up on exact integers (the Rust reader says the same). A pure function.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function helperMemoryTextV1(bytes:number):string{
 if(bytes>=1_073_741_824){const tenths=Math.floor((bytes*20+1_073_741_824)/2_147_483_648);return `${Math.floor(tenths/10)}.${tenths%10} GB`;}
 return `${Math.floor((bytes+524_288)/1_048_576)} MB`;
}
const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{([a-z]+)\}/gu,(match,key:string)=>key in values?String(values[key]):match);

/** 🗣️ Says one helper daemon in the chosen language: its kind, the repo it serves and the memory it holds, for the capacity status. */
export function formatHelperDaemonV1(language:"en"|"de",daemon:HelperDaemonV1):string{
 const texts=schema.definitions.Messages.const[language];
 return fill(daemon.repo===undefined?texts.unattributed:texts.daemon,{repo:daemon.repo??"",memory:daemon.bytes===null?"?":helperMemoryTextV1(daemon.bytes),pid:daemon.pid});
}

/** 🗣️ Says one retirement in the chosen language: the repo, the memory over the bound, the idle seconds and the reason. */
export function formatHelperRetirementV1(language:"en"|"de",row:HelperRetirementV1):string{
 const texts=schema.definitions.Messages.const[language];
 return fill(texts.retired,{repo:row.repo,memory:helperMemoryTextV1(row.bytes),bound:helperMemoryTextV1(row.boundBytes),idle:Math.round(row.idleMs/1000),reason:(texts.reasons as Readonly<Record<string,string>>)[row.reason]!});
}

/** 📐️ The declared rule of the reaping of superseded and orphaned daemons: the check interval, the settle window, the confirmation delay and the grace of a termination. */
export const HELPER_REAPING_V1=schema.definitions.Reaping.const;
/** 🏷️ Why a daemon was reaped. */
export type HelperReapReasonV1=(typeof schema.definitions.Reaps.enum)[number];
/** 🏷️ Why a group of daemons of one repo was left alone. */
export type HelperDeferV1=(typeof schema.definitions.Defers.enum)[number];
/** 👯️ The daemons of one repo with the age of each (`undefined` when unreadable) and whether git says a daemon runs for the repo (`undefined` when git cannot say). */
export type HelperGroupV1=Readonly<{repo:string;runs:boolean|undefined;daemons:readonly Readonly<{pid:number;ageMs:number|undefined}>[]}>;
/** 🧹️ The judgement over one group: the daemon that stays (`undefined` when none), the daemons to reap with the reason, and why the group was left alone. */
export type HelperReapPlanV1=Readonly<{repo:string;keep:number|undefined;reap:readonly Readonly<{pid:number;reason:HelperReapReasonV1}>[];defer?:HelperDeferV1}>;

/** ⏱️ The age in milliseconds a `ps -o etime=` text states (`[[dd-]hh:]mm:ss`); `undefined` when the text is no reading. A pure function.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function helperAgeV1(etime:string):number|undefined{
 const match=/^\s*(?:(\d+)-)?(?:(\d+):)?(\d+):(\d+)\s*$/u.exec(etime);
 if(match===null)return undefined;
 const [,days,hours,minutes,seconds]=match;
 return 1000*(Number(seconds)+60*Number(minutes)+3600*Number(hours??0)+86400*Number(days??0));
}

/** 🧹️ Judges the daemons of one repo: a group stays untouched while its newest daemon is younger than `settleMilliseconds` or an age is unreadable; when git says no daemon runs for the repo every daemon of the group is an orphan; otherwise the newest (the highest pid among equals) stays and every older one is superseded, and a single daemon stays. A pure function.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function helperReapPlanV1(group:HelperGroupV1,settleMilliseconds:number):HelperReapPlanV1{
 const idle=(defer:HelperDeferV1):HelperReapPlanV1=>Object.freeze({repo:group.repo,keep:undefined,reap:Object.freeze([]),defer});
 if(group.daemons.some(daemon=>daemon.ageMs===undefined))return idle("unverified");
 const ordered=[...group.daemons].sort((left,right)=>left.ageMs!-right.ageMs!||right.pid-left.pid),newest=ordered[0];
 if(newest===undefined)return idle("single");
 if(newest.ageMs!<settleMilliseconds)return idle("settling");
 if(group.runs===false)return Object.freeze({repo:group.repo,keep:undefined,reap:Object.freeze(ordered.map(daemon=>Object.freeze({pid:daemon.pid,reason:"orphan" as const})).sort((left,right)=>left.pid-right.pid)),});
 if(ordered.length===1)return Object.freeze({repo:group.repo,keep:newest.pid,reap:Object.freeze([]),defer:"single"});
 return Object.freeze({repo:group.repo,keep:newest.pid,reap:Object.freeze(ordered.slice(1).map(daemon=>Object.freeze({pid:daemon.pid,reason:"superseded" as const})).sort((left,right)=>left.pid-right.pid))});
}

/** 🔌️ What the reaping needs of the machine: the daemons with their repo, git's word whether a daemon runs for a repo, the age of one process (`undefined` when it is gone or unreadable), the termination of one process pinned by the age it was judged at (true when it is gone afterwards) and an abortable sleep. */
export type HelperReapPortsV1=Readonly<{daemons:HelperPortsV1["daemons"];runs:HelperPortsV1["runs"];age:(pid:number)=>Promise<number|undefined>;terminate:(pid:number,ageMs:number,graceMilliseconds:number,signal?:AbortSignal)=>Promise<boolean>;sleep:HelperPortsV1["sleep"]}>;
/** 📋️ What one reaping pass did: the daemons it ended, the ones that survived their termination and the groups it left alone with the reason (`single` is a repo with exactly one serving daemon). */
export type HelperReapPassV1=Readonly<{reaped:readonly Readonly<{repo:string;pid:number;reason:HelperReapReasonV1}>[];failed:readonly Readonly<{repo:string;pid:number}>[];deferred:readonly Readonly<{repo:string;defer:HelperDeferV1}>[]}>;

/** 🧹️ Ends the daemons that do not serve and the ones git started twice for one repo, so that at most one daemon per repo lives: it groups the daemons of the machine by repo (a daemon whose repo cannot be told is never touched), reads each age and git's status, and ends what `helperReapPlanV1` releases. An orphan verdict is confirmed once more after `confirmMilliseconds` with fresh readings before anything is ended. Never throws, ends without a signal when `signal` aborts.
 * @see ./🧬️schema/🔣️.json */
export async function reapHelperDaemonsV1(options:Readonly<{ports:HelperReapPortsV1;settleMilliseconds?:number;confirmMilliseconds?:number;graceMilliseconds?:number;signal?:AbortSignal}>):Promise<HelperReapPassV1>{
 const {ports,signal}=options,settle=options.settleMilliseconds??HELPER_REAPING_V1.settleMilliseconds,confirm=options.confirmMilliseconds??HELPER_REAPING_V1.confirmMilliseconds,grace=options.graceMilliseconds??HELPER_REAPING_V1.graceMilliseconds;
 const reaped:{repo:string;pid:number;reason:HelperReapReasonV1}[]=[],failed:{repo:string;pid:number}[]=[],deferred:{repo:string;defer:HelperDeferV1}[]=[];
 const read=async(repo:string,pids:readonly number[]):Promise<HelperGroupV1>=>{
  const [runs,ages]=await Promise.all([ports.runs(repo).then(value=>value as boolean|undefined,()=>undefined),Promise.all(pids.map(pid=>ports.age(pid).catch(()=>undefined)))]);
  return Object.freeze({repo,runs,daemons:Object.freeze(pids.map((pid,at)=>Object.freeze({pid,ageMs:ages[at]})))});
 };
 try{
  const groups=new Map<string,number[]>();
  for(const daemon of await censusHelperDaemonsV1(ports)){if(daemon.repo===undefined)continue;groups.set(daemon.repo,[...groups.get(daemon.repo)??[],daemon.pid]);}
  await Promise.all([...groups].map(async([repo,pids])=>{
   try{
    let group=await read(repo,pids),plan=helperReapPlanV1(group,settle);
    if(plan.reap.some(item=>item.reason==="orphan")){
     await ports.sleep(confirm,signal);
     if(signal?.aborted===true)return;
     group=await read(repo,pids);plan=helperReapPlanV1(group,settle);
    }
    if(plan.defer!==undefined)deferred.push({repo,defer:plan.defer});
    for(const item of plan.reap){
     if(signal?.aborted===true)return;
     const ageMs=group.daemons.find(daemon=>daemon.pid===item.pid)?.ageMs;
     if(ageMs===undefined)continue;
     if(await ports.terminate(item.pid,ageMs,grace,signal).catch(()=>false))reaped.push({repo,pid:item.pid,reason:item.reason});else failed.push({repo,pid:item.pid});
    }
   }catch{deferred.push({repo,defer:"unverified"});}
  }));
 }catch{}
 const byPid=(left:{pid:number},right:{pid:number}):number=>left.pid-right.pid;
 return Object.freeze({reaped:Object.freeze(reaped.sort(byPid)),failed:Object.freeze(failed.sort(byPid)),deferred:Object.freeze(deferred.sort((left,right)=>left.repo<right.repo?-1:1))});
}

/** 🖥️ The ports of the reaping on this machine: the census and git's status of `systemHelperPortsV1` without the memory measurement, the age of a process from `ps -o etime= -p <pid>`, and a termination that signals only a process that still has at least the age it was judged at (SIGTERM, then SIGKILL after the grace; on Windows no age can be read, so nothing is ever signalled). `machine` replaces the command runner, git's status, the signal and the sleep, as the tests do.
 * @see ./🧬️schema/🔣️.json */
export function systemHelperReapPortsV1(platform:NodeJS.Platform=process.platform,machine:Partial<Readonly<{run:HostCommandRunnerV1;runs:(repo:string)=>Promise<boolean>;kill:(pid:number,signal:"SIGTERM"|"SIGKILL")=>void;sleep:HelperPortsV1["sleep"]}>>={}):HelperReapPortsV1{
 const run=machine.run??runHostCommandV1,system=systemHelperPortsV1(platform,{...machine,measure:async()=>null}),kill=machine.kill??((pid,signal)=>{process.kill(pid,signal);});
 const age=async(pid:number):Promise<number|undefined>=>platform==="win32"?undefined:helperAgeV1(await run("ps",["-o","etime=","-p",String(pid)]).catch(()=>""));
 const gone=async(pid:number,until:number,signal?:AbortSignal):Promise<boolean>=>{
  for(let waited=0;;waited+=100){
   if(await age(pid)===undefined)return true;
   if(waited>=until||signal?.aborted===true)return false;
   await system.sleep(100,signal);
  }
 };
 return Object.freeze({
  daemons:system.daemons,runs:system.runs,sleep:system.sleep,age,
  terminate:async(pid,ageMs,graceMilliseconds,signal)=>{
   const current=await age(pid);
   if(current===undefined)return true;
   if(current<ageMs)return false;
   try{kill(pid,"SIGTERM");}catch{return await age(pid)===undefined;}
   if(await gone(pid,graceMilliseconds,signal))return true;
   if(signal?.aborted===true)return false;
   try{kill(pid,"SIGKILL");}catch{return await age(pid)===undefined;}
   return gone(pid,2000,signal);
  }
 });
}
